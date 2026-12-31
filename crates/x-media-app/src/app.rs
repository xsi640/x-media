use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, mpsc::{self, Receiver, Sender}};
use std::time::{Duration, Instant};

use gpui::{
    ClickEvent, ClipboardItem, Context, Div, ElementId, FocusHandle, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, ObjectFit, PathPromptOptions, ExternalPaths, Render,
    RenderImage, Stateful, Subscription, Window, WindowBounds, WindowControlArea, div, img,
    linear_color_stop, linear_gradient, prelude::*, px,
};
use x_media_core::{
    Filter, FolderListing, MediaItem, MediaKind, SortKey, format_bytes, format_epoch_ms,
};
use x_media_i18n::{
    Locale, Msg, APP_NAME, CURRENT_FOLDER, EMPTY_HINT, EMPTY_NO_FOLDER_HINT, EMPTY_NO_FOLDER_TITLE,
    EMPTY_TITLE, FILTER_ALL, FILTER_AUDIO, FILTER_LIVE, FILTER_PHOTO, FILTER_VIDEO, FOLDERS,
    ITEMS, NO_FOLDER_OPENED, READ_ONLY, RECENT, CLEAR_SEARCH, SEARCH_EMPTY, SEARCH_PLACEHOLDER,
    SORT_MODIFIED_NEW, SORT_MODIFIED_OLD, SORT_NAME, SORT_NAME_DESC, SORT_SIZE_LARGE,
    SORT_SIZE_SMALL, SUBFOLDERS, THEME_AURORA, TIP_DROP, TIP_OPEN, VIEWER_HINT, WINDOW_CLOSE,
    WINDOW_MAX, WINDOW_MIN, t,
};

use crate::{
    icons,
    media_keys::{MediaKey, MediaKeys},
    theme,
    storage::{PersistedState, SavedBounds},
};

const TITLEBAR_HEIGHT: f32 = 70.0;
const SIDEBAR_WIDE: f32 = 236.0;
const SIDEBAR_COMPACT: f32 = 64.0;
const HUD_IDLE: Duration = Duration::from_millis(2500);

fn filter_from_str(value: Option<&str>) -> Filter {
    match value {
        Some("photo") => Filter::Photo,
        Some("video") => Filter::Video,
        Some("live") => Filter::Live,
        Some("audio") => Filter::Audio,
        _ => Filter::All,
    }
}

fn filter_to_str(filter: Filter) -> &'static str {
    match filter {
        Filter::All => "all",
        Filter::Photo => "photo",
        Filter::Video => "video",
        Filter::Live => "live",
        Filter::Audio => "audio",
    }
}

fn sort_from_str(value: Option<&str>) -> SortKey {
    match value {
        Some("modified") => SortKey::Modified,
        Some("size") => SortKey::Size,
        _ => SortKey::Name,
    }
}

fn sort_to_str(sort: SortKey) -> &'static str {
    match sort {
        SortKey::Name => "name",
        SortKey::Modified => "modified",
        SortKey::Size => "size",
    }
}

fn format_duration(secs: f32) -> String {
    let total = secs.max(0.0).round() as u64;
    format!("{}:{:02}", total / 60, total % 60)
}

fn format_duration_ms(ms: Option<u64>) -> Option<String> {
    ms.map(|ms| format_duration(ms as f32 / 1000.0))
}

fn current_index_in_row(tiles: &[(usize, f32)], target: usize) -> bool {
    tiles.iter().any(|(idx, _)| *idx == target)
}

fn item_display_title(item: &MediaItem) -> String {
    if let Some(title) = item.title.as_ref().filter(|title| !title.trim().is_empty()) {
        return title.clone();
    }
    Path::new(&item.name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .map(|stem| stem.to_string())
        .unwrap_or_else(|| item.name.clone())
}

struct ThumbJob {
    generation: u64,
    path: PathBuf,
    kind: MediaKind,
}

struct ThumbResult {
    generation: u64,
    path: PathBuf,
    thumb: Option<PathBuf>,
    meta: x_media_engine::MediaMeta,
}

fn spawn_thumb_workers(cache_dir: PathBuf) -> (Sender<ThumbJob>, Receiver<ThumbResult>) {
    let (job_tx, job_rx) = mpsc::channel::<ThumbJob>();
    let (res_tx, res_rx) = mpsc::channel::<ThumbResult>();
    let job_rx = Arc::new(Mutex::new(job_rx));
    for _ in 0..4 {
        let job_rx = job_rx.clone();
        let res_tx = res_tx.clone();
        let cache_dir = cache_dir.clone();
        std::thread::spawn(move || {
            loop {
                let job = match job_rx.lock() {
                    Ok(rx) => rx.recv(),
                    Err(_) => break,
                };
                let Ok(job) = job else { break };
                let (thumb, meta) = match job.kind {
                    MediaKind::Image => {
                        let thumb =
                            x_media_engine::ensure_thumbnail(&job.path, &cache_dir, job.kind, 480);
                        let dims = x_media_engine::image_dimensions(&job.path);
                        let meta = x_media_engine::MediaMeta {
                            width: dims.map(|d| d.0),
                            height: dims.map(|d| d.1),
                            ..Default::default()
                        };
                        (thumb, meta)
                    }
                    MediaKind::Video => {
                        let thumb = x_media_engine::ensure_thumbnail(&job.path, &cache_dir, job.kind, 480);
                        let meta = x_media_engine::probe_video_meta(&job.path);
                        (thumb, meta)
                    }
                    MediaKind::Audio => {
                        let meta = x_media_engine::probe_audio_meta(&job.path, &cache_dir);
                        (meta.cover.clone(), meta)
                    }
                };
                let result = ThumbResult {
                    generation: job.generation,
                    path: job.path,
                    thumb,
                    meta,
                };
                if res_tx.send(result).is_err() {
                    break;
                }
            }
        });
    }
    (job_tx, res_rx)
}

#[derive(Clone)]
struct GridRow {
    height: f32,
    tiles: Vec<(usize, f32)>,
}

#[derive(Clone, Copy)]
struct ContextMenuState {
    index: usize,
    x: f32,
    y: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PlayMode {
    Sequence,
    RepeatAll,
    RepeatOne,
    Shuffle,
}

impl PlayMode {
    fn next(self) -> Self {
        match self {
            PlayMode::Sequence => PlayMode::RepeatAll,
            PlayMode::RepeatAll => PlayMode::RepeatOne,
            PlayMode::RepeatOne => PlayMode::Shuffle,
            PlayMode::Shuffle => PlayMode::Sequence,
        }
    }
    fn as_str(self) -> &'static str {
        match self {
            PlayMode::Sequence => "sequence",
            PlayMode::RepeatAll => "repeat_all",
            PlayMode::RepeatOne => "repeat_one",
            PlayMode::Shuffle => "shuffle",
        }
    }
    fn from_str(value: Option<&str>) -> Self {
        match value {
            Some("repeat_all") => PlayMode::RepeatAll,
            Some("repeat_one") => PlayMode::RepeatOne,
            Some("shuffle") => PlayMode::Shuffle,
            _ => PlayMode::Sequence,
        }
    }
    fn label(self, zh: bool) -> &'static str {
        match (self, zh) {
            (PlayMode::Sequence, true) => "顺序",
            (PlayMode::Sequence, false) => "Sequence",
            (PlayMode::RepeatAll, true) => "列表循环",
            (PlayMode::RepeatAll, false) => "Repeat all",
            (PlayMode::RepeatOne, true) => "单曲循环",
            (PlayMode::RepeatOne, false) => "Repeat one",
            (PlayMode::Shuffle, true) => "随机",
            (PlayMode::Shuffle, false) => "Shuffle",
        }
    }
}

#[derive(Clone, Copy)]
enum CommandAction {
    OpenFolder,
    OpenFile,
    Reload,
    Immersive,
    Filter(Filter),
    CycleSort,
    Settings,
    Slideshow,
    ToggleInfo,
    CloseViewer,
    Maximize,
    CloseNowPlaying,
    Shortcuts,
}

pub struct XMediaApp {
    root: Option<PathBuf>,
    current: Option<PathBuf>,
    listing: FolderListing,
    filter: Filter,
    sort: SortKey,
    sort_desc: bool,
    query: String,
    search_focus: bool,
    history: Vec<PathBuf>,
    history_pos: usize,
    recent: Vec<PathBuf>,
    locale: Locale,
    background: Arc<RenderImage>,
    focus: FocusHandle,
    generation: u64,
    job_tx: Sender<ThumbJob>,
    res_rx: Receiver<ThumbResult>,
    viewer: Option<usize>,
    immersive: bool,
    viewer_maximized: bool,
    viewer_zoom: f32,
    viewer_pan: (f32, f32),
    viewer_drag_last: Option<(f32, f32)>,
    viewer_exif: x_media_engine::ExifMeta,
    viewer_video_details: x_media_engine::VideoDetails,
    viewer_source: Option<PathBuf>,
    viewer_rotation: u8,
    viewer_rotated_path: Option<(PathBuf, u8, PathBuf)>,
    info_open: bool,
    slideshow: bool,
    slideshow_paused: bool,
    last_slide: Instant,
    focused_item: Option<PathBuf>,
    hovered_tile: Option<usize>,
    restore_session: bool,
    context_menu: Option<ContextMenuState>,
    settings_open: bool,
    settings_status: Option<String>,
    shortcuts_open: bool,
    slideshow_secs: u64,
    command_open: bool,
    command_query: String,
    command_selected: usize,
    toast: Option<(String, Instant)>,
    video_playback: Option<x_media_engine::VideoPlayback>,
    video_frame_seq: u64,
    video_frame_image: Option<Arc<RenderImage>>,
    video_playing: bool,
    video_position: f32,
    video_duration: f32,
    video_error: Option<String>,
    video_controls_visible: bool,
    video_just_finished: bool,
    video_speed: f32,
    live_hover_started: Option<Instant>,
    autoplay_next_video: bool,
    hover_live_preview: bool,
    play_mode: PlayMode,
    volume: f32,
    muted: bool,
    np_handled_finished: bool,
    audio: x_media_engine::AudioHost,
    media_keys: MediaKeys,
    now_playing: Option<usize>,
    np_maximized: bool,
    np_state: x_media_engine::PlaybackState,
    height: f32,
    last_bounds: Option<SavedBounds>,
    bounds_dirty: bool,
    bounds_changed: Instant,
    hud_visible: bool,
    last_activity: Instant,
    error: Option<String>,
    width: f32,
    _subscriptions: Vec<Subscription>,
}

