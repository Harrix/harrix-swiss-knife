//! New Markdown template form: fields, dates, lists, AI fill, and commit offer.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use anyhow::Context as _;
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState, Textarea, TextareaState};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::*;
use serde_json::Value;

use crate::identity_menu::{div, h_flex, v_flex};
use crate::markdown_template::{self, TemplateField};

enum FieldEditor {
    Line(Entity<InputState>),
    Area(Entity<TextareaState>),
    Flag(bool),
}

struct FormView {
    title: String,
    dark: bool,
    fields: Vec<TemplateField>,
    editors: Vec<FieldEditor>,
    status: String,
    pending: Option<HashMap<String, String>>,
    tx: mpsc::Sender<Option<HashMap<String, String>>>,
}

impl Render for FormView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(values) = self.pending.take() {
            self.apply_values(&values, window, cx);
        }
        let content = self.render_body(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl FormView {
    fn render_body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut rows = v_flex().gap_2().p_3();
        for (index, field) in self.fields.iter().enumerate() {
            let label = if field.options.is_empty() {
                field.name.clone()
            } else {
                format!("{} ({})", field.name, field.options.join(", "))
            };
            rows = rows.child(div().text_sm().child(label));
            rows = match &self.editors[index] {
                FieldEditor::Line(input) => rows.child(Input::new(input)),
                FieldEditor::Area(input) => rows.child(Textarea::new(input).h(px(88.))),
                FieldEditor::Flag(checked) => {
                    let checked = *checked;
                    rows.child(
                        Button::new(("tpl-bool", index))
                            .label(if checked { "True" } else { "False" })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let FieldEditor::Flag(flag) = &mut this.editors[index] {
                                    *flag = !*flag;
                                }
                                cx.notify();
                            })),
                    )
                }
            };
            if field.field_type == "combobox" && !field.options.is_empty() {
                let options = field.options.clone();
                rows = rows.child(
                    h_flex()
                        .gap_1()
                        .children(options.into_iter().take(8).enumerate().map(
                            |(opt_index, option)| {
                                Button::new(("tpl-opt", index * 16 + opt_index))
                                    .label(option.clone())
                                    .on_click(cx.listener({
                                        let option = option.clone();
                                        move |this, _, window, cx| {
                                            if let FieldEditor::Line(input) = &this.editors[index] {
                                                input.update(cx, |state, cx| {
                                                    state.set_value(option.clone(), window, cx);
                                                });
                                            }
                                            cx.notify();
                                        }
                                    }))
                            },
                        )),
                );
            }
        }
        v_flex()
            .size_full()
            .child(crate::dialog_chrome::title_bar(&self.title, window, cx))
            .child(
                div()
                    .id("tpl-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(rows),
            )
            .child(
                v_flex()
                    .p_3()
                    .gap_2()
                    .child(div().text_sm().child(self.status.clone()))
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                Button::new("tpl-cancel")
                                    .icon(LucideIcon::X)
                                    .label("Cancel")
                                    .on_click(cx.listener(|this, _, window, _| {
                                        let _ = this.tx.send(None);
                                        window.remove_window();
                                    })),
                            )
                            .child(
                                Button::new("tpl-ai")
                                    .icon(LucideIcon::Sparkles)
                                    .label("Fill with AI")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.fill_with_ai(cx);
                                    })),
                            )
                            .child(
                                Button::new("tpl-ok")
                                    .primary()
                                    .icon(LucideIcon::CircleCheck)
                                    .label("OK")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let values = this.collect(cx);
                                        let _ = this.tx.send(Some(values));
                                        window.remove_window();
                                    })),
                            ),
                    ),
            )
    }

    fn collect(&self, cx: &App) -> HashMap<String, String> {
        let mut values = HashMap::new();
        for (field, editor) in self.fields.iter().zip(self.editors.iter()) {
            let value = match editor {
                FieldEditor::Line(input) => input.read(cx).value().to_string(),
                FieldEditor::Area(input) => input.read(cx).value().to_string(),
                FieldEditor::Flag(flag) => {
                    if *flag {
                        "True".into()
                    } else {
                        "False".into()
                    }
                }
            };
            values.insert(field.name.clone(), value);
        }
        values
    }

    fn fill_with_ai(&mut self, cx: &mut Context<Self>) {
        self.status = "Select a screenshot region…".into();
        cx.notify();
        let view = cx.entity();
        crate::screenshot::capture_image(cx, move |cx, image| {
            let Some(bytes) = image else {
                let _ = view.update(cx, |this, cx| {
                    this.status = "Screenshot cancelled".into();
                    cx.notify();
                });
                return;
            };
            let _ = view.update(cx, |this, cx| {
                this.status = "Fill with AI sends one image request. Continue?".into();
                cx.notify();
            });
            let view_confirm = view.clone();
            crate::dev::dialogs::open_yes_no(
                cx,
                view.read(cx).dark,
                "Fill with AI",
                "Send this screenshot to AI and fill empty template fields?",
                move |cx, result| {
                    if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                        let _ = view_confirm.update(cx, |this, cx| {
                            this.status.clear();
                            cx.notify();
                        });
                        return;
                    }
                    start_ai_fill(cx, view_confirm.clone(), bytes.clone());
                },
            );
        });
    }
}

