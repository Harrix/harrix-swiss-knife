//! Combine selected files into Markdown for AI.

use std::path::{Path, PathBuf};

use gpui_kit::*;
use serde_json::Value;

use crate::dev::dialogs::{self, CheckItem, ChoiceItem, DialogResult};

use super::{load_config, pick_folder, show_bg, show_now};

const FOLDER_OPTION: &str = "📁 Select folder …";

pub fn run_action(cx: &mut App, root: PathBuf, dark: bool) {
    let config = load_config(&root);
    let combinations = config
        .get("paths_combine_for_ai")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut items = vec![ChoiceItem {
        label: FOLDER_OPTION.into(),
        description: String::new(),
    }];
    for combo in &combinations {
        let name = combo.get("name").and_then(Value::as_str).unwrap_or("");
        items.push(ChoiceItem {
            label: format!("📁 {name}"),
            description: String::new(),
        });
    }
    dialogs::open_choice(
        cx,
        dark,
        "Select file combination",
        "Choose a file combination to combine:",
        items,
        move |cx, result| {
            let DialogResult::Choice(index) = result else {
                return;
            };
            if index == 0 {
                pick_folder(cx, dark, "Select folder", move |cx, folder| {
                    let files = walk_files(&folder, Some(&folder));
                    if files.is_empty() {
                        show_now(
                            cx,
                            dark,
                            "Combine for AI",
                            "❌ No files found in the selected folder (after filtering ignored paths)"
                                .into(),
                        );
                        return;
                    }
                    let folder_display = folder.display().to_string();
                    choose_files(
                        cx,
                        root.clone(),
                        dark,
                        files,
                        folder_display.clone(),
                        folder_display,
                    );
                });
                return;
            }
            let Some(combo) = combinations.get(index - 1) else {
                show_now(
                    cx,
                    dark,
                    "Combine for AI",
                    "❌ Could not find combination".into(),
                );
                return;
            };
            let input_paths = combo
                .get("files")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(Value::as_str)
                        .map(ToOwned::to_owned)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let base_folder = combo
                .get("base_folder")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let mut files = expand_path_patterns(&input_paths);
            if files.is_empty() {
                show_now(
                    cx,
                    dark,
                    "Combine for AI",
                    "❌ No files found matching the specified paths/patterns".into(),
                );
                return;
            }
            if let Some(exts) = combo.get("extensions").and_then(Value::as_array) {
                let wanted: Vec<String> = exts
                    .iter()
                    .filter_map(Value::as_str)
                    .map(|ext| ext.to_ascii_lowercase())
                    .collect();
                files.retain(|path| {
                    Path::new(path)
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .is_some_and(|ext| {
                            wanted.iter().any(|item| {
                                item == &format!(".{ext}").to_ascii_lowercase() || item == ext
                            })
                        })
                });
                if files.is_empty() {
                    show_now(
                        cx,
                        dark,
                        "Combine for AI",
                        format!("❌ No files found with extensions: {}", wanted.join(", ")),
                    );
                    return;
                }
            }
            let combo_name = combo
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            choose_files(
                cx,
                root.clone(),
                dark,
                files,
                base_folder,
                format!("📁 {combo_name}"),
            );
        },
    );
}

fn choose_files(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    files: Vec<String>,
    base_folder: String,
    source_label: String,
) {
    let defaults = default_selected(&root, &files, &base_folder);
    let items: Vec<CheckItem> = files
        .iter()
        .map(|path| CheckItem {
            label: path.clone(),
            checked: defaults.iter().any(|item| item == path),
            disabled: false,
        })
        .collect();
    dialogs::open_checks(
        cx,
        dark,
        "Select files to combine",
        &format!("Choose files from '{source_label}' to combine:"),
        items,
        extension_presets(&files),
        move |cx, result| {
            let DialogResult::Checks(flags) = result else {
                return;
            };
            let selected: Vec<String> = files
                .iter()
                .zip(flags.iter())
                .filter(|(_, checked)| **checked)
                .map(|(path, _)| path.clone())
                .collect();
            if selected.is_empty() {
                return;
            }
            show_bg(cx, dark, "Combine for AI", move || {
                collect_markdown(&selected, &base_folder)
            });
        },
    );
}

