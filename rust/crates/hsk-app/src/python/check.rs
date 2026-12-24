//! Harrix PY / Full PY checks — Python `OnHarrixCheckPython` / `OnCheckPythonProject` parity.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use super::proc::{self, CmdOut};

const CHECK_TIMEOUT: Duration = Duration::from_secs(600);

fn show_path(path: &Path) -> String {
    let text = path.display().to_string();
    text.strip_prefix(r"\\?\").unwrap_or(&text).to_string()
}
const DOCSTRING_HEADERS: &[&str] = &["Args:", "Raises:", "Returns:", "Yields:"];
const DOCSTRING_SECTION_ERROR: &str = "HSKPYDOC001";
const DOCSTRING_LIST_INDENT_ERROR: &str = "HSKPYDOC002";

/// Harrix PY check, optionally limited to Git working-tree Python files.
pub fn harrix_check_python_mode(folder: &Path, only_changed: bool) -> (String, usize) {
    let py_files = if only_changed {
        match super::changed::changed_files(folder, "py") {
            Some(files) => files,
            None => iter_python_files(folder),
        }
    } else {
        iter_python_files(folder)
    };
    let checker = harrix_rslib::py_check::PyChecker::new(Some(folder));
    let mut errors = Vec::new();
    if only_changed && py_files.is_empty() && super::changed::changed_files(folder, "py").is_some()
    {
        return (
            "⚪ `--only-changed`: no dirty .py; Harrix python check skipped".into(),
            0,
        );
    }
    if only_changed {
        for path in &py_files {
            errors.extend(checker.check(path, None, None));
        }
    } else {
        errors.extend(harrix_rslib::file::check_func(
            folder,
            ".py",
            |path| Ok(checker.check(path, None, None)),
            false,
        ));
    }
    for py_file in &py_files {
        errors.extend(check_docstring_section_blank_line_before_list(py_file));
    }
    let mut lines =
        vec!["🔵 Starting docstring Markdown check (incl. private, locations in .py)".into()];
    errors.extend(harrix_rslib::py::check_python_docstring_markdown_errors(
        folder, true, false,
    ));
    let body = format_harrix_errors(folder, &errors);
    if !body.is_empty() {
        lines.push(body);
    }
    (lines.join("\n"), errors.len())
}

/// Full project check, optionally limited to changed files.
pub fn check_python_project_mode(folder: &Path, only_changed: bool) -> String {
    let mut lines = Vec::new();
    let project_path = folder
        .canonicalize()
        .unwrap_or_else(|_| folder.to_path_buf());
    if !project_path.is_dir() {
        return format!("❌ Not a directory: {}", show_path(&project_path));
    }
    lines.push(format!(
        "\n=== {} ({}) ===",
        project_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("project"),
        show_path(&project_path)
    ));
    if only_changed {
        lines.push("🔵 incremental (`--only-changed`)".into());
    }
    let failures = check_single_python_project(&project_path, &mut lines, only_changed);
    if failures.is_empty() {
        lines.push(format!(
            "\n✅ All checks passed for {}.",
            project_path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("project")
        ));
    } else {
        lines.push(format!(
            "\n❌ Checks failed for {}: {}",
            project_path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("project"),
            failures.join(", ")
        ));
    }
    lines.join("\n")
}

pub fn check_python_projects(root: &Path) -> String {
    let config = crate::config::load_app_config(root).unwrap_or(Value::Null);
    let mut lines = Vec::new();
    let Some(raw) = config
        .get("paths_python_projects")
        .and_then(|v| v.as_array())
    else {
        save_py_check_all_passed(root, false);
        return "❌ config \"paths_python_projects\" must be a list.".into();
    };
    let mut project_paths = Vec::new();
    for entry in raw {
        let Some(text) = entry.as_str() else {
            continue;
        };
        let path = PathBuf::from(text);
        match path.canonicalize() {
            Ok(resolved) if resolved.is_dir() => project_paths.push(resolved),
            Ok(resolved) => lines.push(format!(
                "⚠️ Skip (not a directory): {}",
                show_path(&resolved)
            )),
            Err(_) => lines.push(format!("⚠️ Could not resolve path: {text}")),
        }
    }
    if project_paths.is_empty() {
        save_py_check_all_passed(root, false);
        lines.push("❌ No valid project paths in paths_python_projects.".into());
        return lines.join("\n");
    }

    let mut failed_projects: Vec<(String, Vec<String>)> = Vec::new();
    for project_path in &project_paths {
        lines.push(format!(
            "\n=== {} ({}) ===",
            project_path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("project"),
            show_path(project_path)
        ));
        let failures = check_single_python_project(project_path, &mut lines, false);
        if !failures.is_empty() {
            failed_projects.push((
                project_path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("project")
                    .to_string(),
                failures,
            ));
        }
    }
    let passed_count = project_paths.len() - failed_projects.len();
    let total_count = project_paths.len();
    let all_passed = failed_projects.is_empty();
    save_py_check_all_passed(root, all_passed);
    if all_passed {
        lines.push(format!(
            "\n✅ All projects passed all checks ({passed_count}/{total_count})."
        ));
    } else {
        lines.push(format!(
            "\n❌ Checks failed in {} project(s):",
            failed_projects.len()
        ));
        for (name, failures) in failed_projects {
            lines.push(format!("- {name}: {}", failures.join(", ")));
        }
    }
    lines.join("\n")
}

fn check_single_python_project(
    project_path: &Path,
    lines: &mut Vec<String>,
    only_changed: bool,
) -> Vec<String> {
    let project_name = project_path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("project");
    let mut failures = Vec::new();
    let py_files = if only_changed {
        super::changed::changed_files(project_path, "py")
    } else {
        None
    };
    if only_changed && py_files.is_none() {
        lines.push("⚪ `--only-changed`: not a Git repository; running full checks".into());
    }
    let force_tools =
        only_changed && py_files.is_some() && super::changed::force_full_tools(project_path);
    let force_pytest =
        only_changed && py_files.is_some() && super::changed::force_full_pytest(project_path);
    let scoped = only_changed && py_files.is_some() && !force_tools;
    for (tool, args) in [("ty", "check"), ("ruff", "check"), ("pytest", "")] {
        let label = format!("{tool} {args}").trim().to_string();
        let mut module_args: Vec<String> = args.split_whitespace().map(ToOwned::to_owned).collect();
        if scoped {
            let files = py_files.as_deref().unwrap_or(&[]);
            if tool == "pytest" {
                if !force_pytest {
                    let tests = super::changed::pytest_paths(project_path, files);
                    if tests.is_empty() {
                        lines.push(format!(
                            "⚪ [{project_name}] {label}: skipped (`--only-changed`, no matching pytest paths)"
                        ));
                        continue;
                    }
                    module_args
                        .extend(tests.iter().map(|path| path.to_string_lossy().into_owned()));
                }
            } else if files.is_empty() {
                lines.push(format!(
                    "⚪ [{project_name}] {label}: skipped (`--only-changed`, no dirty .py)"
                ));
                continue;
            } else {
                module_args.extend(files.iter().map(|path| path.to_string_lossy().into_owned()));
            }
        }
        lines.push(format!("🔵 [{project_name}] {label}"));
        let extra_env = if tool == "pytest" {
            vec![
                ("QT_QPA_PLATFORM", "offscreen:size=1920x1080"),
                ("HSK_MUTE_SOUNDS", "1"),
            ]
        } else {
            Vec::new()
        };
        let result =
            proc::run_venv_module(project_path, tool, &module_args, &extra_env, CHECK_TIMEOUT);
        append_tool_output(lines, &result);
        if result.ok {
            lines.push(format!("✅ {label} passed"));
        } else {
            lines.push(format!("❌ {label} failed"));
            failures.push(label);
        }
    }

    lines.push(format!("🔵 [{project_name}] Harrix python check"));
    let (py_text, py_errors) = harrix_check_python_mode(project_path, only_changed && !force_tools);
    if !py_text.trim().is_empty() {
        lines.push(py_text);
    }
    if py_errors == 0 {
        lines.push("✅ Harrix python check passed".into());
    } else {
        lines.push("❌ Harrix python check failed".into());
        failures.push("Harrix python check".into());
    }

    lines.push(format!("🔵 [{project_name}] Harrix markdown check"));
    let (md_text, md_errors) = markdown_check_mode(project_path, only_changed);
    if !md_text.trim().is_empty() {
        lines.push(md_text);
    }
    if md_errors == 0 {
        lines.push("✅ Harrix markdown check passed".into());
    } else {
        lines.push("❌ Harrix markdown check failed".into());
        failures.push("Harrix markdown check".into());
    }
    failures
}

fn markdown_check_mode(project_path: &Path, only_changed: bool) -> (String, usize) {
    let checker = harrix_rslib::md_check::MdChecker::new(Some(project_path));
    let mut md_files = if only_changed {
        match super::changed::changed_files(project_path, "md") {
            Some(files) if files.is_empty() => {
                return (
                    "⚪ `--only-changed`: no dirty .md; Harrix markdown check skipped".into(),
                    0,
                );
            }
            Some(files) => files,
            None => checker.find_markdown_files(project_path, None),
        }
    } else {
        checker.find_markdown_files(project_path, None)
    };
    md_files.sort();
    let mut all_errors = Vec::new();
    for md_file in md_files {
        let file_path = show_path(&md_file);
        for error in checker.check(&md_file, Some(&checker.all_rules), None) {
            all_errors.push(absolutize_md_error(&error, &file_path));
        }
    }
    if all_errors.is_empty() {
        return (String::new(), 0);
    }
    let mut lines = Vec::new();
    for (index, error) in all_errors.iter().enumerate() {
        if index > 0 {
            lines.push(String::new());
        }
        lines.push(error.clone());
    }
    lines.push(String::new());
    lines.push(format!("🔢 Count errors = {}", all_errors.len()));
    let mut counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for error in &all_errors {
        if let Some(description) = md_error_type_description(error) {
            *counts.entry(description).or_insert(0) += 1;
        }
    }
    let mut sorted: Vec<(String, usize)> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let stats = sorted
        .iter()
        .map(|(desc, count)| format!("  {count}: {desc}"))
        .collect::<Vec<_>>()
        .join("\n");
    lines.push(format!("📊 Stats by error type:\n{stats}"));
    (lines.join("\n"), all_errors.len())
}

fn absolutize_md_error(error: &str, file_path: &str) -> String {
    let Some((location, rest)) = split_md_error(error) else {
        return error.to_string();
    };
    format!("{file_path}{}: {rest}", line_col_suffix(location))
}

fn md_error_type_description(error: &str) -> Option<String> {
    let (_location, rest) = split_md_error(error)?;
    let mut parts = rest.splitn(2, ' ');
    let code = parts.next().unwrap_or("").trim();
    if code.is_empty() {
        return None;
    }
    let message = parts.next().unwrap_or("").trim();
    if message.is_empty() {
        return Some(code.to_string());
    }
    let summary = message.split(": ").next().unwrap_or(message).trim();
    if summary.is_empty() {
        Some(code.to_string())
    } else {
        Some(format!("{code} {summary}"))
    }
}

fn split_md_error(error: &str) -> Option<(&str, &str)> {
    let (location, rest) = error.split_once(": ")?;
    if rest.is_empty() {
        None
    } else {
        Some((location, rest))
    }
}

fn line_col_suffix(location: &str) -> String {
    let parts: Vec<&str> = location.split(':').collect();
    if parts.is_empty() {
        return String::new();
    }
    if parts[parts.len() - 1].chars().all(|ch| ch.is_ascii_digit()) {
        if parts.len() >= 2 && parts[parts.len() - 2].chars().all(|ch| ch.is_ascii_digit()) {
            return format!(":{}:{}", parts[parts.len() - 2], parts[parts.len() - 1]);
        }
        return format!(":{}", parts[parts.len() - 1]);
    }
    String::new()
}

fn format_harrix_errors(folder: &Path, errors: &[String]) -> String {
    if errors.is_empty() {
        return format!("✅ There are no errors in {}.", show_path(folder));
    }
    let mut lines = Vec::new();
    for (index, error) in errors.iter().enumerate() {
        if index > 0 {
            lines.push(String::new());
        }
        lines.push(error.clone());
    }
    lines.push(String::new());
    lines.push(format!("🔢 Count errors = {}", errors.len()));
    lines.join("\n")
}

fn append_tool_output(lines: &mut Vec<String>, result: &CmdOut) {
    if !result.text.trim().is_empty() {
        lines.push(result.text.clone());
    }
}

fn save_py_check_all_passed(root: &Path, all_passed: bool) {
    let path = root.join("config").join("config.json");
    let _ = harrix_rslib::dev::config_update_value(
        "maintenance_checklist_py_check_all_passed",
        serde_json::json!(all_passed),
        path,
        true,
    );
}

fn iter_python_files(folder: &Path) -> Vec<PathBuf> {
    let Ok(folder_resolved) = folder.canonicalize() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    collect_py(&folder_resolved, &folder_resolved, &mut out);
    out
}

fn collect_py(root: &Path, folder: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(relative) = path.strip_prefix(root) else {
            continue;
        };
        if harrix_rslib::file::should_ignore_path(relative, None, true) {
            continue;
        }
        if path.is_dir() {
            collect_py(root, &path, out);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("py") {
            out.push(path);
        }
    }
}

fn read_text_best_effort(path: &Path) -> Result<String, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(_) => {
            let bytes = std::fs::read(path).map_err(|err| err.to_string())?;
            let text = String::from_utf8_lossy(&bytes);
            Ok(text.trim_start_matches('\u{feff}').to_string())
        }
    }
}

