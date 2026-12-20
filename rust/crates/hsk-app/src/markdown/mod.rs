//! Native Markdown tray actions — Python `actions/markdown` parity.

pub(crate) mod beautify;
mod check;
mod optimize;

use std::path::{Path, PathBuf};

use gpui_kit::*;
use serde_json::Value;

use crate::dev::dialogs::{self, ChoiceItem, DialogResult};

/// Run one Markdown catalog action. Returns `false` when `action_id` is not Markdown.
pub fn run(cx: &mut App, action_id: &str) -> bool {
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return false;
    };
    let root = harrix_rslib::dev::get_project_root_from(globals.project_root());
    let dark = globals.dark();
    match action_id {
        "OnNewMarkdown" => {
            prompt_new_markdown(cx, root, dark);
            true
        }
        "OnIncreaseHeadingLevelContent" => {
            prompt_heading(cx, dark, true);
            true
        }
        "OnDecreaseHeadingLevelContent" => {
            prompt_heading(cx, dark, false);
            true
        }
        "OnGetListMoviesBooks" => {
            prompt_movies_books(cx, dark);
            true
        }
        "OnAppendYamlTag" => {
            pick_notes_folder(cx, root, dark, move |cx, folder| {
                crate::text_result::prompt_text(
                    cx,
                    dark,
                    "YAML Tag Key",
                    "author",
                    move |cx, key| {
                        let key = key.trim().to_string();
                        if key.is_empty() {
                            return;
                        }
                        crate::text_result::prompt_text(
                            cx,
                            dark,
                            "YAML Tag Value",
                            "",
                            move |cx, value| {
                                show_bg(cx, dark, "Append YAML tag in …", move || {
                                    harrix_rslib::file::apply_func(
                                        &folder,
                                        ".md",
                                        |path| {
                                            Ok(harrix_rslib::md::append_yaml_tag(
                                                path, &key, &value,
                                            )
                                            .into())
                                        },
                                        None,
                                        None,
                                        false,
                                    )
                                });
                            },
                        );
                    },
                );
            });
            true
        }
        "OnBeautifyMd" => {
            beautify::start_beautify(cx, root, dark, false);
            true
        }
        "OnBeautifyMdAndRegenerateGMd" => {
            beautify::start_beautify(cx, root, dark, true);
            true
        }
        "OnRegenerateGMd" => {
            pick_notes_folder(cx, root.clone(), dark, move |cx, folder| {
                if reject_python_project(cx, dark, &folder) {
                    return;
                }
                let root = root.clone();
                show_bg(cx, dark, "Regenerate `.g.md` in …", move || {
                    beautify::regenerate_g_md(&root, &folder)
                });
            });
            true
        }
        "OnCheckMd" => {
            pick_notes_folder(cx, root, dark, move |cx, folder| {
                check::prompt_rules(cx, dark, folder);
            });
            true
        }
        "OnMoveMdIntoNamedFolders" => {
            show_now(
                cx,
                dark,
                "Move MD into named folders in …",
                MOVE_INSTRUCTIONS.into(),
            );
            pick_notes_folder(cx, root, dark, move |cx, folder| {
                start_move_named(cx, dark, folder);
            });
            true
        }
        "OnDownloadAndReplaceImages" => {
            dialogs::pick_folder(
                cx,
                "Select folder with Markdown files",
                move |cx, folder| {
                    let Some(folder) = folder else {
                        return;
                    };
                    show_bg(cx, dark, "Download images in …", move || {
                        download_images(&folder)
                    });
                },
            );
            true
        }
        "OnFixMdWithQuotes" => {
            show_now(
                cx,
                dark,
                "Fix MD with quotes in …",
                QUOTES_INSTRUCTIONS.into(),
            );
            dialogs::pick_folder(cx, "Select folder with quotes", move |cx, folder| {
                let Some(folder) = folder else {
                    return;
                };
                show_bg(cx, dark, "Fix MD with quotes in …", move || {
                    harrix_rslib::file::apply_func(
                        &folder,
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
                });
            });
            true
        }
        "OnGenerateShortNoteTocWithLinks" => {
            dialogs::pick_file(cx, "Open Markdown file", move |cx, filename| {
                let Some(filename) = filename else {
                    return;
                };
                show_bg(
                    cx,
                    dark,
                    "Generate a short version with only TOC in …",
                    move || harrix_rslib::md::generate_short_note_toc_with_links(&filename),
                );
            });
            true
        }
        "OnGetSetVariablesFromYaml" => {
            pick_notes_folder(cx, root, dark, move |cx, folder| {
                show_bg(cx, dark, "Get set variables from YAML in …", move || {
                    yaml_variables(&folder)
                });
            });
            true
        }
        "OnOptimizeImagesInMd" => {
            optimize::start_optimize_in_md(cx, root, dark);
            true
        }
        "OnOptimizeSelectedImages" => {
            optimize::start_optimize_selected(cx, root, dark);
            true
        }
        "OnSortSections" => {
            dialogs::pick_file(cx, "Open Markdown file", move |cx, filename| {
                let Some(filename) = filename else {
                    return;
                };
                show_bg(cx, dark, "Sort sections in …", move || {
                    let sections = harrix_rslib::md::sort_sections(&filename, false);
                    let dates = harrix_rslib::md::sort_list_by_date(&filename, true);
                    format!("{sections}\n{dates}")
                });
            });
            true
        }
        _ => false,
    }
}

