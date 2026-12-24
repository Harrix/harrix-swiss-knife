//! Template fields for New Markdown — Python `TemplateParser` parity.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use regex::Regex;
use serde_json::Value;

/// One placeholder field from a Markdown template.
#[derive(Clone, Debug)]
pub struct TemplateField {
    pub name: String,
    pub field_type: String,
    pub default_value: Option<String>,
    pub options: Vec<String>,
    pub field_link: Option<String>,
    pub image_max_size: Option<u32>,
    pub date_from_images: bool,
    pub date_from_images_overwrite: bool,
    pub append_to_note_name: bool,
}

/// Parse `{{Name:type}}` placeholders, keeping the first occurrence of each name.
pub fn parse_template(template: &str) -> Vec<TemplateField> {
    let pattern = Regex::new(r"\{\{([^:{}]+):([^:{}@]+)(?:@([^:{}]+))?(?::([^{}]+))?\}\}")
        .expect("template placeholder");
    let mut fields = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for caps in pattern.captures_iter(template) {
        let name = caps.get(1).map(|m| m.as_str().trim()).unwrap_or("");
        if name.is_empty() || !seen.insert(name.to_string()) {
            continue;
        }
        let mut field_type = caps
            .get(2)
            .map(|m| m.as_str().trim().to_ascii_lowercase())
            .unwrap_or_else(|| "line".into());
        let mut image_max_size = None;
        if let Some((base, size)) = field_type.clone().split_once('#') {
            if base == "image" || base == "images" {
                image_max_size = size.trim().parse().ok();
                field_type = base.to_string();
            }
        }
        let field_link = caps.get(3).map(|m| m.as_str().trim().to_string());
        let (date_from_images, date_from_images_overwrite) = if field_type == "date" {
            parse_date_field_link(field_link.as_deref())
        } else {
            (false, false)
        };
        let append_to_note_name = field_link
            .as_deref()
            .is_some_and(|link| link.eq_ignore_ascii_case("append_to_note_name"));
        let default_value = caps.get(4).map(|m| m.as_str().trim().to_string());
        fields.push(TemplateField {
            name: name.to_string(),
            field_type,
            default_value,
            options: Vec::new(),
            field_link,
            image_max_size,
            date_from_images,
            date_from_images_overwrite,
            append_to_note_name,
        });
    }
    fields
}

/// Fill a template and drop lines whose placeholders are all empty.
pub fn fill_template(template: &str, values: &HashMap<String, String>) -> String {
    let pattern = Regex::new(r"\{\{([^:{}]+):([^:{}@]+)(?:@([^:{}]+))?(?::([^{}]+))?\}\}")
        .expect("template placeholder");
    let mut lines = Vec::new();
    for line in template.lines() {
        let matches: Vec<_> = pattern.captures_iter(line).collect();
        if !matches.is_empty()
            && !matches.iter().any(|caps| {
                let name = caps.get(1).map(|m| m.as_str().trim()).unwrap_or("");
                let field_type = caps
                    .get(2)
                    .map(|m| m.as_str().trim().to_ascii_lowercase())
                    .unwrap_or_default();
                let value = values.get(name).map(String::as_str).unwrap_or("");
                field_type == "bool" || !value.trim().is_empty()
            })
        {
            continue;
        }
        let filled = pattern.replace_all(line, |caps: &regex::Captures| {
            let name = caps.get(1).map(|m| m.as_str().trim()).unwrap_or("");
            let field_type = caps
                .get(2)
                .map(|m| m.as_str().trim().to_ascii_lowercase())
                .unwrap_or_default();
            let value = values.get(name).cloned().unwrap_or_default();
            if field_type.starts_with("images") {
                expand_images_value(
                    &value,
                    values.get("Title").map(String::as_str).unwrap_or(""),
                )
            } else {
                value
            }
        });
        lines.push(filled.into_owned());
    }
    lines.join("\n")
}

/// Default value shown in the form.
pub fn default_field_value(field: &TemplateField) -> String {
    if let Some(default) = &field.default_value {
        return default.clone();
    }
    if field.field_type == "date" {
        return crate::soft_calendar::CivilDate::today().format();
    }
    if field.field_type == "bool" {
        return "False".into();
    }
    String::new()
}

/// Load `@subfolders` options from `path_target`.
pub fn apply_subfolder_options(fields: &mut [TemplateField], path_target: &Path) {
    let mut folders = Vec::new();
    if let Ok(entries) = std::fs::read_dir(path_target) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    if !name.starts_with('.') {
                        folders.push(name.to_string());
                    }
                }
            }
        }
    }
    folders.sort_by_key(|name| name.to_lowercase());
    for field in fields {
        if field.field_link.as_deref() == Some("subfolders")
            && (field.field_type == "line" || field.field_type == "combobox")
        {
            field.field_type = "combobox".into();
            field.options = folders.clone();
        }
    }
}

