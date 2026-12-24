//! Native Vector Icons Check / Beautify jobs — Python `repo_maintenance` parity.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde_json::Value;

const FLAT_ICON_EXTENSIONS: [&str; 4] = [".svg", ".ai", ".pdf", ".eps"];
const SKIP_DIR_NAMES: [&str; 7] = [
    ".git",
    ".hg",
    ".svn",
    "__pycache__",
    "node_modules",
    ".venv",
    "venv",
];
const NOTE_ASSET_DIRS: [&str; 2] = ["img", "files"];
const FEATURED_STEM: &str = "featured-image";

/// Resolve the icons repository from config, preferring `path_vector_icons`.
pub fn icons_repo(project_root: &Path) -> Option<PathBuf> {
    let config = crate::config::load_app_config(project_root)?;
    for key in ["path_vector_icons", "path_github"] {
        if let Some(path) = config.get(key).and_then(|value| value.as_str()) {
            let candidate = PathBuf::from(path);
            if candidate.join("icons").is_dir() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Existing Vector Icons folders from `config.json`.
pub fn vector_icons_repo_choices(project_root: &Path) -> Vec<String> {
    let Some(config) = crate::config::load_app_config(project_root) else {
        return Vec::new();
    };
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    add_choice(
        config.get("path_vector_icons").and_then(Value::as_str),
        &mut seen,
        &mut result,
    );
    if let Some(pinned) = config
        .get("path_vector_icons_pinned")
        .and_then(Value::as_array)
    {
        for item in pinned {
            add_choice(item.as_str(), &mut seen, &mut result);
        }
    }
    result
}

fn add_choice(raw: Option<&str>, seen: &mut HashSet<PathBuf>, result: &mut Vec<String>) {
    let Some(text) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return;
    };
    if text.starts_with('<') {
        return;
    }
    let path = PathBuf::from(text);
    let resolved = resolve_path(&path);
    if !resolved.is_dir() || !seen.insert(resolved.clone()) {
        return;
    }
    result.push(display_path(&resolved));
}

/// Normalize a chosen folder, then require a Vector Icons note repository.
pub fn resolve_note_repo(path: &Path) -> Result<PathBuf, String> {
    let root = resolve_icons_root(path)?;
    if !is_note_icons_repo(&root) {
        return Err(format!(
            "❌ `{}` is not a Vector Icons note repository (need `icons/` notes).",
            display_path(&root)
        ));
    }
    Ok(root)
}

fn resolve_icons_root(path: &Path) -> Result<PathBuf, String> {
    let root = resolve_path(path);
    if !root.is_dir() {
        return Err(format!("❌ Folder not found: {}", display_path(&root)));
    }
    if is_note_icons_repo(&root) {
        return Ok(root);
    }
    if has_flat_icon_file(&root) {
        return Ok(root);
    }
    let src = root.join("src");
    if src.is_dir() && has_flat_icon_file(&src) {
        return Ok(src);
    }
    Ok(root)
}

fn expand_user(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix("~/").or_else(|| text.strip_prefix("~\\")) {
        if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
            return PathBuf::from(home).join(rest);
        }
    }
    path.to_path_buf()
}

fn resolve_path(path: &Path) -> PathBuf {
    let expanded = expand_user(path);
    strip_verbatim(&expanded.canonicalize().unwrap_or(expanded))
}

fn strip_verbatim(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();
    if let Some(rest) = raw.strip_prefix(r"\\?\") {
        if let Some(unc) = rest.strip_prefix(r"UNC\") {
            PathBuf::from(format!(r"\\{unc}"))
        } else {
            PathBuf::from(rest)
        }
    } else {
        path.to_path_buf()
    }
}

fn display_path(path: &Path) -> String {
    strip_verbatim(path).display().to_string()
}

fn is_note_icons_repo(root: &Path) -> bool {
    if root.join("catalog.json").is_file() && root.join("icons").is_dir() {
        return true;
    }
    let icons_dir = root.join("icons");
    icons_dir.is_dir() && !iter_icon_note_dirs(&icons_dir).is_empty()
}

/// Check note filenames, category folders, and Markdown rules.
pub fn check_images(repo: &Path) -> Result<String> {
    let icons_dir = require_icons_dir(repo)?;
    let note_dirs = iter_icon_note_dirs(&icons_dir);
    let mut structure_issues = collect_top_level_issues(&icons_dir);
    for note_dir in &note_dirs {
        structure_issues.extend(check_note_dir(note_dir, &icons_dir));
    }
    let md_lines = check_markdown_notes(&icons_dir);
    let mut lines = vec![
        "🔵 Check images".into(),
        format!("Notes: {}", note_dirs.len()),
        String::new(),
        "📁 Filenames, folders, and categories".into(),
    ];
    if structure_issues.is_empty() {
        lines.push("✅ Filenames, folders, and categories match.".into());
    } else {
        lines.extend(structure_issues.iter().map(|item| format!("- {item}")));
        lines.push(format!("🔢 Structure issues = {}", structure_issues.len()));
    }
    lines.push(String::new());
    lines.push("🚧 Markdown check".into());
    lines.extend(md_lines);
    Ok(format!("{}\n", lines.join("\n").trim()))
}

/// Beautify Markdown notes under `icons/` and optimize SVG files in place.
pub fn beautify_and_optimize(repo: &Path) -> Result<String> {
    let icons_dir = require_icons_dir(repo)?;
    let mut lines = vec!["🔵 Beautify Markdown".to_string()];
    lines.extend(beautify_markdown(&icons_dir));
    let svgs = iter_icon_svgs(&icons_dir);
    lines.push(String::new());
    lines.push(optimize_svg_files_in_place(&svgs).trim_end().to_string());
    Ok(format!("{}\n", lines.join("\n").trim()))
}

fn require_icons_dir(repo_root: &Path) -> Result<PathBuf> {
    let icons_dir = repo_root.join("icons");
    if !icons_dir.is_dir() {
        anyhow::bail!("icons/ not found in {}", display_path(repo_root));
    }
    Ok(icons_dir)
}

fn beautify_markdown(folder: &Path) -> Vec<String> {
    let mut lines = Vec::new();
    lines.push("🔵 Delete *.g.md files".into());
    lines.push(delete_generated_g_md_files(folder));

    let skip = |path: &Path| {
        path.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with(".g.md") && !name.ends_with(".include.g.md"))
    };
    lines.push("🔵 Rename files with spaces to hyphens".into());
    lines.push(harrix_rslib::file::apply_func(
        folder,
        ".md",
        |path| Ok(harrix_rslib::file::rename_file_spaces_to_hyphens(path).into()),
        None,
        None,
        false,
    ));

    lines.push("🔵 Sort sections in Markdown files (YAML-controlled)".into());
    lines.push(harrix_rslib::file::apply_func(
        folder,
        ".md",
        |path| Ok(harrix_rslib::md::sort_sections(path, true).into()),
        None,
        None,
        harrix_rslib::file::ApplyFuncOptions {
            skip_file: Some(&skip),
            show_progress: false,
        },
    ));

    lines.push("🔵 Sort list entries by date (YAML-controlled)".into());
    lines.push(harrix_rslib::file::apply_func(
        folder,
        ".md",
        |path| Ok(harrix_rslib::md::sort_list_by_date(path, true).into()),
        None,
        None,
        harrix_rslib::file::ApplyFuncOptions {
            skip_file: Some(&skip),
            show_progress: false,
        },
    ));

    lines.push("🔵 Generate image captions".into());
    lines.push(harrix_rslib::file::apply_func(
        folder,
        ".md",
        |path| Ok(harrix_rslib::md::generate_image_captions(path).into()),
        None,
        None,
        harrix_rslib::file::ApplyFuncOptions {
            skip_file: Some(&skip),
            show_progress: false,
        },
    ));

    lines.push("🔵 Generate TOC".into());
    lines.push(harrix_rslib::file::apply_func(
        folder,
        ".md",
        |path| Ok(harrix_rslib::md::generate_toc_with_links(path).into()),
        None,
        None,
        harrix_rslib::file::ApplyFuncOptions {
            skip_file: Some(&skip),
            show_progress: false,
        },
    ));

    lines.push("🔵 Format YAML".into());
    lines.push(harrix_rslib::file::apply_func(
        folder,
        ".md",
        |path| Ok(harrix_rslib::md::format_yaml(path).into()),
        None,
        None,
        harrix_rslib::file::ApplyFuncOptions {
            skip_file: Some(&skip),
            show_progress: false,
        },
    ));

    lines.push("🔵 Format Markdown".into());
    let end_of_line = harrix_rslib::dev::get_preferred_end_of_line(folder);
    lines.push(harrix_rslib::file::apply_func(
        folder,
        ".md",
        |path| {
            Ok(
                harrix_rslib::md::format_markdown(path, end_of_line.as_str(), "preserve", 80, true)
                    .into(),
            )
        },
        None,
        None,
        harrix_rslib::file::ApplyFuncOptions {
            skip_file: Some(&skip),
            show_progress: false,
        },
    ));

    lines.push("🔵 Remove empty folders".into());
    lines.push(harrix_rslib::file::remove_empty_folders(folder, None, true));
    lines
}

