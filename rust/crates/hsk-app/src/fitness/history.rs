//! History of sets: the filter and the table grouped by days and months.

use std::cell::Cell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::select::Select;
use gpui_kit::component::Sizable as _;

use super::*;
use crate::app_menu::view_item;
use crate::field_chrome::field_fill;
use crate::finance::forms::ask_date;
use crate::finance::grid::{self, Col};

const VISIBILITY_KEY: &str = "fitness_process_column_visibility";
const ALL_ROWS: i64 = i64::MAX / 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SetCol {
    Id,
    Exercise,
    Type,
    Quantity,
    Date,
}

impl SetCol {
    const ALL: [Self; 5] = [
        Self::Id,
        Self::Exercise,
        Self::Type,
        Self::Quantity,
        Self::Date,
    ];
    /// Columns the header menu can hide: the key in the config and the menu label.
    const OPTIONAL: [(Self, &'static str, &'static str); 4] = [
        (Self::Id, "record_id", "Show record ID"),
        (Self::Exercise, "exercise", "Show Exercise"),
        (Self::Type, "exercise_type", "Show Exercise Type"),
        (Self::Quantity, "quantity", "Show Quantity"),
    ];

    fn col(self) -> Col {
        match self {
            Self::Id => grid::fixed("ID", 60.),
            Self::Exercise => grid::share("Exercise", 3.),
            Self::Type => grid::share("Exercise Type", 2.),
            Self::Quantity => grid::fixed("Quantity", 110.),
            Self::Date => grid::fixed("Date", 90.),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Item {
    Month(String, usize),
    /// The flag is the background of every other day.
    Day(String, usize, bool),
    Row(usize, bool),
}

pub(super) struct HistoryState {
    items: Vec<Item>,
    list: ListState,
    pub limit: i64,
    has_more: bool,
    autoload: Cell<bool>,
    pub show_all: bool,
    filtered: bool,
    sort: Option<(SetCol, bool)>,
    hidden: Vec<SetCol>,
    selected: HashSet<i64>,
    anchor: Option<i64>,
    pub today: i64,
    pub search: Entity<InputState>,
    pub filter_exercise: TextSelect,
    filter_type: TextSelect,
    pub from: Entity<InputState>,
    pub to: Entity<InputState>,
    filter_open: bool,
    use_date: bool,
}

impl HistoryState {
    pub fn new(root: &Path, window: &mut Window, cx: &mut Context<FitnessView>) -> Self {
        let today = CivilDate::today();
        Self {
            items: Vec::new(),
            list: crate::table_list::new_state(),
            limit: resolve_initial_count(root),
            has_more: false,
            autoload: Cell::new(false),
            show_all: false,
            filtered: false,
            sort: None,
            hidden: load_hidden(root),
            selected: HashSet::new(),
            anchor: None,
            today: 0,
            search: text_field("", "Search sets…", window, cx),
            filter_exercise: text_select(&[ALL_EXERCISES], 0, window, cx),
            filter_type: text_select(&[ALL_TYPES], 0, window, cx),
            from: text_field(today.add_months(-1).format(), "", window, cx),
            to: text_field(today.format(), "", window, cx),
            filter_open: false,
            use_date: false,
        }
    }
}

fn load_hidden(root: &Path) -> Vec<SetCol> {
    let path = root.join("config").join("config.json");
    let config = harrix_rslib::dev::config_load(&path, true, false).unwrap_or_default();
    let shown = |key: &str| config.get(VISIBILITY_KEY)?.get(key)?.as_bool();
    SetCol::OPTIONAL
        .iter()
        .filter(|(_, key, _)| shown(key) == Some(false))
        .map(|(column, _, _)| *column)
        .collect()
}

fn count_label(count: usize) -> String {
    if count == 1 {
        "1 set".into()
    } else {
        format!("{count} sets")
    }
}

fn month_banner(key: &str, current: &str) -> String {
    let label = key
        .split_once('-')
        .and_then(|(year, month)| {
            let name = MONTHS_FULL.get(month.parse::<usize>().ok()?.checked_sub(1)?)?;
            Some(format!("{name} {year}"))
        })
        .unwrap_or_else(|| key.to_string());
    if key == current {
        format!("Current month · {label}")
    } else {
        label
    }
}

/// Months and days above the rows.
fn group_rows(days: &[&str]) -> Vec<Item> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for day in days {
        *counts.entry(day).or_default() += 1;
        *counts.entry(day.get(..7).unwrap_or(day)).or_default() += 1;
    }
    let mut items = Vec::with_capacity(days.len() * 2);
    let (mut last_day, mut last_month, mut odd) = ("", "", true);
    for (index, day) in days.iter().enumerate() {
        if *day != last_day {
            let month = day.get(..7).unwrap_or(day);
            if month != last_month {
                items.push(Item::Month(month.to_string(), counts[month]));
                last_month = month;
            }
            odd = !odd;
            items.push(Item::Day(day.to_string(), counts[day], odd));
            last_day = day;
        }
        items.push(Item::Row(index, odd));
    }
    items
}

impl FitnessView {
    pub(super) fn watch_filter(&self, window: &mut Window, cx: &mut Context<Self>) {
        for input in [&self.history.search, &self.history.from, &self.history.to] {
            Self::on_input(input, cx, |this, cx| this.apply_filter(cx));
        }
        Self::on_select(
            &self.history.filter_exercise,
            window,
            cx,
            |this, window, cx| {
                this.fill_filter_types(window, cx);
                this.apply_filter(cx);
            },
        );
        Self::on_select(&self.history.filter_type, window, cx, |this, _, cx| {
            this.apply_filter(cx);
        });
        cx.subscribe(&self.cell_input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                this.commit_cell_edit(cx);
            }
        })
        .detach();
    }