fn start_ai_fill(cx: &mut App, view: Entity<FormView>, bytes: Vec<u8>) {
    let (fields, current, root) = {
        let form = view.read(cx);
        let values = form.collect(cx);
        let root = crate::worker::find_project_root().unwrap_or_else(|_| PathBuf::from("."));
        (form.fields.clone(), values, root)
    };
    let _ = view.update(cx, |this, cx| {
        this.status = "Asking AI…".into();
        cx.notify();
    });
    cx.spawn(async move |cx| {
        let outcome = cx
            .background_executor()
            .spawn(async move { request_fields(&root, &fields, &current, &bytes) })
            .await;
        let _ = view.update(cx, |this, cx| match outcome {
            Ok(values) => {
                this.pending = Some(values);
                this.status = "AI filled empty fields".into();
                cx.notify();
            }
            Err(err) => {
                this.status = format!("AI fill failed: {err:#}");
                cx.notify();
            }
        });
    })
    .detach();
}

impl FormView {
    fn apply_values(
        &mut self,
        values: &HashMap<String, String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for (field, editor) in self.fields.iter().zip(self.editors.iter()) {
            let Some(value) = values.get(&field.name) else {
                continue;
            };
            match editor {
                FieldEditor::Line(input) => {
                    input.update(cx, |state, cx| {
                        state.set_value(value.clone(), window, cx);
                    });
                }
                FieldEditor::Area(input) => {
                    input.update(cx, |state, cx| {
                        state.set_value(value.clone(), window, cx);
                    });
                }
                FieldEditor::Flag(_) => {}
            }
        }
    }
}

fn request_fields(
    root: &std::path::Path,
    fields: &[TemplateField],
    current: &HashMap<String, String>,
    bytes: &[u8],
) -> anyhow::Result<HashMap<String, String>> {
    let candidates: Vec<&TemplateField> = fields
        .iter()
        .filter(|field| {
            ai_candidate(
                field,
                current.get(&field.name).map(String::as_str).unwrap_or(""),
            )
        })
        .collect();
    if candidates.is_empty() {
        anyhow::bail!("No empty fields to fill");
    }
    let list = candidates
        .iter()
        .map(|field| format!("- {} ({})", field.name, field.field_type))
        .collect::<Vec<_>>()
        .join("\n");
    let prompt = crate::ai::build_prompt(
        root,
        "markdown_template_fields_from_source",
        &[("FIELDS", &list), ("RAW_DATA", "")],
    )?;
    let conn = crate::ai::connection(root, false)?;
    let image = crate::ai::prepare_image(bytes, conn.max_image_side)?;
    let answer = crate::ai::chat(&conn, &prompt, &[image], None, None)?;
    markdown_template::parse_ai_fields(&answer)
}

fn ai_candidate(field: &TemplateField, value: &str) -> bool {
    if field.name == "Review"
        || matches!(
            field.field_type.as_str(),
            "image" | "images" | "file" | "files" | "bool" | "date"
        )
    {
        return false;
    }
    let stripped = value.trim();
    if stripped.is_empty() {
        return true;
    }
    if matches!(field.field_type.as_str(), "int" | "float") {
        if let Ok(number) = stripped.replace(',', ".").parse::<f64>() {
            if number == 0.0 {
                return true;
            }
            if field.default_value.as_deref() == Some(stripped) {
                return true;
            }
        }
    }
    false
}

