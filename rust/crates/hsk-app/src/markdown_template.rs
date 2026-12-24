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
        if let Some((base, _)) = field_type.split_once('#') {
            if base == "image" || base == "images" {
                field_type = base.to_string();
            }
        }
        let field_link = caps.get(3).map(|m| m.as_str().trim().to_string());
        let default_value = caps.get(4).map(|m| m.as_str().trim().to_string());
        fields.push(TemplateField {
            name: name.to_string(),
            field_type,
            default_value,
            options: Vec::new(),
            field_link,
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
            values.get(name).cloned().unwrap_or_default()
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
    filled: &str,
) -> Result<PathBuf> {
    let beginning = beginning_of_md(project_root);
    let body = format!("{}\n{filled}", beginning.trim_end());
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
        return save_city_note(&path_target, fields, values, &body, template_config);
    }
    let year = crate::soft_calendar::CivilDate::today().year.to_string();
    let target = if path_target.extension().and_then(|ext| ext.to_str()) == Some("md") {
        path_target
    } else {
        path_target.join(&year).join(format!("{year}.md"))
    };
    insert_block(&target, &body, template_config, &year, &beginning)?;
    Ok(target)
}

fn save_city_note(
    path_target: &Path,
    fields: &[TemplateField],
    values: &HashMap<String, String>,
    body: &str,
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
    let note = city_dir.join(&stem).join(format!("{stem}.md"));
    if note.exists() {
        anyhow::bail!("Entry already exists: {}", note.display());
    }
    Ok(harrix_rslib::md::add_note(&city_dir, &stem, body, with_images).1)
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
    use super::{fill_template, parse_ai_fields, parse_block, parse_template, split_entries};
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
}
