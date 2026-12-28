//! Native Markdown tray actions — Python `actions/markdown` parity.

pub(crate) mod beautify;
pub(crate) mod check;
mod combo_field;
mod commit_offer;
pub(crate) mod date_field;
mod geo;
mod geo_dialog;
pub(crate) mod new_note;
mod new_picker;
mod optimize;
mod quotes;
mod template;
pub(crate) mod template_ai;
mod template_flow;
mod template_form;
mod template_records;
mod template_save;

use std::path::{Path, PathBuf};

use gpui_kit::*;

use crate::dialog_parts;
use crate::files::{cfg_list, pick_listed_folder, show_bg, show_now, start_folder};
use crate::icons_catalog::plain_path;
use crate::path_picker::{self, Filters, PathRequest};
use crate::text_result::{prompt_labeled, prompt_line, show_instructions};

const MARKDOWN_FILTERS: Filters = &[("Markdown", "*.md"), ("All Files", "*.*")];

/// Run one Markdown catalog action. Returns `false` when `action_id` is not Markdown.
pub fn run(cx: &mut App, action_id: &str) -> bool {
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return false;
    };
    let root = plain_path(&harrix_rslib::dev::get_project_root_from(
        globals.project_root(),
    ));
    let dark = globals.dark();
    match action_id {
        "OnNewMarkdown" => new_picker::open(cx, root, dark),
        "OnIncreaseHeadingLevelContent" => prompt_heading(cx, dark, true),
        "OnDecreaseHeadingLevelContent" => prompt_heading(cx, dark, false),
        "OnGetListMoviesBooks" => prompt_movies_books(cx, dark),
        "OnAppendYamlTag" => {
            pick_notes_folder(cx, &root, dark, move |cx, folder| {
                ask_yaml_tag(cx, dark, folder);
            });
        }
        "OnBeautifyMd" => beautify::start_beautify(cx, root, dark, false),
        "OnBeautifyMdAndRegenerateGMd" => beautify::start_beautify(cx, root, dark, true),
        "OnRegenerateGMd" => {
            const TITLE: &str = "Regenerate `.g.md` in …";
            pick_notes_folder(cx, &root.clone(), dark, move |cx, folder| {
                if harrix_rslib::py::is_python_project(&folder) {
                    show_now(cx, dark, TITLE, beautify::python_project_note(&folder));
                    return;
                }
                show_bg(cx, dark, TITLE, move || {
                    beautify::regenerate_g_md(&root, &folder)
                });
            });
        }
        "OnCheckMd" => {
            pick_notes_folder(cx, &root, dark, move |cx, folder| {
                check::prompt_rules(cx, dark, folder);
            });
        }
        "OnMoveMdIntoNamedFolders" => {
            show_instructions(cx, dark, MOVE_TITLE, MOVE_INSTRUCTIONS, move |cx| {
                pick_notes_folder(cx, &root, dark, move |cx, folder| {
                    start_move_named(cx, dark, folder);
                });
            });
        }
        "OnDownloadAndReplaceImages" => {
            let start = start_folder(&root, "path_articles");
            let prompt = "Select folder with Markdown files";
            path_picker::pick_folder(cx, prompt, start, move |cx, folder| {
                show_bg(cx, dark, "Download images in …", move || {
                    download_images(&folder)
                });
            });
        }
        "OnFixMdWithQuotes" => {
            const TITLE: &str = "Fix MD with quotes in …";
            show_instructions(cx, dark, TITLE, QUOTES_INSTRUCTIONS, move |cx| {
                let start = start_folder(&root, "path_quotes");
                let prompt = "Select folder with quotes";
                path_picker::pick_folder(cx, prompt, start, move |cx, folder| {
                    show_bg(cx, dark, TITLE, move || fix_quotes(&folder));
                });
            });
        }
        "OnGenerateShortNoteTocWithLinks" => {
            let start = start_folder(&root, "path_articles");
            pick_markdown_file(cx, start, move |cx, filename| {
                let title = "Generate a short version with only TOC in …";
                show_bg(cx, dark, title, move || {
                    harrix_rslib::md::generate_short_note_toc_with_links(&filename)
                });
            });
        }
        "OnGetSetVariablesFromYaml" => {
            pick_notes_folder(cx, &root, dark, move |cx, folder| {
                show_bg(cx, dark, "Get set variables from YAML in …", move || {
                    yaml_variables(&folder)
                });
            });
        }
        "OnOptimizeImagesInMd" => optimize::start_optimize_in_md(cx, root, dark),
        "OnOptimizeSelectedImages" => optimize::start_optimize_selected(cx, root, dark),
        "OnSortSections" => {
            let start = start_folder(&root, "path_notes");
            pick_markdown_file(cx, start, move |cx, filename| {
                show_bg(cx, dark, "Sort sections in …", move || {
                    let sections = harrix_rslib::md::sort_sections(&filename, false);
                    let dates = harrix_rslib::md::sort_list_by_date(&filename, true);
                    format!("{sections}\n{dates}")
                });
            });
        }
        _ => return false,
    }
    true
}

