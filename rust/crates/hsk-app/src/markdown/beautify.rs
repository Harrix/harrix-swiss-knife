//! Beautify MD / regenerate `.g.md` — Python `OnBeautifyMd` / `OnRegenerateGMd` parity.

use std::path::{Path, PathBuf};

use gpui_kit::*;

use crate::dev::dialogs::{self, CheckItem, DialogResult};

use crate::files::{cfg_list, show_bg, show_now, start_folder};
use crate::icons_catalog::plain_path;

use super::pick_notes_folder;

pub fn start_beautify(cx: &mut App, root: PathBuf, dark: bool, with_g: bool) {
    if with_g {
        let folders = configured_regenerate_folders(&root);
        if folders.is_empty() {
            let start = start_folder(&root, "path_notes");
            let prompt = "Select note folder";
            crate::path_picker::pick_folder(cx, prompt, start, move |cx, folder| {
                run_selected(cx, root, dark, vec![folder], true);
            });
            return;
        }
        prompt_folder_checks(
            cx,
            dark,
            "Beautify MD and regenerate `.g.md` in …",
            "Select note folders to beautify and regenerate `.g.md`. All folders are checked by default.",
            folders,
            move |cx, selected| run_selected(cx, root, dark, selected, true),
        );
        return;
    }
    let folders = configured_beautify_only_folders(&root);
    if !folders.is_empty() {
        prompt_folder_checks(
            cx,
            dark,
            "Beautify MD in …",
            "Select note folders to beautify (no `.g.md` regenerate). All folders are checked by default.",
            folders,
            move |cx, selected| run_selected(cx, root, dark, selected, false),
        );
        return;
    }
    pick_notes_folder(cx, &root.clone(), dark, move |cx, folder| {
        run_selected(cx, root, dark, vec![folder], false);
    });
}

/// Why a Python project is not processed as notes.
pub fn python_project_note(folder: &Path) -> String {
    format!(
        "❌ {} is a Python project (has pyproject.toml). Use `hsk py ruff-sort-docs` instead.",
        folder.display()
    )
}

fn prompt_folder_checks(
    cx: &mut App,
    dark: bool,
    title: &str,
    prompt: &str,
    folders: Vec<PathBuf>,
    then: impl FnOnce(&mut App, Vec<PathBuf>) + 'static,
) {
    let items = folders
        .iter()
        .map(|path| CheckItem {
            label: path.display().to_string(),
            checked: true,
            disabled: false,
        })
        .collect();
    dialogs::open_checks(cx, dark, title, prompt, items, move |cx, result| {
        let DialogResult::Checks(flags) = result else {
            return;
        };
        let selected: Vec<PathBuf> = folders
            .into_iter()
            .zip(flags)
            .filter(|(_, checked)| *checked)
            .map(|(path, _)| path)
            .collect();
        then(cx, selected);
    });
}

fn run_selected(cx: &mut App, root: PathBuf, dark: bool, selected: Vec<PathBuf>, with_g: bool) {
    let title = if with_g {
        "Beautify MD and regenerate `.g.md` in …"
    } else {
        "Beautify MD in …"
    };
    if selected.is_empty() {
        show_now(cx, dark, title, "❌ No note folders selected.".into());
        return;
    }
    let mut kept = Vec::new();
    let mut notes = Vec::new();
    for path in selected {
        if harrix_rslib::py::is_python_project(&path) {
            notes.push(python_project_note(&path));
            continue;
        }
        if !path.is_dir() {
            notes.push(format!("⚠️ Skip (not a directory): {}", path.display()));
            continue;
        }
        kept.push(path);
    }
    if kept.is_empty() {
        notes.push("❌ No note folders to beautify.".into());
        show_now(cx, dark, title, notes.join("\n"));
        return;
    }
    let prefix = notes.join("\n");
    show_bg(cx, dark, title, move || {
        let mut lines = Vec::new();
        if !prefix.is_empty() {
            lines.push(prefix);
        }
        let total = kept.len();
        for (index, folder) in kept.iter().enumerate() {
            if crate::job_cancel::cancelled() {
                break;
            }
            lines.push(format!(
                "🔵 Starting processing for path ({}/{total}): {}",
                index + 1,
                folder.display()
            ));
            lines.push(beautify_markdown_common(&root, folder, with_g, !with_g));
        }
        if total > 1 {
            lines.push(format!("✅ Finished {total} note folder(s)."));
        }
        lines.join("\n")
    });
}

fn configured_beautify_only_folders(root: &Path) -> Vec<PathBuf> {
    existing_note_folders(root, "paths_notes_beautify_md_only", &[])
}

fn configured_regenerate_folders(root: &Path) -> Vec<PathBuf> {
    let exclude = cfg_list(root, "paths_notes_beautify_md_only")
        .into_iter()
        .filter_map(|entry| PathBuf::from(entry).canonicalize().ok())
        .map(|path| plain_path(&path))
        .collect::<Vec<_>>();
    existing_note_folders(root, "paths_notes", &exclude)
}

