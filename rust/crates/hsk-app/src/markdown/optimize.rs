//! Optimize images referenced from Markdown — Python `md_image_optimize` parity.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use gpui_kit::*;
use serde_json::Value;

use crate::images::optimize::{
    find_optimized_output, is_canvas_numbered_image, optimize_images_in_folder, OptimizeOptions,
};

use super::{cfg_i64, is_g_md, rglob_md, show_bg, show_now};

const SUPPORTED: [&str; 8] = [
    ".jpg", ".jpeg", ".webp", ".gif", ".mp4", ".png", ".svg", ".avif",
];
const UNCHANGED: &str = "File is not changed.";
const CONFIG_KEY: &str = "optimize_images_folder_max_size";
const DEFAULT_MAX_SIZE: i64 = 1024;

#[derive(Default)]
struct SizeStats {
    before_bytes: i64,
    after_bytes: i64,
    count: usize,
}

impl SizeStats {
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

pub fn start_optimize_in_md(cx: &mut App, root: PathBuf, dark: bool) {
    crate::dev::dialogs::pick_folder(
        cx,
        "Select folder with Markdown files",
        move |cx, folder| {
            let Some(folder) = folder else {
                return;
            };
            let default = cfg_i64(&root, CONFIG_KEY, DEFAULT_MAX_SIZE);
            crate::text_result::prompt_text(
                cx,
                dark,
                "Optimize images — size limit (0 = not limited)",
                &default.to_string(),
                move |cx, text| {
                    let Ok(value) = text.trim().parse::<i64>() else {
                        show_now(
                            cx,
                            dark,
                            "Optimize images in MD in …",
                            format!("❌ Invalid max size: {text}"),
                        );
                        return;
                    };
                    save_max_size(&root, value.max(0));
                    let max_size = if value > 0 { Some(value as i32) } else { None };
                    show_bg(cx, dark, "Optimize images in MD in …", move || {
                        optimize_folder(&root, &folder, max_size)
                    });
                },
            );
        },
    );
}

pub fn start_optimize_selected(cx: &mut App, root: PathBuf, dark: bool) {
    crate::dev::dialogs::pick_files(cx, "Select images to optimize", move |cx, paths| {
        if paths.is_empty() {
            return;
        }
        crate::text_result::prompt_text(
            cx,
            dark,
            "Max image size in px (0 = not limited)",
            "1024",
            move |cx, text| {
                let Ok(value) = text.trim().parse::<i64>() else {
                    show_now(
                        cx,
                        dark,
                        "Optimize selected images in …",
                        format!("❌ Invalid max size: {text}"),
                    );
                    return;
                };
                let max_size = if value > 0 { Some(value as i32) } else { None };
                show_bg(cx, dark, "Optimize selected images in …", move || {
                    optimize_selected(&root, &paths, max_size)
                });
            },
        );
    });
}

fn save_max_size(root: &Path, value: i64) {
    let path = root.join("config").join("config.json");
    let _ = harrix_rslib::dev::config_update_value(CONFIG_KEY, Value::from(value), &path, false);
}

fn optimize_folder(root: &Path, folder: &Path, max_size: Option<i32>) -> String {
    let mut lines = Vec::new();
    if let Some(max) = max_size {
        lines.push(format!("🔵 Max image size: {max}px"));
    } else {
        lines.push("🔵 Max image size: not limited".into());
    }
    let mut files = Vec::new();
    rglob_md(folder, true, &mut files);
    files.retain(|path| !is_g_md(path));
    files.sort();
    let mut stats = SizeStats::default();
    let mut messages = Vec::new();
    for md_file in files {
        messages.push(optimize_images_in_md_file(
            root, &md_file, None, max_size, &mut stats,
        ));
    }
    let summary = summarize(messages);
    if !summary.is_empty() {
        lines.push(summary);
    }
    if stats.count > 0 {
        lines.push(stats.format_summary());
    }
    lines.join("\n")
}

fn optimize_selected(root: &Path, selected: &[PathBuf], max_size: Option<i32>) -> String {
    let mut images_by_dir: HashMap<PathBuf, Vec<PathBuf>> = HashMap::new();
    for image_path in selected {
        images_by_dir
            .entry(image_path.parent().unwrap_or(Path::new(".")).to_path_buf())
            .or_default()
            .push(image_path.clone());
    }
    let mut lines = Vec::new();
    let mut processed = 0usize;
    let mut stats = SizeStats::default();
    for (parent_dir, images) in images_by_dir {
        match find_markdown_file_one_level_up(&parent_dir) {
            Some(md_file) => {
                lines.push(format!("🔵 Found MD file: {}", md_file.display()));
                lines.push(format!(
                    "🔵 Processing {} images in {}",
                    images.len(),
                    parent_dir.display()
                ));
                lines.push(optimize_selected_in_md(
                    root, &md_file, &images, max_size, &mut stats,
                ));
                processed += 1;
            }
            None => lines.push(format!(
                "❌ No Markdown file found one level up from {}",
                parent_dir.display()
            )),
        }
    }
    if processed > 0 {
        lines.push(format!("✅ Processed {processed} Markdown file(s)"));
    } else {
        lines.push("❌ No Markdown files were processed".into());
    }
    if stats.count > 0 {
        lines.push(stats.format_summary());
    }
    lines.join("\n")
}

fn find_markdown_file_one_level_up(image_dir: &Path) -> Option<PathBuf> {
    let parent = image_dir.parent()?;
    let mut md_files: Vec<PathBuf> = fs::read_dir(parent)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("md"))
        .collect();
    md_files.sort();
    md_files.into_iter().next()
}