/// Open the template form for one configured Markdown choice.
pub fn open_choice(
    cx: &mut App,
    project_root: PathBuf,
    dark: bool,
    title: String,
    ai_screenshot: bool,
) {
    let Some((template_config, template, fields)) = load_template(cx, &project_root, &title, dark)
    else {
        return;
    };
    prompt_form(
        cx,
        dark,
        title.clone(),
        fields.clone(),
        HashMap::new(),
        ai_screenshot,
        move |cx, values| {
            let filled = markdown_template::fill_template(&template, &values);
            let saved = markdown_template::save_filled_template(
                &project_root,
                &title,
                &template_config,
                &fields,
                &values,
                &filled,
            );
            match saved {
                Ok(path) => {
                    open_editor(&project_root, &path);
                    let message = template_config
                        .get("commit_message_template")
                        .and_then(Value::as_str)
                        .map(|pattern| markdown_template::commit_message(pattern, &values))
                        .filter(|text| !text.trim().is_empty());
                    crate::text_result::show_text(
                        cx,
                        dark,
                        &title,
                        &format!("Created {}", path.display()),
                    );
                    if let Some(message) = message {
                        offer_commit(cx, dark, path, message);
                    }
                }
                Err(err) => crate::text_result::show_text(cx, dark, &title, &format!("{err:#}")),
            }
        },
    );
}

/// Choose a template and edit one existing entry.
pub fn open_edit(cx: &mut App, project_root: PathBuf, dark: bool) {
    let Some(config) = crate::config::load_app_config(&project_root) else {
        crate::text_result::show_text(cx, dark, "Edit from template", "config.json is missing");
        return;
    };
    let Some(templates) = config.get("markdown_templates").and_then(Value::as_object) else {
        crate::text_result::show_text(
            cx,
            dark,
            "Edit from template",
            "No markdown templates configured in config.json",
        );
        return;
    };
    let names: Vec<String> = templates.keys().cloned().collect();
    if names.is_empty() {
        crate::text_result::show_text(
            cx,
            dark,
            "Edit from template",
            "No markdown templates configured in config.json",
        );
        return;
    }
    let items = names
        .iter()
        .map(|name| crate::dev::dialogs::ChoiceItem {
            label: name.clone(),
            description: String::new(),
        })
        .collect();
    crate::dev::dialogs::open_choice(
        cx,
        dark,
        "Select Template",
        "Choose a template to edit:",
        items,
        move |cx, result| {
            let crate::dev::dialogs::DialogResult::Choice(index) = result else {
                return;
            };
            let Some(title) = names.get(index).cloned() else {
                return;
            };
            open_edit_template(cx, project_root, dark, title);
        },
    );
}

fn open_edit_template(cx: &mut App, project_root: PathBuf, dark: bool, title: String) {
    let Some((template_config, template, fields)) = load_template(cx, &project_root, &title, dark)
    else {
        return;
    };
    let entries = match collect_edit_entries(&template_config, &template, &fields) {
        Ok(entries) if !entries.is_empty() => entries,
        Ok(_) => {
            crate::text_result::show_text(cx, dark, &title, "No entries matching this template");
            return;
        }
        Err(err) => {
            crate::text_result::show_text(cx, dark, &title, &format!("{err:#}"));
            return;
        }
    };
    let items = entries
        .iter()
        .map(|entry| crate::dev::dialogs::ChoiceItem {
            label: entry.label.clone(),
            description: String::new(),
        })
        .collect();
    crate::dev::dialogs::open_choice(
        cx,
        dark,
        "Select Entry",
        "Choose an entry to edit:",
        items,
        move |cx, result| {
            let crate::dev::dialogs::DialogResult::Choice(index) = result else {
                return;
            };
            let Some(entry) = entries.get(index).cloned() else {
                return;
            };
            let Some(values) =
                markdown_template::parse_block(&template, &entry.block_text, &fields)
            else {
                crate::text_result::show_text(
                    cx,
                    dark,
                    &title,
                    "Selected entry does not match the template structure.",
                );
                return;
            };
            let title_for_save = title.clone();
            prompt_form(
                cx,
                dark,
                format!("Edit {title}"),
                fields.clone(),
                values,
                false,
                move |cx, values| {
                    let filled = markdown_template::fill_template(&template, &values);
                    match save_edited_entry(&entry, &filled) {
                        Ok(path) => {
                            open_editor(&project_root, &path);
                            crate::text_result::show_text(
                                cx,
                                dark,
                                &title_for_save,
                                &format!("Updated {}", path.display()),
                            );
                        }
                        Err(err) => crate::text_result::show_text(
                            cx,
                            dark,
                            &title_for_save,
                            &format!("{err:#}"),
                        ),
                    }
                },
            );
        },
    );
}

#[derive(Clone)]
struct EditEntry {
    label: String,
    path: PathBuf,
    block_text: String,
    start: Option<usize>,
    end: Option<usize>,
    prefix: String,
}

