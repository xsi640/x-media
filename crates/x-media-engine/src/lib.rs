use std::collections::{HashMap, HashSet};
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::SystemTime;

use x_media_core::{MediaItem, MediaKind, FolderListing, classify_extension};

pub mod audio;
pub mod video;
pub use audio::{AudioHost, PlaybackState};
pub use video::VideoPlayback;

#[derive(Clone)]
struct RawItem {
    path: PathBuf,
    name: String,
    kind: MediaKind,
    width: Option<u32>,
    height: Option<u32>,
    size: u64,
    mtime: Option<SystemTime>,
    modified_ms: Option<u64>,
}

fn stem_lower(name: &str) -> Option<String> {
    Path::new(name)
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.to_lowercase())
}

fn ext_lower(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default()
}

fn image_priority(ext: &str) -> u8 {
    match ext {
        "heic" | "heif" => 0,
        "jpg" | "jpeg" => 1,
        "png" => 2,
        "tif" | "tiff" => 3,
        _ => 4,
    }
}

fn mtime_diff(a: &Option<SystemTime>, b: &Option<SystemTime>) -> u128 {
    match (a, b) {
        (Some(a), Some(b)) => a.duration_since(*b).or_else(|_| b.duration_since(*a)).map(|d| d.as_millis()).unwrap_or(u128::MAX),
        _ => u128::MAX,
    }
}

fn image_size_hint(path: &Path) -> (Option<u32>, Option<u32>) {
    match image::image_dimensions(path) {
        Ok((w, h)) if w > 0 && h > 0 => (Some(w), Some(h)),
        _ => (None, None),
    }
}

/// Read the current folder only (no recursion). Images and videos with the
/// same base name are paired as Live Photos; the paired video is hidden.
pub fn read_folder(path: &Path) -> Result<FolderListing, String> {
    let entries = fs::read_dir(path).map_err(|e| e.to_string())?;
    let mut folders = Vec::new();
    let mut raw_items = Vec::new();
    let mut ignored = 0usize;
    let mut total_bytes = 0u64;

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let Ok(file_type) = entry.file_type() else { continue };
        let entry_path = entry.path();
        if file_type.is_dir() {
            if matches!(name.as_str(), "$RECYCLE.BIN" | "System Volume Information" | "node_modules") {
                continue;
            }
            folders.push(name);
            continue;
        }
        if !file_type.is_file() {
            continue;
        }
        let Some(ext) = entry_path.extension().and_then(|e| e.to_str()) else {
            ignored += 1;
            continue;
        };
        let Some(kind) = classify_extension(ext) else {
            ignored += 1;
            continue;
        };
        let Ok(meta) = entry.metadata() else {
            ignored += 1;
            continue;
        };
        let size = meta.len();
        total_bytes += size;
        let (width, height) = if kind == MediaKind::Image {
            image_size_hint(&entry_path)
        } else {
            (None, None)
        };
        let mtime = meta.modified().ok();
        let modified_ms = mtime
            .and_then(|time| time.duration_since(SystemTime::UNIX_EPOCH).ok())
            .map(|duration| duration.as_millis().min(u64::MAX as u128) as u64);
        raw_items.push(RawItem {
            path: entry_path,
            name,
            kind,
            width,
            height,
            size,
            mtime,
            modified_ms,
        });
    }

    // Live Photo pairing (same folder, same stem; HEIC preferred over JPG).
    let mut videos: HashMap<String, Vec<usize>> = HashMap::new();
    for (idx, item) in raw_items.iter().enumerate() {
        if item.kind == MediaKind::Video {
            if let Some(stem) = stem_lower(&item.name) {
                videos.entry(stem).or_default().push(idx);
            }
        }
    }
    let mut live_indices = HashSet::new();
    let mut paired_videos = HashSet::new();
    let mut live_pairs: HashMap<usize, usize> = HashMap::new();
    for (stem, vid_indices) in &videos {
        let mut candidates: Vec<usize> = raw_items
            .iter()
            .enumerate()
            .filter(|(_, it)| it.kind == MediaKind::Image && stem_lower(&it.name).as_deref() == Some(stem.as_str()))
            .map(|(i, _)| i)
            .collect();
        if candidates.is_empty() {
            continue;
        }
        candidates.sort_by_key(|&i| image_priority(&ext_lower(&raw_items[i].path)));
        let chosen_image = candidates[0];
        let chosen_video = if vid_indices.len() == 1 {
            vid_indices[0]
        } else {
            match vid_indices
                .iter()
                .copied()
                .min_by_key(|&vi| mtime_diff(&raw_items[vi].mtime, &raw_items[chosen_image].mtime))
            {
                Some(v) => v,
                None => continue,
            }
        };
        live_indices.insert(chosen_image);
        paired_videos.insert(chosen_video);
        live_pairs.insert(chosen_image, chosen_video);
    }

    let live_video_paths: HashMap<usize, PathBuf> = live_pairs
        .into_iter()
        .filter_map(|(img, vid)| {
            raw_items
                .get(vid)
                .map(|video| (img, video.path.clone()))
        })
        .collect();

    let mut items = Vec::new();
    for (idx, item) in raw_items.into_iter().enumerate() {
        if paired_videos.contains(&idx) {
            continue;
        }
        items.push(MediaItem {
            path: item.path,
            name: item.name,
            kind: item.kind,
            width: item.width,
            height: item.height,
            size: item.size,
            modified_ms: item.modified_ms,
            duration_ms: None,
            title: None,
            artist: None,
            album: None,
            live: live_indices.contains(&idx),
            live_video: live_video_paths.get(&idx).cloned(),
            thumb: None,
        });
    }

    folders.sort_by_key(|name| name.to_lowercase());
    items.sort_by_key(|item| item.name.to_lowercase());

    Ok(FolderListing {
        path: path.to_path_buf(),
        folders,
        items,
        ignored,
        total_bytes,
    })
}

