//! Notes that need only a name or a date: diaries, articles, Marp, Jupyter.

use std::path::{Path, PathBuf};

use gpui_kit::*;
use harrix_rslib::md;
use serde_json::{json, Value};

use crate::dialog_parts::{open_list, ChoiceItem};
use crate::files::{load_config, show_now};
use crate::soft_calendar::CivilDate;

const PREVIEW_LINES: usize = 10;

/// Run one choice of the New Markdown window or of the Quick launcher.
pub fn run(cx: &mut App, root: PathBuf, dark: bool, title: String, ai_screenshot: bool) {
    let is_template = load_config(&root)
        .get("markdown_templates")
        .is_some_and(|templates| templates.get(&title).is_some());
    if is_template {
        if ai_screenshot {
            super::template_flow::open_from_screenshot(cx, root, dark, title);
        } else {
            super::template_flow::open_new(cx, root, dark, title, None);
        }
        return;
    }
    match title.as_str() {
        "Edit from template" => super::template_flow::open_edit(cx, root, dark),
        "New quotes" => super::quotes::open(cx, root, dark),
        "New article" => ask_article(cx, root, dark),
        "New note" => ask_note(cx, root, dark, title, NoteKind::Plain),
        "New note with images" => ask_note(cx, root, dark, title, NoteKind::Images),
        "New Marp presentation" => ask_note(cx, root, dark, title, NoteKind::Marp),
        "New Jupyter notebook" => ask_note(cx, root, dark, title, NoteKind::Jupyter),
        _ => {
            let created = create_dated(&root, &title);
            finish(cx, &root, dark, &title, "vscode_workspace_notes", created);
        }
    }
}

/// The note opens in the editor, so only an error needs a window.
fn finish(
    cx: &mut App,
    root: &Path,
    dark: bool,
    title: &str,
    workspace_key: &str,
    created: Result<PathBuf, String>,
) {
    match created {
        Ok(path) => open_editor(cx, dark, root, workspace_key, &path),
        Err(err) => show_now(cx, dark, title, err),
    }
}

fn create_dated(root: &Path, title: &str) -> Result<PathBuf, String> {
    let beginning = beginning_of_md(root);
    let folder = |key: &str| config_path(root, key);
    let (message, path) = match title {
        "New diary note" => md::add_diary_new_dairy_in_year(folder("path_diary")?, &beginning),
        "New memory" => md::add_diary_new_dairy_in_year(folder("path_memories")?, &beginning),
        "New dream note" => md::add_diary_new_dream_in_year(folder("path_dream")?, &beginning),
        "New cases note" => md::add_diary_new_cases_in_year(folder("path_cases")?, &beginning),
        _ => return Err(format!("❌ Unknown Markdown command: {title}")),
    };
    if message.starts_with('❌') {
        return Err(message);
    }
    Ok(path)
}

fn ask_article(cx: &mut App, root: PathBuf, dark: bool) {
    let label = "Enter the name of the article (English, without spaces):";
    let default = "name-of-article";
    crate::text_result::prompt_line(cx, dark, "Article title", label, default, {
        move |cx, name| {
            let name = name.trim().replace(' ', "-");
            if name.is_empty() {
                return;
            }
            let created = create_article(&root, &name);
            let workspace = "vscode_workspace_articles";
            finish(cx, &root, dark, "New article", workspace, created);
        }
    });
}

fn create_article(root: &Path, name: &str) -> Result<PathBuf, String> {
    let config = load_config(root);
    let today = CivilDate::today();
    let beginning = apply_personal_data(
        &snippet_text(root, config.get("beginning_of_article")),
        config.get("personal_data"),
    );
    let text = format!(
        "{}\n\n# {}\n\n\n",
        beginning
            .replace("[YEAR]", &today.year.to_string())
            .replace("[NAME]", name)
            .replace("[DATE]", &today.format())
            .trim_end(),
        capitalize(name).replace('-', " ")
    );
    write_new_note(&config_path(root, "path_articles")?, name, &text, true)
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase()
    })
}

#[derive(Clone, Copy, PartialEq)]
enum NoteKind {
    Plain,
    Images,
    Marp,
    Jupyter,
}

fn ask_note(cx: &mut App, root: PathBuf, dark: bool, title: String, kind: NoteKind) {
    let chosen = cx.prompt_for_new_path(&note_folder(&root), Some("note.md"));
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(path))) = chosen.await else {
            return;
        };
        cx.update(|cx| {
            let folder = path.parent().unwrap_or(Path::new(".")).to_path_buf();
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let heading = name.strip_suffix(".md").unwrap_or(&name).trim().to_string();
            remember_note_folder(&root, &folder);
            pick_beginning(cx, root.clone(), dark, title.clone(), move |cx, start| {
                let created = create_note(&folder, &heading, &start, kind);
                finish(cx, &root, dark, &title, "vscode_workspace_notes", created);
            });
        });
    })
    .detach();
}

