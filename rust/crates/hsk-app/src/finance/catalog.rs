//! Finance catalogs: categories, currencies, and standard items.

use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectState};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{Disableable as _, Icon, IndexPath, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::db::FinanceDb;
use super::forms::{capitalize_first, dialog_view, review_translations};
use super::grid::{self, Col};
use super::icons::{category_color, lucide_icon, resolve_category_lucide};
use super::purchases::ask_translations;
use super::{hexa, Palette};
use crate::app_menu::view_item;
use crate::dialog_parts::{
    dialog_shell, open_dialog_with, open_message, open_question, primary_ok_with, DialogKey, YES_NO,
};
use crate::field_chrome::field_fill;
use crate::identity_menu::{div, h_flex, v_flex};

const ROW_H: f32 = 30.;
const TRANSLATE_TITLE: &str = "Translate with AI";
const TRANSLATE_PROMPT: (&str, &str) = (
    "finance_standard_items_translate_names",
    "STANDARD_ITEM_NAMES",
);
const CATEGORY_COLS: [Col; 3] = [
    grid::share("Name", 3.),
    grid::fixed("Type", 90.),
    grid::share("Local", 2.),
];
const CURRENCY_COLS: [Col; 4] = [
    grid::fixed("Code", 80.),
    grid::grow("Name"),
    grid::fixed("Symbol", 80.),
    grid::amount("Subdivision", 100.),
];
const ITEM_COLS: [Col; 3] = [
    grid::share("Name", 3.),
    grid::share("English", 3.),
    grid::share("Category", 2.),
];

/// Which catalog a window edits.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CatalogKind {
    Categories,
    Currencies,
    StandardItems,
}

impl CatalogKind {
    fn title(self) -> &'static str {
        match self {
            Self::Categories => "Categories",
            Self::Currencies => "Currencies",
            Self::StandardItems => "Standard Items",
        }
    }

    /// One record in messages.
    fn noun(self) -> &'static str {
        match self {
            Self::Categories => "category",
            Self::Currencies => "currency",
            Self::StandardItems => "standard item",
        }
    }

    fn size(self) -> (f32, f32) {
        match self {
            Self::Categories => (720., 520.),
            Self::Currencies => (640., 500.),
            Self::StandardItems => (820., 560.),
        }
    }

    fn cols(self) -> &'static [Col] {
        match self {
            Self::Categories => &CATEGORY_COLS,
            Self::Currencies => &CURRENCY_COLS,
            Self::StandardItems => &ITEM_COLS,
        }
    }
}