const HEADING_DEFAULT: &str = "# Title\n\nText\n\n## Subtitle\n\nText";
const MOVIES_DEFAULT: &str = "### Song of the Sea: 8.5\n\n- **Original or English title:** Song of the Sea\n- **Date watching:** 2019-10-28\n- **Kinopoisk:** <https://www.kinopoisk.ru/film/714248/>\n- **IMDb:** <https://www.imdb.com/title/tt1865505/>\n- **Review:** A beautiful cartoon that needs to be shown to children.\n\n### Red Turtle: 9\n\n- **Original or English title:** La tortue rouge\n- **Date watching:** 2019-10-12\n- **Kinopoisk:** <https://www.kinopoisk.ru/film/879827/>\n- **IMDb:** <https://www.imdb.com/title/tt3666024/>\n- **Review:** Beautiful meditative cartoon.";
const MOVE_TITLE: &str = "Move MD into named folders in …";
const MOVE_INSTRUCTIONS: &str = "Move Markdown notes into same-named subfolders (one note — one folder).\n\nNotes already in the correct layout (e.g. `Python/Python.md`) are left unchanged.\nFlat notes (e.g. `Math/Numbers.md`) are moved to `Math/Numbers/Numbers.md`.\nFiles with the `.g.md` extension are skipped.";
const QUOTES_INSTRUCTIONS: &str = r"Given a file like `C:/test/Name-Surname/Title-of-book.md` with content:

````markdown
# Title of book

Line 1.

Line 2.

---

Line 3.

Line 4.

-- Modified title of book

````

After processing:

````markdown
# Title of book

> Line 1.
>
> Line 2.
>
> -- _Name Surname, Title of book_

---

> Line 3.
>
> Line 4.
>
> -- _Name Surname, Modified title of book_

````";

fn prompt_heading(cx: &mut App, dark: bool, increase: bool) {
    let title = if increase {
        "Heading level: Increase…"
    } else {
        "Heading level: Decrease…"
    };
    prompt_markdown(cx, dark, HEADING_DEFAULT, move |cx, text| {
        let out = if increase {
            harrix_rslib::md::increase_heading_level_content(&text)
        } else {
            harrix_rslib::md::decrease_heading_level_content(&text)
        };
        show_now(cx, dark, title, out);
    });
}

fn prompt_movies_books(cx: &mut App, dark: bool) {
    prompt_markdown(cx, dark, MOVIES_DEFAULT, move |cx, text| {
        let title = "Get a list of movies, books for web…";
        show_now(cx, dark, title, movies_books_list(&text));
    });
}

fn prompt_markdown(
    cx: &mut App,
    dark: bool,
    initial: &str,
    then: impl FnOnce(&mut App, String) + 'static,
) {
    let label = "Input Markdown content";
    prompt_labeled(cx, dark, "Markdown content", label, initial, then);
}

fn ask_yaml_tag(cx: &mut App, dark: bool, folder: PathBuf) {
    let label = "Enter the YAML tag key:";
    prompt_line(cx, dark, "YAML Tag Key", label, "author", move |cx, key| {
        let key = key.trim().to_string();
        if key.is_empty() {
            return;
        }
        let label = "Enter the YAML tag value:";
        prompt_line(cx, dark, "YAML Tag Value", label, "", move |cx, value| {
            show_bg(cx, dark, "Append YAML tag in …", move || {
                let report = harrix_rslib::file::apply_func(
                    &folder,
                    ".md",
                    |path| Ok(harrix_rslib::md::append_yaml_tag(path, &key, &value).into()),
                    None,
                    None,
                    false,
                );
                format!(
                    "🔵 Starting processing for path: {}\n{report}",
                    folder.display()
                )
            });
        });
    });
}