fn load_template(
    cx: &mut App,
    project_root: &Path,
    title: &str,
    dark: bool,
) -> Option<(Value, String, Vec<markdown_template::TemplateField>)> {
    let Some(config) = crate::config::load_app_config(project_root) else {
        crate::text_result::show_text(cx, dark, title, "config.json is missing");
        return None;
    };
    let Some(template_config) = config
        .get("markdown_templates")
        .and_then(|templates| templates.get(title))
        .cloned()
    else {
        crate::text_result::show_text(cx, dark, title, "Template is not configured");
        return None;
    };
    let template_file = template_config
        .get("template_file")
        .and_then(Value::as_str)
        .unwrap_or("");
    let template = match std::fs::read_to_string(project_root.join(template_file)) {
        Ok(text) => text,
        Err(err) => {
            crate::text_result::show_text(cx, dark, title, &format!("Cannot read template: {err}"));
            return None;
        }
    };
    let mut fields = markdown_template::parse_template(&template);
    if let Some(target) = template_config.get("path_target").and_then(Value::as_str) {
        markdown_template::apply_subfolder_options(&mut fields, Path::new(target));
    }
    Some((template_config, template, fields))
}

fn prompt_form(
    cx: &mut App,
    dark: bool,
    title: String,
    fields: Vec<markdown_template::TemplateField>,
    initial: HashMap<String, String>,
    ai_screenshot: bool,
    then: impl FnOnce(&mut App, HashMap<String, String>) + 'static,
) {
    let (tx, rx) = mpsc::channel();
    let bounds = Bounds::centered(None, size(px(640.), px(720.)), cx);
    let window_title = title.clone();
    let fields_for_window = fields.clone();
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::window_options(bounds, window_title.clone()),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, &window_title);
            Theme::change(
                if dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                },
                None,
                cx,
            );
            crate::fonts::apply_ui_font(cx);
            let editors = fields_for_window
                .iter()
                .map(|field| {
                    let value = initial
                        .get(&field.name)
                        .cloned()
                        .unwrap_or_else(|| markdown_template::default_field_value(field));
                    if field.field_type == "multiline" {
                        FieldEditor::Area(
                            cx.new(|cx| TextareaState::new(window, cx).default_value(value)),
                        )
                    } else if field.field_type == "bool" {
                        FieldEditor::Flag(value.eq_ignore_ascii_case("true"))
                    } else {
                        FieldEditor::Line(
                            cx.new(|cx| InputState::new(window, cx).default_value(value)),
                        )
                    }
                })
                .collect();
            cx.new(|_| FormView {
                title: window_title,
                dark,
                fields: fields_for_window,
                editors,
                status: if ai_screenshot {
                    "Fill with AI is available on this form.".into()
                } else {
                    String::new()
                },
                pending: None,
                tx,
            })
        },
    );
    cx.spawn(async move |cx| {
        let answer = cx
            .background_executor()
            .spawn(async move { rx.recv().ok().flatten() })
            .await;
        let Some(values) = answer else {
            return;
        };
        let _ = cx.update(|cx| then(cx, values));
    })
    .detach();
}

fn collect_edit_entries(
    template_config: &Value,
    template: &str,
    fields: &[markdown_template::TemplateField],
) -> anyhow::Result<Vec<EditEntry>> {
    let path_target = template_config
        .get("path_target")
        .and_then(Value::as_str)
        .map(|text| PathBuf::from(text.trim_end_matches(['/', '\\'])))
        .context("Template has no path_target")?;
    let layout = template_config
        .get("path_layout")
        .and_then(Value::as_str)
        .unwrap_or("");
    if layout == "city_note" {
        return Ok(list_city_notes(&path_target));
    }
    let files = if path_target.extension().and_then(|ext| ext.to_str()) == Some("md") {
        vec![harrix_rslib::md::resolve_md_path(&path_target)]
    } else {
        list_year_md_files(&path_target)
    };
    let mut entries = Vec::new();
    for path in files {
        if !path.is_file() {
            continue;
        }
        let content = std::fs::read_to_string(&path)?;
        for entry in markdown_template::split_entries(&content, template) {
            if markdown_template::parse_block(template, &entry.block_text, fields).is_none() {
                continue;
            }
            let label = if files_need_prefix(&path_target) {
                format!(
                    "{} / {}",
                    path.file_stem()
                        .and_then(|stem| stem.to_str())
                        .unwrap_or(""),
                    entry.display_title
                )
            } else {
                entry.display_title
            };
            entries.push(EditEntry {
                label,
                path: path.clone(),
                block_text: entry.block_text,
                start: Some(entry.start),
                end: Some(entry.end),
                prefix: String::new(),
            });
        }
    }
    Ok(entries)
}

