//! Statistics tab: records, last exercises, days without steps, and goals.

use gpui_kit::base::ElementExt as _;
use std::collections::BTreeMap;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::InputState;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::select::Select;

use super::charts::count_of;
use super::db::{LastExercise, StatRecord};
use super::goals::Goal;
use super::media::{preview_slot_size, store_preview_slot};
use super::plan::{number, unit_or_times};
use super::*;
use crate::app_menu::view_item;
use crate::field_chrome::field_fill;
use crate::finance::grid::{self, Col};
use crate::finance::{spin_field, Spin};

const PREVIEW_H: f32 = 240.;
const ROW_H: f32 = 32.;

const RECORD_COLS: [Col; 8] = [
    grid::share_from("Exercise", 1.4, 130.),
    grid::share_from("Type", 1., 80.),
    grid::fixed("All-Time Value", 90.),
    grid::fixed("All-Time Unit", 80.),
    grid::share_from("All-Time Date", 1.6, 100.),
    grid::fixed("Year Value", 74.),
    grid::fixed("Year Unit", 66.),
    grid::share_from("Year Date", 1.6, 100.),
];
const LAST_COLS: [Col; 3] = [
    grid::grow("Exercise"),
    grid::fixed("Last Execution Date", 200.),
    grid::fixed("Days Ago", 160.),
];
const STEP_COLS: [Col; 3] = [
    grid::fixed("Issue Type", 160.),
    grid::fixed("Date", 160.),
    grid::grow("Details"),
];
const GOAL_COLS: [Col; 9] = [
    grid::share_from("Exercise", 2., 130.),
    grid::fixed("Unit", 60.),
    grid::fixed("Current Progress", 110.),
    grid::fixed("Last Month Goal", 110.),
    grid::fixed("Max Goal", 90.),
    grid::fixed("Remaining to Last Month", 150.),
    grid::fixed("Remaining to Max", 110.),
    grid::fixed("Daily Needed (Last Month)", 156.),
    grid::fixed("Daily Needed (Max)", 120.),
];

/// Columns of records by groups: name, type, all time, and the last year.
const RECORD_FILLS: [u32; 8] = [
    0xF0_F8_FF, 0xF8_FF_F0, 0xFF_F8_F0, 0xFF_F8_F0, 0xFF_F8_F0, 0xF8_F0_FF, 0xF8_F0_FF, 0xF8_F0_FF,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Records,
    Last,
    Steps,
    Goals,
}