fn existing_note_folders(root: &Path, key: &str, exclude: &[PathBuf]) -> Vec<PathBuf> {
    let mut folders = Vec::new();
    let mut seen = Vec::new();
    for entry in cfg_list(root, key) {
        let path = PathBuf::from(&entry);
        let Ok(resolved) = path.canonicalize().map(|path| plain_path(&path)) else {
            continue;
        };
        if exclude.iter().any(|item| item == &resolved) {
            continue;
        }
        if !resolved.is_dir() || harrix_rslib::py::is_python_project(&resolved) {
            continue;
        }
        if seen.iter().any(|item| item == &resolved) {
            continue;
        }
        seen.push(resolved.clone());
        folders.push(resolved);
    }
    folders
}

/// Shared beautify pipeline. `with_g` regenerates summaries and combined dumps.
pub fn beautify_markdown_common(
    root: &Path,
    folder: &Path,
    with_g: bool,
    delete_generated_g_md: bool,
) -> String {
    let mut lines = Vec::new();
    if with_g {
        lines.push("🔵 Delete *.g.md files".into());
        lines.push(harrix_rslib::md::delete_g_md_files_recursively(folder));
    } else if delete_generated_g_md {
        lines.push("🔵 Delete *.g.md files".into());
        lines.push(delete_generated_g_md_files(folder));
    }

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
    lines.push(apply_skip(folder, &skip, |path| {
        harrix_rslib::md::sort_sections(path, true)
    }));

    lines.push("🔵 Sort list entries by date (YAML-controlled)".into());
    lines.push(apply_skip(folder, &skip, |path| {
        harrix_rslib::md::sort_list_by_date(path, true)
    }));

    lines.push("🔵 Generate image captions".into());
    lines.push(apply_skip(folder, &skip, |path| {
        harrix_rslib::md::generate_image_captions(path)
    }));

    lines.push("🔵 Generate TOC".into());
    lines.push(apply_skip(folder, &skip, |path| {
        harrix_rslib::md::generate_toc_with_links(path)
    }));

    if with_g {
        lines.push("🔵 Generate summaries".into());
        lines.push(generate_summaries_under(root, folder));
    }

    lines.push("🔵 Format YAML".into());
    lines.push(apply_skip(folder, &skip, |path| {
        harrix_rslib::md::format_yaml(path)
    }));

    lines.push("🔵 Format Markdown".into());
    let end_of_line = harrix_rslib::dev::get_preferred_end_of_line(folder);
    lines.push(apply_skip(folder, &skip, |path| {
        harrix_rslib::md::format_markdown(path, end_of_line.as_str(), "preserve", 80, true)
    }));

    if with_g {
        lines.push("🔵 Combine MD files".into());
        lines.push(harrix_rslib::md::combine_markdown_files_recursively(
            folder, false,
        ));
    }

    lines.push("🔵 Remove empty folders".into());
    lines.push(harrix_rslib::file::remove_empty_folders(folder, None, true));
    lines.join("\n")
}

pub fn regenerate_g_md(root: &Path, folder: &Path) -> String {
    let mut lines = vec![format!(
        "🔵 Starting processing for path: {}",
        folder.display()
    )];
    lines.push("🔵 Delete *.g.md files".into());
    lines.push(harrix_rslib::md::delete_g_md_files_recursively(folder));
    lines.push("🔵 Generate summaries".into());
    lines.push(generate_summaries_under(root, folder));
    lines.push(format_g_md_files(folder));
    lines.push("🔵 Combine MD files".into());
    lines.push(harrix_rslib::md::combine_markdown_files_recursively(
        folder, false,
    ));
    lines.push(format_g_md_files(folder));
    lines.join("\n")
}

fn format_g_md_files(folder: &Path) -> String {
    let skip = |path: &Path| {
        path.file_name()
            .and_then(|name| name.to_str())
            .is_none_or(|name| !name.ends_with(".g.md"))
    };
    let mut lines = vec!["🔵 Format YAML in *.g.md".into()];
    lines.push(apply_skip(folder, &skip, |path| {
        harrix_rslib::md::format_yaml(path)
    }));
    lines.push("🔵 Format Markdown in *.g.md".into());
    let end_of_line = harrix_rslib::dev::get_preferred_end_of_line(folder);
    lines.push(apply_skip(folder, &skip, |path| {
        harrix_rslib::md::format_markdown(path, end_of_line.as_str(), "preserve", 80, true)
    }));
    lines.join("\n")
}

fn generate_summaries_under(root: &Path, folder: &Path) -> String {
    let folder_resolved = resolve(folder);
    let mut lines = Vec::new();
    for entry in cfg_list(root, "paths_notes_for_summaries") {
        let resolved = resolve(Path::new(&entry));
        if resolved.starts_with(&folder_resolved) {
            lines.push(harrix_rslib::md::generate_summaries(&resolved));
        }
    }
    lines.join("\n")
}

/// Full path without the `\\?\` prefix that `canonicalize` adds on Windows.
pub(crate) fn resolve(path: &Path) -> PathBuf {
    path.canonicalize()
        .map(|path| plain_path(&path))
        .unwrap_or_else(|_| path.to_path_buf())
}

fn apply_skip(
    folder: &Path,
    skip: &dyn Fn(&Path) -> bool,
    mut func: impl FnMut(&Path) -> String,
) -> String {
    harrix_rslib::file::apply_func(
        folder,
        ".md",
        |path| Ok(func(path).into()),
        None,
        None,
        harrix_rslib::file::ApplyFuncOptions {
            skip_file: Some(skip),
            show_progress: false,
        },
    )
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
