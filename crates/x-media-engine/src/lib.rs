use std::collections::{HashMap, HashSet};
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::SystemTime;

use x_media_core::{MediaItem, MediaKind, FolderListing, classify_extension};

#[derive(Clone)]
struct RawItem {
    path: PathBuf,
    name: String,
    kind: MediaKind,
    width: Option<u32>,
    height: Option<u32>,
    size: u64,
    mtime: Option<SystemTime>,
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
        raw_items.push(RawItem {
            path: entry_path,
            name,
            kind,
            width,
            height,
            size,
            mtime: meta.modified().ok(),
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
    }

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
            live: live_indices.contains(&idx),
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

pub fn cache_root() -> PathBuf {
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(local).join("X Media").join("cache");
    }
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return PathBuf::from(appdata).join("X Media").join("cache");
    }
    std::env::temp_dir().join("x-media-cache")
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

fn find_ffmpeg() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("X_MEDIA_FFMPEG") {
        let p = PathBuf::from(path);
        if p.is_file() {
            return Some(p);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for rel in ["ffmpeg.exe", "bin/ffmpeg.exe", "vendor/ffmpeg/bin/ffmpeg.exe"] {
                let p = dir.join(rel);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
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
        MediaKind::Image => match image::open(src) {
            Ok(img) => {
                let thumb = img.thumbnail(max, max).to_rgb8();
                thumb.save(&tmp).is_ok()
            }
            Err(_) => false,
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
