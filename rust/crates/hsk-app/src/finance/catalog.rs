//! Finance catalog and record dialogs: categories, currencies, standard items,
//! accounts, and exchanges.

use std::path::PathBuf;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::db::FinanceDb;
use crate::identity_menu::{div, h_flex, v_flex};

/// Which catalog a window edits.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CatalogKind {
    Categories,
    Currencies,
    StandardItems,
}

struct CatalogRow {
    id: i64,
    title: String,
    detail: String,
}

struct CatalogView {
    title: String,
    kind: CatalogKind,
    dark: bool,
    db_path: PathBuf,
    project_root: PathBuf,
    rows: Vec<CatalogRow>,
    selected: Option<i64>,
    status: String,
    refresh: std::sync::Arc<dyn Fn(&mut App) + Send + Sync>,
}

impl Render for CatalogView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl CatalogView {
    fn reload(&mut self) {
        let Ok(db) = FinanceDb::open(self.db_path.clone(), &self.project_root) else {
            self.status = "Database is not available".into();
            return;
        };
        self.rows = match self.kind {
            CatalogKind::Categories => db
                .categories()
                .unwrap_or_default()
                .into_iter()
                .map(|row| CatalogRow {
                    id: row.id,
                    title: row.name,
                    detail: if row.category_type == 1 {
                        format!("Income · {}", row.name_local)
                    } else {
                        format!("Expense · {}", row.name_local)
                    },
                })
                .collect(),
            CatalogKind::Currencies => db
                .currencies()
                .unwrap_or_default()
                .into_iter()
                .map(|row| CatalogRow {
                    id: row.id,
                    title: format!("{}  {}", row.code, row.symbol),
                    detail: row.name,
                })
                .collect(),
            CatalogKind::StandardItems => db
                .standard_items()
                .unwrap_or_default()
                .into_iter()
                .map(|(id, name, name_en, category)| CatalogRow {
                    id,
                    title: name,
                    detail: if name_en.is_empty() {
                        category
                    } else {
                        format!("{name_en} · {category}")
                    },
                })
                .collect(),
        };
    }

    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let dark = self.dark;
        let selected = self.selected;
        v_flex()
            .size_full()
            .bg(crate::dialog_chrome::fill(cx))
            .child(crate::dialog_chrome::title_bar(
                self.title.clone(),
                window,
                cx,
            ))
            .child(
                h_flex()
                    .gap_2()
                    .p_2()
                    .child(
                        Button::new("fin-cat-add")
                            .primary()
                            .icon(LucideIcon::Plus)
                            .label("Add")
                            .on_click(cx.listener(|this, _, _, cx| this.add_row(cx))),
                    )
                    .child(
                        Button::new("fin-cat-edit")
                            .icon(LucideIcon::Pencil)
                            .label("Edit")
                            .on_click(cx.listener(|this, _, _, cx| this.edit_row(cx))),
                    )
                    .child(
                        Button::new("fin-cat-delete")
                            .icon(LucideIcon::Trash)
                            .label("Delete")
                            .on_click(cx.listener(|this, _, _, cx| this.delete_row(cx))),
                    )
                    .when(self.kind == CatalogKind::Categories, |row| {
                        row.child(
                            Button::new("fin-cat-copy")
                                .icon(LucideIcon::ClipboardCopy)
                                .label("Copy as Text")
                                .on_click(cx.listener(|this, _, _, cx| this.copy_as_text(cx))),
                        )
                    })
                    .when(self.kind == CatalogKind::Currencies, |row| {
                        row.child(
                            Button::new("fin-cat-default")
                                .icon(LucideIcon::Star)
                                .label("Set Default")
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.set_default_currency(cx)),
                                ),
                        )
                    }),
            )
            .child(
                div()
                    .px_2()
                    .text_sm()
                    .text_color(if dark {
                        gpui_kit::rgb(0xC8CDD6)
                    } else {
                        gpui_kit::rgb(0x5C6370)
                    })
                    .child(self.status.clone()),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(v_flex().w_full().children(self.rows.iter().map(|row| {
                        let id = row.id;
                        let on = selected == Some(id);
                        h_flex()
                            .id(format!("fin-catalog-{id}"))
                            .w_full()
                            .px_3()
                            .py_1()
                            .gap_2()
                            .cursor_pointer()
                            .when(on, |el| {
                                el.bg(if dark {
                                    gpui_kit::rgb(0x2A3F55)
                                } else {
                                    gpui_kit::rgb(0xEAF1F8)
                                })
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.selected = Some(id);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .flex_1()
                                    .text_sm()
                                    .text_color(if dark {
                                        gpui_kit::rgb(0xF3F3F3)
                                    } else {
                                        gpui_kit::rgb(0x1A1A1A)
                                    })
                                    .child(row.title.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(if dark {
                                        gpui_kit::rgb(0xA1A7B3)
                                    } else {
                                        gpui_kit::rgb(0x5C6370)
                                    })
                                    .child(row.detail.clone()),
                            )
                    }))),
            )
            .into_any_element()
    }

    fn copy_as_text(&mut self, cx: &mut Context<Self>) {
        if self.kind != CatalogKind::Categories {
            return;
        }
        let names: Vec<String> = self.rows.iter().map(|row| row.title.clone()).collect();
        if names.is_empty() {
            self.status = "No categories found in the database.".into();
            cx.notify();
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(names.join("\n")));
        self.status = format!("Copied {} categories", names.len());
        cx.notify();
    }

    fn set_default_currency(&mut self, cx: &mut Context<Self>) {
        if self.kind != CatalogKind::Currencies {
            return;
        }
        let Some(id) = self.selected else {
            self.status = "Select a currency".into();
            cx.notify();
            return;
        };
        let Ok(db) = FinanceDb::open(self.db_path.clone(), &self.project_root) else {
            self.status = "Database is not available".into();
            cx.notify();
            return;
        };
        let Some(currency) = db.currency_by_id(id).ok().flatten() else {
            self.status = "Select a currency".into();
            cx.notify();
            return;
        };
        self.status = match db.set_default_currency(&currency.code) {
            Ok(true) => {
                (self.refresh)(cx);
                format!("Default currency set to {}", currency.code)
            }
            _ => "Failed to set default currency".into(),
        };
        cx.notify();
    }

    fn add_row(&mut self, cx: &mut Context<Self>) {
        let kind = self.kind;
        let view = cx.entity();
        let fields = match kind {
            CatalogKind::Categories => vec![
                ("Name", String::new()),
                ("Local", String::new()),
                ("Type", "expense".into()),
                ("Emoji", String::new()),
                ("Lucide", String::new()),
            ],
            CatalogKind::Currencies => vec![
                ("Code", String::new()),
                ("Name", String::new()),
                ("Symbol", String::new()),
                ("Subdivision", "100".into()),
            ],
            CatalogKind::StandardItems => vec![
                ("Name", String::new()),
                ("English", String::new()),
                ("Category", String::new()),
            ],
        };
        prompt_fields(cx, self.dark, "Add", fields, move |cx, values| {
            let _ = view.update(cx, |this, cx| {
                this.apply_add(&values);
                this.reload();
                (this.refresh)(cx);
                cx.notify();
            });
        });
    }

    fn edit_row(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected else {
            self.status = "Select a row".into();
            cx.notify();
            return;
        };
        let Some(row) = self.rows.iter().find(|row| row.id == id) else {
            return;
        };
        let fields = match self.kind {
            CatalogKind::Categories => FinanceDb::open(self.db_path.clone(), &self.project_root)
                .ok()
                .and_then(|db| db.categories().ok()?.into_iter().find(|item| item.id == id))
                .map(|category| {
                    vec![
                        ("Name", category.name),
                        ("Local", category.name_local),
                        (
                            "Type",
                            if category.category_type == 1 {
                                "income".into()
                            } else {
                                "expense".into()
                            },
                        ),
                        ("Emoji", category.icon),
                        ("Lucide", category.icon_lucide),
                    ]
                })
                .unwrap_or_else(|| {
                    vec![
                        ("Name", row.title.clone()),
                        ("Local", String::new()),
                        ("Type", "expense".into()),
                        ("Emoji", String::new()),
                        ("Lucide", String::new()),
                    ]
                }),
            CatalogKind::Currencies => FinanceDb::open(self.db_path.clone(), &self.project_root)
                .ok()
                .and_then(|db| db.currency_by_id(id).ok().flatten())
                .map(|currency| {
                    vec![
                        ("Code", currency.code),
                        ("Name", currency.name),
                        ("Symbol", currency.symbol),
                        ("Subdivision", currency.subdivision.to_string()),
                    ]
                })
                .unwrap_or_else(|| {
                    vec![
                        ("Code", row.title.clone()),
                        ("Name", String::new()),
                        ("Symbol", String::new()),
                        ("Subdivision", "100".into()),
                    ]
                }),
            CatalogKind::StandardItems => FinanceDb::open(self.db_path.clone(), &self.project_root)
                .ok()
                .and_then(|db| db.standard_item_by_id(id).ok().flatten())
                .map(|(name, name_en, category)| {
                    vec![("Name", name), ("English", name_en), ("Category", category)]
                })
                .unwrap_or_else(|| {
                    vec![
                        ("Name", row.title.clone()),
                        ("English", String::new()),
                        (
                            "Category",
                            row.detail.split(" · ").last().unwrap_or("").to_string(),
                        ),
                    ]
                }),
        };
        let view = cx.entity();
        prompt_fields(cx, self.dark, "Edit", fields, move |cx, values| {
            let _ = view.update(cx, |this, cx| {
                this.apply_edit(id, &values);
                this.reload();
                (this.refresh)(cx);
                cx.notify();
            });
        });
    }

    fn delete_row(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected else {
            self.status = "Select a row".into();
            cx.notify();
            return;
        };
        let view = cx.entity();
        let dark = self.dark;
        crate::dev::dialogs::open_yes_no(
            cx,
            dark,
            "Delete",
            "Delete the selected catalog row?",
            move |cx, result| {
                if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                    return;
                }
                let _ = view.update(cx, |this, cx| {
                    this.apply_delete(id);
                    this.selected = None;
                    this.reload();
                    (this.refresh)(cx);
                    cx.notify();
                });
            },
        );
    }

    fn apply_add(&mut self, values: &[String]) {
        let Ok(db) = FinanceDb::open(self.db_path.clone(), &self.project_root) else {
            return;
        };
        self.status = match self.kind {
            CatalogKind::Categories => {
                let name = capitalize_first(field(values, 0));
                if name.is_empty() {
                    "Name is required".into()
                } else if db
                    .add_category_details(
                        &name,
                        category_type(field(values, 2)),
                        field(values, 3),
                        &capitalize_first(field(values, 1)),
                        field(values, 4),
                    )
                    .is_ok()
                {
                    format!("Added {name}")
                } else {
                    "Could not add category".into()
                }
            }
            CatalogKind::Currencies => {
                let code = field(values, 0).to_uppercase();
                let name = capitalize_first(field(values, 1));
                let symbol = field(values, 2);
                if code.is_empty() || name.is_empty() || symbol.is_empty() {
                    "Code, name, and symbol are required".into()
                } else {
                    let subdivision = field(values, 3).parse().unwrap_or(100);
                    if db.add_currency(&code, &name, symbol, subdivision).is_ok() {
                        format!("Added {code}")
                    } else {
                        "Could not add currency".into()
                    }
                }
            }
            CatalogKind::StandardItems => {
                let name = capitalize_first(field(values, 0));
                let name_en = capitalize_first(field(values, 1));
                let category = field(values, 2);
                match db.category_id_by_name(category).ok().flatten() {
                    Some(category_id) if !name.is_empty() => {
                        if db
                            .add_standard_item_details(&name, &name_en, category_id)
                            .is_ok()
                        {
                            format!("Added {name}")
                        } else {
                            "Could not add standard item".into()
                        }
                    }
                    _ => "Name and an existing category are required".into(),
                }
            }
        };
    }

    fn apply_edit(&mut self, id: i64, values: &[String]) {
        let Ok(db) = FinanceDb::open(self.db_path.clone(), &self.project_root) else {
            return;
        };
        self.status = match self.kind {
            CatalogKind::Categories => {
                let name = capitalize_first(field(values, 0));
                if name.is_empty() {
                    "Name is required".into()
                } else if db
                    .update_category(
                        id,
                        &name,
                        category_type(field(values, 2)),
                        &capitalize_first(field(values, 1)),
                        field(values, 3),
                        field(values, 4),
                    )
                    .is_ok()
                {
                    format!("Updated {name}")
                } else {
                    "Could not update category".into()
                }
            }
            CatalogKind::Currencies => {
                let current = db.currency_by_id(id).ok().flatten();
                let Some(current) = current else {
                    return;
                };
                let code = field(values, 0).to_uppercase();
                let name = capitalize_first(field(values, 1));
                let symbol = field(values, 2);
                if code.is_empty() || name.is_empty() || symbol.is_empty() {
                    "Code, name, and symbol are required".into()
                } else {
                    let subdivision = field(values, 3).parse().unwrap_or(current.subdivision);
                    if db
                        .update_currency(id, &code, &name, symbol, subdivision)
                        .is_ok()
                    {
                        format!("Updated {code}")
                    } else {
                        "Could not update currency".into()
                    }
                }
            }
            CatalogKind::StandardItems => {
                let name = capitalize_first(field(values, 0));
                let name_en = capitalize_first(field(values, 1));
                let category = field(values, 2);
                let category_id = db.category_id_by_name(category).ok().flatten().or_else(|| {
                    db.standard_items().ok().and_then(|rows| {
                        rows.into_iter()
                            .find(|row| row.0 == id)
                            .and_then(|row| db.category_id_by_name(&row.3).ok().flatten())
                    })
                });
                match category_id {
                    Some(category_id) if !name.is_empty() => {
                        if db
                            .update_standard_item(id, &name, &name_en, category_id)
                            .is_ok()
                        {
                            format!("Updated {name}")
                        } else {
                            "Could not update standard item".into()
                        }
                    }
                    _ => "Name and an existing category are required".into(),
                }
            }
        };
    }

    fn apply_delete(&mut self, id: i64) {
        let Ok(db) = FinanceDb::open(self.db_path.clone(), &self.project_root) else {
            return;
        };
        self.status = match self.kind {
            CatalogKind::Categories => {
                if db.category_in_use(id).unwrap_or(true) {
                    "Category is used by transactions".into()
                } else if db.delete_category(id).is_ok() {
                    "Category deleted".into()
                } else {
                    "Could not delete category".into()
                }
            }
            CatalogKind::Currencies => {
                if db.currency_in_use(id).unwrap_or(true) {
                    "Currency is used by transactions or accounts".into()
                } else if db.delete_currency(id).is_ok() {
                    "Currency deleted".into()
                } else {
                    "Could not delete currency".into()
                }
            }
            CatalogKind::StandardItems => {
                if db.delete_standard_item(id).is_ok() {
                    "Standard item deleted".into()
                } else {
                    "Could not delete standard item".into()
                }
            }
        };
    }
}