/// Commit subject from `commit_message_template` and filled fields.
pub fn commit_message(template: &str, values: &HashMap<String, String>) -> String {
    let pattern = Regex::new(r"\{([^}]+)\}").expect("commit placeholder");
    pattern
        .replace_all(template, |caps: &regex::Captures| {
            let key = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            values.get(key).cloned().unwrap_or_default()
        })
        .into_owned()
}

/// Save a filled template and return the written Markdown path.
pub fn save_filled_template(
    project_root: &Path,
    title: &str,
    template_config: &Value,
    fields: &[TemplateField],
    values: &HashMap<String, String>,
    template: &str,
) -> Result<PathBuf> {
    let beginning = beginning_of_md(project_root);
    let path_target = template_config
        .get("path_target")
        .and_then(Value::as_str)
        .map(|text| PathBuf::from(text.trim_end_matches(['/', '\\'])))
        .with_context(|| format!("{title} has no path_target"))?;
    let layout = template_config
        .get("path_layout")
        .and_then(Value::as_str)
        .unwrap_or("");
    if layout == "city_note" {
        return save_city_note(
            &path_target,
            fields,
            values,
            template,
            &beginning,
            template_config,
        );
    }
    let year = crate::soft_calendar::CivilDate::today().year.to_string();
    let target = if path_target.extension().and_then(|ext| ext.to_str()) == Some("md") {
        path_target
    } else {
        path_target.join(&year).join(format!("{year}.md"))
    };
    let dest = target
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let prepared = materialize_images(fields, values, &dest, template_config)?;
    let filled = fill_template(template, &prepared);
    let body = format!("{}\n{filled}", beginning.trim_end());
    insert_block(&target, &body, template_config, &year, &beginning)?;
    Ok(target)
}

fn save_city_note(
    path_target: &Path,
    fields: &[TemplateField],
    values: &HashMap<String, String>,
    template: &str,
    beginning: &str,
    template_config: &Value,
) -> Result<PathBuf> {
    let city_field = fields
        .iter()
        .find(|field| field.field_link.as_deref() == Some("subfolders"))
        .map(|field| field.name.as_str())
        .unwrap_or("City");
    let name_field = fields
        .iter()
        .find(|field| field.field_link.as_deref() == Some("note_name"))
        .map(|field| field.name.as_str())
        .unwrap_or("Title");
    let city = sanitize(values.get(city_field).map(String::as_str).unwrap_or(""));
    let stem = sanitize(values.get(name_field).map(String::as_str).unwrap_or(""));
    if city.is_empty() {
        anyhow::bail!("Field '{city_field}' is required");
    }
    if stem.is_empty() {
        anyhow::bail!("Field '{name_field}' is required");
    }
    let city_dir = path_target.join(&city);
    let with_images = template_config
        .get("note_with_images")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let note_dir = city_dir.join(&stem);
    let note = note_dir.join(format!("{stem}.md"));
    if note.exists() {
        anyhow::bail!("Entry already exists: {}", note.display());
    }
    let prepared = materialize_images(fields, values, &note_dir, template_config)?;
    let filled = fill_template(template, &prepared);
    let body = format!("{}\n{filled}", beginning.trim_end());
    Ok(harrix_rslib::md::add_note(&city_dir, &stem, &body, with_images).1)
}

fn insert_block(
    target: &Path,
    block: &str,
    template_config: &Value,
    year: &str,
    beginning: &str,
) -> Result<()> {
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let insert_start = template_config
        .get("insert_position")
        .and_then(Value::as_str)
        == Some("start");
    let existing = if target.is_file() {
        std::fs::read_to_string(target)?
    } else if beginning.trim().is_empty() {
        format!("# {year}\n")
    } else {
        format!("{}\n\n# {year}\n", beginning.trim_end())
    };
    let heading = format!("# {year}");
    let year_heading = format!("## {year}");
    let updated = if insert_start {
        if let Some(index) = existing.find(&year_heading) {
            let at = index + year_heading.len();
            format!(
                "{}\n\n{}\n\n{}",
                existing[..at].trim_end(),
                block.trim(),
                existing[at..].trim_start()
            )
        } else if let Some(index) = existing.find(&heading) {
            let at = index + heading.len();
            format!(
                "{}\n\n{}\n\n{}",
                existing[..at].trim_end(),
                block.trim(),
                existing[at..].trim_start()
            )
        } else {
            format!("{}\n\n{}\n", existing.trim_end(), block.trim())
        }
    } else {
        format!("{}\n\n{}\n", existing.trim_end(), block.trim())
    };
    std::fs::write(target, updated).with_context(|| format!("write {}", target.display()))
}