fn pick_markdown_file(
    cx: &mut App,
    start: PathBuf,
    then: impl FnOnce(&mut App, PathBuf) + 'static,
) {
    let request = PathRequest {
        title: "Open Markdown file".into(),
        start,
        filters: MARKDOWN_FILTERS,
        ..Default::default()
    };
    path_picker::ask_path(cx, request, move |cx, path| {
        if let Some(path) = path {
            then(cx, path);
        }
    });
}

fn fix_quotes(folder: &Path) -> String {
    harrix_rslib::file::apply_func(
        folder,
        ".md",
        |path| {
            Ok(harrix_rslib::md::generate_author_book(path)
                .unwrap_or_else(|| format!("skipped {}", path.display()))
                .into())
        },
        None,
        None,
        false,
    )
}

fn movies_books_list(content: &str) -> String {
    let start = if content.contains("### ") {
        "### "
    } else {
        "## "
    };
    let mut result = String::new();
    let mut count = 0usize;
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix(start) {
            result.push_str("- ");
            result.push_str(rest.trim());
            result.push('\n');
            count += 1;
        }
    }
    format!("{result}\nCount: {count}")
}

fn yaml_variables(folder: &Path) -> String {
    let variables = harrix_rslib::md::get_set_variables_from_yaml(folder);
    let mut lines = vec![format!("🔵 Processing folder: {}", folder.display())];
    if variables.is_empty() {
        lines.push("ℹ️ No variables found in YAML frontmatter.".into());
        return lines.join("\n");
    }
    lines.push(format!(
        "\n✅ Found {} unique variable(s):\n",
        variables.len()
    ));
    for variable in variables {
        lines.push(format!("  - {variable}"));
    }
    lines.join("\n")
}

fn download_images(folder: &Path) -> String {
    let mut files = Vec::new();
    rglob_md(folder, true, &mut files);
    files.sort();
    if files.is_empty() {
        return format!("❌ No Markdown files in {}", folder.display());
    }
    let mut messages = Vec::new();
    for path in files {
        if crate::job_cancel::cancelled() {
            break;
        }
        messages.push(harrix_rslib::md::download_and_replace_images(&path));
    }
    summarize_changes(messages, "File is not changed.")
}

/// Keep messages about changes and count the files that stay the same.
fn summarize_changes(messages: Vec<String>, unchanged: &str) -> String {
    let total = messages.len();
    let mut lines: Vec<String> = messages
        .into_iter()
        .filter(|message| message != unchanged)
        .collect();
    let same = total - lines.len();
    if same > 0 {
        lines.push(format!("ℹ️ {same} file(s) not changed."));
    }
    lines.join("\n")
}

struct MovePlan {
    folder: PathBuf,
    moves: Vec<(PathBuf, PathBuf, bool)>,
    conflicts: Vec<(PathBuf, PathBuf)>,
    already_ok: usize,
    g_md: usize,
    skipped_conflicts: usize,
    lines: Vec<String>,
}

fn start_move_named(cx: &mut App, dark: bool, folder: PathBuf) {
    let (to_move, conflicts, already_ok, g_md) = scan_named_moves(&folder);
    let plan = MovePlan {
        folder,
        moves: to_move
            .into_iter()
            .map(|(source, target)| (source, target, false))
            .collect(),
        conflicts,
        already_ok,
        g_md,
        skipped_conflicts: 0,
        lines: Vec::new(),
    };
    ask_next_conflict(cx, dark, plan);
}

fn scan_named_moves(
    folder: &Path,
) -> (
    Vec<(PathBuf, PathBuf)>,
    Vec<(PathBuf, PathBuf)>,
    usize,
    usize,
) {
    let mut files = Vec::new();
    rglob_md(folder, true, &mut files);
    files.sort();
    let mut to_move = Vec::new();
    let mut conflicts = Vec::new();
    let mut already_ok = 0usize;
    let mut g_md = 0usize;
    for path in files {
        if is_g_md(&path) {
            g_md += 1;
            continue;
        }
        if harrix_rslib::md::is_note_in_named_folder(&path) {
            already_ok += 1;
            continue;
        }
        let Some(parent) = path.parent() else {
            continue;
        };
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let target = harrix_rslib::md::named_note_md_path(parent, stem);
        if target.exists() && target.canonicalize().ok() != path.canonicalize().ok() {
            conflicts.push((path, target));
        } else {
            to_move.push((path, target));
        }
    }
    (to_move, conflicts, already_ok, g_md)
}