/// Open a catalog window. `refresh` runs on the app after a successful change.
pub fn open_catalog(
    cx: &mut App,
    dark: bool,
    kind: CatalogKind,
    db_path: PathBuf,
    project_root: PathBuf,
    refresh: impl Fn(&mut App) + Send + Sync + 'static,
) {
    let title = match kind {
        CatalogKind::Categories => "Categories",
        CatalogKind::Currencies => "Currencies",
        CatalogKind::StandardItems => "Standard Items",
    };
    let bounds = Bounds::centered(None, size(px(640.), px(560.)), cx);
    let window_title = title.to_string();
    let refresh = std::sync::Arc::new(refresh);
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
            let mut view = CatalogView {
                title: title.into(),
                kind,
                dark,
                db_path: db_path.clone(),
                project_root: project_root.clone(),
                rows: Vec::new(),
                selected: None,
                status: match kind {
                    CatalogKind::Categories => {
                        "Add and edit name, local name, type, emoji, and Lucide icon.".into()
                    }
                    CatalogKind::Currencies => {
                        "Add and edit code, name, symbol, and subdivision.".into()
                    }
                    CatalogKind::StandardItems => {
                        "Add and edit name, English name, and category.".into()
                    }
                },
                refresh: refresh.clone(),
            };
            view.reload();
            let _ = window;
            cx.new(|_| view)
        },
    );
}