struct CatalogRow {
    id: i64,
    cells: Vec<String>,
    /// Cell with an icon, and the name of the icon.
    icon: Option<(usize, &'static str)>,
}

struct CatalogView {
    kind: CatalogKind,
    db: FinanceDb,
    root: PathBuf,
    default_code: String,
    rows: Vec<CatalogRow>,
    selected: Option<i64>,
    scroll: ScrollHandle,
    refresh: Rc<dyn Fn(&mut App)>,
    focus: FocusHandle,
}
dialog_view!(CatalogView);

impl CatalogView {
    fn reload(&mut self) {
        let db = &self.db;
        self.default_code = db.default_currency().map(|row| row.0).unwrap_or_default();
        self.rows = match self.kind {
            CatalogKind::Categories => db
                .categories()
                .unwrap_or_default()
                .into_iter()
                .map(|row| CatalogRow {
                    id: row.id,
                    icon: Some((0, resolve_category_lucide(&row.icon, &row.icon_lucide))),
                    cells: vec![
                        row.name,
                        TYPES[usize::from(row.category_type == 1)].into(),
                        row.name_local,
                    ],
                })
                .collect(),
            CatalogKind::Currencies => db
                .currencies()
                .unwrap_or_default()
                .into_iter()
                .map(|row| CatalogRow {
                    id: row.id,
                    icon: None,
                    cells: vec![row.code, row.name, row.symbol, row.subdivision.to_string()],
                })
                .collect(),
            CatalogKind::StandardItems => {
                let categories = db.categories().unwrap_or_default();
                db.standard_items()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(id, name, english, category)| {
                        let found = categories.iter().find(|row| row.name == category);
                        let income = found.is_some_and(|row| row.category_type == 1);
                        let suffix = if income { " (Income)" } else { "" };
                        CatalogRow {
                            id,
                            icon: found.map(|row| {
                                (2, resolve_category_lucide(&row.icon, &row.icon_lucide))
                            }),
                            cells: vec![name, english, format!("{category}{suffix}")],
                        }
                    })
                    .collect()
            }
        };
        if !self.rows.iter().any(|row| Some(row.id) == self.selected) {
            self.selected = None;
        }
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        self.reload();
        (self.refresh)(cx);
        cx.notify();
    }

    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let p = Palette::from_dark(dark);
        let any = self.selected.is_some();
        let toolbar = h_flex()
            .gap_2()
            .items_center()
            .flex_shrink_0()
            .child(
                Button::new("fin-cat-add")
                    .primary()
                    .icon(LucideIcon::Plus)
                    .label("Add")
                    .on_click(cx.listener(|this, _, _, cx| this.edit(None, cx))),
            )
            .child(
                Button::new("fin-cat-edit")
                    .icon(LucideIcon::Pencil)
                    .label("Edit")
                    .disabled(!any)
                    .on_click(cx.listener(|this, _, _, cx| this.edit(this.selected, cx))),
            )
            .child(
                Button::new("fin-cat-delete")
                    .icon(LucideIcon::Trash)
                    .label("Delete")
                    .disabled(!any)
                    .on_click(cx.listener(|this, _, _, cx| this.delete(cx))),
            )
            .map(|el| match self.kind {
                CatalogKind::Categories => el.child(
                    Button::new("fin-cat-copy")
                        .icon(LucideIcon::ClipboardCopy)
                        .label("Copy as Text")
                        .on_click(cx.listener(|this, _, _, cx| this.copy_as_text(cx))),
                ),
                CatalogKind::Currencies => el.child(
                    Button::new("fin-cat-default")
                        .icon(LucideIcon::Star)
                        .label("Set Default")
                        .disabled(!any)
                        .on_click(cx.listener(|this, _, _, cx| this.set_default(cx))),
                ),
                CatalogKind::StandardItems => el.child(
                    Button::new("fin-cat-translate")
                        .icon(LucideIcon::Sparkles)
                        .label(TRANSLATE_TITLE)
                        .on_click(cx.listener(|this, _, _, cx| this.translate(cx))),
                ),
            })
            .child(div().flex_1())
            .when(self.kind == CatalogKind::Currencies, |el| {
                el.child(
                    div()
                        .text_sm()
                        .text_color(p.text_secondary)
                        .child(format!("Default currency: {}", self.default_code)),
                )
            });
        let count = self.rows.len();
        let table = crate::scroll_pane::vertical(
            "fin-catalog",
            &self.scroll,
            crate::scroll_pane::rows(&self.scroll, window, ROW_H, count, |index| {
                self.row(index, &p, cx)
            }),
        )
        .into_any_element();
        let footer = h_flex().flex_shrink_0().justify_end().child(
            Button::new("fin-cat-close")
                .icon(LucideIcon::X)
                .label("Close")
                .on_click(|_, window, _| window.remove_window()),
        );
        v_flex()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(crate::text_result::close_on_escape)
            .bg(crate::dialog_chrome::fill(cx))
            .child(crate::dialog_chrome::title_bar(
                self.kind.title(),
                window,
                cx,
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap_2()
                    .child(toolbar)
                    .child(
                        v_flex()
                            .flex_1()
                            .min_h_0()
                            .child(grid::header(self.kind.cols(), &p))
                            .child(table),
                    )
                    .child(footer),
            )
    }