fn optimize_selected_in_md(
    root: &Path,
    md_file: &Path,
    selected: &[PathBuf],
    max_size: Option<i32>,
    stats: &mut SizeStats,
) -> String {
    let Ok(document) = fs::read_to_string(md_file) else {
        return format!("❌ Error processing {}: cannot read", md_file.display());
    };
    let names: HashSet<String> = selected
        .iter()
        .filter_map(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .map(str::to_string)
        })
        .collect();
    let updated = transform_markdown_content(
        root,
        &document,
        md_file.parent().unwrap_or(md_file),
        Some(&names),
        max_size,
        stats,
    );
    if document != updated {
        if fs::write(md_file, updated).is_err() {
            return format!("❌ Error processing {}: cannot write", md_file.display());
        }
        return format!(
            "✅ File {} updated with optimized images.",
            md_file.display()
        );
    }
    format!(
        "ℹ️ File {} was not changed (no selected images found).",
        md_file.display()
    )
}

fn optimize_images_in_md_file(
    root: &Path,
    filename: &Path,
    filter_names: Option<&HashSet<String>>,
    max_size: Option<i32>,
    stats: &mut SizeStats,
) -> String {
    let Ok(document) = fs::read_to_string(filename) else {
        return format!("❌ Cannot read {}", filename.display());
    };
    let updated = transform_markdown_content(
        root,
        &document,
        filename.parent().unwrap_or(filename),
        filter_names,
        max_size,
        stats,
    );
    if document != updated {
        if fs::write(filename, updated).is_ok() {
            return format!("✅ File {} applied.", filename.display());
        }
        return format!("❌ Cannot write {}", filename.display());
    }
    UNCHANGED.into()
}

fn transform_markdown_content(
    root: &Path,
    markdown_text: &str,
    md_dir: &Path,
    filter_names: Option<&HashSet<String>>,
    max_size: Option<i32>,
    stats: &mut SizeStats,
) -> String {
    let (yaml_md, content_md) = harrix_rslib::md::split_yaml_content(markdown_text);
    let lines: Vec<String> = content_md.split('\n').map(str::to_string).collect();
    let mut new_lines = Vec::new();
    for (line, is_code) in harrix_rslib::md::identify_code_blocks(&lines) {
        if is_code {
            new_lines.push(line);
            continue;
        }
        new_lines.push(process_markdown_image_line(
            root,
            &line,
            md_dir,
            filter_names,
            max_size,
            stats,
        ));
    }
    format!("{yaml_md}\n\n{}", new_lines.join("\n"))
}

fn process_markdown_image_line(
    root: &Path,
    markdown_line: &str,
    md_dir: &Path,
    filter_names: Option<&HashSet<String>>,
    max_size: Option<i32>,
    stats: &mut SizeStats,
) -> String {
    let Some((prefix, alt, image_path)) = parse_image_line(markdown_line) else {
        return markdown_line.to_string();
    };
    if image_path.starts_with("http") {
        return markdown_line.to_string();
    }
    let image_filename = if Path::new(&image_path).is_absolute() {
        PathBuf::from(&image_path)
    } else {
        md_dir.join(&image_path)
    };
    if !image_filename.exists() {
        return markdown_line.to_string();
    }
    if let Some(names) = filter_names {
        let Some(name) = image_filename.file_name().and_then(|n| n.to_str()) else {
            return markdown_line.to_string();
        };
        if !names.contains(name) {
            return markdown_line.to_string();
        }
    }
    let Some((_, new_rel)) =
        optimize_image_file(root, &image_filename, md_dir, &image_path, max_size, stats)
    else {
        return markdown_line.to_string();
    };
    format!("{prefix}![{alt}]({new_rel})")
}

fn parse_image_line(line: &str) -> Option<(String, String, String)> {
    let trimmed = line.trim_end();
    let mut rest = trimmed;
    let mut prefix = String::new();
    let indent_len = rest.len() - rest.trim_start_matches([' ', '\t']).len();
    prefix.push_str(&rest[..indent_len]);
    rest = &rest[indent_len..];
    if let Some(stripped) = strip_list_marker(rest) {
        prefix.push_str(&rest[..rest.len() - stripped.len()]);
        rest = stripped;
    }
    let rest = rest.strip_prefix("![")?;
    let alt_end = rest.find("](")?;
    let alt = rest[..alt_end].to_string();
    let after = &rest[alt_end + 2..];
    let path_end = after.rfind(')')?;
    if path_end + 1 != after.len() {
        return None;
    }
    Some((prefix, alt, after[..path_end].to_string()))
}