fn check_docstring_section_blank_line_before_list(path: &Path) -> Vec<String> {
    let content = match read_text_best_effort(path) {
        Ok(text) => text,
        Err(err) => {
            return vec![format!(
                "{}:1:1: {DOCSTRING_SECTION_ERROR}\n  Cannot read file: {err}",
                show_path(path)
            )];
        }
    };
    let file_lines: Vec<&str> = content.lines().collect();
    let mut errors = Vec::new();
    let mut blocks: Vec<(usize, usize)> = Vec::new();
    let mut in_block = false;
    let mut delim: Option<&str> = None;
    let mut start_idx = 0usize;

    for (idx, line) in file_lines.iter().enumerate() {
        if !in_block {
            if line.contains("\"\"\"") || line.contains("'''") {
                let pos_dq = line.find("\"\"\"");
                let pos_sq = line.find("'''");
                delim = Some(match (pos_dq, pos_sq) {
                    (Some(dq), Some(sq)) if dq < sq => "\"\"\"",
                    (Some(_), Some(_)) => "'''",
                    (Some(_), None) => "\"\"\"",
                    _ => "'''",
                });
                if delim.is_some_and(|mark| line.matches(mark).count() % 2 == 1) {
                    in_block = true;
                    start_idx = idx;
                }
            }
            continue;
        }
        if delim.is_some_and(|mark| line.matches(mark).count() % 2 == 1) {
            blocks.push((start_idx, idx));
            in_block = false;
            delim = None;
        }
    }

    for (block_start, block_end) in blocks {
        let lines = &file_lines[block_start..=block_end];
        for (i, line) in lines.iter().enumerate() {
            let header = line.trim();
            if !DOCSTRING_HEADERS.contains(&header) {
                continue;
            }
            let header_indent = leading_ws(line);
            let mut j = i + 1;
            while j < lines.len() && lines[j].trim().is_empty() {
                j += 1;
            }
            if j >= lines.len() {
                continue;
            }
            if j == i + 1 && lines[j].trim_start().starts_with("- ") {
                errors.push(format!(
                    "{}:{}:1: {DOCSTRING_SECTION_ERROR}\n  Missing blank line after '{header}' before list",
                    show_path(path),
                    block_start + i + 1
                ));
            }
            let mut k = j;
            let mut allowed_indents: HashSet<String> = HashSet::from([header_indent.to_string()]);
            let mut prev_list_indent: Option<String> = None;
            let mut prev_was_list_item = false;
            while k < lines.len() {
                let current = lines[k];
                let stripped = current.trim();
                if stripped.is_empty() {
                    prev_was_list_item = false;
                    k += 1;
                    continue;
                }
                if DOCSTRING_HEADERS.contains(&stripped) {
                    break;
                }
                if current.trim_start().starts_with("- ") {
                    let item_indent = leading_ws(current).to_string();
                    if allowed_indents.contains(&item_indent) {
                        prev_list_indent = Some(item_indent);
                        prev_was_list_item = true;
                    } else if prev_was_list_item
                        && prev_list_indent
                            .as_ref()
                            .is_some_and(|prev| item_indent.len() > prev.len())
                    {
                        allowed_indents.insert(item_indent.clone());
                        prev_list_indent = Some(item_indent);
                        prev_was_list_item = true;
                    } else {
                        errors.push(format!(
                            "{}:{}:1: {DOCSTRING_LIST_INDENT_ERROR}\n  Unexpected list indentation in '{header}' section",
                            show_path(path),
                            block_start + k + 1
                        ));
                        prev_list_indent = Some(item_indent);
                        prev_was_list_item = true;
                    }
                } else {
                    prev_was_list_item = false;
                }
                k += 1;
            }
        }
    }
    errors
}

fn leading_ws(line: &str) -> &str {
    let trimmed = line.trim_start();
    &line[..line.len() - trimmed.len()]
}