fn sanitize(text: &str) -> String {
    text.trim()
        .chars()
        .map(|ch| match ch {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '-',
            _ => ch,
        })
        .collect::<String>()
        .trim_matches([' ', '.'])
        .to_string()
}

fn beginning_of_md(project_root: &Path) -> String {
    crate::markdown_choice::beginning_of_md(project_root)
}

fn expand_images_value(value: &str, title: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.contains("![") {
        return trimmed.to_string();
    }
    let alt = title.trim();
    split_paths(trimmed)
        .into_iter()
        .map(|path| format!("![{alt}]({path})"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn split_paths(value: &str) -> Vec<String> {
    value
        .split([',', '\n'])
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

/// ISO dates found in image file names, oldest first.
pub fn dates_from_paths(paths: &[String]) -> Vec<String> {
    let iso = Regex::new(r"(\d{4}-\d{2}-\d{2})").expect("iso date");
    let dotted = Regex::new(r"(\d{4})\.(\d{2})\.(\d{2})").expect("dotted date");
    let compact = Regex::new(r"(?:^|[^\d])(\d{4})(\d{2})(\d{2})(?:[^\d]|$)").expect("compact date");
    let mut dates = Vec::new();
    for path in paths {
        let name = Path::new(path)
            .file_name()
            .and_then(|item| item.to_str())
            .unwrap_or(path);
        let found = iso
            .captures(name)
            .and_then(|caps| caps.get(1).map(|m| m.as_str().to_string()))
            .or_else(|| {
                dotted.captures(name).map(|caps| {
                    format!(
                        "{}-{}-{}",
                        caps.get(1).map(|m| m.as_str()).unwrap_or(""),
                        caps.get(2).map(|m| m.as_str()).unwrap_or(""),
                        caps.get(3).map(|m| m.as_str()).unwrap_or("")
                    )
                })
            })
            .or_else(|| {
                compact.captures(name).map(|caps| {
                    format!(
                        "{}-{}-{}",
                        caps.get(1).map(|m| m.as_str()).unwrap_or(""),
                        caps.get(2).map(|m| m.as_str()).unwrap_or(""),
                        caps.get(3).map(|m| m.as_str()).unwrap_or("")
                    )
                })
            });
        if let Some(date) = found {
            if crate::soft_calendar::CivilDate::parse(&date).is_some() && !dates.contains(&date) {
                dates.push(date);
            }
        }
    }
    dates.sort();
    dates
}

/// Copy template images into `dest_dir/img` and rewrite field values to relative paths.
pub fn materialize_images(
    fields: &[TemplateField],
    values: &HashMap<String, String>,
    dest_dir: &Path,
    template_config: &Value,
) -> Result<HashMap<String, String>> {
    let mut prepared = values.clone();
    let config_max = template_config
        .get("image_max_size")
        .and_then(Value::as_u64)
        .map(|size| size as u32);
    let config_optimize = template_config
        .get("image_optimize")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    for field in fields {
        if field.field_type != "image" && field.field_type != "images" {
            continue;
        }
        let raw = values.get(&field.name).cloned().unwrap_or_default();
        if raw.trim().is_empty() {
            continue;
        }
        let max_size = field.image_max_size.or(config_max);
        let resize = max_size.is_some() || config_optimize || field.image_max_size.is_some();
        let mut rewritten = Vec::new();
        for path in split_paths(&raw) {
            rewritten.push(materialize_one_image(
                &path,
                dest_dir,
                if resize {
                    max_size.or(Some(1024))
                } else {
                    None
                },
            )?);
        }
        prepared.insert(field.name.clone(), rewritten.join(","));
    }
    Ok(prepared)
}

fn materialize_one_image(path: &str, dest_dir: &Path, max_size: Option<u32>) -> Result<String> {
    let source = PathBuf::from(path);
    let already = dest_dir.join(path.replace('\\', "/"));
    if !source.is_file() && already.is_file() {
        return Ok(path.replace('\\', "/"));
    }
    if !source.is_file() {
        return Ok(path.replace('\\', "/"));
    }
    if source.starts_with(dest_dir) {
        let relative = source
            .strip_prefix(dest_dir)
            .unwrap_or(&source)
            .to_string_lossy()
            .replace('\\', "/");
        return Ok(relative);
    }
    let img_dir = dest_dir.join("img");
    std::fs::create_dir_all(&img_dir)?;
    let stem = source
        .file_stem()
        .and_then(|item| item.to_str())
        .unwrap_or("image");
    let ext = source
        .extension()
        .and_then(|item| item.to_str())
        .unwrap_or("jpg");
    let mut dest = img_dir.join(format!("{stem}.{ext}"));
    let mut index = 2;
    while dest.exists() {
        dest = img_dir.join(format!("{stem}_{index:02}.{ext}"));
        index += 1;
    }
    if let Some(max_size) = max_size {
        if matches!(
            ext.to_ascii_lowercase().as_str(),
            "png" | "jpg" | "jpeg" | "webp"
        ) {
            if let Ok(opened) = image::open(&source) {
                let (width, height) = (opened.width(), opened.height());
                if width.max(height) > max_size {
                    let resized =
                        opened.resize(max_size, max_size, image::imageops::FilterType::Lanczos3);
                    resized.save(&dest)?;
                    return Ok(format!(
                        "img/{}",
                        dest.file_name()
                            .and_then(|item| item.to_str())
                            .unwrap_or("image")
                    ));
                }
            }
        }
    }
    std::fs::copy(&source, &dest)?;
    Ok(format!(
        "img/{}",
        dest.file_name()
            .and_then(|item| item.to_str())
            .unwrap_or("image")
    ))
}

/// One filled template block inside a Markdown file.
#[derive(Clone, Debug)]
pub struct TemplateEntry {
    pub display_title: String,
    pub block_text: String,
    pub start: usize,
    pub end: usize,
}

/// Split Markdown content into template-shaped entry blocks.
pub fn split_entries(content: &str, template_content: &str) -> Vec<TemplateEntry> {
    let first_line = template_content.split('\n').next().unwrap_or("");
    let level = if first_line.starts_with("### ") {
        3
    } else if first_line.starts_with("## ") {
        2
    } else {
        return Vec::new();
    };
    let heading_re = Regex::new(r"(?m)^(#{2,3})\s+").expect("entry heading");
    let matches: Vec<_> = heading_re.find_iter(content).collect();
    let mut entries = Vec::new();
    for (index, found) in matches.iter().enumerate() {
        let heading_level = found.as_str().trim_end().len();
        if heading_level != level {
            continue;
        }
        let start = found.start();
        let mut end = content.len();
        for next in matches.iter().skip(index + 1) {
            if next.as_str().trim_end().len() <= level {
                end = next.start();
                break;
            }
        }
        let block_text = content[start..end].trim_end().to_string();
        let heading_line = content[start..]
            .split('\n')
            .next()
            .unwrap_or("")
            .trim_start_matches('#')
            .trim()
            .to_string();
        entries.push(TemplateEntry {
            display_title: heading_line,
            block_text,
            start,
            end,
        });
    }
    entries
}

/// Parse a filled Markdown block back into field values.
pub fn parse_block(
    template_content: &str,
    block_text: &str,
    fields: &[TemplateField],
) -> Option<HashMap<String, String>> {
    let pattern = build_block_regex(template_content, fields)?;
    let caps = pattern.captures(block_text.trim())?;
    let mut result = HashMap::new();
    for field in fields {
        let raw = caps
            .name(&sanitize_group_name(&field.name))
            .map(|m| m.as_str())
            .unwrap_or("");
        let value = if field.field_type == "images" {
            Regex::new(r"!\[[^\]]*\]\(([^)]+)\)")
                .ok()
                .map(|re| {
                    re.captures_iter(raw)
                        .filter_map(|item| item.get(1).map(|m| m.as_str().trim().to_string()))
                        .filter(|path| !path.is_empty())
                        .collect::<Vec<_>>()
                        .join(",")
                })
                .unwrap_or_default()
        } else if field.field_type == "multiline" {
            parse_multiline_value(raw)
        } else if field.field_type == "files" {
            raw.split(',')
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .collect::<Vec<_>>()
                .join(",")
        } else {
            raw.trim().to_string()
        };
        result.insert(field.name.clone(), value);
    }
    Some(result)
}

fn template_lines(template_content: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = template_content.split('\n').collect();
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
    lines
}

fn sanitize_group_name(name: &str) -> String {
    let mut group: String = name
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    if group.is_empty()
        || !group
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_alphabetic())
    {
        group = format!("f_{group}");
    }
    group
}

fn next_template_literal<'a>(lines: &[&'a str], line_index: usize, remainder: &'a str) -> String {
    if !remainder.trim().is_empty() {
        return remainder.to_string();
    }
    let mut following = &lines[line_index + 1..];
    while following.first().is_some_and(|line| line.trim().is_empty()) {
        following = &following[1..];
    }
    following
        .first()
        .map(|line| format!("\n{line}"))
        .unwrap_or_default()
}

fn capture_pattern(field_type: &str, group_name: &str, next_literal: &str) -> String {
    match field_type {
        "images" => format!(r"(?P<{group_name}>(?:!\[[^\]]*\]\([^)]+\)\s*\n?)*)"),
        "image" => format!(r"(?P<{group_name}>[^)]+)"),
        "float" | "int" => format!(r"(?P<{group_name}>[\d.,]+)"),
        "date" => format!(r"(?P<{group_name}>\d{{4}}-\d{{2}}-\d{{2}})"),
        "bool" => format!(r"(?P<{group_name}>(?:true|false|True|False))"),
        "multiline" if next_literal.trim().is_empty() => {
            format!(r"(?P<{group_name}>[\s\S]*)")
        }
        "multiline" => format!(
            r"(?P<{group_name}>[\s\S]*?)(?={})",
            regex::escape(next_literal)
        ),
        "coordinates" => {
            format!(r"(?P<{group_name}>[+-]?\d+(?:\.\d+)?,\s*[+-]?\d+(?:\.\d+)?)")
        }
        "line" | "url" if next_literal.trim_start().starts_with('>') => {
            format!(r"(?P<{group_name}>[^>\n]+)")
        }
        _ => format!(r"(?P<{group_name}>[^\n]+)"),
    }
}

fn build_block_regex(template_content: &str, fields: &[TemplateField]) -> Option<Regex> {
    let placeholder = Regex::new(r"\{\{([^:{}]+):([^:{}@]+)(?:@([^:{}]+))?(?::([^{}]+))?\}\}")
        .expect("template placeholder");
    let field_types: HashMap<_, _> = fields
        .iter()
        .map(|field| (field.name.as_str(), field.field_type.as_str()))
        .collect();
    let lines = template_lines(template_content);
    let mut line_parts = Vec::new();
    let mut name_to_group = HashMap::new();
    for (line_index, line) in lines.iter().enumerate() {
        let matches: Vec<_> = placeholder.captures_iter(line).collect();
        let segment = if matches.is_empty() {
            regex::escape(line)
        } else {
            let mut parts = Vec::new();
            let mut last_end = 0;
            for caps in &matches {
                let found = caps.get(0)?;
                parts.push(regex::escape(&line[last_end..found.start()]));
                let name = caps.get(1).map(|m| m.as_str().trim()).unwrap_or("");
                let field_type = field_types
                    .get(name)
                    .copied()
                    .unwrap_or_else(|| caps.get(2).map(|m| m.as_str().trim()).unwrap_or("line"));
                if let Some(group) = name_to_group.get(name) {
                    parts.push(format!("(?P={group})"));
                } else {
                    let group = sanitize_group_name(name);
                    name_to_group.insert(name.to_string(), group.clone());
                    let next = next_template_literal(&lines, line_index, &line[found.end()..]);
                    parts.push(capture_pattern(field_type, &group, &next));
                }
                last_end = found.end();
            }
            parts.push(regex::escape(&line[last_end..]));
            let line_pattern = parts.concat();
            format!("(?:{line_pattern})?")
        };
        if line_index == 0 {
            line_parts.push(segment);
        } else if !matches.is_empty() {
            line_parts.push(format!("(?:\n{segment})?"));
        } else {
            line_parts.push(format!("\n{segment}"));
        }
    }
    if name_to_group.is_empty() {
        return None;
    }
    Regex::new(&format!("(?s)^{}\\s*$", line_parts.concat())).ok()
}

fn parse_multiline_value(raw: &str) -> String {
    let raw = raw.trim();
    if raw.is_empty() {
        return String::new();
    }
    let parts: Vec<&str> = raw.split("\n\n").collect();
    let mut lines = vec![parts[0].trim().to_string()];
    for part in parts.iter().skip(1) {
        for line in part.split('\n') {
            let mut stripped = line.trim().to_string();
            if stripped.starts_with("  ") {
                stripped = stripped[2..].trim().to_string();
            }
            if !stripped.is_empty() {
                lines.push(stripped);
            }
        }
    }
    lines.join("\n")
}

/// Parse a BotHub JSON object of field values and ignore `Review`.
pub fn parse_ai_fields(text: &str) -> Result<HashMap<String, String>> {
    let cleaned = strip_fences(text);
    let value: Value = serde_json::from_str(&cleaned).context("Invalid JSON from AI")?;
    let object = value
        .as_object()
        .context("AI response must be a JSON object")?;
    let mut out = HashMap::new();
    for (key, value) in object {
        if key == "Review" {
            continue;
        }
        let text = match value {
            Value::String(text) => text.clone(),
            Value::Null => continue,
            other => other.to_string(),
        };
        out.insert(key.clone(), text);
    }
    Ok(out)
}

fn parse_date_field_link(raw_link: Option<&str>) -> (bool, bool) {
    let Some(raw) = raw_link.map(str::trim).filter(|link| !link.is_empty()) else {
        return (false, false);
    };
    let overwrite = raw.ends_with('!');
    let images_field = raw.trim_end_matches('!').trim();
    (!images_field.is_empty(), overwrite)
}

/// Short `street, house` label from a full address and optional city.
pub fn shorten_address_for_title(address: &str, city: &str) -> String {
    let raw = address.trim();
    if raw.is_empty() {
        return String::new();
    }
    let parts: Vec<&str> = raw
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    let filtered: Vec<&str> = parts
        .into_iter()
        .filter(|part| !is_postal_code(part) && !is_country_part(part) && !is_city_part(part, city))
        .collect();
    if filtered.is_empty() {
        return raw.to_string();
    }
    let mut street = String::new();
    let mut house = String::new();
    if filtered.len() == 1 {
        let (next_street, next_house) = split_single_address_part(filtered[0]);
        street = next_street;
        house = next_house;
    } else {
        for part in filtered {
            if house.is_empty() && is_house_number(part) {
                house = normalize_house_number(part);
            } else if street.is_empty() {
                street = strip_street_type(part);
            }
        }
    }
    street = street
        .trim_matches(|ch| matches!(ch, ' ' | ',' | '.'))
        .to_string();
    house = house.trim().to_string();
    if !street.is_empty() && !house.is_empty() {
        format!("{street}, {house}")
    } else if !street.is_empty() {
        street
    } else if !house.is_empty() {
        house
    } else {
        raw.to_string()
    }
}

/// Append `— street, house` to a title, replacing a previous suffix.
pub fn append_address_suffix_to_title(title: &str, short_address: &str) -> String {
    let cleaned_title = title.trim();
    let cleaned_address = short_address.trim();
    if cleaned_title.is_empty() || cleaned_address.is_empty() {
        return cleaned_title.to_string();
    }
    let separator = " — ";
    let suffix = format!("{separator}{cleaned_address}");
    if cleaned_title.ends_with(&suffix) {
        return cleaned_title.to_string();
    }
    if let Some((base, _)) = cleaned_title.rsplit_once(separator) {
        return format!("{}{separator}{cleaned_address}", base.trim_end());
    }
    format!("{cleaned_title}{separator}{cleaned_address}")
}

/// Parse `lat, lon` text.
pub fn parse_coordinates_text(text: &str) -> Option<(f64, f64)> {
    let pattern = Regex::new(r"^\s*(-?\d+(?:\.\d+)?)\s*[,;\s]\s*(-?\d+(?:\.\d+)?)\s*$").ok()?;
    let caps = pattern.captures(text)?;
    let lat = caps.get(1)?.as_str().parse().ok()?;
    let lon = caps.get(2)?.as_str().parse().ok()?;
    valid_coordinate_pair(lat, lon).then_some((lat, lon))
}

/// Parse latitude and longitude from a map URL or `lat, lon` text.
pub fn parse_coordinates_from_map_url(url: &str) -> Option<(f64, f64)> {
    if let Some(pair) = parse_coordinates_text(url) {
        return Some(pair);
    }
    let text = percent_decode(url.trim());
    if text.is_empty() {
        return None;
    }
    let parsers: [(&str, bool); 6] = [
        (r"!3d(-?\d+(?:\.\d+)?)!4d(-?\d+(?:\.\d+)?)", false),
        (r"@(-?\d+(?:\.\d+)?),(-?\d+(?:\.\d+)?)", false),
        (r"[?&]q=(-?\d+(?:\.\d+)?)[,+](-?\d+(?:\.\d+)?)", false),
        (
            r"[?&](?:ll|pt)=(-?\d+(?:\.\d+)?)[,%2C](-?\d+(?:\.\d+)?)",
            true,
        ),
        (r"[?&]m=(-?\d+(?:\.\d+)?)[,%2C](-?\d+(?:\.\d+)?)", true),
        (r"#map=\d+/(-?\d+(?:\.\d+)?)/(-?\d+(?:\.\d+)?)", false),
    ];
    for (pattern, lon_lat) in parsers {
        let Ok(regex) = Regex::new(pattern) else {
            continue;
        };
        let Some(caps) = regex.captures(&text) else {
            continue;
        };
        let first: f64 = caps.get(1)?.as_str().parse().ok()?;
        let second: f64 = caps.get(2)?.as_str().parse().ok()?;
        let (lat, lon) = if lon_lat {
            (second, first)
        } else {
            (first, second)
        };
        if valid_coordinate_pair(lat, lon) {
            return Some((lat, lon));
        }
    }
    parse_named_pair(&text, "mlat", "mlon").or_else(|| parse_named_pair(&text, "lat", "lon"))
}

/// Human-readable `lat, lon`.
pub fn format_coordinates(lat: f64, lon: f64) -> String {
    format!("{}, {}", trim_coord(lat), trim_coord(lon))
}

pub fn google_maps_url(lat: f64, lon: f64) -> String {
    format!("https://www.google.com/maps?q={lat},{lon}")
}

pub fn openstreetmap_url(lat: f64, lon: f64) -> String {
    format!("https://www.openstreetmap.org/?mlat={lat}&mlon={lon}#map=17/{lat}/{lon}")
}

pub fn yandex_maps_url(lat: f64, lon: f64) -> String {
    format!("https://yandex.ru/maps/?ll={lon}%2C{lat}&pt={lon},{lat}&z=17")
}

fn parse_named_pair(text: &str, lat_key: &str, lon_key: &str) -> Option<(f64, f64)> {
    let lat = query_number(text, lat_key)?;
    let lon = query_number(text, lon_key)?;
    valid_coordinate_pair(lat, lon).then_some((lat, lon))
}

fn query_number(text: &str, key: &str) -> Option<f64> {
    let pattern = format!(r"[?&]{key}=(-?\d+(?:\.\d+)?)");
    let regex = Regex::new(&pattern).ok()?;
    regex.captures(text)?.get(1)?.as_str().parse().ok()
}

fn valid_coordinate_pair(lat: f64, lon: f64) -> bool {
    (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon)
}

fn trim_coord(value: f64) -> String {
    let text = format!("{value:.6}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let (Some(high), Some(low)) =
                (from_hex(bytes[index + 1]), from_hex(bytes[index + 2]))
            {
                out.push((high << 4) | low);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn from_hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn is_postal_code(part: &str) -> bool {
    let trimmed = part.trim();
    (trimmed.len() == 5 || trimmed.len() == 6) && trimmed.chars().all(|ch| ch.is_ascii_digit())
}

fn is_country_part(part: &str) -> bool {
    matches!(
        part.trim().trim_end_matches('.').to_lowercase().as_str(),
        "belarus" | "rf" | "russia" | "беларусь" | "россия" | "рф"
    )
}

fn is_city_part(part: &str, city: &str) -> bool {
    if city.trim().is_empty() {
        return false;
    }
    let cleaned = part
        .trim()
        .trim_start_matches(|ch: char| ch == 'г' || ch == '.' || ch.is_whitespace())
        .trim_start_matches("город")
        .trim();
    cleaned.eq_ignore_ascii_case(city.trim())
        || cleaned.to_lowercase() == city.trim().to_lowercase()
}

fn is_house_number(part: &str) -> bool {
    house_number_re()
        .map(|regex| regex.is_match(&normalize_house_prefix(part)))
        .unwrap_or(false)
}

fn normalize_house_number(part: &str) -> String {
    normalize_house_prefix(part)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn normalize_house_prefix(part: &str) -> String {
    let trimmed = part.trim();
    let lower = trimmed.to_lowercase();
    for prefix in ["д.", "д ", "дом "] {
        if lower.starts_with(prefix) {
            return trimmed[prefix.len()..].trim().to_string();
        }
    }
    if lower == "д" {
        return String::new();
    }
    trimmed.to_string()
}

fn split_single_address_part(part: &str) -> (String, String) {
    let Ok(regex) = Regex::new(
        r"(?i)^(?P<street>.+?)\s+(?:(?:д\.?|дом)\s+)?(?P<house>\d+[а-яёa-z]?(?:[ксkc/]\d+[а-яёa-z]?)*)(?:\s+литера\s+[а-яёa-z])?$",
    ) else {
        return (strip_street_type(part), String::new());
    };
    if let Some(caps) = regex.captures(part.trim()) {
        let street = caps
            .name("street")
            .map(|m| strip_street_type(m.as_str()))
            .unwrap_or_default();
        let house = caps
            .name("house")
            .map(|m| m.as_str().to_string())
            .unwrap_or_default();
        return (street, house);
    }
    (strip_street_type(part), String::new())
}

fn strip_street_type(street: &str) -> String {
    const TOKENS: &[&str] = &[
        "ave",
        "avenue",
        "blvd",
        "boulevard",
        "dr",
        "drive",
        "lane",
        "rd",
        "road",
        "sq",
        "square",
        "st",
        "street",
        "аллея",
        "б-р",
        "бульвар",
        "линия",
        "наб",
        "набережная",
        "пер",
        "переулок",
        "пл",
        "площадь",
        "пр-кт",
        "пр-т",
        "проезд",
        "просп",
        "проспект",
        "тупик",
        "ул",
        "улица",
        "ш",
        "шоссе",
    ];
    let kept: Vec<&str> = street
        .split_whitespace()
        .filter(|token| {
            let cleaned = token.trim_end_matches('.').to_lowercase();
            !TOKENS.iter().any(|item| *item == cleaned)
        })
        .collect();
    let result = kept.join(" ");
    let result = result.trim_matches(|ch| matches!(ch, ' ' | ',' | '.'));
    if result.is_empty() {
        street.trim().to_string()
    } else {
        result.to_string()
    }
}

fn house_number_re() -> Option<Regex> {
    Regex::new(r"(?i)^\d+[а-яёa-z]?(?:[ксkc/]\d+[а-яёa-z]?)*(?:\s+литера\s+[а-яёa-z])?$").ok()
}

fn strip_fences(text: &str) -> String {
    let trimmed = text.trim();
    let Some(rest) = trimmed.strip_prefix("```") else {
        return trimmed.to_string();
    };
    let rest = rest.split_once('\n').map(|(_, body)| body).unwrap_or(rest);
    rest.strip_suffix("```").unwrap_or(rest).trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::{
        dates_from_paths, fill_template, format_coordinates, parse_ai_fields, parse_block,
        parse_coordinates_from_map_url, parse_template, shorten_address_for_title, split_entries,
    };
    use std::collections::HashMap;

    #[test]
    fn coffee_template_keeps_filled_lines() {
        let template = "# {{Title:line@note_name}}: {{Score:float:5}}\n\n- **City:** {{City:line@subfolders}}\n- **Web:** <{{Web:url}}>\n";
        let fields = parse_template(template);
        assert_eq!(fields[0].name, "Title");
        assert_eq!(fields[1].default_value.as_deref(), Some("5"));
        assert_eq!(fields[2].field_link.as_deref(), Some("subfolders"));
        let mut values = HashMap::new();
        values.insert("Title".into(), "Surf".into());
        values.insert("Score".into(), "5".into());
        values.insert("City".into(), "Moscow".into());
        let filled = fill_template(template, &values);
        assert!(filled.contains("Surf: 5"));
        assert!(filled.contains("Moscow"));
        assert!(!filled.contains("Web"));
    }

    #[test]
    fn ai_json_ignores_review_and_fences() {
        let parsed =
            parse_ai_fields("```json\n{\"Title\":\"Cafe\",\"Review\":\"no\"}\n```").unwrap();
        assert_eq!(parsed.get("Title").map(String::as_str), Some("Cafe"));
        assert!(!parsed.contains_key("Review"));
    }

    #[test]
    fn filled_block_round_trips_through_parse() {
        let template = "## {{Title:line}}\n\n- **City:** {{City:line}}\n- **Web:** <{{Web:url}}>\n";
        let fields = parse_template(template);
        let mut values = HashMap::new();
        values.insert("Title".into(), "Surf".into());
        values.insert("City".into(), "Moscow".into());
        let filled = fill_template(template, &values);
        let parsed = parse_block(template, &filled, &fields).expect("parsed block");
        assert_eq!(parsed.get("Title").map(String::as_str), Some("Surf"));
        assert_eq!(parsed.get("City").map(String::as_str), Some("Moscow"));
        let content = format!("# 2026\n\n{filled}\n\n## Other\n");
        let entries = split_entries(&content, template);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].display_title, "Surf");
    }

    #[test]
    fn images_field_expands_to_markdown() {
        let template = "{{Images:images#1024}}\n";
        let fields = parse_template(template);
        assert_eq!(fields[0].image_max_size, Some(1024));
        let mut values = HashMap::new();
        values.insert("Title".into(), "Surf".into());
        values.insert("Images".into(), "img/a.jpg,img/b.jpg".into());
        let filled = fill_template(template, &values);
        assert!(filled.contains("![Surf](img/a.jpg)"));
        assert!(filled.contains("![Surf](img/b.jpg)"));
    }

    #[test]
    fn dates_from_image_names() {
        let dates = dates_from_paths(&[
            r"C:\photos\2026-12-03 cafe.jpg".into(),
            "2026.12.01.png".into(),
        ]);
        assert_eq!(dates, vec!["2026-12-01", "2026-12-03"]);
    }

    #[test]
    fn coffee_links_and_address_helpers() {
        let template = "- **Address:** {{Address:line@append_to_note_name}}\n- **Date:** {{Date:date@Images!}}\n";
        let fields = parse_template(template);
        assert!(fields[0].append_to_note_name);
        assert!(fields[1].date_from_images);
        assert!(fields[1].date_from_images_overwrite);
        assert_eq!(
            shorten_address_for_title("Тверская улица, 12, Москва", "Москва"),
            "Тверская, 12"
        );
        assert_eq!(
            parse_coordinates_from_map_url("https://www.google.com/maps?q=55.7558,37.6173"),
            Some((55.7558, 37.6173))
        );
        assert_eq!(format_coordinates(55.755826, 37.6173), "55.755826, 37.6173");
    }
}
