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
                    ),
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

    fn add_row(&mut self, cx: &mut Context<Self>) {
        let kind = self.kind;
        let view = cx.entity();
        let initial = match kind {
            CatalogKind::Categories => "expense:Name",
            CatalogKind::Currencies => "USD;US Dollar;$;100",
            CatalogKind::StandardItems => "Name;Category",
        };
        crate::text_result::prompt_text(cx, self.dark, "Add", initial, move |cx, text| {
            let _ = view.update(cx, |this, cx| {
                this.apply_add(&text);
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
        let initial = match self.kind {
            CatalogKind::Categories => row.title.clone(),
            CatalogKind::Currencies => FinanceDb::open(self.db_path.clone(), &self.project_root)
                .ok()
                .and_then(|db| db.currency_by_id(id).ok().flatten())
                .map(|currency| {
                    format!(
                        "{};{};{};{}",
                        currency.code, currency.name, currency.symbol, currency.subdivision
                    )
                })
                .unwrap_or_else(|| row.title.clone()),
            CatalogKind::StandardItems => format!(
                "{};{}",
                row.title,
                row.detail.split(" · ").last().unwrap_or("")
            ),
        };
        let view = cx.entity();
        crate::text_result::prompt_text(cx, self.dark, "Edit", &initial, move |cx, text| {
            let _ = view.update(cx, |this, cx| {
                this.apply_edit(id, &text);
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

    fn apply_add(&mut self, text: &str) {
        let Ok(db) = FinanceDb::open(self.db_path.clone(), &self.project_root) else {
            return;
        };
        let text = text.trim();
        self.status = match self.kind {
            CatalogKind::Categories => {
                let (kind, name) = split_category(text);
                if name.is_empty() {
                    "Name is required".into()
                } else if db.add_category(name, kind).is_ok() {
                    format!("Added {name}")
                } else {
                    "Could not add category".into()
                }
            }
            CatalogKind::Currencies => {
                let parts: Vec<&str> = text.split(';').map(str::trim).collect();
                if parts.len() < 3 || parts[0].is_empty() {
                    "Use CODE;Name;Symbol;Subdivision".into()
                } else {
                    let subdivision = parts.get(3).and_then(|v| v.parse().ok()).unwrap_or(100);
                    if db
                        .add_currency(parts[0], parts[1], parts[2], subdivision)
                        .is_ok()
                    {
                        format!("Added {}", parts[0])
                    } else {
                        "Could not add currency".into()
                    }
                }
            }
            CatalogKind::StandardItems => {
                let (name, category) = split_once_semi(text);
                match db.category_id_by_name(category).ok().flatten() {
                    Some(category_id) if !name.is_empty() => {
                        if db.add_standard_item(name, category_id).is_ok() {
                            format!("Added {name}")
                        } else {
                            "Could not add standard item".into()
                        }
                    }
                    _ => "Use Name;Category".into(),
                }
            }
        };
    }

    fn apply_edit(&mut self, id: i64, text: &str) {
        let Ok(db) = FinanceDb::open(self.db_path.clone(), &self.project_root) else {
            return;
        };
        let text = text.trim();
        self.status = match self.kind {
            CatalogKind::Categories => {
                let current = db
                    .categories()
                    .unwrap_or_default()
                    .into_iter()
                    .find(|row| row.id == id);
                let Some(current) = current else {
                    return;
                };
                let (name, local) = split_once_semi(text);
                let name = if name.is_empty() { text } else { name };
                if db
                    .update_category(id, name, current.category_type, local)
                    .is_ok()
                {
                    format!("Updated {name}")
                } else {
                    "Could not update category".into()
                }
            }
            CatalogKind::Currencies => {
                let parts: Vec<&str> = text.split(';').map(str::trim).collect();
                let current = db.currency_by_id(id).ok().flatten();
                let Some(current) = current else {
                    return;
                };
                if parts.len() < 3 {
                    "Use CODE;Name;Symbol;Subdivision".into()
                } else {
                    let subdivision = parts
                        .get(3)
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(current.subdivision);
                    if db
                        .update_currency(id, parts[0], parts[1], parts[2], subdivision)
                        .is_ok()
                    {
                        format!("Updated {}", parts[0])
                    } else {
                        "Could not update currency".into()
                    }
                }
            }
            CatalogKind::StandardItems => {
                let (name, category) = split_once_semi(text);
                let category_id = db.category_id_by_name(category).ok().flatten().or_else(|| {
                    db.standard_items().ok().and_then(|rows| {
                        rows.into_iter()
                            .find(|row| row.0 == id)
                            .and_then(|row| db.category_id_by_name(&row.3).ok().flatten())
                    })
                });
                match category_id {
                    Some(category_id) if !name.is_empty() => {
                        if db.update_standard_item(id, name, category_id).is_ok() {
                            format!("Updated {name}")
                        } else {
                            "Could not update standard item".into()
                        }
                    }
                    _ => "Use Name;Category".into(),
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
                        "Add uses expense:Name or income:Name. Edit uses Name;Local.".into()
                    }
                    CatalogKind::Currencies => "Add uses CODE;Name;Symbol;Subdivision.".into(),
                    CatalogKind::StandardItems => "Add and edit use Name;Category.".into(),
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
        v_flex()
            .size_full()
            .child(crate::dialog_chrome::title_bar(
                self.title.clone(),
                window,
                cx,
            ))
            .child(
                v_flex()
                    .gap_2()
                    .p_3()
                    .children(
                        self.labels
                            .iter()
                            .zip(self.inputs.iter())
                            .map(|(label, input)| {
                                v_flex()
                                    .gap_1()
                                    .child(div().text_sm().child(label.clone()))
                                    .child(Input::new(input).w_full())
                            }),
                    ),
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
            )
            .into_any_element()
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
    let bounds = Bounds::centered(None, size(px(460.), px(420.)), cx);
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

fn split_category(text: &str) -> (i64, &str) {
    if let Some(rest) = text.strip_prefix("income:") {
        (1, rest.trim())
    } else if let Some(rest) = text.strip_prefix("expense:") {
        (0, rest.trim())
    } else {
        (0, text)
    }
}

fn split_once_semi(text: &str) -> (&str, &str) {
    match text.split_once(';') {
        Some((left, right)) => (left.trim(), right.trim()),
        None => (text.trim(), ""),
    }
}