fn delete_generated_g_md_files(folder: &Path) -> String {
    delete_g_md_into(folder);
    "✅ Files `*.g.md` deleted (kept `*.include.g.md`)".into()
}

fn delete_g_md_into(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            delete_g_md_into(&path);
            continue;
        }
        if name.ends_with(".g.md") && !name.ends_with(".include.g.md") && path.is_file() {
            let _ = std::fs::remove_file(&path);
        }
    }
}

pub(crate) fn optimize_svg_files_in_place(paths: &[PathBuf]) -> String {
    let mut unique = Vec::new();
    let mut seen = HashSet::new();
    for path in paths {
        if path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_none_or(|ext| !ext.eq_ignore_ascii_case("svg"))
            || !path.is_file()
        {
            continue;
        }
        let resolved = path.canonicalize().unwrap_or_else(|_| path.clone());
        if seen.insert(resolved) {
            unique.push(path.clone());
        }
    }
    let mut lines = vec!["🔵 Optimize SVG files".to_string()];
    if unique.is_empty() {
        lines.push("🔵 No SVG files found.".into());
        return format!("{}\n", lines.join("\n").trim());
    }
    let mut before_bytes = 0u64;
    let mut after_bytes = 0u64;
    let mut count = 0usize;
    let mut errors = Vec::new();
    let optimizer = harrix_rslib::svg_opt::SvgOptimizer::default();
    for svg in unique {
        let before = std::fs::metadata(&svg).map(|meta| meta.len()).unwrap_or(0);
        match optimizer.optimize_file(&svg, None) {
            Ok(_) => {
                let after = std::fs::metadata(&svg)
                    .map(|meta| meta.len())
                    .unwrap_or(before);
                before_bytes += before;
                after_bytes += after;
                count += 1;
            }
            Err(err) => errors.push(format!("❌ {}: {err}", display_path(&svg))),
        }
    }
    lines.push(format!("✅ Optimized {count} SVG file(s)."));
    lines.push(format_size_summary(before_bytes, after_bytes, count));
    lines.extend(errors);
    format!("{}\n", lines.join("\n").trim())
}