    fn row(&self, index: usize, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let row = &self.rows[index];
        let id = row.id;
        let selected = self.selected == Some(id);
        let view = cx.entity();
        grid::row(selected, p)
            .id(("fin-catalog", id as usize))
            .h_full()
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, _, cx| {
                    this.selected = Some(id);
                    cx.notify();
                }),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                this.selected = Some(id);
                if event.click_count() >= 2 {
                    this.edit(Some(id), cx);
                }
                cx.notify();
            }))
            .context_menu(move |menu, _, cx| {
                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                menu.item(view_item(
                    "Edit",
                    LucideIcon::Pencil,
                    view.clone(),
                    move |this, _, cx| this.edit(Some(id), cx),
                ))
                .separator()
                .item(view_item(
                    "Delete",
                    LucideIcon::Trash,
                    view.clone(),
                    |this, _, cx| this.delete(cx),
                ))
            })
            .children(self.kind.cols().iter().zip(&row.cells).enumerate().map(
                |(column, (col, text))| {
                    let icon = row.icon.filter(|(at, _)| *at == column);
                    let Some((_, name)) = icon else {
                        return grid::text(col, text.clone(), p.text);
                    };
                    grid::cell(col)
                        .flex()
                        .gap_2()
                        .items_center()
                        .when_some(lucide_icon(name), |el, icon| {
                            el.child(
                                Icon::new(icon)
                                    .with_size(px(16.))
                                    .flex_shrink_0()
                                    .text_color(hexa(category_color(name), 1.)),
                            )
                        })
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_sm()
                                .text_color(p.text)
                                .child(text.clone()),
                        )
                },
            ))
            .into_any_element()
    }

    fn copy_as_text(&mut self, cx: &mut Context<Self>) {
        let dark = Theme::global(cx).is_dark();
        let names: Vec<&str> = self.rows.iter().map(|row| row.cells[0].as_str()).collect();
        if names.is_empty() {
            let text = "No categories found in the database.";
            return open_message(cx, dark, "No Categories", text);
        }
        cx.write_to_clipboard(ClipboardItem::new_string(names.join("\n")));
        let text = format!("Copied {} categories to clipboard", names.len());
        crate::toast::show(cx, &text, 2000, false);
    }

    fn set_default(&mut self, cx: &mut Context<Self>) {
        let dark = Theme::global(cx).is_dark();
        let row = self.rows.iter().find(|row| Some(row.id) == self.selected);
        let Some(code) = row.map(|row| row.cells[0].clone()) else {
            return open_message(cx, dark, "Error", "Select a currency");
        };
        if matches!(self.db.set_default_currency(&code), Ok(true)) {
            self.changed(cx);
            let text = format!("Default currency set to {code}");
            open_message(cx, dark, "Success", &text);
        } else {
            open_message(cx, dark, "Error", "Failed to set default currency");
        }
    }

    fn delete(&mut self, cx: &mut Context<Self>) {
        let dark = Theme::global(cx).is_dark();
        let noun = self.kind.noun();
        let row = self.rows.iter().find(|row| Some(row.id) == self.selected);
        let Some(row) = row else {
            return open_message(cx, dark, "Error", "Select a row to delete");
        };
        let id = row.id;
        let text = format!("Are you sure you want to delete {noun} '{}'?", row.cells[0]);
        let view = cx.entity();
        open_question(cx, dark, "Confirm Delete", &text, YES_NO, move |cx, yes| {
            if !yes {
                return;
            }
            view.update(cx, |this, cx| {
                if let Err(err) = this.delete_record(id) {
                    open_message(cx, dark, "Error", &err);
                }
                this.changed(cx);
            });
        });
    }

    fn delete_record(&self, id: i64) -> Result<(), String> {
        let db = &self.db;
        let result = match self.kind {
            CatalogKind::Categories if db.category_in_use(id).unwrap_or(true) => {
                return Err("The category is used by transactions.".into());
            }
            CatalogKind::Categories => db.delete_category(id),
            CatalogKind::Currencies if db.currency_in_use(id).unwrap_or(true) => {
                return Err("The currency is used by transactions or accounts.".into());
            }
            CatalogKind::Currencies => db.delete_currency(id),
            CatalogKind::StandardItems => db.delete_standard_item(id),
        };
        result.map_err(|err| format!("Failed to delete {}: {err:#}", self.kind.noun()))
    }

    /// Edit the record, or add a new one.
    fn edit(&mut self, id: Option<i64>, cx: &mut Context<Self>) {
        let dark = Theme::global(cx).is_dark();
        let db = &self.db;
        let text = |label, value: &str| (label, FieldKind::Text(value.to_string()));
        let fields = match self.kind {
            CatalogKind::Categories => {
                let rows = db.categories().unwrap_or_default();
                let row = rows.iter().find(|row| Some(row.id) == id);
                let get = |field: fn(&super::Category) -> &str| row.map_or("", field);
                vec![
                    text("Name:", get(|row| &row.name)),
                    text("Local:", get(|row| &row.name_local)),
                    (
                        "Type:",
                        FieldKind::Choice(
                            TYPES.map(String::from).to_vec(),
                            Some(usize::from(row.is_some_and(|row| row.category_type == 1))),
                        ),
                    ),
                    text("Emoji:", get(|row| &row.icon)),
                    text("Lucide icon:", get(|row| &row.icon_lucide)),
                ]
            }
            CatalogKind::Currencies => {
                let row = id.and_then(|id| db.currency_by_id(id).ok().flatten());
                let row = row.as_ref();
                let subdivision = row.map_or(100, |row| row.subdivision).to_string();
                vec![
                    text("Code:", row.map_or("", |row| &row.code)),
                    text("Name:", row.map_or("", |row| &row.name)),
                    text("Symbol:", row.map_or("", |row| &row.symbol)),
                    text("Subdivision:", &subdivision),
                ]
            }
            CatalogKind::StandardItems => {
                let row = id.and_then(|id| db.standard_item_by_id(id).ok().flatten());
                let (name, english, category) = row.unwrap_or_default();
                let names: Vec<String> = db
                    .categories()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|row| row.name)
                    .collect();
                let index = names.iter().position(|name| *name == category);
                vec![
                    text("Name:", &name),
                    text("English:", &english),
                    ("Category:", FieldKind::Choice(names, index)),
                ]
            }
        };
        let action = if id.is_some() { "Edit" } else { "Add" };
        let title = match self.kind {
            CatalogKind::Categories => format!("{action} Category"),
            CatalogKind::Currencies => format!("{action} Currency"),
            CatalogKind::StandardItems => format!("{action} Standard Item"),
        };
        let view = cx.entity();
        let save = move |cx: &mut App, values: &[String]| {
            view.update(cx, |this, cx| {
                this.save_record(id, values)?;
                this.changed(cx);
                Ok(())
            })
        };
        open_record(cx, dark, title, fields, Rc::new(save));
    }

    fn save_record(&self, id: Option<i64>, values: &[String]) -> Result<(), String> {
        let db = &self.db;
        let value = |index: usize| values[index].trim();
        let result = match self.kind {
            CatalogKind::Categories => {
                let name = capitalize_first(value(0));
                if name.is_empty() {
                    return Err("Category name cannot be empty".into());
                }
                let local = capitalize_first(value(1));
                let kind = i64::from(value(2) == TYPES[1]);
                let (emoji, lucide) = (value(3), value(4));
                match id {
                    Some(id) => db.update_category(id, &name, kind, &local, emoji, lucide),
                    None => db
                        .add_category_details(&name, kind, emoji, &local, lucide)
                        .map(drop),
                }
            }
            CatalogKind::Currencies => {
                let code = value(0).to_uppercase();
                let name = capitalize_first(value(1));
                let symbol = value(2);
                if code.is_empty() || name.is_empty() || symbol.is_empty() {
                    return Err("Code, name, and symbol are required".into());
                }
                let subdivision = value(3).parse::<i64>().ok().filter(|value| *value > 0);
                let Some(subdivision) = subdivision else {
                    return Err("Subdivision must be a positive whole number".into());
                };
                match id {
                    Some(id) => db.update_currency(id, &code, &name, symbol, subdivision),
                    None => db.add_currency(&code, &name, symbol, subdivision).map(drop),
                }
            }
            CatalogKind::StandardItems => {
                let name = capitalize_first(value(0));
                let english = capitalize_first(value(1));
                if name.is_empty() {
                    return Err("Name cannot be empty".into());
                }
                let Some(category) = db.category_id_by_name(value(2)).ok().flatten() else {
                    return Err("Select a category".into());
                };
                let taken = db
                    .standard_items()
                    .unwrap_or_default()
                    .iter()
                    .any(|(other, item, _, _)| item.trim() == name && Some(*other) != id);
                if taken {
                    return Err(format!("Standard item '{name}' already exists"));
                }
                match id {
                    Some(id) => db.update_standard_item(id, &name, &english, category),
                    None => db.add_standard_item_details(&name, &english, category),
                }
            }
        };
        result.map_err(|err| format!("Failed to save {}: {err:#}", self.kind.noun()))
    }

    /// English names of the items: known ones from the transactions, the rest from AI.
    fn translate(&mut self, cx: &mut Context<Self>) {
        let dark = Theme::global(cx).is_dark();
        let missing: Vec<String> = self
            .rows
            .iter()
            .filter(|row| row.cells[1].trim().is_empty())
            .map(|row| row.cells[0].trim().to_string())
            .collect();
        if missing.is_empty() {
            let text = "All standard items already have English names.";
            return open_message(cx, dark, TRANSLATE_TITLE, text);
        }
        let mut known = Vec::new();
        let mut names = Vec::new();
        for name in missing {
            match self.db.known_english(&name).ok().flatten() {
                Some(english) => known.push((name, english)),
                None => names.push(name),
            }
        }
        let filled = self.save_english(&known);
        if filled > 0 {
            self.changed(cx);
        }
        if names.is_empty() {
            let text = format!("Filled {filled} name(s) from existing database translations.");
            return open_message(cx, dark, TRANSLATE_TITLE, &text);
        }
        let sent = names.len();
        let root = self.root.clone();
        let view = cx.entity();
        let job = move || ask_translations(&root, TRANSLATE_PROMPT, &names);
        let toast = "Translating standard items…";
        crate::markdown::template_ai::run(cx, toast, job, move |cx, answer| {
            let pairs = match answer {
                None => return,
                Some(Ok(pairs)) => pairs,
                Some(Err(err)) => return open_message(cx, dark, TRANSLATE_TITLE, &err),
            };
            let summary = format!(
                "Already filled from database before AI: {filled}.\nNames sent to AI: {sent}. AI returned {} translation(s).",
                pairs.len()
            );
            review_translations(cx, dark, summary, pairs, move |cx, pairs| {
                view.update(cx, |this, cx| {
                    let applied = this.save_english(&pairs);
                    this.changed(cx);
                    let text = format!(
                        "Applied {applied} translation(s). Previously filled from DB: {filled}."
                    );
                    open_message(cx, dark, TRANSLATE_TITLE, &text);
                });
            });
        });
    }

    fn save_english(&self, pairs: &[(String, String)]) -> usize {
        let save = |name: &str, english: &str| {
            let row = self.rows.iter().find(|row| row.cells[0].trim() == name)?;
            let (name, _, category) = self.db.standard_item_by_id(row.id).ok()??;
            let category = self.db.category_id_by_name(&category).ok()??;
            self.db
                .update_standard_item(row.id, &name, english, category)
                .ok()
        };
        pairs
            .iter()
            .filter(|(name, english)| save(name.trim(), english).is_some())
            .count()
    }
}

