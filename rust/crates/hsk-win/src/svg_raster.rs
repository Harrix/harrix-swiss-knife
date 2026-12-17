//! Rasterize SVG files to RGBA for GPUI `img` / `RenderImage`.

use std::path::Path;

/// Load `path` as SVG and rasterize into a square RGBA8 buffer of `size`×`size`.
pub fn svg_file_to_rgba(path: &Path, size: u32) -> Option<(u32, u32, Vec<u8>)> {
    let data = std::fs::read(path).ok()?;
    svg_bytes_to_rgba(&data, size)
}

/// Rasterize SVG bytes into a square RGBA8 buffer of `size`×`size`.
pub fn svg_bytes_to_rgba(data: &[u8], size: u32) -> Option<(u32, u32, Vec<u8>)> {
    if size == 0 {
        return None;
    }
    let mut opts = resvg::usvg::Options::default();
    opts.style_sheet = Some("svg { color: #111111; }".into());
    let tree = resvg::usvg::Tree::from_data(data, &opts).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size)?;
    let svg = tree.size();
    if svg.width() <= 0.0 || svg.height() <= 0.0 {
        return None;
    }
    let scale = (size as f32 / svg.width()).min(size as f32 / svg.height()) * 0.86;
    let tx = (size as f32 - svg.width() * scale) / 2.0;
    let ty = (size as f32 - svg.height() * scale) / 2.0;
    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale).post_translate(tx, ty);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Some((size, size, pixmap.take()))
}
