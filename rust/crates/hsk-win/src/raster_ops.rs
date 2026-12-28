//! Pixel kernels for screenshots: antialiased shapes, blur, pixelate, resize.
//!
//! They live in this crate so the dev profile can optimize them on their own;
//! a debug build is too slow for full-screen images while the user drags.

/// Point in image pixels.
pub type PointF = (f32, f32);

/// Mutable view of a packed RGBA8 image.
pub struct Raster<'a> {
    pub width: u32,
    pub height: u32,
    pub rgba: &'a mut [u8],
}

/// Integer rectangle; `right` and `bottom` are exclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Area {
    fn clipped(self, width: u32, height: u32) -> Option<Self> {
        let area = Self {
            left: self.left.max(0),
            top: self.top.max(0),
            right: self.right.min(width as i32),
            bottom: self.bottom.min(height as i32),
        };
        (area.right > area.left && area.bottom > area.top).then_some(area)
    }

    fn width(self) -> usize {
        (self.right - self.left) as usize
    }

    fn height(self) -> usize {
        (self.bottom - self.top) as usize
    }
}

/// Swap red and blue in place (RGBA to BGRA and back).
pub fn swap_red_blue(pixels: &mut [u8]) {
    for px in pixels.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
}

/// Coverage buffer for one antialiased shape.
///
/// Overlapping parts keep the larger coverage, so a joint is never blended twice.
pub struct Coverage {
    area: Area,
    values: Vec<f32>,
}

impl Coverage {
    /// Buffer for shapes inside `bounds`, clipped to the image.
    pub fn new(bounds: Area, width: u32, height: u32) -> Option<Self> {
        let area = bounds.clipped(width, height)?;
        Some(Self {
            area,
            values: vec![0.; area.width() * area.height()],
        })
    }

    /// Add a segment with round ends. Equal points make a disc.
    pub fn add_capsule(&mut self, start: PointF, end: PointF, radius: f32) {
        let reach = radius + 1.;
        let left = ((start.0.min(end.0) - reach).floor() as i32).max(self.area.left);
        let right = ((start.0.max(end.0) + reach).ceil() as i32).min(self.area.right);
        let top = ((start.1.min(end.1) - reach).floor() as i32).max(self.area.top);
        let bottom = ((start.1.max(end.1) + reach).ceil() as i32).min(self.area.bottom);
        if right <= left {
            return;
        }
        let (dx, dy) = (end.0 - start.0, end.1 - start.1);
        let length2 = dx * dx + dy * dy;
        let stride = self.area.width();
        for y in top..bottom {
            let py = y as f32 + 0.5 - start.1;
            let row = (y - self.area.top) as usize * stride;
            for x in left..right {
                let px = x as f32 + 0.5 - start.0;
                let t = if length2 > 1e-6 {
                    ((px * dx + py * dy) / length2).clamp(0., 1.)
                } else {
                    0.
                };
                let (ox, oy) = (px - t * dx, py - t * dy);
                let cover = (radius + 0.5 - (ox * ox + oy * oy).sqrt()).clamp(0., 1.);
                let cell = &mut self.values[row + (x - self.area.left) as usize];
                *cell = cell.max(cover);
            }
        }
    }

