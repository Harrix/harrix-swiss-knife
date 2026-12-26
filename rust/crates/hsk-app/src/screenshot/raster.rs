//! Pixel helpers for screenshot crop, annotations, and export.

use std::io::Cursor;
use std::sync::Arc;

use gpui_kit::RenderImage;
use image::{Frame, ImageFormat, RgbaImage};
use smallvec::SmallVec;

/// Owned RGBA screenshot.
#[derive(Clone, Debug)]
pub struct ShotImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl ShotImage {
    pub fn pixel(&self, x: i32, y: i32) -> Option<[u8; 4]> {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return None;
        }
        let i = ((y as u32 * self.width + x as u32) * 4) as usize;
        Some([
            self.rgba[i],
            self.rgba[i + 1],
            self.rgba[i + 2],
            self.rgba[i + 3],
        ])
    }

    pub fn crop(&self, x: i32, y: i32, w: i32, h: i32) -> Option<Self> {
        let x = x.max(0);
        let y = y.max(0);
        let w = w.min(self.width as i32 - x).max(0);
        let h = h.min(self.height as i32 - y).max(0);
        if w < 1 || h < 1 {
            return None;
        }
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for row in 0..h {
            let src_y = (y + row) as u32;
            let start = ((src_y * self.width + x as u32) * 4) as usize;
            let end = start + (w as usize) * 4;
            rgba.extend_from_slice(&self.rgba[start..end]);
        }
        Some(Self {
            width: w as u32,
            height: h as u32,
            rgba,
        })
    }
}

/// Convert RGBA pixels to a GPUI image (BGRA).
pub fn rgba_to_render_image(width: u32, height: u32, rgba: &[u8]) -> Option<Arc<RenderImage>> {
    let mut bgra = rgba.to_vec();
    hsk_win::raster_ops::swap_red_blue(&mut bgra);
    bgra_to_render_image(width, height, bgra)
}

/// Texture from pixels that already have the GPUI channel order.
pub fn bgra_to_render_image(width: u32, height: u32, bgra: Vec<u8>) -> Option<Arc<RenderImage>> {
    let buffer = RgbaImage::from_raw(width, height, bgra)?;
    Some(Arc::new(RenderImage::new(SmallVec::from_const([
        Frame::new(buffer),
    ]))))
}

/// Encode a screenshot as PNG bytes.
pub fn encode_png(image: &ShotImage) -> Option<Vec<u8>> {
    let buffer = RgbaImage::from_raw(image.width, image.height, image.rgba.clone())?;
    let mut out = Cursor::new(Vec::new());
    buffer.write_to(&mut out, ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

/// Encode a screenshot as JPEG bytes.
pub fn encode_jpeg(image: &ShotImage) -> Option<Vec<u8>> {
    let buffer = RgbaImage::from_raw(image.width, image.height, image.rgba.clone())?;
    let rgb = image::DynamicImage::ImageRgba8(buffer).to_rgb8();
    let mut out = Cursor::new(Vec::new());
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 95);
    encoder.encode_image(&rgb).ok()?;
    Some(out.into_inner())
}

/// Resize by averaging the source pixels under every target pixel.
pub fn resize_image(image: &ShotImage, width: u32, height: u32) -> Option<ShotImage> {
    if width < 1 || height < 1 {
        return None;
    }
    if (width, height) == (image.width, image.height) {
        return Some(image.clone());
    }
    let rgba =
        hsk_win::raster_ops::resize_area(&image.rgba, image.width, image.height, width, height);
    Some(ShotImage {
        width,
        height,
        rgba,
    })
}