fn format_size_summary(before_bytes: u64, after_bytes: u64, count: usize) -> String {
    if count == 0 {
        return "📊 No images optimized for size summary.".into();
    }
    let saved = before_bytes as i64 - after_bytes as i64;
    let before_text = harrix_rslib::file::format_byte_size(before_bytes as i64);
    let after_text = harrix_rslib::file::format_byte_size(after_bytes as i64);
    let images_label = if count == 1 { "image" } else { "images" };
    if before_bytes > 0 {
        let percent = saved.unsigned_abs() as f64 * 100.0 / before_bytes as f64;
        if saved >= 0 {
            format!(
                "📊 {count} {images_label}: {before_text} → {after_text} (saved {}, {percent:.1}%)",
                harrix_rslib::file::format_byte_size(saved)
            )
        } else {
            format!(
                "📊 {count} {images_label}: {before_text} → {after_text} (grew by {}, {percent:.1}%)",
                harrix_rslib::file::format_byte_size(-saved)
            )
        }
    } else {
        format!("📊 {count} {images_label}: {before_text} → {after_text}")
    }
}

fn check_markdown_notes(icons_dir: &Path) -> Vec<String> {
    let checker = harrix_rslib::md_check::MdChecker::new(None);
    let md_files: Vec<PathBuf> = checker
        .find_markdown_files(icons_dir, None)
        .into_iter()
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_none_or(|name| !name.ends_with(".g.md"))
        })
        .collect();
    let mut errors_dict = BTreeMap::new();
    for md_file in md_files {
        let errors = checker.check(&md_file, Some(&checker.all_rules), None);
        if !errors.is_empty() {
            errors_dict.insert(display_path(&md_file), errors);
        }
    }
    let all_errors: Vec<String> = errors_dict
        .iter()
        .flat_map(|(file_path, file_errors)| {
            file_errors
                .iter()
                .map(|error| absolutize_checker_error(error, file_path))
        })
        .collect();
    let mut lines = Vec::new();
    if all_errors.is_empty() {
        lines.push(format!(
            "✅ There are no errors in {}.",
            display_path(icons_dir)
        ));
        return lines;
    }
    for (index, error) in all_errors.iter().enumerate() {
        if index > 0 {
            lines.push(String::new());
        }
        lines.push(error.clone());
    }
    lines.push(String::new());
    lines.push(format!("🔢 Count errors = {}", all_errors.len()));
    let mut desc_counts: HashMap<String, usize> = HashMap::new();
    for err in &all_errors {
        if let Some(description) = error_type_description(err) {
            *desc_counts.entry(description).or_insert(0) += 1;
        }
    }
    let mut sorted_stats: Vec<(String, usize)> = desc_counts.into_iter().collect();
    sorted_stats.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    let stats_lines = sorted_stats
        .iter()
        .map(|(desc, count)| format!("  {count}: {desc}"))
        .collect::<Vec<_>>()
        .join("\n");
    lines.push(format!("📊 Stats by error type:\n{stats_lines}"));
    if let Some(first_rule_id) = sorted_stats.iter().find_map(|(desc, _)| rule_id(desc)) {
        let folder_quoted = quote_cli_path(icons_dir);
        lines.push(format!(
            "💡 Check a single rule — put the rule id in place of <>:\n  hsk md check {folder_quoted} --rule <>\n  Example: hsk md check {folder_quoted} --rule {first_rule_id}"
        ));
    }
    lines
}

