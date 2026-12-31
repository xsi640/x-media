use std::sync::{Arc, OnceLock};

use gpui::{Font, FontFallbacks, FontStyle, FontWeight, Hsla, RenderImage, font, rgb};

pub fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

pub fn a(hex: u32, alpha: f32) -> Hsla {
    c(hex).opacity(alpha)
}

fn sans_fallbacks() -> FontFallbacks {
    FontFallbacks::from_fonts(vec![
        "Microsoft YaHei UI".into(),
        "Noto Sans SC".into(),
        "PingFang SC".into(),
        "Segoe UI".into(),
    ])
}

pub fn sans(weight: f32) -> Font {
    let mut f = font("Sora");
    f.weight = FontWeight(weight);
    f.fallbacks = Some(sans_fallbacks());
    f
}

pub fn ui(weight: f32) -> Font {
    let mut f = font("Manrope");
    f.weight = FontWeight(weight);
    f.fallbacks = Some(sans_fallbacks());
    f
}

pub fn mono(weight: f32) -> Font {
    let mut f = font("Share Tech Mono");
    f.weight = FontWeight(weight);
    f.fallbacks = Some(FontFallbacks::from_fonts(vec![
        "Consolas".into(),
        "Microsoft YaHei UI".into(),
    ]));
    f
}

pub fn accent_serif() -> Font {
    let mut f = font("Cormorant Garamond");
    f.weight = FontWeight(400.0);
    f.style = FontStyle::Italic;
    f.fallbacks = Some(sans_fallbacks());
    f
}

/// Offline-rendered Aurora Glass atmosphere (design/previews/01-library.png),
/// decoded once into a GPUI render texture (BGRA order).
pub fn preload_background() -> Arc<RenderImage> {
    static BACKGROUND: OnceLock<Arc<RenderImage>> = OnceLock::new();
    BACKGROUND
        .get_or_init(|| {
            let decoded = image::load_from_memory_with_format(
                include_bytes!("../assets/backgrounds/aurora.jpg"),
                image::ImageFormat::Jpeg,
            )
            .expect("embedded aurora background must decode");
            let mut rgba = decoded.into_rgba8();
            for pixel in rgba.chunks_exact_mut(4) {
                pixel.swap(0, 2);
            }
            Arc::new(RenderImage::new(vec![image::Frame::new(rgba)]))
        })
        .clone()
}