fn files_need_prefix(path_target: &Path) -> bool {
    path_target.extension().and_then(|ext| ext.to_str()) != Some("md")
}

fn list_year_md_files(path_target: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let Ok(entries) = std::fs::read_dir(path_target) else {
        return files;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if path.is_dir() {
            files.extend(list_year_md_files(&path));
            continue;
        }
        if path.extension().and_then(|ext| ext.to_str()) == Some("md")
            && !name.starts_with('_')
            && !name.ends_with(".g.md")
        {
            files.push(path);
        }
    }
    files.sort();
    files
}

fn list_city_notes(path_target: &Path) -> Vec<EditEntry> {
    let mut entries = Vec::new();
    let Ok(cities) = std::fs::read_dir(path_target) else {
        return entries;
    };
    let mut city_dirs: Vec<_> = cities.flatten().map(|entry| entry.path()).collect();
    city_dirs.sort();
    for city_dir in city_dirs {
        if !city_dir.is_dir()
            || city_dir
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with('.'))
        {
            continue;
        }
        for note_md in harrix_rslib::md::iter_note_md_in_folder(&city_dir, None) {
            let Ok(content) = std::fs::read_to_string(&note_md) else {
                continue;
            };
            let (prefix, body) = split_frontmatter(&content);
            let city = city_dir
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("");
            let stem = note_md
                .file_stem()
                .and_then(|name| name.to_str())
                .unwrap_or("");
            entries.push(EditEntry {
                label: format!("{city} / {stem}"),
                path: note_md,
                block_text: body,
                start: None,
                end: None,
                prefix,
            });
        }
    }
    entries
}

fn split_frontmatter(content: &str) -> (String, String) {
    let text = content.trim_start_matches('\u{feff}');
    if !text.starts_with("---") {
        return (String::new(), content.to_string());
    }
    let mut lines = text.split_inclusive('\n');
    let Some(first) = lines.next() else {
        return (String::new(), content.to_string());
    };
    let mut prefix = first.to_string();
    for line in lines {
        prefix.push_str(line);
        if line.trim() == "---" {
            let body = text[prefix.len()..].to_string();
            return (prefix, body);
        }
    }
    (String::new(), content.to_string())
}

fn save_edited_entry(entry: &EditEntry, filled: &str) -> anyhow::Result<PathBuf> {
    if let (Some(start), Some(end)) = (entry.start, entry.end) {
        let content = std::fs::read_to_string(&entry.path)?;
        let mut new_block = filled.trim().to_string();
        if end < content.len() && content.get(end..end + 1) == Some("\n") {
            new_block.push('\n');
        }
        let updated = format!("{}{}{}", &content[..start], new_block, &content[end..]);
        std::fs::write(&entry.path, updated)?;
        return Ok(entry.path.clone());
    }
    let body = filled.trim();
    let updated = if entry.prefix.is_empty() {
        format!("{body}\n")
    } else {
        format!("{}{body}\n", entry.prefix)
    };
    std::fs::write(&entry.path, updated)?;
    Ok(entry.path.clone())
}

fn offer_commit(cx: &mut App, dark: bool, path: PathBuf, message: String) {
    crate::dev::dialogs::open_yes_no(
        cx,
        dark,
        "Git commit",
        &format!("Create commit?\n{message}"),
        move |cx, result| {
            if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                return;
            }
            let output = commit_path(&path, &message);
            crate::text_result::show_text(cx, dark, "Git commit", &output);
        },
    );
}

fn commit_path(path: &std::path::Path, message: &str) -> String {
    let Some(folder) = path.parent() else {
        return "No folder for commit".into();
    };
    let add = std::process::Command::new("git")
        .args([
            "-C",
            &folder.to_string_lossy(),
            "add",
            "--",
            &path.to_string_lossy(),
        ])
        .output();
    if add
        .as_ref()
        .map(|out| !out.status.success())
        .unwrap_or(true)
    {
        return "git add failed".into();
    }
    match std::process::Command::new("git")
        .args(["-C", &folder.to_string_lossy(), "commit", "-m", message])
        .output()
    {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout);
            let err = String::from_utf8_lossy(&out.stderr);
            format!("{text}{err}")
        }
        Err(err) => err.to_string(),
    }
}

fn open_editor(project_root: &std::path::Path, path: &std::path::Path) {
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
