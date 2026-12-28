//! Decode pictures, including AVIF and SVG, which the `image` crate cannot read.

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use image::{DynamicImage, RgbaImage};

/// Side of the square that an SVG picture is drawn on.
const SVG_SIDE: u32 = 1600;

/// Decode encoded image bytes. AVIF goes through `avifdec.exe` and keeps transparency.
pub fn decode(bytes: &[u8]) -> Result<DynamicImage> {
    if is_avif(bytes) {
        return decode_avif(bytes);
    }
    if is_svg(bytes) {
        return hsk_win::svg_bytes_to_rgba_scaled(bytes, SVG_SIDE, 1.0)
            .and_then(|(width, height, rgba)| RgbaImage::from_raw(width, height, rgba))
            .map(on_white)
            .context("decode SVG");
    }
    image::load_from_memory(bytes).context("decode image")
}

/// Decode a file for a preview no larger than `side`.
pub fn thumbnail(path: &Path, side: u32) -> Result<RgbaImage> {
    if let Some((width, height, pixels)) = hsk_win::thumbnail_rgba(path, side) {
        return RgbaImage::from_raw(width, height, pixels).context("wic thumbnail");
    }
    let image = decode(&std::fs::read(path)?)?;
    let image = if image.width().max(image.height()) > side {
        image.thumbnail(side, side)
    } else {
        image
    };
    Ok(image.to_rgba8())
}

fn is_svg(bytes: &[u8]) -> bool {
    let head = &bytes[..bytes.len().min(1024)];
    head.windows(4)
        .any(|part| part.eq_ignore_ascii_case(b"<svg"))
}

/// Black lines on a transparent sheet would be invisible for a program that shows it as black.
fn on_white(mut image: RgbaImage) -> DynamicImage {
    for pixel in image.pixels_mut() {
        let alpha = u32::from(pixel[3]);
        for channel in 0..3 {
            // The renderer gives premultiplied colors.
            pixel[channel] = (u32::from(pixel[channel]) + 255 - alpha).min(255) as u8;
        }
        pixel[3] = 255;
    }
    DynamicImage::ImageRgba8(image)
}

/// Whether `bytes` start with an ISO media header of an AVIF image.
fn is_avif(bytes: &[u8]) -> bool {
    bytes.get(4..8) == Some(b"ftyp") && matches!(bytes.get(8..12), Some(b"avif" | b"avis"))
}

fn decode_avif(bytes: &[u8]) -> Result<DynamicImage> {
    let Some(tool) = find_tool("avifdec.exe") else {
        bail!("avifdec.exe was not found. Use Development → Download optimize dependencies.");
    };
    // The temporary copy also hides source names that the tool cannot open.
    let folder = crate::images::optimize::temp_folder("hsk_avif");
    std::fs::create_dir_all(&folder)?;
    let (source, target) = (folder.join("in.avif"), folder.join("out.png"));
    let result = std::fs::write(&source, bytes)
        .map_err(|err| err.to_string())
        .and_then(|()| {
            let args = [
                tool.to_string_lossy().into_owned(),
                "--png-compress".into(),
                "0".into(),
                source.to_string_lossy().into_owned(),
                target.to_string_lossy().into_owned(),
            ];
            crate::images::optimize::run_ffmpeg(&args)
        })
        .map_err(|err| anyhow::anyhow!("decode AVIF: {err}"))
        .and_then(|()| image::open(&target).context("decode AVIF"));
    let _ = std::fs::remove_dir_all(&folder);
    result
}

/// Tool that lies in the project root, above the running program.
fn find_tool(name: &str) -> Option<PathBuf> {
    let exe = std::env::current_exe().unwrap_or_default();
    exe.ancestors()
        .chain(Path::new(env!("CARGO_MANIFEST_DIR")).ancestors())
        .map(|folder| folder.join(name))
        .find(|path| path.is_file())
}

#[cfg(test)]
mod tests {
    use super::{decode, is_avif, thumbnail};
    use std::path::PathBuf;

    #[test]
    fn svg_is_drawn_on_white() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect width="5" height="10" fill="#ff0000"/></svg>"##;
        let image = decode(svg).unwrap().to_rgba8();
        assert_eq!(image.get_pixel(100, 100).0, [255, 0, 0, 255]);
        assert_eq!(image.get_pixel(1500, 100).0, [255, 255, 255, 255]);
    }

    #[test]
    fn avif_header_is_found() {
        assert!(is_avif(b"\0\0\0\x20ftypavif\0\0\0\0"));
        assert!(!is_avif(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR"));
        assert!(!is_avif(b"short"));
    }

    #[test]
    fn thumbnail_shrinks_jpeg_and_avif() {
        let folder = crate::images::optimize::temp_folder("hsk_thumb");
        std::fs::create_dir_all(&folder).unwrap();
        let jpeg = folder.join("cover.jpg");
        image::RgbImage::from_pixel(640, 480, image::Rgb([30, 60, 90]))
            .save(&jpeg)
            .unwrap();
        let thumb = thumbnail(&jpeg, 256).unwrap();
        assert_eq!(thumb.dimensions(), (256, 192));

        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let root = root.canonicalize().unwrap_or(root);
        if root.join("ffmpeg.exe").is_file() {
            let avif = folder.join("place.avif");
            crate::images::optimize::convert_to_avif(&jpeg, &avif, &root, true, None, "yuv420p")
                .unwrap();
            let thumb = thumbnail(&avif, 256).unwrap();
            assert_eq!(thumb.width().max(thumb.height()), 256);
        }
        let _ = std::fs::remove_dir_all(&folder);
    }
}