    /// Types of the exercise in the filter, or all of them.
    pub(super) fn fill_filter_types(&self, window: &mut Window, cx: &mut App) {
        let exercise = selected_text(&self.history.filter_exercise, cx);
        let mut names: Vec<String> = if exercise == ALL_EXERCISES || exercise.is_empty() {
            self.catalog
                .types
                .iter()
                .map(|row| row.name.clone())
                .collect()
        } else {
            self.type_names(&exercise)
        };
        names.sort();
        names.dedup();
        names.insert(0, ALL_TYPES.into());
        fill_select(&self.history.filter_type, names, 0, window, cx);
    }

    fn chosen_filter(select: &TextSelect, all: &str, cx: &App) -> Option<String> {
        Some(selected_text(select, cx)).filter(|text| !text.is_empty() && text != all)
    }

    fn filter_dates(&self, cx: &App) -> Option<(String, String)> {
        if !self.history.use_date {
            return None;
        }
        let from = input_date(&self.history.from, cx)?;
        let to = input_date(&self.history.to, cx)?;
        Some((from.format(), to.format()))
    }

    pub(super) fn apply_filter(&mut self, cx: &mut Context<Self>) {
        self.history.limit = resolve_initial_count(&self.project_root);
        self.history.selected.clear();
        self.reload_process(cx);
        self.history.list.scroll_to(ListOffset::default());
    }