    /// Add a filled polygon (even-odd), sampled 4x4 per pixel.
    pub fn add_polygon(&mut self, points: &[PointF]) {
        if points.len() < 3 {
            return;
        }
        const SAMPLES: i32 = 4;
        let min_y = points.iter().fold(f32::MAX, |acc, p| acc.min(p.1));
        let max_y = points.iter().fold(f32::MIN, |acc, p| acc.max(p.1));
        let top = (min_y.floor() as i32).max(self.area.top);
        let bottom = (max_y.ceil() as i32).min(self.area.bottom);
        let stride = self.area.width();
        let weight = 1. / (SAMPLES * SAMPLES) as f32;
        let mut row = vec![0f32; stride];
        let mut crossings: Vec<f32> = Vec::new();
        for y in top..bottom {
            row.fill(0.);
            for sub in 0..SAMPLES {
                let sy = y as f32 + (sub as f32 + 0.5) / SAMPLES as f32;
                crossings.clear();
                for index in 0..points.len() {
                    let a = points[index];
                    let b = points[(index + 1) % points.len()];
                    if (a.1 <= sy) != (b.1 <= sy) {
                        crossings.push(a.0 + (sy - a.1) * (b.0 - a.0) / (b.1 - a.1));
                    }
                }
                crossings.sort_by(f32::total_cmp);
                for pair in crossings.chunks_exact(2) {
                    let first = ((pair[0] - self.area.left as f32) * SAMPLES as f32 - 0.5).ceil();
                    let last = ((pair[1] - self.area.left as f32) * SAMPLES as f32 - 0.5).ceil();
                    let first = first.max(0.) as usize;
                    let last = (last.max(0.) as usize).min(stride * SAMPLES as usize);
                    for sample in first..last {
                        row[sample / SAMPLES as usize] += weight;
                    }
                }
            }
            let base = (y - self.area.top) as usize * stride;
            for (cell, cover) in self.values[base..base + stride].iter_mut().zip(&row) {
                *cell = cell.max(cover.min(1.));
            }
        }
    }

    /// Blend `color` through the coverage.
    pub fn blend(&self, image: &mut Raster<'_>, color: [u8; 4]) {
        let stride = self.area.width();
        let alpha = f32::from(color[3]) / 255.;
        for (row, values) in self.values.chunks_exact(stride).enumerate() {
            let y = self.area.top as usize + row;
            let start = (y * image.width as usize + self.area.left as usize) * 4;
            let pixels = &mut image.rgba[start..start + stride * 4];
            for (px, cover) in pixels.chunks_exact_mut(4).zip(values) {
                if *cover > 0. {
                    blend(px, color, cover * alpha);
                }
            }
        }
    }
}

fn blend(px: &mut [u8], color: [u8; 4], alpha: f32) {
    for channel in 0..3 {
        let old = f32::from(px[channel]);
        px[channel] = (old + (f32::from(color[channel]) - old) * alpha).round() as u8;
    }
    px[3] = 255;
}

/// Blend a solid rectangle without antialiasing.
pub fn fill_area(image: &mut Raster<'_>, area: Area, color: [u8; 4]) {
    let Some(area) = area.clipped(image.width, image.height) else {
        return;
    };
    let alpha = f32::from(color[3]) / 255.;
    for y in area.top as usize..area.bottom as usize {
        let start = (y * image.width as usize + area.left as usize) * 4;
        for px in image.rgba[start..start + area.width() * 4].chunks_exact_mut(4) {
            blend(px, color, alpha);
        }
    }
}

/// Blend an 8-bit mask of `mask_w` columns at `(x, y)` with `color`.
pub fn blend_mask(
    image: &mut Raster<'_>,
    x: i32,
    y: i32,
    mask: &[u8],
    mask_w: u32,
    color: [u8; 4],
) {
    if mask_w == 0 {
        return;
    }
    for (row, values) in mask.chunks_exact(mask_w as usize).enumerate() {
        let py = y + row as i32;
        if py < 0 || py >= image.height as i32 {
            continue;
        }
        for (col, value) in values.iter().enumerate() {
            let px = x + col as i32;
            if *value == 0 || px < 0 || px >= image.width as i32 {
                continue;
            }
            let at = (py as usize * image.width as usize + px as usize) * 4;
            blend(
                &mut image.rgba[at..at + 4],
                color,
                f32::from(*value) / 255. * f32::from(color[3]) / 255.,
            );
        }
    }
}

/// Copy `area` out of the image, with the clipped rectangle it covers.
pub fn copy_area(rgba: &[u8], width: u32, height: u32, area: Area) -> Option<(Area, Vec<u8>)> {
    let area = area.clipped(width, height)?;
    let mut out = Vec::with_capacity(area.width() * area.height() * 4);
    for y in area.top as usize..area.bottom as usize {
        let start = (y * width as usize + area.left as usize) * 4;
        out.extend_from_slice(&rgba[start..start + area.width() * 4]);
    }
    Some((area, out))
}