/// Open a catalog window. `refresh` runs on the app after a successful change.
pub fn open_catalog(
    cx: &mut App,
    dark: bool,
    kind: CatalogKind,
    db_path: PathBuf,
    project_root: PathBuf,
    refresh: impl Fn(&mut App) + 'static,
) {
    let db = match FinanceDb::open(db_path, &project_root) {
        Ok(db) => db,
        Err(err) => return open_message(cx, dark, kind.title(), &format!("{err:#}")),
    };
    let (width, height) = kind.size();
    open_dialog_with(cx, dark, kind.title(), width, height, move |focus, _, _| {
        let mut view = CatalogView {
            kind,
            db,
            root: project_root,
            default_code: String::new(),
            rows: Vec::new(),
            selected: None,
            scroll: ScrollHandle::new(),
            refresh: Rc::new(refresh),
            focus,
        };
        view.reload();
        view
    });
}

// Record

const TYPES: [&str; 2] = ["Expense", "Income"];

enum FieldKind {
    Text(String),
    Choice(Vec<String>, Option<usize>),
}

enum Field {
    Text(Entity<InputState>),
    Choice(Entity<SelectState<SearchableVec<String>>>),
}

type SaveRecord = Rc<dyn Fn(&mut App, &[String]) -> Result<(), String>>;