/// File name of a note: `My top-10` becomes `My-top--10`.
pub fn file_stem(heading: &str) -> String {
    heading.replace('-', "--").replace(' ', "-")
}

fn create_note(
    folder: &Path,
    heading: &str,
    beginning: &str,
    kind: NoteKind,
) -> Result<PathBuf, String> {
    let stem = file_stem(heading);
    let mut start = beginning.to_string();
    let keys: &[(&str, &str)] = match kind {
        NoteKind::Marp => &[
            ("type", "marp"),
            ("marp", "true"),
            ("theme", "default"),
            ("paginate", "true"),
            ("size", "16:9"),
        ],
        NoteKind::Jupyter => &[("type", "jupyter")],
        NoteKind::Plain | NoteKind::Images => &[],
    };
    for (key, value) in keys {
        start = inject_key(&start, key, value);
    }
    let start = start.trim_end();
    let text = match kind {
        NoteKind::Marp => format!("{start}\n# {heading}\n\n\n---\n\n"),
        NoteKind::Jupyter => {
            format!("{start}\n# {heading}\n\n[{stem}.ipynb](files/{stem}.ipynb)\n")
        }
        NoteKind::Plain | NoteKind::Images => format!("{start}\n# {heading}\n\n\n"),
    };
    let with_images = matches!(kind, NoteKind::Images | NoteKind::Marp);
    let path = write_new_note(folder, &stem, &text, with_images)?;
    if kind == NoteKind::Jupyter {
        let files = folder.join(&stem).join("files");
        std::fs::create_dir_all(&files)
            .and_then(|()| {
                std::fs::write(files.join(format!("{stem}.ipynb")), empty_notebook(heading))
            })
            .map_err(|err| format!("❌ {}: {err}", files.display()))?;
    }
    Ok(path)
}

/// Notebook with a title cell (`@hsk-sync:jupyter-notebook`).
fn empty_notebook(heading: &str) -> String {
    let notebook = json!({
        "nbformat": 4,
        "nbformat_minor": 5,
        "metadata": {
            "kernelspec": {
                "display_name": "Python 3",
                "language": "python",
                "name": "python3",
            },
            "language_info": {"name": "python"},
        },
        "cells": [{
            "cell_type": "markdown",
            "metadata": {},
            "source": [format!("# {heading}\n")],
        }],
    });
    let mut text = Vec::new();
    let format = serde_json::ser::PrettyFormatter::with_indent(b" ");
    let mut writer = serde_json::Serializer::with_formatter(&mut text, format);
    // Writing JSON into memory cannot fail.
    let _ = serde::Serialize::serialize(&notebook, &mut writer);
    String::from_utf8_lossy(&text).into_owned() + "\n"
}

/// `add_note` replaces an existing file, so that is checked first.
fn write_new_note(
    folder: &Path,
    stem: &str,
    text: &str,
    with_images: bool,
) -> Result<PathBuf, String> {
    let path = md::named_note_md_path(folder, stem);
    if path.exists() {
        return Err(format!("❌ The note already exists: {}", path.display()));
    }
    let (message, path) = md::add_note(folder, stem, text, with_images);
    if message.starts_with('❌') {
        return Err(message);
    }
    Ok(path)
}

/// Folder of the last note, or the main folder of notes.
fn note_folder(root: &Path) -> PathBuf {
    let last = |config: Option<&Value>| {
        let path = config?.get("path_last_note_folder")?.as_str()?;
        Some(PathBuf::from(path)).filter(|path| path.is_dir())
    };
    let temp = harrix_rslib::dev::config_load(config_file(root), true, false).ok();
    let config = load_config(root);
    last(temp.as_ref())
        .or_else(|| last(Some(&config)))
        .or_else(|| config_path(root, "path_notes").ok())
        .unwrap_or_else(|| root.to_path_buf())
}

fn remember_note_folder(root: &Path, folder: &Path) {
    let folder = folder.to_string_lossy().replace('\\', "/");
    // The note is more important than the remembered folder.
    let _ = harrix_rslib::dev::config_update_value(
        "path_last_note_folder",
        json!(folder),
        config_file(root),
        true,
    );
}

fn config_file(root: &Path) -> PathBuf {
    crate::config::config_file_path(root)
}