    fn clear_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        set_input(&self.history.search, "", window, cx);
        for select in [&self.history.filter_exercise, &self.history.filter_type] {
            select.update(cx, |state, cx| {
                state.set_selected_index(Some(IndexPath::new(0)), window, cx);
            });
        }
        self.fill_filter_types(window, cx);
        self.history.use_date = false;
        self.apply_filter(cx);
    }

    fn load_more_process(&mut self, cx: &mut Context<Self>) {
        self.history.limit += crate::config::load_app_config(&self.project_root)
            .map_or(500, |config| crate::config::load_more_count(&config));
        let previous = self.history.items.len();
        self.read_process(cx);
        crate::table_list::append(&self.history.list, previous, self.history.items.len());
        cx.notify();
    }

    /// Read the rows again and keep the scroll position.
    pub(super) fn reload_process(&mut self, cx: &mut Context<Self>) {
        let top = self.history.list.logical_scroll_top();
        self.read_process(cx);
        crate::table_list::reset(&self.history.list, self.history.items.len());
        if top.item_ix < self.history.items.len() {
            self.history.list.scroll_to(top);
        }
        let known: HashSet<i64> = self.process.iter().map(|row| row.id).collect();
        self.history.selected.retain(|id| known.contains(id));
        cx.notify();
    }

    fn read_process(&mut self, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let exercise = Self::chosen_filter(&self.history.filter_exercise, ALL_EXERCISES, cx);
        let type_name = Self::chosen_filter(&self.history.filter_type, ALL_TYPES, cx);
        let search = input_text(&self.history.search, cx);
        let dates = self.filter_dates(cx);
        let limit = if self.history.show_all {
            ALL_ROWS
        } else {
            self.history.limit
        };
        match db.process_page(
            exercise.as_deref(),
            type_name.as_deref(),
            &search,
            dates.as_ref().map(|dates| dates.0.as_str()),
            dates.as_ref().map(|dates| dates.1.as_str()),
            limit,
        ) {
            Ok(rows) => {
                self.history.has_more = rows.len() as i64 >= limit;
                self.process = rows;
            }
            Err(err) => self.status = format!("Sets: {err:#}"),
        }
        self.history.today = db.sets_today(&CivilDate::today().format()).unwrap_or(0);
        self.history.filtered =
            exercise.is_some() || type_name.is_some() || !search.is_empty() || dates.is_some();
        self.arrange_process();
    }

    fn arrange_process(&mut self) {
        if let Some((column, down)) = self.history.sort {
            let value = |row: &ProcessRow| row.value.parse::<f64>().unwrap_or(0.);
            self.process.sort_by(|a, b| {
                let order = match column {
                    SetCol::Id => a.id.cmp(&b.id),
                    SetCol::Exercise => a.exercise_name.cmp(&b.exercise_name),
                    SetCol::Type => a.type_name.cmp(&b.type_name),
                    SetCol::Quantity => value(a).total_cmp(&value(b)),
                    SetCol::Date => a.date.cmp(&b.date),
                };
                if down {
                    order.reverse()
                } else {
                    order
                }
            });
        }
        let days: Vec<&str> = self.process.iter().map(ProcessRow::day).collect();
        self.history.items = if self.flat_history() {
            // The date has its own column, and days still differ in color.
            let mut odd = false;
            (0..days.len())
                .map(|index| {
                    odd ^= index > 0 && days[index - 1] != days[index];
                    Item::Row(index, odd)
                })
                .collect()
        } else {
            group_rows(&days)
        };
    }

    /// A filtered or sorted list has no days and months above the rows.
    fn flat_history(&self) -> bool {
        self.history.filtered || self.history.sort.is_some()
    }

    /// Text at the right of the status bar.
    pub(super) fn sets_status(&self) -> String {
        let mut parts = vec![format!(
            "{} today",
            count_label(self.history.today as usize)
        )];
        parts.extend(self.selected_exercise.clone());
        if self.history.filtered {
            parts.push("Filtered".into());
        }
        parts.push(format!("{} loaded", self.process.len()));
        if self.history.has_more {
            parts.push("more below".into());
        }
        let selected = self.history.selected.len();
        if selected > 1 {
            parts.push(format!("{selected} rows selected"));
        }
        parts.join(" · ")
    }

    fn selected_sets(&self) -> Vec<&ProcessRow> {
        self.process
            .iter()
            .filter(|row| self.history.selected.contains(&row.id))
            .collect()
    }

    pub(super) fn selected_sets_text(&self) -> String {
        self.selected_sets()
            .into_iter()
            .map(|row| {
                let quantity = row.quantity_label();
                [&row.exercise_name, &row.type_name, &quantity, row.day()].join("\t")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn click_set(
        &mut self,
        id: i64,
        modifiers: Modifiers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.notify();
        // The table takes the keyboard, so that Ctrl+C copies its rows.
        window.blur(cx);
        let ids: Vec<i64> = self.process.iter().map(|row| row.id).collect();
        let history = &mut self.history;
        if select_row(
            &ids,
            id,
            modifiers,
            &mut history.selected,
            &mut history.anchor,
        ) {
            if let Some(row) = self.process.iter().find(|row| row.id == id).cloned() {
                self.copy_to_form(&row, window, cx);
            }
        }
    }

    fn delete_selected_sets(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<i64> = self.selected_sets().iter().map(|row| row.id).collect();
        match ids.len() {
            0 => self.message("Error", "Select a record to delete", cx),
            1 => self.delete_sets(&ids, cx),
            count => {
                let view = cx.entity();
                let text = format!("Are you sure you want to delete {count} selected row(s)?");
                crate::dialog_parts::open_question(
                    cx,
                    self.dark,
                    "Confirm Deletion",
                    &text,
                    crate::dialog_parts::YES_NO,
                    move |cx, yes| {
                        if yes {
                            view.update(cx, |this, cx| this.delete_sets(&ids, cx));
                        }
                    },
                );
            }
        }
    }

    fn delete_sets(&mut self, ids: &[i64], cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let deleted = db.in_transaction(|| ids.iter().try_for_each(|id| db.delete_process(*id)));
        if let Err(err) = deleted {
            self.database_error("Failed to delete record", &err, cx);
        }
        self.history.selected.clear();
        self.after_sets_change(cx);
    }

    fn change_selected_dates(&mut self, cx: &mut Context<Self>) {
        let rows = self.selected_sets();
        let ids: Vec<i64> = rows.iter().map(|row| row.id).collect();
        let Some(current) = rows.first().map(|row| row.day().to_string()) else {
            return;
        };
        let view = cx.entity();
        ask_date(
            cx,
            self.dark,
            "process record",
            ids.len(),
            current,
            move |cx, date| {
                view.update(cx, |this, cx| {
                    let Some(db) = this.db.as_ref() else {
                        return;
                    };
                    let saved = db.in_transaction(|| {
                        ids.iter()
                            .try_for_each(|id| db.update_process_date(*id, &date))
                    });
                    if let Err(err) = saved {
                        this.database_error("Failed to change date", &err, cx);
                    }
                    this.after_sets_change(cx);
                });
            },
        );
    }

    // Cells

    fn begin_cell_edit(
        &mut self,
        target: CellTarget,
        value: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.cell_edit = Some(target);
        self.cell_input.update(cx, |input, cx| {
            input.set_value(value.to_string(), window, cx);
            input.focus(window, cx);
        });
        cx.notify();
    }

    pub(super) fn begin_item_edit(
        &mut self,
        id: i64,
        value: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.begin_cell_edit(CellTarget::WorkoutValue(id), value, window, cx);
    }

    fn edit_set_cell(
        &mut self,
        row: &ProcessRow,
        column: SetCol,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let value = match column {
            SetCol::Type => &row.type_name,
            SetCol::Quantity => &row.value,
            SetCol::Date => &row.date,
            SetCol::Id | SetCol::Exercise => return,
        };
        self.begin_cell_edit(CellTarget::Set(row.id, column), value, window, cx);
    }

    pub(super) fn commit_cell_edit(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.cell_edit.take() else {
            return;
        };
        cx.notify();
        let draft = input_text(&self.cell_input, cx);
        match target {
            CellTarget::WorkoutValue(id) => self.save_item_value(id, &draft, cx),
            CellTarget::Set(id, column) => self.save_set_cell(id, column, &draft, cx),
        }
    }

    fn save_set_cell(&mut self, id: i64, column: SetCol, draft: &str, cx: &mut Context<Self>) {
        let Some(mut row) = self.process.iter().find(|row| row.id == id).cloned() else {
            return;
        };
        let error = match column {
            SetCol::Quantity => match plan::clean_value(draft) {
                Some(value) => {
                    row.value = value;
                    None
                }
                None => Some("Enter a number".to_string()),
            },
            SetCol::Date => match CivilDate::parse(draft) {
                Some(date) => {
                    row.date = date.format();
                    None
                }
                None => Some("Use date format YYYY-MM-DD".into()),
            },
            _ => {
                let known = self
                    .catalog
                    .types_of(row.exercise_id)
                    .find(|item| item.name == draft)
                    .map(|item| item.id);
                let required = self
                    .exercise(&row.exercise_name)
                    .is_some_and(|row| row.is_type_required);
                if draft.is_empty() && !required {
                    row.type_id = -1;
                    None
                } else if let Some(id) = known {
                    row.type_id = id;
                    None
                } else {
                    let name = &row.exercise_name;
                    Some(format!("{name}: type '{draft}' not found"))
                }
            }
        };
        if let Some(error) = error {
            return self.message("Validation Error", &error, cx);
        }
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let saved = db.update_process(id, row.exercise_id, row.type_id, &row.value, &row.date);
        if let Err(err) = saved {
            self.database_error("Failed to save process record", &err, cx);
        }
        self.after_sets_change(cx);
    }

    fn toggle_column(&mut self, column: SetCol, cx: &mut Context<Self>) {
        let hidden = &mut self.history.hidden;
        if hidden.contains(&column) {
            hidden.retain(|item| *item != column);
        } else {
            hidden.push(column);
        }
        let visible: BTreeMap<&str, bool> = SetCol::OPTIONAL
            .iter()
            .map(|(column, key, _)| (*key, !self.history.hidden.contains(column)))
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

    fn sort_by(&mut self, column: SetCol, cx: &mut Context<Self>) {
        self.history.sort = match self.history.sort {
            Some((current, false)) if current == column => Some((column, true)),
            Some((current, true)) if current == column => None,
            _ => Some((column, false)),
        };
        self.reload_process(cx);
        self.history.list.scroll_to(ListOffset::default());
    }

    pub(super) fn export_sets_table(&mut self, prefer_xlsx: bool, cx: &mut Context<Self>) {
        let headers = ["ID", "Exercise", "Exercise Type", "Quantity", "Date"];
        let rows = self
            .process
            .iter()
            .map(|row| {
                vec![
                    row.id.to_string(),
                    row.exercise_name.clone(),
                    row.type_name.clone(),
                    row.quantity_label(),
                    row.day().to_string(),
                ]
            })
            .collect();
        self.export_rows("process", &headers, rows, prefer_xlsx, cx);
    }

    pub(super) fn export_rows(
        &self,
        name: &str,
        headers: &[&str],
        rows: Vec<Vec<String>>,
        prefer_xlsx: bool,
        cx: &mut Context<Self>,
    ) {
        let view = cx.entity();
        crate::table_export::save_with_dialog(
            cx,
            self.project_root.join("temp"),
            crate::table_export::suggested_name(name, prefer_xlsx),
            headers.iter().map(ToString::to_string).collect(),
            rows,
            name.to_string(),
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

    // Rendering

    pub(super) fn render_history(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        if self.history.has_more
            && !self.history.autoload.get()
            && crate::table_list::near_bottom(&self.history.list)
        {
            self.history.autoload.set(true);
            cx.defer_in(window, |this, _, cx| {
                this.history.autoload.set(false);
                if crate::table_list::near_bottom(&this.history.list) {
                    this.load_more_process(cx);
                }
            });
        }
        let filter = self.render_filter(window, p, cx).into_any_element();
        let columns: Vec<SetCol> = SetCol::ALL
            .into_iter()
            .filter(|column| !self.history.hidden.contains(column))
            .filter(|column| *column != SetCol::Date || self.flat_history())
            .collect();
        let header = self.history_header(&columns, p, cx).into_any_element();
        let content = if self.process.is_empty() {
            div()
                .flex_1()
                .flex()
                .justify_center()
                .pt_8()
                .text_sm()
                .text_color(p.text_secondary)
                .child("Nothing found")
                .into_any_element()
        } else {
            let entity = cx.entity().downgrade();
            let palette = *p;
            let body = list(self.history.list.clone(), move |index, _, cx| {
                entity
                    .update(cx, |this, cx| {
                        this.history_item(index, &columns, &palette, cx)
                    })
                    .unwrap_or_else(|_| div().into_any_element())
            })
            .size_full();
            crate::table_list::frame("fit-history", &self.history.list, body).into_any_element()
        };
        v_flex().size_full().gap_2().child(filter).child(
            v_flex()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(header)
                .child(content),
        )
    }

    fn history_header(
        &self,
        columns: &[SetCol],
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let hidden = self.history.hidden.clone();
        let view = cx.entity();
        grid::line()
            .id("fit-history-header")
            .flex_shrink_0()
            .rounded_none()
            .border_b_1()
            .border_color(p.border)
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.text_secondary)
            .children(columns.iter().map(|column| {
                let column = *column;
                let arrow = match self.history.sort {
                    Some((current, down)) if current == column => {
                        if down {
                            " ▾"
                        } else {
                            " ▴"
                        }
                    }
                    _ => "",
                };
                let col = column.col();
                grid::cell(&col)
                    .id(("fit-history-title", column as usize))
                    .cursor_pointer()
                    .truncate()
                    .child(format!("{}{arrow}", col.title()))
                    .on_click(cx.listener(move |this, _, _, cx| this.sort_by(column, cx)))
            }))
            .context_menu(move |menu, _, cx| {
                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                SetCol::OPTIONAL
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

    fn history_item(
        &self,
        index: usize,
        columns: &[SetCol],
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let banner = |label: String, count: usize| {
            grid::line()
                .rounded_none()
                .pr(px(20.))
                .text_sm()
                .font_weight(FontWeight::BOLD)
                .text_color(p.text)
                .child(div().flex_1().min_w_0().truncate().child(label))
                .child(
                    div()
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .child(count_label(count)),
                )
        };
        match self.history.items.get(index) {
            Some(Item::Month(key, count)) => {
                let today = CivilDate::today().format();
                banner(month_banner(key, &today[..7]), *count)
                    .min_h(px(36.))
                    .bg(if self.dark {
                        hexa(0xFF_FF_FF, 0.11)
                    } else {
                        hexa(0xF0_F0_F0, 1.)
                    })
                    .into_any_element()
            }
            Some(Item::Day(day, count, odd)) => banner(day.clone(), *count)
                .bg(grid::band(*odd, self.dark))
                .into_any_element(),
            Some(Item::Row(row, odd)) => match self.process.get(*row) {
                Some(row) => self.history_row(row, *odd, columns, p, cx),
                None => div().into_any_element(),
            },
            None => div().into_any_element(),
        }
    }

    fn history_row(
        &self,
        row: &ProcessRow,
        odd: bool,
        columns: &[SetCol],
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = row.id;
        let selected = self.history.selected.contains(&id);
        let (view, menu_row) = (cx.entity(), row.clone());
        let cells: Vec<AnyElement> = columns
            .iter()
            .map(|column| {
                let column = *column;
                let col = column.col();
                if self.cell_edit == Some(CellTarget::Set(id, column)) {
                    return grid::cell(&col)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(Input::new(&self.cell_input).small().bg(field_fill(cx)))
                        .into_any_element();
                }
                let (text, color) = match column {
                    SetCol::Id => (id.to_string(), p.text_secondary),
                    SetCol::Exercise => (self.marked_name(&row.exercise_name, false), p.text),
                    SetCol::Type => (row.type_name.clone(), p.text),
                    SetCol::Quantity => (row.quantity_label(), p.text),
                    SetCol::Date => (row.day().to_string(), p.text),
                };
                let row = row.clone();
                grid::text(&col, text, color)
                    .id(("fit-set-cell", (id as usize) << 3 | column as usize))
                    .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                        if event.click_count() == 2 {
                            this.edit_set_cell(&row, column, window, cx);
                        }
                    }))
                    .into_any_element()
            })
            .collect();
        grid::row(selected, p)
            .id(("fit-set", id as usize))
            .rounded_none()
            .when(!selected, |el| el.bg(grid::band(odd, self.dark)))
            .children(cells)
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if event.click_count() < 2 {
                    this.click_set(id, event.modifiers(), window, cx);
                }
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, _, cx| {
                    if !this.history.selected.contains(&id) {
                        this.history.selected = [id].into();
                        cx.notify();
                    }
                }),
            )
            .context_menu(move |menu, _, cx| set_menu(menu, &menu_row, &view, cx))
            .into_any_element()
    }

    fn render_filter(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let chips = self.filter_chips(cx);
        let mut label = if chips.is_empty() {
            "Filter".to_string()
        } else {
            format!("Filter ({})", chips.len())
        };
        if self.history.filter_open {
            label.push_str(" ▴");
        }
        let search = crate::field_chrome::wrap_fill_tip(
            &self.history.search,
            window,
            cx,
            Input::new(&self.history.search).prefix(crate::field_chrome::search_prefix(cx)),
            None,
            "Clear filter",
        )
        .into_any_element();
        let fill = field_fill(cx);
        let active = !chips.is_empty();
        let chips = chips.into_iter().enumerate().map(|(index, (kind, text))| {
            Button::new(("fit-chip", index))
                .small()
                .icon(LucideIcon::X)
                .label(text)
                .tooltip("Remove this filter")
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.remove_filter(kind, window, cx);
                }))
        });
        let chips = h_flex()
            .w_full()
            .gap_1()
            .flex_wrap()
            .children(chips)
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
                    .child(div().flex_1().min_w(px(90.)).child(search))
                    .child(
                        div()
                            .w(px(170.))
                            .min_w(px(110.))
                            .child(Select::new(&self.history.filter_exercise).bg(fill)),
                    )
                    .child(
                        div()
                            .w(px(130.))
                            .min_w(px(90.))
                            .child(Select::new(&self.history.filter_type).bg(fill)),
                    )
                    .child(
                        Button::new("fit-filter")
                            .icon(LucideIcon::ListFilter)
                            .label(label)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.history.filter_open = !this.history.filter_open;
                                cx.notify();
                            })),
                    )
                    .when(active, |el| {
                        el.child(
                            Button::new("fit-clear-filter")
                                .icon(LucideIcon::Eraser)
                                .tooltip("Clear filter")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.clear_filter(window, cx);
                                })),
                        )
                    }),
            )
            .when(self.history.filter_open, |el| {
                el.child(self.render_date_filter(window, p, cx))
            })
            .when(active, |el| el.child(chips))
    }

    fn filter_chips(&self, cx: &App) -> Vec<(usize, String)> {
        let search = input_text(&self.history.search, cx);
        let exercise = Self::chosen_filter(&self.history.filter_exercise, ALL_EXERCISES, cx);
        let type_name = Self::chosen_filter(&self.history.filter_type, ALL_TYPES, cx);
        [
            (!search.is_empty()).then(|| format!("Search: {search}")),
            exercise,
            type_name,
            self.filter_dates(cx)
                .map(|(from, to)| format!("{from} → {to}")),
        ]
        .into_iter()
        .enumerate()
        .filter_map(|(kind, text)| Some((kind, text?)))
        .collect()
    }

    fn remove_filter(&mut self, kind: usize, window: &mut Window, cx: &mut Context<Self>) {
        let reset = |select: &TextSelect, window: &mut Window, cx: &mut Context<Self>| {
            select.update(cx, |state, cx| {
                state.set_selected_index(Some(IndexPath::new(0)), window, cx);
            });
        };
        match kind {
            0 => set_input(&self.history.search, "", window, cx),
            1 => {
                reset(&self.history.filter_exercise, window, cx);
                self.fill_filter_types(window, cx);
            }
            2 => reset(&self.history.filter_type, window, cx),
            _ => self.history.use_date = false,
        }
        self.apply_filter(cx);
    }

    fn render_date_filter(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let label = |text: &'static str| div().text_sm().text_color(p.text).child(text);
        let mut field = |id, target, input| {
            let field = self.date_field(id, target, input, window, p, cx);
            div().w(px(148.)).child(field)
        };
        let from = field(
            "fit-filter-from",
            DateTarget::FilterFrom,
            &self.history.from,
        );
        let to = field("fit-filter-to", DateTarget::FilterTo, &self.history.to);
        h_flex()
            .w_full()
            .gap_2()
            .items_center()
            .flex_wrap()
            .child(label("From:"))
            .child(from)
            .child(label("To:"))
            .child(to)
            .child(
                Checkbox::new("fit-use-date")
                    .label("Use date filter")
                    .checked(self.history.use_date)
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.history.use_date = *checked;
                        this.apply_filter(cx);
                    })),
            )
    }

    fn filter_to(
        &mut self,
        exercise: Option<&str>,
        type_name: Option<&str>,
        date: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(name) = exercise {
            select_text(&self.history.filter_exercise, name, window, cx);
            self.fill_filter_types(window, cx);
        }
        if let Some(name) = type_name {
            select_text(&self.history.filter_type, name, window, cx);
        }
        if let Some(date) = date {
            set_input(&self.history.from, date, window, cx);
            set_input(&self.history.to, date, window, cx);
            self.history.use_date = true;
        }
        self.apply_filter(cx);
    }

    fn set_form_date(
        &mut self,
        day: &str,
        delta: i32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(date) = CivilDate::parse(day) {
            let date = date.add_days(delta).format();
            set_input(&self.date_input, &date, window, cx);
        }
    }
}

