use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKind {
    Image,
    Video,
    Audio,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Filter {
    #[default]
    All,
    Photo,
    Video,
    Live,
    Audio,
}

impl Filter {
    pub const ALL: [Filter; 5] = [
        Filter::All,
        Filter::Photo,
        Filter::Video,
        Filter::Live,
        Filter::Audio,
    ];
}

#[derive(Clone, Debug)]
pub struct MediaItem {
    pub path: PathBuf,
    pub name: String,
    pub kind: MediaKind,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub size: u64,
    /// File modification time as unix epoch milliseconds, when available.
    pub modified_ms: Option<u64>,
    /// Duration for audio / video media in milliseconds.
    pub duration_ms: Option<u64>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub live: bool,
    pub live_video: Option<PathBuf>,
    pub thumb: Option<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SortKey {
    #[default]
    Name,
    Modified,
    Size,
}

impl SortKey {
    pub const ALL: [SortKey; 3] = [SortKey::Name, SortKey::Modified, SortKey::Size];
}

impl MediaItem {
    pub fn aspect_ratio(&self) -> f32 {
        match self.kind {
            MediaKind::Image => {
                let w = self.width.unwrap_or(4).max(1) as f32;
                let h = self.height.unwrap_or(3).max(1) as f32;
                (w / h).clamp(0.28, 4.2)
            }
            MediaKind::Video => {
                if let (Some(w), Some(h)) = (self.width, self.height) {
                    if w > 0 && h > 0 {
                        (w as f32 / h as f32).clamp(0.3, 3.2)
                    } else {
                        16.0 / 9.0
                    }
                } else {
                    16.0 / 9.0
                }
            }
            MediaKind::Audio => 1.0,
        }
    }

    pub fn matches(&self, filter: Filter) -> bool {
        match filter {
            Filter::All => true,
            Filter::Photo => self.kind == MediaKind::Image && !self.live,
            Filter::Video => self.kind == MediaKind::Video,
            Filter::Live => self.live,
            Filter::Audio => self.kind == MediaKind::Audio,
        }
    }

    pub fn kind_label(&self) -> &'static str {
        if self.live {
            "LIVE"
        } else {
            match self.kind {
                MediaKind::Image => "IMG",
                MediaKind::Video => "VID",
                MediaKind::Audio => "AUD",
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct FolderListing {
    pub path: PathBuf,
    pub folders: Vec<String>,
    pub items: Vec<MediaItem>,
    pub ignored: usize,
    pub total_bytes: u64,
}

impl FolderListing {
    pub fn counts(&self) -> [usize; 5] {
        let mut counts = [0usize; 5];
        counts[0] = self.items.len();
        for item in &self.items {
            match item.kind {
                MediaKind::Image if item.live => counts[3] += 1,
                MediaKind::Image => counts[1] += 1,
                MediaKind::Video => counts[2] += 1,
                MediaKind::Audio => counts[4] += 1,
            }
        }
        counts
    }

    pub fn filtered_indices(&self, filter: Filter) -> Vec<usize> {
        self.visible_indices(filter, "", SortKey::Name, false)
    }

    /// Filter by media type and a case-insensitive filename substring, then sort.
    pub fn visible_indices(
        &self,
        filter: Filter,
        query: &str,
        sort: SortKey,
        descending: bool,
    ) -> Vec<usize> {
        let needle = query.trim().to_lowercase();
        let mut indices: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| {
                if !item.matches(filter) {
                    return false;
                }
                if needle.is_empty() {
                    return true;
                }
                item.name.to_lowercase().contains(&needle)
                    || item
                        .title
                        .as_deref()
                        .is_some_and(|value| value.to_lowercase().contains(&needle))
                    || item
                        .artist
                        .as_deref()
                        .is_some_and(|value| value.to_lowercase().contains(&needle))
                    || item
                        .album
                        .as_deref()
                        .is_some_and(|value| value.to_lowercase().contains(&needle))
            })
            .map(|(idx, _)| idx)
            .collect();
        indices.sort_by(|&a, &b| {
            let ia = &self.items[a];
            let ib = &self.items[b];
            let by_name = || ia.name.to_lowercase().cmp(&ib.name.to_lowercase());
            let ordering = match sort {
                SortKey::Name => by_name(),
                SortKey::Modified => ia
                    .modified_ms
                    .unwrap_or(0)
                    .cmp(&ib.modified_ms.unwrap_or(0))
                    .then_with(|| by_name()),
                SortKey::Size => ia.size.cmp(&ib.size).then_with(|| by_name()),
            };
            if descending { ordering.reverse() } else { ordering }
        });
        indices
    }
}

/// Extensions accepted by V1 (see PRD 3.11). Case-insensitive.
pub fn classify_extension(ext: &str) -> Option<MediaKind> {
    let ext = ext.to_ascii_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" | "png" | "webp" | "gif" | "avif" | "bmp" | "tiff" | "tif" | "heic"
        | "heif" => Some(MediaKind::Image),
        "mp4" | "m4v" | "mov" | "webm" | "mkv" => Some(MediaKind::Video),
        "mp3" | "wav" | "flac" | "m4a" | "aac" | "ogg" | "oga" | "opus" | "wma" | "ape"
        | "aiff" | "aif" => Some(MediaKind::Audio),
        _ => None,
    }
}

pub fn is_audio_file_extension(ext: &str) -> bool {
    classify_extension(ext) == Some(MediaKind::Audio)
}

/// Format a unix epoch timestamp in milliseconds as `YYYY-MM-DD HH:MM` (UTC).
pub fn format_epoch_ms(ms: u64) -> String {
    let secs = ms / 1000;
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let mut month = mp + if mp < 10 { 3 } else { -9 };
    if month <= 2 {
        year += 1;
    }
    if month < 1 {
        month = 1;
    }
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        year,
        month,
        day,
        rem / 3_600,
        (rem % 3_600) / 60
    )
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let value = bytes as f64;
    if value >= GB {
        format!("{:.1} GB", value / GB)
    } else if value >= MB {
        format!("{:.1} MB", value / MB)
    } else if value >= KB {
        format!("{:.0} KB", value / KB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_v1_formats_case_insensitively() {
        assert_eq!(classify_extension("JPG"), Some(MediaKind::Image));
        assert_eq!(classify_extension("heic"), Some(MediaKind::Image));
        assert_eq!(classify_extension("MOV"), Some(MediaKind::Video));
        assert_eq!(classify_extension("flac"), Some(MediaKind::Audio));
        assert_eq!(classify_extension("svg"), None);
        assert_eq!(classify_extension("cr2"), None);
    }

    #[test]
    fn formats_sizes() {
        assert_eq!(format_bytes(900), "900 B");
        assert_eq!(format_bytes(1536), "2 KB");
        assert_eq!(format_bytes(4_404_019), "4.2 MB");
    }

    fn item(name: &str, size: u64, modified_ms: Option<u64>) -> MediaItem {
        MediaItem {
            path: PathBuf::from(name),
            name: name.to_string(),
            kind: MediaKind::Image,
            width: Some(4),
            height: Some(3),
            size,
            modified_ms,
            duration_ms: None,
            title: None,
            artist: None,
            album: None,
            live: false,
            live_video: None,
            thumb: None,
        }
    }

    #[test]
    fn filters_by_type_name_and_sorts() {
        let listing = FolderListing {
            path: PathBuf::new(),
            folders: Vec::new(),
            items: vec![
                item("IMG_10.JPG", 300, Some(100)),
                item("img_2.jpg", 100, Some(300)),
                item("holiday.png", 200, Some(200)),
            ],
            ignored: 0,
            total_bytes: 600,
        };
        let names = listing.visible_indices(Filter::All, "", SortKey::Name, false);
        let ordered: Vec<_> = names.iter().map(|&i| listing.items[i].name.as_str()).collect();
        assert_eq!(ordered, vec!["holiday.png", "IMG_10.JPG", "img_2.jpg"]);

        let query = listing.visible_indices(Filter::Photo, "IMG_", SortKey::Name, true);
        let ordered: Vec<_> = query.iter().map(|&i| listing.items[i].name.as_str()).collect();
        assert_eq!(ordered, vec!["img_2.jpg", "IMG_10.JPG"]);

        let modified = listing.visible_indices(Filter::All, "", SortKey::Modified, true);
        let ordered: Vec<_> = modified.iter().map(|&i| listing.items[i].name.as_str()).collect();
        assert_eq!(ordered, vec!["img_2.jpg", "holiday.png", "IMG_10.JPG"]);

        let size = listing.visible_indices(Filter::All, "", SortKey::Size, true);
        let ordered: Vec<_> = size.iter().map(|&i| listing.items[i].name.as_str()).collect();
        assert_eq!(ordered, vec!["IMG_10.JPG", "holiday.png", "img_2.jpg"]);

        let mut song = item("track01.flac", 1000, Some(400));
        song.kind = MediaKind::Audio;
        song.title = Some("极光之后".into());
        song.artist = Some("LUNE".into());
        let listing = FolderListing {
            items: vec![song],
            ..listing
        };
        assert_eq!(listing.visible_indices(Filter::Audio, "极光", SortKey::Name, false), vec![0]);
        assert_eq!(listing.visible_indices(Filter::Audio, "lune", SortKey::Name, false), vec![0]);
    }

    #[test]
    fn formats_epoch_timestamp() {
        assert_eq!(format_epoch_ms(0), "1970-01-01 00:00");
        assert_eq!(format_epoch_ms(1_727_977_320_000), "2024-10-03 17:42");
    }
}
