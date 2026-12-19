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

/// Convert RGBA to a GPUI image (premultiplied BGRA).
pub fn rgba_to_render_image(image: &ShotImage) -> Option<Arc<RenderImage>> {
    let mut bgra = image.rgba.clone();
    for px in bgra.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    let buffer = RgbaImage::from_raw(image.width, image.height, bgra)?;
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

/// Nearest-neighbor resize used by Reduce size.
pub fn resize_image(image: &ShotImage, width: u32, height: u32) -> Option<ShotImage> {
    if width < 1 || height < 1 {
        return None;
    }
    if width == image.width && height == image.height {
        return Some(image.clone());
    }
    let mut rgba = vec![0u8; (width * height * 4) as usize];
    for y in 0..height {
        let src_y = y * image.height / height;
        for x in 0..width {
            let src_x = x * image.width / width;
            let src = ((src_y * image.width + src_x) * 4) as usize;
            let dst = ((y * width + x) * 4) as usize;
            rgba[dst..dst + 4].copy_from_slice(&image.rgba[src..src + 4]);
        }
    }
    Some(ShotImage {
        width,
        height,
        rgba,
    })
}

pub fn blend_pixel(dst: &mut [u8], color: [u8; 4]) {
    let alpha = u32::from(color[3]);
    if alpha == 0 {
        return;
    }
    if alpha == 255 {
        dst[0] = color[0];
        dst[1] = color[1];
        dst[2] = color[2];
        dst[3] = 255;
        return;
    }
    let inv = 255 - alpha;
    for i in 0..3 {
        dst[i] = ((u32::from(color[i]) * alpha + u32::from(dst[i]) * inv) / 255) as u8;
    }
    dst[3] = 255;
}

pub fn put_pixel(image: &mut ShotImage, x: i32, y: i32, color: [u8; 4]) {
    if x < 0 || y < 0 || x >= image.width as i32 || y >= image.height as i32 {
        return;
    }
    let i = ((y as u32 * image.width + x as u32) * 4) as usize;
    blend_pixel(&mut image.rgba[i..i + 4], color);
}

pub fn draw_line(
    image: &mut ShotImage,
    mut x0: i32,
    mut y0: i32,
    x1: i32,
    y1: i32,
    color: [u8; 4],
    thickness: i32,
) {
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        stamp(image, x0, y0, color, thickness);
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

fn stamp(image: &mut ShotImage, x: i32, y: i32, color: [u8; 4], thickness: i32) {
    let r = (thickness / 2).max(0);
    for oy in -r..=r {
        for ox in -r..=r {
            if ox * ox + oy * oy <= r * r + r {
                put_pixel(image, x + ox, y + oy, color);
            }
        }
    }
}

pub fn draw_rect(
    image: &mut ShotImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    color: [u8; 4],
    thickness: i32,
    fill: bool,
) {
    let left = x0.min(x1);
    let right = x0.max(x1);
    let top = y0.min(y1);
    let bottom = y0.max(y1);
    if fill {
        for y in top..=bottom {
            for x in left..=right {
                put_pixel(image, x, y, color);
            }
        }
        return;
    }
    draw_line(image, left, top, right, top, color, thickness);
    draw_line(image, right, top, right, bottom, color, thickness);
    draw_line(image, right, bottom, left, bottom, color, thickness);
    draw_line(image, left, bottom, left, top, color, thickness);
}

pub fn draw_ellipse(
    image: &mut ShotImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    color: [u8; 4],
    thickness: i32,
) {
    let left = x0.min(x1) as f32;
    let right = x0.max(x1) as f32;
    let top = y0.min(y1) as f32;
    let bottom = y0.max(y1) as f32;
    let cx = (left + right) * 0.5;
    let cy = (top + bottom) * 0.5;
    let rx = ((right - left) * 0.5).max(1.0);
    let ry = ((bottom - top) * 0.5).max(1.0);
    let steps = ((rx + ry) * 4.0) as i32;
    let mut prev: Option<(i32, i32)> = None;
    for i in 0..=steps.max(8) {
        let t = (i as f32 / steps.max(8) as f32) * std::f32::consts::TAU;
        let x = (cx + rx * t.cos()).round() as i32;
        let y = (cy + ry * t.sin()).round() as i32;
        if let Some((px, py)) = prev {
            draw_line(image, px, py, x, y, color, thickness);
        }
        prev = Some((x, y));
    }
}

pub fn draw_arrow(
    image: &mut ShotImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    color: [u8; 4],
    thickness: i32,
) {
    draw_line(image, x0, y0, x1, y1, color, thickness);
    let dx = (x1 - x0) as f32;
    let dy = (y1 - y0) as f32;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let ux = dx / len;
    let uy = dy / len;
    let head = (thickness as f32 * 4.0).clamp(10.0, 28.0);
    let lx = x1 as f32 - ux * head - uy * head * 0.45;
    let ly = y1 as f32 - uy * head + ux * head * 0.45;
    let rx = x1 as f32 - ux * head + uy * head * 0.45;
    let ry = y1 as f32 - uy * head - ux * head * 0.45;
    draw_line(
        image,
        x1,
        y1,
        lx.round() as i32,
        ly.round() as i32,
        color,
        thickness,
    );
    draw_line(
        image,
        x1,
        y1,
        rx.round() as i32,
        ry.round() as i32,
        color,
        thickness,
    );
}

pub fn blur_rect(image: &mut ShotImage, x0: i32, y0: i32, x1: i32, y1: i32) {
    let left = x0.min(x1).max(0);
    let top = y0.min(y1).max(0);
    let right = x0.max(x1).min(image.width as i32 - 1);
    let bottom = y0.max(y1).min(image.height as i32 - 1);
    if right <= left || bottom <= top {
        return;
    }
    let Some(crop) = image.crop(left, top, right - left + 1, bottom - top + 1) else {
        return;
    };
    let blurred = crate::system_blur::exponential_blur(crop.width, crop.height, &crop.rgba, 12);
    if blurred.len() != crop.rgba.len() {
        return;
    }
    for row in 0..crop.height {
        let dst_y = top as u32 + row;
        let dst = ((dst_y * image.width + left as u32) * 4) as usize;
        let src = (row * crop.width * 4) as usize;
        let n = (crop.width * 4) as usize;
        image.rgba[dst..dst + n].copy_from_slice(&blurred[src..src + n]);
    }
}

pub fn pixelate_rect(image: &mut ShotImage, x0: i32, y0: i32, x1: i32, y1: i32, block: i32) {
    let left = x0.min(x1).max(0);
    let top = y0.min(y1).max(0);
    let right = x0.max(x1).min(image.width as i32 - 1);
    let bottom = y0.max(y1).min(image.height as i32 - 1);
    let block = block.max(2);
    let mut y = top;
    while y <= bottom {
        let mut x = left;
        while x <= right {
            let x2 = (x + block - 1).min(right);
            let y2 = (y + block - 1).min(bottom);
            let mut sum = [0u32; 3];
            let mut count = 0u32;
            for py in y..=y2 {
                for px in x..=x2 {
                    if let Some(p) = image.pixel(px, py) {
                        sum[0] += u32::from(p[0]);
                        sum[1] += u32::from(p[1]);
                        sum[2] += u32::from(p[2]);
                        count += 1;
                    }
                }
            }
            if count > 0 {
                let color = [
                    (sum[0] / count) as u8,
                    (sum[1] / count) as u8,
                    (sum[2] / count) as u8,
                    255,
                ];
                for py in y..=y2 {
                    for px in x..=x2 {
                        put_pixel(image, px, py, color);
                    }
                }
            }
            x += block;
        }
        y += block;
    }
}

pub fn restore_rect(
    image: &mut ShotImage,
    original: &ShotImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
) {
    let left = x0.min(x1).max(0);
    let top = y0.min(y1).max(0);
    let right = x0.max(x1).min(image.width as i32 - 1);
    let bottom = y0.max(y1).min(image.height as i32 - 1);
    for y in top..=bottom {
        for x in left..=right {
            if let Some(px) = original.pixel(x, y) {
                put_pixel(image, x, y, px);
            }
        }
    }
}