/// Form of one record. It stays open while the values are not accepted.
struct RecordView {
    title: String,
    fields: Vec<(&'static str, Field)>,
    save: SaveRecord,
    focus: FocusHandle,
}
dialog_view!(RecordView);

impl RecordView {
    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let values: Vec<String> = self
            .fields
            .iter()
            .map(|(_, field)| match field {
                Field::Text(input) => input.read(cx).value().to_string(),
                Field::Choice(select) => {
                    let value = select.read(cx).selected_value().cloned();
                    value.unwrap_or_default()
                }
            })
            .collect();
        let dark = Theme::global(cx).is_dark();
        let save = Rc::clone(&self.save);
        match save(cx, &values) {
            Ok(()) => window.remove_window(),
            Err(err) => open_message(cx, dark, "Error", &err),
        }
    }

    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fill = field_fill(cx);
        let rows = self.fields.iter().map(|(label, field)| {
            h_flex()
                .w_full()
                .gap_2()
                .items_center()
                .child(div().w(px(100.)).flex_shrink_0().text_sm().child(*label))
                .child(div().flex_1().min_w_0().map(|el| match field {
                    Field::Text(input) => el.child(Input::new(input).w_full().bg(fill)),
                    Field::Choice(select) => el.child(Select::new(select).bg(fill)),
                }))
        });
        let body = v_flex().w_full().p_3().gap_2().children(rows).child(
            h_flex()
                .pt_1()
                .gap_2()
                .justify_end()
                .child(
                    Button::new("fin-record-cancel")
                        .icon(LucideIcon::X)
                        .label("Cancel")
                        .on_click(|_, window, _| window.remove_window()),
                )
                .child(primary_ok_with(
                    "OK",
                    cx.listener(|this, _, window, cx| this.accept(window, cx)),
                )),
        );
        let on_key = cx.listener(|this, key: &DialogKey, window, cx| match key {
            DialogKey::Accept => this.accept(window, cx),
            DialogKey::Cancel => window.remove_window(),
            DialogKey::Move(_) => {}
        });
        let focus = self.focus.clone();
        dialog_shell(&self.title, body, 560., &focus, on_key, window, cx)
    }
}