fn ask_next_conflict(cx: &mut App, dark: bool, plan: MovePlan) {
    if plan.conflicts.is_empty() {
        finish_move_named(cx, dark, plan);
        return;
    }
    let mut plan = plan;
    let (source, target) = plan.conflicts.remove(0);
    let message = format!(
        "Target already exists:\n{}\n\nOverwrite with:\n{}?",
        target.display(),
        source.display()
    );
    let buttons = dialog_parts::YES_NO;
    dialog_parts::open_question(
        cx,
        dark,
        "File already exists",
        &message,
        buttons,
        move |cx, yes| {
            if yes {
                plan.moves.push((source, target, true));
            } else {
                plan.skipped_conflicts += 1;
                let rel = source.strip_prefix(&plan.folder).unwrap_or(&source);
                plan.lines
                    .push(format!("⏭️ Skipped (conflict): {}", rel.display()));
            }
            ask_next_conflict(cx, dark, plan);
        },
    );
}

fn finish_move_named(cx: &mut App, dark: bool, plan: MovePlan) {
    let mut header = vec![
        format!("🔵 Folder: {}", plan.folder.display()),
        format!("🔢 Already in named folders: {}", plan.already_ok),
        format!("🔢 Skipped .g.md files: {}", plan.g_md),
    ];
    if plan.skipped_conflicts > 0 {
        header.push(format!("🔢 Skipped conflicts: {}", plan.skipped_conflicts));
    }
    header.extend(plan.lines);
    if plan.moves.is_empty() {
        header.push("✅ Nothing to move.".into());
        show_now(cx, dark, MOVE_TITLE, header.join("\n"));
        return;
    }
    header.push(format!("🔢 To move: {}", plan.moves.len()));
    let prefix = header.join("\n");
    show_bg(cx, dark, MOVE_TITLE, move || {
        let mut lines = vec![prefix];
        let mut moved = 0usize;
        let mut errors = 0usize;
        for (source, target, overwrite) in plan.moves {
            let rel_source = source
                .strip_prefix(&plan.folder)
                .unwrap_or(&source)
                .display()
                .to_string();
            let rel_target = target
                .strip_prefix(&plan.folder)
                .unwrap_or(&target)
                .display()
                .to_string();
            if let Some(parent) = target.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            // `rename` replaces the old note, so it must be allowed explicitly.
            let result = if target.exists() && !overwrite {
                Err(std::io::Error::other("the target already exists"))
            } else {
                std::fs::rename(&source, &target)
            };
            match result {
                Ok(()) => {
                    lines.push(format!("✅ Moved: {rel_source} → {rel_target}"));
                    moved += 1;
                }
                Err(err) => {
                    lines.push(format!("❌ Failed: {rel_source} → {rel_target}: {err}"));
                    errors += 1;
                }
            }
        }
        lines.push(format!("\n🔢 Moved: {moved}"));
        if errors > 0 {
            lines.push(format!("🔢 Errors: {errors}"));
        }
        lines.push(format!("🔢 Already OK: {}", plan.already_ok));
        lines.push(format!("🔢 Skipped .g.md: {}", plan.g_md));
        if plan.skipped_conflicts > 0 {
            lines.push(format!("🔢 Skipped conflicts: {}", plan.skipped_conflicts));
        }
        lines.join("\n")
    });
}

/// Choose a folder from `paths_notes`, or any other one that starts in `path_notes`.
fn pick_notes_folder(
    cx: &mut App,
    root: &Path,
    dark: bool,
    then: impl FnOnce(&mut App, PathBuf) + 'static,
) {
    let folders = cfg_list(root, "paths_notes");
    let start = start_folder(root, "path_notes");
    pick_listed_folder(cx, dark, folders, start, then);
}

fn is_g_md(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.ends_with(".g.md"))
}

fn rglob_md(folder: &Path, include_g_md: bool, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            rglob_md(&path, include_g_md, out);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("md")
            && (include_g_md || !is_g_md(&path))
        {
            out.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{movies_books_list, summarize_changes};
    use core::prelude::v1::test;

    #[test]
    fn movies_list_counts_headings() {
        assert_eq!(
            movies_books_list("### A: 8\n\ntext\n\n### B: 9"),
            "- A: 8\n- B: 9\n\nCount: 2"
        );
        assert_eq!(movies_books_list("## A\n"), "- A\n\nCount: 1");
    }

    #[test]
    fn unchanged_files_become_one_line() {
        let messages = vec!["same".to_string(), "✅ a".into(), "same".into()];
        assert_eq!(
            summarize_changes(messages, "same"),
            "✅ a\nℹ️ 2 file(s) not changed."
        );
    }
}
