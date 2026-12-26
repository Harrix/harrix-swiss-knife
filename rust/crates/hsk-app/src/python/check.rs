//! Harrix PY / Full PY checks — Python `OnHarrixCheckPython` / `OnCheckPythonProject` parity.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use harrix_rslib::md_check::MdChecker;
use serde_json::Value;

use super::changed::{self, relative};
use super::proc;
use crate::markdown::beautify::resolve;

const CHECK_TIMEOUT: Duration = Duration::from_secs(600);
const DOCSTRING_HEADERS: &[&str] = &["Args:", "Raises:", "Returns:", "Yields:"];
const DOCSTRING_SECTION_ERROR: &str = "HSKPYDOC001";
const DOCSTRING_LIST_INDENT_ERROR: &str = "HSKPYDOC002";

/// Harrix PY check of a project, or only of its changed files.
pub fn harrix_check_python(folder: &Path, only_changed: bool) -> String {
    if !only_changed {
        return harrix_check(folder, None).0;
    }
    let folder = resolve(folder);
    let Some(files) = changed::changed_files(&folder) else {
        let (text, _) = harrix_check(&folder, None);
        return format!("⚪ Only changed files: not a Git repository; checking all files\n{text}");
    };
    let files = changed::with_ext(&files, "py");
    if files.is_empty() {
        return "✅ Only changed files: no changed Python files; nothing to do".into();
    }
    let mut lines = Vec::new();
    list_files(&mut lines, &folder, &files, "Python file(s)");
    lines.push(harrix_check(&folder, Some(&files)).0);
    lines.join("\n")
}

/// Harrix rules for all Python files of `folder` or for `files`: report and error count.
fn harrix_check(folder: &Path, files: Option<&[PathBuf]>) -> (String, usize) {
    let checker = harrix_rslib::py_check::PyChecker::new(None);
    let mut errors = Vec::new();
    let py_files = match files {
        Some(files) => {
            for path in files {
                errors.extend(checker.check(path, None, None));
            }
            files.to_vec()
        }
        None => {
            errors.extend(harrix_rslib::file::check_func(
                folder,
                ".py",
                |path| Ok(checker.check(path, None, None)),
                false,
            ));
            iter_python_files(folder)
        }
    };
    for py_file in &py_files {
        errors.extend(check_docstring_section_blank_line_before_list(py_file));
    }
    let mut lines =
        vec!["🔵 Starting docstring Markdown check (incl. private, locations in .py)".into()];
    errors.extend(match files {
        Some(files) => {
            harrix_rslib::py::check_python_files_docstring_markdown_errors(folder, files, true)
        }
        None => harrix_rslib::py::check_python_docstring_markdown_errors(folder, true, false),
    });
    lines.push(format_harrix_errors(folder, &errors));
    (lines.join("\n"), errors.len())
}

/// What the checks of one project look at. `None` means everything.
#[derive(Default)]
struct Scope {
    py: Option<Vec<PathBuf>>,
    md: Option<Vec<PathBuf>>,
    pytest: Option<Vec<PathBuf>>,
}

impl Scope {
    /// Scope of the changed files. Says in `lines` what will be checked.
    fn only_changed(project: &Path, lines: &mut Vec<String>) -> Self {
        let Some(files) = changed::changed_files(project) else {
            lines.push("⚪ Only changed files: not a Git repository; running full checks".into());
            return Self::default();
        };
        let py_files = changed::with_ext(&files, "py");
        let mut md_files = changed::with_ext(&files, "md");
        md_files.retain(|path| {
            path.strip_prefix(project)
                .is_ok_and(|rel| !harrix_rslib::file::should_ignore_path(rel, None, true))
        });
        let pytest = if changed::force_full_pytest(&files) {
            None
        } else {
            Some(changed::pytest_paths(project, &py_files))
        };
        let py = if changed::force_full_tools(&files) {
            lines.push("🔵 Only changed files: config changed, full ty, ruff and Harrix PY".into());
            None
        } else {
            list_files(lines, project, &py_files, "Python file(s)");
            Some(py_files)
        };
        match &pytest {
            None => lines.push("🔵 Only changed files: pytest config changed, full suite".into()),
            Some(paths) => list_files(lines, project, paths, "pytest path(s)"),
        }
        list_files(lines, project, &md_files, "Markdown file(s)");
        Self {
            py,
            md: Some(md_files),
            pytest,
        }
    }
}

fn list_files(lines: &mut Vec<String>, folder: &Path, files: &[PathBuf], what: &str) {
    lines.push(format!("🔵 Only changed files: {} {what}", files.len()));
    lines.extend(
        files
            .iter()
            .map(|path| format!("  • {}", relative(folder, path))),
    );
}

/// Full project check, optionally limited to changed files.
pub fn check_python_project(folder: &Path, only_changed: bool) -> String {
    let project = resolve(folder);
    if !project.is_dir() {
        return format!("❌ Not a directory: {}", project.display());
    }
    let name = project_name(&project);
    let mut lines = vec![format!("=== {name} ({}) ===", project.display())];
    let scope = if only_changed {
        Scope::only_changed(&project, &mut lines)
    } else {
        Scope::default()
    };
    let failures = check_single_project(&project, &scope, &mut lines);
    lines.push(if failures.is_empty() {
        format!("\n✅ All checks passed for {name}.")
    } else {
        format!("\n❌ Checks failed for {name}: {}", failures.join(", "))
    });
    lines.join("\n")
}