impl Mode {
    fn cols(self) -> &'static [Col] {
        match self {
            Self::Records => &RECORD_COLS,
            Self::Last => &LAST_COLS,
            Self::Steps => &STEP_COLS,
            Self::Goals => &GOAL_COLS,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Row {
    exercise: String,
    cells: Vec<String>,
    /// One fill for the whole row, or one for each cell.
    fills: Vec<u32>,
    /// Records of the last days are bold.
    bold: Vec<usize>,
}

impl Row {
    fn new(exercise: &str, cells: Vec<String>, fill: u32) -> Self {
        Self {
            exercise: exercise.into(),
            cells,
            fills: vec![fill],
            bold: Vec::new(),
        }
    }

    fn fill(&self, column: usize) -> u32 {
        self.fills.get(column).copied().unwrap_or(self.fills[0])
    }
}

pub(super) struct StatsState {
    mode: Mode,
    rows: Vec<Row>,
    selected: Option<usize>,
    visited: bool,
    pub count: Entity<InputState>,
    pub exercise: TextSelect,
    list: ListState,
    scroll: ScrollHandle,
    table_w: Cell<f32>,
    slot: Cell<(f32, f32)>,
}

impl StatsState {
    pub fn new(window: &mut Window, cx: &mut Context<FitnessView>) -> Self {
        Self {
            mode: Mode::Records,
            rows: Vec::new(),
            selected: None,
            visited: false,
            count: text_field("5", "", window, cx),
            exercise: text_select(&[""], 0, window, cx),
            list: ListState::new(0, ListAlignment::Top, px(480.))
                .with_uniform_item_height(px(ROW_H)),
            scroll: ScrollHandle::new(),
            table_w: Cell::default(),
            slot: Cell::default(),
        }
    }
}

/// Date with a mark when the record is fresh.
fn marked_date(date: &str, today: CivilDate, with_year: bool) -> (String, bool) {
    let date = date.get(..10).unwrap_or(date);
    let Some(day) = CivilDate::parse(date) else {
        return (date.to_string(), false);
    };
    let mark = match today.day_number() - day.day_number() {
        0 => "TODAY",
        1 => "YESTERDAY",
        ..=30 => "LAST 30 DAYS",
        ..=365 if with_year => "LAST 365 DAYS",
        _ => return (date.to_string(), false),
    };
    (format!("{date} ← 🏆{mark} 📅"), true)
}

/// The fill of every other group is a bit darker.
fn darker(color: u32) -> u32 {
    let part = |shift: u32| ((color >> shift & 0xFF) as f32 * 0.85) as u32;
    part(16) << 16 | part(8) << 8 | part(0)
}

/// Pastel fill, or a dark one of the same hue.
fn readable_fill(color: u32, dark: bool) -> Hsla {
    let mut fill = hexa(color, 1.);
    if dark {
        fill.s = fill.s.clamp(0.25, 0.5);
        fill.l = 0.12 + fill.l * 0.08;
    }
    fill
}

fn record_rows(
    all: Vec<StatRecord>,
    year: Vec<StatRecord>,
    count: usize,
    today: CivilDate,
    shown: impl Fn(&str) -> String,
) -> Vec<Row> {
    type Groups = BTreeMap<(String, String), [Vec<StatRecord>; 2]>;
    let mut groups = Groups::new();
    for (side, records) in [all, year].into_iter().enumerate() {
        for record in records {
            let key = (record.exercise_name.clone(), record.type_name.clone());
            groups.entry(key).or_default()[side].push(record);
        }
    }
    let mut rows = Vec::new();
    for (index, ((name, kind), sides)) in groups.into_iter().enumerate() {
        let fills: Vec<u32> = RECORD_FILLS
            .iter()
            .map(|fill| if index % 2 == 0 { *fill } else { darker(*fill) })
            .collect();
        let height = sides[0].len().max(sides[1].len()).min(count);
        for line in 0..height {
            let mut cells = if line == 0 {
                vec![shown(&name), kind.clone()]
            } else {
                vec![String::new(); 2]
            };
            let mut bold = Vec::new();
            for (side, records) in sides.iter().enumerate() {
                let Some(record) = records.get(line) else {
                    cells.extend(vec![String::new(); 3]);
                    continue;
                };
                let (date, fresh) = marked_date(&record.date, today, side == 0);
                if fresh {
                    bold.push(cells.len() + 2);
                }
                cells.extend([
                    number(record.value),
                    unit_or_times(&record.unit).to_string(),
                    date,
                ]);
            }
            rows.push(Row {
                exercise: name.clone(),
                cells,
                fills: fills.clone(),
                bold,
            });
        }
    }
    rows
}

/// `2026-12-25 (Dec 25)`.
fn long_date(date: CivilDate) -> String {
    let month = &MONTHS_FULL[date.month as usize - 1][..3];
    format!("{} ({month} {:02})", date.format(), date.day)
}

fn last_row(item: &LastExercise, shown: String) -> Row {
    let day = item.date.get(..10).unwrap_or(&item.date);
    let date = CivilDate::parse(day).map_or(day.to_string(), long_date);
    let (text, fill) = match item.days_ago {
        ..=0 => ("Today 🔥".to_string(), 0x90_EE_90),
        1 => ("1 day ago 👍".into(), 0xAD_D8_E6),
        days @ ..=7 => (format!("{days} days ago ✅"), 0xFF_FF_E0),
        days @ ..=30 => (format!("{days} days ago ⚠️"), 0xFF_E4_C4),
        days => (format!("{days} days ago ❗"), 0xFF_C0_CB),
    };
    let mut row = Row::new(&item.name, vec![shown, date, text], fill);
    if item.days_ago <= 0 {
        row.bold = vec![0, 1, 2];
    }
    row
}

/// Days without steps and days with several records, newest first.
fn step_rows(records: &[(String, i64, String)], steps: &str, today: CivilDate) -> Vec<Row> {
    let row = |kind: &str, date: String, details: String, fill| {
        Row::new(steps, vec![kind.into(), date, details], fill)
    };
    let days: Vec<(CivilDate, i64, &str)> = records
        .iter()
        .filter_map(|(date, count, values)| {
            let date = CivilDate::parse(date.get(..10)?)?;
            Some((date, *count, values.as_str()))
        })
        .collect();
    let Some(first) = days.iter().map(|day| day.0.day_number()).min() else {
        let text = "No records found for steps".to_string();
        return vec![row("No Data", String::new(), text, 0xFF_FF_FF)];
    };
    let known: HashSet<i32> = days.iter().map(|day| day.0.day_number()).collect();
    let now = today.day_number();
    let ago = |day: i32| match now - day {
        0 => "today".to_string(),
        1 => "1 day ago".into(),
        days => format!("{days} days ago"),
    };
    let mut found: Vec<(i32, Row)> = (first..now)
        .filter(|day| !known.contains(day))
        .map(|day| {
            let date = long_date(CivilDate::from_day_number(day));
            let text = format!("Missing record ({})", ago(day));
            (day, row("Missing Day", date, text, 0xFF_B6_C1))
        })
        .collect();
    for (date, count, values) in days.iter().filter(|day| day.1 > 1) {
        let day = date.day_number();
        let text = format!("{count} records: {values} ({})", ago(day));
        found.push((
            day,
            row("Duplicate Day", long_date(*date), text, 0xFF_FF_B6),
        ));
    }
    found.sort_by_key(|(day, _)| std::cmp::Reverse(*day));
    if found.is_empty() {
        let text = "No missing or duplicate days".to_string();
        return vec![row("All Good ✅", String::new(), text, 0x90_EE_90)];
    }
    found.into_iter().map(|(_, row)| row).collect()
}

/// The order of the row in the table, and the row.
fn goal_row(row: &Exercise, goal: Option<&Goal>, shown: String) -> (usize, Row) {
    const FILLS: [u32; 4] = [0xC8_FF_C8, 0xFF_FF_96, 0xFF_C8_96, 0xFF_96_96];
    let unit = row.unit.trim();
    let suffix = if unit.is_empty() {
        String::new()
    } else {
        format!(" {unit}")
    };
    let whole = |value: f64| format!("{}{suffix}", value as i64);
    let or = |value: f64, empty: &str| {
        if value > 0. {
            whole(value)
        } else {
            empty.to_string()
        }
    };
    let mut cells = vec![shown, unit.to_string()];
    let Some(goal) = goal.filter(|goal| goal.max > 0. || goal.current > 0.) else {
        cells.extend(["0", "No data", "No data", "N/A", "N/A", "N/A", "N/A"].map(String::from));
        return (3, Row::new(&row.name, cells, FILLS[3]));
    };
    let (last, max) = (goal.to_last(), goal.to_max());
    cells.extend([
        whole(goal.current),
        or(goal.last, "No data"),
        whole(goal.max),
        or(last, "✅"),
        or(max, "✅"),
        or(goal.per_day(last), "✅"),
        or(goal.per_day(max), "✅"),
    ]);
    let order = if last <= 0. && max <= 0. {
        0
    } else if goal.current <= 0. && goal.last <= 0. {
        2
    } else {
        1
    };
    (order, Row::new(&row.name, cells, FILLS[order]))
}

impl FitnessView {
    pub(super) fn watch_statistics(&self, window: &mut Window, cx: &mut Context<Self>) {
        Self::on_select(&self.stats.exercise, window, cx, |this, _, cx| {
            this.show_statistics(Mode::Records, cx);
        });
        Self::on_input(&self.stats.count, cx, |this, cx| {
            if this.stats.mode == Mode::Records {
                this.reload_statistics(cx);
            }
        });
    }

    /// The first time, the records of the exercise chosen on the Sets tab are shown.
    pub(super) fn open_statistics(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.stats.visited {
            self.stats.visited = true;
            if let Some(name) = &self.selected_exercise {
                select_text(&self.stats.exercise, name, window, cx);
            }
        }
        self.reload_statistics(cx);
    }

    fn show_statistics(&mut self, mode: Mode, cx: &mut Context<Self>) {
        self.stats.mode = mode;
        self.stats.selected = None;
        self.reload_statistics(cx);
        self.stats.list.scroll_to(ListOffset::default());
    }

    pub(super) fn reload_statistics(&mut self, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let today = CivilDate::today();
        let shown = |name: &str| self.marked_name(name, false);
        let rows = match self.stats.mode {
            Mode::Records => {
                let name = selected_text(&self.stats.exercise, cx);
                let name = Some(name.as_str()).filter(|name| !name.is_empty());
                let count = count_of(&self.stats.count, cx);
                let year = today.add_days(-365).format();
                let all = db.top_records(name, count, None).unwrap_or_default();
                let year = db.top_records(name, count, Some(&year)).unwrap_or_default();
                record_rows(all, year, count as usize, today, shown)
            }
            Mode::Last => db
                .last_exercises(&today.format())
                .unwrap_or_default()
                .iter()
                .map(|item| last_row(item, shown(&item.name)))
                .collect(),
            Mode::Steps => {
                let steps = self.catalog.exercises.iter().find(|row| row.id == STEPS_ID);
                let name = steps.map_or("", |row| row.name.as_str());
                step_rows(&db.steps_by_date(STEPS_ID).unwrap_or_default(), name, today)
            }
            Mode::Goals => {
                let goals = self.goals_by_exercise(count_of(&self.charts.count, cx));
                let mut rows: Vec<(usize, Row)> = self
                    .catalog
                    .exercises
                    .iter()
                    .map(|row| goal_row(row, goals.get(&row.name), shown(&row.name)))
                    .collect();
                rows.sort_by_cached_key(|(order, row)| (*order, row.exercise.to_lowercase()));
                rows.into_iter().map(|(_, row)| row).collect()
            }
        };
        self.stats.rows = rows;
        let count = self.stats.rows.len();
        self.stats.selected = self.stats.selected.filter(|index| *index < count);
        self.stats.list.reset_with_uniform_height(count, px(ROW_H));
        cx.notify();
    }

    pub(super) fn stats_text(&self) -> String {
        self.stats
            .selected
            .and_then(|index| self.stats.rows.get(index))
            .map(|row| row.cells.join("\t"))
            .unwrap_or_default()
    }

    fn export_statistics(&self, xlsx: bool, cx: &mut Context<Self>) {
        let headers: Vec<&str> = self.stats.mode.cols().iter().map(Col::title).collect();
        let rows = self
            .stats
            .rows
            .iter()
            .map(|row| row.cells.clone())
            .collect();
        self.export_rows("statistics", &headers, rows, xlsx, cx);
    }

    // Rendering

    pub(super) fn render_statistics(
        &self,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let side = self.render_stats_side(p, cx).into_any_element();
        let cols = self.stats.mode.cols();
        let (entity, palette) = (cx.entity().downgrade(), *p);
        let body = list(self.stats.list.clone(), move |index, _, cx| {
            entity
                .update(cx, |this, cx| this.stats_row(index, &palette, cx))
                .unwrap_or_else(|_| div().into_any_element())
        })
        .size_full();
        let view = cx.entity();
        let content = grid::content_width(cols);
        let table_w = self.stats.table_w.get().max(content);
        let measure = cx.entity();
        let table = v_flex()
            .id("fit-stats-table")
            .size_full()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .overflow_hidden()
            .child(
                div()
                    .id("fit-stats-x")
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .overflow_hidden()
                    .on_prepaint(move |bounds, _, cx| {
                        let width = f32::from(bounds.size.width);
                        measure.update(cx, |this, cx| {
                            if (this.stats.table_w.get() - width).abs() > 0.5 {
                                this.stats.table_w.set(width);
                                cx.notify();
                            }
                        });
                    })
                    .child(
                        div()
                            .id("fit-stats-x-scroll")
                            .size_full()
                            .pb(px(12.))
                            .overflow_x_scroll()
                            .track_scroll(&self.stats.scroll)
                            .child(
                                v_flex()
                                    .h_full()
                                    .flex_shrink_0()
                                    .w(px(table_w))
                                    .child(grid::header(cols, p))
                                    .child(crate::table_list::frame(
                                        "fit-stats-list",
                                        &self.stats.list,
                                        body,
                                    )),
                            ),
                    )
                    .child(crate::scroll_pane::bar_both(
                        "fit-stats-bar",
                        &self.stats.scroll,
                    )),
            )
            .context_menu(move |menu, _, cx| {
                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                menu.item(view_item(
                    "Export to CSV",
                    LucideIcon::Download,
                    view.clone(),
                    |this: &mut Self, _, cx| this.export_statistics(false, cx),
                ))
                .item(view_item(
                    "Export to Excel",
                    LucideIcon::FileSpreadsheet,
                    view.clone(),
                    |this: &mut Self, _, cx| this.export_statistics(true, cx),
                ))
            });
        self.panes("fit-stats-panes", Page::Statistics, side, table, p, cx)
    }

    fn stats_row(&self, index: usize, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(row) = self.stats.rows.get(index) else {
            return div().into_any_element();
        };
        let selected = self.stats.selected == Some(index);
        let cols = self.stats.mode.cols();
        let cells = cols.iter().zip(&row.cells).enumerate();
        let cells = cells.map(|(column, (col, value))| {
            let fill = readable_fill(row.fill(column), self.dark);
            grid::text(col, value.clone(), p.text)
                .h_full()
                .px_1()
                .line_height(px(ROW_H))
                .when(!selected, |el| el.bg(fill))
                .when(row.bold.contains(&column), |el| {
                    el.font_weight(FontWeight::BOLD)
                })
        });
        grid::line()
            .id(("fit-stats-row", index))
            .h(px(ROW_H))
            .py_0()
            .pr(px(20.))
            .rounded_none()
            .cursor_pointer()
            .when(selected, |el| el.bg(p.selection))
            .children(cells)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.stats.selected = Some(index);
                cx.notify();
            }))
            .into_any_element()
    }

    fn render_stats_side(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let mode = |id: &'static str, label: &'static str, icon, mode: Mode| {
            Button::new(id)
                .w_full()
                .icon(icon)
                .label(label)
                .when(self.stats.mode == mode, |button| button.primary())
                .on_click(cx.listener(move |this, _, _, cx| this.show_statistics(mode, cx)))
        };
        let modes = v_flex()
            .w_full()
            .flex_shrink_0()
            .gap_2()
            .child(mode(
                "fit-records",
                "Records",
                LucideIcon::Trophy,
                Mode::Records,
            ))
            .child(mode(
                "fit-last",
                "Last exercises",
                LucideIcon::Calendar,
                Mode::Last,
            ))
            .child(mode(
                "fit-steps",
                "Check steps",
                LucideIcon::Footprints,
                Mode::Steps,
            ))
            .child(mode(
                "fit-goals",
                "Goal tips",
                LucideIcon::Target,
                Mode::Goals,
            ))
            .into_any_element();
        let count = spin_field(
            "fit-record-count",
            &self.stats.count,
            Spin::new(1., 0).min(1.),
            p,
            cx,
        );
        let records = v_flex()
            .w_full()
            .gap_2()
            .child(Select::new(&self.stats.exercise).bg(field_fill(cx)))
            .child(
                h_flex()
                    .w_full()
                    .gap_2()
                    .items_center()
                    .child(charts::toolbar_label("Record count:", p))
                    .child(div().flex_1().min_w_0().child(count)),
            );
        let filter = Self::group("Exercise", p, records).into_any_element();
        let picked = self.stats.selected.unwrap_or(0);
        let chosen = selected_text(&self.stats.exercise, cx);
        let name = self
            .stats
            .rows
            .get(picked)
            .map(|row| row.exercise.clone())
            .filter(|name| !name.is_empty())
            .or_else(|| Some(chosen).filter(|name| !name.is_empty()));
        let preview = name.map(|name| self.stats_preview(name, p, cx));
        v_flex()
            .size_full()
            .gap_3()
            .child(modes)
            .child(filter)
            .children(preview)
    }

    fn stats_preview(&self, name: String, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let width = self.pane_width(Page::Statistics.index() - 1);
        let slot = preview_slot_size(&self.stats.slot, (width - 2., PREVIEW_H - 2.));
        let picture = self.exercise_preview_fitted(&name, false, slot, "fit-avif-stats", cx);
        let (entity, view, menu_name) = (cx.entity(), cx.entity(), name.clone());
        let caption = self.marked_name(&name, false);
        let frame = div()
            .id("fit-stats-preview")
            .w_full()
            .h(px(PREVIEW_H))
            .flex()
            .items_center()
            .justify_center()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .overflow_hidden()
            .on_prepaint(move |bounds, _, cx| {
                entity.update(cx, |this, cx| {
                    if store_preview_slot(&this.stats.slot, bounds) {
                        cx.notify();
                    }
                });
            })
            .tooltip(crate::tooltip::hover("Double-click to open in lightbox"))
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if event.click_count() == 2 {
                    this.open_lightbox(&name, window, cx);
                }
            }))
            .child(picture)
            .context_menu(move |menu, _, cx| {
                sets::exercise_menu(menu, &menu_name, false, &view, cx)
            });
        v_flex()
            .w_full()
            .flex_shrink_0()
            .gap_1()
            .child(frame)
            .child(
                div()
                    .w_full()
                    .text_center()
                    .text_sm()
                    .text_color(p.text)
                    .child(caption),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::*;

    const TODAY: CivilDate = CivilDate {
        year: 2026,
        month: 12,
        day: 26,
    };

    fn record(kind: &str, value: f64, date: &str) -> StatRecord {
        StatRecord {
            exercise_name: "Squat".into(),
            type_name: kind.into(),
            value,
            unit: String::new(),
            date: date.into(),
        }
    }

    #[test]
    fn records_name_the_group_once() {
        let all = vec![
            record("", 50., "2026-12-26"),
            record("", 40., "2020-01-01"),
            record("10 kg", 12.5, "2026-06-01"),
        ];
        let year = vec![
            record("", 50., "2026-12-26"),
            record("10 kg", 12.5, "2026-06-01"),
        ];
        let rows = record_rows(all, year, 5, TODAY, str::to_string);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].cells[..4], ["Squat", "", "50", "times"]);
        assert_eq!(rows[0].cells[4], "2026-12-26 ← 🏆TODAY 📅");
        assert_eq!(rows[0].bold, [4, 7]);
        assert_eq!(rows[1].cells[0], "");
        assert_eq!(rows[1].cells[5], "");
        // The mark of the year is only in the column of all time.
        assert_eq!(rows[2].cells[4], "2026-06-01 ← 🏆LAST 365 DAYS 📅");
        assert_eq!(rows[2].cells[7], "2026-06-01");
    }

    #[test]
    fn steps_show_gaps_and_repeats() {
        let records = [
            ("2026-12-22".to_string(), 1, "100".to_string()),
            ("2026-12-24".to_string(), 2, "5, 7".to_string()),
            ("2026-12-25".to_string(), 1, "9".to_string()),
        ];
        let rows = step_rows(&records, "Steps", TODAY);
        let texts: Vec<String> = rows.iter().map(|row| row.cells.join("|")).collect();
        assert_eq!(
            texts,
            [
                "Duplicate Day|2026-12-24 (Dec 24)|2 records: 5, 7 (2 days ago)",
                "Missing Day|2026-12-23 (Dec 23)|Missing record (3 days ago)",
            ]
        );
        assert_eq!(
            step_rows(&records[2..], "Steps", TODAY)[0].cells[0],
            "All Good ✅"
        );
    }

    #[test]
    fn last_exercises_say_how_long_ago() {
        let item = LastExercise {
            name: "Squat".into(),
            date: "2026-12-08".into(),
            days_ago: 18,
        };
        let row = last_row(&item, "Squat".into());
        assert_eq!(
            row.cells,
            ["Squat", "2026-12-08 (Dec 08)", "18 days ago ⚠️"]
        );
    }
}
