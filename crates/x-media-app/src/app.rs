use std::path::PathBuf;
use std::sync::{Arc, Mutex, mpsc::{self, Receiver, Sender}};
use std::time::Duration;

use gpui::{
    Context, Div, ElementId, FocusHandle, KeyDownEvent, ObjectFit, PathPromptOptions,
    Render, RenderImage, Stateful, Subscription, Window, WindowControlArea, div, img,
    linear_color_stop, linear_gradient, prelude::*, px,
};
use x_media_core::{
    Filter, FolderListing, MediaItem, MediaKind, format_bytes,
};
use x_media_i18n::{
    Locale, Msg, APP_NAME, CURRENT_FOLDER, EMPTY_HINT, EMPTY_NO_FOLDER_HINT, EMPTY_NO_FOLDER_TITLE,
    EMPTY_TITLE, FILTER_ALL, FILTER_AUDIO, FILTER_LIVE, FILTER_PHOTO, FILTER_VIDEO, FOLDERS,
    ITEMS, NO_FOLDER_OPENED, READ_ONLY, RECENT, SEARCH_PLACEHOLDER, SORT_NAME,
    SUBFOLDERS, THEME_AURORA, TIP_DROP, TIP_OPEN, VIEWER_HINT, WINDOW_CLOSE, WINDOW_MAX,
    WINDOW_MIN, t,
};

use crate::{icons, theme};

const TITLEBAR_HEIGHT: f32 = 70.0;
const SIDEBAR_WIDE: f32 = 236.0;
const SIDEBAR_COMPACT: f32 = 64.0;

struct ThumbJob {
    generation: u64,
    path: PathBuf,
    kind: MediaKind,
}