/// Full checks of every project from `paths_python_projects`.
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
    let mut projects = Vec::new();
    for path in raw.iter().filter_map(Value::as_str) {
        // Collected by components: a missing folder keeps the slashes of the config otherwise.
        let path = resolve(&Path::new(path).components().collect::<PathBuf>());
        if path.is_dir() {
            projects.push(path);
        } else {
            lines.push(format!("⚠️ Skip (not a directory): {}", path.display()));
        }
    }
    if projects.is_empty() {
        save_py_check_all_passed(root, false);
        lines.push("❌ No valid project paths in paths_python_projects.".into());
        return lines.join("\n");
    }

    let mut failed = Vec::new();
    for project in &projects {
        let name = project_name(project);
        lines.push(format!("\n=== {name} ({}) ===", project.display()));
        let failures = check_single_project(project, &Scope::default(), &mut lines);
        // A cancelled run says nothing about the projects.
        if crate::job_cancel::cancelled() {
            return lines.join("\n");
        }
        if !failures.is_empty() {
            failed.push(format!("- {name}: {}", failures.join(", ")));
        }
    }
    save_py_check_all_passed(root, failed.is_empty());
    if failed.is_empty() {
        let total = projects.len();
        lines.push(format!(
            "\n✅ All projects passed all checks ({total}/{total})."
        ));
    } else {
        lines.push(format!(
            "\n❌ Checks failed in {} project(s):",
            failed.len()
        ));
        lines.extend(failed);
    }
    lines.join("\n")
}

fn project_name(project: &Path) -> String {
    project
        .file_name()
        .map_or_else(|| "project".into(), |name| name.to_string_lossy().into())
}

/// Run ty, ruff, pytest and both Harrix checks. Returns the names of the failed ones.
fn check_single_project(project: &Path, scope: &Scope, lines: &mut Vec<String>) -> Vec<String> {
    let name = project_name(project);
    let mut failures = Vec::new();
    for (tool, args) in [("ty", "check"), ("ruff", "check"), ("pytest", "")] {
        if crate::job_cancel::cancelled() {
            return failures;
        }
        let label = format!("{tool} {args}").trim().to_string();
        let mut module_args: Vec<String> = args.split_whitespace().map(ToOwned::to_owned).collect();
        let files = if tool == "pytest" {
            &scope.pytest
        } else {
            &scope.py
        };
        if let Some(files) = files {
            if files.is_empty() {
                lines.push(format!("⚪ [{name}] {label}: skipped (nothing to check)"));
                continue;
            }
            module_args.extend(files.iter().map(|path| relative(project, path)));
        }
        lines.push(format!("🔵 [{name}] {label}"));
        let extra_env: &[(&str, &str)] = if tool == "pytest" {
            &[
                ("QT_QPA_PLATFORM", "offscreen:size=1920x1080"),
                ("HSK_MUTE_SOUNDS", "1"),
            ]
        } else {
            &[]
        };
        let result = proc::run_venv_module(project, tool, &module_args, extra_env, CHECK_TIMEOUT);
        if !result.text.trim().is_empty() {
            lines.push(result.text);
        }
        verdict(lines, &mut failures, &label, result.ok);
    }
    if crate::job_cancel::cancelled() {
        return failures;
    }

    let label = "Harrix python check";
    if scope.py.as_ref().is_some_and(Vec::is_empty) {
        lines.push(format!("⚪ [{name}] {label}: skipped (nothing to check)"));
    } else {
        lines.push(format!("🔵 [{name}] {label}"));
        let (text, errors) = harrix_check(project, scope.py.as_deref());
        lines.push(text);
        verdict(lines, &mut failures, label, errors == 0);
    }

    let label = "Harrix markdown check";
    if scope.md.as_ref().is_some_and(Vec::is_empty) {
        lines.push(format!("⚪ [{name}] {label}: skipped (nothing to check)"));
    } else {
        lines.push(format!("🔵 [{name}] {label}"));
        let checker = MdChecker::new(Some(project));
        let files = scope
            .md
            .clone()
            .unwrap_or_else(|| checker.find_markdown_files(project, None));
        let (text, errors) =
            crate::markdown::check::check_files(&checker, project, &files, &checker.all_rules);
        lines.push(text);
        verdict(lines, &mut failures, label, errors == 0);
    }
    failures
}

fn verdict(lines: &mut Vec<String>, failures: &mut Vec<String>, label: &str, passed: bool) {
    if passed {
        lines.push(format!("✅ {label} passed"));
    } else {
        lines.push(format!("❌ {label} failed"));
        failures.push(label.to_string());
    }
}

fn format_harrix_errors(folder: &Path, errors: &[String]) -> String {
    if errors.is_empty() {
        return format!("✅ There are no errors in {}.", folder.display());
    }
    format!(
        "{}\n\n🔢 Count errors = {}",
        errors.join("\n\n"),
        errors.len()
    )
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
    let folder = resolve(folder);
    let mut out = Vec::new();
    collect_py(&folder, &folder, &mut out);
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
                path.display()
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
                    path.display(),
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
                            path.display(),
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