struct FieldsView {
    title: String,
    labels: Vec<String>,
    inputs: Vec<Entity<InputState>>,
    tx: std::sync::mpsc::Sender<Option<Vec<String>>>,
}

impl Render for FieldsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl FieldsView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tx_ok = self.tx.clone();
        let tx_cancel = self.tx.clone();
        let inputs = self.inputs.clone();
        let content =
            v_flex()
                .child(crate::dialog_chrome::title_bar(
                    self.title.clone(),
                    window,
                    cx,
                ))
                .child(
                    v_flex()
                        .id("prompt-fields-scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .gap_2()
                        .p_3()
                        .children(self.labels.iter().zip(self.inputs.iter()).map(
                            |(label, input)| {
                                v_flex()
                                    .gap_1()
                                    .child(div().text_sm().child(label.clone()))
                                    .child(
                                        Input::new(input)
                                            .w_full()
                                            .bg(crate::field_chrome::field_fill(cx)),
                                    )
                            },
                        )),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .p_3()
                        .justify_end()
                        .child(
                            Button::new("fin-fields-cancel")
                                .icon(LucideIcon::X)
                                .label("Cancel")
                                .on_click(move |_, window, cx| {
                                    let _ = tx_cancel.send(None);
                                    window.remove_window();
                                    let _ = cx;
                                }),
                        )
                        .child(
                            Button::new("fin-fields-ok")
                                .primary()
                                .icon(LucideIcon::CircleCheck)
                                .label("OK")
                                .on_click(move |_, window, cx| {
                                    let values = inputs
                                        .iter()
                                        .map(|input| input.read(cx).value().to_string())
                                        .collect();
                                    let _ = tx_ok.send(Some(values));
                                    window.remove_window();
                                }),
                        ),
                );
        crate::dialog_chrome::fit_height(content, 720., window, cx).into_any_element()
    }
}

