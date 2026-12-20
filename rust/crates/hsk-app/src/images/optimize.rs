//! Folder / single / clipboard image optimization — Python `image_optimize` parity.

use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, RgbaImage};
use std::collections::HashMap;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::Command;
const TOOL_EXTENSIONS: [&str; 3] = [".gif", ".mp4", ".avif"];
const RASTER_EXTENSIONS: [&str; 4] = [".png", ".jpg", ".jpeg", ".webp"];
const OUTPUT_EXTENSION_ORDER: [&str; 8] = [
    ".avif", ".png", ".svg", ".jpg", ".jpeg", ".webp", ".gif", ".mp4",
];
const PALETTE_COLORS: usize = 256;
const FLAT_GRAPHIC_MAX_UNIQUE_COLORS: usize = 2048;
const FLAT_GRAPHIC_MIN_DOMINANT_SHARE: f64 = 0.5;
const FLAT_GRAPHIC_COLOR_CAP: usize = 100_000;

/// Options for one folder optimize pass.
#[derive(Clone, Copy, Debug)]
pub struct OptimizeOptions {
    pub quality: bool,
    pub max_size: Option<i32>,
    pub compare_png_avif: bool,
    pub convert_png_to_avif: bool,
    pub clear_output: bool,
}

impl Default for OptimizeOptions {
    fn default() -> Self {
        Self {
            quality: false,
            max_size: None,
            compare_png_avif: true,
            convert_png_to_avif: false,
            clear_output: true,
        }
    }
}

struct SizeStats {
    before_bytes: i64,
    after_bytes: i64,
    count: usize,
}

impl SizeStats {
    fn new() -> Self {
        Self {
            before_bytes: 0,
            after_bytes: 0,
            count: 0,
        }
    }

    fn add(&mut self, before: i64, after: i64) {
        self.before_bytes += before;
        self.after_bytes += after;
        self.count += 1;
    }

    fn format_summary(&self) -> String {
        if self.count == 0 {
            return "📊 No images optimized for size summary.".into();
        }
        let saved = self.before_bytes - self.after_bytes;
        let before_text = harrix_rslib::file::format_byte_size(self.before_bytes);
        let after_text = harrix_rslib::file::format_byte_size(self.after_bytes);
        let images_label = if self.count == 1 { "image" } else { "images" };
        if self.before_bytes > 0 {
            let percent = saved.unsigned_abs() as f64 * 100.0 / self.before_bytes as f64;
            if saved >= 0 {
                return format!(
                    "📊 {} {images_label}: {before_text} → {after_text} (saved {}, {percent:.1}%)",
                    self.count,
                    harrix_rslib::file::format_byte_size(saved)
                );
            }
            return format!(
                "📊 {} {images_label}: {before_text} → {after_text} (grew by {}, {percent:.1}%)",
                self.count,
                harrix_rslib::file::format_byte_size(-saved)
            );
        }
        format!(
            "📊 {} {images_label}: {before_text} → {after_text}",
            self.count
        )
    }
}

/// Optimize supported images in `images_folder` into `output_folder`.
pub fn optimize_images_in_folder(
    images_folder: &Path,
    output_folder: &Path,
    project_root: &Path,
    options: OptimizeOptions,
) -> String {
    let mut lines = Vec::new();
    let mut stats = SizeStats::new();
    if options.clear_output {
        if output_folder.exists() {
            clear_dir_contents(output_folder);
        } else {
            let _ = std::fs::create_dir_all(output_folder);
        }
    } else {
        let _ = std::fs::create_dir_all(output_folder);
    }

    if !images_folder.exists() {
        lines.push(format!(
            "❌ Images folder not found: {}",
            images_folder.display()
        ));
        return lines.join("\n");
    }

    let mut files: Vec<PathBuf> = std::fs::read_dir(images_folder)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| path.is_file())
                .collect()
        })
        .unwrap_or_default();
    files.sort();

    for file in files {
        if is_canvas_numbered_image(&file) {
            lines.push(format!(
                "⏭️ Skipped {} (canvas_NN image is not optimized).",
                file_name(&file)
            ));
            continue;
        }
        let before_size = file.metadata().map(|meta| meta.len() as i64).unwrap_or(0);
        match optimize_image_file(&file, output_folder, project_root, options) {
            Ok(Some(message)) => {
                lines.push(message);
                if let Some(output) = find_optimized_output(output_folder, &stem(&file)) {
                    let after = output.metadata().map(|meta| meta.len() as i64).unwrap_or(0);
                    stats.add(before_size, after);
                }
            }
            Ok(None) => {}
            Err(error) => {
                lines.push(format!(
                    "❌ Error while processing file {}: {error}",
                    file_name(&file)
                ));
            }
        }
    }

    if lines.is_empty() {
        lines.push("🔵 No supported image files found.".into());
    } else if stats.count > 0 {
        lines.push(stats.format_summary());
    }
    lines.join("\n")
}