/// Text that starts a new note, with the personal data of the config.
pub fn beginning_of_md(root: &Path) -> String {
    let config = load_config(root);
    apply_personal_data(
        &snippet_text(root, config.get("beginning_of_md")),
        config.get("personal_data"),
    )
}

struct Beginning {
    name: String,
    text: String,
}

fn beginnings(root: &Path) -> Vec<Beginning> {
    // Without the texts in place of `snippet:` paths, so the names are known.
    let config =
        harrix_rslib::dev::config_load(crate::config::config_file_path(root), false, false);
    let config = config.unwrap_or_default();
    config["note_beginning_templates"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
        .filter_map(|item| {
            let file = item
                .strip_prefix("snippet:")
                .map_or_else(|| root.join("config").join(item), |path| root.join(path));
            let (text, _) = md::read_note(&file).ok()?;
            Some(Beginning {
                name: file.file_name()?.to_string_lossy().into_owned(),
                text,
            })
        })
        .collect()
}

fn preview(text: &str) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    if lines.len() > PREVIEW_LINES {
        format!("{}\n...", lines[..PREVIEW_LINES].join("\n"))
    } else {
        text.trim_end().to_string()
    }
}

fn pick_beginning(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    title: String,
    then: impl FnOnce(&mut App, String) + 'static,
) {
    let mut texts = beginnings(&root);
    if texts.is_empty() {
        let message = "❌ No valid beginning template files could be read.";
        show_now(cx, dark, &title, message.into());
        return;
    }
    let items = texts
        .iter()
        .map(|item| ChoiceItem {
            label: item.name.clone(),
            description: preview(&item.text),
        })
        .collect();
    let prompt = "Choose a beginning template:";
    open_list(cx, dark, "Select Beginning Template", prompt, items, 0, {
        move |cx, index| {
            if let Some(index) = index {
                let text = texts.swap_remove(index).text;
                let config = load_config(&root);
                then(cx, apply_personal_data(&text, config.get("personal_data")));
            }
        }
    });
}

/// Put the author into the front matter, or remove it when it is switched off.
fn apply_personal_data(beginning: &str, personal: Option<&Value>) -> String {
    let field = |key: &str| personal.and_then(|value| value.get(key));
    let enabled = field("enabled").and_then(Value::as_bool).unwrap_or(false);
    let author = field("author").and_then(Value::as_str).unwrap_or("noname");
    let email = field("author_email").and_then(Value::as_str).unwrap_or("");
    let mut own = Vec::new();
    if enabled {
        own.push(format!("author: {author}"));
        if !email.is_empty() {
            own.push(format!("author-email: {email}"));
        }
    }
    let text = beginning.trim_start_matches('\u{feff}');
    if text.trim().is_empty() {
        return beginning.to_string();
    }
    let lines: Vec<&str> = text.lines().collect();
    let Some(end) = front_matter_end(&lines) else {
        if own.is_empty() || text.starts_with("---") {
            return beginning.to_string();
        }
        return format!(
            "---\n{}\n---\n{}",
            own.join("\n"),
            text.trim_start_matches('\n')
        );
    };
    let key = |line: &str| {
        line.split_once(':')
            .map(|(key, _)| key.trim().to_lowercase())
            .unwrap_or_default()
    };
    let mut head: Vec<String> = lines[1..end]
        .iter()
        .filter(|line| !matches!(key(line).as_str(), "author" | "author-email"))
        .map(ToString::to_string)
        .collect();
    let at = head
        .iter()
        .position(|line| key(line) == "lang")
        .unwrap_or(head.len());
    head.splice(at..at, own);
    with_front_matter(&head, &lines[end + 1..])
}

/// Set one key of the front matter. An existing key keeps its place.
fn inject_key(text: &str, key: &str, value: &str) -> String {
    let text = text.trim_start_matches('\u{feff}');
    let own = format!("{key}: {value}");
    let lines: Vec<&str> = text.lines().collect();
    let Some(end) = front_matter_end(&lines) else {
        return format!("---\n{own}\n---\n{text}");
    };
    let mut head: Vec<String> = lines[1..end].iter().map(ToString::to_string).collect();
    let same = |line: &String| {
        line.split_once(':')
            .is_some_and(|(name, _)| name.trim() == key)
    };
    match head.iter().position(same) {
        Some(index) => head[index] = own,
        None => head.push(own),
    }
    with_front_matter(&head, &lines[end + 1..])
}

fn front_matter_end(lines: &[&str]) -> Option<usize> {
    if lines.first()?.trim() != "---" {
        return None;
    }
    let end = lines[1..].iter().position(|line| line.trim() == "---")?;
    Some(end + 1)
}

