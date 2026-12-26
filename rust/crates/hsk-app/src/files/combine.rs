//! Combine selected files into Markdown for AI.

use std::path::{Path, PathBuf};

use gpui_kit::*;
use serde_json::Value;

use crate::dev::dialogs::{self, CheckItem, ChecksExtra, DialogResult};
use crate::dialog_parts;

use super::{load_config, show_bg, show_now, start_folder};

const TITLE: &str = "Combine files for AI…";

pub fn run_action(cx: &mut App, root: PathBuf, dark: bool) {
    let config = load_config(&root);
    let combinations = config
        .get("paths_combine_for_ai")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let names: Vec<String> = combinations
        .iter()
        .map(|combo| text_of(combo, "name").to_string())
        .collect();
    dialog_parts::open_list(
        cx,
        dark,
        "Select file combination",
        "Choose a file combination to combine:",
        dialog_parts::folder_choices(&names),
        0,
        move |cx, index| match index {
            None => {}
            Some(0) => {
                let start = start_folder(&root, "path_github");
                crate::path_picker::pick_folder(cx, "Select folder", start, move |cx, folder| {
                    let source = folder.display().to_string();
                    find_then_choose(cx, root, dark, source.clone(), source, move || {
                        let files = walk_files(&folder);
                        if files.is_empty() {
                            return Err("❌ No files found in the selected folder (after filtering ignored paths)".into());
                        }
                        Ok(files)
                    });
                });
            }
            Some(index) => {
                let Some(combo) = combinations.get(index - 1).cloned() else {
                    return;
                };
                let base_folder = text_of(&combo, "base_folder").to_string();
                let source = format!("📁 {}", text_of(&combo, "name"));
                find_then_choose(cx, root, dark, base_folder, source, move || {
                    files_of_combination(&combo)
                });
            }
        },
    );
}

fn text_of<'a>(combo: &'a Value, key: &str) -> &'a str {
    combo.get(key).and_then(Value::as_str).unwrap_or("")
}

fn list_of(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(ToOwned::to_owned)
        .collect()
}

/// Files of one `paths_combine_for_ai` item, or the message to show instead.
fn files_of_combination(combo: &Value) -> Result<Vec<String>, String> {
    let mut files = expand_path_patterns(&list_of(combo, "files"));
    if files.is_empty() {
        return Err("❌ No files found matching the specified paths/patterns".into());
    }
    let extensions = list_of(combo, "extensions");
    if !extensions.is_empty() {
        let wanted: Vec<String> = extensions.iter().map(|ext| ext.to_lowercase()).collect();
        files.retain(|path| wanted.contains(&extension_of(Path::new(path))));
        if files.is_empty() {
            return Err(format!(
                "❌ No files found with extensions: {}",
                extensions.join(", ")
            ));
        }
    }
    Ok(files)
}

/// Lowercase extension with a dot, or an empty string.
fn extension_of(path: &Path) -> String {
    path.extension()
        .map(|ext| format!(".{}", ext.to_string_lossy().to_lowercase()))
        .unwrap_or_default()
}

