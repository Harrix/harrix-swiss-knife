//! Convert AVIF → JPG/PNG and MP4 → GIF beside the source files.

use std::path::{Path, PathBuf};

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, RgbaImage};

/// Convert one AVIF to JPEG or PNG next to the source.
pub fn convert_avif(source: &Path, jpeg: bool) -> Result<PathBuf, String> {
    if extension(source) != ".avif" {
        return Err(format!("Expected an AVIF file, got {}", file_name(source)));
    }
    let suffix = if jpeg { ".jpg" } else { ".png" };
    let output = default_output_path(source, suffix);
    let image = decode_avif(source)?;
    if jpeg {
        let rgb = flatten_jpeg(&image);
        let file = std::fs::File::create(&output).map_err(|err| err.to_string())?;
        let mut encoder = JpegEncoder::new_with_quality(file, 95);
        encoder.encode_image(&rgb).map_err(|err| err.to_string())?;
    } else {
        let prepared = prepare_png(&image);
        prepared.save(&output).map_err(|err| err.to_string())?;
    }
    Ok(output)
}

/// Convert one MP4 to GIF next to the source via ffmpeg palette graph.
pub fn convert_mp4_to_gif(source: &Path, project_root: &Path) -> Result<PathBuf, String> {
    if extension(source) != ".mp4" {
        return Err(format!("Expected an MP4 file, got {}", file_name(source)));
    }
    if !source.is_file() {
        return Err(format!("Source not found: {}", source.display()));
    }
    let ffmpeg = project_root.join("ffmpeg.exe");
    if !ffmpeg.is_file() {
        return Err(format!(
            "ffmpeg.exe not found in {}",
            project_root.display()
        ));
    }
    let output = default_output_path(source, ".gif");
    let vf = "fps=12,scale=trunc(iw/2)*2:trunc(ih/2)*2:flags=lanczos,split[s0][s1];[s0]palettegen=stats_mode=diff[p];[s1][p]paletteuse=dither=bayer:bayer_scale=5";
    let args = vec![
        ffmpeg.to_string_lossy().into_owned(),
        "-hide_banner".into(),
        "-y".into(),
        "-i".into(),
        source.to_string_lossy().into_owned(),
        "-an".into(),
        "-vf".into(),
        vf.into(),
        output.to_string_lossy().into_owned(),
    ];
    super::optimize::run_ffmpeg(&args)?;
    if !output.is_file() || output.metadata().map(|meta| meta.len()).unwrap_or(0) == 0 {
        return Err(format!("ffmpeg failed converting {}", file_name(source)));
    }
    Ok(output)
}

fn decode_avif(source: &Path) -> Result<DynamicImage, String> {
    std::fs::read(source)
        .map_err(anyhow::Error::from)
        .and_then(|bytes| crate::image_decode::decode(&bytes))
        .map_err(|err| format!("Could not decode {}: {err:#}", file_name(source)))
}

fn flatten_jpeg(image: &DynamicImage) -> image::RgbImage {
    if image.color().has_alpha() {
        let rgba = image.to_rgba8();
        flatten_rgba(&rgba)
    } else {
        image.to_rgb8()
    }
}

fn flatten_rgba(rgba: &RgbaImage) -> image::RgbImage {
    let mut rgb = image::RgbImage::new(rgba.width(), rgba.height());
    for (x, y, pixel) in rgba.enumerate_pixels() {
        let alpha = f32::from(pixel[3]) / 255.0;
        let blend = |channel: u8| -> u8 {
            ((f32::from(channel) * alpha) + (255.0 * (1.0 - alpha))).round() as u8
        };
        rgb.put_pixel(
            x,
            y,
            image::Rgb([blend(pixel[0]), blend(pixel[1]), blend(pixel[2])]),
        );
    }
    rgb
}

fn prepare_png(image: &DynamicImage) -> DynamicImage {
    if image.color().has_alpha() {
        DynamicImage::ImageRgba8(image.to_rgba8())
    } else {
        DynamicImage::ImageRgb8(image.to_rgb8())
    }
}

/// Return a free path next to `source` with `suffix`.
pub fn default_output_path(source: &Path, suffix: &str) -> PathBuf {
    let folder = source.parent().unwrap_or_else(|| Path::new("."));
    let base = source
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("image");
    let path = folder.join(format!("{base}{suffix}"));
    if !path.exists() {
        return path;
    }
    let mut index = 1;
    loop {
        let candidate = folder.join(format!("{base}_{index}{suffix}"));
        if !candidate.exists() {
            return candidate;
        }
        index += 1;
    }
}

fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| format!(".{}", ext.to_ascii_lowercase()))
        .unwrap_or_default()
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_output_path_adds_numeric_suffix() {
        let dir = std::env::temp_dir().join(format!(
            "hsk_convert_path_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("shot.avif");
        std::fs::write(&source, b"x").unwrap();
        let first = default_output_path(&source, ".jpg");
        assert_eq!(first.file_name().unwrap(), "shot.jpg");
        std::fs::write(&first, b"y").unwrap();
        let second = default_output_path(&source, ".jpg");
        assert_eq!(second.file_name().unwrap(), "shot_1.jpg");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