pub fn data_root() -> PathBuf {
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(local).join("X Media");
    }
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return PathBuf::from(appdata).join("X Media");
    }
    std::env::temp_dir().join("X Media")
}

pub fn clear_cache() -> Result<(), String> {
    let root = cache_root();
    if root.exists() {
        fs::remove_dir_all(&root).map_err(|err| err.to_string())?;
    }
    Ok(())
}

pub fn cache_root() -> PathBuf {
    data_root().join("cache")
}

fn cache_key(src: &Path, max: u32) -> String {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    src.to_string_lossy().hash(&mut hasher);
    if let Ok(meta) = fs::metadata(src) {
        meta.len().hash(&mut hasher);
        if let Ok(modified) = meta.modified() {
            if let Ok(dur) = modified.duration_since(SystemTime::UNIX_EPOCH) {
                dur.as_secs().hash(&mut hasher);
                dur.subsec_nanos().hash(&mut hasher);
            }
        }
    }
    max.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

#[cfg(windows)]
fn command_no_window(program: &str) -> Command {
    use std::os::windows::process::CommandExt;
    let mut cmd = Command::new(program);
    cmd.creation_flags(0x0800_0000);
    cmd
}

#[cfg(not(windows))]
fn command_no_window(program: &str) -> Command {
    Command::new(program)
}

fn find_bundled_tool(name: &str) -> Option<PathBuf> {
    let file_name = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    let rels = [
        file_name.clone(),
        format!("bin/{file_name}"),
        format!("vendor/ffmpeg/bin/{file_name}"),
        format!("../vendor/ffmpeg/bin/{file_name}"),
        format!("../../vendor/ffmpeg/bin/{file_name}"),
        format!("../../../vendor/ffmpeg/bin/{file_name}"),
        format!("../../../../vendor/ffmpeg/bin/{file_name}"),
    ];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(mut dir) = exe.parent().map(Path::to_path_buf) {
            for _ in 0..5 {
                for rel in &rels {
                    let candidate = dir.join(rel);
                    if candidate.is_file() {
                        return Some(candidate);
                    }
                }
                match dir.parent() {
                    Some(parent) if parent != dir => dir = parent.to_path_buf(),
                    _ => break,
                }
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        for rel in &rels {
            let candidate = cwd.join(rel);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn find_ffmpeg() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("X_MEDIA_FFMPEG") {
        let p = PathBuf::from(path);
        if p.is_file() {
            return Some(p);
        }
    }
    if let Some(candidate) = find_bundled_tool("ffmpeg") {
        return Some(candidate);
    }
    let probe = command_no_window("ffmpeg")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    probe.ok().filter(|s| s.success()).map(|_| PathBuf::from("ffmpeg"))
}

fn extract_video_thumbnail(src: &Path, dest: &Path, max: u32) -> bool {
    let Some(ffmpeg) = find_ffmpeg() else {
        return false;
    };
    let scale = format!("scale={max}:-2");
    for seek in ["1", "0"] {
        let _ = fs::remove_file(dest);
        let status = command_no_window(&ffmpeg.to_string_lossy())
            .arg("-y")
            .arg("-loglevel")
            .arg("error")
            .arg("-ss")
            .arg(seek)
            .arg("-i")
            .arg(src)
            .arg("-frames:v")
            .arg("1")
            .arg("-vf")
            .arg(&scale)
            .arg("-q:v")
            .arg("4")
            .arg(dest)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if status.map(|s| s.success()).unwrap_or(false)
            && fs::metadata(dest).map(|m| m.len() > 0).unwrap_or(false)
        {
            return true;
        }
    }
    false
}

#[cfg(windows)]
fn decode_wic(src: &Path) -> Option<image::RgbaImage> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::GENERIC_READ;
    use windows::Win32::Graphics::Imaging::*;
    use windows::Win32::System::Com::*;
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let wide: Vec<u16> = src.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let decoder = factory
            .CreateDecoderFromFilename(
                PCWSTR(wide.as_ptr()),
                None,
                GENERIC_READ,
                WICDecodeMetadataCacheOnLoad,
            )
            .ok()?;
        let frame = decoder.GetFrame(0).ok()?;
        let mut width = 0u32;
        let mut height = 0u32;
        frame.GetSize(&mut width, &mut height).ok()?;
        if width == 0 || height == 0 {
            return None;
        }
        let converter = factory.CreateFormatConverter().ok()?;
        converter
            .Initialize(
                &frame,
                &GUID_WICPixelFormat32bppRGBA,
                WICBitmapDitherTypeNone,
                None,
                0.0,
                WICBitmapPaletteTypeCustom,
            )
            .ok()?;
        let stride = width * 4;
        let mut buffer = vec![0u8; (stride as usize) * (height as usize)];
        let rect = WICRect {
            X: 0,
            Y: 0,
            Width: width as i32,
            Height: height as i32,
        };
        converter.CopyPixels(&rect, stride, &mut buffer).ok()?;
        image::RgbaImage::from_raw(width, height, buffer)
    }
}

#[cfg(not(windows))]
fn decode_wic(_src: &Path) -> Option<image::RgbaImage> {
    None
}

/// Decode an image through the image crate first, then Windows WIC for
/// formats such as HEIC/HEIF (when the Windows codec is installed).
pub fn decode_image(src: &Path) -> Option<image::RgbaImage> {
    if let Ok(image) = image::open(src) {
        return Some(image.to_rgba8());
    }
    decode_wic(src)
}

/// Image dimensions using the image crate first, falling back to WIC decode.
pub fn image_dimensions(src: &Path) -> Option<(u32, u32)> {
    if let Ok((width, height)) = image::image_dimensions(src) {
        if width > 0 && height > 0 {
            return Some((width, height));
        }
    }
    decode_image(src).map(|image| (image.width(), image.height()))
}

/// Return a path GPUI can render: HEIC/HEIF are converted once to a cached
/// JPEG; other formats are returned directly.
pub fn viewer_image_path(src: &Path, cache_dir: &Path) -> PathBuf {
    let ext = ext_lower(src);
    if !matches!(ext.as_str(), "heic" | "heif") {
        return src.to_path_buf();
    }
    let dir = cache_dir.join("viewer");
    if fs::create_dir_all(&dir).is_err() {
        return src.to_path_buf();
    }
    let dest = dir.join(format!("{}.jpg", cache_key(src, 4096)));
    if fs::metadata(&dest).map(|meta| meta.len() > 0).unwrap_or(false) {
        return dest;
    }
    if let Some(rgba) = decode_image(src) {
        let max_side = 4096u32;
        let dyn_img = if rgba.width() > max_side || rgba.height() > max_side {
            image::DynamicImage::ImageRgba8(rgba).thumbnail(max_side, max_side)
        } else {
            image::DynamicImage::ImageRgba8(rgba)
        };
        let tmp = dir.join(format!("{}.tmp.jpg", cache_key(src, 4096)));
        if dyn_img.save(&tmp).is_ok() {
            let _ = fs::rename(&tmp, &dest);
            if dest.is_file() {
                return dest;
            }
        }
    }
    src.to_path_buf()
}

/// Generate or reuse a cached JPEG thumbnail. Returns `None` when the format
/// cannot be decoded (e.g. HEIC without WIC/libheif, or video without ffmpeg).
pub fn ensure_thumbnail(src: &Path, cache_dir: &Path, kind: MediaKind, max: u32) -> Option<PathBuf> {
    let thumbs = cache_dir.join("thumbs");
    fs::create_dir_all(&thumbs).ok()?;
    let dest = thumbs.join(format!("{}.jpg", cache_key(src, max)));
    if fs::metadata(&dest).map(|m| m.len() > 0).unwrap_or(false) {
        return Some(dest);
    }
    let tmp = thumbs.join(format!("{}.tmp.jpg", cache_key(src, max)));
    let ok = match kind {
        MediaKind::Image => match decode_image(src) {
            Some(img) => {
                let thumb = image::DynamicImage::ImageRgba8(img).thumbnail(max, max).to_rgb8();
                thumb.save(&tmp).is_ok()
            }
            None => false,
        },
        MediaKind::Video => extract_video_thumbnail(src, &tmp, max),
        MediaKind::Audio => false,
    };
    if ok && fs::rename(&tmp, &dest).is_ok() {
        Some(dest)
    } else {
        let _ = fs::remove_file(&tmp);
        None
    }
}


/// Transcode an audio file to a cached WAV via the FFmpeg sidecar when
/// Symphonia cannot decode it directly (e.g. WMA / APE).
pub fn transcode_audio(src: &Path, cache_dir: &Path) -> Option<PathBuf> {
    let ffmpeg = find_ffmpeg()?;
    let out_dir = cache_dir.join("audio");
    fs::create_dir_all(&out_dir).ok()?;
    let dest = out_dir.join(format!("{}.wav", cache_key(src, 44_100)));
    if fs::metadata(&dest).map(|meta| meta.len() > 0).unwrap_or(false) {
        return Some(dest);
    }
    let tmp = out_dir.join(format!("{}.tmp.wav", cache_key(src, 44_100)));
    let _ = fs::remove_file(&tmp);
    let status = command_no_window(&ffmpeg.to_string_lossy())
        .arg("-y")
        .arg("-loglevel")
        .arg("error")
        .arg("-i")
        .arg(src)
        .arg("-vn")
        .arg("-ac")
        .arg("2")
        .arg("-ar")
        .arg("44100")
        .arg("-f")
        .arg("wav")
        .arg(&tmp)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .ok()?;
    if status.success() && fs::metadata(&tmp).map(|meta| meta.len() > 0).unwrap_or(false) {
        let _ = fs::rename(&tmp, &dest);
        if dest.is_file() {
            return Some(dest);
        }
    }
    let _ = fs::remove_file(&tmp);
    None
}

#[derive(Clone, Debug, Default)]
pub struct MediaMeta {
    pub duration_ms: Option<u64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub cover: Option<PathBuf>,
}

fn find_ffprobe() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("X_MEDIA_FFPROBE") {
        let p = PathBuf::from(path);
        if p.is_file() {
            return Some(p);
        }
    }
    if let Some(ffmpeg) = find_ffmpeg() {
        let name = if cfg!(windows) { "ffprobe.exe" } else { "ffprobe" };
        let sibling = ffmpeg.with_file_name(name);
        if sibling.is_file() {
            return Some(sibling);
        }
    }
    if let Some(candidate) = find_bundled_tool("ffprobe") {
        return Some(candidate);
    }
    let probe = command_no_window("ffprobe")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    probe.ok().filter(|s| s.success()).map(|_| PathBuf::from("ffprobe"))
}

fn run_ffprobe(args: &[&str]) -> Option<String> {
    let probe = find_ffprobe()?;
    let output = command_no_window(&probe.to_string_lossy())
        .args(args)
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Probe video dimensions and duration using the ffprobe sidecar (if present).
pub fn probe_video_meta(src: &Path) -> MediaMeta {
    let mut meta = MediaMeta::default();
    let src_str = src.to_string_lossy().to_string();
    if let Some(dim) = run_ffprobe(&[
        "-v",
        "error",
        "-select_streams",
        "v:0",
        "-show_entries",
        "stream=width,height",
        "-of",
        "csv=p=0:s=x",
        &src_str,
    ]) {
        let first = dim.lines().next().unwrap_or("").trim().to_string();
        let mut parts = first.split(|c| c == 'x' || c == ',');
        if let (Some(w), Some(h)) = (parts.next(), parts.next()) {
            if let (Ok(w), Ok(h)) = (w.trim().parse::<u32>(), h.trim().parse::<u32>()) {
                if w > 0 && h > 0 {
                    meta.width = Some(w);
                    meta.height = Some(h);
                }
            }
        }
    }
    if let Some(duration) = run_ffprobe(&[
        "-v",
        "error",
        "-show_entries",
        "format=duration",
        "-of",
        "csv=p=0",
        &src_str,
    ]) {
        let value = duration.lines().next().unwrap_or("").trim().trim_end_matches(',').to_string();
        if let Ok(secs) = value.parse::<f64>() {
            if secs.is_finite() && secs >= 0.0 {
                meta.duration_ms = Some((secs * 1000.0) as u64);
            }
        }
    }
    meta
}

/// Read audio tags, duration and embedded cover art (cached as JPEG).
pub fn probe_audio_meta(src: &Path, cache_dir: &Path) -> MediaMeta {
    use lofty::prelude::{Accessor, AudioFile, TaggedFileExt};
    use lofty::probe::Probe;

    let mut meta = MediaMeta::default();
    let Ok(tagged) = Probe::open(src).and_then(|probe| probe.read().map_err(|e| e.into())) else {
        return meta;
    };
    let props = tagged.properties();
    let duration = props.duration();
    if !duration.is_zero() {
        meta.duration_ms = Some(duration.as_millis() as u64);
    }
    let tag = tagged.primary_tag().or_else(|| tagged.first_tag());
    if let Some(tag) = tag {
        meta.title = tag.title().map(|value| value.to_string());
        meta.artist = tag.artist().map(|value| value.to_string());
        meta.album = tag.album().map(|value| value.to_string());
        if let Some(picture) = tag.pictures().first() {
            let covers = cache_dir.join("covers");
            if fs::create_dir_all(&covers).is_ok() {
                let dest = covers.join(format!("{}.jpg", cache_key(src, 640)));
                if !dest.is_file() {
                    if let Ok(image) = image::load_from_memory(picture.data()) {
                        let thumb = image.thumbnail(640, 640).to_rgb8();
                        let tmp = covers.join(format!("{}.tmp.jpg", cache_key(src, 640)));
                        if thumb.save(&tmp).is_ok() {
                            let _ = fs::rename(&tmp, &dest);
                        }
                    }
                }
                if dest.is_file() {
                    meta.cover = Some(dest);
                }
            }
        }
    }
    meta
}

#[derive(Clone, Debug, Default)]
pub struct ExifMeta {
    pub make: Option<String>,
    pub model: Option<String>,
    pub lens: Option<String>,
    pub taken: Option<String>,
    pub exposure: Option<String>,
    pub aperture: Option<String>,
    pub iso: Option<String>,
    pub focal: Option<String>,
}

impl ExifMeta {
    pub fn is_empty(&self) -> bool {
        self.make.is_none()
            && self.model.is_none()
            && self.lens.is_none()
            && self.taken.is_none()
            && self.exposure.is_none()
            && self.aperture.is_none()
            && self.iso.is_none()
            && self.focal.is_none()
    }
}

#[derive(Clone, Copy)]
enum TiffEndian {
    Little,
    Big,
}

fn read_u16(data: &[u8], offset: usize, endian: TiffEndian) -> Option<u16> {
    let bytes = data.get(offset..offset + 2)?;
    Some(match endian {
        TiffEndian::Little => u16::from_le_bytes([bytes[0], bytes[1]]),
        TiffEndian::Big => u16::from_be_bytes([bytes[0], bytes[1]]),
    })
}

fn read_u32(data: &[u8], offset: usize, endian: TiffEndian) -> Option<u32> {
    let bytes = data.get(offset..offset + 4)?;
    Some(match endian {
        TiffEndian::Little => u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        TiffEndian::Big => u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
    })
}

fn read_ascii(data: &[u8], offset: usize, count: usize, endian: TiffEndian, limit: usize) -> Option<String> {
    let _ = (endian, limit);
    let bytes = data.get(offset..offset + count)?;
    let trimmed = bytes.split(|b| *b == 0).next().unwrap_or(bytes);
    let value = String::from_utf8_lossy(trimmed).trim().to_string();
    if value.is_empty() { None } else { Some(value) }
}

fn parse_ifd(data: &[u8], tiff_start: usize, ifd_offset: usize, endian: TiffEndian, entries: &mut Vec<(u16, u16, u32, usize)>) {
    let base = tiff_start + ifd_offset;
    let count = match read_u16(data, base, endian) {
        Some(count) => count as usize,
        None => return,
    };
    for i in 0..count.min(256) {
        let entry = base + 2 + i * 12;
        let tag = match read_u16(data, entry, endian) { Some(v) => v, None => break };
        let kind = read_u16(data, entry + 2, endian).unwrap_or(0);
        let num = read_u32(data, entry + 4, endian).unwrap_or(0);
        let value_offset = entry + 8;
        let byte_len = match kind {
            2 => num as usize,
            3 => num as usize * 2,
            4 => num as usize * 4,
            5 | 10 => num as usize * 8,
            _ => 4,
        };
        let data_pos = if byte_len <= 4 {
            value_offset
        } else {
            tiff_start + read_u32(data, value_offset, endian).unwrap_or(0) as usize
        };
        entries.push((tag, kind, num, data_pos));
    }
}

fn rational(data: &[u8], pos: usize, endian: TiffEndian, signed: bool) -> Option<(f64, f64)> {
    if signed {
        let n = read_u32(data, pos, endian)? as i32 as f64;
        let d = read_u32(data, pos + 4, endian)? as i32 as f64;
        Some((n, d))
    } else {
        let n = read_u32(data, pos, endian)? as f64;
        let d = read_u32(data, pos + 4, endian)? as f64;
        Some((n, d))
    }
}

fn value_by_tag<'a>(entries: &'a [(u16, u16, u32, usize)], tag: u16) -> Option<&'a (u16, u16, u32, usize)> {
    entries.iter().find(|entry| entry.0 == tag)
}