fn strip_list_marker(text: &str) -> Option<&str> {
    let bytes = text.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    if matches!(bytes[0], b'-' | b'*' | b'+') {
        let mut i = 1;
        while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
            i += 1;
        }
        if i > 1 {
            return Some(&text[i..]);
        }
        return None;
    }
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 || i >= bytes.len() || (bytes[i] != b'.' && bytes[i] != b')') {
        return None;
    }
    i += 1;
    let marker_end = i;
    while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
        i += 1;
    }
    if i > marker_end {
        Some(&text[i..])
    } else {
        None
    }
}

fn optimize_image_file(
    root: &Path,
    image_filename: &Path,
    md_dir: &Path,
    image_path: &str,
    max_size: Option<i32>,
    stats: &mut SizeStats,
) -> Option<(PathBuf, String)> {
    let ext = extension(image_filename);
    if !SUPPORTED.contains(&ext.as_str()) {
        return None;
    }
    if is_canvas_numbered_image(image_filename) {
        return None;
    }
    if already_optimized(image_filename, &ext, max_size) {
        return None;
    }
    let before_size = image_filename.metadata().ok()?.len() as i64;
    let temp = std::env::temp_dir().join(format!(
        "hsk-md-img-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let _ = fs::create_dir_all(&temp);
    let temp_image = temp.join(image_filename.file_name()?);
    fs::copy(image_filename, &temp_image).ok()?;
    let output_dir = temp.join("temp");
    let _ = optimize_images_in_folder(
        &temp,
        &output_dir,
        root,
        OptimizeOptions {
            quality: false,
            max_size,
            compare_png_avif: ext == ".png",
            convert_png_to_avif: false,
            clear_output: true,
        },
    );
    let stem = image_filename.file_stem()?.to_string_lossy();
    let optimized = find_optimized_output(&output_dir, &stem)?;
    let new_ext = optimized
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| format!(".{}", value.to_ascii_lowercase()))
        .unwrap_or(ext);
    let (new_image_path, new_rel) = destination_path(image_filename, md_dir, image_path, &new_ext);
    if image_filename.exists() {
        let _ = fs::remove_file(image_filename);
    }
    if let Some(parent) = new_image_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::copy(&optimized, &new_image_path).ok()?;
    if let Ok(meta) = new_image_path.metadata() {
        stats.add(before_size, meta.len() as i64);
    }
    let _ = fs::remove_dir_all(&temp);
    Some((new_image_path, new_rel.replace('\\', "/")))
}

fn destination_path(
    image_filename: &Path,
    md_dir: &Path,
    image_path: &str,
    new_ext: &str,
) -> (PathBuf, String) {
    let stem = image_filename
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "image".into());
    if Path::new(image_path).is_absolute() {
        let path = image_filename.with_extension(new_ext.trim_start_matches('.'));
        return (path.clone(), path.to_string_lossy().into_owned());
    }
    if featured_in_note_root(image_filename, md_dir) {
        let rel = format!("{stem}{new_ext}");
        return (md_dir.join(&rel), rel);
    }
    let rel = format!("img/{stem}{new_ext}");
    (md_dir.join("img").join(format!("{stem}{new_ext}")), rel)
}

fn featured_in_note_root(image_filename: &Path, md_dir: &Path) -> bool {
    let Some(name) = image_filename.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    if !name.starts_with("featured-image") {
        return false;
    }
    image_filename.parent().and_then(|p| p.canonicalize().ok()) == md_dir.canonicalize().ok()
}

fn already_optimized(path: &Path, ext: &str, max_size: Option<i32>) -> bool {
    if let Some(max) = max_size {
        if exceeds_max_size(path, max) {
            return false;
        }
    }
    if ext == ".avif" {
        return true;
    }
    if ext == ".png" {
        return png_is_palette(path);
    }
    false
}

fn exceeds_max_size(path: &Path, max_size: i32) -> bool {
    image::image_dimensions(path)
        .map(|(w, h)| w.max(h) > max_size as u32)
        .unwrap_or(false)
}

fn png_is_palette(path: &Path) -> bool {
    let Ok(file) = fs::File::open(path) else {
        return false;
    };
    let decoder = png::Decoder::new(std::io::BufReader::new(file));
    let Ok(reader) = decoder.read_info() else {
        return false;
    };
    reader.info().color_type == png::ColorType::Indexed
}

fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| format!(".{}", ext.to_ascii_lowercase()))
        .unwrap_or_default()
}

fn summarize(messages: Vec<String>) -> String {
    let applied: Vec<String> = messages
        .iter()
        .filter(|message| *message != UNCHANGED)
        .cloned()
        .collect();
    let unchanged = messages.len() - applied.len();
    let mut lines = applied;
    if unchanged > 0 {
        lines.push(format!("ℹ️ {unchanged} file(s) not changed."));
    }
    lines.join("\n")
}