fn quote_cli_path(path: &Path) -> String {
    let text = display_path(path);
    if text.contains(' ') {
        format!("\"{text}\"")
    } else {
        text
    }
}

fn rule_id(description: &str) -> Option<String> {
    let trimmed = description.trim();
    let mut chars = trimmed.chars();
    if chars.next() != Some('H') {
        return None;
    }
    let digits: String = chars.take_while(|ch| ch.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        Some(format!("H{digits}"))
    }
}

fn absolutize_checker_error(error: &str, file_path: &str) -> String {
    let Some((location, code, rest)) = split_checker_error(error) else {
        return error.to_string();
    };
    format!("{file_path}{}: {code}{rest}", line_col_suffix(&location))
}

fn error_type_description(error: &str) -> Option<String> {
    let (_, code, rest) = split_checker_error(error)?;
    let rest = rest.trim();
    if rest.is_empty() {
        return Some(code);
    }
    let summary = rest.split(": ").next().unwrap_or(rest).trim();
    if summary.is_empty() {
        Some(code)
    } else {
        Some(format!("{code} {summary}"))
    }
}

fn split_checker_error(error: &str) -> Option<(String, String, String)> {
    let bytes = error.as_bytes();
    let mut search_from = 0;
    while let Some(rel) = error[search_from..].find(": ") {
        let idx = search_from + rel;
        let after = &error[idx + 2..];
        let code: String = after
            .chars()
            .take_while(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit())
            .collect();
        if code.len() >= 2
            && code
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_uppercase())
            && code.chars().skip(1).all(|ch| ch.is_ascii_digit())
        {
            let rest = after[code.len()..].to_string();
            if rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\n') {
                return Some((error[..idx].to_string(), code, rest));
            }
        }
        search_from = idx + 2;
        if search_from >= bytes.len() {
            break;
        }
    }
    None
}