fn ascii_value(data: &[u8], entry: &(u16, u16, u32, usize), endian: TiffEndian) -> Option<String> {
    if entry.1 != 2 {
        return None;
    }
    read_ascii(data, entry.3, entry.2.max(1) as usize, endian, data.len())
}

fn int_value(data: &[u8], entry: &(u16, u16, u32, usize), endian: TiffEndian) -> Option<f64> {
    match entry.1 {
        3 => read_u16(data, entry.3, endian).map(|v| v as f64),
        4 => read_u32(data, entry.3, endian).map(|v| v as f64),
        _ => None,
    }
}

fn rational_value(data: &[u8], entry: &(u16, u16, u32, usize), endian: TiffEndian) -> Option<f64> {
    if entry.1 != 5 && entry.1 != 10 {
        return int_value(data, entry, endian);
    }
    let (num, den) = rational(data, entry.3, endian, entry.1 == 10)?;
    if den == 0.0 { None } else { Some(num / den) }
}

/// Parse basic EXIF metadata from JPEG files (camera, lens, exposure, time).
pub fn read_exif(src: &Path) -> ExifMeta {
    let mut meta = ExifMeta::default();
    let Ok(data) = fs::read(src) else { return meta };
    if data.len() < 4 || data[0] != 0xFF || data[1] != 0xD8 {
        return meta;
    }
    let mut pos = 2usize;
    let mut tiff_start = None;
    while pos + 4 <= data.len() {
        if data[pos] != 0xFF {
            pos += 1;
            continue;
        }
        let marker = data[pos + 1];
        if marker == 0xD9 || marker == 0xDA {
            break;
        }
        if marker == 0xD8 || (0xD0..=0xD7).contains(&marker) {
            pos += 2;
            continue;
        }
        let len = u16::from_be_bytes([data[pos + 2], data[pos + 3]]) as usize;
        if len < 2 || pos + 2 + len > data.len() {
            break;
        }
        if marker == 0xE1 && len >= 8 {
            let payload = &data[pos + 4..pos + 2 + len];
            if payload.starts_with(b"Exif\0\0") {
                tiff_start = Some(pos + 4 + 6);
                break;
            }
        }
        pos += 2 + len;
    }
    let Some(tiff_start) = tiff_start else { return meta };
    let endian = match data.get(tiff_start..tiff_start + 2) {
        Some(b"II") => TiffEndian::Little,
        Some(b"MM") => TiffEndian::Big,
        _ => return meta,
    };
    if read_u16(&data, tiff_start + 2, endian) != Some(42) {
        return meta;
    }
    let ifd0_offset = match read_u32(&data, tiff_start + 4, endian) {
        Some(v) => v as usize,
        None => return meta,
    };
    let mut entries = Vec::new();
    parse_ifd(&data, tiff_start, ifd0_offset, endian, &mut entries);
    meta.make = value_by_tag(&entries, 0x010F).and_then(|e| ascii_value(&data, e, endian));
    meta.model = value_by_tag(&entries, 0x0110).and_then(|e| ascii_value(&data, e, endian));
    meta.taken = value_by_tag(&entries, 0x0132).and_then(|e| ascii_value(&data, e, endian));

    if let Some(exif_ptr) = value_by_tag(&entries, 0x8769).and_then(|e| read_u32(&data, e.3, endian)) {
        let mut exif_entries = Vec::new();
        parse_ifd(&data, tiff_start, exif_ptr as usize, endian, &mut exif_entries);
        if let Some(taken) = value_by_tag(&exif_entries, 0x9003).and_then(|e| ascii_value(&data, e, endian)) {
            meta.taken = Some(taken);
        }
        meta.lens = value_by_tag(&exif_entries, 0xA434).and_then(|e| ascii_value(&data, e, endian));
        if let Some(seconds) = value_by_tag(&exif_entries, 0x829A).and_then(|e| rational_value(&data, e, endian)) {
            if seconds > 0.0 {
                if seconds < 1.0 {
                    meta.exposure = Some(format!("1/{} s", (1.0 / seconds).round() as i64));
                } else {
                    meta.exposure = Some(format!("{seconds:.1} s"));
                }
            }
        }
        if let Some(f) = value_by_tag(&exif_entries, 0x829D).and_then(|e| rational_value(&data, e, endian)) {
            if f > 0.0 {
                meta.aperture = Some(format!("f/{f:.1}"));
            }
        }
        if let Some(iso) = value_by_tag(&exif_entries, 0x8827).and_then(|e| int_value(&data, e, endian)) {
            meta.iso = Some(format!("{}", iso.round() as i64));
        }
        if let Some(focal) = value_by_tag(&exif_entries, 0x920A).and_then(|e| rational_value(&data, e, endian)) {
            if focal > 0.0 {
                meta.focal = Some(format!("{focal:.0} mm"));
            }
        }
    }
    meta
}

