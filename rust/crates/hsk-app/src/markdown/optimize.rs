//! Optimize images referenced from Markdown — Python `md_image_optimize` parity.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use gpui_kit::*;
use serde_json::Value;

use crate::images::optimize::{
    is_canvas_numbered_image, optimize_image_file as optimize_file, same_name, temp_folder,
    OptimizeOptions, SizeStats,
};
use crate::path_picker::{self, Filters};

use super::{is_g_md, rglob_md};
use crate::files::{show_bg, start_folder};

const SUPPORTED: [&str; 8] = [
    ".jpg", ".jpeg", ".webp", ".gif", ".mp4", ".png", ".svg", ".avif",
];
const UNCHANGED: &str = "File is not changed.";
const CONFIG_KEY: &str = "optimize_images_folder_max_size";
const DEFAULT_MAX_SIZE: i64 = 1024;
const IMAGE_FILTERS: Filters = &[
    (
        "Image files",
        "*.png;*.jpg;*.jpeg;*.gif;*.webp;*.mp4;*.svg;*.avif",
    ),
    ("All Files", "*.*"),
];

/// Settings and collected results of one run.
struct Run<'a> {
    root: &'a Path,
    max_size: Option<i32>,
    stats: SizeStats,
    /// Images that stay as they are because of an error.
    problems: Vec<String>,
}

impl<'a> Run<'a> {
    fn new(root: &'a Path, max_size: Option<i32>) -> Self {
        Self {
            root,
            max_size,
            stats: SizeStats::default(),
            problems: Vec::new(),
        }
    }

    fn finish(self, mut lines: Vec<String>) -> String {
        lines.extend(self.problems);
        if self.stats.count > 0 {
            lines.push(self.stats.format_summary());
        }
        lines.join("\n")
    }
}

pub fn start_optimize_in_md(cx: &mut App, root: PathBuf, dark: bool) {
    let start = start_folder(&root, "path_articles");
    let prompt = "Select folder with Markdown files";
    path_picker::pick_folder(cx, prompt, start, move |cx, folder| {
        let default = crate::files::load_config(&root)
            .get(CONFIG_KEY)
            .and_then(Value::as_i64)
            .filter(|size| *size > 0)
            .unwrap_or(DEFAULT_MAX_SIZE);
        let title = "Optimize images — size limit";
        crate::size_limit::ask(cx, dark, title, default, move |cx, enabled, value| {
            if value != default {
                save_max_size(&root, value);
            }
            let max_size = enabled.then_some(value as i32);
            show_bg(cx, dark, "Optimize images in MD in …", move || {
                optimize_folder(&root, &folder, max_size)
            });
        });
    });
}

pub fn start_optimize_selected(cx: &mut App, root: PathBuf, dark: bool) {
    let start = start_folder(&root, "path_articles");
    crate::file_drop::open_with_limit(
        cx,
        dark,
        "Select images to optimize",
        start,
        IMAGE_FILTERS,
        DEFAULT_MAX_SIZE,
        move |cx, paths, max_size| {
            show_bg(cx, dark, "Optimize selected images in …", move || {
                optimize_selected(&root, &paths, max_size)
            });
        },
    );
}

fn save_max_size(root: &Path, value: i64) {
    let path = root.join("config").join("config.json");
    let _ = harrix_rslib::dev::config_update_value(CONFIG_KEY, Value::from(value), &path, false);
}

fn optimize_folder(root: &Path, folder: &Path, max_size: Option<i32>) -> String {
    let mut lines = vec![match max_size {
        Some(max) => format!("🔵 Max image size: {max}px"),
        None => "🔵 Max image size: not limited".into(),
    }];
    let mut files = Vec::new();
    rglob_md(folder, false, &mut files);
    files.sort();
    let mut run = Run::new(root, max_size);
    let mut messages = Vec::new();
    for md_file in files {
        if crate::job_cancel::cancelled() {
            break;
        }
        messages.push(match optimize_note(&mut run, &md_file, None) {
            Ok(true) => format!("✅ File {} applied.", md_file.display()),
            Ok(false) => UNCHANGED.into(),
            Err(err) => format!("❌ {}: {err}", md_file.display()),
        });
    }
    let summary = super::summarize_changes(messages, UNCHANGED);
    if !summary.is_empty() {
        lines.push(summary);
    }
    run.finish(lines)
}

