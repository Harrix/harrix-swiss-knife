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
            | "Edit from template"
    );
    let is_template = crate::config::load_app_config(&project_root)
        .and_then(|config| config.get("markdown_templates").cloned())
        .and_then(|templates| templates.get(&title).cloned())
        .is_some();
    if is_template {
        crate::template_form::open_choice(cx, project_root, dark, title, ai_screenshot);
        return;
    }
    if !needs_name {
        match execute(&project_root, &title, None, ai_screenshot) {
            Ok(path) => {
                open_editor(&project_root, &path);
                crate::text_result::show_text(
                    cx,
                    dark,
                    &title,
                    &format!("Created {}", path.display()),
                );
            }
            Err(err) => crate::text_result::show_text(cx, dark, &title, &format!("{err:#}")),
        }
        return;
    }
    let start = default_folder(&project_root, &title);
    let rx = cx.prompt_for_new_path(&start, Some("note"));
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(path))) = rx.await else {
            return;
        };
        let root = project_root.clone();
        let choice = title.clone();
        let outcome = cx
            .background_executor()
            .spawn(async move { execute(&root, &choice, Some(path), ai_screenshot) })
            .await;
        let _ = cx.update(|cx| match outcome {
            Ok(created) => {
                open_editor(&project_root, &created);
                crate::text_result::show_text(
                    cx,
                    dark,
                    &title,
                    &format!("Created {}", created.display()),
                );
            }
            Err(err) => crate::text_result::show_text(cx, dark, &title, &format!("{err:#}")),
        });
    })
    .detach();
}

fn execute(
    project_root: &Path,
    title: &str,
    chosen: Option<PathBuf>,
    ai_screenshot: bool,
) -> Result<PathBuf> {
    let beginning = beginning_of_md(project_root);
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
            let chosen = chosen.context("Choose a template note")?;
            if !chosen.is_file() {
                anyhow::bail!("Template file not found: {}", chosen.display());
            }
            chosen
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
            "{{\n  \"nbformat\": 4,\n  \"nbformat_minor\": 5,\n  \"metadata\": {{}},\n  \"cells\": [{{\"cell_type\": \"markdown\", \"metadata\": {{}}, \"source\": [\"# {stem}\\n\"]}}]\n}}\n"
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
        if let Some(path) = config.get("path_last_note_folder").and_then(Value::as_str) {
            let folder = PathBuf::from(path);
            if folder.is_dir() {
                return folder;
            }
        }
        if let Some(path) = config.get("path_notes").and_then(Value::as_str) {
            return PathBuf::from(path);
        }
    }
    project_root.to_path_buf()
}

fn beginning_of_md(project_root: &Path) -> String {
    let Some(config) = crate::config::load_app_config(project_root) else {
        return "---\nlang: ru\n---\n".into();
    };
    snippet_text(project_root, config.get("beginning_of_md"))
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