/// Produce a cached, rotated copy of an image for temporary viewer rotation.
pub fn rotated_image_path(src: &Path, quarter_turns: u8, cache_dir: &Path) -> Option<PathBuf> {
    let turns = quarter_turns % 4;
    if turns == 0 {
        return Some(src.to_path_buf());
    }
    let dir = cache_dir.join("rotated");
    fs::create_dir_all(&dir).ok()?;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    src.to_string_lossy().hash(&mut hasher);
    turns.hash(&mut hasher);
    if let Ok(metadata) = fs::metadata(src) {
        metadata.len().hash(&mut hasher);
        if let Ok(modified) = metadata.modified() {
            if let Ok(duration) = modified.duration_since(SystemTime::UNIX_EPOCH) {
                duration.as_secs().hash(&mut hasher);
            }
        }
    }
    let dest = dir.join(format!("{:016x}.png", hasher.finish()));
    if dest.is_file() {
        return Some(dest);
    }
    let image = image::DynamicImage::ImageRgba8(decode_image(src)?);
    let rotated = match turns {
        1 => image::imageops::rotate90(&image),
        2 => image::imageops::rotate180(&image),
        _ => image::imageops::rotate270(&image),
    };
    let tmp = dest.with_extension("tmp.png");
    rotated.save(&tmp).ok()?;
    let _ = fs::rename(&tmp, &dest);
    if dest.is_file() { Some(dest) } else { None }
}