fn line_col_suffix(location: &str) -> String {
    let parts: Vec<&str> = location.split(':').collect();
    if parts.is_empty() {
        return String::new();
    }
    if parts
        .last()
        .is_some_and(|part| part.chars().all(|ch| ch.is_ascii_digit()))
    {
        if parts.len() >= 2 && parts[parts.len() - 2].chars().all(|ch| ch.is_ascii_digit()) {
            return format!(":{}:{}", parts[parts.len() - 2], parts[parts.len() - 1]);
        }
        return format!(":{}", parts[parts.len() - 1]);
    }
    String::new()
}

fn check_note_dir(note_dir: &Path, icons_dir: &Path) -> Vec<String> {
    let family_id = note_dir
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut issues = Vec::new();
    let rel = rel_path(note_dir, icons_dir.parent().unwrap_or(icons_dir));
    let folder_category = if note_dir.parent() == Some(icons_dir) {
        String::new()
    } else {
        note_dir
            .parent()
            .and_then(|parent| parent.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let id_category = if family_id.contains("__") {
        category_from_family_id(&family_id)
    } else {
        String::new()
    };
    if !folder_category.is_empty() && !id_category.is_empty() && folder_category != id_category {
        issues.push(format!(
            "{rel}: folder category `{folder_category}` does not match family id prefix `{id_category}`"
        ));
    } else if folder_category.is_empty() && !id_category.is_empty() {
        issues.push(format!(
            "{rel}: note should live in `icons/{id_category}/{family_id}`"
        ));
    }
    let md_path = note_dir.join(format!("{family_id}.md"));
    if !md_path.is_file() {
        issues.push(format!("{rel}: missing `{family_id}.md`"));
    } else {
        match std::fs::read_to_string(&md_path) {
            Ok(text) => {
                let meta = parse_note_frontmatter(&text);
                let yaml_categories = meta
                    .get("categories")
                    .cloned()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|item| item.trim().to_string())
                    .filter(|item| !item.is_empty())
                    .collect::<Vec<_>>();
                let expected = if folder_category.is_empty() {
                    id_category.clone()
                } else {
                    folder_category.clone()
                };
                if !expected.is_empty()
                    && !yaml_categories
                        .iter()
                        .any(|item| item.eq_ignore_ascii_case(&expected))
                {
                    let shown = if yaml_categories.is_empty() {
                        "(empty)".into()
                    } else {
                        yaml_categories.join(", ")
                    };
                    issues.push(format!(
                        "{}: YAML categories [{shown}] do not include folder category `{expected}`",
                        rel_path(&md_path, icons_dir.parent().unwrap_or(icons_dir))
                    ));
                }
            }
            Err(err) => issues.push(format!(
                "{}: cannot read note ({err})",
                rel_path(&md_path, icons_dir.parent().unwrap_or(icons_dir))
            )),
        }
    }
    for path in iter_note_files(note_dir) {
        if is_allowed_note_file(&path, note_dir, &family_id) {
            continue;
        }
        issues.push(format!(
            "{}: filename does not start with family id `{family_id}`",
            rel_path(&path, icons_dir.parent().unwrap_or(icons_dir))
        ));
    }
    issues
}

fn collect_top_level_issues(icons_dir: &Path) -> Vec<String> {
    let entries = match std::fs::read_dir(icons_dir) {
        Ok(entries) => entries.flatten().collect::<Vec<_>>(),
        Err(err) => return vec![format!("icons/: cannot read folder ({err})")],
    };
    let mut issues = Vec::new();
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.')
            || SKIP_DIR_NAMES
                .iter()
                .any(|item| name.eq_ignore_ascii_case(item))
        {
            continue;
        }
        if entry.path().is_file() {
            issues.push(format!(
                "{}: unexpected file in `icons/`",
                rel_path(&entry.path(), icons_dir.parent().unwrap_or(icons_dir))
            ));
        }
    }
    issues
}

