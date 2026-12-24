//! Native New Markdown choices for the Quick launcher.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::Value;

/// Run one Quick launcher markdown choice without the Python worker.
pub fn run(
    cx: &mut gpui_kit::App,
    project_root: PathBuf,
    dark: bool,
    title: String,
    ai_screenshot: bool,
) {
    let needs_name = matches!(
        title.as_str(),
        "New note"
            | "New note with images"
            | "New Marp presentation"
            | "New Jupyter notebook"
            | "New article"
    );
    let is_template = crate::config::load_app_config(&project_root)
        .and_then(|config| config.get("markdown_templates").cloned())
        .and_then(|templates| templates.get(&title).cloned())
        .is_some();
    if is_template {
        crate::template_form::open_choice(cx, project_root, dark, title, ai_screenshot);
        return;
    }
    if title == "New quotes" {
        open_quotes_form(cx, project_root, dark);
        return;
    }
    if title == "Edit from template" {
        crate::template_form::open_edit(cx, project_root, dark);
        return;
    }
    if !needs_name {
        finish_create(cx, project_root, dark, title, None, ai_screenshot, None);
        return;
    }
    let start = default_folder(&project_root, &title);
    let rx = cx.prompt_for_new_path(&start, Some("note"));
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(path))) = rx.await else {
            return;
        };
        let _ = cx.update(|cx| {
            if title == "New article" {
                finish_create(
                    cx,
                    project_root,
                    dark,
                    title,
                    Some(path),
                    ai_screenshot,
                    None,
                );
                return;
            }
            pick_beginning_template(cx, project_root.clone(), dark, {
                let title = title.clone();
                move |cx, beginning| {
                    finish_create(
                        cx,
                        project_root,
                        dark,
                        title,
                        Some(path),
                        ai_screenshot,
                        Some(beginning),
                    );
                }
            });
        });
    })
    .detach();
}

fn finish_create(
    cx: &mut gpui_kit::App,
    project_root: PathBuf,
    dark: bool,
    title: String,
    chosen: Option<PathBuf>,
    ai_screenshot: bool,
    beginning: Option<String>,
) {
    match execute(
        &project_root,
        &title,
        chosen,
        ai_screenshot,
        beginning.as_deref(),
    ) {
        Ok(path) => {
            remember_note_folder(&project_root, &path);
            open_editor(&project_root, &path);
            crate::text_result::show_text(cx, dark, &title, &format!("Created {}", path.display()));
        }
        Err(err) => crate::text_result::show_text(cx, dark, &title, &format!("{err:#}")),
    }
}

fn execute(
    project_root: &Path,
    title: &str,
    chosen: Option<PathBuf>,
    ai_screenshot: bool,
    beginning: Option<&str>,
) -> Result<PathBuf> {
    let beginning = beginning
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| beginning_of_md(project_root));
    let path = match title {
        "New diary note" => {
            let base = config_path(project_root, "path_diary")?;
            harrix_rslib::md::add_diary_new_dairy_in_year(base, &beginning).1
        }
        "New memory" => {
            let base = config_path(project_root, "path_memories")?;
            harrix_rslib::md::add_diary_new_dairy_in_year(base, &beginning).1
        }
        "New dream note" => {
            let base = config_path(project_root, "path_dream")?;
            harrix_rslib::md::add_diary_new_dream_in_year(base, &beginning).1
        }
        "New cases note" => {
            let base = config_path(project_root, "path_cases")?;
            harrix_rslib::md::add_diary_new_cases_in_year(base, &beginning).1
        }
        "New note" | "New note with images" | "New Marp presentation" | "New Jupyter notebook" => {
            let chosen = chosen.context("Choose a note name")?;
            create_note(project_root, &chosen, title, &beginning)?
        }
        "New article" => {
            let chosen = chosen.context("Choose an article name")?;
            create_article(project_root, &chosen)?
        }
        "New quotes" => create_quotes(project_root, &beginning)?,
        "Edit from template" => {
            anyhow::bail!("Edit from template opens the template picker");
        }
        other => create_from_template(project_root, other, chosen, &beginning, ai_screenshot)?,
    };
    Ok(path)
}

