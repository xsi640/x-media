#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod icons;
mod media_keys;
mod storage;
mod theme;

use std::borrow::Cow;
use std::path::PathBuf;

use gpui::{
    App, AppContext as _, Bounds, TaskExt as _, TitlebarOptions, WindowBackgroundAppearance,
    WindowBounds, WindowOptions, point, px, size,
};
use gpui_platform::application;

use crate::app::XMediaApp;

const SORA: &[u8] = include_bytes!("../assets/fonts/Sora[wght].ttf");
const MANROPE: &[u8] = include_bytes!("../assets/fonts/Manrope[wght].ttf");
const SHARE_TECH_MONO: &[u8] = include_bytes!("../assets/fonts/ShareTechMono-Regular.ttf");
const CORMORANT_ITALIC: &[u8] =
    include_bytes!("../assets/fonts/CormorantGaramond-Italic[wght].ttf");

#[cfg(windows)]
fn ensure_single_instance() -> bool {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };
    unsafe {
        let name: Vec<u16> = "Local\\XMediaSingleInstance\0".encode_utf16().collect();
        if let Ok(handle) = CreateMutexW(None, true, PCWSTR(name.as_ptr())) {
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let title: Vec<u16> = "X Media\0".encode_utf16().collect();
                if let Ok(hwnd) = FindWindowW(None, PCWSTR(title.as_ptr())) {
                    let _ = ShowWindow(hwnd, SW_RESTORE);
                    let _ = SetForegroundWindow(hwnd);
                }
                return false;
            }
            let _ = handle;
        }
    }
    true
}

#[cfg(not(windows))]
fn ensure_single_instance() -> bool {
    true
}

fn main() {
    if !ensure_single_instance() {
        return;
    }
    let stored = storage::load();
    let arg_path = std::env::args()
        .skip(1)
        .find(|arg| !arg.starts_with('-'))
        .map(PathBuf::from);
    let has_arg = arg_path.is_some();
    let restore_session = stored.restore_session.unwrap_or(true);
    let initial = arg_path.or_else(|| {
        if !restore_session {
            return None;
        }
        stored
            .last_folder
            .as_ref()
            .map(PathBuf::from)
            .filter(|path| path.is_dir())
    });
    let background = theme::preload_background();

    application().run(move |cx: &mut App| {
        let fonts = vec![
            Cow::Borrowed(SORA),
            Cow::Borrowed(MANROPE),
            Cow::Borrowed(SHARE_TECH_MONO),
            Cow::Borrowed(CORMORANT_ITALIC),
        ];
        if let Err(error) = cx.text_system().add_fonts(fonts) {
            eprintln!("Failed to register X Media fonts: {error}");
        }

        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let window_bounds = stored
            .bounds
            .as_ref()
            .map(|b| {
                let bounds = Bounds::new(
                    point(px(b.x), px(b.y)),
                    size(px(b.width.max(960.0)), px(b.height.max(620.0))),
                );
                if b.maximized {
                    WindowBounds::Maximized(bounds)
                } else {
                    WindowBounds::Windowed(bounds)
                }
            })
            .unwrap_or_else(|| WindowBounds::centered(None, size(px(1440.0), px(900.0)), cx));
        let options = WindowOptions {
            window_bounds: Some(window_bounds),
            window_min_size: Some(size(px(960.0), px(620.0))),
            titlebar: Some(TitlebarOptions {
                title: Some("X Media".into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            is_resizable: true,
            is_minimizable: true,
            is_movable: true,
            app_owns_titlebar_drag: true,
            window_background: WindowBackgroundAppearance::Opaque,
            ..Default::default()
        };

        let stored_state = stored.clone();
        cx.open_window(options, move |window, cx| {
            cx.new(|cx| {
                XMediaApp::new(
                    window,
                    cx,
                    initial.clone(),
                    !has_arg,
                    stored_state.clone(),
                    background.clone(),
                )
            })
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