/// Paste a patch made by [`copy_area`] back.
pub fn paste_area(image: &mut Raster<'_>, area: Area, patch: &[u8]) {
    let bytes = area.width() * 4;
    for (row, line) in patch.chunks_exact(bytes).enumerate() {
        let start = ((area.top as usize + row) * image.width as usize + area.left as usize) * 4;
        image.rgba[start..start + bytes].copy_from_slice(line);
    }
}

/// Blur a whole patch with three box passes per axis (close to a Gaussian).
///
/// Samples outside the patch repeat its edge pixels, so sharp surroundings do
/// not leak into the border.
pub fn blur(patch: &mut [u8], width: usize, height: usize, radius: usize) {
    if width == 0 || height == 0 || radius == 0 {
        return;
    }
    let mut line = vec![[0u32; 3]; width.max(height)];
    for _ in 0..3 {
        for y in 0..height {
            blur_line(patch, y * width, 1, width, radius, &mut line);
        }
        for x in 0..width {
            blur_line(patch, x, width, height, radius, &mut line);
        }
    }
}

fn blur_line(
    patch: &mut [u8],
    first: usize,
    step: usize,
    count: usize,
    radius: usize,
    line: &mut [[u32; 3]],
) {
    for (index, cell) in line[..count].iter_mut().enumerate() {
        let at = (first + index * step) * 4;
        *cell = [
            u32::from(patch[at]),
            u32::from(patch[at + 1]),
            u32::from(patch[at + 2]),
        ];
    }
    let last = count - 1;
    let size = (radius * 2 + 1) as u32;
    let mut sum = [0u32; 3];
    for offset in 0..=radius * 2 {
        let source = line[offset.saturating_sub(radius).min(last)];
        for channel in 0..3 {
            sum[channel] += source[channel];
        }
    }
    for index in 0..count {
        let at = (first + index * step) * 4;
        let enter = line[(index + radius + 1).min(last)];
        let leave = line[index.saturating_sub(radius)];
        for channel in 0..3 {
            patch[at + channel] = ((sum[channel] + size / 2) / size) as u8;
            sum[channel] = sum[channel] + enter[channel] - leave[channel];
        }
    }
}

/// Replace a patch with averaged blocks of about `block` pixels.
pub fn pixelate(patch: &mut [u8], width: usize, height: usize, block: usize) {
    if width == 0 || height == 0 || block < 2 {
        return;
    }
    let columns = width.div_ceil(block);
    let rows = height.div_ceil(block);
    for row in 0..rows {
        let (top, bottom) = (row * height / rows, (row + 1) * height / rows);
        for column in 0..columns {
            let (left, right) = (column * width / columns, (column + 1) * width / columns);
            let mut sum = [0u32; 3];
            for y in top..bottom {
                for x in left..right {
                    let at = (y * width + x) * 4;
                    for channel in 0..3 {
                        sum[channel] += u32::from(patch[at + channel]);
                    }
                }
            }
            let count = (((bottom - top) * (right - left)) as u32).max(1);
            for y in top..bottom {
                for x in left..right {
                    let at = (y * width + x) * 4;
                    for channel in 0..3 {
                        patch[at + channel] = (sum[channel] / count) as u8;
                    }
                }
            }
        }
    }
}

/// Smooth resize by averaging the source area behind every target pixel.
pub fn resize_area(rgba: &[u8], width: u32, height: u32, new_w: u32, new_h: u32) -> Vec<u8> {
    let (width, height) = (width as usize, height as usize);
    let (new_w, new_h) = (new_w as usize, new_h as usize);
    let columns = area_weights(width, new_w);
    let rows = area_weights(height, new_h);
    let mut middle = vec![0f32; new_w * height * 4];
    for y in 0..height {
        for (x, (first, weights)) in columns.iter().enumerate() {
            let out = (y * new_w + x) * 4;
            for (offset, weight) in weights.iter().enumerate() {
                let at = (y * width + first + offset) * 4;
                for channel in 0..4 {
                    middle[out + channel] += f32::from(rgba[at + channel]) * weight;
                }
            }
        }
    }
    let mut result = vec![0u8; new_w * new_h * 4];
    let mut line = vec![0f32; new_w * 4];
    for (y, (first, weights)) in rows.iter().enumerate() {
        line.fill(0.);
        for (offset, weight) in weights.iter().enumerate() {
            let start = (first + offset) * new_w * 4;
            for (cell, value) in line.iter_mut().zip(&middle[start..start + new_w * 4]) {
                *cell += value * weight;
            }
        }
        let start = y * new_w * 4;
        for (out, value) in result[start..start + new_w * 4].iter_mut().zip(&line) {
            *out = value.round().clamp(0., 255.) as u8;
        }
    }
    result
}