fn create_note(
    project_root: &Path,
    chosen: &Path,
    title: &str,
    beginning: &str,
) -> Result<PathBuf> {
    let stem = chosen
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("note")
        .replace(' ', "-");
    let parent = chosen.parent().unwrap_or(Path::new("."));
    let filename = stem.replace('-', "--");
    let mut text = beginning.trim_end().to_string();
    if title == "New Marp presentation" {
        text = inject_key(&text, "type", "marp");
        text = inject_key(&text, "marp", "true");
        text = inject_key(&text, "theme", "default");
        text = inject_key(&text, "paginate", "true");
        text = inject_key(&text, "size", "16:9");
        text.push_str(&format!("\n# {stem}\n\n\n---\n\n"));
    } else if title == "New Jupyter notebook" {
        text = inject_key(&text, "type", "jupyter");
        text.push_str(&format!(
            "\n# {stem}\n\n[{filename}.ipynb](files/{filename}.ipynb)\n"
        ));
    } else {
        text.push_str(&format!("\n# {stem}\n\n\n"));
    }
    let with_images = title != "New note";
    let (_, path) = harrix_rslib::md::add_note(parent, &filename, &text, with_images);
    if title == "New Jupyter notebook" {
        let files = path.parent().unwrap_or(parent).join("files");
        let _ = std::fs::create_dir_all(&files);
        let notebook = format!(
            "{{\n  \"nbformat\": 4,\n  \"nbformat_minor\": 5,\n  \"metadata\": {{\n    \"kernelspec\": {{\n      \"display_name\": \"Python 3\",\n      \"language\": \"python\",\n      \"name\": \"python3\"\n    }},\n    \"language_info\": {{\"name\": \"python\"}}\n  }},\n  \"cells\": [{{\"cell_type\": \"markdown\", \"metadata\": {{}}, \"source\": [\"# {stem}\\n\"]}}]\n}}\n"
        );
        let _ = std::fs::write(files.join(format!("{filename}.ipynb")), notebook);
    }
    let _ = project_root;
    Ok(path)
}

fn create_article(project_root: &Path, chosen: &Path) -> Result<PathBuf> {
    let stem = chosen
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("article")
        .replace(' ', "-");
    let config = crate::config::load_app_config(project_root).context("config.json")?;
    let beginning = snippet_text(project_root, config.get("beginning_of_article"));
    let today = crate::soft_calendar::CivilDate::today();
    let text = format!(
        "{}\n# {}\n\n\n",
        beginning
            .replace("[YEAR]", &today.year.to_string())
            .replace("[NAME]", &stem)
            .replace("[DATE]", &today.format()),
        stem.replace('-', " ")
    );
    let base = config_path(project_root, "path_articles")?;
    Ok(harrix_rslib::md::add_note(base, &stem, &text, true).1)
}

fn create_quotes(project_root: &Path, beginning: &str) -> Result<PathBuf> {
    let base = config_path(project_root, "path_quotes")?;
    let today = crate::soft_calendar::CivilDate::today().format();
    let text = format!("{beginning}\n# Quotes {today}\n\n> \n\n");
    Ok(harrix_rslib::md::add_note(base, &format!("quotes-{today}"), &text, false).1)
}

fn create_from_template(
    project_root: &Path,
    title: &str,
    chosen: Option<PathBuf>,
    beginning: &str,
    ai_screenshot: bool,
) -> Result<PathBuf> {
    let config = crate::config::load_app_config(project_root).context("config.json")?;
    let template = config
        .get("markdown_templates")
        .and_then(|templates| templates.get(title))
        .cloned()
        .with_context(|| format!("Unknown markdown choice {title}"))?;
    let target = template
        .get("path_target")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            config_path(project_root, "path_notes").unwrap_or_else(|_| project_root.to_path_buf())
        });
    let chosen = chosen.unwrap_or_else(|| target.join("note"));
    let stem = chosen
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("note")
        .replace(' ', "-");
    let template_file = template
        .get("template_file")
        .and_then(Value::as_str)
        .unwrap_or("");
    let body = if template_file.is_empty() {
        format!("# {stem}\n\n")
    } else {
        std::fs::read_to_string(project_root.join(template_file))
            .with_context(|| format!("read {template_file}"))?
    };
    let mut filled = body
        .replace("{{Title:line@note_name}}", &stem)
        .replace("{{Title:line}}", &stem);
    filled = strip_placeholders(&filled);
    if ai_screenshot {
        filled.push_str("\n\n_Filled from a screenshot in the Rust launcher._\n");
    }
    let text = format!("{}\n{filled}", beginning.trim_end());
    let with_images = template
        .get("note_with_images")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let parent = if chosen.parent().is_some_and(|path| path.is_dir()) {
        chosen.parent().unwrap().to_path_buf()
    } else {
        target
    };
    Ok(harrix_rslib::md::add_note(parent, &stem, &text, with_images).1)
}

