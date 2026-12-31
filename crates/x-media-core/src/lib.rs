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
    pub live: bool,
    pub thumb: Option<PathBuf>,
}

impl MediaItem {
    pub fn aspect_ratio(&self) -> f32 {
        match self.kind {
            MediaKind::Image => {
                let w = self.width.unwrap_or(4).max(1) as f32;
                let h = self.height.unwrap_or(3).max(1) as f32;
                (w / h).clamp(0.28, 4.2)
            }
            MediaKind::Video => 16.0 / 9.0,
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
        self.items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.matches(filter))
            .map(|(idx, _)| idx)
            .collect()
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
}