fn area_weights(source: usize, target: usize) -> Vec<(usize, Vec<f32>)> {
    let ratio = source as f64 / target as f64;
    (0..target)
        .map(|index| {
            let start = index as f64 * ratio;
            let end = (start + ratio).min(source as f64);
            let first = (start.floor() as usize).min(source - 1);
            let last = (end.ceil() as usize).clamp(first + 1, source);
            let mut weights: Vec<f32> = (first..last)
                .map(|cell| {
                    let cover = end.min((cell + 1) as f64) - start.max(cell as f64);
                    cover.max(0.) as f32
                })
                .collect();
            let total: f32 = weights.iter().sum();
            if total > 0. {
                weights.iter_mut().for_each(|weight| *weight /= total);
            } else {
                weights[0] = 1.;
            }
            (first, weights)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(width: u32, height: u32, color: [u8; 4]) -> Vec<u8> {
        color.repeat((width * height) as usize)
    }

    const fn area(left: i32, top: i32, right: i32, bottom: i32) -> Area {
        Area {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn capsule_covers_center_and_leaves_far_pixels() {
        let mut rgba = solid(20, 20, [255; 4]);
        let mut coverage = Coverage::new(area(0, 0, 20, 20), 20, 20).unwrap();
        coverage.add_capsule((5., 10.), (15., 10.), 2.);
        coverage.blend(
            &mut Raster {
                width: 20,
                height: 20,
                rgba: &mut rgba,
            },
            [0, 0, 0, 255],
        );
        let at = |x: usize, y: usize| rgba[(y * 20 + x) * 4];
        assert_eq!(at(10, 10), 0);
        assert_eq!(at(10, 2), 255);
    }

    #[test]
    fn polygon_fills_inside_only() {
        let mut coverage = Coverage::new(area(0, 0, 10, 10), 10, 10).unwrap();
        coverage.add_polygon(&[(2., 2.), (8., 2.), (8., 8.), (2., 8.)]);
        assert!((coverage.values[5 * 10 + 5] - 1.).abs() < 1e-3);
        assert_eq!(coverage.values[0], 0.);
        assert_eq!(coverage.values[5 * 10 + 8], 0.);
    }

    #[test]
    fn blur_keeps_flat_color() {
        let mut patch = solid(9, 7, [40, 80, 120, 255]);
        blur(&mut patch, 9, 7, 20);
        assert_eq!(patch, solid(9, 7, [40, 80, 120, 255]));
    }

    #[test]
    fn pixelate_makes_one_color_per_block() {
        let mut patch = solid(4, 2, [0, 0, 0, 255]);
        patch[0] = 80;
        pixelate(&mut patch, 4, 2, 2);
        assert_eq!(patch[0], 20);
        assert_eq!(patch[4], 20);
        assert_eq!(patch[8], 0);
    }

    #[test]
    fn resize_averages_pixels() {
        let mut source = solid(2, 2, [0, 0, 0, 255]);
        source[0] = 200;
        assert_eq!(resize_area(&source, 2, 2, 1, 1), vec![50, 0, 0, 255]);
    }

    #[test]
    fn copied_area_pastes_back() {
        let source = solid(6, 6, [9, 8, 7, 255]);
        let (clip, patch) = copy_area(&source, 6, 6, area(-3, 2, 4, 9)).unwrap();
        assert_eq!(clip, area(0, 2, 4, 6));
        let mut target = solid(6, 6, [0, 0, 0, 255]);
        paste_area(
            &mut Raster {
                width: 6,
                height: 6,
                rgba: &mut target,
            },
            clip,
            &patch,
        );
        assert_eq!(&target[2 * 6 * 4..2 * 6 * 4 + 3], &[9, 8, 7]);
        assert_eq!(target[0], 0);
    }
}