/// Optimize a folder in place: write to `folder/temp`, replace files, remove temp.
pub fn optimize_and_replace(folder: &Path, project_root: &Path) -> String {
    let output_folder = folder.join("temp");
    let result = optimize_images_in_folder(
        folder,
        &output_folder,
        project_root,
        OptimizeOptions::default(),
    );
    if let Ok(entries) = std::fs::read_dir(folder) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
    if let Ok(entries) = std::fs::read_dir(&output_folder) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(name) = path.file_name() {
                    let _ = std::fs::copy(&path, folder.join(name));
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&output_folder);
    result
}

/// Optimize one file and replace it beside the source.
pub fn optimize_single_image(source: &Path, project_root: &Path) -> String {
    let Some(target_dir) = source.parent() else {
        return format!("❌ No parent folder for {}", source.display());
    };
    let stem = stem(source);
    let temp_root = std::env::temp_dir().join(format!(
        "hsk_opt_single_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let temp_input = temp_root.join("in");
    if std::fs::create_dir_all(&temp_input).is_err() {
        return "❌ Could not create a temporary folder.".into();
    }
    let copied = temp_input.join(file_name(source));
    if let Err(err) = std::fs::copy(source, &copied) {
        let _ = std::fs::remove_dir_all(&temp_root);
        return format!("❌ {err}");
    }
    let output_folder = project_root.join("temp").join("optimized_images");
    let result = optimize_images_in_folder(
        &temp_input,
        &output_folder,
        project_root,
        OptimizeOptions::default(),
    );
    for ext in [".avif", ".png", ".svg"] {
        let output_file = output_folder.join(format!("{stem}{ext}"));
        if output_file.is_file() {
            let target_path = target_dir.join(format!("{stem}{ext}"));
            let _ = std::fs::copy(&output_file, &target_path);
            if target_path != source && source.exists() {
                let _ = std::fs::remove_file(source);
            }
            break;
        }
    }
    let _ = std::fs::remove_dir_all(&temp_root);
    result
}

/// Save a clipboard image as PNG, optimize it, and return `(report, output_path)`.
pub fn optimize_clipboard_png(
    png_bytes: &[u8],
    filename: &str,
    project_root: &Path,
) -> Result<(String, PathBuf), String> {
    let input_dir = project_root.join("temp").join("clipboard_optimize");
    if input_dir.exists() {
        let _ = std::fs::remove_dir_all(&input_dir);
    }
    std::fs::create_dir_all(&input_dir).map_err(|err| err.to_string())?;
    let temp_filename = input_dir.join(filename);
    std::fs::write(&temp_filename, png_bytes).map_err(|err| err.to_string())?;
    let optimized_dir = project_root.join("temp").join("optimized_images");
    let report = optimize_images_in_folder(
        &input_dir,
        &optimized_dir,
        project_root,
        OptimizeOptions::default(),
    );
    let stem = Path::new(filename)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("image");
    let avif = optimized_dir.join(format!("{stem}.avif"));
    let output = if avif.is_file() {
        avif
    } else {
        optimized_dir.join(format!("{stem}.png"))
    };
    Ok((
        format!(
            "Image is saved as {}\n{report}\nImage is optimized and copied to clipboard.",
            temp_filename.display()
        ),
        output,
    ))
}

fn optimize_image_file(
    source: &Path,
    output_folder: &Path,
    project_root: &Path,
    options: OptimizeOptions,
) -> Result<Option<String>, String> {
    if is_canvas_numbered_image(source) {
        return Ok(Some(format!(
            "⏭️ Skipped {} (canvas_NN image is not optimized).",
            file_name(source)
        )));
    }
    let ext = extension(source);
    if ext == ".svg" {
        let dest = output_folder.join(file_name(source));
        return harrix_rslib::img::optimize_svg(source, Some(&dest))
            .map(Some)
            .map_err(|err| err.to_string());
    }
    if TOOL_EXTENSIONS.contains(&ext.as_str()) {
        let output_name = if ext == ".gif" || ext == ".mp4" {
            source
                .with_extension("avif")
                .file_name()
                .map(|name| name.to_os_string())
                .unwrap_or_default()
        } else {
            source
                .file_name()
                .map(|name| name.to_os_string())
                .unwrap_or_default()
        };
        return harrix_rslib::img::optimize_image_with_tools(
            source,
            output_folder.join(output_name),
            project_root,
            options.quality,
            options.max_size,
        )
        .map(Some)
        .map_err(|err| err.to_string());
    }
    if RASTER_EXTENSIONS.contains(&ext.as_str()) {
        return optimize_raster_file(source, output_folder, project_root, options).map(Some);
    }
    Ok(None)
}

fn optimize_raster_file(
    source: &Path,
    output_folder: &Path,
    project_root: &Path,
    options: OptimizeOptions,
) -> Result<String, String> {
    std::fs::create_dir_all(output_folder).map_err(|err| err.to_string())?;
    let ext = extension(source);
    if ext == ".png" {
        if options.compare_png_avif {
            return process_png_compare(source, output_folder, project_root, options);
        }
        if options.convert_png_to_avif {
            return process_png_to_avif(source, output_folder, project_root, options);
        }
        let image = load_and_resize(source, options.max_size)?;
        let output_path = output_folder.join(format!("{}.png", stem(source)));
        std::fs::write(&output_path, encode_optimized_png(&image)?)
            .map_err(|err| err.to_string())?;
        return Ok(format!(
            "✅ File {} successfully optimized.",
            file_name(source)
        ));
    }
    if ext == ".jpg" || ext == ".jpeg" || ext == ".webp" {
        let output_path = output_folder.join(format!("{}.avif", stem(source)));
        convert_to_avif(
            source,
            &output_path,
            project_root,
            options.quality,
            options.max_size,
            "yuv420p",
        )?;
        return Ok(format!(
            "✅ File {} successfully converted to AVIF.",
            file_name(source)
        ));
    }
    Err(format!(
        "File {} is not a supported raster format.",
        file_name(source)
    ))
}

fn process_png_compare(
    source: &Path,
    output_folder: &Path,
    project_root: &Path,
    options: OptimizeOptions,
) -> Result<String, String> {
    std::fs::create_dir_all(output_folder).map_err(|err| err.to_string())?;
    let image = load_and_resize(source, options.max_size)?;
    let png_bytes = encode_optimized_png(&image)?;
    let output_png = output_folder.join(format!("{}.png", stem(source)));
    let output_avif = output_folder.join(format!("{}.avif", stem(source)));
    let flat_graphic = is_flat_graphic(&image);
    let avif_quality = flat_graphic || options.quality;
    let pix_fmt = if flat_graphic { "yuv444p" } else { "yuv420p" };
    let avif_label = if flat_graphic {
        "high-quality AVIF"
    } else {
        "AVIF"
    };

    let temp_dir = std::env::temp_dir().join(format!(
        "png_compare_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&temp_dir).map_err(|err| err.to_string())?;
    let temp_png = temp_dir.join("input.png");
    image.save(&temp_png).map_err(|err| err.to_string())?;
    let temp_avif = temp_dir.join("output.avif");
    let convert = convert_to_avif(
        &temp_png,
        &temp_avif,
        project_root,
        avif_quality,
        None,
        pix_fmt,
    );
    let avif_bytes =
        convert.and_then(|()| std::fs::read(&temp_avif).map_err(|err| err.to_string()));
    let _ = std::fs::remove_dir_all(&temp_dir);
    let avif_bytes = avif_bytes?;
    let png_size = png_bytes.len();
    let avif_size = avif_bytes.len();
    if png_size <= avif_size {
        std::fs::write(&output_png, &png_bytes).map_err(|err| err.to_string())?;
        return Ok(format!(
            "✅ File {} kept as PNG (smaller size): PNG {:.2} KB, {avif_label} {:.2} KB.",
            file_name(source),
            png_size as f64 / 1024.0,
            avif_size as f64 / 1024.0
        ));
    }
    std::fs::write(&output_avif, &avif_bytes).map_err(|err| err.to_string())?;
    Ok(format!(
        "✅ File {} converted to {avif_label} (smaller size): PNG {:.2} KB, {avif_label} {:.2} KB.",
        file_name(source),
        png_size as f64 / 1024.0,
        avif_size as f64 / 1024.0
    ))
}

fn process_png_to_avif(
    source: &Path,
    output_folder: &Path,
    project_root: &Path,
    options: OptimizeOptions,
) -> Result<String, String> {
    std::fs::create_dir_all(output_folder).map_err(|err| err.to_string())?;
    let output_path = output_folder.join(format!("{}.avif", stem(source)));
    let image = load_and_resize(source, options.max_size)?;
    let temp_dir = std::env::temp_dir().join(format!(
        "png_to_avif_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&temp_dir).map_err(|err| err.to_string())?;
    let temp_png = temp_dir.join("input.png");
    image.save(&temp_png).map_err(|err| err.to_string())?;
    let result = convert_to_avif(
        &temp_png,
        &output_path,
        project_root,
        options.quality,
        None,
        "yuv420p",
    );
    let _ = std::fs::remove_dir_all(&temp_dir);
    result?;
    Ok(format!(
        "✅ File {} successfully converted to AVIF.",
        file_name(source)
    ))
}

fn convert_to_avif(
    source: &Path,
    output: &Path,
    project_root: &Path,
    quality: bool,
    max_size: Option<i32>,
    pix_fmt: &str,
) -> Result<(), String> {
    if let Some(parent) = output.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let ffmpeg = project_root.join("ffmpeg.exe");
    let crf = if quality { "18" } else { "28" };
    let mut args = vec![
        ffmpeg.to_string_lossy().into_owned(),
        "-i".into(),
        source.to_string_lossy().into_owned(),
        "-c:v".into(),
        "libaom-av1".into(),
        "-crf".into(),
        crf.into(),
        "-cpu-used".into(),
        "4".into(),
        "-pix_fmt".into(),
        pix_fmt.into(),
    ];
    if let Some(max_size) = max_size {
        args.push("-vf".into());
        args.push(format!(
            "scale='if(gt(iw,ih),min({max_size},iw),-1)':'if(gt(iw,ih),-1,min({max_size},ih))'"
        ));
    }
    args.extend([
        "-frames:v".into(),
        "1".into(),
        "-y".into(),
        output.to_string_lossy().into_owned(),
    ]);
    run_ffmpeg(&args)?;
    if output.is_file() {
        Ok(())
    } else {
        Err(format!("ffmpeg did not write {}", output.display()))
    }
}

fn load_and_resize(source: &Path, max_size: Option<i32>) -> Result<DynamicImage, String> {
    let opened = image::open(source).map_err(|err| err.to_string())?;
    let mut image = if opened.color().has_alpha() {
        DynamicImage::ImageRgba8(opened.to_rgba8())
    } else {
        DynamicImage::ImageRgb8(opened.to_rgb8())
    };
    if let Some(max_size) = max_size {
        let max_size = max_size.max(1) as u32;
        let (width, height) = image.dimensions();
        if width.max(height) > max_size {
            image = image.resize(max_size, max_size, FilterType::Lanczos3);
        }
    }
    Ok(image)
}

fn encode_optimized_png(image: &DynamicImage) -> Result<Vec<u8>, String> {
    let rgba = image.to_rgba8();
    let (palette, indices, trns) = quantize_rgba(&rgba, PALETTE_COLORS);
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, rgba.width(), rgba.height());
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_palette(palette);
        if let Some(trns) = trns {
            encoder.set_trns(trns);
        }
        encoder.set_compression(png::Compression::High);
        let mut writer = encoder.write_header().map_err(|err| err.to_string())?;
        writer
            .write_image_data(&indices)
            .map_err(|err| err.to_string())?;
    }
    Ok(out)
}

fn quantize_rgba(image: &RgbaImage, max_colors: usize) -> (Vec<u8>, Vec<u8>, Option<Vec<u8>>) {
    let pixels: Vec<[u8; 4]> = image.pixels().map(|pixel| pixel.0).collect();
    let mut unique: HashMap<[u8; 4], usize> = HashMap::new();
    for pixel in &pixels {
        *unique.entry(*pixel).or_insert(0) += 1;
    }
    let palette_pixels = if unique.len() <= max_colors {
        unique.keys().copied().collect::<Vec<_>>()
    } else {
        median_cut(pixels.clone(), max_colors)
    };
    let mut palette = Vec::with_capacity(palette_pixels.len() * 3);
    let mut alphas = Vec::with_capacity(palette_pixels.len());
    let mut has_alpha = false;
    for pixel in &palette_pixels {
        palette.extend_from_slice(&pixel[..3]);
        alphas.push(pixel[3]);
        if pixel[3] != 255 {
            has_alpha = true;
        }
    }
    let mut index_of: HashMap<[u8; 4], u8> = HashMap::new();
    for (index, pixel) in palette_pixels.iter().enumerate() {
        index_of.insert(*pixel, index as u8);
    }
    let indices = pixels
        .iter()
        .map(|pixel| {
            if let Some(index) = index_of.get(pixel) {
                *index
            } else {
                nearest_palette_index(*pixel, &palette_pixels)
            }
        })
        .collect();
    (palette, indices, has_alpha.then_some(alphas))
}

fn median_cut(mut pixels: Vec<[u8; 4]>, max_colors: usize) -> Vec<[u8; 4]> {
    let mut buckets = vec![pixels.split_off(0)];
    while buckets.len() < max_colors {
        let Some((index, _)) = buckets
            .iter()
            .enumerate()
            .filter(|(_, bucket)| bucket.len() > 1)
            .max_by_key(|(_, bucket)| channel_range(bucket))
        else {
            break;
        };
        let mut bucket = buckets.swap_remove(index);
        let channel = longest_channel(&bucket);
        bucket.sort_by_key(|pixel| pixel[channel]);
        let mid = bucket.len() / 2;
        let right = bucket.split_off(mid);
        buckets.push(bucket);
        buckets.push(right);
    }
    buckets
        .into_iter()
        .filter(|bucket| !bucket.is_empty())
        .map(|bucket| average_color(&bucket))
        .collect()
}

fn channel_range(bucket: &[[u8; 4]]) -> u8 {
    let mut min = [255u8; 4];
    let mut max = [0u8; 4];
    for pixel in bucket {
        for i in 0..4 {
            min[i] = min[i].min(pixel[i]);
            max[i] = max[i].max(pixel[i]);
        }
    }
    (0..4).map(|i| max[i] - min[i]).max().unwrap_or(0)
}

fn longest_channel(bucket: &[[u8; 4]]) -> usize {
    let mut min = [255u8; 4];
    let mut max = [0u8; 4];
    for pixel in bucket {
        for i in 0..4 {
            min[i] = min[i].min(pixel[i]);
            max[i] = max[i].max(pixel[i]);
        }
    }
    (0..4).max_by_key(|i| max[*i] - min[*i]).unwrap_or(0)
}

fn average_color(bucket: &[[u8; 4]]) -> [u8; 4] {
    let mut sums = [0u64; 4];
    for pixel in bucket {
        for i in 0..4 {
            sums[i] += u64::from(pixel[i]);
        }
    }
    let n = bucket.len() as u64;
    [
        (sums[0] / n) as u8,
        (sums[1] / n) as u8,
        (sums[2] / n) as u8,
        (sums[3] / n) as u8,
    ]
}

fn nearest_palette_index(pixel: [u8; 4], palette: &[[u8; 4]]) -> u8 {
    palette
        .iter()
        .enumerate()
        .min_by_key(|(_, candidate)| {
            (0..4)
                .map(|i| {
                    let delta = i32::from(pixel[i]) - i32::from(candidate[i]);
                    delta * delta
                })
                .sum::<i32>()
        })
        .map(|(index, _)| index as u8)
        .unwrap_or(0)
}

fn is_flat_graphic(image: &DynamicImage) -> bool {
    let rgb = image.to_rgb8();
    let total_pixels = (rgb.width() as usize).saturating_mul(rgb.height() as usize);
    if total_pixels == 0 {
        return false;
    }
    let mut colors: HashMap<[u8; 3], usize> = HashMap::new();
    for pixel in rgb.pixels() {
        *colors.entry(pixel.0).or_insert(0) += 1;
        if colors.len() > FLAT_GRAPHIC_COLOR_CAP {
            return false;
        }
    }
    if colors.len() > FLAT_GRAPHIC_MAX_UNIQUE_COLORS {
        return false;
    }
    let dominant = colors.values().copied().max().unwrap_or(0);
    (dominant as f64) / (total_pixels as f64) >= FLAT_GRAPHIC_MIN_DOMINANT_SHARE
}

pub(crate) fn find_optimized_output(output_folder: &Path, stem: &str) -> Option<PathBuf> {
    for ext in OUTPUT_EXTENSION_ORDER {
        let candidate = output_folder.join(format!("{stem}{ext}"));
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

pub(crate) fn is_canvas_numbered_image(path: &Path) -> bool {
    let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
        return false;
    };
    let lower = stem.to_ascii_lowercase();
    let Some(rest) = lower.strip_prefix("canvas_") else {
        return false;
    };
    !rest.is_empty() && rest.chars().all(|ch| ch.is_ascii_digit())
}

fn clear_dir_contents(path: &Path) {
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let child = entry.path();
            if child.is_dir() {
                let _ = std::fs::remove_dir_all(&child);
            } else {
                let _ = std::fs::remove_file(&child);
            }
        }
    }
}

pub(crate) fn run_ffmpeg(args: &[String]) -> Result<(), String> {
    if args.is_empty() {
        return Err("Command failed".into());
    }
    let mut cmd = Command::new(&args[0]);
    if args.len() > 1 {
        cmd.args(&args[1..]);
    }
    hide_console(&mut cmd);
    match cmd.output() {
        Ok(output) if output.status.success() => Ok(()),
        Ok(output) => {
            let details = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            let text = if details.trim().is_empty() {
                stdout.trim().to_string()
            } else {
                details.trim().to_string()
            };
            Err(if text.is_empty() {
                format!("Command failed: {}", args.join(" "))
            } else {
                text
            })
        }
        Err(err) => Err(err.to_string()),
    }
}

#[cfg(windows)]
fn hide_console(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000);
}

#[cfg(not(windows))]
fn hide_console(_cmd: &mut Command) {}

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

fn stem(path: &Path) -> String {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("")
        .to_string()
}

/// Encode clipboard bytes as PNG, converting JPEG/WebP when needed.
pub fn clipboard_bytes_to_png(bytes: &[u8], mime: &str) -> Result<Vec<u8>, String> {
    if mime.contains("png") {
        return Ok(bytes.to_vec());
    }
    let image = image::load_from_memory(bytes).map_err(|err| err.to_string())?;
    let mut out = Cursor::new(Vec::new());
    image
        .write_to(&mut out, image::ImageFormat::Png)
        .map_err(|err| err.to_string())?;
    Ok(out.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    fn project_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../")
            .canonicalize()
            .unwrap()
    }

    #[test]
    fn canvas_numbered_stems_are_skipped() {
        assert!(is_canvas_numbered_image(Path::new("canvas_01.png")));
        assert!(is_canvas_numbered_image(Path::new("Canvas_2.avif")));
        assert!(!is_canvas_numbered_image(Path::new("canvas.png")));
        assert!(!is_canvas_numbered_image(Path::new("photo.png")));
    }

    #[test]
    fn optimize_folder_skips_canvas_and_writes_output() {
        let root = project_root();
        if !root.join("ffmpeg.exe").is_file() {
            return;
        }
        let dir = std::env::temp_dir().join(format!(
            "hsk_opt_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let input = dir.join("in");
        let output = dir.join("out");
        std::fs::create_dir_all(&input).unwrap();
        let mut photo = RgbaImage::from_pixel(32, 24, Rgba([20, 80, 160, 255]));
        photo.put_pixel(0, 0, Rgba([200, 10, 10, 255]));
        photo.save(input.join("photo.png")).unwrap();
        RgbaImage::from_pixel(8, 8, Rgba([0, 0, 0, 255]))
            .save(input.join("canvas_01.png"))
            .unwrap();
        let report = optimize_images_in_folder(&input, &output, &root, OptimizeOptions::default());
        assert!(report.contains("Skipped canvas_01.png"), "{report}");
        assert!(
            output.join("photo.png").is_file() || output.join("photo.avif").is_file(),
            "{report}"
        );
        assert!(!output.join("canvas_01.png").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