/// Search for files in the background, then ask which of them to combine.
fn find_then_choose(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    base_folder: String,
    source_label: String,
    find: impl FnOnce() -> Result<Vec<String>, String> + Send + 'static,
) {
    let search_base = base_folder.clone();
    let search = move || {
        let files = find()?;
        let defaults = default_selected(&load_config(&root), &files, &search_base);
        Ok::<_, String>((files, defaults))
    };
    crate::bg_jobs::run_bg(cx, dark, TITLE, search, move |cx, found| match found {
        Ok((files, defaults)) => {
            choose_files(cx, dark, files, &defaults, base_folder, &source_label);
        }
        Err(text) => show_now(cx, dark, TITLE, text),
    });
}
fn choose_files(
    cx: &mut App,
    dark: bool,
    files: Vec<String>,
    defaults: &[bool],
    base_folder: String,
    source_label: &str,
) {
    let items: Vec<CheckItem> = files
        .iter()
        .zip(defaults)
        .map(|(path, checked)| CheckItem {
            label: path.clone(),
            checked: *checked,
            disabled: false,
        })
        .collect();
    let extra = ChecksExtra {
        by_extension: true,
        ..Default::default()
    };
    dialogs::open_checks_with(
        cx,
        dark,
        "Select files to combine",
        &format!("Choose files from '{source_label}' to combine:"),
        items,
        extra,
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
            show_bg(cx, dark, TITLE, move || {
                collect_markdown(&selected, &base_folder)
            });
        },
    );
}
fn collect_markdown(files: &[String], base_folder: &str) -> String {
    let mut parts = Vec::new();
    let base = Path::new(base_folder);
    for file_path in files {
        if crate::job_cancel::cancelled() {
            break;
        }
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
            expanded.extend(walk_files(Path::new(path)));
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
    let walk_base = canonical(&base_path);
    let mut matches = Vec::new();
    collect_glob(&base_path, &base_path, &pattern, &mut matches);
    matches
        .into_iter()
        .filter(|item| !should_ignore(item, Some(&walk_base)))
        .map(|item| {
            crate::icons_catalog::plain_path(&item)
                .display()
                .to_string()
        })
        .collect()
}

/// Files of a folder and its subfolders, without following links.
fn entries_of(folder: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let mut files = Vec::new();
    let mut folders = Vec::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            folders.push(entry.path());
        } else if entry.path().is_file() {
            files.push(entry.path());
        }
    }
    (files, folders)
}