const HEADING_DEFAULT: &str = "# Title\n\nText\n\n## Subtitle\n\nText";
const MOVIES_DEFAULT: &str = "### Song of the Sea: 8.5\n\n- **Original or English title:** Song of the Sea\n- **Date watching:** 2019-10-28\n- **Kinopoisk:** <https://www.kinopoisk.ru/film/714248/>\n- **IMDb:** <https://www.imdb.com/title/tt1865505/>\n- **Review:** A beautiful cartoon that needs to be shown to children.\n\n### Red Turtle: 9\n\n- **Original or English title:** La tortue rouge\n- **Date watching:** 2019-10-12\n- **Kinopoisk:** <https://www.kinopoisk.ru/film/879827/>\n- **IMDb:** <https://www.imdb.com/title/tt3666024/>\n- **Review:** Beautiful meditative cartoon.";
const MOVE_INSTRUCTIONS: &str = "Move Markdown notes into same-named subfolders (one note — one folder).\n\nNotes already in the correct layout (e.g. `Python/Python.md`) are left unchanged.\nFlat notes (e.g. `Math/Numbers.md`) are moved to `Math/Numbers/Numbers.md`.\nFiles with the `.g.md` extension are skipped.";
const QUOTES_INSTRUCTIONS: &str = "Given a file like `C:/test/Name-Surname/Title-of-book.md`, quotes are rewritten as blockquotes with `-- _Name Surname, Title of book_`.";

fn prompt_new_markdown(cx: &mut App, root: PathBuf, dark: bool) {
    let (_, choices) = crate::quick_launcher::load_markdown_choices(&root);
    let items = choices
        .iter()
        .map(|choice| ChoiceItem {
            label: format!("{} {}", choice.icon, choice.title),
            description: String::new(),
        })
        .collect();
    dialogs::open_choice(
        cx,
        dark,
        "New Markdown…",
        "Choose which Markdown file to create:",
        items,
        move |cx, result| {
            let DialogResult::Choice(index) = result else {
                return;
            };
            let Some(choice) = choices.get(index) else {
                return;
            };
            crate::markdown_choice::run(
                cx,
                root.clone(),
                dark,
                choice.title.clone(),
                choice.ai_screenshot,
            );
        },
    );
}

fn prompt_heading(cx: &mut App, dark: bool, increase: bool) {
    let title = if increase {
        "Heading level: Increase…"
    } else {
        "Heading level: Decrease…"
    };
    crate::text_result::prompt_text(cx, dark, title, HEADING_DEFAULT, move |cx, text| {
        if text.trim().is_empty() {
            return;
        }
        let out = if increase {
            harrix_rslib::md::increase_heading_level_content(&text)
        } else {
            harrix_rslib::md::decrease_heading_level_content(&text)
        };
        show_now(cx, dark, title, out);
    });
}

fn prompt_movies_books(cx: &mut App, dark: bool) {
    crate::text_result::prompt_text(
        cx,
        dark,
        "Get a list of movies, books for web…",
        MOVIES_DEFAULT,
        move |cx, text| {
            if text.trim().is_empty() {
                return;
            }
            show_now(
                cx,
                dark,
                "Get a list of movies, books for web…",
                movies_books_list(&text),
            );
        },
    );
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
    if variables.is_empty() {
        return "ℹ️ No variables found in YAML frontmatter.".into();
    }
    let mut lines = vec![
        format!("🔵 Processing folder: {}", folder.display()),
        format!("\n✅ Found {} unique variable(s):\n", variables.len()),
    ];
    for variable in variables {
        lines.push(format!("  - {variable}"));
    }
    lines.join("\n")
}