fn is_allowed_note_file(path: &Path, note_dir: &Path, family_id: &str) -> bool {
    if path.parent() == Some(note_dir) {
        let stem = path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or("");
        let suffix = path
            .extension()
            .and_then(|value| value.to_str())
            .map(|value| format!(".{}", value.to_ascii_lowercase()))
            .unwrap_or_default();
        if stem.eq_ignore_ascii_case(FEATURED_STEM)
            && FLAT_ICON_EXTENSIONS.contains(&suffix.as_str())
        {
            return true;
        }
        return path.file_name().and_then(|name| name.to_str()) == Some(&format!("{family_id}.md"));
    }
    is_family_prefixed_filename(
        path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(""),
        family_id,
    )
}

fn is_family_prefixed_filename(name: &str, family_id: &str) -> bool {
    let stem = Path::new(name)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or(name);
    stem == family_id || stem.starts_with(&format!("{family_id}_"))
}

fn category_from_family_id(family_id: &str) -> String {
    family_id
        .split_once("__")
        .map(|(prefix, _)| prefix.to_string())
        .unwrap_or_else(|| family_id.to_string())
}

fn iter_icon_svgs(icons_dir: &Path) -> Vec<PathBuf> {
    let mut results = Vec::new();
    collect_svgs(icons_dir, &mut results);
    results.sort_by(|left, right| {
        left.to_string_lossy()
            .replace('\\', "/")
            .to_ascii_lowercase()
            .cmp(
                &right
                    .to_string_lossy()
                    .replace('\\', "/")
                    .to_ascii_lowercase(),
            )
    });
    results
}

fn collect_svgs(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_svgs(&path, out);
            continue;
        }
        if !path.is_file() {
            continue;
        }
        let skip = path.components().any(|part| {
            let name = part.as_os_str().to_string_lossy();
            name.starts_with('.')
                || SKIP_DIR_NAMES
                    .iter()
                    .any(|item| name.eq_ignore_ascii_case(item))
        });
        if skip {
            continue;
        }
        if path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("svg"))
        {
            out.push(path);
        }
    }
}

fn iter_note_files(note_dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let Ok(entries) = std::fs::read_dir(note_dir) else {
        return files;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        if path.is_file() {
            files.push(path);
            continue;
        }
        if !path.is_dir()
            || !NOTE_ASSET_DIRS
                .iter()
                .any(|item| name.eq_ignore_ascii_case(item))
        {
            continue;
        }
        if let Ok(children) = std::fs::read_dir(&path) {
            files.extend(children.flatten().filter_map(|child| {
                let child_name = child.file_name().to_string_lossy().into_owned();
                if child.path().is_file() && !child_name.starts_with('.') {
                    Some(child.path())
                } else {
                    None
                }
            }));
        }
    }
    files
}