impl XMediaApp {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        initial: Option<PathBuf>,
        restore_view: bool,
        stored: PersistedState,
        background: Arc<RenderImage>,
    ) -> Self {
        let focus = cx.focus_handle();
        let (job_tx, res_rx) = spawn_thumb_workers(x_media_engine::cache_root());
        let width = f32::from(window.viewport_size().width).max(1.0);
        let height = f32::from(window.viewport_size().height).max(1.0);
        let recent = stored
            .recent
            .iter()
            .map(PathBuf::from)
            .filter(|path| path.is_dir())
            .collect();
        let last_bounds = stored.bounds.clone();
        let stored_filter = stored.filter.clone();
        let stored_sort = stored.sort.clone();
        let stored_sort_desc = stored.sort_desc;
        let stored_info_open = stored.info_open;
        let stored_locale = stored.locale.clone();
        let stored_slideshow_secs = stored.slideshow_secs.unwrap_or(5).clamp(3, 8);
        let play_mode = PlayMode::from_str(stored.play_mode.as_deref());
        let volume = stored.volume.unwrap_or(0.8).clamp(0.0, 1.0);
        let autoplay_next_video = stored.autoplay_next_video.unwrap_or(false);
        let hover_live_preview = stored.hover_live_preview.unwrap_or(true);
        let locale = match stored_locale.as_deref() {
            Some("en") => Locale::EnUs,
            Some("zh") => Locale::ZhCn,
            _ => Locale::detect_system(),
        };
        let mut app = Self {
            root: None,
            current: None,
            listing: FolderListing::default(),
            filter: Filter::All,
            sort: SortKey::Name,
            sort_desc: false,
            query: String::new(),
            search_focus: false,
            history: Vec::new(),
            history_pos: 0,
            recent,
            locale,
            background,
            focus: focus.clone(),
            generation: 0,
            job_tx,
            res_rx,
            viewer: None,
            immersive: false,
            viewer_maximized: false,
            viewer_zoom: 1.0,
            viewer_pan: (0.0, 0.0),
            viewer_drag_last: None,
            viewer_exif: x_media_engine::ExifMeta::default(),
            viewer_video_details: x_media_engine::VideoDetails::default(),
            viewer_source: None,
            viewer_rotation: 0,
            viewer_rotated_path: None,
            info_open: false,
            slideshow: false,
            slideshow_paused: false,
            last_slide: Instant::now(),
            focused_item: None,
            hovered_tile: None,
            restore_session: stored.restore_session.unwrap_or(true),
            context_menu: None,
            settings_open: false,
            settings_status: None,
            shortcuts_open: false,
            slideshow_secs: stored_slideshow_secs,
            command_open: false,
            command_query: String::new(),
            command_selected: 0,
            toast: None,
            video_playback: None,
            video_frame_seq: 0,
            video_frame_image: None,
            video_playing: false,
            video_position: 0.0,
            video_duration: 0.0,
            video_error: None,
            video_controls_visible: true,
            video_just_finished: false,
            video_speed: 1.0,
            live_hover_started: None,
            autoplay_next_video,
            hover_live_preview,
            play_mode,
            volume,
            muted: false,
            np_handled_finished: false,
            audio: x_media_engine::AudioHost::new(),
            media_keys: MediaKeys::start(),
            now_playing: None,
            np_maximized: false,
            np_state: x_media_engine::PlaybackState::default(),
            height,
            last_bounds,
            bounds_dirty: false,
            bounds_changed: Instant::now(),
            hud_visible: true,
            last_activity: Instant::now(),
            error: None,
            width,
            _subscriptions: Vec::new(),
        };

        let bounds_subscription = cx.observe_window_bounds(window, |this, window, cx| {
            let size = window.viewport_size();
            let new_width = f32::from(size.width);
            let new_height = f32::from(size.height);
            this.track_window_bounds(window, true);
            if (new_width > 0.0 && (this.width - new_width).abs() > 0.5)
                || (new_height > 0.0 && (this.height - new_height).abs() > 0.5)
            {
                this.width = new_width;
                this.height = new_height;
                cx.notify();
            }
        });
        app._subscriptions.push(bounds_subscription);
        app.audio.set_volume(app.volume);
        app.info_open = stored_info_open;

        if let Some(path) = initial.filter(|path| path.is_dir()) {
            app.open_root(path, cx);
            if restore_view {
                app.filter = filter_from_str(stored_filter.as_deref());
                app.sort = sort_from_str(stored_sort.as_deref());
                app.sort_desc = stored_sort_desc;
                cx.notify();
            }
        }
        app.track_window_bounds(window, false);

        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(40))
                    .await;
                let updated = this.update(cx, |app, cx| {
                    let mut changed = app.poll_thumbs();
                    if app.poll_hud() {
                        changed = true;
                    }
                    if app.poll_slideshow() {
                        changed = true;
                    }
                    while let Some(key) = app.media_keys.try_recv() {
                        app.handle_media_key(key, cx);
                        changed = true;
                    }
                    if app.poll_audio() {
                        changed = true;
                        if app.np_state.finished && !app.np_handled_finished && app.now_playing.is_some() {
                            app.np_handled_finished = true;
                            app.advance_audio_after_end(cx);
                            changed = true;
                        } else if !app.np_state.finished {
                            app.np_handled_finished = false;
                        }
                    }
                    if app.poll_video() {
                        changed = true;
                    }
                    if app.video_just_finished {
                        app.video_just_finished = false;
                        if app.autoplay_next_video {
                            app.advance_video_after_end(cx);
                        }
                        changed = true;
                    }
                    if app.poll_live_hover() {
                        changed = true;
                    }
                    if app.bounds_dirty
                        && app.bounds_changed.elapsed() >= Duration::from_millis(500)
                    {
                        app.save_settings();
                    }
                    if let Some((_, shown_at)) = &app.toast {
                        if shown_at.elapsed() >= Duration::from_millis(2200) {
                            app.toast = None;
                            changed = true;
                        }
                    }
                    if changed {
                        cx.notify();
                    }
                });
                if updated.is_err() {
                    return;
                }
            }
        })
        .detach();

        window.focus(&focus, cx);
        app
    }

    fn open_root(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let path = path.canonicalize().unwrap_or(path);
        self.root = Some(path.clone());
        self.history.clear();
        self.history_pos = 0;
        self.navigate_inner(path, true, true, cx);
    }

    fn navigate(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.navigate_inner(path, true, true, cx);
    }

    fn navigate_inner(
        &mut self,
        path: PathBuf,
        record_history: bool,
        reset_view: bool,
        cx: &mut Context<Self>,
    ) {
        match x_media_engine::read_folder(&path) {
            Ok(listing) => {
                if record_history {
                    if self.history_pos + 1 < self.history.len() {
                        self.history.truncate(self.history_pos + 1);
                    }
                    if self.history.last() != Some(&path) {
                        self.history.push(path.clone());
                    }
                    self.history_pos = self.history.len().saturating_sub(1);
                }
                self.recent.retain(|item| item != &path);
                self.recent.insert(0, path.clone());
                self.recent.truncate(8);
                self.loading_guard();
                self.current = Some(path);
                self.listing = listing;
                if reset_view {
                    self.filter = Filter::All;
                    self.query.clear();
                    self.search_focus = false;
                }
                self.viewer = None;
                self.viewer_maximized = false;
                self.slideshow = false;
                self.slideshow_paused = false;
                self.now_playing = None;
                self.np_maximized = false;
                self.audio.stop();
                self.stop_video();
                self.focused_item = None;
                self.hovered_tile = None;
                self.context_menu = None;
                self.error = None;
                self.generation += 1;
                let generation = self.generation;
                let jobs: Vec<(PathBuf, MediaKind)> = self
                    .listing
                    .items
                    .iter()
                    .map(|item| (item.path.clone(), item.kind))
                    .collect();
                for (path, kind) in jobs {
                    let _ = self.job_tx.send(ThumbJob {
                        generation,
                        path,
                        kind,
                    });
                }
                self.save_settings();
            }
            Err(err) => {
                self.error = Some(err);
            }
        }
        cx.notify();
    }

    fn can_back(&self) -> bool {
        self.history_pos > 0
    }

    fn can_forward(&self) -> bool {
        self.history_pos + 1 < self.history.len()
    }

    fn go_back(&mut self, cx: &mut Context<Self>) {
        if !self.can_back() {
            return;
        }
        self.history_pos -= 1;
        let path = self.history[self.history_pos].clone();
        self.navigate_inner(path, false, true, cx);
    }

    fn go_forward(&mut self, cx: &mut Context<Self>) {
        if !self.can_forward() {
            return;
        }
        self.history_pos += 1;
        let path = self.history[self.history_pos].clone();
        self.navigate_inner(path, false, true, cx);
    }

    fn visible_indices(&self) -> Vec<usize> {
        self.listing
            .visible_indices(self.filter, &self.query, self.sort, self.sort_desc)
    }

    fn all_image_indices(&self) -> Vec<usize> {
        self.listing
            .visible_indices(Filter::All, "", self.sort, self.sort_desc)
            .into_iter()
            .filter(|&idx| self.listing.items[idx].kind == MediaKind::Image)
            .collect()
    }

    fn viewer_sequence(&self) -> Vec<usize> {
        if self.slideshow {
            self.all_image_indices()
        } else {
            self.visible_indices()
                .into_iter()
                .filter(|&idx| {
                    matches!(
                        self.listing.items[idx].kind,
                        MediaKind::Image | MediaKind::Video
                    )
                })
                .collect()
        }
    }

    fn current_grid_rows(&self, visible: &[usize]) -> Vec<GridRow> {
        if self.immersive {
            let avail = (self.width - 28.0).max(180.0);
            self.build_rows(visible, avail, 152.0, 8.0)
        } else {
            let sidebar = if self.width < 1180.0 {
                SIDEBAR_COMPACT
            } else {
                SIDEBAR_WIDE
            };
            let avail = (self.width - sidebar - 12.0 - 26.0 - 22.0).max(160.0);
            self.build_rows(visible, avail, 150.0, 7.0)
        }
    }

    fn move_grid_focus(&mut self, dx: i32, dy: i32, cx: &mut Context<Self>) {
        let visible = self.visible_indices();
        if visible.is_empty() {
            return;
        }
        let rows = self.current_grid_rows(&visible);
        let flat: Vec<usize> = rows
            .iter()
            .flat_map(|row| row.tiles.iter().map(|(idx, _)| *idx))
            .collect();
        if flat.is_empty() {
            return;
        }
        let current = self.focused_item.as_ref().and_then(|path| {
            flat.iter()
                .copied()
                .find(|&idx| self.listing.items.get(idx).map(|item| &item.path) == Some(path))
        });
        let next_idx = match current {
            None => flat[0],
            Some(current) => {
                if dx != 0 {
                    let pos = flat.iter().position(|&idx| idx == current).unwrap_or(0) as i32;
                    let next_pos = (pos + dx).clamp(0, flat.len() as i32 - 1) as usize;
                    flat[next_pos]
                } else {
                    let mut row_start = 0usize;
                    let mut found = (0usize, 0usize);
                    for (row_i, row) in rows.iter().enumerate() {
                        let len = row.tiles.len();
                        if current_index_in_row(&row.tiles, current) {
                            found = (row_i, 0);
                            break;
                        }
                        row_start += len;
                    }
                    let (row_i, _) = found;
                    let col = flat
                        .iter()
                        .position(|&idx| idx == current)
                        .map(|pos| pos.saturating_sub(row_start))
                        .unwrap_or(0);
                    let target_row = (row_i as i32 + dy).clamp(0, rows.len() as i32 - 1) as usize;
                    let mut offset = 0usize;
                    for row in rows.iter().take(target_row) {
                        offset += row.tiles.len();
                    }
                    let target_len = rows.get(target_row).map(|r| r.tiles.len()).unwrap_or(0);
                    if target_len == 0 {
                        current
                    } else {
                        flat[offset + col.min(target_len - 1)]
                    }
                }
            }
        };
        if let Some(item) = self.listing.items.get(next_idx) {
            self.focused_item = Some(item.path.clone());
            cx.notify();
        }
    }

    fn open_focused_item(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.focused_item.clone() else { return };
        let Some(index) = self
            .listing
            .items
            .iter()
            .position(|item| item.path == path)
        else {
            return;
        };
        let Some(item) = self.listing.items.get(index) else { return };
        match item.kind {
            MediaKind::Image | MediaKind::Video => self.open_item(index, window, cx),
            MediaKind::Audio => self.open_audio(index, window, cx),
        }
    }

    fn poll_slideshow(&mut self) -> bool {
        if !self.slideshow
            || self.slideshow_paused
            || self.last_slide.elapsed() < Duration::from_secs(self.slideshow_secs)
        {
            return false;
        }
        let seq = self.all_image_indices();
        if seq.is_empty() {
            self.slideshow = false;
            return true;
        }
        let current = self.viewer.unwrap_or(seq[0]);
        let next_pos = seq
            .iter()
            .position(|&idx| idx == current)
            .map(|pos| (pos + 1) % seq.len())
            .unwrap_or(0);
        self.viewer = Some(seq[next_pos]);
        self.last_slide = Instant::now();
        true
    }

    fn toggle_slideshow(&mut self, cx: &mut Context<Self>) {
        if self.viewer.is_none() || self.viewer_maximized {
            return;
        }
        if self.slideshow {
            self.slideshow = false;
            self.slideshow_paused = false;
        } else {
            let seq = self.all_image_indices();
            if seq.is_empty() {
                return;
            }
            if !seq.contains(&self.viewer.unwrap_or(0)) {
                self.viewer = Some(seq[0]);
            }
            self.viewer_maximized = false;
            self.stop_video();
            self.audio.stop();
            self.slideshow = true;
            self.slideshow_paused = false;
            self.last_slide = Instant::now();
        }
        cx.notify();
    }

    fn viewer_available_size(&self, item: &MediaItem) -> (f32, f32) {
        let _ = item;
        let chrome_hidden = self.immersive || self.viewer_maximized || self.np_maximized;
        let workspace_h = self.height - if chrome_hidden { 0.0 } else { TITLEBAR_HEIGHT };
        let usable_w =
            (self.width - 52.0 - if self.info_open { 310.0 } else { 0.0 }).max(80.0);
        let usable_h = (workspace_h - 64.0 - 26.0 - 72.0).max(80.0);
        (usable_w, usable_h)
    }

    fn viewer_fit_size(&self, item: &MediaItem) -> (f32, f32, f32, f32) {
        let (usable_w, usable_h) = self.viewer_available_size(item);
        let img_w = item.width.unwrap_or(1600).max(1) as f32;
        let img_h = item.height.unwrap_or(1200).max(1) as f32;
        let scale = (usable_w / img_w).min(usable_h / img_h);
        (img_w * scale, img_h * scale, img_w, img_h)
    }

    fn rotate_viewer(&mut self, delta: i32, cx: &mut Context<Self>) {
        let Some(index) = self.viewer else { return };
        let Some(item) = self.listing.items.get(index) else { return };
        if item.kind != MediaKind::Image {
            return;
        }
        let source = self
            .viewer_source
            .clone()
            .unwrap_or_else(|| item.path.clone());
        self.viewer_rotation = ((self.viewer_rotation as i32 + delta).rem_euclid(4)) as u8;
        if self.viewer_rotation == 0 {
            self.viewer_rotated_path = None;
        } else if let Some(path) = x_media_engine::rotated_image_path(
            &source,
            self.viewer_rotation,
            &x_media_engine::cache_root(),
        ) {
            self.viewer_rotated_path = Some((source, self.viewer_rotation, path));
        }
        cx.notify();
    }

    fn viewer_zoom_by(&mut self, factor: f32, cx: &mut Context<Self>) {
        self.viewer_zoom = (self.viewer_zoom * factor).clamp(0.25, 8.0);
        if self.viewer_zoom <= 1.0 {
            self.viewer_pan = (0.0, 0.0);
        }
        cx.notify();
    }

    fn handle_drop(
        &mut self,
        paths: &[PathBuf],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(first) = paths.first() else { return };
        self.open_path(first.clone(), cx);
        window.focus(&self.focus, cx);
    }

    fn sort_label(&self) -> &'static str {
        let loc = self.locale;
        let msg = match (self.sort, self.sort_desc) {
            (SortKey::Name, false) => SORT_NAME,
            (SortKey::Name, true) => SORT_NAME_DESC,
            (SortKey::Modified, true) => SORT_MODIFIED_NEW,
            (SortKey::Modified, false) => SORT_MODIFIED_OLD,
            (SortKey::Size, true) => SORT_SIZE_LARGE,
            (SortKey::Size, false) => SORT_SIZE_SMALL,
        };
        t(loc, msg)
    }

    fn cycle_sort(&mut self, cx: &mut Context<Self>) {
        let (next, desc) = match (self.sort, self.sort_desc) {
            (SortKey::Name, false) => (SortKey::Name, true),
            (SortKey::Name, true) => (SortKey::Modified, true),
            (SortKey::Modified, true) => (SortKey::Modified, false),
            (SortKey::Modified, false) => (SortKey::Size, true),
            (SortKey::Size, true) => (SortKey::Size, false),
            (SortKey::Size, false) => (SortKey::Name, false),
        };
        self.sort = next;
        self.sort_desc = desc;
        self.save_settings();
        cx.notify();
    }

    fn loading_guard(&mut self) {}

    fn stop_video(&mut self) {
        self.video_playback = None;
        self.video_frame_seq = 0;
        self.video_frame_image = None;
        self.video_playing = false;
        self.video_position = 0.0;
        self.video_duration = 0.0;
        self.video_error = None;
        self.video_controls_visible = true;
        self.video_just_finished = false;
        self.video_speed = 1.0;
        self.live_hover_started = None;
    }

    fn start_video_playback(&mut self, path: PathBuf, start_secs: f32) {
        self.video_playback = None;
        self.video_frame_seq = 0;
        self.video_frame_image = None;
        self.video_position = start_secs;
        self.video_playing = false;
        self.video_error = None;
        self.video_controls_visible = true;
        self.video_just_finished = false;
        self.last_activity = Instant::now();
        match x_media_engine::VideoPlayback::start(&path, 960, start_secs, 24.0, self.video_speed) {
            Ok(playback) => {
                self.video_duration = playback
                    .duration_ms()
                    .unwrap_or((self.video_duration * 1000.0) as u64)
                    as f32
                    / 1000.0;
                self.video_playback = Some(playback);
                self.video_playing = true;
                if self.video_speed == 1.0 {
                    self.audio.play(path);
                    if start_secs > 0.05 {
                        self.audio.seek(start_secs as f64);
                    }
                } else {
                    self.audio.stop();
                }
            }
            Err(err) => {
                self.video_error = Some(err);
            }
        }
    }

    fn cycle_video_speed(&mut self, cx: &mut Context<Self>) {
        self.video_speed = match self.video_speed {
            s if s < 0.75 => 1.0,
            s if s < 1.25 => 1.5,
            s if s < 1.75 => 2.0,
            _ => 0.5,
        };
        if let Some(index) = self.viewer {
            if let Some(item) = self.listing.items.get(index) {
                if item.kind == MediaKind::Video && self.video_playing {
                    let position = self
                        .video_playback
                        .as_ref()
                        .map(|playback| playback.position_secs())
                        .unwrap_or(self.video_position);
                    let path = item.path.clone();
                    self.start_video_playback(path, position);
                }
            }
        }
        self.video_controls_visible = true;
        self.last_activity = Instant::now();
        cx.notify();
    }

    fn toggle_video_pause(&mut self, cx: &mut Context<Self>) {
        self.video_controls_visible = true;
        self.last_activity = Instant::now();
        let Some(index) = self.viewer else { return };
        let Some(item) = self.listing.items.get(index) else { return };
        if item.kind != MediaKind::Video {
            return;
        }
        let path = item.path.clone();
        if self.video_playing {
            let pos = self
                .video_playback
                .as_ref()
                .map(|playback| playback.position_secs())
                .unwrap_or(self.video_position);
            self.video_position = pos;
            self.video_playback = None;
            self.video_playing = false;
            self.audio.stop();
        } else if self.video_error.is_none() || self.video_frame_image.is_some() {
            let at_end = self.video_duration > 0.0
                && self.video_position >= self.video_duration - 0.2;
            let resume = if at_end {
                0.0
            } else {
                self.video_position.max(0.0)
            };
            self.start_video_playback(path, resume);
        }
        cx.notify();
    }

    fn toggle_live_playback(&mut self, cx: &mut Context<Self>) {
        let Some(index) = self.viewer else { return };
        let Some(item) = self.listing.items.get(index) else { return };
        if !item.live {
            return;
        }
        let Some(video_path) = item.live_video.clone() else { return };
        if self.video_playback.is_some() && self.video_playing {
            self.stop_video();
            self.audio.stop();
            cx.notify();
            return;
        }
        self.video_duration = item.duration_ms.unwrap_or(0) as f32 / 1000.0;
        self.start_video_playback(video_path, 0.0);
        cx.notify();
    }

    fn poll_video(&mut self) -> bool {
        let Some(playback) = self.video_playback.as_ref() else {
            return false;
        };
        let mut changed = false;
        let sequence = playback.sequence();
        if sequence != self.video_frame_seq {
            if let Some(frame) = playback.latest_frame() {
                let width = playback.width();
                let height = playback.height();
                if let Some(buffer) = image::RgbaImage::from_raw(width, height, frame) {
                    let render = RenderImage::new(vec![image::Frame::new(buffer)]);
                    self.video_frame_image = Some(Arc::new(render));
                    self.video_frame_seq = sequence;
                    changed = true;
                }
            }
        }
        let position = playback.position_secs();
        if (position - self.video_position).abs() > 0.04 {
            self.video_position = position;
            changed = true;
        }
        let finished = playback.is_finished();
        let error = playback.error();
        if finished {
            self.video_playing = false;
            self.video_just_finished = true;
            if let Some(err) = error {
                self.video_error = Some(err);
            }
            self.video_playback = None;
            self.audio.stop();
            changed = true;
        }
        changed
    }

    fn open_with_system(&mut self, path: &Path, cx: &mut Context<Self>) {
        self.context_menu = None;
        #[cfg(windows)]
        {
            let _ = Command::new("cmd")
                .arg("/C")
                .arg("start")
                .arg("")
                .arg(path)
                .spawn();
        }
        #[cfg(not(windows))]
        {
            let _ = Command::new("xdg-open").arg(path).spawn();
        }
        cx.notify();
    }

    fn reveal_in_explorer(&mut self, path: &Path, cx: &mut Context<Self>) {
        self.context_menu = None;
        #[cfg(windows)]
        {
            let _ = Command::new("explorer")
                .arg(format!("/select,{}", path.display()))
                .spawn();
        }
        #[cfg(not(windows))]
        {
            if let Some(parent) = path.parent() {
                let _ = Command::new("xdg-open").arg(parent).spawn();
            }
        }
        let zh = self.locale == Locale::ZhCn;
        self.notify_toast(
            if zh { "已在资源管理器中显示" } else { "Revealed in Explorer" },
            cx,
        );
    }

    fn copy_item_path(&mut self, path: &Path, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(path.to_string_lossy().to_string()));
        self.context_menu = None;
        let zh = self.locale == Locale::ZhCn;
        self.notify_toast(if zh { "路径已复制" } else { "Path copied" }, cx);
    }

    fn poll_audio(&mut self) -> bool {
        let state = self.audio.state();
        let changed = (state.position - self.np_state.position).abs() > 0.01
            || (state.duration - self.np_state.duration).abs() > 0.01
            || state.playing != self.np_state.playing
            || state.paused != self.np_state.paused
            || state.finished != self.np_state.finished
            || state.error != self.np_state.error
            || state.path != self.np_state.path;
        if changed {
            self.np_state = state;
        }
        changed
    }

    fn audio_sequence(&self) -> Vec<usize> {
        self.listing
            .visible_indices(Filter::Audio, "", self.sort, self.sort_desc)
    }

    fn open_audio(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self.listing.items.get(index) else { return };
        if item.kind != MediaKind::Audio {
            return;
        }
        self.context_menu = None;
        self.viewer = None;
        self.viewer_maximized = false;
        self.slideshow = false;
        self.now_playing = Some(index);
        self.np_handled_finished = false;
        self.audio.play(item.path.clone());
        self.np_state = x_media_engine::PlaybackState::default();
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn start_audio_index(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(item) = self.listing.items.get(index) else { return };
        if item.kind != MediaKind::Audio {
            return;
        }
        self.context_menu = None;
        self.viewer = None;
        self.viewer_maximized = false;
        self.slideshow = false;
        self.now_playing = Some(index);
        self.np_handled_finished = false;
        self.audio.play(item.path.clone());
        self.np_state = x_media_engine::PlaybackState::default();
        cx.notify();
    }

    fn step_video_frame(&mut self, delta: i32, cx: &mut Context<Self>) {
        let Some(index) = self.viewer else { return };
        let Some(item) = self.listing.items.get(index) else { return };
        if item.kind != MediaKind::Video {
            return;
        }
        let path = item.path.clone();
        if self.video_playing || self.video_playback.is_some() {
            self.video_playing = false;
            self.video_playback = None;
            self.audio.stop();
        }
        let duration = self
            .video_duration
            .max(item.duration_ms.unwrap_or(0) as f32 / 1000.0);
        let target = (self.video_position + delta as f32 / 24.0).clamp(0.0, duration.max(0.0));
        if let Some((width, height, frame)) =
            x_media_engine::grab_video_frame(&path, target, 960)
        {
            if let Some(buffer) = image::RgbaImage::from_raw(width, height, frame) {
                let render = RenderImage::new(vec![image::Frame::new(buffer)]);
                self.video_frame_image = Some(Arc::new(render));
            }
        }
        self.video_position = target;
        self.video_controls_visible = true;
        self.last_activity = Instant::now();
        cx.notify();
    }

    fn handle_media_key(&mut self, key: MediaKey, cx: &mut Context<Self>) {
        match key {
            MediaKey::PlayPause => {
                if self.now_playing.is_some() {
                    self.audio.toggle_pause();
                } else if let Some(index) = self.viewer {
                    if let Some(item) = self.listing.items.get(index) {
                        if item.kind == MediaKind::Video {
                            self.toggle_video_pause(cx);
                        } else if item.live {
                            self.toggle_live_playback(cx);
                        }
                    }
                }
            }
            MediaKey::Next | MediaKey::Prev => {
                if self.now_playing.is_some() {
                    let delta = if matches!(key, MediaKey::Next) { 1 } else { -1 };
                    self.np_step_inner(delta, cx);
                }
            }
            MediaKey::Stop => {
                if self.now_playing.is_some() {
                    self.now_playing = None;
                    self.np_maximized = false;
                    self.audio.stop();
                }
            }
        }
    }

    fn np_step_inner(&mut self, delta: isize, cx: &mut Context<Self>) {
        let Some(current) = self.now_playing else { return };
        let seq = self.audio_sequence();
        if seq.is_empty() {
            return;
        }
        let pos = seq.iter().position(|&idx| idx == current).unwrap_or(0) as isize;
        let next = (pos + delta).rem_euclid(seq.len() as isize) as usize;
        self.start_audio_index(seq[next], cx);
    }

    fn advance_audio_after_end(&mut self, cx: &mut Context<Self>) {
        let Some(current) = self.now_playing else { return };
        let seq = self.audio_sequence();
        if seq.is_empty() {
            return;
        }
        let next_index = match self.play_mode {
            PlayMode::RepeatOne => current,
            PlayMode::Sequence => {
                let pos = seq.iter().position(|&idx| idx == current).unwrap_or(0);
                if pos + 1 < seq.len() {
                    seq[pos + 1]
                } else {
                    self.np_state.playing = false;
                    cx.notify();
                    return;
                }
            }
            PlayMode::RepeatAll => {
                let pos = seq.iter().position(|&idx| idx == current).unwrap_or(0);
                seq[(pos + 1) % seq.len()]
            }
            PlayMode::Shuffle => {
                if seq.len() == 1 {
                    seq[0]
                } else {
                    let nanos = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.subsec_nanos() as usize)
                        .unwrap_or(0);
                    let mut candidate = nanos % seq.len();
                    if seq[candidate] == current {
                        candidate = (candidate + 1) % seq.len();
                    }
                    seq[candidate]
                }
            }
        };
        self.start_audio_index(next_index, cx);
    }

    fn effective_volume(&self) -> f32 {
        if self.muted { 0.0 } else { self.volume }
    }

    fn change_volume(&mut self, delta: f32, cx: &mut Context<Self>) {
        self.volume = (self.volume + delta).clamp(0.0, 1.0);
        if self.volume > 0.0 {
            self.muted = false;
        }
        self.audio.set_volume(self.effective_volume());
        self.save_settings();
        cx.notify();
    }

    fn toggle_mute(&mut self, cx: &mut Context<Self>) {
        self.muted = !self.muted;
        self.audio.set_volume(self.effective_volume());
        cx.notify();
    }

    fn cycle_play_mode(&mut self, cx: &mut Context<Self>) {
        self.play_mode = self.play_mode.next();
        self.save_settings();
        cx.notify();
    }

    fn seek_video_to(&mut self, seconds: f32, cx: &mut Context<Self>) {
        let Some(index) = self.viewer else { return };
        let Some(item) = self.listing.items.get(index) else { return };
        if item.kind != MediaKind::Video {
            return;
        }
        let path = item.path.clone();
        let duration = self.video_duration.max(0.0);
        let target = if duration > 0.0 {
            seconds.clamp(0.0, duration)
        } else {
            seconds.max(0.0)
        };
        self.video_position = target;
        let was_playing = self.video_playing;
        self.video_playback = None;
        if was_playing {
            self.start_video_playback(path, target);
        } else {
            self.audio.stop();
        }
        self.np_handled_finished = false;
        cx.notify();
    }

    fn close_now_playing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let was_max = self.np_maximized;
        self.now_playing = None;
        self.np_maximized = false;
        self.audio.stop();
        if was_max && !self.immersive {
            Self::exit_fullscreen_if_needed(window);
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn toggle_np_maximized(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.now_playing.is_none() {
            return;
        }
        self.np_maximized = !self.np_maximized;
        if self.np_maximized {
            Self::enter_fullscreen_if_needed(window);
        } else if !self.immersive {
            Self::exit_fullscreen_if_needed(window);
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn np_step(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(current) = self.now_playing else { return };
        let seq = self.audio_sequence();
        if seq.is_empty() {
            return;
        }
        let pos = seq.iter().position(|&idx| idx == current).unwrap_or(0) as isize;
        let next = (pos + delta).rem_euclid(seq.len() as isize) as usize;
        self.open_audio(seq[next], window, cx);
    }

    fn command_entries(&self) -> Vec<(String, String, String, CommandAction)> {
        let zh = self.locale == Locale::ZhCn;
        let mut entries: Vec<(String, String, String, CommandAction)> = Vec::new();
        let mut push = |zh_label: &str, en_label: &str, hint: &str, action: CommandAction| {
            entries.push((
                zh_label.to_string(),
                en_label.to_string(),
                hint.to_string(),
                action,
            ));
        };
        push("打开文件夹…", "Open folder…", "Ctrl O", CommandAction::OpenFolder);
        push("打开文件…", "Open file…", "Ctrl Shift O", CommandAction::OpenFile);
        push("重新读取当前文件夹", "Reload current folder", "F5", CommandAction::Reload);
        push("进入 / 退出沉浸浏览", "Toggle immersive browse", "F11", CommandAction::Immersive);
        push("切换筛选：全部", "Filter: All", "1", CommandAction::Filter(Filter::All));
        push("切换筛选：照片", "Filter: Photos", "2", CommandAction::Filter(Filter::Photo));
        push("切换筛选：视频", "Filter: Videos", "3", CommandAction::Filter(Filter::Video));
        push("切换筛选：实况", "Filter: Live Photos", "4", CommandAction::Filter(Filter::Live));
        push("切换筛选：音乐", "Filter: Music", "5", CommandAction::Filter(Filter::Audio));
        push("切换排序方式", "Cycle sort order", "", CommandAction::CycleSort);
        if self.viewer.is_some() {
            push("切换信息面板", "Toggle info panel", "I", CommandAction::ToggleInfo);
            push("开始 / 停止幻灯片", "Toggle slideshow", "S", CommandAction::Slideshow);
            push("最大化 / 还原查看器", "Toggle viewer maximize", "F11", CommandAction::Maximize);
            push("关闭查看器", "Close viewer", "Esc", CommandAction::CloseViewer);
        }
        if self.now_playing.is_some() {
            push("关闭正在播放并停止", "Close Now Playing", "Esc", CommandAction::CloseNowPlaying);
        }
        push("键盘快捷键", "Keyboard shortcuts", "?", CommandAction::Shortcuts);
        push("设置", "Settings", "Ctrl ,", CommandAction::Settings);
        if zh {
            for entry in &mut entries {
                entry.0 = format!("{}", entry.0);
            }
        }
        entries
    }

    fn filtered_commands(&self) -> Vec<(String, String, String, CommandAction)> {
        let query = self.command_query.trim().to_lowercase();
        let zh = self.locale == Locale::ZhCn;
        self.command_entries()
            .into_iter()
            .filter(|(zh_label, en_label, _, _)| {
                if query.is_empty() {
                    return true;
                }
                let label = if zh { zh_label } else { en_label };
                label.to_lowercase().contains(&query) || en_label.to_lowercase().contains(&query)
            })
            .collect()
    }

    fn open_command_palette(&mut self, cx: &mut Context<Self>) {
        self.command_open = true;
        self.command_query.clear();
        self.command_selected = 0;
        self.context_menu = None;
        cx.notify();
    }

    fn execute_command(
        &mut self,
        action: CommandAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.command_open = false;
        self.command_query.clear();
        self.command_selected = 0;
        match action {
            CommandAction::OpenFolder => self.pick_folder(window, cx),
            CommandAction::OpenFile => self.pick_file(window, cx),
            CommandAction::Reload => self.reload(cx),
            CommandAction::Immersive => self.toggle_immersive(window, cx),
            CommandAction::Filter(filter) => self.set_filter(filter, cx),
            CommandAction::CycleSort => self.cycle_sort(cx),
            CommandAction::Settings => {
                self.settings_open = true;
                self.settings_status = None;
                cx.notify();
            }
            CommandAction::Slideshow => {
                self.toggle_slideshow(cx);
            }
            CommandAction::ToggleInfo => {
                if !self.viewer_maximized {
                    self.info_open = !self.info_open;
                    self.save_settings();
                    cx.notify();
                }
            }
            CommandAction::CloseViewer => self.close_viewer(window, cx),
            CommandAction::Maximize => self.toggle_viewer_maximized(window, cx),
            CommandAction::CloseNowPlaying => self.close_now_playing(window, cx),
            CommandAction::Shortcuts => {
                self.shortcuts_open = true;
                cx.notify();
            }
        }
    }

    fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.settings_open = true;
        self.settings_status = None;
        cx.notify();
    }

    fn toggle_locale(&mut self, locale: Locale, cx: &mut Context<Self>) {
        if self.locale != locale {
            self.locale = locale;
            self.save_settings();
            cx.notify();
        }
    }

    fn track_window_bounds(&mut self, window: &Window, mark_dirty: bool) {
        match window.window_bounds() {
            WindowBounds::Windowed(bounds) => {
                self.last_bounds = Some(SavedBounds {
                    x: f32::from(bounds.origin.x),
                    y: f32::from(bounds.origin.y),
                    width: f32::from(bounds.size.width),
                    height: f32::from(bounds.size.height),
                    maximized: false,
                });
            }
            WindowBounds::Maximized(bounds) => {
                if let Some(previous) = self.last_bounds.as_mut() {
                    previous.maximized = true;
                } else {
                    self.last_bounds = Some(SavedBounds {
                        x: f32::from(bounds.origin.x),
                        y: f32::from(bounds.origin.y),
                        width: f32::from(bounds.size.width),
                        height: f32::from(bounds.size.height),
                        maximized: true,
                    });
                }
            }
            WindowBounds::Fullscreen(_) => return,
        }
        if mark_dirty {
            self.bounds_dirty = true;
            self.bounds_changed = Instant::now();
        }
    }

    fn settings_snapshot(&self) -> PersistedState {
        PersistedState {
            bounds: self.last_bounds.clone(),
            last_folder: self
                .current
                .as_ref()
                .or(self.root.as_ref())
                .map(|path| path.to_string_lossy().to_string()),
            recent: self
                .recent
                .iter()
                .map(|path| path.to_string_lossy().to_string())
                .collect(),
            filter: Some(filter_to_str(self.filter).to_string()),
            sort: Some(sort_to_str(self.sort).to_string()),
            sort_desc: self.sort_desc,
            info_open: self.info_open,
            locale: Some(match self.locale {
                Locale::ZhCn => "zh".to_string(),
                Locale::EnUs => "en".to_string(),
            }),
            slideshow_secs: Some(self.slideshow_secs),
            restore_session: Some(self.restore_session),
            play_mode: Some(self.play_mode.as_str().to_string()),
            volume: Some(self.volume),
            autoplay_next_video: Some(self.autoplay_next_video),
            hover_live_preview: Some(self.hover_live_preview),
        }
    }

    fn save_settings(&mut self) {
        let snapshot = self.settings_snapshot();
        crate::storage::save(&snapshot);
        self.bounds_dirty = false;
    }

    fn notify_toast(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        self.toast = Some((text.into(), Instant::now()));
        cx.notify();
    }

    fn poll_hud(&mut self) -> bool {
        let mut changed = false;
        let chrome_hidden = self.immersive || self.viewer_maximized || self.np_maximized;
        if chrome_hidden && self.hud_visible && self.last_activity.elapsed() >= HUD_IDLE {
            self.hud_visible = false;
            changed = true;
        }
        if self.viewer.is_some()
            && self.video_playing
            && self.video_controls_visible
            && self.last_activity.elapsed() >= HUD_IDLE
        {
            self.video_controls_visible = false;
            changed = true;
        }
        changed
    }

    fn touch_activity(&mut self, cx: &mut Context<Self>) {
        self.last_activity = Instant::now();
        let mut changed = false;
        if !self.hud_visible && (self.immersive || self.viewer_maximized || self.np_maximized) {
            self.hud_visible = true;
            changed = true;
        }
        if !self.video_controls_visible && self.viewer.is_some() && self.video_playing {
            self.video_controls_visible = true;
            changed = true;
        }
        if changed {
            cx.notify();
        }
    }

    fn enter_fullscreen_if_needed(window: &mut Window) {
        if !matches!(window.window_bounds(), WindowBounds::Fullscreen(_)) {
            window.toggle_fullscreen();
        }
    }

    fn exit_fullscreen_if_needed(window: &mut Window) {
        if matches!(window.window_bounds(), WindowBounds::Fullscreen(_)) {
            window.toggle_fullscreen();
        }
    }

    fn enter_immersive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.immersive = true;
        self.viewer = None;
        self.viewer_maximized = false;
        self.hud_visible = true;
        self.last_activity = Instant::now();
        Self::enter_fullscreen_if_needed(window);
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn exit_immersive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.immersive = false;
        self.viewer_maximized = false;
        self.hud_visible = true;
        Self::exit_fullscreen_if_needed(window);
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn toggle_immersive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.immersive {
            self.exit_immersive(window, cx);
        } else {
            self.enter_immersive(window, cx);
        }
    }

    fn toggle_viewer_maximized(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.viewer.is_none() {
            return;
        }
        self.viewer_maximized = !self.viewer_maximized;
        self.hud_visible = true;
        self.last_activity = Instant::now();
        if self.viewer_maximized {
            if !self.immersive {
                Self::enter_fullscreen_if_needed(window);
            }
        } else if !self.immersive {
            Self::exit_fullscreen_if_needed(window);
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn close_viewer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let was_maximized = self.viewer_maximized;
        if self.video_playback.is_some() || self.video_frame_image.is_some() {
            self.audio.stop();
        }
        self.stop_video();
        self.viewer = None;
        self.viewer_maximized = false;
        self.viewer_zoom = 1.0;
        self.viewer_pan = (0.0, 0.0);
        self.viewer_drag_last = None;
        self.viewer_rotation = 0;
        self.viewer_rotated_path = None;
        self.viewer_source = None;
        self.slideshow = false;
        self.slideshow_paused = false;
        if was_maximized && !self.immersive {
            Self::exit_fullscreen_if_needed(window);
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn poll_thumbs(&mut self) -> bool {
        let mut changed = false;
        while let Ok(result) = self.res_rx.try_recv() {
            if result.generation != self.generation {
                continue;
            }
            if let Some(item) = self.listing.items.iter_mut().find(|item| item.path == result.path) {
                if result.thumb.is_some() && item.thumb != result.thumb {
                    item.thumb = result.thumb.clone();
                    changed = true;
                }
                let meta = result.meta;
                if meta.duration_ms.is_some() && item.duration_ms != meta.duration_ms {
                    item.duration_ms = meta.duration_ms;
                    changed = true;
                }
                if meta.width.is_some() && item.width != meta.width {
                    item.width = meta.width;
                    changed = true;
                }
                if meta.height.is_some() && item.height != meta.height {
                    item.height = meta.height;
                    changed = true;
                }
                if meta.title.is_some() && item.title != meta.title {
                    item.title = meta.title.clone();
                    changed = true;
                }
                if meta.artist.is_some() && item.artist != meta.artist {
                    item.artist = meta.artist.clone();
                    changed = true;
                }
                if meta.album.is_some() && item.album != meta.album {
                    item.album = meta.album.clone();
                    changed = true;
                }
            }
        }
        changed
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        if let Some(current) = self.current.clone() {
            self.navigate_inner(current, false, false, cx);
        } else {
            cx.notify();
        }
    }

    fn go_up(&mut self, cx: &mut Context<Self>) {
        let Some(current) = self.current.clone() else { return };
        let Some(parent) = current.parent().map(PathBuf::from) else { return };
        self.root = Some(parent.clone());
        self.navigate(parent, cx);
    }

    fn enter_subfolder(&mut self, name: String, cx: &mut Context<Self>) {
        let Some(current) = self.current.clone() else { return };
        self.navigate(current.join(name), cx);
    }

    fn pick_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await {
                if let Some(path) = paths.into_iter().next() {
                    let _ = this.update(cx, |app, cx| app.open_root(path, cx));
                }
            }
        })
        .detach();
    }

    fn open_path(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if path.is_dir() {
            self.open_root(path, cx);
        } else if path.is_file() {
            if let Some(parent) = path.parent() {
                self.open_root(parent.to_path_buf(), cx);
                if let Some(name) = path.file_name() {
                    self.focused_item = self
                        .listing
                        .items
                        .iter()
                        .find(|item| item.path.file_name() == Some(name))
                        .map(|item| item.path.clone());
                    cx.notify();
                }
            }
        }
    }

    fn pick_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await {
                if let Some(path) = paths.into_iter().next() {
                    let _ = this.update(cx, |app, cx| app.open_path(path, cx));
                }
            }
        })
        .detach();
    }

    fn set_filter(&mut self, filter: Filter, cx: &mut Context<Self>) {
        if self.filter != filter {
            self.filter = filter;
            self.viewer = None;
            self.save_settings();
            cx.notify();
        }
    }

    fn open_item(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.open_viewer_inner(index, cx);
        window.focus(&self.focus, cx);
    }

    fn open_viewer_inner(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(item) = self.listing.items.get(index) else { return };
        let item_kind = item.kind;
        let item_path = item.path.clone();
        let item_duration = item.duration_ms;
        self.context_menu = None;
        if item_kind == MediaKind::Image || item_kind == MediaKind::Video {
            self.now_playing = None;
            self.audio.stop();
            self.stop_video();
            self.viewer = Some(index);
            self.viewer_maximized = false;
            self.viewer_zoom = 1.0;
            self.viewer_pan = (0.0, 0.0);
            self.viewer_drag_last = None;
            self.viewer_exif = if item_kind == MediaKind::Image {
                x_media_engine::read_exif(&item_path)
            } else {
                x_media_engine::ExifMeta::default()
            };
            self.viewer_video_details = if item_kind == MediaKind::Video {
                x_media_engine::probe_video_details(&item_path)
            } else {
                x_media_engine::VideoDetails::default()
            };
            self.viewer_rotation = 0;
            self.viewer_rotated_path = None;
            self.viewer_source = if item_kind == MediaKind::Image {
                Some(x_media_engine::viewer_image_path(
                    &item_path,
                    &x_media_engine::cache_root(),
                ))
            } else {
                None
            };
            self.video_duration = item_duration.unwrap_or(0) as f32 / 1000.0;
            if item_kind == MediaKind::Video {
                self.start_video_playback(item_path, 0.0);
            }
            self.slideshow = false;
            self.slideshow_paused = false;
            self.last_slide = Instant::now();
            self.hud_visible = true;
            self.video_controls_visible = true;
            self.last_activity = Instant::now();
            cx.notify();
        }
    }

    fn advance_video_after_end(&mut self, cx: &mut Context<Self>) {
        let Some(current) = self.viewer else { return };
        let seq = self
            .listing
            .visible_indices(Filter::Video, "", self.sort, self.sort_desc);
        if let Some(position) = seq.iter().position(|&idx| idx == current) {
            if let Some(&next) = seq.get(position + 1) {
                self.open_viewer_inner(next, cx);
            }
        }
    }

    fn toggle_autoplay_next_video(&mut self, cx: &mut Context<Self>) {
        self.autoplay_next_video = !self.autoplay_next_video;
        self.save_settings();
        cx.notify();
    }

    fn toggle_hover_live_preview(&mut self, cx: &mut Context<Self>) {
        self.hover_live_preview = !self.hover_live_preview;
        if !self.hover_live_preview && self.viewer.is_none() && self.video_playback.is_some() {
            self.stop_video();
        }
        self.save_settings();
        cx.notify();
    }

    fn poll_live_hover(&mut self) -> bool {
        if !self.hover_live_preview
            || self.viewer.is_some()
            || self.now_playing.is_some()
            || self.video_playback.is_some()
        {
            return false;
        }
        let Some(hover) = self.hovered_tile else { return false };
        let Some(started) = self.live_hover_started else { return false };
        if started.elapsed() < Duration::from_millis(400) {
            return false;
        }
        let Some(item) = self.listing.items.get(hover) else { return false };
        if !item.live {
            return false;
        }
        let Some(video) = item.live_video.clone() else { return false };
        match x_media_engine::VideoPlayback::start(&video, 480, 0.0, 24.0, 1.0) {
            Ok(playback) => {
                self.video_playback = Some(playback);
                self.video_frame_seq = 0;
                self.video_frame_image = None;
                self.video_playing = true;
                self.video_error = None;
                self.live_hover_started = Some(Instant::now());
                true
            }
            Err(_) => {
                self.live_hover_started = None;
                false
            }
        }
    }

    fn viewer_step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let Some(current) = self.viewer else { return };
        self.stop_video();
        self.audio.stop();
        let indices = self.viewer_sequence();
        if indices.is_empty() {
            self.viewer = None;
            cx.notify();
            return;
        }
        let position = indices.iter().position(|&idx| idx == current).unwrap_or(0) as isize;
        let next = (position + delta).rem_euclid(indices.len() as isize) as usize;
        self.viewer = Some(indices[next]);
        self.video_controls_visible = true;
        self.last_activity = Instant::now();
        self.viewer_zoom = 1.0;
        self.viewer_pan = (0.0, 0.0);
        self.viewer_rotation = 0;
        self.viewer_rotated_path = None;
        self.viewer_source = None;
        self.viewer_video_details = x_media_engine::VideoDetails::default();
        if let Some(next_item) = self.listing.items.get(indices[next]) {
            if next_item.kind == MediaKind::Video {
                self.video_duration = next_item.duration_ms.unwrap_or(0) as f32 / 1000.0;
                self.viewer_video_details = x_media_engine::probe_video_details(&next_item.path);
                self.start_video_playback(next_item.path.clone(), 0.0);
            } else if next_item.kind == MediaKind::Image {
                self.viewer_source = Some(x_media_engine::viewer_image_path(
                    &next_item.path,
                    &x_media_engine::cache_root(),
                ));
            }
        }
        self.viewer_exif = self
            .listing
            .items
            .get(indices[next])
            .map(|item| {
                if item.kind == MediaKind::Image {
                    x_media_engine::read_exif(&item.path)
                } else {
                    x_media_engine::ExifMeta::default()
                }
            })
            .unwrap_or_default();
        self.last_slide = Instant::now();
        cx.notify();
    }

    fn on_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        let modifiers = &event.keystroke.modifiers;
        self.touch_activity(cx);

        if self.settings_open {
            if key == "escape" {
                self.settings_open = false;
                cx.notify();
            }
            return;
        }
        if self.shortcuts_open {
            if key == "escape" || key == "?" {
                self.shortcuts_open = false;
                cx.notify();
            }
            return;
        }
        if self.command_open {
            if key == "escape" {
                self.command_open = false;
                cx.notify();
                return;
            }
            if key == "up" {
                self.command_selected = self.command_selected.saturating_sub(1);
                cx.notify();
                return;
            }
            if key == "down" {
                let count = self.filtered_commands().len();
                if count > 0 {
                    self.command_selected = (self.command_selected + 1).min(count - 1);
                }
                cx.notify();
                return;
            }
            if key == "backspace" {
                self.command_query.pop();
                self.command_selected = 0;
                cx.notify();
                return;
            }
            if key == "enter" {
                let entries = self.filtered_commands();
                if let Some((_, _, _, action)) = entries.get(self.command_selected) {
                    let action = *action;
                    self.execute_command(action, window, cx);
                }
                return;
            }
            if !modifiers.control && !modifiers.alt {
                if let Some(ch) = event.keystroke.key_char.as_deref() {
                    let mut changed = false;
                    for c in ch.chars() {
                        if !c.is_control() {
                            self.command_query.push(c);
                            changed = true;
                        }
                    }
                    if changed {
                        self.command_selected = 0;
                        cx.notify();
                        return;
                    }
                }
            }
        }

        // Search input captures plain typing, Backspace, Enter, Esc and Delete first.
        if self.search_focus && !modifiers.control && !modifiers.alt {
            match key {
                "escape" => {
                    self.search_focus = false;
                    self.query.clear();
                    cx.notify();
                    return;
                }
                "enter" => {
                    self.search_focus = false;
                    cx.notify();
                    return;
                }
                "backspace" => {
                    self.query.pop();
                    cx.notify();
                    return;
                }
                "delete" => {
                    self.query.clear();
                    cx.notify();
                    return;
                }
                _ => {
                    if let Some(ch) = event.keystroke.key_char.as_deref() {
                        let mut changed = false;
                        for c in ch.chars() {
                            if !c.is_control() {
                                self.query.push(c);
                                changed = true;
                            }
                        }
                        if changed {
                            cx.notify();
                            return;
                        }
                    }
                }
            }
        }

        if key == "escape" {
            if self.context_menu.take().is_some() {
                cx.notify();
            } else if self.viewer_maximized {
                self.toggle_viewer_maximized(window, cx);
            } else if self.slideshow {
                self.slideshow = false;
                self.slideshow_paused = false;
                cx.notify();
            } else if self.viewer.is_some() {
                self.close_viewer(window, cx);
            } else if self.now_playing.is_some() {
                if self.np_maximized {
                    self.toggle_np_maximized(window, cx);
                } else {
                    self.close_now_playing(window, cx);
                }
            } else if self.immersive {
                self.exit_immersive(window, cx);
            } else if self.focused_item.is_some() {
                self.focused_item = None;
                cx.notify();
            } else if !self.query.is_empty() {
                self.query.clear();
                self.search_focus = false;
                cx.notify();
            }
            return;
        }
        if key == "f11" {
            if self.viewer.is_some() {
                self.toggle_viewer_maximized(window, cx);
            } else if self.now_playing.is_some() {
                self.toggle_np_maximized(window, cx);
            } else {
                self.toggle_immersive(window, cx);
            }
            return;
        }
        if key == "f5" {
            self.reload(cx);
            return;
        }
        if modifiers.control && modifiers.shift && key == "o" {
            self.pick_file(window, cx);
            return;
        }
        if modifiers.control && key == "o" {
            self.pick_folder(window, cx);
            return;
        }
        if modifiers.control && key == "k" {
            if self.command_open {
                self.command_open = false;
                self.command_query.clear();
                self.command_selected = 0;
                cx.notify();
            } else {
                self.open_command_palette(cx);
            }
            return;
        }
        if (key == "?" || (key == "/" && modifiers.shift))
            && self.viewer.is_none()
            && self.now_playing.is_none()
            && !self.search_focus
            && !self.immersive
        {
            self.shortcuts_open = true;
            cx.notify();
            return;
        }
        if modifiers.control && key == "," {
            self.open_settings(cx);
            return;
        }
        if !modifiers.control && !modifiers.alt && self.viewer.is_none() && self.now_playing.is_none() && !self.search_focus {
            let quick_filter = match key {
                "1" => Some(Filter::All),
                "2" => Some(Filter::Photo),
                "3" => Some(Filter::Video),
                "4" => Some(Filter::Live),
                "5" => Some(Filter::Audio),
                _ => None,
            };
            if let Some(filter) = quick_filter {
                self.set_filter(filter, cx);
                return;
            }
        }
        if modifiers.control && key == "f" {
            if self.viewer.is_none() {
                if self.immersive {
                    self.exit_immersive(window, cx);
                }
                self.search_focus = true;
                cx.notify();
            }
            return;
        }
        if modifiers.alt && key == "up" {
            self.go_up(cx);
            return;
        }
        if modifiers.alt && key == "left" {
            self.go_back(cx);
            return;
        }
        if modifiers.alt && key == "right" {
            self.go_forward(cx);
            return;
        }
        if self.viewer.is_none()
            && self.now_playing.is_none()
            && !self.search_focus
            && !modifiers.control
            && !modifiers.alt
        {
            match key {
                "left" => self.move_grid_focus(-1, 0, cx),
                "right" => self.move_grid_focus(1, 0, cx),
                "up" => self.move_grid_focus(0, -1, cx),
                "down" => self.move_grid_focus(0, 1, cx),
                "enter" | "space" => self.open_focused_item(window, cx),
                _ => {}
            }
            if key == "left"
                || key == "right"
                || key == "up"
                || key == "down"
                || key == "enter"
                || key == "space"
            {
                return;
            }
        }
        if self.now_playing.is_some() {
            match key {
                "space" => {
                    self.audio.toggle_pause();
                    cx.notify();
                }
                "left" => self.np_step(-1, window, cx),
                "right" => self.np_step(1, window, cx),
                _ => {}
            }
            return;
        }
        if self.viewer.is_some() {
            match key {
                "left" => self.viewer_step(-1, cx),
                "right" => self.viewer_step(1, cx),
                "home" => {
                    let seq = self.viewer_sequence();
                    if let Some(&first) = seq.first() {
                        self.viewer = Some(first);
                        self.last_slide = Instant::now();
                        cx.notify();
                    }
                }
                "end" => {
                    let seq = self.viewer_sequence();
                    if let Some(&last) = seq.last() {
                        self.viewer = Some(last);
                        self.last_slide = Instant::now();
                        cx.notify();
                    }
                }
                "i" => {
                    if !self.viewer_maximized {
                        self.info_open = !self.info_open;
                        self.save_settings();
                        cx.notify();
                    }
                }
                "s" => self.toggle_slideshow(cx),
                "r" => self.rotate_viewer(if modifiers.shift { -1 } else { 1 }, cx),
                "j" | "J" => {
                    let target = self.video_position - 5.0;
                    self.seek_video_to(target, cx);
                }
                "l" | "L" => {
                    let target = self.video_position + 5.0;
                    self.seek_video_to(target, cx);
                }
                "m" | "M" => self.toggle_mute(cx),
                "[" | "]" => self.cycle_video_speed(cx),
                "," => self.step_video_frame(-1, cx),
                "." => self.step_video_frame(1, cx),
                "+" | "=" => self.viewer_zoom_by(1.25, cx),
                "-" => self.viewer_zoom_by(0.8, cx),
                "0" => {
                    self.viewer_zoom = 1.0;
                    self.viewer_pan = (0.0, 0.0);
                    cx.notify();
                }
                "1" => {
                    if let Some(item) = self.listing.items.get(self.viewer.unwrap_or(0)) {
                        let (_, _, img_w, img_h) = self.viewer_fit_size(item);
                        let (fit_w, fit_h, _, _) = self.viewer_fit_size(item);
                        let fit_scale = (fit_w / img_w).min(fit_h / img_h).max(0.001);
                        self.viewer_zoom = (1.0 / fit_scale).clamp(0.25, 8.0);
                        self.viewer_pan = (0.0, 0.0);
                        cx.notify();
                    }
                }
                "space" => {
                    if self.slideshow {
                        self.slideshow_paused = !self.slideshow_paused;
                        self.last_slide = Instant::now();
                        cx.notify();
                    } else if let Some(index) = self.viewer {
                        if let Some(item) = self.listing.items.get(index) {
                            if item.kind == MediaKind::Video {
                                if self.video_frame_image.is_some() || self.video_playback.is_some() {
                                    self.toggle_video_pause(cx);
                                } else {
                                    let path = item.path.clone();
                                    self.open_with_system(&path, cx);
                                }
                            } else if item.live {
                                self.toggle_live_playback(cx);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn folder_title(&self) -> String {
        self.current
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| "X Media".to_string())
    }

    fn build_rows(&self, indices: &[usize], avail: f32, target_h: f32, gap: f32) -> Vec<GridRow> {
        let mut rows: Vec<GridRow> = Vec::new();
        let mut current: Vec<(usize, f32)> = Vec::new();
        let mut ratio_sum = 0.0f32;

        for &idx in indices {
            let ratio = self.listing.items[idx].aspect_ratio();
            current.push((idx, ratio));
            ratio_sum += ratio;
            let needed = ratio_sum * target_h + gap * (current.len().saturating_sub(1) as f32);
            if needed >= avail && current.len() > 1 {
                let height = ((avail - gap * (current.len() - 1) as f32) / ratio_sum)
                    .clamp(target_h * 0.82, target_h * 1.28);
                rows.push(GridRow {
                    height,
                    tiles: std::mem::take(&mut current),
                });
                ratio_sum = 0.0;
            }
        }
        if !current.is_empty() {
            let mut height = target_h;
            let raw = ratio_sum * height + gap * (current.len().saturating_sub(1) as f32);
            if raw > avail {
                height = (avail - gap * (current.len() - 1) as f32) / ratio_sum;
            }
            rows.push(GridRow {
                height,
                tiles: current,
            });
        }
        rows
    }

    fn render_titlebar(&self, _width: f32, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let loc = self.locale;
        let brand_mark = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(28.0))
            .rounded(px(9.0))
            .bg(linear_gradient(
                140.0,
                linear_color_stop(theme::c(0x7bffdf), 0.0),
                linear_color_stop(theme::c(0xb1a9ff), 1.0),
            ))
            .text_color(theme::c(0x06110f))
            .font(theme::sans(800.0))
            .text_size(px(14.0))
            .child("X");

        let brand = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(9.0))
            .w(px(238.0))
            .child(brand_mark)
            .child(
                div()
                    .text_size(px(12.5))
                    .font(theme::sans(700.0))
                    .text_color(theme::c(0xf5fffc))
                    .child(t(loc, APP_NAME)),
            )
            .child(div().text_color(theme::a(0xebfaf7, 0.25)).child("/"))
            .child(
                div()
                    .max_w(px(110.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_size(px(11.0))
                    .text_color(theme::a(0xebfaf7, 0.56))
                    .child(self.folder_title()),
            );

        let back_enabled = self.can_back();
        let forward_enabled = self.can_forward();
        let history = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.0))
            .child(
                div()
                    .id("titlebar-back")
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(28.0))
                    .rounded(px(8.0))
                    .when(back_enabled, |el| {
                        el.cursor_pointer()
                            .hover(|s| s.bg(theme::a(0xffffff, 0.08)))
                            .on_click(cx.listener(|app, _, _, cx| app.go_back(cx)))
                    })
                    .child(icons::icon(
                        icons::CHEV_LEFT,
                        16.0,
                        if back_enabled {
                            theme::a(0xebfaf7, 0.62)
                        } else {
                            theme::a(0xebfaf7, 0.2)
                        },
                    )),
            )
            .child(
                div()
                    .id("titlebar-forward")
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(28.0))
                    .rounded(px(8.0))
                    .when(forward_enabled, |el| {
                        el.cursor_pointer()
                            .hover(|s| s.bg(theme::a(0xffffff, 0.08)))
                            .on_click(cx.listener(|app, _, _, cx| app.go_forward(cx)))
                    })
                    .child(icons::icon(
                        icons::CHEV_RIGHT,
                        16.0,
                        if forward_enabled {
                            theme::a(0xebfaf7, 0.62)
                        } else {
                            theme::a(0xebfaf7, 0.2)
                        },
                    )),
            );

        let search_focused = self.search_focus;
        let query_is_empty = self.query.is_empty();
        let search = div()
            .id("titlebar-search")
            .flex()
            .flex_none()
            .items_center()
            .gap(px(9.0))
            .ml(px(8.0))
            .w(px(468.0))
            .h(px(40.0))
            .px(px(13.0))
            .rounded(px(13.0))
            .bg(theme::a(0xffffff, if search_focused { 0.095 } else { 0.065 }))
            .border_1()
            .border_color(if search_focused {
                theme::a(0x7bffdf, 0.55)
            } else {
                theme::a(0xffffff, 0.105)
            })
            .text_size(px(11.0))
            .cursor_pointer()
            .hover(|s| s.bg(theme::a(0xffffff, 0.09)))
            .on_click(cx.listener(|app, _, _, cx| {
                if app.viewer.is_none() {
                    app.search_focus = true;
                    cx.notify();
                }
            }))
            .child(icons::icon(
                icons::SEARCH,
                16.0,
                if search_focused {
                    theme::c(0x8ff9e3)
                } else {
                    theme::a(0xebfaf7, 0.5)
                },
            ));
        let search = if query_is_empty {
            search.child(
                div()
                    .flex_1()
                    .text_color(theme::a(0xebfaf7, 0.5))
                    .child(t(loc, SEARCH_PLACEHOLDER)),
            )
        } else {
            search.child(
                div()
                    .flex_1()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_color(theme::c(0xf3fffc))
                    .child(self.query.clone()),
            )
        };
        let search = if search_focused {
            search.child(
                div()
                    .w(px(1.5))
                    .h(px(18.0))
                    .rounded(px(1.0))
                    .bg(theme::c(0x73ffe0)),
            )
        } else {
            search
        };
        let search = search.child(
            div()
                .px(px(7.0))
                .py(px(4.0))
                .rounded(px(6.0))
                .bg(theme::a(0xffffff, 0.07))
                .border_1()
                .border_color(theme::a(0xffffff, 0.09))
                .font(theme::mono(400.0))
                .text_size(px(8.5))
                .text_color(theme::a(0xebfaf7, 0.47))
                .child(if search_focused { "Esc 清除" } else { "Ctrl F" }),
        );

        let theme_chip = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(7.0))
            .h(px(29.0))
            .px(px(11.0))
            .rounded_full()
            .bg(theme::a(0xffffff, 0.065))
            .border_1()
            .border_color(theme::a(0xffffff, 0.105))
            .text_size(px(9.5))
            .text_color(theme::a(0xf2fcf9, 0.74))
            .child(div().size(px(6.0)).rounded_full().bg(theme::c(0x5dffd8)))
            .child(t(loc, THEME_AURORA));

        let pick_icon = icons::icon(icons::FOLDER, 16.0, theme::a(0xf0fbf8, 0.69));
        let pick_btn = div()
            .id("titlebar-open-folder")
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(34.0))
            .rounded(px(11.0))
            .bg(theme::a(0xffffff, 0.045))
            .border_1()
            .border_color(theme::a(0xffffff, 0.09))
            .cursor_pointer()
            .hover(|style| style.bg(theme::a(0xffffff, 0.1)))
            .on_click(cx.listener(|app, _, window, cx| app.pick_folder(window, cx)))
            .child(pick_icon);

        let settings_btn = div()
            .id("titlebar-settings")
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(34.0))
            .rounded(px(11.0))
            .bg(theme::a(0xffffff, 0.045))
            .border_1()
            .border_color(theme::a(0xffffff, 0.09))
            .cursor_pointer()
            .hover(|s| s.bg(theme::a(0xffffff, 0.1)))
            .on_click(cx.listener(|app, _, _, cx| app.open_settings(cx)))
            .child(icons::icon(icons::SETTINGS, 16.0, theme::a(0xf0fbf8, 0.69)));

        let avatar = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(32.0))
            .ml(px(1.0))
            .rounded_full()
            .border_1()
            .border_color(theme::a(0xffffff, 0.22))
            .text_size(px(10.0))
            .font(theme::sans(600.0))
            .text_color(theme::c(0xeafff8))
            .bg(linear_gradient(
                145.0,
                linear_color_stop(theme::c(0x366d76), 0.0),
                linear_color_stop(theme::c(0x574d89), 1.0),
            ))
            .child("R");

        let window_button = |id: &'static str,
                             data: &'static [u8],
                             area: WindowControlArea,
                             is_close: bool|
         -> Stateful<Div> {
            let el = div()
                .id(id)
                .window_control_area(area)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .w(px(44.0))
                .h_full()
                .cursor_pointer()
                .hover(move |style| {
                    style.bg(theme::a(if is_close { 0xff5f5f } else { 0xffffff }, 0.12))
                })
                .child(icons::icon(data, 14.5, theme::a(0xf0fbf8, 0.58)));
            #[cfg(not(target_os = "windows"))]
            let el = match area {
                WindowControlArea::Min => el.on_click(|_, window, _| window.minimize_window()),
                WindowControlArea::Max => el.on_click(|_, window, _| window.zoom_window()),
                WindowControlArea::Close => el.on_click(|_, window, _| window.remove_window()),
                _ => el,
            };
            el
        };

        let controls = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.0))
            .ml(px(8.0))
            .h_full()
            .child(
                window_button("titlebar-min", icons::MINIMIZE, WindowControlArea::Min, false)
                    .aria_label(t(loc, WINDOW_MIN)),
            )
            .child(
                window_button("titlebar-max", icons::MAXIMIZE, WindowControlArea::Max, false)
                    .aria_label(t(loc, WINDOW_MAX)),
            )
            .child(
                window_button("titlebar-close", icons::CLOSE, WindowControlArea::Close, true)
                    .aria_label(t(loc, WINDOW_CLOSE)),
            );

        let _ = window;

        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .h(px(TITLEBAR_HEIGHT))
            .w_full()
            .px(px(26.0))
            .gap(px(12.0))
            .bg(theme::a(0x040b0f, 0.55))
            .border_b_1()
            .border_color(theme::a(0xffffff, 0.075))
            .child(brand)
            .child(history)
            .child(search)
            .child(
                div()
                    .id("titlebar-drag")
                    .window_control_area(WindowControlArea::Drag)
                    .flex_1()
                    .h_full(),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(9.0))
                    .child(theme_chip)
                    .child(pick_btn)
                    .child(settings_btn)
                    .child(avatar)
                    .child(controls),
            )
    }

    fn render_sidebar(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        let loc = self.locale;
        let items_count = self.listing.items.len();
        let folder_count = self.listing.folders.len();
        let total_bytes = self.listing.total_bytes;
        let root_active = self.current.is_some() && self.current == self.root;

        let mut side = div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(if compact { SIDEBAR_COMPACT } else { SIDEBAR_WIDE }))
            .h_full()
            .px(px(if compact { 8.0 } else { 12.0 }))
            .pt(px(20.0))
            .pb(px(14.0));

        if !compact {
            side = side.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mx(px(5.0))
                    .mb(px(8.0))
                    .child(
                        div()
                            .text_size(px(9.0))
                            .font(theme::sans(600.0))
                            .text_color(theme::a(0xebf9f6, 0.38))
                            .child(t(loc, FOLDERS)),
                    )
                    .child(
                        div()
                            .font(theme::mono(400.0))
                            .text_size(px(8.0))
                            .text_color(theme::a(0x9cefdc, 0.5))
                            .child("FOLDERS"),
                    ),
            );
        }

        // Root folder row.
        let root_name = self
            .root
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string());
        if let Some(root_name) = root_name {
            let root_for_click = self.root.clone();
            let count_label = if root_active && !compact {
                format!("{items_count}")
            } else {
                String::new()
            };
            let mut root_row = div()
                .id("sidebar-root")
                .flex()
                .items_center()
                .gap(px(10.0))
                .h(px(36.0))
                .px(px(11.0))
                .rounded(px(11.0))
                .border_1()
                .cursor_pointer()
                .hover(|s| s.bg(theme::a(0xffffff, 0.06)))
                .child(icons::icon(
                    icons::FOLDER,
                    16.0,
                    if root_active { theme::c(0x8ff9e3) } else { theme::a(0x9cefdc, 0.55) },
                ));
            let name_text = if compact {
                root_name.chars().take(1).collect::<String>()
            } else {
                root_name
            };
            if !compact {
                root_row = root_row
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_size(px(11.5))
                            .font(theme::sans(500.0))
                            .text_color(if root_active {
                                theme::c(0xf5fffc)
                            } else {
                                theme::a(0xebf9f6, 0.56)
                            })
                            .child(name_text),
                    )
                    .child(
                        div()
                            .font(theme::mono(400.0))
                            .text_size(px(8.5))
                            .text_color(theme::a(0x9cefdc, 0.55))
                            .child(count_label),
                    );
            } else {
                root_row = root_row.justify_center();
            }
            if root_active {
                root_row = root_row
                    .bg(linear_gradient(
                        100.0,
                        linear_color_stop(theme::a(0xffffff, 0.12), 0.0),
                        linear_color_stop(theme::a(0xffffff, 0.055), 1.0),
                    ))
                    .border_color(theme::a(0xffffff, 0.105));
            } else {
                root_row = root_row.border_color(theme::a(0x000000, 0.0));
            }
            let root_row = root_row.on_click(cx.listener(move |app, _, _, cx| {
                if let Some(path) = root_for_click.clone() {
                    app.open_root(path, cx);
                }
            }));
            side = side.child(root_row);
        } else if !compact {
            side = side.child(
                div()
                    .h(px(36.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .px(px(11.0))
                    .text_size(px(11.0))
                    .text_color(theme::a(0xebf9f6, 0.38))
                    .child(icons::icon(icons::FOLDER, 16.0, theme::a(0x9cefdc, 0.4)))
                    .child(t(loc, NO_FOLDER_OPENED)),
            );
        }

        // Child folders of the current directory (lazy: only current folder).
        if self.current.is_some() {
            let folders = self.listing.folders.clone();
            for (index, name) in folders.into_iter().enumerate() {
                if compact {
                    continue;
                }
                let name_for_click = name.clone();
                let row = div()
                    .id(ElementId::named_usize("sidebar-folder", index))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .h(px(30.0))
                    .pl(px(24.0))
                    .pr(px(11.0))
                    .rounded(px(10.0))
                    .cursor_pointer()
                    .hover(|s| s.bg(theme::a(0xffffff, 0.055)))
                    .child(icons::icon(icons::FOLDER, 14.0, theme::a(0x9cefdc, 0.55)))
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_size(px(10.5))
                            .text_color(theme::a(0xebf9f6, 0.5))
                            .child(name),
                    )
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.enter_subfolder(name_for_click.clone(), cx)
                    }));
                side = side.child(row);
            }
        }

        // Recent opened folders.
        if !compact {
            side = side.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mx(px(5.0))
                    .mt(px(14.0))
                    .mb(px(8.0))
                    .child(
                        div()
                            .text_size(px(9.0))
                            .font(theme::sans(600.0))
                            .text_color(theme::a(0xebf9f6, 0.38))
                            .child(t(loc, RECENT)),
                    )
                    .child(
                        div()
                            .font(theme::mono(400.0))
                            .text_size(px(8.0))
                            .text_color(theme::a(0x9cefdc, 0.5))
                            .child("RECENT"),
                    ),
            );
            if self.recent.is_empty() {
                side = side.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .px(px(11.0))
                        .text_size(px(10.0))
                        .text_color(theme::a(0xebf9f6, 0.36))
                        .child(format!("· {}", t(loc, TIP_DROP)))
                        .child(format!("· {}", t(loc, TIP_OPEN))),
                );
            }
            let recent = self.recent.clone();
            for (index, path) in recent.iter().take(4).enumerate() {
                let label = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| path.to_string_lossy().to_string());
                let path_for_click = path.clone();
                let active = self.current.as_ref() == Some(path);
                side = side.child(
                    div()
                        .id(ElementId::named_usize("sidebar-recent", index))
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .h(px(26.0))
                        .px(px(11.0))
                        .rounded(px(8.0))
                        .cursor_pointer()
                        .hover(|s| s.bg(theme::a(0xffffff, 0.045)))
                        .child(
                            div()
                                .size(px(4.0))
                                .rounded_full()
                                .bg(theme::a(0x9cefdc, if active { 0.95 } else { 0.45 })),
                        )
                        .child(
                            div()
                                .flex_1()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_size(px(10.0))
                                .text_color(if active {
                                    theme::c(0xf5fffc)
                                } else {
                                    theme::a(0xebf9f6, 0.46)
                                })
                                .child(label),
                        )
                        .on_click(cx.listener(move |app, _, _, cx| {
                            app.open_root(path_for_click.clone(), cx)
                        })),
                );
            }
        }

        side = side.child(div().flex_1());

        if !compact {
            let card = div()
                .flex()
                .flex_col()
                .mt(px(8.0))
                .p(px(13.0))
                .rounded(px(14.0))
                .border_1()
                .border_color(theme::a(0xffffff, 0.09))
                .bg(linear_gradient(
                    145.0,
                    linear_color_stop(theme::a(0xffffff, 0.07), 0.0),
                    linear_color_stop(theme::a(0xffffff, 0.025), 1.0),
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.0))
                        .child(icons::icon(icons::FOLDER, 13.0, theme::a(0xf0fbf8, 0.62)))
                        .child(
                            div()
                                .text_size(px(9.5))
                                .text_color(theme::a(0xf0fbf8, 0.62))
                                .child(t(loc, CURRENT_FOLDER)),
                        )
                        .child(
                            div()
                                .ml_auto()
                                .px(px(6.0))
                                .py(px(3.0))
                                .rounded_full()
                                .bg(theme::a(0x5fffd8, 0.09))
                                .text_size(px(7.5))
                                .text_color(theme::c(0x6df5d8))
                                .child(if self.root.is_some() { "已读取" } else { "未打开" }),
                        ),
                )
                .child(
                    div()
                        .mt(px(10.0))
                        .flex()
                        .items_baseline()
                        .gap(px(5.0))
                        .child(
                            div()
                                .font(theme::sans(600.0))
                                .text_size(px(20.0))
                                .text_color(theme::c(0xf5fffc))
                                .child(format!("{items_count}")),
                        )
                        .child(
                            div()
                                .text_size(px(8.5))
                                .text_color(theme::a(0xf0fbf8, 0.43))
                                .child(t(loc, ITEMS)),
                        ),
                )
                .child(
                    div()
                        .mt(px(10.0))
                        .h(px(3.0))
                        .w_full()
                        .rounded_full()
                        .bg(theme::a(0xffffff, 0.09))
                        .child(
                            div()
                                .h_full()
                                .w(px(if self.root.is_some() { 84.0 } else { 0.0 }))
                                .rounded_full()
                                .bg(theme::c(0x61ffd9)),
                        ),
                )
                .child(
                    div()
                        .mt(px(7.0))
                        .font(theme::mono(400.0))
                        .text_size(px(8.5))
                        .text_color(theme::a(0xf0fbf8, 0.55))
                        .child(format!(
                            "{}  /  {} {}",
                            format_bytes(total_bytes),
                            folder_count,
                            t(loc, SUBFOLDERS)
                        )),
                );
            side = side.child(card);
        }

        side
    }

    fn render_tile(
        &self,
        index: usize,
        tile_w: f32,
        tile_h: f32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let item = &self.listing.items[index];
        let display_name = if item.kind == MediaKind::Audio {
            item_display_title(item)
        } else {
            item.name.clone()
        };
        let ratio_box_w = (tile_w - 16.0).max(24.0);
        let kind_icon = match item.kind {
            MediaKind::Image => icons::IMAGE,
            MediaKind::Video => icons::VIDEO,
            MediaKind::Audio => icons::NOTE,
        };
        let mut tile = div()
            .id(ElementId::named_usize("tile", index))
            .relative()
            .flex()
            .flex_none()
            .w(px(tile_w))
            .h(px(tile_h))
            .rounded(px(13.0))
            .overflow_hidden()
            .bg(theme::a(0x0a1015, 0.72))
            .border_1()
            .border_color(theme::a(0xffffff, 0.11))
            .cursor_pointer()
            .hover(|s| {
                s.border_color(theme::a(0x7bffdf, 0.7))
                    .bg(theme::a(0x0f1b22, 0.82))
            });
        let is_focused = self.focused_item.as_ref() == Some(&item.path);
        if is_focused {
            tile = tile
                .border_color(theme::a(0x7bffdf, 0.9))
                .bg(theme::a(0x0f1b22, 0.9));
        }
        if let Some(thumb) = item.thumb.clone() {
            tile = tile.child(
                img(thumb)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            );
        } else {
            tile = tile.child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(6.0))
                    .child(icons::icon(kind_icon, 24.0, theme::a(0xeffbf8, 0.36)))
                    .child(
                        div()
                            .w(px(ratio_box_w))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(px(9.5))
                            .font(theme::ui(500.0))
                            .text_color(theme::a(0xeffbf8, 0.5))
                            .child(display_name),
                    ),
            );
        }
        if item.live {
            tile = tile.child(
                div()
                    .absolute()
                    .left(px(9.0))
                    .bottom(px(9.0))
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .h(px(21.0))
                    .px(px(8.0))
                    .rounded_full()
                    .bg(theme::a(0x082020, 0.8))
                    .border_1()
                    .border_color(theme::a(0x7bffdf, 0.35))
                    .text_size(px(8.0))
                    .text_color(theme::c(0x9dffe9))
                    .child(icons::icon(icons::LIVE, 10.0, theme::c(0x9dffe9)))
                    .child("实况"),
            );
        }
        if item.kind == MediaKind::Video {
            if let Some(duration) = format_duration_ms(item.duration_ms) {
                tile = tile.child(
                    div()
                        .absolute()
                        .left(px(9.0))
                        .bottom(px(9.0))
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .h(px(21.0))
                        .px(px(8.0))
                        .rounded_full()
                        .bg(theme::a(0x050d12, 0.66))
                        .border_1()
                        .border_color(theme::a(0xffffff, 0.16))
                        .text_size(px(8.0))
                        .text_color(theme::a(0xf4fffc, 0.9))
                        .child(icons::icon(icons::PLAY, 9.0, theme::a(0xf4fffc, 0.9)))
                        .child(duration),
                );
            }
        }
        if item.kind == MediaKind::Audio {
            if let Some(duration) = format_duration_ms(item.duration_ms) {
                tile = tile.child(
                    div()
                        .absolute()
                        .right(px(9.0))
                        .bottom(px(9.0))
                        .flex()
                        .items_center()
                        .h(px(21.0))
                        .px(px(8.0))
                        .rounded_full()
                        .bg(theme::a(0x050d12, 0.66))
                        .border_1()
                        .border_color(theme::a(0xffffff, 0.16))
                        .font(theme::mono(400.0))
                        .text_size(px(8.0))
                        .text_color(theme::a(0xf4fffc, 0.9))
                        .child(duration),
                );
            }
            tile = tile.child(
                div()
                    .absolute()
                    .left(px(9.0))
                    .top(px(9.0))
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .h(px(21.0))
                    .px(px(8.0))
                    .rounded_full()
                    .bg(theme::a(0x081018, 0.78))
                    .border_1()
                    .border_color(theme::a(0xffffff, 0.16))
                    .text_size(px(8.0))
                    .text_color(theme::a(0xf4fffc, 0.88))
                    .child(icons::icon(icons::NOTE, 10.0, theme::a(0x8ff9e3, 0.9)))
                    .child("音乐"),
            );
        }
        if item.kind == MediaKind::Image || item.kind == MediaKind::Video {
            tile = tile.on_click(cx.listener(move |app, _, window, cx| {
                app.open_item(index, window, cx)
            }));
        } else if item.kind == MediaKind::Audio {
            tile = tile.on_click(cx.listener(move |app, _, window, cx| {
                app.open_audio(index, window, cx)
            }));
        }
        tile = tile
            .on_mouse_move(cx.listener(move |app, _, _, cx| {
                if app.hovered_tile != Some(index) {
                    app.hovered_tile = Some(index);
                    app.live_hover_started = None;
                    if app.viewer.is_none() && app.video_playback.is_some() {
                        app.stop_video();
                    }
                    let is_live = app
                        .listing
                        .items
                        .get(index)
                        .map(|item| item.live && item.live_video.is_some())
                        .unwrap_or(false);
                    if is_live
                        && app.hover_live_preview
                        && app.viewer.is_none()
                        && app.now_playing.is_none()
                    {
                        app.live_hover_started = Some(Instant::now());
                    }
                    cx.notify();
                }
            }))
            .on_mouse_exit(cx.listener(move |app, _, _, cx| {
                if app.hovered_tile == Some(index) {
                    app.hovered_tile = None;
                    app.live_hover_started = None;
                    if app.viewer.is_none() && app.video_playback.is_some() {
                        app.stop_video();
                    }
                    cx.notify();
                }
            }));
        if item.live
            && self.hovered_tile == Some(index)
            && self.viewer.is_none()
            && self.now_playing.is_none()
        {
            if let Some(frame) = self.video_frame_image.as_ref() {
                tile = tile.child(
                    img(frame.clone())
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Cover),
                );
            }
        }
        if self.hovered_tile == Some(index) {
            let hover_name = if item.kind == MediaKind::Audio {
                item_display_title(item)
            } else {
                item.name.clone()
            };
            let hover_meta = match item.kind {
                MediaKind::Audio => {
                    let mut parts = Vec::new();
                    if let Some(artist) = &item.artist {
                        parts.push(artist.clone());
                    }
                    if let Some(duration) = format_duration_ms(item.duration_ms) {
                        parts.push(duration);
                    }
                    if parts.is_empty() {
                        format_bytes(item.size)
                    } else {
                        parts.join(" · ")
                    }
                }
                MediaKind::Video => {
                    let mut parts = Vec::new();
                    if let Some(duration) = format_duration_ms(item.duration_ms) {
                        parts.push(duration);
                    }
                    parts.push(format_bytes(item.size));
                    parts.join(" · ")
                }
                MediaKind::Image => match (item.width, item.height) {
                    (Some(w), Some(h)) => format!("{w} × {h} · {}", format_bytes(item.size)),
                    _ => format_bytes(item.size),
                },
            };
            tile = tile.child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .right(px(0.0))
                    .bottom(px(0.0))
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .px(px(10.0))
                    .pt(px(14.0))
                    .pb(px(8.0))
                    .bg(theme::a(0x03090d, 0.78))
                    .child(
                        div()
                            .text_size(px(10.0))
                            .font(theme::sans(600.0))
                            .text_color(theme::c(0xf5fffc))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(hover_name),
                    )
                    .child(
                        div()
                            .font(theme::mono(400.0))
                            .text_size(px(7.5))
                            .text_color(theme::a(0xeffbf8, 0.58))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(hover_meta),
                    ),
            );
        }
        tile = tile.on_mouse_down(
            MouseButton::Right,
            cx.listener(move |app, event: &MouseDownEvent, _, cx| {
                app.context_menu = Some(ContextMenuState {
                    index,
                    x: f32::from(event.position.x),
                    y: f32::from(event.position.y),
                });
                cx.notify();
            }),
        );
        tile
    }

    fn render_main(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let loc = self.locale;
        let counts = self.listing.counts();
        let indices = self.visible_indices();
        let panel_inner_w = (width
            - if width < 1180.0 { SIDEBAR_COMPACT } else { SIDEBAR_WIDE }
            - 12.0
            - 26.0
            - 22.0)
            .max(160.0);

        let folder_name = self.folder_title();
        let path_text = self
            .current
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let subline = if self.root.is_some() {
            format!(
                "{}  /  {} {}  /  {}  /  {}",
                path_text,
                self.listing.items.len(),
                t(loc, ITEMS),
                format_bytes(self.listing.total_bytes),
                t(loc, READ_ONLY)
            )
        } else {
            t(loc, EMPTY_NO_FOLDER_HINT).to_string()
        };

        let tools = {
            let mut pills = div().flex().items_center().gap(px(5.0));
            for (i, filter) in Filter::ALL.into_iter().enumerate() {
                let msg: Msg = match filter {
                    Filter::All => FILTER_ALL,
                    Filter::Photo => FILTER_PHOTO,
                    Filter::Video => FILTER_VIDEO,
                    Filter::Live => FILTER_LIVE,
                    Filter::Audio => FILTER_AUDIO,
                };
                let active = self.filter == filter;
                let count = counts[i];
                let id = match filter {
                    Filter::All => "filter-all",
                    Filter::Photo => "filter-photo",
                    Filter::Video => "filter-video",
                    Filter::Live => "filter-live",
                    Filter::Audio => "filter-audio",
                };
                pills = pills.child(
                    div()
                        .id(id)
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .h(px(30.0))
                        .px(px(9.0))
                        .rounded_full()
                        .border_1()
                        .cursor_pointer()
                        .when(active, |el| {
                            el.bg(theme::a(0xe7fff9, 0.95))
                                .border_color(theme::a(0x000000, 0.0))
                        })
                        .when(!active, |el| {
                            el.bg(theme::a(0xffffff, 0.05))
                                .border_color(theme::a(0xffffff, 0.075))
                                .hover(|s| s.bg(theme::a(0xffffff, 0.09)))
                        })
                        .child(
                            div()
                                .text_size(px(9.0))
                                .font(if active { theme::sans(600.0) } else { theme::sans(400.0) })
                                .text_color(if active {
                                    theme::c(0x071411)
                                } else {
                                    theme::a(0xeffbf8, 0.55)
                                })
                                .child(t(loc, msg)),
                        )
                        .child(
                            div()
                                .font(theme::mono(400.0))
                                .text_size(px(7.5))
                                .text_color(if active {
                                    theme::a(0x071411, 0.48)
                                } else {
                                    theme::a(0xeffbf8, 0.34)
                                })
                                .child(format!("{count}")),
                        )
                        .on_click(cx.listener(move |app, _, _, cx| app.set_filter(filter, cx))),
                );
            }
            pills
                .child(
                    div()
                        .id("toolbar-sort")
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .h(px(30.0))
                        .px(px(10.0))
                        .rounded(px(10.0))
                        .bg(theme::a(0xffffff, 0.05))
                        .border_1()
                        .border_color(theme::a(0xffffff, 0.085))
                        .text_size(px(9.0))
                        .text_color(theme::a(0xeffbf8, 0.62))
                        .cursor_pointer()
                        .hover(|s| s.bg(theme::a(0xffffff, 0.1)))
                        .on_click(cx.listener(|app, _, _, cx| app.cycle_sort(cx)))
                        .child(icons::icon(icons::SORT, 13.0, theme::a(0x8ff9e3, 0.75)))
                        .child(self.sort_label())
                        .child(icons::icon(icons::CHEV_DOWN, 11.0, theme::a(0xeffbf8, 0.35))),
                )
                .child(
                    div()
                        .id("toolbar-open-folder")
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(30.0))
                        .rounded(px(9.0))
                        .bg(theme::a(0xffffff, 0.045))
                        .border_1()
                        .border_color(theme::a(0xffffff, 0.09))
                        .cursor_pointer()
                        .hover(|s| s.bg(theme::a(0xffffff, 0.1)))
                        .on_click(cx.listener(|app, _, window, cx| app.pick_folder(window, cx)))
                        .child(icons::icon(icons::MORE, 15.0, theme::a(0xf0fbf8, 0.65))),
                )
                .child(
                    div()
                        .id("toolbar-immersive")
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(30.0))
                        .rounded(px(9.0))
                        .bg(theme::a(0xffffff, 0.045))
                        .border_1()
                        .border_color(theme::a(0xffffff, 0.09))
                        .cursor_pointer()
                        .hover(|s| s.bg(theme::a(0xffffff, 0.1)))
                        .on_click(cx.listener(|app, _, window, cx| app.enter_immersive(window, cx)))
                        .child(icons::icon(icons::EXPAND, 15.0, theme::a(0xf0fbf8, 0.65))),
                )
        };

        let head = div()
            .flex()
            .flex_none()
            .items_end()
            .justify_between()
            .h(px(70.0))
            .px(px(4.0))
            .pb(px(4.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(9.0))
                    .child(
                        div()
                            .font(theme::sans(600.0))
                            .text_size(px(34.0))
                            .text_color(theme::c(0xf7fffd))
                            .child(folder_name),
                    )
                    .child(
                        div()
                            .max_w(px(560.0))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_size(px(10.0))
                            .font(theme::ui(400.0))
                            .text_color(theme::a(0xeffbf8, 0.47))
                            .child(subline),
                    ),
            )
            .child(tools);

        let panel_bg = linear_gradient(
            145.0,
            linear_color_stop(theme::a(0xffffff, 0.075), 0.0),
            linear_color_stop(theme::a(0xffffff, 0.024), 1.0),
        );

        let mut panel = div()
            .id("grid-scroll")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.0))
            .gap(px(7.0))
            .p(px(11.0))
            .rounded(px(20.0))
            .border_1()
            .border_color(theme::a(0xffffff, 0.105))
            .bg(panel_bg)
            .overflow_y_scroll();

        if self.root.is_some() && self.filter == Filter::All && !self.listing.folders.is_empty() {
            let mut folder_row = div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(6.0))
                .h(px(32.0))
                .px(px(2.0));
            let folders = self.listing.folders.clone();
            for (index, name) in folders.iter().enumerate() {
                let name_for_click = name.clone();
                folder_row = folder_row.child(
                    div()
                        .id(ElementId::named_usize("folder-chip", index))
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .h(px(28.0))
                        .px(px(8.0))
                        .rounded(px(9.0))
                        .bg(theme::a(0xffffff, 0.05))
                        .border_1()
                        .border_color(theme::a(0xffffff, 0.085))
                        .cursor_pointer()
                        .hover(|s| s.bg(theme::a(0xffffff, 0.1)))
                        .child(icons::icon(icons::FOLDER, 12.0, theme::a(0x8ff9e3, 0.78)))
                        .child(
                            div()
                                .text_size(px(9.5))
                                .text_color(theme::a(0xf4fffc, 0.76))
                                .child(name.clone()),
                        )
                        .child(icons::icon(icons::CHEV_RIGHT, 9.0, theme::a(0xeffbf8, 0.28)))
                        .on_click(cx.listener(move |app, _, _, cx| {
                            app.enter_subfolder(name_for_click.clone(), cx)
                        })),
                );
            }
            folder_row = folder_row.child(
                div()
                    .ml_auto()
                    .font(theme::mono(400.0))
                    .text_size(px(8.0))
                    .text_color(theme::a(0xeffbf8, 0.3))
                    .child(format!("{} {}", self.listing.folders.len(), t(loc, SUBFOLDERS))),
            );
            panel = panel.child(folder_row);
        }

        if self.root.is_none() {
            panel = panel.child(self.render_no_folder(cx));
        } else if let Some(error) = &self.error {
            panel = panel.child(self.render_message(format!("{}: {error}", t(loc, EMPTY_TITLE))));
        } else if indices.is_empty() {
            let text = if self.query.trim().is_empty() {
                format!("{}\n{}", t(loc, EMPTY_TITLE), t(loc, EMPTY_HINT))
            } else {
                format!(
                    "{}\n“{}”  ·  Esc {}",
                    t(loc, SEARCH_EMPTY),
                    self.query.trim(),
                    t(loc, CLEAR_SEARCH)
                )
            };
            panel = panel.child(self.render_message(text));
        } else {
            let rows = self.build_rows(&indices, panel_inner_w, 150.0, 7.0);
            for row in rows {
                let mut row_div = div().flex().flex_none().gap(px(7.0)).h(px(row.height));
                for (index, tile_w) in row.tiles {
                    let tile = self.render_tile(index, tile_w, row.height, cx);
                    row_div = row_div.child(tile);
                }
                panel = panel.child(row_div);
            }
        }

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.0))
            .ml(px(12.0))
            .mr(px(26.0))
            .mb(px(16.0))
            .child(head)
            .child(panel)
    }

    fn render_immersive(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let loc = self.locale;
        let counts = self.listing.counts();
        let indices = self.visible_indices();
        let avail = (width - 28.0).max(180.0);

        let mut grid = div()
            .id("immersive-grid")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.0))
            .gap(px(8.0))
            .p(px(14.0))
            .overflow_y_scroll();

        if self.root.is_none() {
            grid = grid.child(self.render_no_folder(cx));
        } else if let Some(error) = &self.error {
            grid = grid.child(self.render_message(format!("{}: {error}", t(loc, EMPTY_TITLE))));
        } else if indices.is_empty() {
            let text = if self.query.trim().is_empty() {
                format!("{}\n{}", t(loc, EMPTY_TITLE), t(loc, EMPTY_HINT))
            } else {
                format!(
                    "{}\n“{}”  ·  Esc {}",
                    t(loc, SEARCH_EMPTY),
                    self.query.trim(),
                    t(loc, CLEAR_SEARCH)
                )
            };
            grid = grid.child(self.render_message(text));
        } else {
            let rows = self.build_rows(&indices, avail, 152.0, 8.0);
            for row in rows {
                let mut row_div = div().flex().flex_none().gap(px(8.0)).h(px(row.height));
                for (index, tile_w) in row.tiles {
                    row_div = row_div.child(self.render_tile(index, tile_w, row.height, cx));
                }
                grid = grid.child(row_div);
            }
        }

        let mut container = div()
            .relative()
            .flex()
            .flex_1()
            .size_full()
            .min_h(px(0.0))
            .overflow_hidden()
            .child(grid);

        if self.hud_visible {
            let folder = self.folder_title();
            let left = div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .h(px(40.0))
                .px(px(12.0))
                .rounded(px(13.0))
                .bg(theme::a(0x081319, 0.8))
                .border_1()
                .border_color(theme::a(0xffffff, 0.14))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(24.0))
                        .rounded(px(8.0))
                        .bg(linear_gradient(
                            140.0,
                            linear_color_stop(theme::c(0x7bffdf), 0.0),
                            linear_color_stop(theme::c(0xb1a9ff), 1.0),
                        ))
                        .text_color(theme::c(0x06110f))
                        .font(theme::sans(800.0))
                        .text_size(px(12.0))
                        .child("X"),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .font(theme::sans(700.0))
                        .text_color(theme::c(0xf5fffc))
                        .child(t(loc, APP_NAME)),
                )
                .child(div().text_size(px(10.0)).text_color(theme::a(0xebfaf7, 0.25)).child("/"))
                .child(
                    div()
                        .max_w(px(160.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(px(10.0))
                        .text_color(theme::a(0xebfaf7, 0.62))
                        .child(folder),
                )
                .child(
                    div()
                        .font(theme::mono(400.0))
                        .text_size(px(8.0))
                        .text_color(theme::a(0x9cefdc, 0.72))
                        .child(format!("{} 项", self.listing.items.len())),
                );

            let mut pills = div()
                .flex()
                .items_center()
                .gap(px(3.0))
                .p(px(4.0))
                .rounded_full()
                .bg(theme::a(0x071015, 0.66))
                .border_1()
                .border_color(theme::a(0xffffff, 0.1));
            for (i, filter) in Filter::ALL.into_iter().enumerate() {
                let msg: Msg = match filter {
                    Filter::All => FILTER_ALL,
                    Filter::Photo => FILTER_PHOTO,
                    Filter::Video => FILTER_VIDEO,
                    Filter::Live => FILTER_LIVE,
                    Filter::Audio => FILTER_AUDIO,
                };
                let active = self.filter == filter;
                let count = counts[i];
                pills = pills.child(
                    div()
                        .id(ElementId::named_usize("imm-filter", i))
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .h(px(28.0))
                        .px(px(9.0))
                        .rounded_full()
                        .cursor_pointer()
                        .when(active, |el| el.bg(theme::a(0xe7fff9, 0.95)))
                        .when(!active, |el| {
                            el.bg(theme::a(0xffffff, 0.03))
                                .hover(|s| s.bg(theme::a(0xffffff, 0.09)))
                        })
                        .text_size(px(8.5))
                        .font(if active { theme::sans(600.0) } else { theme::sans(400.0) })
                        .text_color(if active {
                            theme::c(0x071411)
                        } else {
                            theme::a(0xeffbf8, 0.58)
                        })
                        .child(t(loc, msg))
                        .child(
                            div()
                                .font(theme::mono(400.0))
                                .text_size(px(7.5))
                                .text_color(if active {
                                    theme::a(0x071411, 0.48)
                                } else {
                                    theme::a(0xeffbf8, 0.34)
                                })
                                .child(format!("{count}")),
                        )
                        .on_click(cx.listener(move |app, _, _, cx| app.set_filter(filter, cx))),
                );
            }

            let exit = div()
                .id("immersive-exit")
                .flex()
                .items_center()
                .gap(px(7.0))
                .h(px(40.0))
                .px(px(12.0))
                .rounded(px(13.0))
                .bg(theme::a(0x081319, 0.8))
                .border_1()
                .border_color(theme::a(0xffffff, 0.14))
                .cursor_pointer()
                .hover(|s| s.bg(theme::a(0xffffff, 0.12)))
                .on_click(cx.listener(|app, _, window, cx| app.exit_immersive(window, cx)))
                .child(icons::icon(icons::EXPAND, 14.0, theme::c(0x8ff9e3)))
                .child(
                    div()
                        .font(theme::mono(400.0))
                        .text_size(px(8.5))
                        .text_color(theme::a(0xf4fffc, 0.86))
                        .child("F11 / Esc 退出"),
                );

            let hud = div()
                .absolute()
                .top(px(14.0))
                .left(px(16.0))
                .right(px(16.0))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(left)
                .child(pills)
                .child(exit);

            let hint = div()
                .absolute()
                .bottom(px(14.0))
                .left(px(0.0))
                .right(px(0.0))
                .flex()
                .justify_center()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .h(px(32.0))
                        .px(px(14.0))
                        .rounded_full()
                        .bg(theme::a(0x061015, 0.66))
                        .border_1()
                        .border_color(theme::a(0xffffff, 0.13))
                        .font(theme::mono(400.0))
                        .text_size(px(8.5))
                        .text_color(theme::a(0xf4fffc, 0.66))
                        .child("移动鼠标显示工具栏 · 静止 2.5 秒自动隐藏 HUD · Esc / F11 退出"),
                );

            container = container.child(hud).child(hint);
        }

        container
    }

    fn render_message(&self, text: String) -> Div {
        div()
            .flex()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(8.0))
            .text_size(px(11.0))
            .text_color(theme::a(0xeffbf8, 0.46))
            .child(text)
    }

    fn render_no_folder(&self, cx: &mut Context<Self>) -> Div {
        let loc = self.locale;
        div()
            .flex()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(14.0))
            .child(
                div()
                    .font(theme::sans(600.0))
                    .text_size(px(34.0))
                    .text_color(theme::c(0xf7fffd))
                    .child(t(loc, EMPTY_NO_FOLDER_TITLE)),
            )
            .child(
                div()
                    .max_w(px(440.0))
                    .text_size(px(11.5))
                    .font(theme::ui(400.0))
                    .text_color(theme::a(0xeffbf8, 0.55))
                    .child(t(loc, EMPTY_NO_FOLDER_HINT)),
            )
            .child(
                div()
                    .id("empty-open-folder")
                    .flex()
                    .items_center()
                    .gap(px(7.0))
                    .h(px(40.0))
                    .px(px(17.0))
                    .rounded_full()
                    .bg(linear_gradient(
                        135.0,
                        linear_color_stop(theme::c(0x80ffe2), 0.0),
                        linear_color_stop(theme::c(0xb1a9ff), 1.0),
                    ))
                    .cursor_pointer()
                    .text_size(px(11.0))
                    .font(theme::sans(600.0))
                    .text_color(theme::c(0x061411))
                    .child(icons::icon(icons::FOLDER, 14.0, theme::c(0x061411)))
                    .child("选择文件夹")
                    .on_click(cx.listener(|app, _, window, cx| app.pick_folder(window, cx))),
            )
            .when(!self.recent.is_empty(), |el| {
                let mut block = div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .w(px(420.0))
                    .mt(px(10.0))
                    .child(
                        div()
                            .text_size(px(9.0))
                            .font(theme::mono(400.0))
                            .text_color(theme::a(0xeffbf8, 0.36))
                            .child(t(loc, RECENT)),
                    );
                for (i, path) in self.recent.iter().take(4).enumerate() {
                    let path_click = path.clone();
                    let name = path
                        .file_name()
                        .map(|name| name.to_string_lossy().to_string())
                        .unwrap_or_else(|| path.to_string_lossy().to_string());
                    block = block.child(
                        div()
                            .id(ElementId::named_usize("empty-recent", i))
                            .flex()
                            .items_center()
                            .gap(px(9.0))
                            .h(px(36.0))
                            .px(px(11.0))
                            .rounded(px(10.0))
                            .bg(theme::a(0xffffff, 0.045))
                            .border_1()
                            .border_color(theme::a(0xffffff, 0.075))
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::a(0xffffff, 0.09)))
                            .on_click(cx.listener(move |app, _, _, cx| {
                                app.open_root(path_click.clone(), cx)
                            }))
                            .child(icons::icon(icons::FOLDER, 13.0, theme::a(0x8ff9e3, 0.75)))
                            .child(
                                div()
                                    .flex_1()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .text_size(px(10.0))
                                    .text_color(theme::a(0xf4fffc, 0.82))
                                    .child(name),
                            )
                            .child(icons::icon(icons::CHEV_RIGHT, 11.0, theme::a(0xeffbf8, 0.35))),
                    );
                }
                el.child(block)
            })
    }

    fn render_context_menu(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let state = self.context_menu?;
        let item = self.listing.items.get(state.index)?;
        let path = item.path.clone();
        let x = state.x.min((self.width - 232.0).max(8.0)).max(8.0);
        let y = state.y.min((self.height - 262.0).max(8.0)).max(8.0);

        let row = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .flex()
                .items_center()
                .h(px(32.0))
                .px(px(10.0))
                .rounded(px(8.0))
                .cursor_pointer()
                .text_size(px(10.0))
                .text_color(theme::a(0xf2fffc, 0.82))
                .hover(|s| s.bg(theme::a(0xffffff, 0.08)))
                .child(label)
        };

        let mut menu = div()
            .id("context-menu")
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(220.0))
            .p(px(6.0))
            .flex()
            .flex_col()
            .gap(px(1.0))
            .rounded(px(14.0))
            .bg(theme::a(0x0b161c, 0.97))
            .border_1()
            .border_color(theme::a(0xffffff, 0.14));

        let path_open = path.clone();
        menu = menu.child(row("ctx-open", "用系统默认应用打开").on_mouse_down(MouseButton::Left, cx.listener(
            move |app, _, _, cx| {
                app.open_with_system(&path_open, cx);
            },
        )));
        let path_reveal = path.clone();
        menu = menu.child(
            row("ctx-reveal", "在资源管理器中显示").on_mouse_down(MouseButton::Left, cx.listener(move |app, _, _, cx| {
                app.reveal_in_explorer(&path_reveal, cx);
            })),
        );
        let path_copy = path.clone();
        menu = menu.child(row("ctx-copy", "复制文件路径").on_mouse_down(MouseButton::Left, cx.listener(
            move |app, _, _, cx| {
                app.copy_item_path(&path_copy, cx);
            },
        )));
        if item.kind == MediaKind::Image {
            let idx = state.index;
            menu = menu.child(row("ctx-info", "查看信息").on_mouse_down(MouseButton::Left, cx.listener(
                move |app, _, window, cx| {
                    app.context_menu = None;
                    app.viewer = Some(idx);
                    app.info_open = true;
                    app.slideshow = false;
                    app.slideshow_paused = false;
                    app.last_slide = Instant::now();
                    window.focus(&app.focus, cx);
                    cx.notify();
                },
            )));
        }
        Some(menu)
    }

    fn render_shortcuts_overlay(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let zh = self.locale == Locale::ZhCn;
        let scrim = div()
            .id("shortcuts-scrim")
            .absolute()
            .inset_0()
            .bg(theme::a(0x020609, 0.62))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|app, _, _, cx| {
                    app.shortcuts_open = false;
                    cx.notify();
                }),
            );
        let key_row = |keys: &'static str, label: &'static str| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .h(px(24.0))
                .border_b_1()
                .border_color(theme::a(0xffffff, 0.055))
                .child(
                    div()
                        .text_size(px(9.5))
                        .text_color(theme::a(0xeffbf8, 0.65))
                        .child(label),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .h(px(19.0))
                        .px(px(6.0))
                        .rounded(px(5.0))
                        .bg(theme::a(0xffffff, 0.06))
                        .border_1()
                        .border_color(theme::a(0xffffff, 0.1))
                        .font(theme::mono(400.0))
                        .text_size(px(7.5))
                        .text_color(theme::a(0xeffbf8, 0.58))
                        .child(keys),
                )
        };
        let group = |title: &'static str, rows: Vec<(&'static str, &'static str)>| {
            let mut g = div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .mb(px(3.0))
                        .text_size(px(8.0))
                        .font(theme::sans(600.0))
                        .text_color(theme::a(0x8ff9e3, 0.68))
                        .child(title),
                );
            for (keys, label) in rows {
                g = g.child(key_row(keys, label));
            }
            g
        };
        let (g1, g2) = if zh {
            (
                vec![
                    ("全局", vec![
                        ("Ctrl O", "打开文件夹"),
                        ("Ctrl Shift O", "打开文件"),
                        ("Ctrl K", "命令面板"),
                        ("Ctrl F", "聚焦搜索"),
                        ("Ctrl ,", "设置"),
                        ("?", "快捷键面板"),
                        ("F5", "重新读取文件夹"),
                        ("Alt ← / →", "后退 / 前进"),
                        ("Alt ↑", "返回上级"),
                        ("1–5", "切换筛选"),
                    ]),
                    ("浏览与沉浸", vec![
                        ("方向键", "移动网格焦点"),
                        ("Enter / Space", "打开聚焦项"),
                        ("Esc", "清除焦点 / 退出"),
                        ("F11", "沉浸浏览 / 单文件最大化"),
                    ]),
                ],
                vec![
                    ("查看器", vec![
                        ("Esc", "关闭 / 返回上一层"),
                        ("← / →", "上一个 / 下一个"),
                        ("Home / End", "首张 / 末张"),
                        ("I", "信息面板"),
                        ("S", "幻灯片"),
                        ("Space", "幻灯片暂停 / 实况播放"),
                        ("R / Shift R", "旋转 90°"),
                        ("+ / - / 0 / 1", "缩放 / 适应 / 100%"),
                        ("F11", "最大化 / 还原"),
                    ]),
                    ("音乐与 Now Playing", vec![
                        ("Space", "播放 / 暂停"),
                        ("← / →", "上一首 / 下一首"),
                        ("F11", "最大化 / 还原"),
                        ("Esc", "退出最大化 / 关闭并停止"),
                    ]),
                ],
            )
        } else {
            (
                vec![
                    ("Global", vec![
                        ("Ctrl O", "Open folder"),
                        ("Ctrl Shift O", "Open file"),
                        ("Ctrl K", "Command palette"),
                        ("Ctrl F", "Focus search"),
                        ("Ctrl ,", "Settings"),
                        ("?", "Shortcuts panel"),
                        ("F5", "Reload folder"),
                        ("Alt ← / →", "Back / forward"),
                        ("Alt ↑", "Go up"),
                        ("1–5", "Switch filter"),
                    ]),
                    ("Browse & immersive", vec![
                        ("Arrows", "Move grid focus"),
                        ("Enter / Space", "Open focused item"),
                        ("Esc", "Clear focus / exit"),
                        ("F11", "Immersive / maximize single file"),
                    ]),
                ],
                vec![
                    ("Viewer", vec![
                        ("Esc", "Close / go back"),
                        ("← / →", "Previous / next"),
                        ("Home / End", "First / last"),
                        ("I", "Info panel"),
                        ("S", "Slideshow"),
                        ("Space", "Slideshow pause / Live play"),
                        ("R / Shift R", "Rotate 90°"),
                        ("+ / - / 0 / 1", "Zoom / fit / 100%"),
                        ("F11", "Maximize / restore"),
                    ]),
                    ("Music & Now Playing", vec![
                        ("Space", "Play / pause"),
                        ("← / →", "Previous / next track"),
                        ("F11", "Maximize / restore"),
                        ("Esc", "Exit maximize / close & stop"),
                    ]),
                ],
            )
        };
        let mut cols = div().id("shortcuts-cols").flex().gap(px(26.0)).flex_1().min_h(px(0.0)).overflow_y_scroll().p(px(16.0));
        let build_col = |groups: Vec<(&'static str, Vec<(&'static str, &'static str)>)>| {
            let mut col = div().flex().flex_col().flex_1().gap(px(14.0));
            for (title, rows) in groups {
                col = col.child(group(title, rows));
            }
            col
        };
        cols = cols.child(build_col(g1)).child(build_col(g2));

        div()
            .id("shortcuts-layer")
            .absolute()
            .inset_0()
            .child(scrim)
            .child(
                div()
                    .id("shortcuts-panel")
                    .absolute()
                    .left(px(((self.width - 720.0) / 2.0).max(12.0)))
                    .top(px(((self.height - 600.0) / 2.0).max(12.0)))
                    .w(px(720.0))
                    .h(px(600.0))
                    .rounded(px(20.0))
                    .bg(theme::a(0x0b171d, 0.98))
                    .border_1()
                    .border_color(theme::a(0xffffff, 0.16))
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .on_mouse_down(MouseButton::Left, |_, _, _| {})
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_between()
                            .h(px(52.0))
                            .px(px(20.0))
                            .border_b_1()
                            .border_color(theme::a(0xffffff, 0.08))
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .font(theme::sans(600.0))
                                    .text_color(theme::c(0xf7fffd))
                                    .child(if zh { "键盘快捷键" } else { "Keyboard shortcuts" }),
                            )
                            .child(
                                div()
                                    .id("shortcuts-close")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(30.0))
                                    .rounded(px(9.0))
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme::a(0xffffff, 0.1)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|app, _, _, cx| {
                                            app.shortcuts_open = false;
                                            cx.notify();
                                        }),
                                    )
                                    .child(icons::icon(icons::CLOSE, 14.0, theme::a(0xeffbf8, 0.6))),
                            ),
                    )
                    .child(cols),
            )
    }

    fn render_toast(&self) -> Option<Div> {
        let (text, _) = self.toast.as_ref()?;
        let bottom = if self.immersive && self.hud_visible {
            54.0
        } else {
            22.0
        };
        Some(
            div()
                .absolute()
                .bottom(px(bottom))
                .left(px(0.0))
                .right(px(0.0))
                .flex()
                .justify_center()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .h(px(36.0))
                        .px(px(16.0))
                        .rounded_full()
                        .bg(theme::a(0x0b161c, 0.96))
                        .border_1()
                        .border_color(theme::a(0xffffff, 0.15))
                        .text_size(px(10.5))
                        .text_color(theme::a(0xf4fffc, 0.9))
                        .child(text.clone()),
                ),
        )
    }

    fn setting_toggle(
        &self,
        id: &'static str,
        title: String,
        desc: String,
        active: bool,
        cx: &mut Context<Self>,
        action: fn(&mut XMediaApp, &mut Context<XMediaApp>),
    ) -> Div {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_size(px(10.5))
                            .font(theme::sans(600.0))
                            .text_color(theme::a(0xf4fffc, 0.86))
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(9.0))
                            .text_color(theme::a(0xeffbf8, 0.45))
                            .child(desc),
                    ),
            )
            .child(
                div()
                    .id(id)
                    .relative()
                    .flex()
                    .flex_none()
                    .w(px(34.0))
                    .h(px(19.0))
                    .rounded_full()
                    .cursor_pointer()
                    .bg(if active {
                        theme::a(0x6dffda, 0.35)
                    } else {
                        theme::a(0xffffff, 0.1)
                    })
                    .border_1()
                    .border_color(if active {
                        theme::a(0x7bffdf, 0.45)
                    } else {
                        theme::a(0xffffff, 0.14)
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |app, _, _, cx| action(app, cx)),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(2.0))
                            .left(px(if active { 17.0 } else { 2.0 }))
                            .size(px(13.0))
                            .rounded_full()
                            .bg(if active {
                                theme::c(0x8ff9e3)
                            } else {
                                theme::a(0xeffbf8, 0.55)
                            }),
                    ),
            )
    }

    fn render_settings_overlay(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let zh = self.locale == Locale::ZhCn;
        let scrim = div()
            .id("settings-scrim")
            .absolute()
            .inset_0()
            .bg(theme::a(0x020609, 0.62))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|app, _, _, cx| {
                    app.settings_open = false;
                    app.settings_status = None;
                    cx.notify();
                }),
            );

        let lang_button = |id: &'static str, label: &'static str, active: bool, locale: Locale| {
            let mut b = div()
                .id(id)
                .flex()
                .items_center()
                .justify_center()
                .h(px(30.0))
                .px(px(14.0))
                .rounded(px(9.0))
                .cursor_pointer()
                .text_size(px(10.0))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |app, _, _, cx| app.toggle_locale(locale, cx)),
                )
                .child(label);
            if active {
                b = b
                    .bg(theme::a(0xe7fff9, 0.95))
                    .text_color(theme::c(0x071411))
                    .font(theme::sans(600.0));
            } else {
                b = b
                    .bg(theme::a(0xffffff, 0.06))
                    .border_1()
                    .border_color(theme::a(0xffffff, 0.09))
                    .text_color(theme::a(0xf2fffc, 0.68))
                    .hover(|s| s.bg(theme::a(0xffffff, 0.12)));
            }
            b
        };

        let cache_path = x_media_engine::cache_root().to_string_lossy().to_string();
        let status = self.settings_status.clone();

        let mut panel = div()
            .id("settings-panel")
            .absolute()
            .left(px(((self.width - 680.0) / 2.0).max(12.0)))
            .top(px(((self.height - 520.0) / 2.0).max(12.0)))
            .w(px(680.0))
            .h(px(520.0))
            .rounded(px(20.0))
            .bg(theme::a(0x0b171d, 0.98))
            .border_1()
            .border_color(theme::a(0xffffff, 0.16))
            .flex()
            .flex_col()
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, _| {})
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_between()
                    .h(px(52.0))
                    .px(px(20.0))
                    .border_b_1()
                    .border_color(theme::a(0xffffff, 0.08))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font(theme::sans(600.0))
                            .text_color(theme::c(0xf7fffd))
                            .child(if zh { "设置" } else { "Settings" }),
                    )
                    .child(
                        div()
                            .id("settings-close")
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(30.0))
                            .rounded(px(9.0))
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::a(0xffffff, 0.1)))
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.settings_open = false;
                                app.settings_status = None;
                                cx.notify();
                            }))
                            .child(icons::icon(icons::CLOSE, 14.0, theme::a(0xeffbf8, 0.6))),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(0.0))
                    .p(px(22.0))
                    .gap(px(16.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(16.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .font(theme::sans(600.0))
                                            .text_color(theme::a(0xf4fffc, 0.86))
                                            .child(if zh { "界面语言" } else { "Language" }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(9.0))
                                            .text_color(theme::a(0xeffbf8, 0.45))
                                            .child(if zh {
                                                "立即生效，并保存到本机设置"
                                            } else {
                                                "Applies immediately and is saved locally"
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(lang_button(
                                        "lang-zh",
                                        "简体中文",
                                        self.locale == Locale::ZhCn,
                                        Locale::ZhCn,
                                    ))
                                    .child(lang_button(
                                        "lang-en",
                                        "English",
                                        self.locale == Locale::EnUs,
                                        Locale::EnUs,
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .p(px(14.0))
                            .rounded(px(14.0))
                            .bg(theme::a(0xffffff, 0.045))
                            .border_1()
                            .border_color(theme::a(0xffffff, 0.08))
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .font(theme::sans(600.0))
                                            .text_color(theme::a(0xf4fffc, 0.86))
                                            .child(if zh { "幻灯片间隔" } else { "Slideshow interval" }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(9.0))
                                            .text_color(theme::a(0xeffbf8, 0.45))
                                            .child(if zh {
                                                "自动播放照片与实况（当前文件夹全部）"
                                            } else {
                                                "Auto-advance photos and Live Photos in this folder"
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(5.0))
                                    .children([3u64, 5, 8].into_iter().map(|secs| {
                                        let active = self.slideshow_secs == secs;
                                        let mut button = div()
                                            .id(ElementId::named_usize("slideshow-secs", secs as usize))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .h(px(28.0))
                                            .px(px(11.0))
                                            .rounded(px(8.0))
                                            .cursor_pointer()
                                            .text_size(px(9.0))
                                            .font(theme::mono(if active { 600.0 } else { 400.0 }))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |app, _, _, cx| {
                                                    app.slideshow_secs = secs;
                                                    app.save_settings();
                                                    cx.notify();
                                                }),
                                            )
                                            .child(format!("{secs}s"));
                                        if active {
                                            button = button
                                                .bg(theme::a(0xe7fff9, 0.95))
                                                .text_color(theme::c(0x071411));
                                        } else {
                                            button = button
                                                .bg(theme::a(0xffffff, 0.06))
                                                .border_1()
                                                .border_color(theme::a(0xffffff, 0.09))
                                                .text_color(theme::a(0xf2fffc, 0.62))
                                                .hover(|s| s.bg(theme::a(0xffffff, 0.12)));
                                        }
                                        button
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .p(px(14.0))
                            .rounded(px(14.0))
                            .bg(theme::a(0xffffff, 0.045))
                            .border_1()
                            .border_color(theme::a(0xffffff, 0.08))
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(self.setting_toggle(
                                "settings-autoplay",
                                if zh { "自动播放下一个视频".to_string() } else { "Auto-play next video".to_string() },
                                if zh { "当前筛选的视频播完后自动打开下一个；默认关闭".to_string() } else { "Open the next video in the current filter after one ends; off by default".to_string() },
                                self.autoplay_next_video,
                                cx,
                                XMediaApp::toggle_autoplay_next_video,
                            ))
                            .child(self.setting_toggle(
                                "settings-hover-live",
                                if zh { "悬停静音预览实况".to_string() } else { "Mute preview Live Photos on hover".to_string() },
                                if zh { "网格悬停约 0.4 秒后静音循环播放配对片段".to_string() } else { "After ~0.4s hover, loop the paired clip muted in the grid".to_string() },
                                self.hover_live_preview,
                                cx,
                                XMediaApp::toggle_hover_live_preview,
                            )),
                    )
                    .child(
                        div()
                            .p(px(14.0))
                            .rounded(px(14.0))
                            .bg(theme::a(0xffffff, 0.045))
                            .border_1()
                            .border_color(theme::a(0xffffff, 0.08))
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .font(theme::sans(600.0))
                                    .text_color(theme::a(0xf4fffc, 0.86))
                                    .child(if zh { "缓存" } else { "Cache" }),
                            )
                            .child(
                                div()
                                    .font(theme::mono(400.0))
                                    .text_size(px(8.5))
                                    .text_color(theme::a(0xeffbf8, 0.45))
                                    .child(cache_path),
                            )
                            .child(
                                div()
                                    .text_size(px(9.0))
                                    .text_color(theme::a(0xeffbf8, 0.45))
                                    .child(if zh {
                                        "缩略图、封面与视频代理缓存；不影响源文件夹"
                                    } else {
                                        "Thumbnails, covers and video proxies; source folders are untouched"
                                    }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(
                                        div()
                                            .id("settings-clear-cache")
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .h(px(30.0))
                                            .px(px(14.0))
                                            .rounded(px(9.0))
                                            .bg(theme::a(0x5bffdb, 0.08))
                                            .border_1()
                                            .border_color(theme::a(0x6cffe0, 0.2))
                                            .cursor_pointer()
                                            .text_size(px(9.5))
                                            .text_color(theme::c(0x8ff9e3))
                                            .hover(|s| s.bg(theme::a(0x5bffdb, 0.16)))
                                            .on_click(cx.listener(|app, _, _, cx| {
                                                let zh = app.locale == Locale::ZhCn;
                                                app.settings_status = Some(match x_media_engine::clear_cache() {
                                                    Ok(()) => if zh {
                                                        "缓存已清理".to_string()
                                                    } else {
                                                        "Cache cleared".to_string()
                                                    },
                                                    Err(err) => if zh {
                                                        format!("清理失败：{err}")
                                                    } else {
                                                        format!("Clear failed: {err}")
                                                    },
                                                });
                                                cx.notify();
                                            }))
                                            .child(if zh { "清理缓存" } else { "Clear cache" }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(9.0))
                                            .text_color(theme::a(0x8ff9e3, 0.85))
                                            .child(status.unwrap_or_default()),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .p(px(14.0))
                            .rounded(px(14.0))
                            .bg(theme::a(0xffffff, 0.045))
                            .border_1()
                            .border_color(theme::a(0xffffff, 0.08))
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(5.0))
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .font(theme::sans(600.0))
                                            .text_color(theme::a(0xf4fffc, 0.86))
                                            .child(if zh { "恢复上次会话" } else { "Restore last session" }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(9.0))
                                            .text_color(theme::a(0xeffbf8, 0.48))
                                            .child(if zh {
                                                "启动时回到上次文件夹、筛选与排序；窗口状态始终保存；不恢复播放曲目"
                                            } else {
                                                "Reopens the last folder, filter and sort on launch; window state is always saved; playback is never restored"
                                            }),
                                    ),
                            )
                            .child({
                                let active = self.restore_session;
                                div()
                                    .id("settings-restore-session")
                                    .relative()
                                    .flex()
                                    .flex_none()
                                    .w(px(34.0))
                                    .h(px(19.0))
                                    .rounded_full()
                                    .cursor_pointer()
                                    .bg(if active {
                                        theme::a(0x6dffda, 0.35)
                                    } else {
                                        theme::a(0xffffff, 0.1)
                                    })
                                    .border_1()
                                    .border_color(if active {
                                        theme::a(0x7bffdf, 0.45)
                                    } else {
                                        theme::a(0xffffff, 0.14)
                                    })
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|app, _, _, cx| {
                                            app.restore_session = !app.restore_session;
                                            app.save_settings();
                                            cx.notify();
                                        }),
                                    )
                                    .child(
                                        div()
                                            .absolute()
                                            .top(px(2.0))
                                            .left(px(if active { 17.0 } else { 2.0 }))
                                            .size(px(13.0))
                                            .rounded_full()
                                            .bg(if active {
                                                theme::c(0x8ff9e3)
                                            } else {
                                                theme::a(0xeffbf8, 0.55)
                                            }),
                                    )
                            }),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_size(px(9.0))
                            .text_color(theme::a(0xeffbf8, 0.35))
                            .child("X Media v0.1.0 · Aurora Glass")
                            .child(if zh { "Esc 关闭" } else { "Esc to close" }),
                    ),
            );

        panel = div()
            .id("settings-layer")
            .absolute()
            .inset_0()
            .child(scrim)
            .child(panel);

        panel
    }

    fn render_command_palette(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let zh = self.locale == Locale::ZhCn;
        let entries = self.filtered_commands();
        let selected = self
            .command_selected
            .min(entries.len().saturating_sub(1));
        let scrim = div()
            .id("cmd-scrim")
            .absolute()
            .inset_0()
            .bg(theme::a(0x020609, 0.6))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|app, _, _, cx| {
                    app.command_open = false;
                    cx.notify();
                }),
            );

        let mut list = div()
            .id("cmd-list")
            .flex()
            .flex_col()
            .gap(px(2.0))
            .p(px(8.0))
            .max_h(px(380.0))
            .overflow_y_scroll();
        if entries.is_empty() {
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(70.0))
                    .text_size(px(10.0))
                    .text_color(theme::a(0xeffbf8, 0.4))
                    .child(if zh { "没有匹配的命令" } else { "No matching commands" }),
            );
        }
        for (i, (zh_label, en_label, hint, action)) in entries.iter().enumerate() {
            let label = if zh { zh_label.clone() } else { en_label.clone() };
            let hint = hint.clone();
            let action = *action;
            let active = i == selected;
            let mut row = div()
                .id(ElementId::named_usize("cmd-item", i))
                .flex()
                .flex_none()
                .items_center()
                .gap(px(9.0))
                .h(px(36.0))
                .px(px(10.0))
                .rounded(px(10.0))
                .cursor_pointer()
                .text_size(px(10.5))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |app, _, window, cx| {
                        app.execute_command(action, window, cx);
                    }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(label),
                );
            if !hint.is_empty() {
                row = row.child(
                    div()
                        .font(theme::mono(400.0))
                        .text_size(px(8.0))
                        .text_color(theme::a(0xeffbf8, 0.38))
                        .child(hint),
                );
            }
            if active {
                row = row
                    .bg(linear_gradient(
                        90.0,
                        linear_color_stop(theme::a(0x6bffdf, 0.16), 0.0),
                        linear_color_stop(theme::a(0xffffff, 0.045), 0.72),
                    ))
                    .border_1()
                    .border_color(theme::a(0x7bffdf, 0.28))
                    .text_color(theme::c(0xf6fffd));
            } else {
                row = row.text_color(theme::a(0xf2fffc, 0.72));
            }
            list = list.child(row);
        }

        let input = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.0))
            .h(px(52.0))
            .px(px(16.0))
            .border_b_1()
            .border_color(theme::a(0xffffff, 0.095))
            .child(icons::icon(icons::SEARCH, 17.0, theme::a(0x8ff9e3, 0.9)))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(if self.command_query.is_empty() {
                        theme::a(0xeffbf8, 0.42)
                    } else {
                        theme::c(0xf3fffc)
                    })
                    .child(if self.command_query.is_empty() {
                        if zh {
                            "输入操作名称…".to_string()
                        } else {
                            "Type a command…".to_string()
                        }
                    } else {
                        self.command_query.clone()
                    }),
            )
            .child(
                div()
                    .w(px(1.5))
                    .h(px(18.0))
                    .rounded(px(1.0))
                    .bg(theme::c(0x73ffe0)),
            )
            .child(div().flex_1())
            .child(
                div()
                    .px(px(7.0))
                    .py(px(4.0))
                    .rounded(px(6.0))
                    .bg(theme::a(0xffffff, 0.07))
                    .border_1()
                    .border_color(theme::a(0xffffff, 0.09))
                    .font(theme::mono(400.0))
                    .text_size(px(8.0))
                    .text_color(theme::a(0xebfaf7, 0.47))
                    .child("Ctrl K"),
            );

        let panel = div()
            .id("cmd-palette")
            .absolute()
            .left(px(((self.width - 560.0) / 2.0).max(12.0)))
            .top(px(((self.height * 0.18) as f32).max(24.0)))
            .w(px(560.0))
            .rounded(px(20.0))
            .bg(theme::a(0x0b171d, 0.97))
            .border_1()
            .border_color(theme::a(0xffffff, 0.16))
            .flex()
            .flex_col()
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, _| {})
            .child(input)
            .child(list)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(10.0))
                    .h(px(32.0))
                    .px(px(14.0))
                    .border_t_1()
                    .border_color(theme::a(0xffffff, 0.085))
                    .font(theme::mono(400.0))
                    .text_size(px(8.0))
                    .text_color(theme::a(0xeffbf8, 0.38))
                    .child(if zh { "↑ ↓ 选择  ·  Enter 执行  ·  Esc 关闭" } else { "↑ ↓ select · Enter run · Esc close" }),
            );

        div()
            .id("cmd-layer")
            .absolute()
            .inset_0()
            .child(scrim)
            .child(panel)
    }

    fn render_now_playing(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let index = self.now_playing?;
        let item = self.listing.items.get(index)?;
        let title = item_display_title(item);
        let artist = item
            .artist
            .clone()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "未知艺术家".to_string());
        let album = item.album.clone().unwrap_or_default();
        let duration = if self.np_state.duration > 0.0 {
            self.np_state.duration
        } else {
            item.duration_ms.unwrap_or(0) as f32 / 1000.0
        };
        let position = self.np_state.position.min(duration.max(0.0));
        let progress = if duration > 0.0 {
            (position / duration).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let playing = self.np_state.playing && !self.np_state.paused;
        let seq = self.audio_sequence();

        let cover = if let Some(cover) = item.thumb.clone() {
            div()
                .relative()
                .flex()
                .flex_none()
                .size(px(270.0))
                .rounded(px(22.0))
                .overflow_hidden()
                .border_1()
                .border_color(theme::a(0xffffff, 0.24))
                .child(img(cover).size_full().object_fit(ObjectFit::Cover))
        } else {
            div()
                .relative()
                .flex()
                .flex_none()
                .size(px(270.0))
                .rounded(px(22.0))
                .border_1()
                .border_color(theme::a(0xffffff, 0.18))
                .bg(linear_gradient(
                    140.0,
                    linear_color_stop(theme::a(0x2b6b78, 0.8), 0.0),
                    linear_color_stop(theme::a(0x4c4682, 0.8), 1.0),
                ))
                .flex()
                .items_center()
                .justify_center()
                .child(icons::icon(icons::NOTE, 64.0, theme::a(0xf3fffc, 0.55)))
        };

        let control_btn = |id: &'static str,
                           data: &'static [u8],
                           big: bool,
                           cx: &mut Context<Self>,
                           action: fn(&mut XMediaApp, &mut Window, &mut Context<XMediaApp>)| {
            let size = if big { 52.0 } else { 42.0 };
            let mut b = div()
                .id(id)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(size))
                .rounded_full()
                .cursor_pointer()
                .on_click(cx.listener(move |app, _, window, cx| action(app, window, cx)));
            if big {
                b = b
                    .bg(theme::c(0xf3fffc))
                    .text_color(theme::c(0x071513))
                    .hover(|s| s.bg(theme::c(0xffffff)));
            } else {
                b = b
                    .bg(theme::a(0xffffff, 0.06))
                    .border_1()
                    .border_color(theme::a(0xffffff, 0.11))
                    .hover(|s| s.bg(theme::a(0xffffff, 0.12)));
            }
            b.child(icons::icon(
                data,
                if big { 18.0 } else { 16.0 },
                if big {
                    theme::c(0x071513)
                } else {
                    theme::a(0xf0fcf9, 0.78)
                },
            ))
        };

        let mut main_row = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(40.0))
            .px(px(40.0))
            .pt(px(28.0))
            .pb(px(18.0))
            .child(cover);

        let mut info = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.0))
            .child(
                div()
                    .font(theme::mono(400.0))
                    .text_size(px(9.0))
                    .text_color(theme::a(0xeffbf8, 0.5))
                    .child(format!(
                        "正在播放 · 来自专辑《{}》",
                        if album.is_empty() { title.clone() } else { album.clone() }
                    )),
            )
            .child(
                div()
                    .mt(px(10.0))
                    .text_size(px(42.0))
                    .font(theme::sans(600.0))
                    .text_color(theme::c(0xf8fffd))
                    .child(title),
            )
            .child(
                div()
                    .mt(px(8.0))
                    .text_size(px(14.0))
                    .font(theme::ui(500.0))
                    .text_color(theme::a(0xf0fffb, 0.82))
                    .child(artist),
            );

        if !album.is_empty() {
            info = info.child(
                div()
                    .mt(px(12.0))
                    .text_size(px(9.0))
                    .font(theme::mono(400.0))
                    .text_color(theme::a(0x8ff9e3, 0.85))
                    .child(album),
            );
        }

        let mut progress_bar = div()
            .relative()
            .w(px(420.0))
            .h(px(16.0))
            .flex()
            .items_center()
            .child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .right(px(0.0))
                    .top(px(6.0))
                    .h(px(4.0))
                    .rounded_full()
                    .bg(theme::a(0xffffff, 0.14)),
            );
        if progress > 0.0 {
            progress_bar = progress_bar.child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(6.0))
                    .h(px(4.0))
                    .w(px(420.0 * progress))
                    .rounded_full()
                    .bg(linear_gradient(
                        90.0,
                        linear_color_stop(theme::c(0x6dffda), 0.0),
                        linear_color_stop(theme::c(0xb1a9ff), 1.0),
                    )),
            );
        }
        let mut np_seek = div().absolute().inset_0().flex();
        for i in 0..20usize {
            np_seek = np_seek.child(
                div()
                    .id(ElementId::named_usize("np-seek", i))
                    .flex_1()
                    .h_full()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |app, _, _, cx| {
                            app.audio.seek(duration as f64 * (i as f64 + 0.5) / 20.0);
                            app.np_handled_finished = false;
                            cx.notify();
                        }),
                    ),
            );
        }
        progress_bar = progress_bar.child(np_seek);
        info = info
            .child(
                div()
                    .mt(px(18.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .font(theme::mono(400.0))
                            .text_size(px(8.5))
                            .text_color(theme::a(0xeffbf8, 0.55))
                            .child(format_duration(position)),
                    )
                    .child(progress_bar)
                    .child(
                        div()
                            .font(theme::mono(400.0))
                            .text_size(px(8.5))
                            .text_color(theme::a(0xeffbf8, 0.55))
                            .child(format_duration(duration)),
                    ),
            )
            .child(
                div()
                    .mt(px(16.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(control_btn("np-prev", icons::PREV, false, cx, |app, window, cx| {
                        app.np_step(-1, window, cx)
                    }))
                    .child(control_btn(
                        "np-toggle",
                        if playing { icons::PAUSE } else { icons::PLAY },
                        true,
                        cx,
                        |app, _, cx| {
                            app.audio.toggle_pause();
                            cx.notify();
                        },
                    ))
                    .child(control_btn("np-next", icons::NEXT, false, cx, |app, window, cx| {
                        app.np_step(1, window, cx)
                    }))
                    .child(
                        div()
                            .ml(px(8.0))
                            .text_size(px(9.0))
                            .font(theme::mono(400.0))
                            .text_color(theme::a(0xeffbf8, 0.4))
                            .child(format!("{} 首", seq.len())),
                    )
                    .child(
                        div()
                            .id("np-mode")
                            .flex()
                            .items_center()
                            .justify_center()
                            .h(px(28.0))
                            .px(px(9.0))
                            .rounded(px(9.0))
                            .bg(theme::a(0xffffff, 0.055))
                            .border_1()
                            .border_color(theme::a(0xffffff, 0.10))
                            .cursor_pointer()
                            .text_size(px(8.5))
                            .text_color(theme::a(0xf2fffc, 0.72))
                            .hover(|s| s.bg(theme::a(0xffffff, 0.12)))
                            .on_click(cx.listener(|app, _, _, cx| app.cycle_play_mode(cx)))
                            .child(format!(
                                "模式：{}",
                                self.play_mode.label(self.locale == Locale::ZhCn)
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .id("np-vol-down")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(26.0))
                                    .rounded(px(8.0))
                                    .bg(theme::a(0xffffff, 0.055))
                                    .border_1()
                                    .border_color(theme::a(0xffffff, 0.10))
                                    .cursor_pointer()
                                    .text_size(px(11.0))
                                    .text_color(theme::a(0xf2fffc, 0.72))
                                    .on_click(cx.listener(|app, _, _, cx| app.change_volume(-0.1, cx)))
                                    .child("−"),
                            )
                            .child(
                                div()
                                    .w(px(38.0))
                                    .text_size(px(8.0))
                                    .font(theme::mono(400.0))
                                    .text_color(theme::a(0xeffbf8, 0.52))
                                    .child(format!(
                                        "{}%",
                                        (self.effective_volume() * 100.0).round() as i32
                                    )),
                            )
                            .child(
                                div()
                                    .id("np-vol-up")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(26.0))
                                    .rounded(px(8.0))
                                    .bg(theme::a(0xffffff, 0.055))
                                    .border_1()
                                    .border_color(theme::a(0xffffff, 0.10))
                                    .cursor_pointer()
                                    .text_size(px(11.0))
                                    .text_color(theme::a(0xf2fffc, 0.72))
                                    .on_click(cx.listener(|app, _, _, cx| app.change_volume(0.1, cx)))
                                    .child("+"),
                            )
                            .child(
                                div()
                                    .id("np-mute")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .h(px(26.0))
                                    .px(px(8.0))
                                    .rounded(px(8.0))
                                    .bg(theme::a(0xffffff, 0.055))
                                    .border_1()
                                    .border_color(theme::a(0xffffff, 0.10))
                                    .cursor_pointer()
                                    .text_size(px(8.0))
                                    .text_color(if self.muted {
                                        theme::c(0xff9a8f)
                                    } else {
                                        theme::a(0xf2fffc, 0.66)
                                    })
                                    .on_click(cx.listener(|app, _, _, cx| app.toggle_mute(cx)))
                                    .child(if self.muted { "已静音" } else { "静音" }),
                            ),
                    ),
            );
        if let Some(error) = &self.np_state.error {
            info = info.child(
                div()
                    .mt(px(8.0))
                    .text_size(px(9.0))
                    .text_color(theme::c(0xff9a8f))
                    .child(format!("无法播放：{error}")),
            );
        }
        main_row = main_row.child(info);

        let mut queue_rows = div()
            .id("np-queue-scroll")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.0))
            .overflow_y_scroll();
        for (position_index, &idx) in seq.iter().take(40).enumerate() {
            let Some(track) = self.listing.items.get(idx) else { continue };
            let current = idx == index;
            let track_title = item_display_title(track);
            let track_artist = track.artist.clone().unwrap_or_else(|| "—".into());
            let track_duration = format_duration_ms(track.duration_ms).unwrap_or_else(|| "—".into());
            let mut row = div()
                .id(ElementId::named_usize("np-queue-row", idx))
                .flex()
                .items_center()
                .gap(px(10.0))
                .h(px(36.0))
                .px(px(12.0))
                .rounded(px(10.0))
                .cursor_pointer()
                .text_size(px(10.0))
                .hover(|s| s.bg(theme::a(0xffffff, 0.06)))
                .on_click(cx.listener(move |app, _, window, cx| {
                    app.open_audio(idx, window, cx)
                }))
                .child(
                    div()
                        .w(px(26.0))
                        .font(theme::mono(400.0))
                        .text_size(px(8.5))
                        .text_color(if current {
                            theme::c(0x8ff9e3)
                        } else {
                            theme::a(0xeffbf8, 0.34)
                        })
                        .child(if current {
                            "▶".to_string()
                        } else {
                            format!("{:02}", position_index + 1)
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(px(10.5))
                        .font(theme::sans(if current { 600.0 } else { 400.0 }))
                        .text_color(if current {
                            theme::c(0x8ff9e3)
                        } else {
                            theme::a(0xf3fffc, 0.82)
                        })
                        .child(track_title),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(px(9.0))
                        .text_color(theme::a(0xeffbf8, 0.42))
                        .child(track_artist),
                )
                .child(
                    div()
                        .font(theme::mono(400.0))
                        .text_size(px(8.5))
                        .text_color(theme::a(0xeffbf8, 0.42))
                        .child(track_duration),
                );
            if current {
                row = row
                    .bg(linear_gradient(
                        90.0,
                        linear_color_stop(theme::a(0x4affd6, 0.13), 0.0),
                        linear_color_stop(theme::a(0x776dff, 0.05), 0.72),
                    ))
                    .border_1()
                    .border_color(theme::a(0x7bffdf, 0.24));
            }
            queue_rows = queue_rows.child(row);
        }

        let topbar = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(12.0))
            .h(px(60.0))
            .px(px(28.0))
            .child(
                div()
                    .id("np-close")
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(36.0))
                    .rounded(px(11.0))
                    .bg(theme::a(0xffffff, 0.06))
                    .border_1()
                    .border_color(theme::a(0xffffff, 0.11))
                    .cursor_pointer()
                    .on_click(cx.listener(|app, _, window, cx| app.close_now_playing(window, cx)))
                    .child(icons::icon(icons::CHEV_LEFT, 16.0, theme::a(0xf0fcf9, 0.8))),
            )
            .child(
                div()
                    .text_size(px(10.0))
                    .font(theme::sans(600.0))
                    .text_color(theme::a(0xeffbf8, 0.62))
                    .child("NOW PLAYING"),
            )
            .child(div().flex_1())
            .child(
                div()
                    .id("np-maximize")
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(36.0))
                    .rounded(px(11.0))
                    .bg(theme::a(0xffffff, 0.06))
                    .border_1()
                    .border_color(theme::a(0xffffff, 0.11))
                    .cursor_pointer()
                    .on_click(cx.listener(|app, _, window, cx| app.toggle_np_maximized(window, cx)))
                    .child(icons::icon(icons::EXPAND, 15.0, theme::a(0xf0fcf9, 0.8))),
            );

        let panel = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.0))
            .mx(px(34.0))
            .mb(px(22.0))
            .p(px(12.0))
            .rounded(px(18.0))
            .bg(theme::a(0x0b171d, 0.82))
            .border_1()
            .border_color(theme::a(0xffffff, 0.11))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .pb(px(8.0))
                    .border_b_1()
                    .border_color(theme::a(0xffffff, 0.075))
                    .child(
                        div()
                            .h(px(26.0))
                            .px(px(10.0))
                            .flex()
                            .items_center()
                            .rounded(px(8.0))
                            .bg(theme::a(0xffffff, 0.1))
                            .text_size(px(9.0))
                            .text_color(theme::c(0xf4fffc))
                            .child(format!("播放队列 {}", seq.len())),
                    )
                    .child(
                        div()
                            .ml_auto()
                            .font(theme::mono(400.0))
                            .text_size(px(8.0))
                            .text_color(theme::a(0xeffbf8, 0.36))
                            .child("←/→ 切歌 · Space 播放/暂停 · Esc 关闭并停止"),
                    ),
            )
            .child(queue_rows);

        Some(
            div()
                .id("now-playing")
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .overflow_hidden()
                .bg(theme::a(0x071019, 0.97))
                .child(topbar)
                .child(main_row)
                .child(panel),
        )
    }

    fn render_viewer(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let index = self.viewer?;
        let item: &MediaItem = self.listing.items.get(index)?;
        let loc = self.locale;
        let meta = match (item.width, item.height) {
            (Some(w), Some(h)) => format!("{w} × {h}  /  {}", format_bytes(item.size)),
            _ => format_bytes(item.size),
        };

        if self.viewer_maximized {
            let mut overlay = div()
                .id("viewer-maximized")
                .absolute()
                .inset_0()
                .overflow_hidden()
                .bg(theme::a(0x03080b, 0.995));
            if item.kind == MediaKind::Video {
                if let Some(frame) = self.video_frame_image.as_ref() {
                    overlay = overlay.child(
                        img(frame.clone())
                            .absolute()
                            .inset_0()
                            .size_full()
                            .object_fit(ObjectFit::Contain),
                    );
                } else if let Some(poster) = item.thumb.clone() {
                    overlay = overlay.child(
                        img(poster)
                            .absolute()
                            .inset_0()
                            .size_full()
                            .object_fit(ObjectFit::Contain),
                    );
                } else {
                    overlay = overlay.child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icons::icon(icons::VIDEO, 64.0, theme::a(0xeffbf8, 0.35))),
                    );
                }
            } else {
                overlay = overlay.child(
                    img(item.path.clone())
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Contain),
                );
            }
            if self.hud_visible {
                let top = div()
                    .absolute()
                    .top(px(14.0))
                    .left(px(16.0))
                    .right(px(16.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .h(px(40.0))
                            .px(px(12.0))
                            .rounded(px(13.0))
                            .bg(theme::a(0x081319, 0.72))
                            .border_1()
                            .border_color(theme::a(0xffffff, 0.14))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(3.0))
                                    .child(
                                        div()
                                            .text_size(px(10.5))
                                            .font(theme::sans(600.0))
                                            .text_color(theme::c(0xf7fffd))
                                            .child(item.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .font(theme::mono(400.0))
                                            .text_size(px(8.0))
                                            .text_color(theme::a(0xeffbf8, 0.46))
                                            .child(meta.clone()),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .id("viewer-max-exit")
                            .flex()
                            .items_center()
                            .gap(px(7.0))
                            .h(px(40.0))
                            .px(px(12.0))
                            .rounded(px(13.0))
                            .bg(theme::a(0x081319, 0.72))
                            .border_1()
                            .border_color(theme::a(0xffffff, 0.14))
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::a(0xffffff, 0.12)))
                            .on_click(cx.listener(|app, _, window, cx| {
                                app.toggle_viewer_maximized(window, cx)
                            }))
                            .child(icons::icon(icons::EXPAND, 14.0, theme::c(0x8ff9e3)))
                            .child(
                                div()
                                    .font(theme::mono(400.0))
                                    .text_size(px(8.5))
                                    .text_color(theme::a(0xf4fffc, 0.86))
                                    .child("Esc 退出最大化"),
                            ),
                    );
                let bottom = div()
                    .absolute()
                    .bottom(px(14.0))
                    .left(px(0.0))
                    .right(px(0.0))
                    .flex()
                    .justify_center()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .h(px(32.0))
                            .px(px(14.0))
                            .rounded_full()
                            .bg(theme::a(0x061015, 0.66))
                            .border_1()
                            .border_color(theme::a(0xffffff, 0.13))
                            .font(theme::mono(400.0))
                            .text_size(px(8.5))
                            .text_color(theme::a(0xf4fffc, 0.66))
                            .child(if item.kind == MediaKind::Video {
                                "Esc 退出最大化 · Space 播放/暂停 · ←/→ 切换媒体 · F11 还原"
                            } else {
                                "Esc 退出最大化 · ←/→ 切换媒体 · F11 还原"
                            }),
                    );
                overlay = overlay.child(top).child(bottom);
            }
            return Some(overlay);
        }

        if self.slideshow {
            let seq = self.viewer_sequence();
            let total = seq.len().max(1);
            let pos = seq.iter().position(|&idx| idx == index).map(|p| p + 1).unwrap_or(1);
            let status = if self.slideshow_paused { "已暂停" } else { "幻灯片播放中" };
            let overlay = div()
                .id("viewer-slideshow")
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .bg(theme::a(0x03080b, 0.995))
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_h(px(0.0))
                        .items_center()
                        .justify_center()
                        .p(px(18.0))
                        .child(
                            img(item.path.clone())
                                .size_full()
                                .object_fit(ObjectFit::Contain),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .gap(px(10.0))
                        .h(px(54.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .h(px(34.0))
                                .px(px(14.0))
                                .rounded_full()
                                .bg(theme::a(0x0b171d, 0.82))
                                .border_1()
                                .border_color(theme::a(0xffffff, 0.14))
                                .text_size(px(9.0))
                                .text_color(theme::a(0xf4fffc, 0.78))
                                .child(format!("{status} · {pos} / {total}"))
                                .child(
                                    div()
                                        .font(theme::mono(400.0))
                                        .text_size(px(8.0))
                                        .text_color(theme::a(0xeffbf8, 0.42))
                                        .child("Space 暂停/继续 · Esc 退出"),
                                ),
                        ),
                );
            return Some(overlay);
        }

        let seq = self.viewer_sequence();
        let current_pos = seq.iter().position(|&idx| idx == index).unwrap_or(0);
        let total = seq.len();

        let tool_button = |id: &'static str,
                           data: &'static [u8],
                           active: bool,
                           cx: &mut Context<Self>,
                           action: fn(&mut XMediaApp, &mut Window, &mut Context<XMediaApp>)| {
            let mut b = div()
                .id(id)
                .flex()
                .items_center()
                .justify_center()
                .size(px(36.0))
                .rounded(px(12.0))
                .cursor_pointer()
                .border_1()
                .hover(|s| s.bg(theme::a(0xffffff, 0.12)))
                .on_click(cx.listener(move |app, _, window, cx| action(app, window, cx)));
            if active {
                b = b
                    .bg(theme::a(0x5bffdb, 0.1))
                    .border_color(theme::a(0x6cffe0, 0.28));
            } else {
                b = b
                    .bg(theme::a(0xffffff, 0.055))
                    .border_color(theme::a(0xffffff, 0.105));
            }
            b.child(icons::icon(
                data,
                16.0,
                if active {
                    theme::c(0x8ff9e3)
                } else {
                    theme::a(0xf0fcf9, 0.8)
                },
            ))
        };

        let topbar = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(12.0))
            .h(px(64.0))
            .px(px(26.0))
            .child(
                div()
                    .id("viewer-close")
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(38.0))
                    .rounded(px(12.0))
                    .bg(theme::a(0xffffff, 0.06))
                    .border_1()
                    .border_color(theme::a(0xffffff, 0.11))
                    .cursor_pointer()
                    .on_click(cx.listener(|app, _, window, cx| app.close_viewer(window, cx)))
                    .child(icons::icon(icons::CHEV_LEFT, 17.0, theme::a(0xf0fcf9, 0.8))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .font(theme::sans(600.0))
                            .text_size(px(14.0))
                            .text_color(theme::c(0xf8fffd))
                            .child(item.name.clone()),
                    )
                    .child(
                        div()
                            .font(theme::mono(400.0))
                            .text_size(px(8.5))
                            .text_color(theme::a(0xeffbf8, 0.45))
                            .child(format!("{meta}  ·  {} / {}", current_pos + 1, total)),
                    ),
            )
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.0))
                    .child(tool_button(
                        "viewer-rotate",
                        icons::ROTATE,
                        self.viewer_rotation != 0,
                        cx,
                        |app, _, cx| app.rotate_viewer(1, cx),
                    ))
                    .child(tool_button(
                        "viewer-info",
                        icons::INFO,
                        self.info_open,
                        cx,
                        |app, _, cx| {
                            app.info_open = !app.info_open;
                            app.save_settings();
                            cx.notify();
                        },
                    ))
                    .child(tool_button(
                        "viewer-slideshow",
                        icons::SLIDESHOW,
                        false,
                        cx,
                        |app, _, cx| app.toggle_slideshow(cx),
                    ))
                    .child(tool_button(
                        "viewer-maximize",
                        icons::EXPAND,
                        false,
                        cx,
                        |app, window, cx| app.toggle_viewer_maximized(window, cx),
                    ))
                    .child(
                        div()
                            .id("viewer-prev")
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(36.0))
                            .rounded(px(12.0))
                            .bg(theme::a(0xffffff, 0.055))
                            .border_1()
                            .border_color(theme::a(0xffffff, 0.105))
                            .cursor_pointer()
                            .on_click(cx.listener(|app, _, _, cx| app.viewer_step(-1, cx)))
                            .child(icons::icon(icons::CHEV_LEFT, 16.0, theme::a(0xf0fcf9, 0.8))),
                    )
                    .child(
                        div()
                            .id("viewer-next")
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(36.0))
                            .rounded(px(12.0))
                            .bg(theme::a(0xffffff, 0.055))
                            .border_1()
                            .border_color(theme::a(0xffffff, 0.105))
                            .cursor_pointer()
                            .on_click(cx.listener(|app, _, _, cx| app.viewer_step(1, cx)))
                            .child(icons::icon(icons::CHEV_RIGHT, 16.0, theme::a(0xf0fcf9, 0.8))),
                    ),
            );

        let image_stage = if item.kind == MediaKind::Video {
            let has_playback = self.video_frame_image.is_some() || self.video_playback.is_some();
            let mut stage = div()
                .id("viewer-video")
                .relative()
                .flex()
                .size_full()
                .items_center()
                .justify_center()
                .rounded(px(16.0))
                .overflow_hidden()
                .border_1()
                .border_color(theme::a(0xffffff, 0.16))
                .bg(theme::a(0x03080b, 0.9));
            if let Some(frame) = self.video_frame_image.as_ref() {
                stage = stage.child(
                    img(frame.clone())
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Contain),
                );
            } else if let Some(poster) = item.thumb.clone() {
                stage = stage.child(
                    img(poster)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Contain),
                );
            } else {
                stage = stage.child(icons::icon(icons::VIDEO, 64.0, theme::a(0xeffbf8, 0.35)));
            }
            if has_playback {
                stage = stage.child(
                    div()
                        .id("video-click-layer")
                        .absolute()
                        .inset_0()
                        .cursor_pointer()
                        .on_click(cx.listener(|app, event: &ClickEvent, window, cx| {
                            if event.click_count() >= 2 {
                                app.toggle_viewer_maximized(window, cx);
                            } else {
                                app.toggle_video_pause(cx);
                            }
                        })),
                );
                let duration = if self.video_duration > 0.0 {
                    self.video_duration
                } else {
                    item.duration_ms.unwrap_or(0) as f32 / 1000.0
                };
                let position = self.video_position.min(duration.max(0.0));
                let fraction = if duration > 0.0 {
                    (position / duration).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let mut bar_width = div()
                    .relative()
                    .w(px(320.0))
                    .h(px(16.0))
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .absolute()
                            .left(px(0.0))
                            .right(px(0.0))
                            .top(px(6.0))
                            .h(px(4.0))
                            .rounded_full()
                            .bg(theme::a(0xffffff, 0.16)),
                    );
                if fraction > 0.0 {
                    bar_width = bar_width.child(
                        div()
                            .absolute()
                            .left(px(0.0))
                            .top(px(6.0))
                            .h(px(4.0))
                            .w(px(320.0 * fraction))
                            .rounded_full()
                            .bg(linear_gradient(
                                90.0,
                                linear_color_stop(theme::c(0x6dffda), 0.0),
                                linear_color_stop(theme::c(0xb1a9ff), 1.0),
                            )),
                    );
                }
                let mut video_seek = div().absolute().inset_0().flex();
                for i in 0..20usize {
                    video_seek = video_seek.child(
                        div()
                            .id(ElementId::named_usize("video-seek", i))
                            .flex_1()
                            .h_full()
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |app, _, _, cx| {
                                    app.seek_video_to(duration * (i as f32 + 0.5) / 20.0, cx);
                                }),
                            ),
                    );
                }
                bar_width = bar_width.child(video_seek);
                let controls = div()
                    .absolute()
                    .left(px(14.0))
                    .right(px(14.0))
                    .bottom(px(14.0))
                    .p(px(10.0))
                    .rounded(px(14.0))
                    .bg(theme::a(0x0b161c, 0.82))
                    .border_1()
                    .border_color(theme::a(0xffffff, 0.14))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .font(theme::mono(400.0))
                                    .text_size(px(8.5))
                                    .text_color(theme::a(0xeffbf8, 0.58))
                                    .child(format_duration(position)),
                            )
                            .child(bar_width)
                            .child(
                                div()
                                    .font(theme::mono(400.0))
                                    .text_size(px(8.5))
                                    .text_color(theme::a(0xeffbf8, 0.58))
                                    .child(format_duration(duration)),
                            )
                            .child(div().flex_1())
                            .child(
                                div()
                                    .font(theme::mono(400.0))
                                    .text_size(px(8.0))
                                    .text_color(theme::a(0xeffbf8, 0.36))
                                    .child("FFmpeg · 24 fps"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(9.0))
                            .child(
                                div()
                                    .id("video-toggle")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(34.0))
                                    .rounded_full()
                                    .bg(theme::c(0xf3fffc))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|app, _, _, cx| app.toggle_video_pause(cx)))
                                    .child(icons::icon(
                                        if self.video_playing { icons::PAUSE } else { icons::PLAY },
                                        14.0,
                                        theme::c(0x071513),
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(px(9.0))
                                    .text_color(theme::a(0xeffbf8, 0.55))
                                    .child(format!("{}  ·  Space / J L / M / [ ]", item.name)),
                            )
                            .child(div().flex_1())
                            .child(
                                div()
                                    .id("video-speed")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .h(px(24.0))
                                    .px(px(8.0))
                                    .rounded(px(7.0))
                                    .bg(theme::a(0xffffff, 0.06))
                                    .border_1()
                                    .border_color(theme::a(0xffffff, 0.1))
                                    .cursor_pointer()
                                    .font(theme::mono(400.0))
                                    .text_size(px(8.0))
                                    .text_color(theme::a(0xf2fffc, 0.72))
                                    .on_click(cx.listener(|app, _, _, cx| app.cycle_video_speed(cx)))
                                    .child(format!("{:.1}×", self.video_speed)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .child(
                                        div()
                                            .id("video-vol-down")
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .size(px(24.0))
                                            .rounded(px(7.0))
                                            .bg(theme::a(0xffffff, 0.06))
                                            .border_1()
                                            .border_color(theme::a(0xffffff, 0.1))
                                            .cursor_pointer()
                                            .text_size(px(10.0))
                                            .text_color(theme::a(0xf2fffc, 0.72))
                                            .on_click(cx.listener(|app, _, _, cx| {
                                                app.change_volume(-0.1, cx)
                                            }))
                                            .child("−"),
                                    )
                                    .child(
                                        div()
                                            .w(px(34.0))
                                            .font(theme::mono(400.0))
                                            .text_size(px(7.5))
                                            .text_color(theme::a(0xeffbf8, 0.5))
                                            .child(format!(
                                                "{}%",
                                                (self.effective_volume() * 100.0).round() as i32
                                            )),
                                    )
                                    .child(
                                        div()
                                            .id("video-vol-up")
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .size(px(24.0))
                                            .rounded(px(7.0))
                                            .bg(theme::a(0xffffff, 0.06))
                                            .border_1()
                                            .border_color(theme::a(0xffffff, 0.1))
                                            .cursor_pointer()
                                            .text_size(px(10.0))
                                            .text_color(theme::a(0xf2fffc, 0.72))
                                            .on_click(cx.listener(|app, _, _, cx| {
                                                app.change_volume(0.1, cx)
                                            }))
                                            .child("+"),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .size(px(28.0))
                                    .rounded(px(8.0))
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme::a(0xffffff, 0.1)))
                                    .child(icons::icon(icons::EXPAND, 14.0, theme::a(0xeffbf8, 0.55))),
                            ),
                    );
                if self.video_controls_visible || !self.video_playing {
                    stage = stage.child(controls);
                }
                if !self.video_playing {
                    stage = stage.child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .id("video-replay-btn")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(64.0))
                                    .rounded_full()
                                    .bg(theme::a(0xf3fffc, 0.92))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.toggle_video_pause(cx)
                                    }))
                                    .child(icons::icon(icons::PLAY, 22.0, theme::c(0x071513))),
                            ),
                    );
                }
            } else {
                let path = item.path.clone();
                stage = stage
                    .cursor_pointer()
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.open_with_system(&path, cx);
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(64.0))
                            .rounded_full()
                            .bg(theme::c(0xf3fffc))
                            .child(icons::icon(icons::PLAY, 22.0, theme::c(0x071513))),
                    )
                    .child(
                        div()
                            .absolute()
                            .bottom(px(14.0))
                            .left(px(0.0))
                            .right(px(0.0))
                            .flex()
                            .justify_center()
                            .child(
                                div()
                                    .h(px(28.0))
                                    .px(px(12.0))
                                    .flex()
                                    .items_center()
                                    .rounded_full()
                                    .bg(theme::a(0x061015, 0.72))
                                    .font(theme::mono(400.0))
                                    .text_size(px(8.5))
                                    .text_color(theme::a(0xf4fffc, 0.72))
                                    .child(if let Some(err) = &self.video_error {
                                        format!("内置播放不可用（{err}）· 点击用系统播放器打开")
                                    } else {
                                        "点击画面或按 Space 用系统播放器打开".to_string()
                                    }),
                            ),
                    );
            }
            stage
        } else {
            let (usable_w, usable_h) = self.viewer_available_size(item);
            let (base_w, base_h, _, _) = self.viewer_fit_size(item);
            let display_w = base_w * self.viewer_zoom;
            let display_h = base_h * self.viewer_zoom;
            let left = (usable_w - display_w) / 2.0 + self.viewer_pan.0;
            let top = (usable_h - display_h) / 2.0 + self.viewer_pan.1;
            let mut stage = div()
                .id("viewer-image")
                .relative()
                .flex()
                .flex_1()
                .size_full()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .overflow_hidden()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|app, event: &MouseDownEvent, _, _| {
                        app.viewer_drag_last =
                            Some((f32::from(event.position.x), f32::from(event.position.y)));
                    }),
                )
                .on_mouse_move(
                    cx.listener(|app, event: &MouseMoveEvent, _, cx| {
                        if !event.dragging() {
                            return;
                        }
                        let Some((last_x, last_y)) = app.viewer_drag_last else { return };
                        let x = f32::from(event.position.x);
                        let y = f32::from(event.position.y);
                        app.viewer_pan.0 += x - last_x;
                        app.viewer_pan.1 += y - last_y;
                        app.viewer_drag_last = Some((x, y));
                        cx.notify();
                    }),
                )
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|app, _, _, _| {
                        app.viewer_drag_last = None;
                    }),
                )
                .child({
                    let still = if let Some((path, turns, rotated)) = &self.viewer_rotated_path {
                        if *turns == self.viewer_rotation
                            && Some(path) == self.viewer_source.as_ref()
                        {
                            rotated.clone()
                        } else {
                            self.viewer_source
                                .clone()
                                .unwrap_or_else(|| item.path.clone())
                        }
                    } else {
                        self.viewer_source
                            .clone()
                            .unwrap_or_else(|| item.path.clone())
                    };
                    let mut layer = div()
                        .absolute()
                        .left(px(left))
                        .top(px(top))
                        .w(px(display_w))
                        .h(px(display_h))
                        .child(img(still).absolute().inset_0().size_full().object_fit(ObjectFit::Contain));
                    if item.live {
                        if let Some(frame) = self.video_frame_image.as_ref() {
                            layer = layer.child(
                                img(frame.clone())
                                    .absolute()
                                    .inset_0()
                                    .size_full()
                                    .object_fit(ObjectFit::Contain),
                            );
                        }
                    }
                    layer
                })
                .when(item.live, |el| {
                    el.child(
                        div()
                            .id("live-play-toggle")
                            .absolute()
                            .left(px(14.0))
                            .bottom(px(14.0))
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .h(px(28.0))
                            .px(px(10.0))
                            .rounded_full()
                            .bg(theme::a(0x0b161c, 0.82))
                            .border_1()
                            .border_color(theme::a(0x7bffdf, 0.35))
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::a(0x14303a, 0.92)))
                            .on_click(cx.listener(|app, _, _, cx| app.toggle_live_playback(cx)))
                            .child(icons::icon(icons::LIVE, 11.0, theme::c(0x9dffe9)))
                            .child(
                                div()
                                    .font(theme::mono(400.0))
                                    .text_size(px(8.5))
                                    .text_color(theme::a(0xe9fff9, 0.86))
                                    .child(if self.video_playback.is_some() && self.video_playing {
                                        "实况播放中 · 点击停止"
                                    } else {
                                        "实况 · 点击 / Space 播放"
                                    }),
                            ),
                    )
                })
                .child(
                    div()
                        .absolute()
                        .bottom(px(12.0))
                        .left(px(0.0))
                        .right(px(0.0))
                        .flex()
                        .justify_center()
                        .child(
                            div()
                                .h(px(28.0))
                                .px(px(12.0))
                                .flex()
                                .items_center()
                                .rounded_full()
                                .bg(theme::a(0x061015, 0.66))
                                .border_1()
                                .border_color(theme::a(0xffffff, 0.13))
                                .font(theme::mono(400.0))
                                .text_size(px(8.0))
                                .text_color(theme::a(0xf4fffc, 0.68))
                                .child(format!(
                                    "缩放 {}%  ·  +/- 缩放  ·  拖动平移  ·  0 适应  ·  1 实际大小",
                                    (self.viewer_zoom * 100.0).round() as i32
                                )),
                        ),
                );
            stage = stage.size_full();
            stage
        };
        let mut content = div()
            .flex()
            .flex_1()
            .min_h(px(0.0))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .items_center()
                    .justify_center()
                    .px(px(26.0))
                    .child(image_stage),
            );

        if self.info_open {
            let kind_label = match item.kind {
                MediaKind::Image if item.live => "实况照片",
                MediaKind::Image => "图片",
                MediaKind::Video => "视频",
                MediaKind::Audio => "音频",
            };
            let modified = item
                .modified_ms
                .map(format_epoch_ms)
                .unwrap_or_else(|| "—".to_string());
            let location = item
                .path
                .parent()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            let info_row = |k: &'static str, v: String| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .min_h(px(28.0))
                    .child(
                        div()
                            .w(px(70.0))
                            .flex_none()
                            .text_size(px(9.5))
                            .text_color(theme::a(0xeffbf8, 0.4))
                            .child(k),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(px(10.0))
                            .text_color(theme::a(0xf3fffc, 0.82))
                            .child(v),
                    )
            };
            let panel = div()
                .id("viewer-info-panel")
                .flex()
                .flex_col()
                .flex_none()
                .w(px(290.0))
                .my(px(4.0))
                .mr(px(20.0))
                .p(px(16.0))
                .rounded(px(20.0))
                .bg(theme::a(0x0b171d, 0.88))
                .border_1()
                .border_color(theme::a(0xffffff, 0.13))
                .overflow_y_scroll()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font(theme::sans(600.0))
                                .text_color(theme::c(0xf7fffd))
                                .child("信息"),
                        )
                        .child(
                            div()
                                .id("viewer-info-close")
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(26.0))
                                .rounded(px(8.0))
                                .cursor_pointer()
                                .hover(|s| s.bg(theme::a(0xffffff, 0.1)))
                                .on_click(cx.listener(|app, _, _, cx| {
                                    app.info_open = false;
                                    app.save_settings();
                                    cx.notify();
                                }))
                                .child(icons::icon(icons::CLOSE, 13.0, theme::a(0xeffbf8, 0.55))),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(3.0))
                        .mt(px(10.0))
                        .p(px(11.0))
                        .rounded(px(13.0))
                        .bg(theme::a(0xffffff, 0.05))
                        .border_1()
                        .border_color(theme::a(0xffffff, 0.08))
                        .child(
                            div()
                                .text_size(px(10.5))
                                .font(theme::sans(600.0))
                                .text_color(theme::c(0xf7fffd))
                                .child(item.name.clone()),
                        )
                        .child(
                            div()
                                .font(theme::mono(400.0))
                                .text_size(px(8.0))
                                .text_color(theme::a(0xeffbf8, 0.45))
                                .child(format!("{kind_label}  ·  {meta}")),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .mt(px(10.0))
                        .child(info_row("分辨率", match (item.width, item.height) {
                            (Some(w), Some(h)) => format!("{w} × {h}"),
                            _ => "—".to_string(),
                        }))
                        .child(info_row("大小", format_bytes(item.size)))
                        .child(info_row("修改时间", modified))
                        .child(info_row("所在文件夹", location))
                        .when(item.live, |el| {
                            el.child(info_row(
                                "实况片段",
                                item.live_video
                                    .as_ref()
                                    .and_then(|path| path.file_name())
                                    .map(|name| name.to_string_lossy().to_string())
                                    .unwrap_or_else(|| "—".to_string()),
                            ))
                        })
                        .when(self.viewer_rotation != 0, |el| {
                            el.child(info_row(
                                "临时旋转",
                                format!("{}°（不写回文件）", self.viewer_rotation as u32 * 90),
                            ))
                        }),
                )
                .when(item.kind == MediaKind::Video && !self.viewer_video_details.is_empty(), |el| {
                    let d = &self.viewer_video_details;
                    let mut sec = div()
                        .flex()
                        .flex_col()
                        .mt(px(10.0))
                        .pt(px(10.0))
                        .border_t_1()
                        .border_color(theme::a(0xffffff, 0.08));
                    if let Some(codec) = &d.video_codec {
                        sec = sec.child(info_row("视频编码", codec.to_uppercase()));
                    }
                    if let Some(fps) = d.fps {
                        sec = sec.child(info_row("帧率", format!("{fps:.2} fps")));
                    }
                    if let Some(kbps) = d.bitrate_kbps {
                        let text = if kbps >= 1000 {
                            format!("{:.1} Mbps", kbps as f32 / 1000.0)
                        } else {
                            format!("{kbps} kbps")
                        };
                        sec = sec.child(info_row("码率", text));
                    }
                    if let Some(audio) = &d.audio_codec {
                        sec = sec.child(info_row("音频编码", audio.to_uppercase()));
                    }
                    el.child(sec)
                })
                .child({
                    let reveal_path = item.path.clone();
                    let copy_path = item.path.clone();
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.0))
                        .mt(px(12.0))
                        .child(
                            div()
                                .id("viewer-reveal")
                                .flex()
                                .flex_1()
                                .items_center()
                                .justify_center()
                                .h(px(32.0))
                                .rounded(px(9.0))
                                .bg(theme::a(0x5bffdb, 0.07))
                                .border_1()
                                .border_color(theme::a(0x6cffe0, 0.18))
                                .cursor_pointer()
                                .text_size(px(9.0))
                                .text_color(theme::c(0x8ff9e3))
                                .hover(|s| s.bg(theme::a(0x5bffdb, 0.14)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |app, _, _, cx| {
                                        app.reveal_in_explorer(&reveal_path, cx);
                                    }),
                                )
                                .child(if self.locale == Locale::ZhCn {
                                    "在资源管理器中显示"
                                } else {
                                    "Reveal in Explorer"
                                }),
                        )
                        .child(
                            div()
                                .id("viewer-copy")
                                .flex()
                                .items_center()
                                .justify_center()
                                .h(px(32.0))
                                .px(px(10.0))
                                .rounded(px(9.0))
                                .bg(theme::a(0xffffff, 0.05))
                                .border_1()
                                .border_color(theme::a(0xffffff, 0.09))
                                .cursor_pointer()
                                .text_size(px(9.0))
                                .text_color(theme::a(0xf2fffc, 0.68))
                                .hover(|s| s.bg(theme::a(0xffffff, 0.12)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |app, _, _, cx| {
                                        app.copy_item_path(&copy_path, cx);
                                    }),
                                )
                                .child(if self.locale == Locale::ZhCn { "复制路径" } else { "Copy path" }),
                        )
                })
                .when(!self.viewer_exif.is_empty(), |el| {
                    let exif = &self.viewer_exif;
                    let mut sec = div()
                        .flex()
                        .flex_col()
                        .mt(px(10.0))
                        .pt(px(10.0))
                        .border_t_1()
                        .border_color(theme::a(0xffffff, 0.08));
                    if let Some(make) = &exif.make {
                        if let Some(model) = &exif.model {
                            sec = sec.child(info_row("相机", format!("{make} {model}")));
                        } else {
                            sec = sec.child(info_row("相机", make.clone()));
                        }
                    } else if let Some(model) = &exif.model {
                        sec = sec.child(info_row("相机", model.clone()));
                    }
                    if let Some(lens) = &exif.lens {
                        sec = sec.child(info_row("镜头", lens.clone()));
                    }
                    if let Some(taken) = &exif.taken {
                        sec = sec.child(info_row("拍摄时间", taken.clone()));
                    }
                    let mut params = Vec::new();
                    if let Some(v) = &exif.exposure {
                        params.push(v.clone());
                    }
                    if let Some(v) = &exif.aperture {
                        params.push(v.clone());
                    }
                    if let Some(v) = &exif.iso {
                        params.push(format!("ISO {v}"));
                    }
                    if let Some(v) = &exif.focal {
                        params.push(v.clone());
                    }
                    if !params.is_empty() {
                        sec = sec.child(info_row("曝光", params.join(" · ")));
                    }
                    el.child(sec)
                });
            content = content.child(panel);
        }

        let hint = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(px(26.0))
            .text_size(px(9.0))
            .text_color(theme::a(0xeffbf8, 0.4))
            .child(format!(
                "{}  ·  I 信息  ·  S 幻灯片  ·  R 旋转  ·  F11 最大化  ·  +/- 缩放",
                t(loc, VIEWER_HINT)
            ));

        let start = current_pos.saturating_sub(12);
        let end = (current_pos + 13).min(seq.len());
        let mut film_row = div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .h(px(58.0))
            .w_full()
            .px(px(12.0))
            .rounded(px(16.0))
            .bg(theme::a(0x0b171d, 0.8))
            .border_1()
            .border_color(theme::a(0xffffff, 0.12))
            .overflow_hidden();
        for &idx in &seq[start..end] {
            let it = &self.listing.items[idx];
            let cur = idx == index;
            let w = if it.aspect_ratio() > 1.2 { 68.0 } else { 44.0 };
            let mut thumb = div()
                .id(ElementId::named_usize("viewer-film", idx))
                .relative()
                .h(px(46.0))
                .w(px(w))
                .flex_none()
                .rounded(px(9.0))
                .overflow_hidden()
                .cursor_pointer()
                .border_1()
                .border_color(if cur {
                    theme::a(0x7bffdf, 0.9)
                } else {
                    theme::a(0xffffff, 0.12)
                })
                .opacity(if cur { 1.0 } else { 0.62 })
                .hover(|s| s.opacity(1.0));
            if let Some(t) = it.thumb.clone() {
                thumb = thumb.child(img(t).size_full().object_fit(ObjectFit::Cover));
            } else {
                thumb = thumb.child(
                    img(it.path.clone())
                        .size_full()
                        .object_fit(ObjectFit::Cover),
                );
            }
            thumb = thumb.on_click(cx.listener(move |app, _, _, cx| {
                app.viewer = Some(idx);
                app.viewer_zoom = 1.0;
                app.viewer_pan = (0.0, 0.0);
                app.slideshow = false;
                app.slideshow_paused = false;
                app.last_slide = Instant::now();
                cx.notify();
            }));
            film_row = film_row.child(thumb);
        }
        let film = div()
            .flex()
            .flex_none()
            .px(px(20.0))
            .pb(px(14.0))
            .child(film_row);

        let overlay = div()
            .id("viewer")
            .absolute()
            .inset_0()
            .flex()
            .flex_col()
            .bg(theme::a(0x07080a, 0.97))
            .child(topbar)
            .child(content)
            .child(hint)
            .child(film);
        Some(overlay)
    }
}

