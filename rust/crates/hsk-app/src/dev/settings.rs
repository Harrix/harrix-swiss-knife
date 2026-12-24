//! Native Settings-style editor for `config.json`.

use std::path::PathBuf;

use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{Icon, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use serde_json::Value;

struct SettingsView {
    path: PathBuf,
    data: Value,
    categories: Vec<String>,
    selected: usize,
    status: String,
    app_id: Option<String>,
    window_title: String,
    dark: bool,
    nav_scroll: ScrollHandle,
    fields_scroll: ScrollHandle,
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl SettingsView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        crate::caption_chrome::sync_cached_theme(&mut self.dark, cx);
        let text: Hsla = if self.dark {
            rgb(0xF3_F3_F3).into()
        } else {
            rgb(0x12_2A_3A).into()
        };
        let mut nav = v_flex().gap_1().p_2();
        for (index, name) in self.categories.iter().enumerate() {
            let selected = index == self.selected;
            nav = nav.child(
                div()
                    .id(SharedString::from(format!("settings-cat-{index}")))
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .text_sm()
                    .text_color(text)
                    .when(selected, |el| {
                        el.bg(if self.dark {
                            rgb(0x2A_3F_55)
                        } else {
                            rgb(0xEA_F1_F8)
                        })
                        .border_1()
                        .border_color(rgb(0x3A_78_BC))
                    })
                    .when(!selected, |el| {
                        el.hover(|style| {
                            style.bg(if self.dark {
                                rgb(0x2A_2A_2A)
                            } else {
                                rgb(0xF3_F7_FB)
                            })
                        })
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected = index;
                        cx.notify();
                    }))
                    .child(name.clone()),
            );
        }
        let category = self
            .categories
            .get(self.selected)
            .cloned()
            .unwrap_or_else(|| "General".into());
        let fields = category_fields(&self.data, &category, self.app_id.as_deref());
        let mut body = v_flex().gap_2().p_3();
        for (key, value) in fields {
            let shown = display_value(&value);
            let edit_key = key.clone();
            let nested = category != "General";
            let category = category.clone();
            body = body.child(
                v_flex()
                    .gap_1()
                    .p_2()
                    .rounded_md()
                    .bg(if self.dark {
                        rgb(0x2A_2A_2A)
                    } else {
                        rgb(0xF5_F5_F5)
                    })
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text)
                            .child(key.clone()),
                    )
                    .child(div().text_sm().text_color(text).child(shown))
                    .child(
                        Button::new(SharedString::from(format!("settings-edit-{edit_key}")))
                            .icon(LucideIcon::Pencil)
                            .label("Edit")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let current = lookup(&this.data, nested, &category, &edit_key);
                                let initial = display_value(&current);
                                let cat = category.clone();
                                let field = edit_key.clone();
                                let view = cx.entity();
                                crate::text_result::prompt_text(
                                    cx,
                                    this.dark,
                                    &format!("Edit {field}"),
                                    &initial,
                                    move |cx, text| {
                                        let _ = view.update(cx, |this, cx| {
                                            apply_edit(&mut this.data, nested, &cat, &field, &text);
                                            this.status = format!("Updated {field}");
                                            cx.notify();
                                        });
                                    },
                                );
                            })),
                    ),
            );
        }
        let content_w = (f32::from(window.viewport_size().width)
            - crate::caption_chrome::TITLEBAR_CONTROLS_W)
            .max(200.);
        v_flex()
            .size_full()
            .bg(crate::caption_chrome::window_fill(
                self.dark,
                rgb(0xF3_F3_F3).into(),
            ))
            .child(
                crate::caption_chrome::caption_title_bar()
                    .h(px(crate::caption_chrome::CAPTION_ROW_PX))
                    .child(
                        h_flex()
                            .h_full()
                            .w(px(content_w))
                            .items_center()
                            .child(div().flex_1().min_w_0().child(
                                crate::caption_chrome::caption_icon_title(
                                    crate::caption_chrome::app_caption_icon_path(cx),
                                    self.window_title.clone(),
                                    self.window_title.clone(),
                                    text,
                                    window,
                                ),
                            ))
                            .child(crate::caption_chrome::caption_theme_toggle(
                                "settings-theme",
                                "settings-theme-btn",
                                self.dark,
                                text,
                                cx.listener(|this, _, _, cx| {
                                    crate::caption_chrome::toggle_cached_theme(&mut this.dark, cx);
                                    cx.notify();
                                }),
                            )),
                    ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .child(
                        h_flex()
                            .flex_1()
                            .min_h_0()
                            .child(
                                div()
                                    .w(px(240.))
                                    .h_full()
                                    .child(crate::scroll_pane::vertical(
                                        "settings-nav",
                                        &self.nav_scroll,
                                        nav,
                                    )),
                            )
                            .child(crate::scroll_pane::vertical(
                                "settings-fields",
                                &self.fields_scroll,
                                body,
                            )),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .p_3()
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(text)
                                    .flex_1()
                                    .child(self.status.clone()),
                            )
                            .child(
                                Button::new("settings-cancel")
                                    .icon(LucideIcon::X)
                                    .label("Close")
                                    .tooltip("Close")
                                    .on_click(|_, window, _| window.remove_window()),
                            )
                            .child(
                                div()
                                    .id("settings-save")
                                    .tooltip(crate::tooltip::hover(
                                        "Save this setting to config.json",
                                    ))
                                    .h(px(32.))
                                    .px_3()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .rounded_md()
                                    .bg(rgb(0x3A_78_BC))
                                    .text_sm()
                                    .text_color(rgb(0xFF_FF_FF))
                                    .cursor_pointer()
                                    .hover(|style| {
                                        style.bg(crate::field_chrome::primary_button_hover())
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        match std::fs::write(
                                            &this.path,
                                            harrix_rslib::dev::dumps_pretty_json(&this.data),
                                        ) {
                                            Ok(()) => this.status = "Saved config.json".into(),
                                            Err(err) => this.status = format!("Save failed: {err}"),
                                        }
                                        cx.notify();
                                    }))
                                    .child(Icon::new(LucideIcon::Save).text_color(rgb(0xFF_FF_FF)))
                                    .child("Save"),
                            ),
                    ),
            )
    }
}