fn optimize_selected(root: &Path, selected: &[PathBuf], max_size: Option<i32>) -> String {
    // Folders keep the order in which the images were chosen.
    let mut images_by_dir: Vec<(PathBuf, HashSet<String>)> = Vec::new();
    for image_path in selected {
        let folder = image_path.parent().unwrap_or(Path::new(".")).to_path_buf();
        let name = file_name(image_path);
        match images_by_dir.iter_mut().find(|(dir, _)| *dir == folder) {
            Some((_, names)) => {
                names.insert(name);
            }
            None => images_by_dir.push((folder, HashSet::from([name]))),
        }
    }
    let mut lines = Vec::new();
    let mut processed = 0usize;
    let mut run = Run::new(root, max_size);
    for (parent_dir, names) in images_by_dir {
        let Some(md_file) = find_markdown_file_one_level_up(&parent_dir) else {
            lines.push(format!(
                "❌ No Markdown file found one level up from {}",
                parent_dir.display()
            ));
            continue;
        };
        lines.push(format!("🔵 Found MD file: {}", md_file.display()));
        lines.push(format!(
            "🔵 Processing {} images in {}",
            names.len(),
            parent_dir.display()
        ));
        lines.push(match optimize_note(&mut run, &md_file, Some(&names)) {
            Ok(true) => format!(
                "✅ File {} updated with optimized images.",
                md_file.display()
            ),
            Ok(false) => format!(
                "ℹ️ File {} was not changed (no selected images to optimize).",
                md_file.display()
            ),
            Err(err) => format!("❌ Error processing {}: {err}", md_file.display()),
        });
        processed += 1;
    }
    if processed > 0 {
        lines.push(format!("✅ Processed {processed} Markdown file(s)"));
    } else {
        lines.push("❌ No Markdown files were processed".into());
    }
    run.finish(lines)
}

/// Note of an `img` folder: the one named like its folder, else the first by name.
fn find_markdown_file_one_level_up(image_dir: &Path) -> Option<PathBuf> {
    let parent = image_dir.parent()?;
    let named = parent.join(format!("{}.md", file_name(parent)));
    if named.is_file() {
        return Some(named);
    }
    let mut md_files: Vec<PathBuf> = fs::read_dir(parent)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| extension(path) == ".md" && !is_g_md(path))
        .collect();
    md_files.sort();
    md_files.into_iter().next()
}

/// Optimize images of one note. Returns whether the note text has changed.
fn optimize_note(
    run: &mut Run,
    md_file: &Path,
    filter_names: Option<&HashSet<String>>,
) -> std::io::Result<bool> {
    let (document, crlf) = harrix_rslib::md::read_note(md_file)?;
    let md_dir = md_file.parent().unwrap_or(md_file);
    let updated = transform_markdown_content(run, &document, md_dir, filter_names);
    if updated == document {
        return Ok(false);
    }
    harrix_rslib::md::write_note(md_file, &updated, crlf)?;
    Ok(true)
}

fn transform_markdown_content(
    run: &mut Run,
    markdown_text: &str,
    md_dir: &Path,
    filter_names: Option<&HashSet<String>>,
) -> String {
    let (yaml_md, content_md) = harrix_rslib::md::split_yaml_content(markdown_text);
    let lines: Vec<&str> = content_md.split('\n').collect();
    let mut changed = false;
    let mut new_lines = Vec::with_capacity(lines.len());
    for (line, is_code) in harrix_rslib::md::identify_code_blocks(&lines) {
        let new_line = if is_code || crate::job_cancel::cancelled() {
            None
        } else {
            process_markdown_image_line(run, &line, md_dir, filter_names)
        };
        changed |= new_line.as_ref().is_some_and(|new_line| *new_line != line);
        new_lines.push(new_line.unwrap_or(line));
    }
    // Text around the images stays as it is, also when nothing has changed.
    if !changed {
        return markdown_text.to_string();
    }
    let content_md = new_lines.join("\n");
    if yaml_md.is_empty() {
        return content_md;
    }
    format!("{yaml_md}\n\n{content_md}")
}

/// New text of an image line, or `None` to keep the line.
fn process_markdown_image_line(
    run: &mut Run,
    markdown_line: &str,
    md_dir: &Path,
    filter_names: Option<&HashSet<String>>,
) -> Option<String> {
    let (prefix, alt, image_path) = parse_image_line(markdown_line)?;
    if image_path.starts_with("http") {
        return None;
    }
    let image_filename = if Path::new(&image_path).is_absolute() {
        PathBuf::from(&image_path)
    } else {
        md_dir.join(&image_path)
    };
    if !image_filename.is_file() {
        return None;
    }
    if filter_names.is_some_and(|names| !names.contains(&file_name(&image_filename))) {
        return None;
    }
    let new_rel = optimize_image_file(run, &image_filename, md_dir, &image_path)?;
    Some(format!("{prefix}![{alt}]({new_rel})"))
}

