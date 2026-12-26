//! Format / sort / docs for Python projects — Python `OnSortRuffFmt*` parity.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use super::{changed, proc};
use crate::markdown::beautify::resolve;

const TOOL_TIMEOUT: Duration = Duration::from_secs(300);
const CLI_SUFFIX: &str = " ꟲᴸᴵ";

pub fn format_and_sort(
    root: &Path,
    folder: &Path,
    include_docs: bool,
    only_changed: bool,
) -> String {
    if !harrix_rslib::py::is_python_project(folder) {
        return format!(
            "❌ {} is not a Python project (no pyproject.toml)",
            folder.display()
        );
    }
    let project = resolve(folder);
    let mut lines = Vec::new();
    let changed = if only_changed {
        let changed = changed::changed_files(&project).map(|files| changed::with_ext(&files, "py"));
        match &changed {
            None => lines.push(
                "⚪ Only changed files: not a Git repository; processing all Python files".into(),
            ),
            Some(files) if files.is_empty() => {
                return "✅ Only changed files: no changed Python files; nothing to do".into();
            }
            Some(files) => {
                lines.push(format!(
                    "🔵 Only changed files: {} Python file(s)",
                    files.len()
                ));
                for path in files {
                    lines.push(format!("  • {}", changed::relative(&project, path)));
                }
            }
        }
        changed
    } else {
        None
    };
    let ruff_targets = match &changed {
        Some(files) => files
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect(),
        None => vec![".".to_string()],
    };

    lines.push("🔵 Format and sort imports".into());
    lines.push(run_venv_ruff(
        folder,
        &["check", "--select", "I", "--fix"],
        &ruff_targets,
    ));
    lines.push(run_venv_ruff(folder, &["format"], &ruff_targets));

    lines.push("🔵 Sort Python code elements".into());
    lines.push(apply(folder, changed.as_deref(), |path| {
        harrix_rslib::py::sort_py_code(path, false)
    }));

    lines.push("🔵 Format Markdown in Python docstrings".into());
    let formatter = harrix_rslib::py::PyDocstringFormatter::default();
    lines.push(apply(folder, changed.as_deref(), |path| {
        formatter.format_file(path)
    }));

    lines.push("🔵 Format with Ruff after docstring updates".into());
    lines.push(run_venv_ruff(folder, &["format"], &ruff_targets));

    if project == resolve(root) {
        lines.push("🔵 Update README List of commands".into());
        lines.push(update_readme_list_of_commands(root));
    }

    if include_docs {
        let config = crate::config::load_app_config(root).unwrap_or(Value::Null);
        let beginning = config
            .get("beginning_of_md_docs")
            .and_then(Value::as_str)
            .unwrap_or("");
        let beginning = apply_personal_data_to_beginning(beginning, config.get("personal_data"));
        if let Some(files) = &changed {
            lines.push("🔵 Generate Markdown documentation (changed files only)".into());
            lines.push(docs_for_files(&project, files, &beginning));
        } else {
            let github_user = config
                .get("github_user")
                .and_then(Value::as_str)
                .unwrap_or("Harrix");
            let folder_name = project
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("project");
            let domain = format!("https://github.com/{github_user}/{folder_name}");
            lines.push("🔵 Generate Markdown documentation".into());
            lines.push(harrix_rslib::py::generate_md_docs(
                folder, &beginning, &domain, false, None, true, true,
            ));
            lines.push("🔵 Format markdown files".into());
            lines.push(crate::markdown::beautify::beautify_markdown_common(
                root, folder, false, false,
            ));
        }
    }

    lines.push("🔵 Remove empty folders".into());
    lines.push(harrix_rslib::file::remove_empty_folders(folder, None, true));
    lines.join("\n")
}

/// Run `func` on `files`, or on every Python file of `folder`, and join what it says.
fn apply(folder: &Path, files: Option<&[PathBuf]>, func: impl Fn(&Path) -> String) -> String {
    let Some(files) = files else {
        return harrix_rslib::file::apply_func(
            folder,
            ".py",
            |path| Ok(func(path).into()),
            None,
            None,
            false,
        );
    };
    let lines: Vec<String> = files
        .iter()
        .map(|path| func(path).trim().to_string())
        .filter(|text| !text.is_empty() && text != "File is not changed.")
        .collect();
    if lines.is_empty() {
        format!("ℹ️ {} file(s) left unchanged.", files.len())
    } else {
        lines.join("\n")
    }
}

/// Rewrite `.g.md` of the changed sources. The rest of `docs` stays.
fn docs_for_files(project: &Path, files: &[PathBuf], beginning: &str) -> String {
    let src = project.join("src");
    let docs = project.join("docs");
    let header = beginning.trim_end_matches('\n');
    let mut lines = Vec::new();
    for file in files {
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        if !file.starts_with(&src) {
            lines.push(format!("⚪ Skip docs for {name} (outside src/)"));
            continue;
        }
        let relative = harrix_rslib::py::docs_g_md_relative_path(file, &src);
        // The generator panics on a file with a syntax error.
        let body = std::panic::catch_unwind(|| {
            harrix_rslib::py::generate_md_docs_content(file, false, None, Some(&relative))
        });
        let Ok(body) = body else {
            lines.push(format!("⚠️ Skip docs for {name}: cannot parse the file"));
            continue;
        };
        if body.trim().is_empty() {
            lines.push(format!("⚪ Skip docs for {name} (empty / no public API)"));
            continue;
        }
        let text = if header.is_empty() {
            body
        } else {
            format!("{header}\n\n{}", body.trim_start())
        };
        let text = harrix_rslib::md::generate_toc_with_links_content(&text);
        let text = harrix_rslib::md::generate_image_captions_content(&text);
        let target = docs.join(&relative);
        let written = target
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&target, text.replace("\r\n", "\n")));
        lines.push(match written {
            Ok(()) => format!("✅ Docs updated: {}", changed::relative(project, &target)),
            Err(err) => format!("❌ Cannot write {}: {err}", target.display()),
        });
    }
    lines.join("\n")
}