impl Render for XMediaApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = {
            let viewport = window.viewport_size();
            let w = f32::from(viewport.width);
            if w > 0.0 { w } else { self.width }
        };
        let chrome_hidden = self.immersive || self.viewer_maximized || self.np_maximized;

        let mut workspace = div()
            .relative()
            .flex()
            .flex_1()
            .min_h(px(0.0))
            .w_full()
            .overflow_hidden();

        if self.immersive {
            workspace = workspace.child(self.render_immersive(width, cx));
        } else {
            let compact = width < 1180.0;
            workspace = workspace
                .child(self.render_sidebar(compact, cx))
                .child(self.render_main(width, cx));
        }
        if let Some(viewer) = self.render_viewer(cx) {
            workspace = workspace.child(viewer);
        }
        if let Some(now_playing) = self.render_now_playing(cx) {
            workspace = workspace.child(now_playing);
        }

        let mut root = div()
            .id("xmedia-root")
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .overflow_hidden()
            .bg(theme::c(0x061015))
            .text_color(theme::c(0xf5fffc))
            .font(theme::sans(400.0))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|app, event: &KeyDownEvent, window, cx| {
                app.on_key_down(event, window, cx)
            }))
            .on_mouse_move(cx.listener(|app, _: &MouseMoveEvent, _, cx| {
                app.touch_activity(cx)
            }))
            .on_drop(cx.listener(|app, paths: &ExternalPaths, window, cx| {
                app.handle_drop(paths.paths(), window, cx)
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|app, _, _, cx| {
                    if app.context_menu.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .child(
                img(self.background.clone())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            );

        if !chrome_hidden {
            root = root.child(self.render_titlebar(width, window, cx));
        }
        root = root.child(workspace);
        if let Some(menu) = self.render_context_menu(cx) {
            root = root.child(menu);
        }
        if self.settings_open {
            root = root.child(self.render_settings_overlay(cx));
        }
        if self.command_open {
            root = root.child(self.render_command_palette(cx));
        }
        if self.shortcuts_open {
            root = root.child(self.render_shortcuts_overlay(cx));
        }
        if let Some(toast) = self.render_toast() {
            root = root.child(toast);
        }
        root
    }
}