fn iter_icon_note_dirs(icons_dir: &Path) -> Vec<PathBuf> {
    let mut result = Vec::new();
    let mut stack = vec![icons_dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if SKIP_DIR_NAMES.contains(&name.as_str()) || NOTE_ASSET_DIRS.contains(&name.as_str()) {
                continue;
            }
            if is_icon_note_dir(&path) {
                result.push(path);
            } else {
                stack.push(path);
            }
        }
    }
    result.sort_by(|left, right| {
        left.to_string_lossy()
            .replace('\\', "/")
            .to_ascii_lowercase()
            .cmp(
                &right
                    .to_string_lossy()
                    .replace('\\', "/")
                    .to_ascii_lowercase(),
            )
    });
    result
}

fn is_icon_note_dir(path: &Path) -> bool {
    if !path.is_dir() {
        return false;
    }
    let name = path
        .file_name()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_default();
    path.join(format!("{name}.md")).is_file()
        || path.join("img").is_dir()
        || find_featured_image(path).is_some()
}

fn find_featured_image(note_dir: &Path) -> Option<PathBuf> {
    for suffix in [".svg", ".ai", ".pdf", ".eps"] {
        let candidate = note_dir.join(format!("featured-image{suffix}"));
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn has_flat_icon_file(root: &Path) -> bool {
    let mut stack = vec![root.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
                if !SKIP_DIR_NAMES.contains(&name.as_str()) {
                    stack.push(path);
                }
            } else if path.is_file() && is_flat_icon_ext(&path) {
                return true;
            }
        }
    }
    false
}

fn is_flat_icon_ext(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| format!(".{}", ext.to_ascii_lowercase()))
        .is_some_and(|ext| FLAT_ICON_EXTENSIONS.contains(&ext.as_str()))
}

fn parse_note_frontmatter(text: &str) -> HashMap<String, Vec<String>> {
    let mut result = HashMap::new();
    let Some(body) = frontmatter_body(text) else {
        return result;
    };
    let mut current_list_key: Option<String> = None;
    for line in body.lines() {
        let stripped = line.trim();
        if let Some(key) = current_list_key.as_ref() {
            if let Some(item) = stripped.strip_prefix("- ") {
                let item = item.trim().trim_matches(|ch| ch == '"' || ch == '\'');
                if !item.is_empty() {
                    result
                        .entry(key.clone())
                        .or_default()
                        .push(item.to_string());
                }
                continue;
            }
        }
        current_list_key = None;
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        if key == "categories" || key == "tags" {
            if value.is_empty() {
                result.insert(key.to_string(), Vec::new());
                current_list_key = Some(key.to_string());
            } else {
                result.insert(key.to_string(), parse_yaml_list(value));
            }
        }
    }
    result
}

fn frontmatter_body(text: &str) -> Option<&str> {
    let text = text.strip_prefix("---")?;
    let text = text
        .strip_prefix('\n')
        .or_else(|| text.strip_prefix("\r\n"))?;
    let end = text.find("\n---")?;
    Some(&text[..end])
}

fn parse_yaml_list(raw: &str) -> Vec<String> {
    let trimmed = raw.trim();
    if let Some(inner) = trimmed
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
    {
        return inner
            .split(',')
            .map(|part| {
                part.trim()
                    .trim_matches(|ch| ch == '"' || ch == '\'')
                    .to_string()
            })
            .filter(|item| !item.is_empty())
            .collect();
    }
    if trimmed.is_empty() {
        Vec::new()
    } else {
        vec![trimmed
            .trim_matches(|ch| ch == '"' || ch == '\'')
            .to_string()]
    }
}

fn rel_path(path: &Path, root: &Path) -> String {
    let path = resolve_path(path);
    let root = resolve_path(root);
    path.strip_prefix(&root)
        .map(|rel| rel.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| display_path(&path).replace('\\', "/"))
}