pub fn open(cx: &mut App, root: PathBuf, dark: bool) {
    open_for_app(cx, root, dark, "", "Settings Editor - Harrix Swiss Knife");
}

/// Open Settings filtered to one tracker app, matching Python `SettingsEditorDialog`.
pub fn open_for_app(cx: &mut App, root: PathBuf, dark: bool, app_id: &str, window_title: &str) {
    let path = root.join("config").join("config.json");
    let data = harrix_rslib::dev::config_load(&path, false, false)
        .unwrap_or(Value::Object(Default::default()));
    let app_id = if app_id.is_empty() {
        None
    } else {
        Some(app_id.to_string())
    };
    let categories = categorize(&data, app_id.as_deref());
    let window_title = window_title.to_string();
    let bounds = Bounds::centered(None, size(px(1100.), px(760.)), cx);
    let shell_title = window_title.clone();
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::make_modal(crate::dialog_chrome::with_title(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitleBar::title_bar_options()),
                ..Default::default()
            },
            shell_title.clone(),
        )),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, &shell_title);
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
            cx.new(|_cx| SettingsView {
                path,
                data,
                categories,
                selected: 0,
                status: String::new(),
                app_id,
                window_title,
                dark,
                nav_scroll: ScrollHandle::new(),
                fields_scroll: ScrollHandle::new(),
            })
        },
    );
}

fn categorize(data: &Value, app_id: Option<&str>) -> Vec<String> {
    let mut names = vec!["General".to_string()];
    if let Some(obj) = data.as_object() {
        for (key, value) in obj {
            if value.as_object().is_some_and(|map| !map.is_empty()) {
                names.push(key.clone());
            }
        }
    }
    names
        .into_iter()
        .filter(|name| !category_fields(data, name, app_id).is_empty())
        .collect()
}

fn category_fields(data: &Value, category: &str, app_id: Option<&str>) -> Vec<(String, Value)> {
    let rows = if category == "General" {
        data.as_object()
            .map(|obj| {
                obj.iter()
                    .filter(|(_, value)| !value.as_object().is_some_and(|map| !map.is_empty()))
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    } else {
        data.get(category)
            .and_then(Value::as_object)
            .map(|obj| {
                obj.iter()
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };
    let Some(app_id) = app_id else {
        return rows;
    };
    rows.into_iter()
        .filter(|(key, _)| {
            if category == "General" {
                key_belongs_to_app(key, app_id)
            } else if key_belongs_to_app(category, app_id) {
                true
            } else {
                nested_setting_belongs_to_app(category, key, app_id)
            }
        })
        .collect()
}

fn key_belongs_to_app(key: &str, app_id: &str) -> bool {
    let key_norm = key.to_lowercase().replace('-', "_");
    let app_norm = app_id.to_lowercase().replace('-', "_");
    if key_norm == app_norm
        || key_norm == format!("sqlite_{app_norm}")
        || key_norm.starts_with(&format!("{app_norm}_"))
    {
        return true;
    }
    match app_norm.as_str() {
        "habits" => key_norm.starts_with("habit_") || key_norm.starts_with("path_habit_"),
        "icons" => {
            key_norm.starts_with("path_vector_icons") || key_norm.starts_with("vector_icons_")
        }
        _ => false,
    }
}

fn nested_setting_belongs_to_app(category: &str, key: &str, app_id: &str) -> bool {
    if category == "apps" && matches!(key, "initial_count" | "load_more_count" | "local_language") {
        return matches!(app_id, "finance" | "fitness" | "food" | "habits");
    }
    key_belongs_to_app(key, app_id)
}

fn lookup(data: &Value, nested: bool, category: &str, key: &str) -> Value {
    if nested {
        data.get(category)
            .and_then(|item| item.get(key))
            .cloned()
            .unwrap_or(Value::Null)
    } else {
        data.get(key).cloned().unwrap_or(Value::Null)
    }
}

fn apply_edit(data: &mut Value, nested: bool, category: &str, key: &str, text: &str) {
    let parsed =
        serde_json::from_str::<Value>(text).unwrap_or_else(|_| Value::String(text.to_string()));
    if nested {
        if let Some(obj) = data.get_mut(category).and_then(Value::as_object_mut) {
            obj.insert(key.to_string(), parsed);
        }
    } else if let Some(obj) = data.as_object_mut() {
        obj.insert(key.to_string(), parsed);
    }
}

fn display_value(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}