fn collect_glob(root: &Path, current: &Path, pattern: &str, out: &mut Vec<PathBuf>) {
    if crate::job_cancel::cancelled() {
        return;
    }
    let (files, folders) = entries_of(current);
    for path in files {
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if glob_match(&rel, pattern) {
            out.push(path);
        }
    }
    // Without `**` the number of folders in the pattern is the depth.
    let depth = current
        .strip_prefix(root)
        .map_or(0, |rel| rel.components().count());
    if pattern.contains("**") || depth + 1 < pattern.split('/').count() {
        for folder in folders {
            collect_glob(root, &folder, pattern, out);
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

/// Match one name against `*` and `?`, ignoring case like Python `fnmatch` on Windows.
pub(super) fn fnmatch(text: &str, pattern: &str) -> bool {
    let text: Vec<char> = text.to_lowercase().chars().collect();
    let pattern: Vec<char> = pattern.to_lowercase().chars().collect();
    fnmatch_inner(&text, &pattern)
}

fn fnmatch_inner(text: &[char], pattern: &[char]) -> bool {
    if pattern.is_empty() {
        return text.is_empty();
    }
    match pattern[0] {
        '*' => {
            fnmatch_inner(text, &pattern[1..])
                || (!text.is_empty() && fnmatch_inner(&text[1..], pattern))
        }
        '?' => !text.is_empty() && fnmatch_inner(&text[1..], &pattern[1..]),
        ch => !text.is_empty() && text[0] == ch && fnmatch_inner(&text[1..], &pattern[1..]),
    }
}
fn walk_files(folder: &Path) -> Vec<String> {
    let mut files = Vec::new();
    walk_files_inner(folder, &canonical(folder), &mut files);
    files
}

fn walk_files_inner(folder: &Path, base: &Path, out: &mut Vec<String>) {
    if crate::job_cancel::cancelled() {
        return;
    }
    let (files, folders) = entries_of(folder);
    for path in files {
        if !should_ignore(&path, Some(base)) {
            out.push(
                crate::icons_catalog::plain_path(&path)
                    .display()
                    .to_string(),
            );
        }
    }
    for path in folders {
        if !should_ignore(&path, Some(base)) {
            walk_files_inner(&path, base, out);
        }
    }
}

/// Absolute path without the `\\?\` prefix.
fn canonical(path: &Path) -> PathBuf {
    let full = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    crate::icons_catalog::plain_path(&full)
}

/// `base` is a [`canonical`] folder: only the part below it is checked.
fn should_ignore(path: &Path, base: Option<&Path>) -> bool {
    let full = canonical(path);
    let checked = base
        .and_then(|base| full.strip_prefix(base).ok())
        .unwrap_or(&full);
    harrix_rslib::file::should_ignore_path_default(checked)
}

/// Whether each file is checked at first, by the `combine_for_ai_unchecked_*` lists.
fn default_selected(config: &Value, files: &[String], base_folder: &str) -> Vec<bool> {
    let unchecked_ext: Vec<String> = list_of(config, "combine_for_ai_unchecked_extensions")
        .iter()
        .map(|ext| normalize_ext(ext))
        .filter(|ext| !ext.is_empty())
        .collect();
    let unchecked_files: Vec<String> = list_of(config, "combine_for_ai_unchecked_files")
        .iter()
        .filter(|path| !path.trim().is_empty())
        .map(|path| normalize_compare(path))
        .collect();
    let base = canonical(Path::new(base_folder));
    files
        .iter()
        .map(|file| {
            let candidate = canonical(Path::new(file));
            let abs = normalize_compare(&candidate.display().to_string());
            let rel = candidate
                .strip_prefix(&base)
                .map(|path| normalize_compare(&path.display().to_string()))
                .unwrap_or_default();
            !unchecked_ext.contains(&extension_of(&candidate))
                && !unchecked_files.iter().any(|pattern| {
                    matches_pattern(&abs, pattern)
                        || (!rel.is_empty() && matches_pattern(&rel, pattern))
                })
        })
        .collect()
}
/// Exact path, or a pattern compared from the right, as `PurePosixPath.match` does:
/// `dist/*.*` finds the files of any folder `dist`, and `**` stands for one name.
fn matches_pattern(candidate: &str, pattern: &str) -> bool {
    if !pattern.contains(['*', '?', '[']) {
        return candidate == pattern;
    }
    let names: Vec<&str> = candidate.split('/').collect();
    let parts: Vec<&str> = pattern.split('/').filter(|part| !part.is_empty()).collect();
    names.len() >= parts.len()
        && names
            .iter()
            .rev()
            .zip(parts.iter().rev())
            .all(|(name, part)| fnmatch(name, part))
}

fn normalize_ext(value: &str) -> String {
    let ext = value.trim().to_lowercase();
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
    path.replace('\\', "/").to_lowercase()
}

fn contains_nul(path: &Path) -> bool {
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let mut buf = vec![0u8; 1024 * 1024];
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
    let path = canonical(path);
    path.strip_prefix(canonical(base))
        .map(|rel| rel.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| path.display().to_string().replace('\\', "/"))
}

#[cfg(test)]
mod tests {
    use super::{default_selected, expand_path_patterns, glob_match, matches_pattern};

    #[test]
    fn unchecked_patterns_match_from_the_right() {
        assert!(matches_pattern("d:/site/dist/app.js", "dist/*.*"));
        assert!(!matches_pattern("d:/site/dist/js/app.js", "dist/*.*"));
        assert!(matches_pattern("api-keys/main.txt", "api-keys/**"));
        assert!(matches_pattern("readme.md", "readme.md"));
        assert!(!matches_pattern("docs/readme.md", "readme.md"));
    }

    #[test]
    fn double_star_takes_any_depth() {
        assert!(glob_match("a.py", "**/*.py"));
        assert!(glob_match("x/y/a.py", "**/*.py"));
        assert!(!glob_match("x/a.py", "*.py"));
    }

    #[test]
    fn files_go_before_subfolders_and_images_are_unchecked() {
        let root = std::env::temp_dir().join(format!("hsk-combine-{}", std::process::id()));
        std::fs::create_dir_all(root.join("a")).unwrap();
        for name in ["z.py", "logo.PNG", "a/b.py"] {
            std::fs::write(root.join(name), "x").unwrap();
        }
        let base = root.display().to_string();
        let files = expand_path_patterns(&[format!("{base}/**/*.*")]);
        let names: Vec<_> = files
            .iter()
            .map(|file| file[base.len() + 1..].replace('\\', "/"))
            .collect();
        let config = serde_json::json!({"combine_for_ai_unchecked_extensions": ["png"]});
        let checked = default_selected(&config, &files, &base);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(names, ["logo.PNG", "z.py", "a/b.py"]);
        assert_eq!(checked, [false, true, true]);
    }
}