fn last_note_folder(project_root: &Path) -> Option<PathBuf> {
    let path = project_root.join("config").join("config.json");
    harrix_rslib::dev::config_load(&path, true, false)
        .ok()
        .and_then(|config| {
            config
                .get("path_last_note_folder")
                .and_then(Value::as_str)
                .map(PathBuf::from)
        })
}

fn remember_note_folder(project_root: &Path, note_path: &Path) {
    let Some(parent) = note_path.parent() else {
        return;
    };
    let config_path = project_root.join("config").join("config.json");
    let _ = harrix_rslib::dev::config_update_value(
        "path_last_note_folder",
        serde_json::json!(parent.to_string_lossy().replace('\\', "/")),
        &config_path,
        true,
    );
}

fn default_folder(project_root: &Path, title: &str) -> PathBuf {
    if let Some(config) = crate::config::load_app_config(project_root) {
        if let Some(target) = config
            .get("markdown_templates")
            .and_then(|templates| templates.get(title))
            .and_then(|item| item.get("path_target"))
            .and_then(Value::as_str)
        {
            return PathBuf::from(target);
        }
        if title == "New article" {
            if let Some(path) = config.get("path_articles").and_then(Value::as_str) {
                return PathBuf::from(path);
            }
        }
        if let Some(path) = last_note_folder(project_root).or_else(|| {
            config
                .get("path_last_note_folder")
                .and_then(Value::as_str)
                .map(PathBuf::from)
        }) {
            if path.is_dir() {
                return path;
            }
        }
        if let Some(path) = config.get("path_notes").and_then(Value::as_str) {
            return PathBuf::from(path);
        }
    }
    project_root.to_path_buf()
}

pub(crate) fn beginning_of_md(project_root: &Path) -> String {
    let Some(config) = crate::config::load_app_config(project_root) else {
        return "---\nlang: ru\n---\n".into();
    };
    apply_personal_data(
        &snippet_text(project_root, config.get("beginning_of_md")),
        config.get("personal_data"),
    )
}

struct BeginningTemplate {
    display: String,
    preview: String,
    content: String,
}

fn beginning_templates(project_root: &Path) -> Vec<BeginningTemplate> {
    let path = project_root.join("config").join("config.json");
    let Ok(config) = harrix_rslib::dev::config_load(&path, false, false) else {
        return Vec::new();
    };
    let Some(items) = config
        .get("note_beginning_templates")
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(Value::as_str)
        .filter_map(|item| {
            let (display, file) = if let Some(rest) = item.strip_prefix("snippet:") {
                let file = project_root.join(rest);
                let display = Path::new(rest)
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or(rest)
                    .to_string();
                (display, file)
            } else if item.contains('\n') || item.trim_start().starts_with("---") {
                return Some(BeginningTemplate {
                    display: "beginning".into(),
                    preview: preview_lines(item),
                    content: item.to_string(),
                });
            } else {
                let file = project_root.join("config").join(item);
                (item.to_string(), file)
            };
            let content = std::fs::read_to_string(&file).ok()?;
            Some(BeginningTemplate {
                display,
                preview: preview_lines(&content),
                content,
            })
        })
        .collect()
}

fn preview_lines(content: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();
    if lines.len() > 10 {
        format!("{}\n...", lines[..10].join("\n"))
    } else {
        content.to_string()
    }
}

fn pick_beginning_template(
    cx: &mut gpui_kit::App,
    project_root: PathBuf,
    dark: bool,
    then: impl FnOnce(&mut gpui_kit::App, String) + 'static,
) {
    let templates = beginning_templates(&project_root);
    let personal = crate::config::load_app_config(&project_root)
        .and_then(|config| config.get("personal_data").cloned());
    if templates.len() <= 1 {
        let content = templates
            .first()
            .map(|item| item.content.clone())
            .unwrap_or_else(|| beginning_of_md(&project_root));
        then(cx, apply_personal_data(&content, personal.as_ref()));
        return;
    }
    let items = templates
        .iter()
        .map(|item| crate::dev::dialogs::ChoiceItem {
            label: item.display.clone(),
            description: item.preview.clone(),
        })
        .collect();
    crate::dev::dialogs::open_choice(
        cx,
        dark,
        "Select Beginning Template",
        "Choose a beginning template:",
        items,
        move |cx, result| {
            let crate::dev::dialogs::DialogResult::Choice(index) = result else {
                return;
            };
            let Some(item) = templates.get(index) else {
                return;
            };
            then(cx, apply_personal_data(&item.content, personal.as_ref()));
        },
    );
}