/// Optimize an image of a filled template. Returns its path for the note text.
///
/// `image_path` is absolute or relative to `md_dir`.
pub(crate) fn optimize_for_template(
    root: &Path,
    md_dir: &Path,
    image_path: &str,
    max_size: Option<i32>,
) -> Result<String, String> {
    let image_filename = if Path::new(image_path).is_absolute() {
        PathBuf::from(image_path)
    } else {
        md_dir.join(image_path)
    };
    let mut run = Run::new(root, max_size);
    let new_path = optimize_image_file(&mut run, &image_filename, md_dir, image_path);
    match run.problems.pop() {
        Some(problem) => Err(problem),
        None => Ok(new_path.unwrap_or_else(|| image_path.to_string())),
    }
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

/// Replace an image with its optimized version. Returns the new path for the note.
fn optimize_image_file(
    run: &mut Run,
    source: &Path,
    md_dir: &Path,
    image_path: &str,
) -> Option<String> {
    let ext = extension(source);
    if !SUPPORTED.contains(&ext.as_str())
        || is_canvas_numbered_image(source)
        || already_optimized(source, &ext, run.max_size)
    {
        return None;
    }
    let temp = temp_folder("hsk_md_img");
    let result = replace_with_optimized(run, source, md_dir, image_path, &temp);
    let _ = fs::remove_dir_all(&temp);
    match result {
        Ok(new_rel) => new_rel,
        Err(err) => {
            run.problems
                .push(format!("❌ {} is not optimized: {err}", source.display()));
            None
        }
    }
}

fn replace_with_optimized(
    run: &mut Run,
    source: &Path,
    md_dir: &Path,
    image_path: &str,
    temp: &Path,
) -> Result<Option<String>, String> {
    let before = file_size(source);
    fs::create_dir_all(temp).map_err(|err| err.to_string())?;
    let options = OptimizeOptions {
        max_size: run.max_size,
        ..Default::default()
    };
    let Some((_, optimized)) = optimize_file(source, temp, run.root, options)? else {
        return Ok(None);
    };
    let (target, new_rel) = destination_path(source, md_dir, image_path, &extension(&optimized));
    let same = target.parent() == source.parent() && same_name(&target, source);
    if target.exists() && !same && target.canonicalize().ok() != source.canonicalize().ok() {
        return Err(format!("{} already exists", target.display()));
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    // The original is deleted only after its new version is in place.
    fs::copy(&optimized, &target).map_err(|err| err.to_string())?;
    if source.exists() && target.canonicalize().ok() != source.canonicalize().ok() {
        fs::remove_file(source).map_err(|err| err.to_string())?;
    }
    run.stats.add(before, file_size(&target));
    Ok(Some(new_rel.replace('\\', "/")))
}

fn file_size(path: &Path) -> i64 {
    path.metadata().map(|meta| meta.len() as i64).unwrap_or(0)
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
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
    // AVIF has no quick header reader here, so it is decoded.
    let size = match image::image_dimensions(path) {
        Ok(size) => Some(size),
        Err(_) => fs::read(path)
            .ok()
            .and_then(|bytes| crate::image_decode::decode(&bytes).ok())
            .map(|image| (image.width(), image.height())),
    };
    size.is_some_and(|(w, h)| w.max(h) > max_size as u32)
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

#[cfg(test)]
mod tests {
    use super::*;
    use core::prelude::v1::test;

    fn sandbox(name: &str) -> PathBuf {
        let dir = temp_folder(name);
        fs::create_dir_all(dir.join("img")).unwrap();
        dir
    }

    #[test]
    fn image_line_keeps_list_marker() {
        assert_eq!(
            parse_image_line("  - ![Alt](img/a.svg)  "),
            Some(("  - ".into(), "Alt".into(), "img/a.svg".into()))
        );
        assert_eq!(parse_image_line("Text ![Alt](img/a.svg)"), None);
    }

    #[test]
    fn note_without_images_is_not_touched() {
        let dir = sandbox("hsk_md_same");
        let note = dir.join("a.md");
        fs::write(&note, "# A\r\n\r\nText\r\n").unwrap();
        let mut run = Run::new(&dir, None);
        assert!(!optimize_note(&mut run, &note, None).unwrap());
        let text = fs::read_to_string(&note).unwrap();
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(text, "# A\r\n\r\nText\r\n");
    }

    #[test]
    fn broken_image_stays_in_place() {
        let dir = sandbox("hsk_md_broken");
        let note = dir.join("a.md");
        fs::write(&note, "# A\n\n![A](img/a.png)\n").unwrap();
        fs::write(dir.join("img/a.png"), "not an image").unwrap();
        let mut run = Run::new(&dir, None);
        assert!(!optimize_note(&mut run, &note, None).unwrap());
        let kept = dir.join("img/a.png").is_file();
        let _ = fs::remove_dir_all(&dir);
        assert!(kept);
        assert_eq!(run.problems.len(), 1);
    }
}