fn download_images(folder: &Path) -> String {
    let mut files = Vec::new();
    rglob_md(folder, true, &mut files);
    files.sort();
    let mut lines = Vec::new();
    for path in files {
        match std::panic::catch_unwind(|| harrix_rslib::md::download_and_replace_images(&path)) {
            Ok(msg) => lines.push(format!("{}: {msg}", path.display())),
            Err(_) => lines.push(format!("❌ {}", path.display())),
        }
    }
    if lines.is_empty() {
        format!("No Markdown files in {}", folder.display())
    } else {
        lines.join("\n")
    }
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
    let folder = folder.canonicalize().unwrap_or(folder);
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
    dialogs::open_yes_no(
        cx,
        dark,
        "File already exists",
        &message,
        move |cx, result| {
            let mut plan = plan;
            match result {
                DialogResult::Yes => plan.moves.push((source, target, true)),
                _ => {
                    plan.skipped_conflicts += 1;
                    let rel = source
                        .strip_prefix(&plan.folder)
                        .unwrap_or(&source)
                        .display()
                        .to_string();
                    plan.lines.push(format!("⏭️ Skipped (conflict): {rel}"));
                }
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
    header.extend(plan.lines.clone());
    if plan.moves.is_empty() {
        header.push("✅ Nothing to move.".into());
        show_now(
            cx,
            dark,
            "Move MD into named folders in …",
            header.join("\n"),
        );
        return;
    }
    header.push(format!("🔢 To move: {}", plan.moves.len()));
    let prefix = header.join("\n");
    show_bg(cx, dark, "Move MD into named folders in …", move || {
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
            if overwrite && target.exists() {
                let _ = std::fs::remove_file(&target);
            }
            match std::fs::rename(&source, &target) {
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

pub(crate) fn pick_notes_folder(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    then: impl FnOnce(&mut App, PathBuf) + 'static,
) {
    let folders = cfg_list(&root, "paths_notes");
    if folders.is_empty() {
        dialogs::pick_folder(cx, "Select folder", move |cx, path| {
            if let Some(path) = path {
                then(cx, path);
            }
        });
        return;
    }
    let mut items = vec![ChoiceItem {
        label: "📁 Select folder …".into(),
        description: String::new(),
    }];
    items.extend(folders.iter().map(|folder| ChoiceItem {
        label: format!("📁 {folder}"),
        description: String::new(),
    }));
    dialogs::open_choice(
        cx,
        dark,
        "Folders",
        "📁 Select folder …",
        items,
        move |cx, result| {
            let DialogResult::Choice(index) = result else {
                return;
            };
            if index == 0 {
                dialogs::pick_folder(cx, "Select folder", move |cx, path| {
                    if let Some(path) = path {
                        then(cx, path);
                    }
                });
                return;
            }
            if let Some(folder) = folders.get(index - 1) {
                then(cx, PathBuf::from(folder));
            }
        },
    );
}

pub(crate) fn reject_python_project(cx: &mut App, dark: bool, folder: &Path) -> bool {
    if !harrix_rslib::py::is_python_project(folder) {
        return false;
    }
    show_now(
        cx,
        dark,
        "Markdown",
        format!(
            "❌ {} is a Python project (has pyproject.toml). Use `hsk py ruff-sort-docs` instead.",
            folder.display()
        ),
    );
    true
}

pub(crate) fn load_config(root: &Path) -> Value {
    crate::config::load_app_config(root).unwrap_or(Value::Null)
}

pub(crate) fn cfg_list(root: &Path, key: &str) -> Vec<String> {
    load_config(root)
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn cfg_i64(root: &Path, key: &str, default: i64) -> i64 {
    load_config(root)
        .get(key)
        .and_then(Value::as_i64)
        .filter(|n| *n > 0)
        .unwrap_or(default)
}

pub(crate) fn show_now(cx: &mut App, dark: bool, title: &str, text: String) {
    crate::text_result::show_text(cx, dark, title, &text);
}

pub(crate) fn show_bg(
    cx: &mut App,
    dark: bool,
    title: &str,
    job: impl FnOnce() -> String + Send + 'static,
) {
    let title = title.to_string();
    cx.spawn(async move |cx| {
        let text = cx.background_executor().spawn(async move { job() }).await;
        let _ = cx.update(|cx| crate::text_result::show_text(cx, dark, &title, &text));
    })
    .detach();
}

pub(crate) fn is_g_md(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.ends_with(".g.md"))
}

pub(crate) fn rglob_md(folder: &Path, include_g_md: bool, out: &mut Vec<PathBuf>) {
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
