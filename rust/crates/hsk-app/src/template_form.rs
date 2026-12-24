//! New Markdown template form: fields, dates, lists, AI fill, and commit offer.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use anyhow::Context as _;
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState, Textarea, TextareaState};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use serde_json::Value;

use crate::identity_menu::{div, h_flex, v_flex};
use crate::markdown_template::{self, TemplateField};
use crate::soft_calendar::{CivilDate, SoftCalendarModel, WEEKDAYS};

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
    links: Vec<(String, String)>,
    status: String,
    pending: Option<HashMap<String, String>>,
    pending_text: Vec<(usize, String)>,
    open_date: Option<usize>,
    calendar: SoftCalendarModel,
    tx: mpsc::Sender<Option<HashMap<String, String>>>,
}

impl Render for FormView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(values) = self.pending.take() {
            self.apply_values(&values, window, cx);
        }
        for (index, value) in self.pending_text.drain(..) {
            if let Some(FieldEditor::Line(input)) = self.editors.get(index) {
                input.update(cx, |state, cx| {
                    state.set_value(value, window, cx);
                });
            }
        }
        let content = self.render_body(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl FormView {
    fn render_body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut rows = v_flex().gap_2().p_3();
        if !self.links.is_empty() {
            let mut links = h_flex().gap_1().flex_wrap();
            for (link_index, (label, url)) in self.links.iter().enumerate() {
                let url = url.clone();
                links = links.child(
                    Button::new(("tpl-link", link_index))
                        .icon(LucideIcon::ExternalLink)
                        .label(label.clone())
                        .on_click(move |_, _, _| open_url(&url)),
                );
            }
            rows = rows.child(links);
        }
        for (index, field) in self.fields.iter().enumerate() {
            let label = if field.options.is_empty() {
                field.name.clone()
            } else {
                format!("{} ({})", field.name, field.options.join(", "))
            };
            rows = rows.child(div().text_sm().child(label));
            rows = match &self.editors[index] {
                FieldEditor::Line(input) => {
                    let mut row = h_flex().gap_1().items_center().child(
                        div()
                            .flex_1()
                            .child(Input::new(input).bg(crate::field_chrome::field_fill(cx))),
                    );
                    if matches!(
                        field.field_type.as_str(),
                        "image" | "images" | "file" | "files"
                    ) {
                        let images_only = matches!(field.field_type.as_str(), "image" | "images");
                        row = row.child(
                            Button::new(("tpl-pick", index))
                                .icon(LucideIcon::FolderOpen)
                                .label("Choose")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.pick_paths(index, images_only, cx);
                                })),
                        );
                    }
                    if field.field_type == "date" {
                        row = row
                            .child(
                                Button::new(("tpl-yesterday", index))
                                    .label("Yesterday")
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.set_date(
                                            index,
                                            CivilDate::today().add_days(-1),
                                            window,
                                            cx,
                                        );
                                    })),
                            )
                            .child(Button::new(("tpl-today", index)).label("Today").on_click(
                                cx.listener(move |this, _, window, cx| {
                                    this.set_date(index, CivilDate::today(), window, cx);
                                }),
                            ))
                            .child(
                                Button::new(("tpl-cal", index))
                                    .icon(LucideIcon::Calendar)
                                    .label("Calendar")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.toggle_calendar(index, cx);
                                    })),
                            );
                    }
                    if field.field_type == "url" {
                        row = row.child(
                            Button::new(("tpl-open-url", index))
                                .icon(LucideIcon::ExternalLink)
                                .label("Open")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.open_field_url(index, cx);
                                })),
                        );
                    }
                    if field.field_type == "coordinates" {
                        row = row
                            .child(
                                Button::new(("tpl-check-g", index))
                                    .icon(LucideIcon::MapPin)
                                    .label("Google")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.check_coordinates(index, "google", cx);
                                    })),
                            )
                            .child(
                                Button::new(("tpl-check-y", index))
                                    .label("Yandex")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.check_coordinates(index, "yandex", cx);
                                    })),
                            )
                            .child(Button::new(("tpl-check-o", index)).label("OSM").on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.check_coordinates(index, "osm", cx);
                                }),
                            ))
                            .child(
                                Button::new(("tpl-extract", index))
                                    .label("Extract")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.extract_coordinates(index, cx);
                                    })),
                            );
                    }
                    if field.append_to_note_name {
                        row = row.child(
                            Button::new(("tpl-to-title", index))
                                .label("To title")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.append_address_to_title(index, window, cx);
                                })),
                        );
                    }
                    rows.child(row)
                }
                FieldEditor::Area(input) => rows.child(
                    Textarea::new(input)
                        .h(px(88.))
                        .bg(crate::field_chrome::field_fill(cx)),
                ),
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
            if self.open_date == Some(index) {
                rows = rows.child(self.render_calendar(index, cx));
            }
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
        let content = v_flex()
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
                    .when(!self.status.is_empty(), |el| {
                        el.child(div().text_sm().child(self.status.clone()))
                    })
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
            );
        crate::dialog_chrome::fit_height(content, 720., window, cx)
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

    fn pick_paths(&mut self, index: usize, images_only: bool, cx: &mut Context<Self>) {
        let view = cx.entity();
        crate::dev::dialogs::pick_files(cx, "Choose files", move |cx, paths| {
            let paths: Vec<PathBuf> = paths
                .into_iter()
                .filter(|path| {
                    if !images_only {
                        return true;
                    }
                    path.extension()
                        .and_then(|ext| ext.to_str())
                        .map(|ext| {
                            matches!(
                                ext.to_ascii_lowercase().as_str(),
                                "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "avif"
                            )
                        })
                        .unwrap_or(false)
                })
                .collect();
            if paths.is_empty() {
                return;
            }
            let text = paths
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(",");
            let date_paths: Vec<String> = paths
                .iter()
                .map(|path| path.display().to_string())
                .collect();
            let _ = view.update(cx, |this, cx| {
                this.pending_text.push((index, text));
                this.apply_image_dates(&date_paths, cx);
                cx.notify();
            });
        });
    }

    fn apply_image_dates(&mut self, paths: &[String], cx: &mut Context<Self>) {
        let dates = markdown_template::dates_from_paths(paths);
        let Some(date) = dates.first().cloned() else {
            return;
        };
        for (index, field) in self.fields.iter().enumerate() {
            if !field.date_from_images {
                continue;
            }
            let current = match self.editors.get(index) {
                Some(FieldEditor::Line(input)) => input.read(cx).value().to_string(),
                _ => String::new(),
            };
            let today = CivilDate::today().format();
            if field.date_from_images_overwrite
                || current.trim().is_empty()
                || current.trim() == today
            {
                self.pending_text.push((index, date.clone()));
            }
        }
    }

    fn set_date(
        &mut self,
        index: usize,
        date: CivilDate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(FieldEditor::Line(input)) = self.editors.get(index) {
            input.update(cx, |state, cx| {
                state.set_value(date.format(), window, cx);
            });
        }
        self.calendar.select(date);
        self.open_date = None;
        cx.notify();
    }

    fn field_text(&self, index: usize, cx: &App) -> String {
        match self.editors.get(index) {
            Some(FieldEditor::Line(input)) => input.read(cx).value().to_string(),
            Some(FieldEditor::Area(input)) => input.read(cx).value().to_string(),
            Some(FieldEditor::Flag(flag)) => {
                if *flag {
                    "True".into()
                } else {
                    "False".into()
                }
            }
            None => String::new(),
        }
    }

    fn set_field_text(
        &mut self,
        index: usize,
        value: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(FieldEditor::Line(input)) = self.editors.get(index) {
            input.update(cx, |state, cx| {
                state.set_value(value, window, cx);
            });
        }
        cx.notify();
    }

    fn open_field_url(&mut self, index: usize, cx: &mut Context<Self>) {
        let mut url = self.field_text(index, cx).trim().to_string();
        if url.is_empty() {
            self.status = "Enter a URL first.".into();
            cx.notify();
            return;
        }
        if !url.contains("://") {
            url = format!("https://{url}");
        }
        open_url(&url);
    }

    fn check_coordinates(&mut self, index: usize, service: &str, cx: &mut Context<Self>) {
        let text = self.field_text(index, cx);
        let Some((lat, lon)) = markdown_template::parse_coordinates_text(&text)
            .or_else(|| markdown_template::parse_coordinates_from_map_url(&text))
        else {
            self.status = "Enter coordinates first.".into();
            cx.notify();
            return;
        };
        let url = match service {
            "yandex" => markdown_template::yandex_maps_url(lat, lon),
            "osm" => markdown_template::openstreetmap_url(lat, lon),
            _ => markdown_template::google_maps_url(lat, lon),
        };
        open_url(&url);
    }

    fn extract_coordinates(&mut self, index: usize, cx: &mut Context<Self>) {
        let current = self.field_text(index, cx);
        if let Some((lat, lon)) = markdown_template::parse_coordinates_from_map_url(&current) {
            self.pending_text
                .push((index, markdown_template::format_coordinates(lat, lon)));
            self.status.clear();
            cx.notify();
            return;
        }
        let dark = self.dark;
        let entity = cx.entity();
        crate::text_result::prompt_text(cx, dark, "Extract coordinates", "", move |cx, text| {
            let Some((lat, lon)) = markdown_template::parse_coordinates_from_map_url(&text) else {
                let _ = entity.update(cx, |this, cx| {
                    this.status = "Could not extract coordinates.".into();
                    cx.notify();
                });
                return;
            };
            let _ = entity.update(cx, |this, cx| {
                this.pending_text
                    .push((index, markdown_template::format_coordinates(lat, lon)));
                this.status.clear();
                cx.notify();
            });
        });
    }

    fn append_address_to_title(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let address = self.field_text(index, cx);
        let Some(title_index) = self
            .fields
            .iter()
            .position(|field| field.field_link.as_deref() == Some("note_name"))
        else {
            self.status = "No note name field is configured in this template.".into();
            cx.notify();
            return;
        };
        let title = self.field_text(title_index, cx);
        if title.trim().is_empty() {
            self.status = "Enter a title before adding the address.".into();
            cx.notify();
            return;
        }
        let city = self
            .fields
            .iter()
            .position(|field| field.field_link.as_deref() == Some("subfolders"))
            .map(|city_index| self.field_text(city_index, cx))
            .unwrap_or_default();
        let short = markdown_template::shorten_address_for_title(&address, &city);
        if short.is_empty() {
            self.status = "Could not build a short address for the title.".into();
            cx.notify();
            return;
        }
        let next = markdown_template::append_address_suffix_to_title(&title, &short);
        self.set_field_text(title_index, next, window, cx);
        self.status.clear();
    }

    fn toggle_calendar(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.open_date == Some(index) {
            self.open_date = None;
        } else {
            let current = match self.editors.get(index) {
                Some(FieldEditor::Line(input)) => input.read(cx).value().to_string(),
                _ => String::new(),
            };
            let date = CivilDate::parse(&current).unwrap_or_else(CivilDate::today);
            self.calendar = SoftCalendarModel::from_date(date);
            self.open_date = Some(index);
        }
        cx.notify();
    }

    fn render_calendar(&self, index: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let model = self.calendar;
        let mut grid = v_flex().gap_1().p_2().border_1().rounded_md();
        grid = grid.child(
            h_flex()
                .gap_2()
                .child(Button::new("tpl-cal-prev").label("<").on_click(cx.listener(
                    |this, _, _, cx| {
                        this.calendar.shift_months(-1);
                        cx.notify();
                    },
                )))
                .child(div().child(format!("{} {}", model.month_label(), model.view_year)))
                .child(Button::new("tpl-cal-next").label(">").on_click(cx.listener(
                    |this, _, _, cx| {
                        this.calendar.shift_months(1);
                        cx.notify();
                    },
                ))),
        );
        let mut weekdays = h_flex().gap_1();
        for day in WEEKDAYS {
            weekdays = weekdays.child(div().w(px(36.)).text_sm().child(day.to_string()));
        }
        grid = grid.child(weekdays);
        for (week_index, week) in model.weeks().into_iter().enumerate() {
            let mut row = h_flex().gap_1();
            for (day_index, day) in week.into_iter().enumerate() {
                let in_month = day.month == model.view_month;
                row = row.child(
                    Button::new(("tpl-day", week_index * 7 + day_index))
                        .label(if in_month {
                            day.day.to_string()
                        } else {
                            format!("·{}", day.day)
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.set_date(index, day, window, cx);
                        })),
                );
            }
            grid = grid.child(row);
        }
        grid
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
    let Some((template_config, template, fields, links)) =
        load_template(cx, &project_root, &title, dark)
    else {
        return;
    };
    prompt_form(
        cx,
        dark,
        title.clone(),
        fields.clone(),
        HashMap::new(),
        links,
        ai_screenshot,
        move |cx, values| {
            let saved = markdown_template::save_filled_template(
                &project_root,
                &title,
                &template_config,
                &fields,
                &values,
                &template,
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
    let Some((template_config, template, fields, _)) =
        load_template(cx, &project_root, &title, dark)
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
            let links = dialog_links(&template_config);
            prompt_form(
                cx,
                dark,
                format!("Edit {title}"),
                fields.clone(),
                values,
                links,
                false,
                move |cx, values| {
                    let dest = entry
                        .path
                        .parent()
                        .map(Path::to_path_buf)
                        .unwrap_or_else(|| PathBuf::from("."));
                    let prepared = match markdown_template::materialize_images(
                        &fields,
                        &values,
                        &dest,
                        &template_config,
                    ) {
                        Ok(prepared) => prepared,
                        Err(err) => {
                            crate::text_result::show_text(
                                cx,
                                dark,
                                &title_for_save,
                                &format!("{err:#}"),
                            );
                            return;
                        }
                    };
                    let filled = markdown_template::fill_template(&template, &prepared);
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
) -> Option<(
    Value,
    String,
    Vec<markdown_template::TemplateField>,
    Vec<(String, String)>,
)> {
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
    let links = dialog_links(&template_config);
    Some((template_config, template, fields, links))
}

fn dialog_links(template_config: &Value) -> Vec<(String, String)> {
    let Some(items) = template_config
        .get("dialog_links")
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            if let Some(url) = item.as_str() {
                let cleaned = url.trim();
                if cleaned.is_empty() {
                    None
                } else {
                    Some((cleaned.to_string(), cleaned.to_string()))
                }
            } else {
                let label = item
                    .get("label")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim();
                let url = item.get("url").and_then(Value::as_str).unwrap_or("").trim();
                if url.is_empty() {
                    None
                } else if label.is_empty() {
                    Some((url.to_string(), url.to_string()))
                } else {
                    Some((label.to_string(), url.to_string()))
                }
            }
        })
        .collect()
}

fn open_url(url: &str) {
    let _ = std::process::Command::new("explorer").arg(url).spawn();
}

fn prompt_form(
    cx: &mut App,
    dark: bool,
    title: String,
    fields: Vec<markdown_template::TemplateField>,
    initial: HashMap<String, String>,
    links: Vec<(String, String)>,
    ai_screenshot: bool,
    then: impl FnOnce(&mut App, HashMap<String, String>) + 'static,
) {
    let (tx, rx) = mpsc::channel();
    let bounds = Bounds::centered(None, size(px(640.), px(720.)), cx);
    let window_title = title.clone();
    let fields_for_window = fields.clone();
    let links_for_window = links;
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
                links: links_for_window,
                status: if ai_screenshot {
                    "Fill with AI is available on this form.".into()
                } else {
                    String::new()
                },
                pending: None,
                pending_text: Vec::new(),
                open_date: None,
                calendar: SoftCalendarModel::today(),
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