#[cfg(test)]
mod meta_tests {
    use super::*;

    #[test]
    fn rotates_image_quarter_turns() {
        let dir = std::env::temp_dir().join("x-media-engine-rotate-test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let src = dir.join("src.png");
        let img = image::RgbImage::from_fn(4, 2, |x, y| image::Rgb([(x * 60) as u8, (y * 120) as u8, 10]));
        img.save(&src).unwrap();
        let rotated = rotated_image_path(&src, 1, &dir).unwrap();
        let dims = image::image_dimensions(&rotated).unwrap();
        assert_eq!(dims, (2, 4));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_synthetic_exif() {
        // Build minimal TIFF block with IFD0 + ExifIFD entries, wrapped in APP1.
        let mut tiff = Vec::new();
        tiff.extend_from_slice(b"II");
        tiff.extend_from_slice(&42u16.to_le_bytes());
        tiff.extend_from_slice(&8u32.to_le_bytes());
        // IFD0 at offset 8: 3 entries
        let ifd0_offset = 8usize;
        let entries: Vec<(u16, u16, u32, [u8; 4])> = vec![
            (0x010F, 2, 4, *b"Ac\0\0"),
            (0x0110, 2, 4, *b"X1\0\0"),
            (0x8769, 4, 1, [0u8; 4]),
        ];
        let ifd0_size = 2 + entries.len() * 12 + 4;
        let exif_offset = ifd0_offset + ifd0_size;
        let mut ifd0 = Vec::new();
        ifd0.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        for (tag, kind, count, value) in &entries {
            ifd0.extend_from_slice(&tag.to_le_bytes());
            ifd0.extend_from_slice(&kind.to_le_bytes());
            ifd0.extend_from_slice(&count.to_le_bytes());
            if *tag == 0x8769 {
                ifd0.extend_from_slice(&(exif_offset as u32).to_le_bytes());
            } else {
                ifd0.extend_from_slice(value);
            }
        }
        ifd0.extend_from_slice(&0u32.to_le_bytes());
        tiff.extend_from_slice(&ifd0);
        let exif_entries: Vec<(u16, u16, u32, u32)> = vec![
            (0x9003, 2, 20, 0),
            (0x829A, 5, 1, 0),
            (0x8827, 3, 1, 200),
        ];
        let exif_size = 2 + exif_entries.len() * 12 + 4;
        let strings_offset = exif_offset + exif_size;
        let date = b"2024:10:03 17:42:00\0";
        let rational_offset = strings_offset + date.len();
        let mut exif_ifd = Vec::new();
        exif_ifd.extend_from_slice(&(exif_entries.len() as u16).to_le_bytes());
        for (tag, kind, count, value) in &exif_entries {
            exif_ifd.extend_from_slice(&tag.to_le_bytes());
            exif_ifd.extend_from_slice(&kind.to_le_bytes());
            exif_ifd.extend_from_slice(&count.to_le_bytes());
            let encoded = match tag {
                0x9003 => (strings_offset as u32).to_le_bytes(),
                0x829A => (rational_offset as u32).to_le_bytes(),
                _ => {
                    let mut b = [0u8; 4];
                    let v = (*value as u16).to_le_bytes();
                    b[0] = v[0];
                    b[1] = v[1];
                    b
                }
            };
            exif_ifd.extend_from_slice(&encoded);
        }
        exif_ifd.extend_from_slice(&0u32.to_le_bytes());
        tiff.extend_from_slice(&exif_ifd);
        tiff.extend_from_slice(date);
        tiff.extend_from_slice(&1u32.to_le_bytes());
        tiff.extend_from_slice(&125u32.to_le_bytes());

        let mut app1 = Vec::new();
        app1.extend_from_slice(b"Exif\0\0");
        app1.extend_from_slice(&tiff);
        let mut jpeg = Vec::new();
        jpeg.extend_from_slice(&[0xFF, 0xD8]);
        jpeg.extend_from_slice(&[0xFF, 0xE1]);
        jpeg.extend_from_slice(&((app1.len() + 2) as u16).to_be_bytes());
        jpeg.extend_from_slice(&app1);
        jpeg.extend_from_slice(&[0xFF, 0xD9]);
        let path = std::env::temp_dir().join("x-media-engine-exif-test.jpg");
        fs::write(&path, &jpeg).unwrap();
        let meta = read_exif(&path);
        assert_eq!(meta.make.as_deref(), Some("Ac"));
        assert_eq!(meta.model.as_deref(), Some("X1"));
        assert_eq!(meta.iso.as_deref(), Some("200"));
        assert_eq!(meta.exposure.as_deref(), Some("1/125 s"));
        assert_eq!(meta.taken.as_deref(), Some("2024:10:03 17:42:00"));
        let _ = fs::remove_file(&path);
    }
}


#[cfg(test)]
mod video_tests {
    use super::*;

    #[test]
    fn ffmpeg_sidecar_probes_and_streams_frames() {
        if find_ffmpeg().is_none() {
            return;
        }
        let dir = std::env::temp_dir().join("x-media-engine-ffmpeg-test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let clip = dir.join("sample.mp4");
        let ffmpeg = find_ffmpeg().unwrap();
        let status = command_no_window(&ffmpeg.to_string_lossy())
            .args([
                "-y",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc=size=320x180:rate=24:duration=1",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=1",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                "-c:a",
                "aac",
                "-shortest",
            ])
            .arg(&clip)
            .status();
        if !status.map(|s| s.success()).unwrap_or(false) {
            let _ = fs::remove_dir_all(&dir);
            return;
        }
        let meta = probe_video_meta(&clip);
        assert_eq!(meta.width, Some(320));
        assert_eq!(meta.height, Some(180));
        assert!(meta.duration_ms.unwrap_or(0) >= 800);
        assert!(ensure_thumbnail(&clip, &dir, MediaKind::Video, 160).is_some());
        let playback = VideoPlayback::start(&clip, 320, 0.0, 24.0, 1.0).unwrap();
        assert_eq!(playback.width(), 320);
        assert!(playback.height() >= 180);
        let mut got_frame = false;
        for _ in 0..100 {
            if playback.sequence() > 0 {
                got_frame = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
        assert!(got_frame, "expected at least one decoded video frame");
        if let Some(frame) = playback.latest_frame() {
            assert_eq!(frame.len(), (playback.width() * playback.height() * 4) as usize);
        }
        let _ = fs::remove_dir_all(&dir);
    }
}


#[cfg(test)]
mod wic_tests {
    use super::*;

    #[test]
    fn decodes_png_through_platform_pipeline() {
        let dir = std::env::temp_dir().join("x-media-engine-wic-test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let src = dir.join("sample.png");
        image::RgbaImage::from_pixel(8, 6, image::Rgba([10, 20, 30, 255]))
            .save(&src)
            .unwrap();
        let decoded = decode_image(&src).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (8, 6));
        let _ = fs::remove_dir_all(&dir);
    }
}

#[derive(Clone, Debug, Default)]
pub struct VideoDetails {
    pub video_codec: Option<String>,
    pub fps: Option<f32>,
    pub bitrate_kbps: Option<u32>,
    pub audio_codec: Option<String>,
}

impl VideoDetails {
    pub fn is_empty(&self) -> bool {
        self.video_codec.is_none()
            && self.fps.is_none()
            && self.bitrate_kbps.is_none()
            && self.audio_codec.is_none()
    }
}

/// Probe video/audio stream codec, frame rate and bitrate via ffprobe.
pub fn probe_video_details(src: &Path) -> VideoDetails {
    let mut details = VideoDetails::default();
    let src_str = src.to_string_lossy().to_string();
    let Some(output) = run_ffprobe(&[
        "-v",
        "error",
        "-show_entries",
        "stream=codec_type,codec_name,avg_frame_rate,bit_rate",
        "-of",
        "csv=p=0",
        &src_str,
    ]) else {
        return details;
    };
    for line in output.lines() {
        let fields: Vec<&str> = line.split(',').collect();
        let kind = fields.first().copied().unwrap_or("").trim();
        let codec = fields.get(1).map(|s| s.trim().to_string()).filter(|s| !s.is_empty() && s != "N/A");
        match kind {
            "video" => {
                if details.video_codec.is_none() {
                    details.video_codec = codec;
                }
                if details.fps.is_none() {
                    if let Some(rate) = fields.get(2).map(|s| s.trim()) {
                        let mut parts = rate.split('/');
                        if let (Some(n), Some(d)) = (parts.next(), parts.next()) {
                            if let (Ok(n), Ok(d)) = (n.parse::<f32>(), d.parse::<f32>()) {
                                if d > 0.0 && n > 0.0 {
                                    details.fps = Some(n / d);
                                }
                            }
                        }
                    }
                }
                if details.bitrate_kbps.is_none() {
                    if let Some(bits) = fields
                        .iter()
                        .skip(2)
                        .find_map(|s| s.trim().parse::<u64>().ok())
                    {
                        if bits > 0 {
                            details.bitrate_kbps = Some((bits / 1000) as u32);
                        }
                    }
                }
            }
            "audio" => {
                if details.audio_codec.is_none() {
                    details.audio_codec = codec;
                }
            }
            _ => {}
        }
    }
    details
}

/// Grab a single BGRA frame at `seconds` (used for paused frame stepping).
pub fn grab_video_frame(src: &Path, seconds: f32, max_width: u32) -> Option<(u32, u32, Vec<u8>)> {
    let ffmpeg = find_ffmpeg()?;
    let meta = probe_video_meta(src);
    let src_w = meta.width.unwrap_or(1280).max(2);
    let src_h = meta.height.unwrap_or(720).max(2);
    let scale_w = (src_w.min(max_width.max(160)) & !1).max(2);
    let scale_h = (((src_h as f32 * scale_w as f32 / src_w as f32).round() as u32) & !1).max(2);
    let output = command_no_window(&ffmpeg.to_string_lossy())
        .arg("-ss")
        .arg(format!("{:.3}", seconds.max(0.0)))
        .arg("-i")
        .arg(src)
        .arg("-an")
        .arg("-frames:v")
        .arg("1")
        .arg("-vf")
        .arg(format!("scale={scale_w}:{scale_h}"))
        .arg("-f")
        .arg("rawvideo")
        .arg("-pix_fmt")
        .arg("bgra")
        .arg("-")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let expected = (scale_w as usize) * (scale_h as usize) * 4;
    if output.stdout.len() < expected {
        return None;
    }
    Some((scale_w, scale_h, output.stdout[..expected].to_vec()))
}