/// Selection of rows as in tables: Shift takes a range, and Ctrl adds or removes one.
/// Returns whether the row was simply clicked.
pub(super) fn select_row(
    ids: &[i64],
    id: i64,
    modifiers: Modifiers,
    selected: &mut HashSet<i64>,
    anchor: &mut Option<i64>,
) -> bool {
    let position = |id: i64| ids.iter().position(|item| *item == id);
    let Some(index) = position(id) else {
        return false;
    };
    if modifiers.shift {
        let start = anchor.and_then(position).unwrap_or(index);
        *selected = ids[start.min(index)..=start.max(index)]
            .iter()
            .copied()
            .collect();
        return false;
    }
    *anchor = Some(id);
    if modifiers.control {
        if !selected.insert(id) {
            selected.remove(&id);
        }
        return false;
    }
    *selected = [id].into();
    true
}

fn set_menu(menu: PopupMenu, row: &ProcessRow, view: &Entity<FitnessView>, cx: &App) -> PopupMenu {
    crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
    let show_all = view.read(cx).history.show_all;
    let day = row.day().to_string();
    let date_item = |label: &'static str, delta: i32| {
        let day = day.clone();
        view_item(
            label,
            LucideIcon::Calendar,
            view.clone(),
            move |this: &mut FitnessView, window, cx| this.set_form_date(&day, delta, window, cx),
        )
    };
    let menu = menu
        .item(date_item("Set this date in main field", 0))
        .item(date_item("Set this date + 1 day in main field", 1))
        .item(date_item("Set this date - 1 day in main field", -1))
        .separator()
        .item(view_item(
            "Change date…",
            LucideIcon::CalendarDays,
            view.clone(),
            |this, _, cx| this.change_selected_dates(cx),
        ))
        .separator()
        .item(view_item(
            if show_all {
                "Show last records"
            } else {
                "Show all records"
            },
            LucideIcon::ClipboardList,
            view.clone(),
            |this, _, cx| this.toggle_show_all_records(cx),
        ))
        .item(view_item(
            "Refresh",
            LucideIcon::RefreshCw,
            view.clone(),
            |this, window, cx| this.reload_all(window, cx),
        ))
        .item(view_item(
            "Export to CSV",
            LucideIcon::Download,
            view.clone(),
            |this, _, cx| this.export_sets_table(false, cx),
        ))
        .item(view_item(
            "Export to Excel",
            LucideIcon::FileSpreadsheet,
            view.clone(),
            |this, _, cx| this.export_sets_table(true, cx),
        ))
        .separator();
    let (exercise, chart) = (row.exercise_name.clone(), row.exercise_name.clone());
    let type_name = row.type_name.clone();
    menu.item(view_item(
        "Open exercise chart",
        LucideIcon::ChartLine,
        view.clone(),
        move |this, window, cx| this.open_exercise_chart(&chart, window, cx),
    ))
    .item(view_item(
        "Filter by this exercise",
        LucideIcon::ListFilter,
        view.clone(),
        move |this, window, cx| this.filter_to(Some(&exercise), None, None, window, cx),
    ))
    .when(!type_name.is_empty(), |menu| {
        menu.item(view_item(
            "Filter by this type",
            LucideIcon::ListFilter,
            view.clone(),
            move |this, window, cx| this.filter_to(None, Some(&type_name), None, window, cx),
        ))
    })
    .item(view_item(
        "Filter by this date",
        LucideIcon::ListFilter,
        view.clone(),
        move |this, window, cx| this.filter_to(None, None, Some(&day), window, cx),
    ))
    .item(view_item(
        "Clear all filters",
        LucideIcon::Eraser,
        view.clone(),
        |this, window, cx| this.clear_filter(window, cx),
    ))
    .separator()
    .item(view_item(
        "Delete",
        LucideIcon::Trash,
        view.clone(),
        |this, _, cx| this.delete_selected_sets(cx),
    ))
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn rows_are_grouped_by_months_and_days() {
        let items = group_rows(&["2026-02-02", "2026-02-02", "2026-02-01", "2026-01-31"]);
        assert_eq!(
            items,
            [
                Item::Month("2026-02".into(), 3),
                Item::Day("2026-02-02".into(), 2, false),
                Item::Row(0, false),
                Item::Row(1, false),
                Item::Day("2026-02-01".into(), 1, true),
                Item::Row(2, true),
                Item::Month("2026-01".into(), 1),
                Item::Day("2026-01-31".into(), 1, false),
                Item::Row(3, false),
            ]
        );
        assert_eq!(
            month_banner("2026-02", "2026-02"),
            "Current month · February 2026"
        );
    }

    #[test]
    fn shift_selects_a_range_and_ctrl_toggles() {
        let ids = [1, 2, 3, 4];
        let (mut selected, mut anchor) = (HashSet::new(), None);
        let mut click = |id, modifiers| {
            select_row(&ids, id, modifiers, &mut selected, &mut anchor);
            let mut rows: Vec<i64> = selected.iter().copied().collect();
            rows.sort();
            rows
        };
        assert_eq!(click(2, Modifiers::default()), [2]);
        assert_eq!(click(4, Modifiers::shift()), [2, 3, 4]);
        assert_eq!(click(3, Modifiers::control()), [2, 4]);
        assert_eq!(click(1, Modifiers::default()), [1]);
    }
}