fn extension_presets(files: &[String]) -> Vec<(String, Vec<String>)> {
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for file in files {
        let ext = Path::new(file)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| format!(".{ext}"))
            .unwrap_or_else(|| "no extension".into());
        if let Some((_, labels)) = groups.iter_mut().find(|(label, _)| label == &ext) {
            labels.push(file.clone());
        } else {
            groups.push((ext, vec![file.clone()]));
        }
    }
    groups.sort_by(|left, right| left.0.cmp(&right.0));
    let mut presets = vec![("All".into(), files.to_vec())];
    presets.extend(groups);
    presets
}

fn collect_markdown(files: &[String], base_folder: &str) -> String {
    let mut parts = Vec::new();
    let base = Path::new(base_folder);
    for file_path in files {
        let path = Path::new(file_path);
        let rel = relative_for_combine(path, base);
        if contains_nul(path) {
            parts.push(format!("File `{rel}`."));
        } else {
            parts.push(harrix_rslib::file::collect_text_files_to_markdown(
                &[path],
                Some(base),
            ));
        }
    }
    parts.join("\n")
}

fn expand_path_patterns(paths: &[String]) -> Vec<String> {
    let mut expanded = Vec::new();
    for original in paths {
        let path = original.trim();
        if path.is_empty() {
            continue;
        }
        if path.contains('*') || path.contains('?') {
            expanded.extend(expand_glob(path));
        } else if Path::new(path).is_file() {
            if !should_ignore(Path::new(path), None) {
                expanded.push(path.to_string());
            }
        } else if Path::new(path).is_dir() {
            expanded.extend(walk_files(Path::new(path), Some(Path::new(path))));
        } else {
            expanded.extend(expand_glob(path));
        }
    }
    expanded
}

fn expand_glob(path: &str) -> Vec<String> {
    let normalized = path.replace('\\', "/");
    let parts: Vec<&str> = normalized.split('/').collect();
    let mut base_parts = Vec::new();
    let mut pattern_parts = Vec::new();
    let mut found = false;
    for part in parts {
        if !found && !part.contains('*') && !part.contains('?') {
            base_parts.push(part);
        } else {
            found = true;
            pattern_parts.push(part);
        }
    }
    let base_dir = if base_parts.is_empty() {
        ".".to_string()
    } else {
        base_parts.join("/")
    };
    let pattern = if pattern_parts.is_empty() {
        "*".to_string()
    } else {
        pattern_parts.join("/")
    };
    let base_path = PathBuf::from(&base_dir);
    if !base_path.is_dir() {
        return Vec::new();
    }
    let walk_base = base_path
        .canonicalize()
        .unwrap_or_else(|_| base_path.clone());
    let mut matches = Vec::new();
    collect_glob(&base_path, &base_path, &pattern, &mut matches);
    matches
        .into_iter()
        .filter(|item| item.is_file() && !should_ignore(item, Some(&walk_base)))
        .map(|item| item.display().to_string())
        .collect()
}

fn collect_glob(root: &Path, current: &Path, pattern: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(current) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if path.is_file() && glob_match(&rel, pattern) {
            out.push(path.clone());
        }
        if path.is_dir() {
            collect_glob(root, &path, pattern, out);
        }
    }
}

fn glob_match(path: &str, pattern: &str) -> bool {
    glob_match_parts(
        &path.split('/').collect::<Vec<_>>(),
        &pattern.split('/').collect::<Vec<_>>(),
    )
}

fn glob_match_parts(path: &[&str], pattern: &[&str]) -> bool {
    if pattern.is_empty() {
        return path.is_empty();
    }
    if pattern[0] == "**" {
        return glob_match_parts(path, &pattern[1..])
            || (!path.is_empty() && glob_match_parts(&path[1..], pattern));
    }
    if path.is_empty() {
        return false;
    }
    fnmatch(path[0], pattern[0]) && glob_match_parts(&path[1..], &pattern[1..])
}

fn fnmatch(text: &str, pattern: &str) -> bool {
    fnmatch_inner(text.as_bytes(), pattern.as_bytes())
}