fn open_record(
    cx: &mut App,
    dark: bool,
    title: String,
    fields: Vec<(&'static str, FieldKind)>,
    save: SaveRecord,
) {
    let height = 110. + fields.len() as f32 * 42.;
    let name = title.clone();
    open_dialog_with(cx, dark, &name, 460., height, move |focus, window, cx| {
        let fields: Vec<(&'static str, Field)> = fields
            .into_iter()
            .map(|(label, kind)| {
                let field = match kind {
                    FieldKind::Text(value) => {
                        let input = cx.new(|cx| InputState::new(window, cx).default_value(value));
                        cx.subscribe_in(
                            &input,
                            window,
                            |this: &mut RecordView, _, event, window, cx| {
                                use gpui_kit::component::input::InputEvent;
                                if matches!(event, InputEvent::PressEnter { .. }) {
                                    this.accept(window, cx);
                                }
                            },
                        )
                        .detach();
                        Field::Text(input)
                    }
                    FieldKind::Choice(items, index) => Field::Choice(cx.new(|cx| {
                        let index = index.map(IndexPath::new);
                        SelectState::new(SearchableVec::new(items), index, window, cx)
                    })),
                };
                (label, field)
            })
            .collect();
        if let Some((_, Field::Text(input))) = fields.first() {
            input.read(cx).focus_handle(cx).focus(window, cx);
        }
        RecordView {
            title,
            fields,
            save,
            focus,
        }
    });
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
        crate::dialog_chrome::fit_height(content, 900., window, cx).into_any_element()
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
    // First guess; `fit_height` sets the real height. Tall forms such as Edit icon
    // need room for every field, otherwise the last rows sit under the buttons.
    let height = (120.0 + fields.len() as f32 * 64.0).min(900.0);
    let bounds = Bounds::centered(None, size(px(520.), px(height)), cx);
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
