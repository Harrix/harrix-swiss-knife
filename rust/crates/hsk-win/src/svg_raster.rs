//! Rasterize SVG files to RGBA for GPUI `img` / `RenderImage`.

use std::path::Path;

/// Default content scale for caption chrome (small transparent margin).
const CAPTION_CONTENT_SCALE: f32 = 0.86;

/// Load `path` as SVG and rasterize into a square RGBA8 buffer of `size`×`size`.
pub fn svg_file_to_rgba(path: &Path, size: u32) -> Option<(u32, u32, Vec<u8>)> {
    let data = std::fs::read(path).ok()?;
    svg_bytes_to_rgba(&data, size)
}

/// Rasterize SVG bytes into a square RGBA8 buffer of `size`×`size`.
///
/// Uses a slight inset ([`CAPTION_CONTENT_SCALE`]) so caption icons are not clipped.
pub fn svg_bytes_to_rgba(data: &[u8], size: u32) -> Option<(u32, u32, Vec<u8>)> {
    svg_bytes_to_rgba_scaled(data, size, CAPTION_CONTENT_SCALE)
}

/// Rasterize SVG bytes into a square RGBA8 buffer; `content_scale` ≤ 1.0 insets the mark.
///
/// Taskbar / window icons use `1.0` (Python `make_window_icon` edge-to-edge fill).
pub fn svg_bytes_to_rgba_scaled(
    data: &[u8],
    size: u32,
    content_scale: f32,
) -> Option<(u32, u32, Vec<u8>)> {
    svg_bytes_to_rgba_scaled_color(data, size, content_scale, "#111111")
}

/// Like [`svg_bytes_to_rgba_scaled`], but sets Lucide `currentColor` to `color_css`
/// (e.g. `#111111` light / `#e8eaed` dark — Python `themed_icon` / `text_primary`).
pub fn svg_bytes_to_rgba_scaled_color(
    data: &[u8],
    size: u32,
    content_scale: f32,
    color_css: &str,
) -> Option<(u32, u32, Vec<u8>)> {
    if size == 0 {
        return None;
    }
    let content_scale = content_scale.clamp(0.05, 1.0);
    let mut opts = resvg::usvg::Options::default();
    opts.style_sheet = Some(format!("svg {{ color: {color_css}; }}"));
    let tree = resvg::usvg::Tree::from_data(data, &opts).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size)?;
    let svg = tree.size();
    if svg.width() <= 0.0 || svg.height() <= 0.0 {
        return None;
    }
    let scale = (size as f32 / svg.width()).min(size as f32 / svg.height()) * content_scale;
    let tx = (size as f32 - svg.width() * scale) / 2.0;
    let ty = (size as f32 - svg.height() * scale) / 2.0;
    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale).post_translate(tx, ty);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Some((size, size, pixmap.take()))
}