struct ThumbResult {
    generation: u64,
    path: PathBuf,
    thumb: Option<PathBuf>,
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
                let thumb = x_media_engine::ensure_thumbnail(&job.path, &cache_dir, job.kind, 480);
                let result = ThumbResult {
                    generation: job.generation,
                    path: job.path,
                    thumb,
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

pub struct XMediaApp {
    root: Option<PathBuf>,
    current: Option<PathBuf>,
    listing: FolderListing,
    filter: Filter,
    recent: Vec<PathBuf>,
    locale: Locale,
    background: Arc<RenderImage>,
    focus: FocusHandle,
    generation: u64,
    job_tx: Sender<ThumbJob>,
    res_rx: Receiver<ThumbResult>,
    viewer: Option<usize>,
    error: Option<String>,
    width: f32,
    _subscriptions: Vec<Subscription>,
}

impl XMediaApp {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        initial: Option<PathBuf>,
        background: Arc<RenderImage>,
    ) -> Self {
        let focus = cx.focus_handle();
        let (job_tx, res_rx) = spawn_thumb_workers(x_media_engine::cache_root());
        let width = f32::from(window.viewport_size().width).max(1.0);
        let mut app = Self {
            root: None,
            current: None,
            listing: FolderListing::default(),
            filter: Filter::All,
            recent: Vec::new(),
            locale: Locale::detect_system(),
            background,
            focus: focus.clone(),
            generation: 0,
            job_tx,
            res_rx,
            viewer: None,
            error: None,
            width,
            _subscriptions: Vec::new(),
        };

        let bounds_subscription = cx.observe_window_bounds(window, |this, window, cx| {
            let new_width = f32::from(window.viewport_size().width);
            if new_width > 0.0 && (this.width - new_width).abs() > 0.5 {
                this.width = new_width;
                cx.notify();
            }
        });
        app._subscriptions.push(bounds_subscription);

        if let Some(path) = initial.filter(|path| path.is_dir()) {
            app.open_root(path, cx);
        }

        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(70))
                    .await;
                let updated = this.update(cx, |app, cx| {
                    if app.poll_thumbs() {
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
        self.recent.retain(|item| item != &path);
        self.recent.insert(0, path.clone());
        self.recent.truncate(8);
        self.navigate(path, cx);
    }

    fn navigate(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        match x_media_engine::read_folder(&path) {
            Ok(listing) => {
                self.loading_guard();
                self.current = Some(path);
                self.listing = listing;
                self.filter = Filter::All;
                self.viewer = None;
                self.error = None;
                self.generation += 1;
                let generation = self.generation;
                let jobs: Vec<(PathBuf, MediaKind)> = self
                    .listing
                    .items
                    .iter()
                    .filter(|item| item.kind != MediaKind::Audio)
                    .map(|item| (item.path.clone(), item.kind))
                    .collect();
                for (path, kind) in jobs {
                    let _ = self.job_tx.send(ThumbJob {
                        generation,
                        path,
                        kind,
                    });
                }
            }
            Err(err) => {
                self.error = Some(err);
            }
        }
        cx.notify();
    }

    fn loading_guard(&mut self) {}

    fn poll_thumbs(&mut self) -> bool {
        let mut changed = false;
        while let Ok(result) = self.res_rx.try_recv() {
            if result.generation != self.generation {
                continue;
            }
            if let Some(item) = self.listing.items.iter_mut().find(|item| item.path == result.path) {
                if item.thumb != result.thumb {
                    item.thumb = result.thumb;
                    changed = true;
                }
            }
        }
        changed
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        if let Some(current) = self.current.clone() {
            self.navigate(current, cx);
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

    fn set_filter(&mut self, filter: Filter, cx: &mut Context<Self>) {
        if self.filter != filter {
            self.filter = filter;
            self.viewer = None;
            cx.notify();
        }
    }

    fn open_item(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self.listing.items.get(index) else { return };
        if item.kind == MediaKind::Image {
            self.viewer = Some(index);
            window.focus(&self.focus, cx);
            cx.notify();
        }
    }

    fn viewer_step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let Some(current) = self.viewer else { return };
        let indices: Vec<usize> = self
            .listing
            .filtered_indices(self.filter)
            .into_iter()
            .filter(|&idx| self.listing.items[idx].kind == MediaKind::Image)
            .collect();
        if indices.is_empty() {
            self.viewer = None;
            cx.notify();
            return;
        }
        let position = indices.iter().position(|&idx| idx == current).unwrap_or(0) as isize;
        let next = (position + delta).rem_euclid(indices.len() as isize) as usize;
        self.viewer = Some(indices[next]);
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
        if key == "escape" {
            if self.viewer.take().is_some() {
                cx.notify();
            }
            return;
        }
        if key == "f5" {
            self.reload(cx);
            return;
        }
        if modifiers.control && key == "o" {
            self.pick_folder(window, cx);
            return;
        }
        if modifiers.alt && key == "up" {
            self.go_up(cx);
            return;
        }
        if self.viewer.is_some() {
            if key == "left" {
                self.viewer_step(-1, cx);
            } else if key == "right" {
                self.viewer_step(1, cx);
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

        let history = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(11.0))
            .child(icons::icon(icons::CHEV_LEFT, 16.0, theme::a(0xebfaf7, 0.52)))
            .child(icons::icon(icons::CHEV_RIGHT, 16.0, theme::a(0xebfaf7, 0.24)));

        let search = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(9.0))
            .ml(px(8.0))
            .w(px(468.0))
            .h(px(40.0))
            .px(px(13.0))
            .rounded(px(13.0))
            .bg(theme::a(0xffffff, 0.065))
            .border_1()
            .border_color(theme::a(0xffffff, 0.105))
            .text_color(theme::a(0xebfaf7, 0.5))
            .text_size(px(11.0))
            .child(icons::icon(icons::SEARCH, 16.0, theme::a(0xebfaf7, 0.5)))
            .child(t(loc, SEARCH_PLACEHOLDER))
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
                    .text_size(px(8.5))
                    .text_color(theme::a(0xebfaf7, 0.47))
                    .child("Ctrl K"),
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
            .child(div().flex_1())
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

    fn render_main(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let loc = self.locale;
        let counts = self.listing.counts();
        let indices = self.listing.filtered_indices(self.filter);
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
                        .child(icons::icon(icons::SORT, 13.0, theme::a(0x8ff9e3, 0.75)))
                        .child(t(loc, SORT_NAME))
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
            panel = panel.child(self.render_message(format!(
                "{}\n{}",
                t(loc, EMPTY_TITLE),
                t(loc, EMPTY_HINT)
            )));
        } else {
            let rows = self.build_rows(&indices, panel_inner_w, 150.0, 7.0);
            for row in rows {
                let mut row_div = div().flex().flex_none().gap(px(7.0)).h(px(row.height));
                for (index, tile_w) in row.tiles {
                    let item = &self.listing.items[index];
                    let tile_h = row.height;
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
                                        .child(item.name.clone()),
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
                    if item.kind == MediaKind::Image {
                        tile = tile.on_click(cx.listener(move |app, _, window, cx| {
                            app.open_item(index, window, cx)
                        }));
                    }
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
    }

    fn render_viewer(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let index = self.viewer?;
        let item: &MediaItem = self.listing.items.get(index)?;
        let loc = self.locale;
        let meta = match (item.width, item.height) {
            (Some(w), Some(h)) => format!("{w} × {h}  /  {}", format_bytes(item.size)),
            _ => format_bytes(item.size),
        };
        let overlay = div()
            .id("viewer")
            .absolute()
            .inset_0()
            .flex()
            .flex_col()
            .bg(theme::a(0x07080a, 0.97))
            .child(
                div()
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
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.viewer = None;
                                cx.notify();
                            }))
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
                                    .child(meta),
                            ),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(9.0))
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
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h(px(0.0))
                    .items_center()
                    .justify_center()
                    .px(px(26.0))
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
                    .h(px(48.0))
                    .text_size(px(10.0))
                    .text_color(theme::a(0xeffbf8, 0.45))
                    .child(t(loc, VIEWER_HINT)),
            );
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
        let compact = width < 1180.0;
        let body = div()
            .flex()
            .flex_1()
            .min_h(px(0.0))
            .w_full()
            .overflow_hidden()
            .child(self.render_sidebar(compact, cx))
            .child(self.render_main(width, cx));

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
            .child(
                img(self.background.clone())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            )
            .child(self.render_titlebar(width, window, cx))
            .child(body);

        if let Some(viewer) = self.render_viewer(cx) {
            root = root.child(viewer);
        }
        root
    }
}