fn with_front_matter(head: &[String], body: &[&str]) -> String {
    let mut text = String::from("---\n");
    for line in head.iter().map(String::as_str) {
        text.push_str(line);
        text.push('\n');
    }
    text.push_str("---\n");
    for line in body {
        text.push_str(line);
        text.push('\n');
    }
    text
}

fn snippet_text(root: &Path, value: Option<&Value>) -> String {
    let text = value.and_then(Value::as_str).unwrap_or_default();
    match text.strip_prefix("snippet:") {
        Some(path) => md::read_note(root.join(path)).map_or_else(|_| String::new(), |note| note.0),
        None => text.to_string(),
    }
}

fn config_path(root: &Path, key: &str) -> Result<PathBuf, String> {
    let config = load_config(root);
    let path = config.get(key).and_then(Value::as_str);
    path.filter(|path| !path.trim().is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| format!("❌ {key} is not configured in config.json."))
}

/// Open a note in the editor of the config without blocking the window.
pub fn open_editor(cx: &mut App, dark: bool, root: &Path, workspace_key: &str, path: &Path) {
    let config = load_config(root);
    let text = |key: &str| {
        config
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let (editor, workspace, path) = (
        text("editor-notes"),
        text(workspace_key),
        path.to_path_buf(),
    );
    cx.spawn(async move |cx| {
        let note = path.clone();
        let opened = cx
            .background_executor()
            .spawn(async move {
                harrix_rslib::dev::open_in_editor(&editor, workspace, note, None)
                    .map_err(|err| err.to_string())
            })
            .await;
        if let Err(err) = opened {
            let text = format!(
                "✅ The note is created: {}\n\n❌ The editor did not start: {err}",
                path.display()
            );
            cx.update(|cx| show_now(cx, dark, "New Markdown", text));
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::{
        apply_personal_data, beginnings, capitalize, create_note, empty_notebook, inject_key,
        NoteKind,
    };
    use core::prelude::v1::test;
    use serde_json::json;

    #[test]
    fn author_goes_before_the_language() {
        let personal = json!({
            "enabled": true, "author": "Anton", "author_email": "a@example.com"
        });
        assert_eq!(
            apply_personal_data("---\nauthor: old\nlang: ru\n---\n", Some(&personal)),
            "---\nauthor: Anton\nauthor-email: a@example.com\nlang: ru\n---\n"
        );
        assert_eq!(
            apply_personal_data("---\nauthor: old\nlang: ru\n---\n", None),
            "---\nlang: ru\n---\n"
        );
        assert_eq!(
            apply_personal_data("Text\n", Some(&personal)),
            "---\nauthor: Anton\nauthor-email: a@example.com\n---\nText\n"
        );
    }

    #[test]
    fn front_matter_key_is_replaced_in_place() {
        let text = inject_key("---\ntype: note\nlang: ru\n---\n", "type", "marp");
        assert_eq!(text, "---\ntype: marp\nlang: ru\n---\n");
        assert_eq!(
            inject_key(&text, "size", "16:9"),
            "---\ntype: marp\nlang: ru\nsize: 16:9\n---\n"
        );
    }

    #[test]
    fn beginnings_keep_configured_file_names() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let texts = beginnings(&root);
        let names: Vec<_> = texts.iter().map(|item| item.name.as_str()).collect();
        assert!(names.contains(&"beginning-of-md.md"));
        assert!(names.contains(&"beginning-of-article.md"));
        assert!(texts.iter().any(|item| item.text.contains("lang: en")));
    }

    #[test]
    fn notebook_note_is_created_once() {
        let folder = crate::images::optimize::temp_folder("hsk_new_note_test");
        std::fs::create_dir_all(&folder).unwrap();
        let start = "---\nlang: ru\n---\n";
        let path = create_note(&folder, "My top-10", start, NoteKind::Jupyter).unwrap();
        assert!(path.ends_with("My-top--10/My-top--10.md"));
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "---\nlang: ru\ntype: jupyter\n---\n# My top-10\n\n[My-top--10.ipynb](files/My-top--10.ipynb)\n"
        );
        assert!(folder.join("My-top--10/files/My-top--10.ipynb").is_file());
        assert!(create_note(&folder, "My top-10", start, NoteKind::Plain).is_err());
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(empty_notebook("A").contains("\n \"cells\": ["));
    }

    #[test]
    fn article_heading_has_one_capital_letter() {
        assert_eq!(capitalize("name-Of-article"), "Name-of-article");
        assert_eq!(capitalize(""), "");
    }
}
