//! Native Settings-style editor for `config.json`.

use std::path::PathBuf;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{h_flex, v_flex, Icon, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use serde_json::Value;

struct SettingsView {
    path: PathBuf,
    data: Value,
    categories: Vec<String>,
    selected: usize,
    status: String,
}

impl Render for SettingsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut nav = v_flex()
            .id("settings-nav")
            .w(px(240.))
            .h_full()
            .overflow_y_scroll()
            .gap_1()
            .p_2();
        for (index, name) in self.categories.iter().enumerate() {
            let selected = index == self.selected;
            nav = nav.child(
                div()
                    .id(SharedString::from(format!("settings-cat-{index}")))
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .text_sm()
                    .when(selected, |el| {
                        el.bg(rgb(0xEA_F1_F8))
                            .border_1()
                            .border_color(rgb(0x3A_78_BC))
                    })
                    .when(!selected, |el| el.hover(|style| style.bg(rgb(0xF3_F7_FB))))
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
        let fields = category_fields(&self.data, &category);
        let mut body = v_flex()
            .id("settings-fields")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .gap_2()
            .p_3();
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
                    .bg(rgb(0xF5_F5_F5))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(key.clone()),
                    )
                    .child(div().text_sm().child(shown))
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
                                    false,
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
        v_flex()
            .size_full()
            .child(TitleBar::new().child("Settings Editor - Harrix Swiss Knife"))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .child(h_flex().flex_1().min_h_0().child(nav).child(body))
                    .child(
                        h_flex()
                            .gap_2()
                            .p_3()
                            .child(div().text_sm().flex_1().child(self.status.clone()))
                            .child(
                                Button::new("settings-cancel")
                                    .icon(LucideIcon::X)
                                    .label("Close")
                                    .on_click(|_, window, _| window.remove_window()),
                            )
                            .child(
                                div()
                                    .id("settings-save")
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
    let path = root.join("config").join("config.json");
    let data = harrix_rslib::dev::config_load(&path, false, false)
        .unwrap_or(Value::Object(Default::default()));
    let categories = categorize(&data);
    let bounds = Bounds::centered(None, size(px(1100.), px(760.)), cx);
    let _ = gpui_kit::open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitleBar::title_bar_options()),
            ..Default::default()
        },
        cx,
        move |_window, cx| {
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
            })
        },
    );
}

fn categorize(data: &Value) -> Vec<String> {
    let mut names = vec!["General".to_string()];
    if let Some(obj) = data.as_object() {
        for (key, value) in obj {
            if value.as_object().is_some_and(|map| !map.is_empty()) {
                names.push(key.clone());
            }
        }
    }
    names
}

fn category_fields(data: &Value, category: &str) -> Vec<(String, Value)> {
    if category == "General" {
        return data
            .as_object()
            .map(|obj| {
                obj.iter()
                    .filter(|(_, value)| !value.as_object().is_some_and(|map| !map.is_empty()))
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect()
            })
            .unwrap_or_default();
    }
    data.get(category)
        .and_then(Value::as_object)
        .map(|obj| {
            obj.iter()
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect()
        })
        .unwrap_or_default()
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