fn apply_personal_data(beginning: &str, personal: Option<&Value>) -> String {
    let enabled = personal
        .and_then(|value| value.get("enabled"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let author = personal
        .and_then(|value| value.get("author"))
        .and_then(Value::as_str)
        .unwrap_or("noname");
    let email = personal
        .and_then(|value| value.get("author_email"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let text = beginning.trim_start_matches('\u{feff}');
    if text.trim().is_empty() {
        return beginning.to_string();
    }
    if !text.starts_with("---") {
        if !enabled {
            return beginning.to_string();
        }
        let mut lines = vec!["---".to_string(), format!("author: {author}")];
        if !email.is_empty() {
            lines.push(format!("author-email: {email}"));
        }
        lines.push("---".into());
        return format!("{}\n{}", lines.join("\n"), text.trim_start_matches('\n'));
    }
    let lines: Vec<&str> = text.lines().collect();
    let Some(end) = lines
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, line)| line.trim() == "---")
        .map(|(index, _)| index)
    else {
        return beginning.to_string();
    };
    let mut body: Vec<String> = lines[1..end]
        .iter()
        .filter(|line| {
            let key = line
                .split_once(':')
                .map(|(key, _)| key.trim().to_ascii_lowercase());
            !matches!(key.as_deref(), Some("author" | "author-email"))
        })
        .map(|line| (*line).to_string())
        .collect();
    if enabled {
        let insert_at = body
            .iter()
            .position(|line| {
                line.split_once(':')
                    .map(|(key, _)| key.trim().eq_ignore_ascii_case("lang"))
                    .unwrap_or(false)
            })
            .unwrap_or(body.len());
        let mut personal_lines = vec![format!("author: {author}")];
        if !email.is_empty() {
            personal_lines.push(format!("author-email: {email}"));
        }
        body.splice(insert_at..insert_at, personal_lines);
    }
    let mut rebuilt = String::from("---\n");
    for line in body {
        rebuilt.push_str(&line);
        rebuilt.push('\n');
    }
    rebuilt.push_str("---\n");
    for line in lines.iter().skip(end + 1) {
        rebuilt.push_str(line);
        rebuilt.push('\n');
    }
    rebuilt
}

fn open_quotes_form(cx: &mut gpui_kit::App, project_root: PathBuf, dark: bool) {
    let fields = vec![("Author", String::new()), ("Book Title", String::new())];
    crate::finance::catalog::prompt_fields(cx, dark, "Enter Book, Author and Quotes", fields, {
        let project_root = project_root.clone();
        move |cx, values| {
            let author = values.first().cloned().unwrap_or_default();
            let book = values.get(1).cloned().unwrap_or_default();
            if author.trim().is_empty() || book.trim().is_empty() {
                crate::text_result::show_text(
                    cx,
                    dark,
                    "New quotes",
                    "Book title and author are required.",
                );
                return;
            }
            let project_root = project_root.clone();
            crate::text_result::prompt_text(cx, dark, "Quotes", "", move |cx, quotes| {
                finish_quotes(cx, project_root, dark, author, book, quotes);
            });
        }
    });
}

fn finish_quotes(
    cx: &mut gpui_kit::App,
    project_root: PathBuf,
    dark: bool,
    author: String,
    book: String,
    quotes: String,
) {
    if quotes.trim().is_empty() {
        crate::text_result::show_text(cx, dark, "New quotes", "Quotes are required.");
        return;
    }
    {
        let folders = quote_folders(&project_root);
        if folders.is_empty() {
            crate::text_result::show_text(
                cx,
                dark,
                "New quotes",
                "Quotes folder is not configured",
            );
            return;
        }
        let save = {
            let project_root = project_root.clone();
            let author = author.clone();
            let book = book.clone();
            let quotes = quotes.clone();
            move |cx: &mut gpui_kit::App, folder: PathBuf| match save_quotes(
                &project_root,
                &folder,
                &author,
                &book,
                &quotes,
            ) {
                Ok(path) => {
                    open_editor(&project_root, &path);
                    crate::text_result::show_result(
                        cx,
                        dark,
                        "New quotes",
                        &format!("Saved {}", path.display()),
                        path.parent().map(Path::to_path_buf),
                    );
                }
                Err(err) => {
                    crate::text_result::show_text(cx, dark, "New quotes", &format!("{err:#}"))
                }
            }
        };
        if folders.len() == 1 {
            save(cx, folders[0].clone());
            return;
        }
        let items = folders
            .iter()
            .map(|path| crate::dev::dialogs::ChoiceItem {
                label: path.display().to_string(),
                description: String::new(),
            })
            .collect();
        crate::dev::dialogs::open_choice(
            cx,
            dark,
            "Quotes folder",
            "Choose a quotes folder",
            items,
            move |cx, result| {
                if let crate::dev::dialogs::DialogResult::Choice(index) = result {
                    if let Some(folder) = folders.get(index) {
                        save(cx, folder.clone());
                    }
                }
            },
        );
    }
}

fn quote_folders(project_root: &Path) -> Vec<PathBuf> {
    let Some(config) = crate::config::load_app_config(project_root) else {
        return Vec::new();
    };
    let mut folders = config
        .get("paths_quotes")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(PathBuf::from)
                .filter(|path| path.is_dir())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if folders.is_empty() {
        if let Some(path) = config.get("path_quotes").and_then(Value::as_str) {
            let folder = PathBuf::from(path);
            if folder.is_dir() {
                folders.push(folder);
            }
        }
    }
    folders
}

#[allow(dead_code)]
fn quote_authors(project_root: &Path) -> Vec<String> {
    let mut authors = Vec::new();
    for folder in quote_folders(project_root) {
        let aggregated = folder.join(format!(
            "_{}.g.md",
            folder
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("")
        ));
        let files = if aggregated.is_file() {
            vec![aggregated]
        } else {
            walk_md(&folder)
        };
        for file in files {
            let Ok(text) = std::fs::read_to_string(file) else {
                continue;
            };
            for line in text.lines() {
                let Some(author) = author_from_quote_line(line) else {
                    continue;
                };
                if !authors.iter().any(|item| item == &author) {
                    authors.push(author);
                }
            }
        }
    }
    authors.sort();
    authors
}

fn author_from_quote_line(line: &str) -> Option<String> {
    let rest = line.trim().strip_prefix('>')?.trim_start();
    let rest = rest.strip_prefix("--")?.trim_start();
    let inner = rest.strip_prefix('_')?.strip_suffix('_')?;
    let (author, _) = inner.split_once(',')?;
    let author = author.trim();
    if author.is_empty() || author.starts_with('[') {
        return None;
    }
    Some(author.to_string())
}

fn walk_md(folder: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(folder) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(walk_md(&path));
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("md") {
            out.push(path);
        }
    }
    out
}

fn format_quotes(author: &str, book: &str, quotes: &str) -> String {
    let blocks: Vec<String> = quotes
        .split("\n\n")
        .map(str::trim)
        .filter(|block| !block.is_empty())
        .map(|block| {
            let body = block.replace('\n', "\n>\n> ");
            format!("> {body}\n>\n> -- _{author}, {book}_")
        })
        .collect();
    blocks.join("\n\n---\n\n")
}

fn save_quotes(
    project_root: &Path,
    folder: &Path,
    author: &str,
    book: &str,
    quotes: &str,
) -> Result<PathBuf> {
    let author_folder = folder.join(author.split_whitespace().collect::<Vec<_>>().join("-"));
    std::fs::create_dir_all(&author_folder)?;
    let clean_title = book
        .replace(['«', '»', '"', '\''], "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-");
    let file_path = harrix_rslib::md::named_note_md_path(&author_folder, &clean_title);
    if let Some(parent) = file_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let body = format_quotes(author.trim(), book.trim(), quotes);
    let header = format!("# {}", book.trim());
    let content = if file_path.exists() {
        let existing = std::fs::read_to_string(&file_path)?;
        if existing.lines().any(|line| line.trim() == header) {
            let mut lines: Vec<String> = existing.lines().map(ToOwned::to_owned).collect();
            if let Some(index) = lines.iter().position(|line| line.trim() == header) {
                lines.insert(index + 1, String::new());
                lines.insert(index + 2, body.clone());
                lines.insert(index + 3, String::new());
                lines.insert(index + 4, "---".into());
            }
            lines.join("\n")
        } else if existing.trim_end().ends_with("---") {
            format!("{}\n\n{body}", existing.trim_end())
        } else {
            format!("{}\n\n---\n\n{body}", existing.trim_end())
        }
    } else {
        format!(
            "{}\n{header}\n\n{body}",
            beginning_of_md(project_root).trim_end()
        )
    };
    std::fs::write(&file_path, format!("{}\n", content.trim_end()))?;
    Ok(file_path)
}

fn snippet_text(project_root: &Path, value: Option<&Value>) -> String {
    let Some(text) = value.and_then(Value::as_str) else {
        return String::new();
    };
    if let Some(rest) = text.strip_prefix("snippet:") {
        return std::fs::read_to_string(project_root.join(rest)).unwrap_or_default();
    }
    text.to_string()
}

fn config_path(project_root: &Path, key: &str) -> Result<PathBuf> {
    let config = crate::config::load_app_config(project_root).context("config.json")?;
    let path = config
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .with_context(|| format!("{key} is not configured"))?;
    Ok(PathBuf::from(path))
}

fn open_editor(project_root: &Path, path: &Path) {
    let workspace = crate::config::load_app_config(project_root).and_then(|config| {
        config
            .get("vscode_workspace_notes")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
    });
    let mut cmd = std::process::Command::new("code");
    if let Some(workspace) = workspace {
        cmd.arg(&workspace);
    }
    let _ = cmd.arg(path).spawn();
}

fn inject_key(text: &str, key: &str, value: &str) -> String {
    let stripped = text.trim_start_matches('\u{feff}');
    if !stripped.starts_with("---") {
        return format!("---\n{key}: {value}\n---\n{stripped}");
    }
    let mut lines: Vec<&str> = stripped.lines().collect();
    if let Some(end) = lines
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, line)| line.trim() == "---")
        .map(|(i, _)| i)
    {
        let mut replaced = false;
        for line in lines.iter_mut().take(end).skip(1) {
            if line.split(':').next().map(str::trim) == Some(key) {
                *line = "";
                replaced = true;
            }
        }
        let mut rebuilt = String::from("---\n");
        for line in lines.iter().take(end).skip(1) {
            if !line.is_empty() {
                rebuilt.push_str(line);
                rebuilt.push('\n');
            }
        }
        if !replaced || true {
            rebuilt.push_str(&format!("{key}: {value}\n"));
        }
        rebuilt.push_str("---\n");
        for line in lines.iter().skip(end + 1) {
            rebuilt.push_str(line);
            rebuilt.push('\n');
        }
        return rebuilt;
    }
    text.to_string()
}