/// Ask for labeled fields. Cancel sends nothing to `then`.
pub fn prompt_fields(
    cx: &mut App,
    dark: bool,
    title: &str,
    fields: Vec<(&str, String)>,
    then: impl FnOnce(&mut App, Vec<String>) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let title_owned = title.to_string();
    // First guess; `fit_height` sets the real height.
    let height = (108.0 + fields.len() as f32 * 64.0).min(720.0);
    let bounds = Bounds::centered(None, size(px(460.), px(height)), cx);
    let window_title = title_owned.clone();
    let labels: Vec<String> = fields
        .iter()
        .map(|(label, _)| (*label).to_string())
        .collect();
    let values: Vec<String> = fields.into_iter().map(|(_, value)| value).collect();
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
            let inputs = values
                .iter()
                .map(|value| cx.new(|cx| InputState::new(window, cx).default_value(value.clone())))
                .collect();
            cx.new(|_| FieldsView {
                title: title_owned,
                labels,
                inputs,
                tx,
            })
        },
    );
    cx.spawn(async move |cx| {
        let answer = cx
            .background_executor()
            .spawn(async move { rx.recv().ok().flatten() })
            .await;
        if let Some(values) = answer {
            let _ = cx.update(|cx| then(cx, values));
        }
    })
    .detach();
}

fn field(values: &[String], index: usize) -> &str {
    values.get(index).map(String::as_str).unwrap_or("").trim()
}

fn category_type(text: &str) -> i64 {
    let value = text.trim().to_ascii_lowercase();
    if matches!(value.as_str(), "income" | "1" | "in") {
        1
    } else {
        0
    }
}

fn capitalize_first(text: &str) -> String {
    let trimmed = text.trim();
    let mut chars = trimmed.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}
