use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    #[serde(default)]
    pub maximized: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PersistedState {
    #[serde(default)]
    pub bounds: Option<SavedBounds>,
    #[serde(default)]
    pub last_folder: Option<String>,
    #[serde(default)]
    pub recent: Vec<String>,
    #[serde(default)]
    pub filter: Option<String>,
    #[serde(default)]
    pub sort: Option<String>,
    #[serde(default)]
    pub sort_desc: bool,
    #[serde(default)]
    pub info_open: bool,
    #[serde(default)]
    pub locale: Option<String>,
    #[serde(default)]
    pub slideshow_secs: Option<u64>,
    #[serde(default)]
    pub restore_session: Option<bool>,
    #[serde(default)]
    pub play_mode: Option<String>,
    #[serde(default)]
    pub volume: Option<f32>,
    #[serde(default)]
    pub autoplay_next_video: Option<bool>,
    #[serde(default)]
    pub hover_live_preview: Option<bool>,
}

fn settings_path() -> PathBuf {
    x_media_engine::data_root().join("settings.json")
}

pub fn load() -> PersistedState {
    let path = settings_path();
    match fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
        Err(_) => PersistedState::default(),
    }
}

pub fn save(state: &PersistedState) {
    let path = settings_path();
    let Some(parent) = path.parent() else { return };
    if fs::create_dir_all(parent).is_err() {
        return;
    }
    let Ok(bytes) = serde_json::to_vec_pretty(state) else {
        return;
    };
    let tmp = path.with_extension("json.tmp");
    if fs::write(&tmp, bytes).is_ok() {
        let _ = fs::remove_file(&path);
        let _ = fs::rename(&tmp, &path);
    }
}