fn run_venv_ruff(folder: &Path, prefix: &[&str], targets: &[String]) -> String {
    let python = proc::venv_python(folder);
    if !python.is_file() {
        return format!("❌ Missing {}", python.display());
    }
    let mut args: Vec<String> = prefix.iter().map(|item| (*item).to_string()).collect();
    args.extend(targets.iter().cloned());
    proc::run_venv_module(folder, "ruff", &args, &[], TOOL_TIMEOUT).text
}

fn apply_personal_data_to_beginning(beginning: &str, personal_data: Option<&Value>) -> String {
    let text = beginning;
    if text.trim().is_empty() {
        return text.to_string();
    }
    let personal = personal_data.and_then(Value::as_object);
    let enabled = personal
        .and_then(|map| map.get("enabled"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let author = personal
        .and_then(|map| map.get("author"))
        .and_then(Value::as_str)
        .unwrap_or("noname");
    let author_email = personal
        .and_then(|map| map.get("author_email"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let stripped = text.trim_start_matches('\u{feff}');
    if !stripped.starts_with("---") {
        if !enabled {
            return text.to_string();
        }
        let mut lines = vec!["---".to_string(), format!("author: {author}")];
        if !author_email.is_empty() {
            lines.push(format!("author-email: {author_email}"));
        }
        lines.push("---".into());
        return format!(
            "{}\n{}",
            lines.join("\n"),
            stripped.trim_start_matches('\n')
        );
    }
    let lines: Vec<&str> = stripped.lines().collect();
    let Some(end_idx) = lines.iter().enumerate().skip(1).find_map(|(i, line)| {
        if line.trim() == "---" {
            Some(i)
        } else {
            None
        }
    }) else {
        return text.to_string();
    };
    let mut body_lines: Vec<String> = Vec::new();
    for line in &lines[1..end_idx] {
        let key = line
            .split_once(':')
            .map(|(key, _)| key.trim().to_ascii_lowercase())
            .unwrap_or_default();
        if key == "author" || key == "author-email" {
            continue;
        }
        body_lines.push((*line).to_string());
    }
    if enabled {
        let mut insert_at = 0usize;
        for (i, line) in body_lines.iter().enumerate() {
            if line
                .split_once(':')
                .map(|(key, _)| key.trim().eq_ignore_ascii_case("lang"))
                .unwrap_or(false)
            {
                insert_at = i;
                break;
            }
            insert_at = i + 1;
        }
        let mut personal_lines = vec![format!("author: {author}")];
        if !author_email.is_empty() {
            personal_lines.push(format!("author-email: {author_email}"));
        }
        body_lines.splice(insert_at..insert_at, personal_lines);
    }
    let mut rebuilt = vec!["---".to_string()];
    rebuilt.extend(body_lines);
    rebuilt.push("---".into());
    rebuilt.extend(lines[end_idx + 1..].iter().map(|line| (*line).to_string()));
    let mut result = rebuilt.join("\n");
    if text.ends_with('\n') {
        result.push('\n');
    }
    result
}

fn update_readme_list_of_commands(root: &Path) -> String {
    let catalog = crate::native_catalog::load(root);
    let by_id: std::collections::HashMap<&str, &crate::catalog::CatalogItem> = catalog
        .items
        .iter()
        .map(|item| (item.id.as_str(), item))
        .collect();
    let mut groups: Vec<&crate::native_catalog::MenuGroup> =
        crate::native_catalog::GROUPS.iter().collect();
    groups.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    let mut lines = Vec::new();
    for group in groups {
        lines.push(format!("- **{}**", group.title));
        for item in sorted_group_items(group.ids, &by_id) {
            lines.push(action_line(item, 1));
        }
    }
    for item in sorted_group_items(crate::native_catalog::ROOT, &by_id) {
        lines.push(action_line(item, 0));
    }
    lines.push("- × Exit".into());
    let list_of_menu = lines.join("\n");
    let filename = root.join("README.md");
    harrix_rslib::md::replace_section(&filename, &list_of_menu, Some("## 📋 List of commands"));
    list_of_menu
}

fn sorted_group_items<'a>(
    ids: &[&str],
    by_id: &std::collections::HashMap<&str, &'a crate::catalog::CatalogItem>,
) -> Vec<&'a crate::catalog::CatalogItem> {
    let mut out = Vec::new();
    let mut current = Vec::new();
    for id in ids {
        if *id == "-" {
            current.sort_by(|a: &&crate::catalog::CatalogItem, b| {
                a.title_markdown.cmp(&b.title_markdown)
            });
            out.append(&mut current);
            continue;
        }
        if let Some(item) = by_id.get(id) {
            current.push(*item);
        }
    }
    current.sort_by(|a, b| a.title_markdown.cmp(&b.title_markdown));
    out.append(&mut current);
    out
}

fn action_line(item: &crate::catalog::CatalogItem, level: usize) -> String {
    let mut title = item.title_markdown.clone();
    if item.bold_title {
        title = format!("★ {title}");
    }
    if item.cli_available {
        title.push_str(CLI_SUFFIX);
    }
    let icon = if !item.icon.is_empty() && !item.icon.contains('.') {
        item.icon.as_str()
    } else {
        ""
    };
    if icon.is_empty() {
        format!("{}- {title}", "  ".repeat(level))
    } else {
        format!("{}- {icon} {title}", "  ".repeat(level))
    }
}
