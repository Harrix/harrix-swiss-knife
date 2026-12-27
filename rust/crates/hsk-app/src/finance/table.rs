//! Transactions tab: the filter and the table grouped by days and months.

use std::collections::{BTreeMap, HashMap};

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent};
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::select::Select;
use gpui_kit::component::theme::Theme;
use gpui_kit::component::{Icon, IndexPath, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::db::{TransactionRow, TxFilter};
use super::format::{format_amount, format_amount_with_currency, parse_amount};
use super::grid::{self, Col};
use super::icons::{category_color, lucide_icon, resolve_category_lucide};
use super::{forms, hexa, px_f32, tags, DateTarget, FinanceView, Palette, MONTHS_FULL};
use crate::app_menu::view_item;
use crate::dialog_parts::open_message;
use crate::field_chrome::field_fill;
use crate::identity_menu::{div, h_flex, v_flex, IdentityDiv};
use crate::soft_calendar::CivilDate;

const VISIBILITY_KEY: &str = "finance_transactions_column_visibility";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TxCol {
    Id,
    Description,
    English,
    Amount,
    Category,
    Currency,
    Date,
    Tag,
}

impl TxCol {
    /// Columns the header menu can hide: the key in the config and the menu label.
    const OPTIONAL: [(Self, &'static str, &'static str); 6] = [
        (Self::Id, "record_id", "Show record ID"),
        (Self::English, "english", "Show English"),
        (Self::Amount, "amount", "Show Amount"),
        (Self::Category, "category", "Show Category"),
        (Self::Currency, "currency", "Show Currency"),
        (Self::Tag, "tag", "Show Tag"),
    ];

    fn col(self) -> Col {
        match self {
            Self::Id => grid::fixed("ID", 52.),
            Self::Description => grid::share("Description", 5.),
            Self::English => grid::share("English", 2.),
            Self::Amount => grid::amount("Amount", 132.),
            Self::Category => grid::share_from("Category", 2., 84.),
            Self::Currency => grid::fixed("Currency", 64.),
            Self::Date => grid::fixed("Date", 84.),
            Self::Tag => grid::fixed("Tag", 110.),
        }
    }
}

/// Hidden columns of the transactions table.
pub(super) fn load_hidden_columns(root: &std::path::Path) -> Vec<TxCol> {
    let path = crate::config::config_file_path(root);
    let config = harrix_rslib::dev::config_load(&path, true, false).unwrap_or_default();
    let saved = config.get(VISIBILITY_KEY);
    TxCol::OPTIONAL
        .iter()
        .filter(|(_, key, _)| {
            saved
                .and_then(|saved| saved.get(key))
                .and_then(serde_json::Value::as_bool)
                == Some(false)
        })
        .map(|(column, _, _)| *column)
        .collect()
}

#[derive(Clone)]
pub(super) enum TxItem {
    Month(String, Flow),
    /// The flag is the background of every other day.
    Day(String, Flow, bool),
    Row(usize, bool),
}

/// Income and expenses in the default currency.
#[derive(Clone, Copy, Default)]
pub(super) struct Flow {
    income: f64,
    expense: f64,
}

fn month_banner(month_key: &str, current: bool) -> String {
    let label = month_key
        .split_once('-')
        .and_then(|(year, month)| {
            let name = MONTHS_FULL.get(month.parse::<usize>().ok()?.checked_sub(1)?)?;
            Some(format!("{name} {year}"))
        })
        .unwrap_or_else(|| month_key.to_string());
    if current {
        format!("Current month · {label}")
    } else {
        label
    }
}

/// Days and months above the rows. `flows` has the totals by day and by month.
fn group_rows(days: &[&str], flows: &HashMap<String, Flow>, current_month: &str) -> Vec<TxItem> {
    let flow = |key: &str| flows.get(key).copied().unwrap_or_default();
    let mut items = Vec::with_capacity(days.len() + days.len() / 2);
    if flows.contains_key(current_month) {
        items.push(TxItem::Month(
            current_month.to_string(),
            flow(current_month),
        ));
    }
    let (mut last_day, mut last_month) = ("", "");
    let mut odd = true;
    for (index, day) in days.iter().enumerate() {
        if *day != last_day {
            let month = day.get(..7).unwrap_or(day);
            if month != last_month && month != current_month {
                items.push(TxItem::Month(month.to_string(), flow(month)));
            }
            odd = !odd;
            items.push(TxItem::Day(day.to_string(), flow(day), odd));
            (last_day, last_month) = (day, month);
        }
        items.push(TxItem::Row(index, odd));
    }
    items
}

impl FinanceView {
    pub(super) fn watch_filter(&self, window: &mut Window, cx: &mut Context<Self>) {
        for input in [&self.search_input, &self.filter_from, &self.filter_to] {
            let is_date = input != &self.search_input;
            cx.subscribe(input, move |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) && (!is_date || this.use_date_filter) {
                    this.apply_filter(cx);
                }
            })
            .detach();
        }
        for select in [
            &self.filter_type,
            &self.filter_category,
            &self.filter_currency,
        ] {
            Self::on_select(select, window, cx, |this, _, cx| this.apply_filter(cx));
        }
        cx.subscribe_in(&self.cell_input, window, |this, _, event, _, cx| {
            if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                this.commit_cell_edit(cx);
            }
        })
        .detach();
        let entity = cx.entity().downgrade();
        self.tx_list.set_scroll_handler(move |event, window, cx| {
            if crate::table_list::near_end(event.visible_range.end, event.count, event.is_scrolled)
            {
                // The list stays mutably borrowed for this scroll, so loading waits.
                let _ = entity.update(cx, |this, cx| {
                    if this.show_all || !this.tx_has_more || this.tx_autoload.get() {
                        return;
                    }
                    this.tx_autoload.set(true);
                    cx.defer_in(window, |this, _, cx| {
                        this.tx_autoload.set(false);
                        this.load_more_transactions(cx);
                    });
                });
            }
        });
    }

    fn current_filter(&self, cx: &App) -> TxFilter {
        let filled = |text: String| (!text.trim().is_empty()).then_some(text);
        let chosen = |select| {
            filled(Self::selected_text(select, cx)).filter(|text| !text.starts_with("All "))
        };
        let date = |input: &Entity<_>| self.date_filter_value(input, cx);
        TxFilter {
            description: filled(self.search_input.read(cx).value().to_string()),
            category_type: match Self::selected_text(&self.filter_type, cx).as_str() {
                "Expense" => Some(0),
                "Income" => Some(1),
                _ => None,
            },
            category_name: chosen(&self.filter_category),
            currency_code: chosen(&self.filter_currency)
                .and_then(|text| text.split_whitespace().last().map(str::to_string)),
            date_from: date(&self.filter_from),
            date_to: date(&self.filter_to),
        }
    }

    /// A date that is still being typed does not filter.
    fn date_filter_value(
        &self,
        input: &Entity<gpui_kit::component::input::InputState>,
        cx: &App,
    ) -> Option<String> {
        if !self.use_date_filter {
            return None;
        }
        CivilDate::parse(input.read(cx).value().trim()).map(CivilDate::format)
    }

    /// Filters that are on, without the search text.
    fn filter_count(&self, filter: &TxFilter) -> usize {
        usize::from(filter.category_type.is_some())
            + usize::from(filter.category_name.is_some())
            + usize::from(filter.currency_code.is_some())
            + usize::from(self.use_date_filter)
    }

    fn filter_active(&self, cx: &App) -> bool {
        let filter = self.current_filter(cx);
        filter.description.is_some() || self.filter_count(&filter) > 0
    }

    /// Show the table from its start after another filter was set.
    pub(super) fn apply_filter(&mut self, cx: &mut Context<Self>) {
        self.tx_limit = self.initial_count;
        self.tx_list_to_top();
        self.reload_transactions(cx);
    }

    pub(super) fn tx_list_to_top(&self) {
        self.tx_list.scroll_to(ListOffset::default());
    }

    pub(super) fn clear_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        for select in [
            &self.filter_type,
            &self.filter_category,
            &self.filter_currency,
        ] {
            select.update(cx, |state, cx| {
                state.set_selected_index(Some(IndexPath::new(0)), window, cx);
            });
        }
        self.use_date_filter = false;
        self.apply_filter(cx);
    }

    pub(super) fn filter_by_category(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        Self::select_text(&self.filter_category, name, window, cx);
        self.apply_filter(cx);
    }

    fn request_tx_autoload(&self, window: &Window, cx: &mut Context<Self>) {
        if self.show_all
            || !self.tx_has_more
            || self.tx_autoload.get()
            || !crate::table_list::near_bottom(&self.tx_list)
        {
            return;
        }
        self.tx_autoload.set(true);
        cx.defer_in(window, |this, _, cx| {
            this.tx_autoload.set(false);
            if crate::table_list::near_bottom(&this.tx_list) {
                this.load_more_transactions(cx);
            }
        });
    }

    fn load_more_transactions(&mut self, cx: &mut Context<Self>) {
        if self.show_all || !self.tx_has_more {
            return;
        }
        self.tx_limit += self.load_more;
        let previous = self.tx_items.len();
        self.read_transactions(cx);
        crate::table_list::append(&self.tx_list, previous, self.tx_items.len());
    }

    /// Read the rows again and keep the scroll position.
    pub(super) fn reload_transactions(&mut self, cx: &mut Context<Self>) {
        let top = self.tx_list.logical_scroll_top();
        self.read_transactions(cx);
        crate::table_list::reset(&self.tx_list, self.tx_items.len());
        if top.item_ix < self.tx_items.len() {
            self.tx_list.scroll_to(top);
        }
        self.selected_tx
            .retain(|id| self.transactions.iter().any(|row| row.id == *id));
        cx.notify();
    }

    fn read_transactions(&mut self, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let filter = self.current_filter(cx);
        let limit = if self.show_all {
            i64::MAX / 4
        } else {
            self.tx_limit
        };
        match db.transactions(&filter, limit, 0) {
            Ok(rows) => {
                self.tx_has_more = !self.show_all && rows.len() as i64 >= limit;
                self.transactions = rows;
            }
            Err(err) => self.status = format!("Transactions: {err:#}"),
        }
        self.tx_filtered = self.filter_active(cx);
        if self.tx_filtered {
            // A flat list: the date has its own column, and days still differ in color.
            let mut odd = false;
            self.tx_items = (0..self.transactions.len())
                .map(|index| {
                    let day = self.transactions[index].day();
                    if index > 0 && self.transactions[index - 1].day() != day {
                        odd = !odd;
                    }
                    TxItem::Row(index, odd)
                })
                .collect();
            return;
        }
        let mut flows: HashMap<String, Flow> = HashMap::new();
        for row in &self.transactions {
            let value = self.in_default_currency(row);
            for key in [row.day(), row.day().get(..7).unwrap_or(row.day())] {
                let flow = flows.entry(key.to_string()).or_default();
                if row.is_income() {
                    flow.income += value;
                } else {
                    flow.expense += value;
                }
            }
        }
        let today = CivilDate::today().format();
        let days: Vec<&str> = self.transactions.iter().map(TransactionRow::day).collect();
        self.tx_items = group_rows(&days, &flows, &today[..7]);
    }

    fn in_default_currency(&self, row: &TransactionRow) -> f64 {
        let amount = row.amount_major();
        self.db
            .as_ref()
            .and_then(|db| {
                db.convert_amount(amount, row.currency_id, self.default_id, Some(row.day()))
                    .ok()
            })
            .unwrap_or(amount)
    }

    /// Text at the left of the status bar.
    pub(super) fn list_status(&self) -> String {
        let mut parts = Vec::new();
        if self.tx_filtered {
            parts.push("Filtered".to_string());
        }
        if !self.transactions.is_empty() {
            parts.push(format!("{} loaded", self.transactions.len()));
        }
        if self.tx_has_more {
            parts.push("more below".into());
        }
        parts.join(" · ")
    }

    pub(super) fn selection_status(&self) -> String {
        let rows = self.selected_rows();
        if rows.is_empty() {
            return String::new();
        }
        let total: f64 = rows
            .iter()
            .map(|row| {
                let value = self.in_default_currency(row);
                if row.is_income() {
                    value
                } else {
                    -value
                }
            })
            .sum();
        format!(
            "{} {} selected · sum {}",
            rows.len(),
            if rows.len() == 1 { "row" } else { "rows" },
            format_amount_with_currency(total, &self.default_symbol)
        )
    }

    fn selected_rows(&self) -> Vec<&TransactionRow> {
        self.transactions
            .iter()
            .filter(|row| self.selected_tx.contains(&row.id))
            .collect()
    }

    fn click_row(
        &mut self,
        id: i64,
        modifiers: Modifiers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.notify();
        let position = |id: i64| self.transactions.iter().position(|row| row.id == id);
        let Some(index) = position(id) else {
            return;
        };
        if modifiers.shift {
            let anchor = self.tx_anchor.and_then(position).unwrap_or(index);
            let range = anchor.min(index)..=anchor.max(index);
            self.selected_tx = self.transactions[range].iter().map(|row| row.id).collect();
            return;
        }
        self.tx_anchor = Some(id);
        if modifiers.control {
            if !self.selected_tx.insert(id) {
                self.selected_tx.remove(&id);
            }
            return;
        }
        self.selected_tx = [id].into();
        let row = self.transactions[index].clone();
        self.copy_to_form(&row, window, cx);
    }

    pub(super) fn move_tx_selection(
        &mut self,
        delta: i32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ids: Vec<i64> = self.transactions.iter().map(|row| row.id).collect();
        let current = self
            .tx_anchor
            .and_then(|id| ids.iter().position(|item| *item == id));
        let Some(next) = crate::keyboard_nav::list_step(current, delta, ids.len()) else {
            return;
        };
        self.click_row(ids[next], Modifiers::default(), window, cx);
        self.tx_list.scroll_to_reveal_item(next);
    }

    pub(super) fn open_selected_tx(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self
            .tx_anchor
            .or_else(|| self.selected_tx.iter().copied().next())
        else {
            self.move_tx_selection(1, window, cx);
            return;
        };
        self.begin_cell_edit(id, TxCol::Description, window, cx);
    }

    pub(super) fn copy_selected_tx(&mut self, cx: &mut Context<Self>) {
        let lines: Vec<String> = self
            .selected_rows()
            .into_iter()
            .map(|row| {
                [
                    row.day(),
                    &row.description,
                    &format_amount(row.amount_major(), true, 2),
                    &row.category_name,
                    &row.currency_code,
                    &row.tag,
                ]
                .join("\t")
            })
            .collect();
        if !lines.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(lines.join("\n")));
        }
    }

    pub(super) fn export_transactions(&mut self, prefer_xlsx: bool, cx: &mut Context<Self>) {
        let headers = [
            "Date",
            "Description",
            "Amount",
            "Category",
            "Currency",
            "Tag",
        ]
        .map(String::from)
        .to_vec();
        let rows: Vec<Vec<String>> = self
            .transactions
            .iter()
            .map(|row| {
                vec![
                    row.date.clone(),
                    row.description.clone(),
                    format_amount(row.amount_major(), true, 2),
                    row.category_name.clone(),
                    row.currency_code.clone(),
                    row.tag.clone(),
                ]
            })
            .collect();
        let start = self.project_root.join("temp");
        let suggested = crate::table_export::suggested_name("transactions", prefer_xlsx);
        let view = cx.entity();
        crate::table_export::save_with_dialog(
            cx,
            start,
            suggested,
            headers,
            rows,
            "Transactions".into(),
            move |cx, result| {
                view.update(cx, |this, cx| {
                    this.status = match result {
                        Ok(path) => format!("Exported {}", path.display()),
                        Err(err) => format!("Export failed: {err}"),
                    };
                    cx.notify();
                });
            },
        );
    }

    fn delete_selected_tx(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<i64> = self.selected_rows().iter().map(|row| row.id).collect();
        if ids.is_empty() {
            return open_message(cx, self.dark, "Error", "Select a record to delete");
        }
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let deleted =
            db.in_transaction(|| ids.iter().try_for_each(|id| db.delete_transaction(*id)));
        if let Err(err) = deleted {
            let text = format!("Failed to delete record: {err:#}");
            open_message(cx, self.dark, "Database Error", &text);
        }
        self.selected_tx.clear();
        self.after_transactions_change(cx);
    }

    fn change_selected_dates(&mut self, cx: &mut Context<Self>) {
        let rows = self.selected_rows();
        let ids: Vec<i64> = rows.iter().map(|row| row.id).collect();
        let current = rows.first().map(|row| row.day().to_string());
        let Some(current) = current else {
            return;
        };
        let view = cx.entity();
        forms::ask_date(
            cx,
            self.dark,
            "transaction",
            ids.len(),
            current,
            move |cx, date| {
                view.update(cx, |this, cx| {
                    let Some(db) = this.db.as_ref() else {
                        return;
                    };
                    let saved = db.in_transaction(|| {
                        ids.iter()
                            .try_for_each(|id| db.set_transaction_date(*id, &date))
                    });
                    if let Err(err) = saved {
                        let text = format!("Failed to change date: {err:#}");
                        open_message(cx, this.dark, "Database Error", &text);
                    }
                    this.after_transactions_change(cx);
                });
            },
        );
    }

    fn add_standard_from_tx(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some((db, row)) = self
            .db
            .as_ref()
            .zip(self.transactions.iter().find(|row| row.id == id))
        else {
            return;
        };
        let name = row.description.trim();
        let category = self
            .categories
            .iter()
            .find(|category| category.name == row.category_name);
        let Some(category) = category.filter(|_| !name.is_empty()) else {
            let text = "Selected row has empty description";
            return open_message(cx, self.dark, "Error", text);
        };
        let known = db
            .standard_items()
            .unwrap_or_default()
            .into_iter()
            .find(|(_, item, _, _)| item.trim() == name)
            .map(|(_, _, _, category)| category);
        if let Err(err) = db.add_standard_item(name, category.id) {
            let text = format!("Failed to add standard item: {err:#}");
            return open_message(cx, self.dark, "Error", &text);
        }
        let text = match known {
            None => format!("Added to Standard Items: {name}"),
            Some(old) if old == category.name => format!("Already in Standard Items: {name}"),
            Some(_) => format!("Updated Standard Item: {name}"),
        };
        crate::toast::show(cx, &text, 2000, false);
        self.reload_hint_pools();
    }

    fn open_transactions_by_tag(&mut self, tag: Option<String>, cx: &mut Context<Self>) {
        let Some(path) = self.db.as_ref().map(|db| db.path.clone()) else {
            return;
        };
        let view = cx.entity();
        let root = self.project_root.clone();
        tags::show_transactions_by_tag(cx, self.dark, path, root, tag, move |cx| {
            view.update(cx, |this, cx| {
                this.reload_hint_pools();
                this.reload_transactions(cx);
            });
        });
    }

    fn begin_cell_edit(
        &mut self,
        id: i64,
        col: TxCol,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(row) = self.transactions.iter().find(|row| row.id == id) else {
            return;
        };
        let draft = match col {
            TxCol::Description => row.description.clone(),
            TxCol::Amount => format!("{:.2}", row.amount_major()),
            TxCol::Tag => row.tag.clone(),
            _ => return,
        };
        self.cell_edit = Some((id, col));
        self.cell_input.update(cx, |state, cx| {
            state.set_value(draft, window, cx);
            state.focus(window, cx);
        });
        cx.notify();
    }

    pub(super) fn commit_cell_edit(&mut self, cx: &mut Context<Self>) {
        let Some((id, col)) = self.cell_edit.take() else {
            return;
        };
        cx.notify();
        let draft = self.cell_input.read(cx).value().trim().to_string();
        let row = self.transactions.iter().find(|row| row.id == id).cloned();
        let Some((db, mut row)) = self.db.as_ref().zip(row) else {
            return;
        };
        let mut amount = row.amount_major();
        let error = match col {
            TxCol::Amount => {
                amount = parse_amount(&draft).unwrap_or(0.);
                (amount <= 0.).then_some("Amount must be positive")
            }
            TxCol::Tag => {
                row.tag = draft;
                None
            }
            _ if draft.is_empty() => Some("Enter description"),
            _ => {
                row.description = draft;
                None
            }
        };
        if let Some(error) = error {
            return open_message(cx, self.dark, "Error", error);
        }
        let category = self
            .categories
            .iter()
            .find(|category| category.name == row.category_name);
        let Some(category) = category else {
            return;
        };
        let saved = db.update_transaction(
            id,
            amount,
            &row.description,
            category.id,
            row.currency_id,
            &row.date,
            &row.tag,
        );
        if let Err(err) = saved {
            let text = format!("Failed to save transaction: {err:#}");
            open_message(cx, self.dark, "Database Error", &text);
        }
        self.after_transactions_change(cx);
    }

    fn toggle_column(&mut self, column: TxCol, cx: &mut Context<Self>) {
        if self.tx_hidden.contains(&column) {
            self.tx_hidden.retain(|hidden| *hidden != column);
        } else {
            self.tx_hidden.push(column);
        }
        let visible: BTreeMap<&str, bool> = TxCol::OPTIONAL
            .iter()
            .map(|(column, key, _)| (*key, !self.tx_hidden.contains(column)))
            .collect();
        let folder = self.project_root.join("config");
        let temp = folder.join("config-temp.json");
        if !temp.is_file() {
            let _ = std::fs::write(&temp, "{}\n");
        }
        let _ = harrix_rslib::dev::config_update_value(
            VISIBILITY_KEY,
            serde_json::json!(visible),
            folder.join("config.json"),
            true,
        );
        cx.notify();
    }

    fn tx_columns(&self) -> Vec<TxCol> {
        [
            TxCol::Id,
            TxCol::Description,
            TxCol::English,
            TxCol::Amount,
            TxCol::Category,
            TxCol::Currency,
            TxCol::Date,
            TxCol::Tag,
        ]
        .into_iter()
        .filter(|column| !self.tx_hidden.contains(column))
        // Without groups the date is not above the rows.
        .filter(|column| *column != TxCol::Date || self.tx_filtered)
        .collect()
    }

    // Rendering

    pub(super) fn render_tx_filter(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let filter = self.current_filter(cx);
        let count = self.filter_count(&filter);
        let active = count > 0 || filter.description.is_some();
        let mut label = if count > 0 {
            format!("Filter ({count})")
        } else {
            "Filter".to_string()
        };
        if self.filter_open {
            label.push_str(" ▴");
        }
        let search = crate::field_chrome::wrap_fill_tip(
            &self.search_input,
            window,
            cx,
            Input::new(&self.search_input).prefix(crate::field_chrome::search_prefix(cx)),
            Some("Filters the Description column only"),
            "Clear filter",
        )
        .into_any_element();
        v_flex()
            .w_full()
            .flex_shrink_0()
            .gap_2()
            .child(
                h_flex()
                    .w_full()
                    .gap_2()
                    .items_center()
                    .child(div().id("fin-search").flex_1().min_w_0().child(search))
                    .child(
                        Button::new("fin-filter")
                            .icon(LucideIcon::ListFilter)
                            .label(label)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.filter_open = !this.filter_open;
                                cx.notify();
                            })),
                    )
                    .when(active, |el| {
                        el.child(
                            Button::new("fin-clear-filter")
                                .icon(LucideIcon::Eraser)
                                .label("Clear filter")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.clear_filter(window, cx);
                                })),
                        )
                    }),
            )
            .when(self.filter_open, |el| {
                el.child(self.render_filter_row(window, p, cx))
            })
    }

    fn render_filter_row(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let fill = field_fill(cx);
        let select = |id: &'static str, width: f32, tip: &'static str, state| {
            div()
                .id(id)
                .w(px(width))
                .flex_shrink_0()
                .tooltip(crate::tooltip::hover(tip))
                .child(Select::new(state).bg(fill))
        };
        let dates = self.use_date_filter.then(|| {
            let from = self
                .date_field(
                    "fin-filter-from",
                    DateTarget::FilterFrom,
                    &self.filter_from,
                    window,
                    p,
                    cx,
                )
                .into_any_element();
            let to = self
                .date_field(
                    "fin-filter-to",
                    DateTarget::FilterTo,
                    &self.filter_to,
                    window,
                    p,
                    cx,
                )
                .into_any_element();
            h_flex()
                .gap_2()
                .items_center()
                .child(div().w(px(148.)).child(from))
                .child(div().text_sm().text_color(p.text_secondary).child("to"))
                .child(div().w(px(148.)).child(to))
        });
        h_flex()
            .w_full()
            .gap_2()
            .items_center()
            .flex_wrap()
            .child(select("fin-filter-type", 130., "Type", &self.filter_type))
            .child(select(
                "fin-filter-category",
                200.,
                "Category",
                &self.filter_category,
            ))
            .child(select(
                "fin-filter-currency",
                150.,
                "Currency",
                &self.filter_currency,
            ))
            .child(
                Checkbox::new("fin-use-date")
                    .label("Use date")
                    .tooltip("Filter by date range")
                    .checked(self.use_date_filter)
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.use_date_filter = *checked;
                        this.apply_filter(cx);
                    })),
            )
            .children(dates)
    }

    pub(super) fn render_tx_table(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.request_tx_autoload(window, cx);
        let entity = cx.entity().downgrade();
        let palette = *p;
        let columns = self.tx_columns();
        let header = self.tx_header(&columns, p, cx).into_any_element();
        let body = list(self.tx_list.clone(), move |index, _, cx| {
            entity
                .update(cx, |this, cx| {
                    this.render_tx_item(index, &columns, &palette, cx)
                })
                .unwrap_or_else(|_| div().into_any_element())
        })
        .size_full();
        v_flex()
            .size_full()
            .child(header)
            .child(crate::table_list::frame(
                "fin-tx-table",
                &self.tx_list,
                body,
            ))
    }

    fn tx_header(
        &self,
        columns: &[TxCol],
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let cols: Vec<Col> = columns.iter().map(|column| column.col()).collect();
        let hidden = self.tx_hidden.clone();
        let view = cx.entity();
        grid::header(&cols, p)
            // This list has no scrollbar padding.
            .pr(px(8.))
            .id("fin-tx-header")
            .context_menu(move |menu, _, cx| {
                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                TxCol::OPTIONAL
                    .iter()
                    .fold(menu, |menu, (column, _, label)| {
                        let (view, column) = (view.clone(), *column);
                        menu.item(
                            PopupMenuItem::new(*label)
                                .checked(!hidden.contains(&column))
                                .on_click(move |_, _, cx| {
                                    view.update(cx, |this, cx| this.toggle_column(column, cx));
                                }),
                        )
                    })
            })
    }

    fn render_tx_item(
        &self,
        index: usize,
        columns: &[TxCol],
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match self.tx_items.get(index) {
            Some(TxItem::Month(key, flow)) => {
                let current = index == 0 && CivilDate::today().format().starts_with(key.as_str());
                let fill = if self.dark {
                    hexa(0xFF_FF_FF, 0.11)
                } else {
                    hexa(0xF0_F0_F0, 1.)
                };
                self.total_row(month_banner(key, current), *flow, columns, p)
                    .min_h(px(36.))
                    .bg(fill)
                    .into_any_element()
            }
            Some(TxItem::Day(day, flow, odd)) => self
                .total_row(day.clone(), *flow, columns, p)
                .bg(grid::band(*odd, self.dark))
                .into_any_element(),
            Some(TxItem::Row(row, odd)) => match self.transactions.get(*row) {
                Some(row) => self
                    .transaction_row(row, *odd, columns, p, cx)
                    .into_any_element(),
                None => div().into_any_element(),
            },
            None => div().into_any_element(),
        }
    }

    /// Row of a day or a month; its totals end where the amounts end.
    fn total_row(&self, label: String, flow: Flow, columns: &[TxCol], p: &Palette) -> IdentityDiv {
        let money = |value: f64| format_amount_with_currency(value, &self.default_symbol);
        let spent = flow.expense > 0.;
        let earned = flow.income > 0.;
        let expense = if earned { "Expenses" } else { "Total" };
        let totals = h_flex()
            .ml_auto()
            .gap_4()
            .items_center()
            .text_sm()
            .font_weight(FontWeight::BOLD)
            .whitespace_nowrap()
            .when(earned, |el| {
                el.child(
                    div()
                        .text_color(p.success)
                        .child(format!("Income: +{}", money(flow.income))),
                )
            })
            .when(spent, |el| {
                el.child(
                    div()
                        .text_color(p.text)
                        .child(format!("{expense}: {}", money(-flow.expense))),
                )
            });
        let anchor = if columns.contains(&TxCol::Amount) {
            TxCol::Amount
        } else {
            TxCol::Description
        };
        let end = columns
            .iter()
            .position(|column| *column == anchor)
            .map_or(columns.len(), |index| index + 1);
        let cols: Vec<_> = columns.iter().map(|column| column.col()).collect();
        // In a narrow window the totals go to a second line instead of covering the label.
        let head = grid::span(&cols[..end])
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_4()
            .child(
                div()
                    .flex_shrink_0()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(p.text)
                    .whitespace_nowrap()
                    .child(label),
            )
            .child(totals);
        grid::line()
            .rounded_none()
            .min_h(px(30.))
            .child(head)
            .children(cols[end..].iter().map(grid::cell))
    }

    fn transaction_row(
        &self,
        row: &TransactionRow,
        odd: bool,
        columns: &[TxCol],
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let id = row.id;
        let selected = self.selected_tx.contains(&id);
        let view = cx.entity();
        let cells: Vec<_> = columns
            .iter()
            .map(|column| self.transaction_cell(row, *column, p, cx))
            .collect();
        grid::row(selected, p)
            .id(("fin-tx", id as usize))
            .min_h(px(30.))
            .rounded_none()
            .when(!selected, |el| el.bg(grid::band(odd, self.dark)))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, _, cx| {
                    if !this.selected_tx.contains(&id) {
                        this.selected_tx = [id].into();
                        this.tx_anchor = Some(id);
                        cx.notify();
                    }
                }),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if event.click_count() < 2 {
                    this.click_row(id, event.modifiers(), window, cx);
                }
            }))
            .context_menu(move |menu, _, cx| {
                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                view.read(cx).transaction_menu(menu, id, &view)
            })
            .children(cells)
    }

    fn transaction_cell(
        &self,
        row: &TransactionRow,
        column: TxCol,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let col = column.col();
        let id = row.id;
        if self.cell_edit == Some((id, column)) {
            return grid::cell(&col)
                .child(
                    Input::new(&self.cell_input)
                        .small()
                        .bg(field_fill(cx))
                        .w_full(),
                )
                .into_any_element();
        }
        let cell = match column {
            TxCol::Id => grid::text(&col, id.to_string(), p.text_secondary),
            TxCol::Description => grid::text(&col, row.description.clone(), p.text),
            TxCol::English => grid::text(&col, row.description_en.clone(), p.text_secondary),
            TxCol::Amount => {
                let (value, color) = if row.is_income() {
                    (row.amount_major(), p.success)
                } else {
                    (-row.amount_major(), p.text)
                };
                grid::text(&col, format_amount_with_currency(value, &row.symbol), color)
            }
            TxCol::Category => {
                let name = resolve_category_lucide(&row.category_icon, &row.icon_lucide);
                let color = hexa(category_color(name), 1.0);
                let mut label = row.category_name.clone();
                if row.is_income() {
                    label.push_str(" (Income)");
                }
                grid::cell(&col)
                    .flex()
                    .gap_1()
                    .items_center()
                    .when_some(lucide_icon(name), |el, icon| {
                        el.child(
                            Icon::new(icon)
                                .with_size(px(14.))
                                .flex_shrink_0()
                                .text_color(color),
                        )
                    })
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_sm()
                            .text_color(p.text)
                            .child(label),
                    )
            }
            TxCol::Currency => grid::text(&col, row.currency_code.clone(), p.text),
            TxCol::Date => grid::text(&col, row.day().to_string(), p.text),
            TxCol::Tag => {
                let tags = row.tag.trim().to_string();
                grid::cell(&col).flex().when(!tags.is_empty(), |el| {
                    el.child(
                        div()
                            .max_w_full()
                            .px_2()
                            .rounded_full()
                            .bg(p.selection)
                            .truncate()
                            .text_xs()
                            .text_color(p.accent)
                            .child(tags),
                    )
                })
            }
        };
        if !matches!(column, TxCol::Description | TxCol::Amount | TxCol::Tag) {
            return cell.into_any_element();
        }
        cell.on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                if event.click_count == 2 {
                    this.begin_cell_edit(id, column, window, cx);
                    cx.stop_propagation();
                }
            }),
        )
        .into_any_element()
    }

    fn transaction_menu(&self, menu: PopupMenu, id: i64, view: &Entity<Self>) -> PopupMenu {
        let Some(row) = self.transactions.iter().find(|row| row.id == id) else {
            return menu;
        };
        let selected = self.selected_rows();
        let sum: f64 = selected
            .iter()
            .map(|row| {
                if row.is_income() {
                    row.amount_major()
                } else {
                    -row.amount_major()
                }
            })
            .sum();
        let tag = row
            .tag
            .split(',')
            .map(str::trim)
            .find(|tag| !tag.is_empty())
            .map(str::to_string);
        let category = row.category_name.clone();
        let date = |label: &'static str, delta: i32| {
            let day = row.day().to_string();
            view_item(
                label,
                LucideIcon::Calendar,
                view.clone(),
                move |this: &mut Self, window, cx| this.set_form_date(&day, delta, window, cx),
            )
        };
        let item = |label, icon, run: fn(&mut Self, i64, &mut Window, &mut Context<Self>)| {
            view_item(
                label,
                icon,
                view.clone(),
                move |this: &mut Self, window, cx| {
                    run(this, id, window, cx);
                },
            )
        };
        menu.item(date("Set this date in main field", 0))
            .item(date("Set this date + 1 day in main field", 1))
            .item(date("Set this date − 1 day in main field", -1))
            .separator()
            .item(view_item(
                "Show transactions by tag",
                LucideIcon::Tags,
                view.clone(),
                move |this, _, cx| this.open_transactions_by_tag(tag.clone(), cx),
            ))
            .item(item(
                "Add to Standard Items",
                LucideIcon::ListPlus,
                |this, id, _, cx| this.add_standard_from_tx(id, cx),
            ))
            .item(item(
                "Set date for selected…",
                LucideIcon::CalendarDays,
                |this, _, _, cx| this.change_selected_dates(cx),
            ))
            .separator()
            .item(item("Copy", LucideIcon::ClipboardCopy, |this, _, _, cx| {
                this.copy_selected_tx(cx);
            }))
            .item(item(
                "Refresh",
                LucideIcon::RefreshCw,
                |this, _, window, cx| {
                    this.reload_all(window, cx);
                },
            ))
            .item(item(
                "Export to CSV…",
                LucideIcon::Download,
                |this, _, _, cx| this.export_transactions(false, cx),
            ))
            .item(item(
                "Export to Excel…",
                LucideIcon::FileSpreadsheet,
                |this, _, _, cx| this.export_transactions(true, cx),
            ))
            .label(format!("Sum of selected: {}", format_amount(sum, true, 2)))
            .separator()
            .item(view_item(
                "Filter by category",
                LucideIcon::ListFilter,
                view.clone(),
                move |this, window, cx| this.filter_by_category(&category, window, cx),
            ))
            .item(item(
                "Clear filters",
                LucideIcon::ListX,
                |this, _, window, cx| this.clear_filter(window, cx),
            ))
            .separator()
            .item(item("Delete", LucideIcon::Trash, |this, _, _, cx| {
                this.delete_selected_tx(cx);
            }))
    }

    pub(super) fn render_transactions(
        &self,
        window: &mut Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let form = self.render_entry_form(window, p, cx).into_any_element();
        let categories = self.render_categories(p, cx).into_any_element();
        let filter = self.render_tx_filter(window, p, cx).into_any_element();
        let table = self.render_tx_table(window, p, cx).into_any_element();
        let handle = |id: &'static str, index: usize, cx: &mut Context<Self>| {
            let handle = crate::splitter::handle(
                id,
                p.accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    let size = if index == 0 {
                        this.tx_form_w
                    } else {
                        this.tx_cat_w
                    };
                    let x = crate::splitter::down_x(event);
                    crate::splitter::begin(&mut this.split_drag, 0, index, size, x);
                    cx.notify();
                }),
            );
            handle.into_any_element()
        };
        let (first, second) = (handle("fin-tx-h0", 0, cx), handle("fin-tx-h1", 1, cx));
        self.pane_frame("fin-tx-panes", cx)
            .child(
                div()
                    .w(px(self.tx_form_w))
                    .flex_shrink_0()
                    .h_full()
                    .child(form),
            )
            .child(first)
            .child(
                div()
                    .w(px(self.tx_cat_w))
                    .flex_shrink_0()
                    .h_full()
                    .child(categories),
            )
            .child(second)
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap_2()
                    .child(filter)
                    .child(div().flex_1().min_h_0().child(table)),
            )
    }

    /// Scale saved widths to the window and keep the form from eating the table,
    /// as Python `_configure_transactions_splitter`.
    pub(super) fn apply_tx_splitter(&mut self, window: &Window) {
        if self.tx_splitter_user_moved {
            return;
        }
        let total = (px_f32(window.viewport_size().width) - 16.).max(1.);
        let scale = total / self.tx_saved.iter().sum::<f32>().max(1.);
        let form = (self.tx_saved[0] * scale).round();
        self.tx_form_w = form.min((total / 4.).max(280.)).max(280.);
        self.tx_cat_w = (self.tx_saved[1] * scale).round().max(260.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // The glob above also brings the `test` macro of gpui.
    use core::prelude::v1::test;

    #[test]
    fn months_and_days_stand_above_their_rows() {
        let days = ["2026-12-02", "2026-12-02", "2026-12-01", "2026-11-30"];
        let flows = HashMap::from([
            ("2026-12".to_string(), Flow::default()),
            ("2026-11".to_string(), Flow::default()),
        ]);
        let text: Vec<String> = group_rows(&days, &flows, "2026-12")
            .iter()
            .map(|item| match item {
                TxItem::Month(key, _) => format!("month {key}"),
                TxItem::Day(day, _, odd) => format!("day {day} {odd}"),
                TxItem::Row(index, odd) => format!("row {index} {odd}"),
            })
            .collect();
        assert_eq!(
            text,
            [
                "month 2026-12",
                "day 2026-12-02 false",
                "row 0 false",
                "row 1 false",
                "day 2026-12-01 true",
                "row 2 true",
                "month 2026-11",
                "day 2026-11-30 false",
                "row 3 false",
            ]
        );
    }

    #[test]
    fn month_names() {
        assert_eq!(month_banner("2026-11", false), "November 2026");
        assert_eq!(
            month_banner("2026-12", true),
            "Current month · December 2026"
        );
    }
}