fn fnmatch_inner(text: &[u8], pattern: &[u8]) -> bool {
    if pattern.is_empty() {
        return text.is_empty();
    }
    match pattern[0] {
        b'*' => {
            fnmatch_inner(text, &pattern[1..])
                || (!text.is_empty() && fnmatch_inner(&text[1..], pattern))
        }
        b'?' => !text.is_empty() && fnmatch_inner(&text[1..], &pattern[1..]),
        ch => {
            !text.is_empty()
                && text[0].eq_ignore_ascii_case(&ch)
                && fnmatch_inner(&text[1..], &pattern[1..])
        }
    }
}

fn walk_files(folder: &Path, base: Option<&Path>) -> Vec<String> {
    let mut files = Vec::new();
    walk_files_inner(folder, base, &mut files);
    files
}

fn walk_files_inner(folder: &Path, base: Option<&Path>, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if should_ignore(&path, base) {
            continue;
        }
        if path.is_dir() {
            walk_files_inner(&path, base, out);
        } else if path.is_file() {
            out.push(path.display().to_string());
        }
    }
}

fn should_ignore(path: &Path, base: Option<&Path>) -> bool {
    let mut check = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    if let Some(base) = base {
        let base = base.canonicalize().unwrap_or_else(|_| base.to_path_buf());
        if let Ok(rel) = check.strip_prefix(&base) {
            check = rel.to_path_buf();
        }
    }
    harrix_rslib::file::should_ignore_path_default(&check)
}

fn default_selected(root: &Path, files: &[String], base_folder: &str) -> Vec<String> {
    let config = load_config(root);
    let unchecked_ext: Vec<String> = config
        .get("combine_for_ai_unchecked_extensions")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(normalize_ext)
                .filter(|ext| !ext.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let unchecked_files: Vec<String> = config
        .get("combine_for_ai_unchecked_files")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(normalize_compare)
                .filter(|path| !path.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let base = Path::new(base_folder)
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from(base_folder));
    let mut selected = Vec::new();
    for file_path in files {
        let candidate = Path::new(file_path)
            .canonicalize()
            .unwrap_or_else(|_| PathBuf::from(file_path));
        let ext = candidate
            .extension()
            .and_then(|value| value.to_str())
            .map(|value| format!(".{}", value.to_ascii_lowercase()))
            .unwrap_or_default();
        let abs = normalize_compare(&candidate.display().to_string());
        let rel = candidate
            .strip_prefix(&base)
            .ok()
            .map(|path| normalize_compare(&path.display().to_string()))
            .unwrap_or_default();
        let mut uncheck = unchecked_ext.iter().any(|item| item == &ext);
        if unchecked_files.iter().any(|pattern| {
            matches_pattern(&abs, pattern) || (!rel.is_empty() && matches_pattern(&rel, pattern))
        }) {
            uncheck = true;
        }
        if !uncheck {
            selected.push(file_path.clone());
        }
    }
    selected
}

fn matches_pattern(candidate: &str, pattern: &str) -> bool {
    if !pattern.contains('*') && !pattern.contains('?') && !pattern.contains('[') {
        return candidate == pattern;
    }
    glob_match(candidate, pattern)
}

fn normalize_ext(value: &str) -> String {
    let ext = value.trim().to_ascii_lowercase();
    if ext.is_empty() {
        return String::new();
    }
    if ext.starts_with('.') {
        ext
    } else {
        format!(".{ext}")
    }
}

fn normalize_compare(path: &str) -> String {
    path.replace('\\', "/").to_ascii_lowercase()
}

fn contains_nul(path: &Path) -> bool {
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let mut buf = [0u8; 1024 * 1024];
    loop {
        match std::io::Read::read(&mut file, &mut buf) {
            Ok(0) => return false,
            Ok(n) => {
                if buf[..n].contains(&0) {
                    return true;
                }
            }
            Err(_) => return false,
        }
    }
}

fn relative_for_combine(path: &Path, base: &Path) -> String {
    let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let base = base.canonicalize().unwrap_or_else(|_| base.to_path_buf());
    path.strip_prefix(&base)
        .map(|rel| rel.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| path.display().to_string().replace('\\', "/"))
}
