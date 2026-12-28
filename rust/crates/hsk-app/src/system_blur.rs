//! Two-pass exponential (IIR) blur matching Python `fluent.system.exponential_blur`.

const ALPHA_PRECISION: i32 = 16;
const PARAM_PRECISION: i32 = 7;

/// Return a blurred copy of packed RGBA8 `rgba`.
///
/// `radius <= 0` returns a copy of the source.
pub fn exponential_blur(width: u32, height: u32, rgba: &[u8], radius: i32) -> Vec<u8> {
    let count = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(4);
    if width == 0 || height == 0 || rgba.len() < count {
        return Vec::new();
    }
    if radius <= 0 {
        return rgba[..count].to_vec();
    }
    let w = width as usize;
    let h = height as usize;
    let mut pixels = Vec::with_capacity(w * h);
    for px in rgba[..count].chunks_exact(4) {
        pixels.push([
            i64::from(px[0]) << PARAM_PRECISION,
            i64::from(px[1]) << PARAM_PRECISION,
            i64::from(px[2]) << PARAM_PRECISION,
            i64::from(px[3]) << PARAM_PRECISION,
        ]);
    }
    let alpha =
        ((1 << ALPHA_PRECISION) as f64 * (1.0 - (-2.3 / f64::from(radius + 1)).exp())) as i64;
    for _ in 0..2 {
        blur_axis(&mut pixels, w, h, alpha, true);
        blur_axis(&mut pixels, w, h, alpha, false);
    }
    let mut out = vec![0u8; count];
    for (i, px) in pixels.iter().enumerate() {
        let o = i * 4;
        for c in 0..4 {
            out[o + c] = (px[c] >> PARAM_PRECISION).clamp(0, 255) as u8;
        }
    }
    out
}

fn blur_axis(pixels: &mut [[i64; 4]], width: usize, height: usize, alpha: i64, horizontal: bool) {
    if horizontal {
        for y in 0..height {
            let row = y * width;
            blur_line(pixels, row, 1, width, alpha);
        }
    } else {
        for x in 0..width {
            blur_line(pixels, x, width, height, alpha);
        }
    }
}

fn blur_line(pixels: &mut [[i64; 4]], start: usize, stride: usize, len: usize, alpha: i64) {
    if len == 0 {
        return;
    }
    let mut acc = pixels[start];
    for i in 1..len {
        let idx = start + i * stride;
        acc = iir(acc, pixels[idx], alpha);
        pixels[idx] = acc;
    }
    acc = pixels[start + (len - 1) * stride];
    for i in (0..len - 1).rev() {
        let idx = start + i * stride;
        acc = iir(acc, pixels[idx], alpha);
        pixels[idx] = acc;
    }
}

fn iir(acc: [i64; 4], sample: [i64; 4], alpha: i64) -> [i64; 4] {
    [
        acc[0] + ((alpha * (sample[0] - acc[0])) >> ALPHA_PRECISION),
        acc[1] + ((alpha * (sample[1] - acc[1])) >> ALPHA_PRECISION),
        acc[2] + ((alpha * (sample[2] - acc[2])) >> ALPHA_PRECISION),
        acc[3] + ((alpha * (sample[3] - acc[3])) >> ALPHA_PRECISION),
    ]
}
