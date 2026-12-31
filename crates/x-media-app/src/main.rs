#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod icons;
mod theme;

use std::borrow::Cow;
use std::path::PathBuf;

use gpui::{
    App, AppContext as _, TaskExt as _, TitlebarOptions, WindowBackgroundAppearance, WindowBounds,
    WindowOptions, px, size,
};
use gpui_platform::application;

use crate::app::XMediaApp;

const SORA: &[u8] = include_bytes!("../assets/fonts/Sora[wght].ttf");
const MANROPE: &[u8] = include_bytes!("../assets/fonts/Manrope[wght].ttf");
const SHARE_TECH_MONO: &[u8] = include_bytes!("../assets/fonts/ShareTechMono-Regular.ttf");
const CORMORANT_ITALIC: &[u8] =
    include_bytes!("../assets/fonts/CormorantGaramond-Italic[wght].ttf");

fn main() {
    let initial = std::env::args().skip(1).find(|arg| !arg.starts_with('-')).map(PathBuf::from);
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

        let window_bounds = WindowBounds::centered(None, size(px(1440.0), px(900.0)), cx);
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

        cx.open_window(options, move |window, cx| {
            cx.new(|cx| XMediaApp::new(window, cx, initial.clone(), background.clone()))
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