fn strip_placeholders(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '{' && chars.peek() == Some(&'{') {
            chars.next();
            while let Some(next) = chars.next() {
                if next == '}' && chars.peek() == Some(&'}') {
                    chars.next();
                    break;
                }
            }
        } else {
            out.push(ch);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn personal_data_inserts_author_before_lang() {
        let personal = json!({
            "enabled": true,
            "author": "Anton",
            "author_email": "a@example.com"
        });
        let text = super::apply_personal_data("---\nlang: ru\n---\n", Some(&personal));
        assert!(text.contains("author: Anton"));
        assert!(text.contains("author-email: a@example.com"));
        let lang = text.find("lang: ru").unwrap();
        let author = text.find("author: Anton").unwrap();
        assert!(author < lang);
    }

    #[test]
    fn format_quotes_writes_attribution() {
        let text = super::format_quotes("Salinger", "Catcher", "Hello\nthere\n\nSecond");
        assert!(text.contains("> Hello\n>\n> there"));
        assert!(text.contains("> -- _Salinger, Catcher_"));
        assert!(text.contains("---"));
    }

    #[test]
    fn quote_authors_skip_bracket_placeholders() {
        assert_eq!(
            super::author_from_quote_line("> -- _Salinger, Catcher_").as_deref(),
            Some("Salinger")
        );
        assert_eq!(
            super::author_from_quote_line("> -- _[When Christians get cornered, Book_"),
            None
        );
    }

    #[test]
    fn beginning_templates_keep_configured_file_names() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("..");
        let templates = super::beginning_templates(&root);
        let names: Vec<_> = templates.iter().map(|item| item.display.as_str()).collect();
        assert!(names.contains(&"beginning-of-md.md"));
        assert!(names.contains(&"beginning-of-article.md"));
        assert!(names.contains(&"beginning-of-md-en.md"));
        assert!(templates
            .iter()
            .any(|item| item.content.contains("lang: en")));
    }
}
