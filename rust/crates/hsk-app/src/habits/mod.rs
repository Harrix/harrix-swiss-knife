//! GPUI Habit tracker — Python `apps/habits` parity.

pub(crate) mod chrome;
mod comments;
mod db;
mod ops;
mod ticktick_sync;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

use crate::caption_chrome::{hexa, px_f32};
use comments::HabitCommentsStore;
use db::{
    last_seven_days, month_bounds, resolve_habits_db_path, Habit, HabitStats, HabitsDb, ProcessRow,
};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::component::popover::Popover;
use gpui_kit::component::radio::Radio;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::TitleBar;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use ops::{
    load_ticktick_stats, load_ticktick_stats_at, sync_sport_habit, ticktick_db_path,
    write_habits_backup, write_ticktick_backup, TickTickStats,
};

const LAST_365_DAYS: &str = "Last 365 days";
const ALL_YEARS: &str = "All";

#[derive(Clone, Copy, PartialEq, Eq)]
enum ChartMode {
    Heatmap,
    ByYear,
    ByMonth,
    CompareLast,
    CompareSame,
}

impl ChartMode {
    fn habit_modes() -> &'static [(Self, &'static str)] {
        &[
            (Self::Heatmap, "Heatmap"),
            (Self::ByMonth, "By month"),
            (Self::CompareLast, "Compare last months"),
            (Self::CompareSame, "Compare same months"),
        ]
    }

    fn ticktick_modes() -> &'static [(Self, &'static str)] {
        &[
            (Self::Heatmap, "Heatmap"),
            (Self::ByYear, "By year"),
            (Self::ByMonth, "By month"),
            (Self::CompareLast, "Compare last months"),
            (Self::CompareSame, "Compare same months"),
        ]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ChartPeriod {
    Last365,
    All,
    Year(i32),
}

use crate::identity_menu::{div, h_flex, v_flex};
use crate::soft_calendar::{days_in_month, CivilDate, WEEKDAYS};

pub const WINDOW_TITLE: &str = "Habit tracker";
/// Python `CheckCircle` hit target: 24px plus the 8px checks gap = 32px pitch.
const WEEK_DAY_HIT: f32 = 24.;
const WEEK_DAY_CIRCLE: f32 = 22.;
const WEEK_RING: f32 = 34.;
/// Python `POPULAR_EMOJI_PRESETS` — order matters for habit defaults.
const HABIT_EMOJI_PRESETS: &[&str] = &[
    "✅", "🏃", "🚶", "🚴", "🏋️", "🧘", "💧", "🥗", "🍎", "☕", "📚", "✍️", "🧠", "💤", "🌅", "🌙",
    "🧹", "🧺", "💊", "🦷", "🧴", "🎧", "🎸", "🎨", "📷", "💻", "📧", "📞", "💰", "🛒", "🌱", "🌳",
    "🐶", "🐱", "❤️", "🔥", "⭐", "🎯", "📌", "🗓️", "⏰", "📝", "📖", "🧩", "🎮", "⚽", "🎾", "🏊",
];
#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Dashboard,
    Habits,
    Charts,
    TickTick,
}

impl Page {
    fn index(self) -> usize {
        match self {
            Self::Dashboard => 0,
            Self::Habits => 1,
            Self::Charts => 2,
            Self::TickTick => 3,
        }
    }

    fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Habits,
            2 => Self::Charts,
            3 => Self::TickTick,
            _ => Self::Dashboard,
        }
    }
}

#[derive(Clone, Copy)]
struct Palette {
    window_bg: Hsla,
    titlebar_bg: Hsla,
    tile_bg: Hsla,
    border: Hsla,
    text: Hsla,
    text_secondary: Hsla,
    accent: Hsla,
    selection: Hsla,
    hover: Hsla,
    done: Hsla,
}

impl Palette {
    fn from_dark(dark: bool) -> Self {
        if dark {
            Self {
                window_bg: hexa(0x20_20_20, 0.30),
                titlebar_bg: hexa(0x2A_2A_2A, 0.0),
                tile_bg: hexa(0x2A_2A_2A, 0.72),
                border: hexa(0xFF_FF_FF, 0.08),
                text: hexa(0xFF_FF_FF, 0.94),
                text_secondary: hexa(0xFF_FF_FF, 0.70),
                accent: hexa(0x8F_BB_E0, 1.0),
                selection: hexa(0x3A_78_BC, 0.28),
                hover: hexa(0xFF_FF_FF, 0.06),
                done: hexa(0x3A_78_BC, 0.95),
            }
        } else {
            Self {
                window_bg: crate::caption_chrome::light_window_bg(),
                titlebar_bg: hexa(0xEB_EB_EB, 0.0),
                tile_bg: hexa(0xFF_FF_FF, 0.78),
                border: hexa(0x00_00_00, 0.07),
                text: hexa(0x1A_1A_1A, 0.94),
                text_secondary: hexa(0x5C_63_70, 1.0),
                accent: hexa(0x3A_78_BC, 1.0),
                selection: hexa(0xEA_F1_F8, 1.0),
                hover: hexa(0xF3_F7_FB, 1.0),
                done: hexa(0x3A_78_BC, 0.95),
            }
        }
    }
}

struct HabitsView {
    caption_icon: PathBuf,
    project_root: PathBuf,
    dark: bool,
    presentation_mode: bool,
    presentation_db: Option<PathBuf>,
    page: Page,
    db: Option<HabitsDb>,
    /// Number of the latest database load; results of older loads are dropped.
    load_id: u64,
    comments: HabitCommentsStore,
    habits: Vec<Habit>,
    archived: Vec<Habit>,
    show_archived: bool,
    show_all_records: bool,
    add_is_bool: bool,
    edit_lucide: String,
    lucide_picker_open: bool,
    selected: Option<i64>,
    selected_process: Option<(String, i64)>,
    chart_years: Vec<i32>,
    chart_mode: ChartMode,
    chart_period: ChartPeriod,
    stats: HashMap<i64, HabitStats>,
    week_values: HashMap<i64, HashMap<String, i64>>,
    month_values: HashMap<String, i64>,
    year_values: HashMap<String, i64>,
    process_rows: Vec<ProcessRow>,
    month_comments: Vec<comments::HabitDayComment>,
    view_year: i32,
    view_month: u32,
    chart_year: i32,
    ticktick: TickTickStats,
    ticktick_mode: ChartMode,
    ticktick_period: ChartPeriod,
    ticktick_project: Option<String>,
    ticktick_day: Option<String>,
    status: String,
    name_input: Entity<InputState>,
    emoji_input: Entity<InputState>,
    chart_search: Entity<InputState>,
    emoji_picker_open: bool,
    detail_menu_open: bool,
    all_comments: Option<Vec<(String, String)>>,
    dashboard_scroll: ScrollHandle,
    table_scroll: ScrollHandle,
    process_scroll: ScrollHandle,
    heat_scroll: ScrollHandle,
    heat_x_scroll: ScrollHandle,
    ticktick_scroll: ScrollHandle,
    ticktick_day_scroll: ScrollHandle,
    comments_scroll: ScrollHandle,
    all_comments_scroll: ScrollHandle,
    chart_habits_scroll: ScrollHandle,
    /// Part of the window width taken by the habit list on the dashboard.
    dashboard_share: f32,
    habits_w: f32,
    charts_w: f32,
    ticktick_w: f32,
    split_drag: Option<crate::splitter::Drag>,
    _f1_help: Subscription,
    _keys: Subscription,
}

impl HabitsView {
    fn new(
        caption_icon: PathBuf,
        project_root: PathBuf,
        dark: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Theme::change(
            if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            Some(window),
            cx,
        );
        window.on_window_should_close(cx, |_window, _cx| {
            hsk_win::hide_gpui_window(WINDOW_TITLE);
            false
        });
        crate::window_placement::place_opened_app_window(WINDOW_TITLE);
        crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        window.defer(cx, |window, _| {
            crate::window_placement::place_opened_app_window(WINDOW_TITLE);
            crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        });
        crate::fonts::apply_ui_font(cx);
        let today = CivilDate::today();
        let config =
            crate::config::load_app_config(&project_root).unwrap_or(serde_json::Value::Null);
        let mut view = Self {
            caption_icon,
            project_root: project_root.clone(),
            dark,
            presentation_mode: false,
            presentation_db: None,
            page: Page::Dashboard,
            db: None,
            load_id: 0,
            comments: HabitCommentsStore::from_config(&config),
            habits: Vec::new(),
            archived: Vec::new(),
            show_archived: false,
            show_all_records: false,
            add_is_bool: false,
            edit_lucide: String::new(),
            lucide_picker_open: false,
            selected: None,
            selected_process: None,
            chart_years: Vec::new(),
            chart_mode: ChartMode::Heatmap,
            chart_period: ChartPeriod::Last365,
            stats: HashMap::new(),
            week_values: HashMap::new(),
            month_values: HashMap::new(),
            year_values: HashMap::new(),
            process_rows: Vec::new(),
            month_comments: Vec::new(),
            view_year: today.year,
            view_month: today.month,
            chart_year: today.year,
            ticktick: TickTickStats::default(),
            ticktick_mode: ChartMode::Heatmap,
            ticktick_period: ChartPeriod::Last365,
            ticktick_project: None,
            ticktick_day: Some(today.format()),
            status: String::new(),
            name_input: cx.new(|cx| InputState::new(window, cx).placeholder("Habit name")),
            emoji_input: cx.new(|cx| InputState::new(window, cx).placeholder("Emoji")),
            chart_search: cx.new(|cx| InputState::new(window, cx).placeholder("Search")),
            emoji_picker_open: false,
            detail_menu_open: false,
            all_comments: None,
            dashboard_scroll: ScrollHandle::new(),
            table_scroll: ScrollHandle::new(),
            process_scroll: ScrollHandle::new(),
            heat_scroll: ScrollHandle::new(),
            heat_x_scroll: ScrollHandle::new(),
            ticktick_scroll: ScrollHandle::new(),
            ticktick_day_scroll: ScrollHandle::new(),
            comments_scroll: ScrollHandle::new(),
            all_comments_scroll: ScrollHandle::new(),
            chart_habits_scroll: ScrollHandle::new(),
            dashboard_share: {
                // Python keeps the panes at 3:2 when the window is resized.
                let sizes = crate::splitter::load_sizes(
                    &project_root,
                    "habits_dashboard_splitter_sizes_v1",
                    &[720., 480.],
                );
                sizes[0] / (sizes[0] + sizes[1])
            },
            habits_w: crate::splitter::load_sizes(
                &project_root,
                "habits_process_splitter_sizes_v1",
                &[540., 900.],
            )[0]
            .max(520.),
            charts_w: crate::splitter::load_sizes(
                &project_root,
                "habits_charts_splitter_sizes_v2",
                &[280., 1348.],
            )[0],
            ticktick_w: crate::splitter::load_sizes(
                &project_root,
                "habits_ticktick_splitter_sizes_v1",
                &[240., 1100.],
            )[0],
            split_drag: None,
            _f1_help: crate::app_menu::bind_f1_shortcuts(
                cx,
                window,
                "Habits tracker",
                crate::app_menu::tracker_shortcuts(&[
                    ("Habits", "↑ ↓", "Move among habits"),
                    ("Habits", "Enter", "Keep the current habit selected"),
                ]),
                |this: &Self| this.dark,
            ),
            _keys: {
                let handle = window.window_handle();
                cx.observe_keystrokes(move |this, event, window, cx| {
                    if window.window_handle() != handle {
                        return;
                    }
                    let key = event.keystroke.key.as_str();
                    let mods = &event.keystroke.modifiers;
                    if key == "c" && mods.control && !mods.alt && !mods.shift {
                        if this.any_form_input_focused(window, cx) {
                            return;
                        }
                        this.copy_selected_habit(cx);
                    }
                    if this.any_form_input_focused(window, cx) || mods.modified() {
                        return;
                    }
                    if matches!(this.page, Page::Dashboard | Page::Habits) {
                        match key {
                            "up" => this.move_habit_selection(-1, cx),
                            "down" => this.move_habit_selection(1, cx),
                            "enter" => {
                                if this.selected.is_none() {
                                    this.move_habit_selection(1, cx);
                                }
                            }
                            _ => {}
                        }
                    }
                })
            },
        };
        cx.subscribe_in(&view.name_input, window, |this, _, event, _, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.add_habit(cx);
            }
        })
        .detach();
        cx.subscribe_in(&view.chart_search, window, |_, _, event, _, cx| {
            if matches!(event, InputEvent::Change { .. }) {
                cx.notify();
            }
        })
        .detach();
        view.reload(cx);
        view
    }

    fn palette(&self) -> Palette {
        Palette::from_dark(self.dark)
    }

    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        crate::caption_chrome::toggle_cached_theme(&mut self.dark, cx);
        cx.notify();
    }

    fn drag_split(&mut self, event: &MouseMoveEvent, window: &Window, cx: &mut Context<Self>) {
        let Some(drag) = self.split_drag else {
            return;
        };
        let Some(x) = crate::splitter::move_x(event) else {
            self.end_split(window, cx);
            return;
        };
        let viewport = px_f32(window.viewport_size().width);
        let next = drag.start_size + (x - drag.start);
        match drag.key {
            0 => {
                self.dashboard_share =
                    crate::splitter::clamp_size(next, 280., viewport - 280.) / viewport.max(1.);
            }
            1 => self.habits_w = crate::splitter::clamp_size(next, 500., viewport - 280.),
            2 => self.charts_w = crate::splitter::clamp_size(next, 200., viewport - 280.),
            3 => self.ticktick_w = crate::splitter::clamp_size(next, 200., viewport - 280.),
            _ => {}
        }
        cx.notify();
    }

    fn end_split(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(drag) = self.split_drag.take() else {
            return;
        };
        let viewport = px_f32(window.viewport_size().width);
        match drag.key {
            0 => crate::splitter::save_sizes(
                &self.project_root,
                "habits_dashboard_splitter_sizes_v1",
                &[
                    viewport * self.dashboard_share,
                    viewport * (1. - self.dashboard_share),
                ],
            ),
            1 => crate::splitter::save_sizes(
                &self.project_root,
                "habits_process_splitter_sizes_v1",
                &[self.habits_w, (viewport - self.habits_w - 24.).max(240.)],
            ),
            2 => crate::splitter::save_sizes(
                &self.project_root,
                "habits_charts_splitter_sizes_v2",
                &[self.charts_w, (viewport - self.charts_w - 24.).max(280.)],
            ),
            3 => crate::splitter::save_sizes(
                &self.project_root,
                "habits_ticktick_splitter_sizes_v1",
                &[
                    self.ticktick_w,
                    (viewport - self.ticktick_w - 24.).max(280.),
                ],
            ),
            _ => {}
        }
        cx.notify();
    }

    fn selected_habit(&self) -> Option<&Habit> {
        let id = self.selected?;
        self.habits
            .iter()
            .chain(self.archived.iter())
            .find(|item| item.id == id)
    }

    /// Open the database and sync sport days in the background, then refresh the view.
    ///
    /// Another program (Dropbox, the Python app) can hold the file for seconds, and
    /// waiting for it on the UI thread leaves an empty window that does not respond.
    fn reload(&mut self, cx: &mut Context<Self>) {
        let path = self
            .presentation_db
            .clone()
            .unwrap_or_else(|| resolve_habits_db_path(&self.project_root));
        if self.db.as_ref().is_some_and(|db| db.path != path) {
            // Edits must not reach the previous database after a mode switch.
            self.db = None;
        }
        self.load_id += 1;
        let load_id = self.load_id;
        let sync_root = (!self.presentation_mode).then(|| self.project_root.clone());
        self.status = "Loading habits…".into();
        cx.notify();
        cx.spawn(async move |this, cx| loop {
            let job_path = path.clone();
            let job_root = sync_root.clone();
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let db = HabitsDb::open(&job_path)?;
                    let synced = job_root.map_or(0, |root| sync_sport_habit(&db, &root));
                    db.use_on_ui_thread();
                    anyhow::Ok((db, synced))
                })
                .await;
            let busy = loaded.as_ref().is_err_and(db::is_busy);
            let current = this.update(cx, |this, cx| {
                if this.load_id != load_id {
                    return false;
                }
                match loaded {
                    Ok((db, synced)) => {
                        this.db = Some(db);
                        this.status = if synced > 0 {
                            format!("Sport habit synced · {synced} day(s) · {}", path.display())
                        } else {
                            path.display().to_string()
                        };
                        this.refresh_data();
                    }
                    Err(_) if busy => {
                        this.status = format!(
                            "Waiting: the database is used by another program · {}",
                            path.display()
                        );
                    }
                    Err(err) => {
                        this.db = None;
                        this.status = format!("❌ {err:#}");
                    }
                }
                cx.notify();
                true
            });
            if !busy || !current.unwrap_or(false) {
                break;
            }
            cx.background_executor()
                .timer(std::time::Duration::from_secs(1))
                .await;
        })
        .detach();
    }

    fn refresh_data(&mut self) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        self.habits = match db.habits(false) {
            Ok(habits) => habits,
            Err(err) => {
                // Keep the data on screen instead of clearing it.
                self.status = format!("❌ {err:#}");
                return;
            }
        };
        self.archived = db
            .habits(true)
            .unwrap_or_default()
            .into_iter()
            .filter(|item| item.is_archived)
            .collect();
        if self.selected.is_none() {
            self.selected = self.habits.first().map(|item| item.id);
        }
        if let Some(id) = self.selected {
            let still = self
                .habits
                .iter()
                .chain(self.archived.iter())
                .any(|item| item.id == id);
            if !still {
                self.selected = self.habits.first().map(|item| item.id);
            }
        }
        self.stats = db.stats_map().unwrap_or_default();
        let today = CivilDate::today();
        let week = last_seven_days(today);
        let ids: Vec<i64> = self.habits.iter().map(|item| item.id).collect();
        self.week_values = db
            .values_between_map(&ids, &week[0].format(), &week[6].format())
            .unwrap_or_default();
        if let Some(id) = self.selected {
            let (from, to) = month_bounds(self.view_year, self.view_month);
            self.month_values = db.values_between(id, &from, &to).unwrap_or_default();
            self.year_values = db.calendar_values(id).unwrap_or_default();
            self.chart_years = db.habits_years().unwrap_or_default();
            if self.chart_years.is_empty() {
                self.chart_years = db.habit_years(id).unwrap_or_default();
            }
            self.month_comments =
                self.comments
                    .comments_in_month(id, self.view_year, self.view_month);
        } else {
            self.month_values.clear();
            self.year_values.clear();
            self.month_comments.clear();
            self.chart_years.clear();
        }
        let limit = if self.show_all_records { 0 } else { 1000 };
        self.process_rows = db.process_rows(limit).unwrap_or_default();
        if self.page == Page::TickTick {
            self.ticktick = if let Some(path) = &self.presentation_db {
                load_ticktick_stats_at(&crate::presentation_mode::presentation_ticktick_db_path(
                    path,
                ))
            } else {
                load_ticktick_stats()
            };
        }
    }

    fn select_habit(&mut self, id: i64, cx: &mut Context<Self>) {
        self.selected = Some(id);
        self.refresh_data();
        cx.notify();
    }

    fn visible_habit_ids(&self) -> Vec<i64> {
        self.habits
            .iter()
            .chain(self.archived.iter().filter(|_| self.show_archived))
            .map(|habit| habit.id)
            .collect()
    }

    fn move_habit_selection(&mut self, delta: i32, cx: &mut Context<Self>) {
        let ids = self.visible_habit_ids();
        let current = self
            .selected
            .and_then(|id| ids.iter().position(|item| *item == id));
        let Some(next) = crate::keyboard_nav::list_step(current, delta, ids.len()) else {
            return;
        };
        self.select_habit(ids[next], cx);
        crate::keyboard_nav::reveal_row(&self.dashboard_scroll, next, 64.);
    }

    fn habit_is_bool(&self, habit_id: i64) -> bool {
        self.habits
            .iter()
            .chain(self.archived.iter())
            .find(|item| item.id == habit_id)
            .map(|item| item.is_bool)
            .unwrap_or(true)
    }

    fn play_stored_checkin(&self, habit_id: i64, date: &str) {
        let value = self
            .db
            .as_ref()
            .and_then(|db| db.value_on(habit_id, date).ok())
            .flatten();
        play_checkin_sound(&self.project_root, value);
    }

    fn set_day_value(
        &mut self,
        habit_id: i64,
        date: CivilDate,
        value: Option<i64>,
        cx: &mut Context<Self>,
    ) {
        if date.format() > CivilDate::today().format() {
            return;
        }
        let date_str = date.format();
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let saved = db.set_checkin(habit_id, &date_str, value);
        self.finish_checkin(saved, habit_id, &date_str, cx);
    }

    /// Refresh after writing a day; a failed write is shown in the status bar.
    fn finish_checkin(
        &mut self,
        saved: anyhow::Result<()>,
        habit_id: i64,
        date: &str,
        cx: &mut Context<Self>,
    ) {
        if let Err(err) = saved {
            self.status = format!("❌ Not saved: {err:#}");
        } else {
            self.play_stored_checkin(habit_id, date);
            self.refresh_data();
        }
        cx.notify();
    }

    fn toggle_day(&mut self, habit_id: i64, date: CivilDate, cx: &mut Context<Self>) {
        if date.format() > CivilDate::today().format() {
            return;
        }
        let Some(db) = self.db.as_ref() else {
            return;
        };
        if self.habit_is_bool(habit_id) {
            let date_str = date.format();
            let saved = db.toggle_checkin(habit_id, &date_str);
            self.finish_checkin(saved, habit_id, &date_str, cx);
            return;
        }
        let current = db.value_on(habit_id, &date.format()).ok().flatten();
        let initial = current.map(|value| value.to_string()).unwrap_or_default();
        let view = cx.entity();
        let dark = self.dark;
        let date_str = date.format();
        crate::text_result::prompt_text(cx, dark, "Habit value", &initial, move |cx, text| {
            let _ = view.update(cx, |this, cx| {
                let trimmed = text.trim();
                let value = if trimmed.is_empty() {
                    None
                } else if let Ok(value) = trimmed.parse::<i64>() {
                    Some(value)
                } else {
                    return;
                };
                if let Some(db) = this.db.as_ref() {
                    let saved = db.set_checkin(habit_id, &date_str, value);
                    this.finish_checkin(saved, habit_id, &date_str, cx);
                }
            });
        });
    }

    fn fill_month_not_done(&mut self, cx: &mut Context<Self>) {
        let Some(habit_id) = self.selected else {
            return;
        };
        let dates = absent_dates_in_month(
            self.view_year,
            self.view_month,
            &self.month_values,
            CivilDate::today(),
        );
        if dates.is_empty() {
            self.status = "No empty days to fill".into();
            cx.notify();
            return;
        }
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let days: Vec<(String, i64)> = dates.iter().map(|date| (date.clone(), 0)).collect();
        if let Err(err) = db.set_checkins(habit_id, &days) {
            self.status = format!("❌ Not saved: {err:#}");
            cx.notify();
            return;
        }
        play_checkin_sound(&self.project_root, Some(0));
        self.status = format!("Marked {} empty days as not done", dates.len());
        self.refresh_data();
        cx.notify();
    }

    fn drop_habit(&mut self, moved_id: i64, target_id: i64, cx: &mut Context<Self>) {
        if moved_id == target_id {
            return;
        }
        let mut ids: Vec<i64> = self.habits.iter().map(|habit| habit.id).collect();
        let Some(from) = ids.iter().position(|id| *id == moved_id) else {
            return;
        };
        let Some(to) = ids.iter().position(|id| *id == target_id) else {
            return;
        };
        let moved = ids.remove(from);
        ids.insert(to, moved);
        if let Some(db) = self.db.as_ref() {
            let _ = db.reorder_habits(&ids);
        }
        self.refresh_data();
        cx.notify();
    }

    fn any_form_input_focused(&self, window: &Window, cx: &App) -> bool {
        [&self.name_input, &self.emoji_input, &self.chart_search]
            .into_iter()
            .any(|input| input.read(cx).focus_handle(cx).is_focused(window))
    }

    fn copy_selected_habit(&mut self, cx: &mut Context<Self>) {
        let Some(habit) = self.selected_habit() else {
            return;
        };
        let text = if habit.emoji.trim().is_empty() {
            habit.name.clone()
        } else {
            format!("{}\t{}", habit.emoji, habit.name)
        };
        crate::toast::copy_text(cx, text);
        self.status = "Copied selected habit".into();
        cx.notify();
    }

    fn suggest_emoji_with_ai(&mut self, cx: &mut Context<Self>) {
        let name = self.name_input.read(cx).value().to_string();
        if name.trim().is_empty() {
            self.status = "Enter a habit name first.".into();
            cx.notify();
            return;
        }
        let root = self.project_root.clone();
        self.status = "Suggesting emoji…".into();
        cx.notify();
        let (cancel, toast) = crate::toast::begin_http(cx, "Suggesting emoji…");
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let outcome = {
                        let prompt = crate::ai::build_prompt(
                            &root,
                            "habits_emoji_suggest",
                            &[("HABIT_NAME", name.trim())],
                        )?;
                        crate::ai::ask(&root, &prompt, &[], None)
                    };
                    crate::job_cancel::clear();
                    outcome
                })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                if crate::toast::finish_http(cx, toast, &cancel) {
                    this.status = "Cancelled".into();
                    cx.notify();
                    return;
                }
                match outcome {
                    Ok(text) => {
                        let emoji = parse_habit_emoji_response(&text);
                        if emoji.is_empty() {
                            this.status = "AI returned no emoji".into();
                        } else {
                            this.emoji_input.update(cx, |input, cx| {
                                input.set_value(emoji.clone(), window, cx);
                            });
                            this.status = format!("Suggested emoji {emoji}");
                        }
                    }
                    Err(err) => this.status = format!("Emoji AI failed: {err:#}"),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn add_habit(&mut self, cx: &mut Context<Self>) {
        let name = self.name_input.read(cx).value().to_string();
        if name.trim().is_empty() {
            self.status = "Enter a habit name.".into();
            cx.notify();
            return;
        }
        let emoji = self.emoji_input.read(cx).value().to_string();
        if let Some(db) = self.db.as_ref() {
            match db.add_habit(&name, self.add_is_bool, &emoji) {
                Ok(id) => {
                    if !self.edit_lucide.trim().is_empty() {
                        let _ = db.update_habit(
                            id,
                            &name,
                            self.add_is_bool,
                            false,
                            &emoji,
                            &self.edit_lucide,
                        );
                    }
                    self.selected = Some(id);
                    self.status = format!("Added {name}");
                    self.add_is_bool = false;
                    self.edit_lucide.clear();
                }
                Err(err) => self.status = format!("❌ {err}"),
            }
        }
        self.refresh_data();
        cx.notify();
    }

    fn save_selected(&mut self, cx: &mut Context<Self>) {
        let Some(habit) = self.selected_habit().cloned() else {
            return;
        };
        let name = self.name_input.read(cx).value().to_string();
        let emoji = self.emoji_input.read(cx).value().to_string();
        if name.trim().is_empty() {
            return;
        }
        if let Some(db) = self.db.as_ref() {
            let _ = db.update_habit(
                habit.id,
                &name,
                self.add_is_bool,
                habit.is_archived,
                &emoji,
                &self.edit_lucide,
            );
        }
        self.refresh_data();
        cx.notify();
    }

    fn archive_selected(&mut self, archived: bool, cx: &mut Context<Self>) {
        if let (Some(id), Some(db)) = (self.selected, self.db.as_ref()) {
            let _ = db.set_archived(id, archived);
        }
        self.refresh_data();
        cx.notify();
    }

    fn delete_selected(&mut self, cx: &mut Context<Self>) {
        if let (Some(id), Some(db)) = (self.selected, self.db.as_ref()) {
            let _ = db.delete_habit(id);
            self.selected = None;
        }
        self.refresh_data();
        cx.notify();
    }

    fn delete_selected_process(&mut self, cx: &mut Context<Self>) {
        let Some((date, habit_id)) = self.selected_process.clone() else {
            self.status = "Select a record to delete".into();
            cx.notify();
            return;
        };
        if let Some(db) = self.db.as_ref() {
            if let Some(row) = self
                .process_rows
                .iter()
                .find(|row| row.date == date && row.habit_id == habit_id)
            {
                let _ = db.delete_process(row.id);
            }
        }
        self.selected_process = None;
        self.refresh_data();
        cx.notify();
    }

    fn export_process_table(&mut self, cx: &mut Context<Self>) {
        let habits: Vec<&Habit> = self
            .habits
            .iter()
            .chain(self.archived.iter().filter(|_| self.show_archived))
            .collect();
        let allowed: HashSet<i64> = habits.iter().map(|habit| habit.id).collect();
        let mut cells: HashMap<(String, i64), i64> = HashMap::new();
        let mut dates = std::collections::BTreeSet::new();
        for row in &self.process_rows {
            if !allowed.contains(&row.habit_id) {
                continue;
            }
            dates.insert(row.date.clone());
            cells.insert((row.date.clone(), row.habit_id), row.value);
        }
        let mut date_list: Vec<String> = dates.into_iter().collect();
        date_list.sort_by(|left, right| right.cmp(left));
        let mut headers = vec!["Date".to_string()];
        headers.extend(habits.iter().map(|habit| habit.name.clone()));
        let rows = date_list
            .iter()
            .map(|date| {
                let mut row = vec![date.clone()];
                for habit in &habits {
                    row.push(
                        cells
                            .get(&(date.clone(), habit.id))
                            .map(|value| value.to_string())
                            .unwrap_or_default(),
                    );
                }
                row
            })
            .collect();
        let start = self.project_root.join("temp");
        let view = cx.entity();
        crate::table_export::save_with_dialog(
            cx,
            start,
            crate::table_export::suggested_name("habits-process", true),
            headers,
            rows,
            "Habits".into(),
            move |cx, result| {
                let _ = view.update(cx, |this, cx| {
                    this.status = match result {
                        Ok(path) => format!("Exported {}", path.display()),
                        Err(err) => format!("❌ {err}"),
                    };
                    cx.notify();
                });
            },
        );
    }

    fn show_all_comments(&mut self, cx: &mut Context<Self>) {
        let Some(habit) = self.selected_habit().cloned() else {
            return;
        };
        if !self.comments.is_configured() {
            self.status =
                "Habit comments folder is not configured. Set path_habit_comments or path_notes."
                    .into();
            cx.notify();
            return;
        }
        let items = self
            .comments
            .comments_for_habit(habit.id)
            .into_iter()
            .map(|item| (item.date, item.text))
            .collect::<Vec<_>>();
        if items.is_empty() {
            self.status = format!("No comments yet for {}.", habit.name);
            self.all_comments = None;
        } else {
            self.all_comments = Some(items);
        }
        self.detail_menu_open = false;
        cx.notify();
    }

    fn assign_sport_habit(&mut self, cx: &mut Context<Self>) {
        let Some(habit) = self.selected_habit().cloned() else {
            return;
        };
        let path = crate::config::config_file_path(&self.project_root);
        if let Err(err) = harrix_rslib::dev::config_update_value(
            "habits_sport_habit_name",
            serde_json::json!(habit.name),
            &path,
            false,
        ) {
            self.status = format!("❌ {err}");
        } else {
            self.status = format!("Sport habit assigned: {}", habit.name);
            self.detail_menu_open = false;
        }
        cx.notify();
    }

    fn sport_habit_name(&self) -> String {
        crate::config::load_app_config(&self.project_root)
            .and_then(|config| {
                config
                    .get("habits_sport_habit_name")
                    .and_then(|value| value.as_str())
                    .map(|text| text.trim().to_string())
            })
            .unwrap_or_default()
    }

    fn edit_selected_from_detail(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(habit) = self.selected_habit().cloned() else {
            return;
        };
        self.page = Page::Habits;
        self.detail_menu_open = false;
        self.name_input.update(cx, |input, cx| {
            input.set_value(habit.name.clone(), window, cx);
        });
        self.emoji_input.update(cx, |input, cx| {
            input.set_value(habit.emoji.clone(), window, cx);
        });
        self.add_is_bool = habit.is_bool;
        self.edit_lucide = habit.icon_lucide.clone();
        self.status = format!("Edit «{}» above, then Save selected.", habit.name);
        cx.notify();
    }

    fn edit_comment(&mut self, date: String, cx: &mut Context<Self>) {
        let Some(habit) = self.selected_habit().cloned() else {
            return;
        };
        if !self.comments.is_configured() {
            self.status =
                "Habit comments folder is not configured. Set path_habit_comments or path_notes."
                    .into();
            cx.notify();
            return;
        }
        let initial = self.comments.comment(habit.id, &date);
        let dark = self.dark;
        let view = cx.entity();
        crate::text_result::prompt_text(
            cx,
            dark,
            &format!("Comment · {} · {date}", habit.name),
            &initial,
            move |cx, text| {
                let _ = view.update(cx, |this, cx| {
                    match this
                        .comments
                        .set_comment(habit.id, &date, &text, &habit.name)
                    {
                        Ok(_) => this.status = format!("Comment saved for {date}"),
                        Err(err) => this.status = format!("❌ {err}"),
                    }
                    this.refresh_data();
                    cx.notify();
                });
            },
        );
    }

    fn backup(&mut self, cx: &mut Context<Self>) {
        match write_habits_backup(&self.project_root) {
            Ok(folder) => self.status = format!("Backup: {}", folder.display()),
            Err(err) => self.status = format!("❌ {err}"),
        }
        cx.notify();
    }

    fn render_titlebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let content_w = (px_f32(window.viewport_size().width)
            - crate::caption_chrome::TITLEBAR_CONTROLS_W)
            .max(200.);
        crate::caption_chrome::caption_title_bar()
            .h(px(crate::caption_chrome::CAPTION_ROW_PX))
            .bg(p.titlebar_bg)
            .border_color(gpui_kit::transparent_black())
            .child(
                h_flex()
                    .id("hab-caption")
                    .h_full()
                    .w(px(content_w))
                    .min_w_0()
                    .pr_1()
                    .gap_2()
                    .items_center()
                    .overflow_hidden()
                    .child(crate::caption_chrome::caption_icon_button(
                        self.caption_icon.clone(),
                        p.text,
                        WINDOW_TITLE,
                        window,
                    ))
                    .child(crate::caption_chrome::caption_title(
                        if self.presentation_mode {
                            "Habit tracker - Harrix Swiss Knife — Presentation mode"
                        } else {
                            "Habit tracker - Harrix Swiss Knife"
                        },
                        p.text,
                    ))
                    .child(crate::caption_chrome::caption_tabs(
                        "hab-tabs",
                        ["Dashboard", "Habits", "Charts", "TickTick"],
                        self.page.index(),
                        p.text_secondary,
                        p.text,
                        p.accent,
                        cx.listener(|this, index: &usize, _, cx| {
                            this.page = Page::from_index(*index);
                            this.refresh_data();
                            cx.notify();
                        }),
                    ))
                    .child(div().flex_1())
                    // Match Python caption: menus only (Backup / Refresh live under Commands).
                    .child(self.render_app_menus(cx))
                    .child(crate::caption_chrome::caption_theme_toggle(
                        "hab-theme",
                        "hab-theme-btn",
                        self.dark,
                        p.text,
                        cx.listener(|this, _, _, cx| this.toggle_theme(cx)),
                    )),
            )
    }

    fn render_dashboard(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let today = CivilDate::today();
        let week = last_seven_days(today);
        let habit_count = self.habits.len();
        let viewport = px_f32(window.viewport_size().width);
        let dashboard_w = viewport * self.dashboard_share;
        let accent = p.accent;
        let track = if self.dark {
            hexa(0xFF_FF_FF, 0.12)
        } else {
            hexa(0x5C_63_70, 0.18)
        };
        h_flex()
            .id("hab-dash-panes")
            .size_full()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.end_split(window, cx);
                }),
            )
            .child(
                v_flex()
                    .w(px(dashboard_w))
                    .flex_shrink_0()
                    .h_full()
                    .min_h_0()
                    .p_3()
                    .gap_2()
                    .child(
                        h_flex()
                            .items_center()
                            .child(div().flex_1().text_sm().child("Habit"))
                            .when(!self.archived.is_empty(), |el| {
                                let show = self.show_archived;
                                el.child(
                                    Button::new("hab-show-archived")
                                        .ghost()
                                        .icon(if show {
                                            LucideIcon::EyeOff
                                        } else {
                                            LucideIcon::Eye
                                        })
                                        .label(format!("Archived ({})", self.archived.len()))
                                        .tooltip(if show {
                                            "Hide archived habits"
                                        } else {
                                            "Show archived habits"
                                        })
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.show_archived = !this.show_archived;
                                            cx.notify();
                                        })),
                                )
                            }),
                    )
                    .child(
                        h_flex()
                            .id("hab-week-row")
                            .w_full()
                            // Python stretches the seven day headers across the pane.
                            .gap(px(4.))
                            .tooltip(crate::tooltip::hover(
                                "Shared progress for the last seven days (ending today): completed habits ÷ all habits.",
                            ))
                            .children(week.iter().map(|day| {
                                let done = self
                                    .habits
                                    .iter()
                                    .filter(|habit| {
                                        self.week_values
                                            .get(&habit.id)
                                            .and_then(|map| map.get(&day.format()))
                                            .copied()
                                            .unwrap_or(0)
                                            > 0
                                    })
                                    .count();
                                let ratio = if habit_count == 0 {
                                    0.0
                                } else {
                                    done as f32 / habit_count as f32
                                };
                                let is_today = day.format() == today.format();
                                div()
                                    .id(SharedString::from(format!("hab-week-head-{}", day.format())))
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap_1()
                                    .flex_1()
                                    .min_w(px(WEEK_RING))
                                    .tooltip(crate::tooltip::hover(format!(
                                        "{} {}: {done} of {habit_count} habits done",
                                        WEEKDAYS[weekday_mon0(*day) as usize],
                                        day.day
                                    )))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(if is_today { p.accent } else { p.text_secondary })
                                            .child(format!(
                                                "{} {}",
                                                WEEKDAYS[weekday_mon0(*day) as usize],
                                                day.day
                                            )),
                                    )
                                    .child(chrome::progress_ring(ratio, WEEK_RING, p.accent, track))
                            })),
                    )
                    .child(crate::scroll_pane::vertical(
                        "hab-list",
                        &self.dashboard_scroll,
                        v_flex().w_full().children(
                            self.habits
                                .iter()
                                .map(|habit| self.render_habit_row(habit, &week, p, cx)),
                        ),
                    ))
                    .when(self.show_archived, |el| {
                        el.child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(p.text_secondary)
                                        .child("Archived"),
                                )
                                .children(
                                    self.archived
                                        .iter()
                                        .map(|habit| self.render_habit_row(habit, &week, p, cx)),
                                ),
                        )
                    }),
            )
            .child(crate::splitter::handle(
                "hab-dash-h0",
                accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        0,
                        0,
                        dashboard_w,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .p_3()
                    .gap_2()
                    .border_l_1()
                    .border_color(p.border)
                    .child(self.render_detail(p, cx)),
            )
    }

    fn render_habit_row(
        &self,
        habit: &Habit,
        week: &[CivilDate],
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.selected == Some(habit.id);
        let stats = self.stats.get(&habit.id).copied().unwrap_or_default();
        let id = habit.id;
        let drag_name = habit.name.clone();
        let can_reorder = !habit.is_archived;
        h_flex()
            .id(SharedString::from(format!("hab-row-{id}")))
            .gap_2()
            .items_center()
            .min_h(px(64.))
            .px_2()
            .py_1()
            .border_b_1()
            .border_color(p.border)
            .when(selected, |el| el.bg(p.selection))
            .when(!selected, |el| el.hover(|style| style.bg(p.hover)))
            .cursor_pointer()
            .tooltip(crate::tooltip::hover(habit.name.clone()))
            .on_click(cx.listener(move |this, _, _, cx| this.select_habit(id, cx)))
            .when(can_reorder, |el| {
                el.on_drag(
                    HabitDrag {
                        id,
                        name: drag_name.clone(),
                    },
                    |drag, _, _, cx| cx.new(|_| drag.clone()),
                )
                .on_drop(cx.listener(move |this, drag: &HabitDrag, _, cx| {
                    this.drop_habit(drag.id, id, cx);
                }))
            })
            .when(selected, |el| {
                el.child(div().w(px(3.)).h(px(40.)).rounded_sm().bg(p.accent))
            })
            .child(chrome::habit_badge(
                habit.id,
                &habit.emoji,
                &habit.icon_lucide,
                40.,
                p.text,
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(div().text_sm().child(habit.name.clone()))
                    .child(div().text_xs().text_color(p.text_secondary).child(format!(
                        "⚡ {} Days   🔥 {} Days",
                        stats.total_checkins, stats.streak
                    ))),
            )
            .children(week.iter().copied().map(|day| {
                let value = self
                    .week_values
                    .get(&habit.id)
                    .and_then(|map| map.get(&day.format()))
                    .copied();
                let muted = day.format() > CivilDate::today().format();
                div()
                    .id(SharedString::from(format!(
                        "hab-week-{id}-{}",
                        day.format()
                    )))
                    .w(px(WEEK_DAY_HIT))
                    .h(px(32.))
                    .flex_none()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.toggle_day(id, day, cx);
                        }),
                    )
                    .on_mouse_down(
                        MouseButton::Middle,
                        cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.set_day_value(id, day, Some(0), cx);
                        }),
                    )
                    .context_menu({
                        let view = cx.entity();
                        move |menu, _, cx| day_checkin_menu(menu, view.clone(), id, day, cx)
                    })
                    .child(chrome::day_circle(value, WEEK_DAY_CIRCLE, muted, self.dark))
            }))
    }

    fn render_detail(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(habit) = self.selected_habit() else {
            return v_flex()
                .gap_2()
                .child(div().text_lg().child("No habits yet"))
                .child(
                    div()
                        .text_sm()
                        .text_color(p.text_secondary)
                        .child("Add a habit to start tracking."),
                )
                .into_any_element();
        };
        let stats = self.stats.get(&habit.id).copied().unwrap_or_default();
        let month_done = self
            .month_values
            .values()
            .filter(|value| **value > 0)
            .count();
        let today = CivilDate::today();
        let elapsed = if today.year == self.view_year && today.month == self.view_month {
            today.day
        } else {
            days_in_month(self.view_year, self.view_month)
        };
        let rate = if elapsed == 0 {
            0
        } else {
            (month_done * 100) / elapsed as usize
        };
        let sport_name = self.sport_habit_name();
        let show_assign_sport = !habit.name.trim().is_empty()
            && !habit.name.trim().eq_ignore_ascii_case(sport_name.trim());
        let hover = p.hover;
        let month_short = chrome::MONTHS_SHORT[(self.view_month as usize).saturating_sub(1)];
        v_flex()
            .w_full()
            .gap_3()
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(chrome::habit_badge(
                        habit.id,
                        &habit.emoji,
                        &habit.icon_lucide,
                        44.,
                        p.text,
                    ))
                    .child(div().flex_1().text_lg().child(habit.name.clone()))
                    .child({
                        let view = cx.entity();
                        Popover::new("hab-detail-more")
                            .open(self.detail_menu_open)
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                this.detail_menu_open = *open;
                                cx.notify();
                            }))
                            .trigger(
                                Button::new("hab-detail-more-btn")
                                    .ghost()
                                    .icon(LucideIcon::Ellipsis)
                                    .tooltip("Habit actions"),
                            )
                            .content({
                                let archived_ids: Vec<i64> =
                                    self.archived.iter().map(|habit| habit.id).collect();
                                let archived = self
                                    .selected_habit()
                                    .is_some_and(|habit| habit.is_archived);
                                let show_archived = self.show_archived;
                                move |_, _, _| {
                                    habit_detail_menu(
                                        view.clone(),
                                        show_assign_sport,
                                        archived,
                                        show_archived,
                                        &archived_ids,
                                    )
                                }
                            })
                    }),
            )
            .child(
                v_flex()
                    .gap_2()
                    .child(h_flex().gap_2().children([
                        chrome::stat_card(
                            "✓",
                            "Monthly check-ins",
                            &format!("{month_done} Days"),
                            "Days with a completed check-in (value > 0) in the visible calendar month.",
                            rgb(0x2E7D32).into(),
                            p.tile_bg,
                            p.border,
                            p.text,
                            p.text_secondary,
                        )
                        .into_any_element(),
                        chrome::stat_card(
                            "⚡",
                            "Total check-ins",
                            &format!("{} Days", stats.total_checkins),
                            "All-time completed check-in days for this habit.",
                            p.accent,
                            p.tile_bg,
                            p.border,
                            p.text,
                            p.text_secondary,
                        )
                        .into_any_element(),
                    ]))
                    .child(h_flex().gap_2().children([
                        chrome::stat_card(
                            "%",
                            "Monthly check-in rate",
                            &format!("{rate}%"),
                            "Completed check-ins ÷ days elapsed in the visible month (through today when the month is current). Empty and Not done days lower the rate.",
                            rgb(0xC4_9A_2A).into(),
                            p.tile_bg,
                            p.border,
                            p.text,
                            p.text_secondary,
                        )
                        .into_any_element(),
                        chrome::stat_card(
                            "🔥",
                            "Streak",
                            &format!("{} Days", stats.streak),
                            "Consecutive completed days ending today or yesterday.",
                            rgb(0xC6_28_28).into(),
                            p.tile_bg,
                            p.border,
                            p.text,
                            p.text_secondary,
                        )
                        .into_any_element(),
                    ])),
            )
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .child(
                        Button::new("hab-prev-month")
                            .ghost()
                            .icon(LucideIcon::ChevronLeft)
                            .tooltip("Previous month")
                            .on_click(cx.listener(|this, _, _, cx| {
                                let shifted = CivilDate::new(this.view_year, this.view_month, 1)
                                    .add_months(-1);
                                this.view_year = shifted.year;
                                this.view_month = shifted.month;
                                this.refresh_data();
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .id("hab-cal-title")
                            .flex_1()
                            .text_sm()
                            .flex()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(crate::tooltip::hover(
                                "Double-click for the current month. Right-click to fill empty days.",
                            ))
                            .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                                if event.click_count() >= 2 {
                                    let today = CivilDate::today();
                                    this.view_year = today.year;
                                    this.view_month = today.month;
                                    this.refresh_data();
                                    cx.notify();
                                }
                            }))
                            .context_menu({
                                let view = cx.entity();
                                move |menu, _, cx| {
                                    crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                                    menu.item(crate::app_menu::view_item(
                                        "Show current month and year",
                                        LucideIcon::Calendar,
                                        view.clone(),
                                        |this, _, cx| {
                                            let today = CivilDate::today();
                                            this.view_year = today.year;
                                            this.view_month = today.month;
                                            this.refresh_data();
                                            cx.notify();
                                        },
                                    ))
                                    .item(crate::app_menu::view_item(
                                        "Fill No record days with Not done",
                                        LucideIcon::CircleCheck,
                                        view.clone(),
                                        |this, _, cx| this.fill_month_not_done(cx),
                                    ))
                                }
                            })
                            .child(format!("{month_short} {}", self.view_year)),
                    )
                    .child(
                        Button::new("hab-next-month")
                            .ghost()
                            .icon(LucideIcon::ChevronRight)
                            .tooltip("Next month")
                            .on_click(cx.listener(|this, _, _, cx| {
                                let shifted = CivilDate::new(this.view_year, this.view_month, 1)
                                    .add_months(1);
                                this.view_year = shifted.year;
                                this.view_month = shifted.month;
                                this.refresh_data();
                                cx.notify();
                            })),
                    ),
            )
            .child(self.render_month_grid(habit.id, p, cx))
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .child(format!("Habit Log on {month_short}.")),
                    )
                    .child(
                        Button::new("hab-all-comments")
                            .ghost()
                            .icon(LucideIcon::MessageSquare)
                            .label("All comments…")
                            .tooltip("Show every comment for this habit")
                            .on_click(cx.listener(|this, _, _, cx| this.show_all_comments(cx))),
                    ),
            )
            .child(if self.month_comments.is_empty() {
                div()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child("No comments this month yet.")
                    .into_any_element()
            } else {
                div()
                    .relative()
                    .max_h(px(160.))
                    .overflow_hidden()
                    .child(
                        v_flex()
                    .id("hab-comments")
                    .max_h(px(160.))
                    .pr(px(12.))
                    .overflow_y_scroll()
                    .track_scroll(&self.comments_scroll)
                    .gap_1()
                    .children(self.month_comments.iter().map(|item| {
                        let date = item.date.clone();
                        div()
                            .id(SharedString::from(format!("hab-cmt-{date}")))
                            .text_sm()
                            .rounded(px(4.))
                            .px_1()
                            .cursor_pointer()
                            .hover(|el| el.bg(hover))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.edit_comment(date.clone(), cx);
                            }))
                            .child(format!("{} — {}", item.date, preview(&item.text)))
                    })),
                    )
                    .child(crate::scroll_pane::bar(
                        "hab-comments-bar",
                        &self.comments_scroll,
                    ))
                    .into_any_element()
            })
            .into_any_element()
    }

    fn render_all_comments_overlay(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let Some(items) = self.all_comments.as_ref() else {
            return div().into_any_element();
        };
        let habit_name = self
            .selected_habit()
            .map(|habit| habit.name.clone())
            .unwrap_or_else(|| "Habit".into());
        let rows: Vec<AnyElement> = items
            .iter()
            .enumerate()
            .map(|(index, (date, text))| {
                let date_label = date.clone();
                let date_click = date.clone();
                h_flex()
                    .id(("hab-all-cmt", index))
                    .w_full()
                    .px_2()
                    .py_1()
                    .gap_2()
                    .rounded(px(4.))
                    .cursor_pointer()
                    .hover(|el| el.bg(p.hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.all_comments = None;
                        this.edit_comment(date_click.clone(), cx);
                    }))
                    .child(
                        div()
                            .w(px(110.))
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child(date_label),
                    )
                    .child(div().flex_1().text_sm().child(preview(text)))
                    .into_any_element()
            })
            .collect();
        div()
            .id("hab-all-cmt-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(hsla(0., 0., 0., 0.35))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.all_comments = None;
                cx.notify();
            }))
            .child(
                v_flex()
                    .id("hab-all-cmt-dialog")
                    .w(px(640.))
                    .h(px(420.))
                    .bg(crate::caption_chrome::popup_fill(self.dark))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(p.border)
                    .cursor_default()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        h_flex()
                            .w_full()
                            .px_3()
                            .py_2()
                            .items_center()
                            .justify_between()
                            .border_b_1()
                            .border_color(p.border)
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(format!("Comments · {habit_name}")),
                            )
                            .child(
                                Button::new("hab-all-cmt-close")
                                    .ghost()
                                    .icon(LucideIcon::X)
                                    .label("Close")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.all_comments = None;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(crate::scroll_pane::vertical(
                        "hab-all-cmt-list",
                        &self.all_comments_scroll,
                        v_flex().w_full().gap_1().p_2().children(rows),
                    )),
            )
            .into_any_element()
    }

    fn render_month_grid(
        &self,
        habit_id: i64,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let first = CivilDate::new(self.view_year, self.view_month, 1);
        let pad = weekday_mon0(first);
        let days = days_in_month(self.view_year, self.view_month);
        let mut cells: Vec<Option<u32>> = vec![None; pad as usize];
        cells.extend((1..=days).map(Some));
        while cells.len() % 7 != 0 {
            cells.push(None);
        }
        let today = CivilDate::today();
        v_flex()
            .gap_1()
            .w_full()
            .child(chrome::weekday_letters(p.text_secondary))
            .children(cells.chunks(7).enumerate().map(|(row, chunk)| {
                h_flex()
                    .w_full()
                    .children(chunk.iter().enumerate().map(|(col, day)| match day {
                        None => div().flex_1().h(px(52.)).into_any_element(),
                        Some(day) => {
                            let date = CivilDate::new(self.view_year, self.view_month, *day);
                            let value = self.month_values.get(&date.format()).copied();
                            let future = date.format() > today.format();
                            let is_today = date.format() == today.format();
                            let has_comment = self
                                .month_comments
                                .iter()
                                .any(|item| item.date == date.format());
                            // Only the area around the circle reacts to clicks: the
                            // column is wide, and a stray click would change the day.
                            let cell = v_flex()
                                .id(SharedString::from(format!("hab-cal-{row}-{col}")))
                                .w(px(56.))
                                .h(px(52.))
                                .items_center()
                                .gap_1()
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                                    if event.modifiers().shift {
                                        this.edit_comment(date.format(), cx);
                                    } else {
                                        this.toggle_day(habit_id, date, cx);
                                    }
                                }))
                                .on_mouse_down(
                                    MouseButton::Middle,
                                    cx.listener(move |this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.set_day_value(habit_id, date, Some(0), cx);
                                    }),
                                )
                                .context_menu({
                                    let view = cx.entity();
                                    move |menu, _, cx| {
                                        day_checkin_menu(menu, view.clone(), habit_id, date, cx)
                                    }
                                })
                                .child(chrome::day_circle(value, 26., future, self.dark))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(if is_today {
                                            p.accent
                                        } else if future {
                                            p.text_secondary
                                        } else {
                                            p.text
                                        })
                                        .child(if has_comment {
                                            format!("{day}·")
                                        } else {
                                            day.to_string()
                                        }),
                                );
                            div()
                                .flex_1()
                                .flex()
                                .justify_center()
                                .child(cell)
                                .into_any_element()
                        }
                    }))
            }))
    }

    fn render_habits_page(
        &self,
        window: &mut Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        use gpui_kit::component::checkbox::Checkbox;
        let habits: Vec<&Habit> = self
            .habits
            .iter()
            .chain(self.archived.iter().filter(|_| self.show_archived))
            .collect();
        let allowed: std::collections::HashSet<i64> = habits.iter().map(|habit| habit.id).collect();
        // Rows come newest first, so equal dates are adjacent.
        let mut date_list: Vec<String> = Vec::new();
        for row in &self.process_rows {
            if allowed.contains(&row.habit_id) && date_list.last() != Some(&row.date) {
                date_list.push(row.date.clone());
            }
        }
        if let Some(mut cursor) = date_list.first().and_then(|last| parse_civil(last)) {
            let today = CivilDate::today().format();
            let mut newer = Vec::new();
            while cursor.format() < today {
                cursor = cursor.add_days(1);
                newer.push(cursor.format());
            }
            newer.reverse();
            newer.append(&mut date_list);
            date_list = newer;
        }
        h_flex()
            .id("hab-process-panes")
            .size_full()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.end_split(window, cx);
                }),
            )
            .child(
                v_flex()
                    .w(px(self.habits_w))
                    .flex_shrink_0()
                    .h_full()
                    .min_h_0()
                    .p_2()
                    .gap_2()
                    .child(
                        v_flex()
                            .gap_1()
                            .p_2()
                            .rounded_md()
                            .border_1()
                            .border_color(p.border)
                            .child(div().text_sm().child("Commands"))
                            .child(
                                h_flex()
                                    .gap_1()
                                    .child(
                                        Button::new("hab-del-proc")
                                            .icon(LucideIcon::Trash)
                                            .label("Delete selected")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.delete_selected_process(cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("hab-refresh-table")
                                            .icon(LucideIcon::RefreshCw)
                                            .label("Refresh Table")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.refresh_data();
                                                cx.notify();
                                            })),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_1()
                                    .child(
                                        Button::new("hab-show-all")
                                            .icon(LucideIcon::List)
                                            .label(if self.show_all_records {
                                                "Show Last 1000"
                                            } else {
                                                "Show All Records"
                                            })
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.show_all_records = !this.show_all_records;
                                                this.refresh_data();
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Button::new("hab-export")
                                            .icon(LucideIcon::Download)
                                            .label("Export Table")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.export_process_table(cx);
                                            })),
                                    ),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap_1()
                            .p_2()
                            .rounded_md()
                            .border_1()
                            .border_color(p.border)
                            .child(div().text_sm().child("Add New Habit"))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(div().w(px(56.)).text_sm().child("Name:"))
                                    .child(div().flex_1().child(crate::field_chrome::wrap(
                                        &self.name_input,
                                        window,
                                        cx,
                                        Input::new(&self.name_input),
                                    ))),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(div().w(px(56.)).text_sm().child("Emoji:"))
                                    .child(div().w(px(72.)).child(crate::field_chrome::wrap(
                                        &self.emoji_input,
                                        window,
                                        cx,
                                        Input::new(&self.emoji_input),
                                    )))
                                    .child({
                                        let view = cx.entity();
                                        let hover = p.hover;
                                        let current = self.edit_lucide.clone();
                                        Popover::new("hab-lucide-picker")
                                            .open(self.lucide_picker_open)
                                            .on_open_change(cx.listener(
                                                |this, open: &bool, _, cx| {
                                                    this.lucide_picker_open = *open;
                                                    cx.notify();
                                                },
                                            ))
                                            .trigger(
                                                Button::new("hab-choose-lucide")
                                                    .icon(LucideIcon::Image)
                                                    .label(if current.trim().is_empty() {
                                                        "Lucide".to_string()
                                                    } else {
                                                        current.clone()
                                                    })
                                                    .tooltip("Choose Lucide icon"),
                                            )
                                            .content(move |_, _, _| {
                                                habit_lucide_grid(view.clone(), hover)
                                            })
                                    })
                                    .child({
                                        let view = cx.entity();
                                        let hover = p.hover;
                                        Popover::new("hab-emoji-picker")
                                            .open(self.emoji_picker_open)
                                            .on_open_change(cx.listener(
                                                |this, open: &bool, _, cx| {
                                                    this.emoji_picker_open = *open;
                                                    cx.notify();
                                                },
                                            ))
                                            .trigger(
                                                Button::new("hab-choose-emoji")
                                                    .icon(LucideIcon::Sticker)
                                                    .label("Choose…")
                                                    .tooltip("Choose emoji"),
                                            )
                                            .content(move |_, _, _| {
                                                habit_emoji_grid(view.clone(), hover)
                                            })
                                    })
                                    .child(
                                        Button::new("hab-suggest-emoji")
                                            .icon(LucideIcon::Sparkles)
                                            .label("AI")
                                            .tooltip("Suggest emoji with AI")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.suggest_emoji_with_ai(cx);
                                            })),
                                    ),
                            )
                            .child(
                                Checkbox::new("hab-add-bool")
                                    .label("Boolean (0 or 1 only)")
                                    .checked(self.add_is_bool)
                                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                        this.add_is_bool = *checked;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                h_flex()
                                    .justify_end()
                                    .gap_1()
                                    .child(
                                        Button::new("hab-save")
                                            .ghost()
                                            .icon(LucideIcon::Save)
                                            .label("Save")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.save_selected(cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("hab-add")
                                            .primary()
                                            .icon(LucideIcon::Plus)
                                            .label("Add habit")
                                            .on_click(
                                                cx.listener(|this, _, _, cx| this.add_habit(cx)),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        h_flex()
                            .px_2()
                            .py_1()
                            .gap_2()
                            .border_b_1()
                            .border_color(p.border)
                            .child(
                                div()
                                    .w(px(28.))
                                    .text_xs()
                                    .text_color(p.text_secondary)
                                    .child("ID"),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .text_xs()
                                    .text_color(p.text_secondary)
                                    .child("Habit"),
                            )
                            .child(
                                div()
                                    .w(px(44.))
                                    .text_xs()
                                    .text_color(p.text_secondary)
                                    .child("Emoji"),
                            )
                            .child(
                                div()
                                    .w(px(72.))
                                    .text_xs()
                                    .text_color(p.text_secondary)
                                    .child("Is Boolean"),
                            )
                            .child(
                                div()
                                    .w(px(78.))
                                    .text_xs()
                                    .text_color(p.text_secondary)
                                    .child("Is Archived"),
                            ),
                    )
                    .child(crate::scroll_pane::vertical(
                        "hab-table",
                        &self.table_scroll,
                        v_flex().w_full().children(habits.iter().map(|habit| {
                            let id = habit.id;
                            let selected = self.selected == Some(id);
                            h_flex()
                                .id(SharedString::from(format!("hab-tbl-{id}")))
                                .px_2()
                                .py_1()
                                .gap_2()
                                .items_center()
                                .when(selected, |el| el.bg(p.selection))
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.select_habit(id, cx);
                                    let fields = this.selected_habit().map(|habit| {
                                        (
                                            habit.name.clone(),
                                            habit.emoji.clone(),
                                            habit.is_bool,
                                            habit.icon_lucide.clone(),
                                        )
                                    });
                                    if let Some((name, emoji, is_bool, icon)) = fields {
                                        this.name_input.update(cx, |input, cx| {
                                            input.set_value(name, window, cx);
                                        });
                                        this.emoji_input.update(cx, |input, cx| {
                                            input.set_value(emoji, window, cx);
                                        });
                                        this.add_is_bool = is_bool;
                                        this.edit_lucide = icon;
                                    }
                                }))
                                .child(
                                    div()
                                        .w(px(28.))
                                        .text_xs()
                                        .text_color(p.text_secondary)
                                        .child(id.to_string()),
                                )
                                .child(chrome::habit_badge(
                                    habit.id,
                                    &habit.emoji,
                                    &habit.icon_lucide,
                                    22.,
                                    p.text,
                                ))
                                .child(div().flex_1().text_sm().child(habit.name.clone()))
                                .child(
                                    div()
                                        .w(px(44.))
                                        .text_xs()
                                        .text_color(p.text_secondary)
                                        .child(if habit.emoji.trim().is_empty() {
                                            "—".to_string()
                                        } else {
                                            habit.emoji.clone()
                                        }),
                                )
                                .child(
                                    div()
                                        .w(px(72.))
                                        .text_xs()
                                        .text_color(p.text_secondary)
                                        .child(if habit.is_bool { "Yes" } else { "No" }),
                                )
                                .child(
                                    div()
                                        .w(px(78.))
                                        .text_xs()
                                        .text_color(p.text_secondary)
                                        .child(if habit.is_archived { "Yes" } else { "No" }),
                                )
                        })),
                    )),
            )
            .child(crate::splitter::handle(
                "hab-process-h0",
                p.accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        1,
                        0,
                        this.habits_w,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .min_h_0()
                    .child(crate::scroll_pane::vertical(
                        "hab-process",
                        &self.process_scroll,
                        v_flex()
                            .child(
                                h_flex()
                                    .child(div().w(px(108.)).px_2().text_xs().child("Date"))
                                    .children(habits.iter().map(|habit| {
                                        v_flex()
                                            .w(px(86.))
                                            .items_center()
                                            .gap_1()
                                            .child(chrome::habit_badge(
                                                habit.id,
                                                &habit.emoji,
                                                &habit.icon_lucide,
                                                22.,
                                                p.text,
                                            ))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .overflow_hidden()
                                                    .child(habit.name.clone()),
                                            )
                                    })),
                            )
                            .child(crate::scroll_pane::rows(
                                &self.process_scroll,
                                window,
                                32.,
                                date_list.len(),
                                |index| {
                                    let date = &date_list[index];
                                    let start =
                                        self.process_rows.partition_point(|row| row.date > *date);
                                    let day_values: HashMap<i64, i64> = self.process_rows[start..]
                                        .iter()
                                        .take_while(|row| row.date == *date)
                                        .map(|row| (row.habit_id, row.value))
                                        .collect();
                                    let band = if index % 2 == 0 {
                                        p.hover
                                    } else {
                                        transparent_black()
                                    };
                                    h_flex()
                                        .id(SharedString::from(format!("hab-date-{date}")))
                                        .bg(band)
                                        .items_center()
                                        .child(
                                            div().w(px(108.)).px_2().text_xs().child(date.clone()),
                                        )
                                        .children(habits.iter().map(|habit| {
                                            let habit_id = habit.id;
                                            let date_key = date.clone();
                                            let value = day_values.get(&habit.id).copied();
                                            let selected = self.selected_process.as_ref()
                                                == Some(&(date.clone(), habit.id));
                                            let parsed = parse_civil(date);
                                            div()
                                                .id(SharedString::from(format!(
                                                    "hab-cell-{date}-{habit_id}"
                                                )))
                                                .w(px(86.))
                                                .h(px(32.))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .when(selected, |el| el.bg(p.selection))
                                                .cursor_pointer()
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.selected_process =
                                                        Some((date_key.clone(), habit_id));
                                                    if let Some(day) = parsed {
                                                        this.toggle_day(habit_id, day, cx);
                                                    } else {
                                                        cx.notify();
                                                    }
                                                }))
                                                .on_mouse_down(
                                                    MouseButton::Middle,
                                                    cx.listener({
                                                        let date_key = date.clone();
                                                        move |this, _, _, cx| {
                                                            cx.stop_propagation();
                                                            this.selected_process =
                                                                Some((date_key.clone(), habit_id));
                                                            if let Some(day) = parsed {
                                                                this.set_day_value(
                                                                    habit_id,
                                                                    day,
                                                                    Some(0),
                                                                    cx,
                                                                );
                                                            }
                                                        }
                                                    }),
                                                )
                                                .context_menu({
                                                    let view = cx.entity();
                                                    let date = date.clone();
                                                    move |menu, _, cx| {
                                                        if let Some(day) = parse_civil(&date) {
                                                            day_checkin_menu(
                                                                menu,
                                                                view.clone(),
                                                                habit_id,
                                                                day,
                                                                cx,
                                                            )
                                                        } else {
                                                            menu
                                                        }
                                                    }
                                                })
                                                .child(chrome::day_circle(
                                                    value, 20., false, self.dark,
                                                ))
                                        }))
                                },
                            )),
                    )),
            )
    }

    fn render_charts(
        &self,
        window: &mut Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let charts_w = self.charts_w;
        let accent = p.accent;
        let query = self.chart_search.read(cx).value().to_lowercase();
        let habits: Vec<&Habit> = self
            .habits
            .iter()
            .chain(self.archived.iter().filter(|_| self.show_archived))
            .filter(|habit| query.is_empty() || habit.name.to_lowercase().contains(query.as_str()))
            .collect();
        let mut radios = v_flex().w_full().gap_1();
        for (mode, label) in ChartMode::habit_modes() {
            let checked = self.chart_mode == *mode;
            let next = *mode;
            radios = radios.child(
                Radio::new(SharedString::from(format!("hab-chart-{label}")))
                    .label(*label)
                    .checked(checked)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.chart_mode = next;
                        cx.notify();
                    })),
            );
        }
        let (start, end) = period_bounds(self.chart_period, self.chart_years.iter().copied().min());
        let habit = self.selected_habit();
        let is_bool = habit.map(|item| item.is_bool).unwrap_or(true);
        let title = habit
            .map(|item| item.name.clone())
            .unwrap_or_else(|| "Please select a habit".into());
        h_flex()
            .id("hab-charts-panes")
            .size_full()
            .p_3()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.end_split(window, cx);
                }),
            )
            .child(
                v_flex()
                    .w(px(charts_w))
                    .flex_shrink_0()
                    .h_full()
                    .min_h_0()
                    .gap_2()
                    .child(chart_group("Chart", p, radios))
                    .child(div().text_sm().child("Habit"))
                    .child(crate::field_chrome::wrap(
                        &self.chart_search,
                        window,
                        cx,
                        Input::new(&self.chart_search),
                    ))
                    .child(crate::scroll_pane::vertical(
                        "hab-chart-habits",
                        &self.chart_habits_scroll,
                        v_flex().children(habits.into_iter().map(|habit| {
                            let id = habit.id;
                            let selected = self.selected == Some(id);
                            h_flex()
                                .id(SharedString::from(format!("hab-chart-h-{id}")))
                                .gap_2()
                                .items_center()
                                .px_2()
                                .py_1()
                                .when(selected, |el| el.bg(p.selection))
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.select_habit(id, cx);
                                }))
                                .child(chrome::habit_badge(
                                    habit.id,
                                    &habit.emoji,
                                    &habit.icon_lucide,
                                    22.,
                                    p.text,
                                ))
                                .child(div().text_sm().child(habit.name.clone()))
                        })),
                    )),
            )
            .child(crate::splitter::handle(
                "hab-charts-h0",
                accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        2,
                        0,
                        this.charts_w,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap_2()
                    .child(self.chart_toolbar(self.chart_period, false, p, cx))
                    .child(self.habit_metrics(is_bool, start, end, p))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(
                        div()
                            .id("hab-heat-x")
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .overflow_hidden()
                            .child(
                                div()
                                    .id("hab-heat-x-scroll")
                                    .size_full()
                                    .pb(px(12.))
                                    .overflow_x_scroll()
                                    .track_scroll(&self.heat_x_scroll)
                                    .child(crate::scroll_pane::vertical(
                                        "hab-heat",
                                        &self.heat_scroll,
                                        self.habit_chart_body(is_bool, start, end, p),
                                    )),
                            )
                            .child(crate::scroll_pane::bar_both(
                                "hab-heat-x-bar",
                                &self.heat_x_scroll,
                            )),
                    ),
            )
    }

    fn render_ticktick(
        &self,
        window: &mut Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let _ = window;
        if !self.ticktick.error.is_empty() {
            return v_flex()
                .p_3()
                .child(div().text_sm().child(self.ticktick.error.clone()))
                .into_any_element();
        }
        let mut radios = v_flex().w_full().gap_1();
        for (mode, label) in ChartMode::ticktick_modes() {
            let checked = self.ticktick_mode == *mode;
            let next = *mode;
            radios = radios.child(
                Radio::new(SharedString::from(format!("hab-tt-{label}")))
                    .label(*label)
                    .checked(checked)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.ticktick_mode = next;
                        cx.notify();
                    })),
            );
        }
        let counts = self.ticktick_day_counts();
        let (start, end) = period_bounds(
            self.ticktick_period,
            ticktick_years(&self.ticktick).into_iter().min(),
        );
        let selected_day = self
            .ticktick_day
            .clone()
            .unwrap_or_else(|| CivilDate::today().format());
        let day_tasks: Vec<_> = self
            .ticktick
            .tasks
            .iter()
            .filter(|task| {
                task.date == selected_day
                    && self
                        .ticktick_project
                        .as_ref()
                        .is_none_or(|project| task.project == *project)
            })
            .collect();
        let ticktick_w = self.ticktick_w;
        h_flex()
            .id("hab-tt-panes")
            .size_full()
            .p_3()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.end_split(window, cx);
                }),
            )
            .child(
                v_flex()
                    .w(px(ticktick_w))
                    .flex_shrink_0()
                    .h_full()
                    .min_h_0()
                    .gap_2()
                    .child(chart_group("Chart", p, radios))
                    .child(div().text_sm().text_color(p.text_secondary).child("List"))
                    .child(crate::scroll_pane::vertical(
                        "hab-tt-lists",
                        &self.ticktick_scroll,
                        v_flex()
                            .w_full()
                            .child(
                                div()
                                    .id("hab-tt-all")
                                    .px_2()
                                    .py_1()
                                    .when(self.ticktick_project.is_none(), |el| el.bg(p.selection))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.ticktick_project = None;
                                        cx.notify();
                                    }))
                                    .child("All lists"),
                            )
                            .children(self.ticktick.by_project.iter().map(|(name, count)| {
                                let project = name.clone();
                                let selected = self.ticktick_project.as_ref() == Some(name);
                                h_flex()
                                    .id(SharedString::from(format!("hab-tt-p-{name}")))
                                    .justify_between()
                                    .px_2()
                                    .py_1()
                                    .when(selected, |el| el.bg(p.selection))
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.ticktick_project = Some(project.clone());
                                        cx.notify();
                                    }))
                                    .child(div().text_sm().child(name.clone()))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(p.text_secondary)
                                            .child(count.to_string()),
                                    )
                            })),
                    ))
                    .child(
                        Button::new("hab-tt-db")
                            .ghost()
                            .label("Database")
                            .tooltip(ticktick_db_path().display().to_string())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.refresh_data();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("hab-tt-backup")
                            .icon(LucideIcon::Download)
                            .label("Backup TickTick")
                            .tooltip("Save a copy of the TickTick database")
                            .on_click(cx.listener(|this, _, _, cx| {
                                match write_ticktick_backup(&this.project_root) {
                                    Ok(folder) => {
                                        this.status = format!("Saved to {}", folder.display());
                                    }
                                    Err(err) => this.status = format!("❌ {err}"),
                                }
                                cx.notify();
                            })),
                    ),
            )
            .child(crate::splitter::handle(
                "hab-tt-h0",
                p.accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        3,
                        0,
                        this.ticktick_w,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap_2()
                    .child(self.chart_toolbar(self.ticktick_period, true, p, cx))
                    .child(self.ticktick_metrics(&counts, start, end, p))
                    .when(self.ticktick_mode == ChartMode::Heatmap, |el| {
                        el.child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("Completed tasks"),
                        )
                    })
                    .child(
                        div()
                            .id("hab-tt-heat-x")
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .overflow_hidden()
                            .child(
                                div()
                                    .id("hab-tt-heat-x-scroll")
                                    .size_full()
                                    .pb(px(12.))
                                    .overflow_x_scroll()
                                    .track_scroll(&self.heat_x_scroll)
                                    .child(crate::scroll_pane::vertical(
                                        "hab-tt-heat",
                                        &self.heat_scroll,
                                        self.ticktick_chart_body(&counts, start, end, p, cx),
                                    )),
                            )
                            .child(crate::scroll_pane::bar_both(
                                "hab-tt-heat-x-bar",
                                &self.heat_x_scroll,
                            )),
                    ),
            )
            .child(
                v_flex()
                    .w(px(280.))
                    .flex_shrink_0()
                    .h_full()
                    .min_h_0()
                    .pl_2()
                    .gap_1()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(selected_day_title(&selected_day)),
                    )
                    .child(div().text_xs().text_color(p.text_secondary).child(format!(
                        "{} completed task{}",
                        day_tasks.len(),
                        if day_tasks.len() == 1 { "" } else { "s" }
                    )))
                    .child(crate::scroll_pane::vertical(
                        "hab-tt-day",
                        &self.ticktick_day_scroll,
                        v_flex()
                            .w_full()
                            .gap_1()
                            .children(day_tasks.into_iter().map(|task| {
                                v_flex()
                                    .px_1()
                                    .py_1()
                                    .child(div().text_sm().child(task.title.clone()))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(p.text_secondary)
                                            .child(task.project.clone()),
                                    )
                            })),
                    )),
            )
            .into_any_element()
    }

    fn chart_toolbar(
        &self,
        period: ChartPeriod,
        ticktick: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let years = if ticktick {
            ticktick_years(&self.ticktick)
        } else {
            self.chart_years.clone()
        };
        h_flex()
            .gap_1()
            .items_center()
            .flex_wrap()
            .child(
                Button::new(if ticktick {
                    "hab-tt-prev"
                } else {
                    "hab-chart-prev"
                })
                .icon(LucideIcon::ChevronLeft)
                .tooltip("Previous year")
                .on_click(cx.listener(move |this, _, _, cx| {
                    if ticktick {
                        this.ticktick_period = shift_period(this.ticktick_period, -1);
                    } else {
                        this.chart_period = shift_period(this.chart_period, -1);
                    }
                    cx.notify();
                })),
            )
            .child(period_chip(
                LAST_365_DAYS,
                period == ChartPeriod::Last365,
                p,
                cx,
                ticktick,
                ChartPeriod::Last365,
            ))
            .child(period_chip(
                ALL_YEARS,
                period == ChartPeriod::All,
                p,
                cx,
                ticktick,
                ChartPeriod::All,
            ))
            .children(years.into_iter().map(|year| {
                period_chip(
                    &year.to_string(),
                    period == ChartPeriod::Year(year),
                    p,
                    cx,
                    ticktick,
                    ChartPeriod::Year(year),
                )
            }))
            .child(div().flex_1())
            .child(
                Button::new(if ticktick {
                    "hab-tt-next"
                } else {
                    "hab-chart-next"
                })
                .icon(LucideIcon::ChevronRight)
                .tooltip("Next year")
                .on_click(cx.listener(move |this, _, _, cx| {
                    if ticktick {
                        this.ticktick_period = shift_period(this.ticktick_period, 1);
                    } else {
                        this.chart_period = shift_period(this.chart_period, 1);
                    }
                    cx.notify();
                })),
            )
            .child(
                Button::new(if ticktick {
                    "hab-tt-refresh"
                } else {
                    "hab-chart-refresh"
                })
                .icon(LucideIcon::RefreshCw)
                .label("Refresh")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.refresh_data();
                    cx.notify();
                })),
            )
    }

    fn habit_metrics(
        &self,
        is_bool: bool,
        start: CivilDate,
        end: CivilDate,
        p: &Palette,
    ) -> impl IntoElement {
        let today = CivilDate::today();
        let last = if end.format() < today.format() {
            end
        } else {
            today
        };
        let mut completed = 0usize;
        let mut counted = 0usize;
        let mut total = 0i64;
        let mut done_days = HashSet::new();
        let mut cursor = start;
        while cursor.format() <= last.format() {
            if let Some(value) = self.year_values.get(&cursor.format()).copied() {
                total += value;
                if is_bool {
                    counted += 1;
                    if value > 0 {
                        completed += 1;
                        done_days.insert(cursor.format());
                    }
                } else if value > 0 {
                    completed += 1;
                    done_days.insert(cursor.format());
                }
            }
            cursor = cursor.add_days(1);
        }
        let (current, longest) = streak_pair(&done_days, start, last);
        let mut row = h_flex().gap_4();
        if is_bool {
            let percent = if counted == 0 {
                "none".to_string()
            } else {
                format!("{}%", (completed * 100) / counted)
            };
            row = row
                .child(chrome::metric_chip(
                    "Completed",
                    &fmt_count(completed),
                    p.text_secondary,
                    p.text,
                ))
                .child(chrome::metric_chip(
                    "Completion",
                    &percent,
                    p.text_secondary,
                    p.text,
                ));
        } else {
            row = row
                .child(chrome::metric_chip(
                    "Total",
                    &total.to_string(),
                    p.text_secondary,
                    p.text,
                ))
                .child(chrome::metric_chip(
                    "Active days",
                    &fmt_count(completed),
                    p.text_secondary,
                    p.text,
                ));
        }
        row.child(chrome::metric_chip(
            "Current streak",
            &current.to_string(),
            p.text_secondary,
            p.text,
        ))
        .child(chrome::metric_chip(
            "Longest streak",
            &longest.to_string(),
            p.text_secondary,
            p.text,
        ))
    }

    fn habit_chart_body(
        &self,
        is_bool: bool,
        start: CivilDate,
        end: CivilDate,
        p: &Palette,
    ) -> impl IntoElement {
        if self.selected_habit().is_none() {
            return div()
                .text_sm()
                .text_color(p.text_secondary)
                .child("Please select a habit")
                .into_any_element();
        }
        match self.chart_mode {
            ChartMode::Heatmap => {
                let ranges = habit_quantile_ranges(&self.year_values, start, end, is_bool);
                let legend = habit_legend(
                    &self.year_values,
                    start,
                    end,
                    is_bool,
                    &ranges,
                    self.dark,
                    p,
                );
                if self.chart_period == ChartPeriod::All {
                    let years = years_in_range(start, end);
                    v_flex()
                        .gap_3()
                        .child(legend)
                        .children(years.into_iter().map(|year| {
                            v_flex()
                                .gap_1()
                                .child(div().text_xs().child(year.to_string()))
                                .child(self.habit_heatmap(
                                    CivilDate::new(year, 1, 1),
                                    CivilDate::new(year, 12, 31),
                                    is_bool,
                                    &ranges,
                                    p,
                                ))
                        }))
                        .into_any_element()
                } else {
                    v_flex()
                        .size_full()
                        .gap_3()
                        .child(self.habit_heatmap(start, end, is_bool, &ranges, p))
                        .child(legend)
                        .child(timeline_chart(
                            if is_bool {
                                "Completion over time"
                            } else {
                                "Value over time"
                            },
                            &habit_timeline_bars(&self.year_values, start, end, is_bool),
                            if is_bool {
                                "Weekly completion"
                            } else {
                                "Weekly total"
                            },
                            if is_bool {
                                "30-day average"
                            } else {
                                "7-day average"
                            },
                            is_bool,
                            !is_bool,
                            p,
                        ))
                        .into_any_element()
                }
            }
            ChartMode::ByYear => month_bars(
                "Completion by year",
                &habit_year_totals(&self.year_values, is_bool),
                p,
            )
            .into_any_element(),
            ChartMode::ByMonth => month_bars(
                if is_bool {
                    "Completion by month"
                } else {
                    "Value by month"
                },
                &month_totals(&self.year_values, start, end, is_bool),
                p,
            )
            .into_any_element(),
            ChartMode::CompareLast => month_bars(
                "Compare last months",
                &last_month_totals(&self.year_values, 12, is_bool),
                p,
            )
            .into_any_element(),
            ChartMode::CompareSame => month_bars(
                "Compare same months",
                &same_month_totals(&self.year_values, CivilDate::today().month, is_bool),
                p,
            )
            .into_any_element(),
        }
    }

    fn habit_heatmap(
        &self,
        start: CivilDate,
        end: CivilDate,
        is_bool: bool,
        ranges: &[(i32, i32)],
        p: &Palette,
    ) -> impl IntoElement {
        let values = self.year_values.clone();
        let ranges = ranges.to_vec();
        let today = CivilDate::today();
        let activity = values
            .keys()
            .filter_map(|date| parse_civil(date))
            .min_by_key(|day| day.format());
        let done = p.done;
        let zero = heatmap_zero();
        let empty = heatmap_empty(self.dark);
        chrome::contribution_heatmap(
            start,
            end,
            |day| chrome::weekday_sun0(day, weekday_mon0),
            move |day| {
                if day.format() > today.format()
                    || heatmap_day_before_activity(day, activity)
                    || !values.contains_key(&day.format())
                {
                    return (empty, true);
                }
                let value = values.get(&day.format()).copied().unwrap_or(0);
                if value == 0 || (is_bool && value <= 0) {
                    return (zero, false);
                }
                if is_bool {
                    return (done, false);
                }
                if value < 0 {
                    return (hexa(0xC4_9A_2A, 0.85), false);
                }
                let index = bin_index(value as i32, &ranges).unwrap_or(0);
                (accent_bin(index, ranges.len()), false)
            },
            p.text_secondary,
            empty,
        )
    }

    fn ticktick_day_counts(&self) -> BTreeMap<String, usize> {
        let mut counts = BTreeMap::new();
        for task in &self.ticktick.tasks {
            if self
                .ticktick_project
                .as_ref()
                .is_some_and(|project| task.project != *project)
            {
                continue;
            }
            *counts.entry(task.date.clone()).or_default() += 1;
        }
        counts
    }

    fn ticktick_metrics(
        &self,
        counts: &BTreeMap<String, usize>,
        start: CivilDate,
        end: CivilDate,
        p: &Palette,
    ) -> impl IntoElement {
        let today = CivilDate::today();
        let last = if end.format() < today.format() {
            end
        } else {
            today
        };
        let mut completed = 0usize;
        let mut active = 0usize;
        let mut busiest = (0usize, String::new());
        let mut done_days = HashSet::new();
        let mut cursor = start;
        while cursor.format() <= last.format() {
            let count = counts.get(&cursor.format()).copied().unwrap_or(0);
            if count > 0 {
                completed += count;
                active += 1;
                done_days.insert(cursor.format());
                if count > busiest.0 {
                    busiest = (count, cursor.format());
                }
            }
            cursor = cursor.add_days(1);
        }
        let (current, longest) = streak_pair(&done_days, start, last);
        let busiest_label = if busiest.0 == 0 {
            "none".to_string()
        } else if let Some(day) = parse_civil(&busiest.1) {
            format!(
                "{} · {} {}",
                busiest.0,
                day.day,
                chrome::MONTHS_SHORT[(day.month as usize).saturating_sub(1)]
            )
        } else {
            format!("{} · {}", busiest.0, busiest.1)
        };
        h_flex()
            .gap_4()
            .child(chrome::metric_chip(
                "Completed",
                &fmt_count(completed),
                p.text_secondary,
                p.text,
            ))
            .child(chrome::metric_chip(
                "Active days",
                &active.to_string(),
                p.text_secondary,
                p.text,
            ))
            .child(chrome::metric_chip(
                "Current streak",
                &current.to_string(),
                p.text_secondary,
                p.text,
            ))
            .child(chrome::metric_chip(
                "Longest streak",
                &longest.to_string(),
                p.text_secondary,
                p.text,
            ))
            .child(chrome::metric_chip(
                "Busiest day",
                &busiest_label,
                p.text_secondary,
                p.text,
            ))
    }

    fn ticktick_chart_body(
        &self,
        counts: &BTreeMap<String, usize>,
        start: CivilDate,
        end: CivilDate,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        match self.ticktick_mode {
            ChartMode::Heatmap => {
                let ranges = ticktick_quantile_ranges(counts, start, end);
                let legend = ticktick_legend(&ranges, p);
                if self.ticktick_period == ChartPeriod::All {
                    let years = years_in_range(start, end);
                    v_flex()
                        .gap_3()
                        .child(legend)
                        .children(years.into_iter().map(|year| {
                            v_flex()
                                .gap_1()
                                .child(div().text_xs().child(year.to_string()))
                                .child(ticktick_heatmap(
                                    counts,
                                    CivilDate::new(year, 1, 1),
                                    CivilDate::new(year, 12, 31),
                                    &ranges,
                                    self.dark,
                                    p,
                                    self.ticktick_day.clone(),
                                    cx,
                                ))
                        }))
                        .into_any_element()
                } else {
                    v_flex()
                        .size_full()
                        .gap_3()
                        .child(ticktick_heatmap(
                            counts,
                            start,
                            end,
                            &ranges,
                            self.dark,
                            p,
                            self.ticktick_day.clone(),
                            cx,
                        ))
                        .child(legend)
                        .child(timeline_chart(
                            "Completed tasks over time, weekly totals",
                            &ticktick_timeline_bars(counts, start, end),
                            "Weekly totals",
                            "7-day average, tasks/day",
                            false,
                            true,
                            p,
                        ))
                        .into_any_element()
                }
            }
            ChartMode::ByYear => {
                month_bars("Completed tasks by year", &count_year_totals(counts), p)
                    .into_any_element()
            }
            ChartMode::ByMonth => month_bars(
                "Completed tasks by month",
                &count_month_totals(counts, start, end),
                p,
            )
            .into_any_element(),
            ChartMode::CompareLast => month_bars(
                "Completed tasks (Last 12 months comparison)",
                &count_last_months(counts, 12),
                p,
            )
            .into_any_element(),
            ChartMode::CompareSame => month_bars(
                "Completed tasks comparison",
                &count_same_month(counts, CivilDate::today().month),
                p,
            )
            .into_any_element(),
        }
    }

    fn caption_db_path(&self) -> Option<PathBuf> {
        self.db.as_ref().map(|db| db.path.clone()).or_else(|| {
            Some(
                self.presentation_db
                    .clone()
                    .unwrap_or_else(|| resolve_habits_db_path(&self.project_root)),
            )
        })
    }

    fn set_presentation_mode(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if enabled == self.presentation_mode {
            return;
        }
        if enabled {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Presentation mode",
                "Presentation mode uses fake sample data in a temporary database.\nChanges will not be saved to your real database.",
            );
            match crate::presentation_mode::create_presentation_database(
                crate::presentation_mode::PresentationApp::Habits,
                &self.project_root,
            ) {
                Ok(path) => {
                    self.presentation_mode = true;
                    self.presentation_db = Some(path);
                    self.reload(cx);
                }
                Err(err) => {
                    self.status = format!("Presentation mode: {err:#}");
                    cx.notify();
                }
            }
            return;
        }
        self.presentation_mode = false;
        self.presentation_db = None;
        self.reload(cx);
    }

    fn add_habit_from_menu(&mut self, cx: &mut Context<Self>) {
        let typed = self.name_input.read(cx).value().to_string();
        if !typed.trim().is_empty() {
            self.add_habit(cx);
            return;
        }
        let view = cx.entity();
        crate::text_result::prompt_text(cx, self.dark, "Add habit", "", move |cx, name| {
            let name = name.trim().to_string();
            if name.is_empty() {
                return;
            }
            let _ = view.update(cx, |this, cx| {
                if let Some(db) = this.db.as_ref() {
                    match db.add_habit(&name, true, "") {
                        Ok(id) => {
                            this.selected = Some(id);
                            this.status = format!("Added {name}");
                        }
                        Err(err) => this.status = format!("❌ {err}"),
                    }
                }
                this.refresh_data();
                cx.notify();
            });
        });
    }

    fn sync_with_ticktick(&mut self, cx: &mut Context<Self>) {
        if self.presentation_mode {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Sync with TickTick",
                "TickTick sync is disabled in presentation mode.",
            );
            return;
        }
        if self.db.is_none() {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Sync with TickTick",
                "Database is not initialized",
            );
            return;
        }
        if ticktick_token(&self.project_root).is_none() {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Sync with TickTick",
                "TickTick API token not found.\nCloud habit history is required because the local TickTick\nSQLite file is an incomplete cache.\nAdd api-keys/ticktick-api-key.txt (or ticktick-apy-key.txt)\nor set ticktick_api_key in config.json.",
            );
            return;
        }
        let db_path = self
            .presentation_db
            .clone()
            .unwrap_or_else(|| resolve_habits_db_path(&self.project_root));
        let root = self.project_root.clone();
        let (cancel, toast) = crate::toast::begin_progress(cx, "Analyzing TickTick sync…", 0);
        crate::toast::set_progress(cx, toast, 0, 0, "Reading HSK and TickTick habits");
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let root_job = root.clone();
            let db_job = db_path.clone();
            let analysis = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let analysis = ticktick_sync::analyze(&root_job, &db_job);
                    crate::job_cancel::clear();
                    analysis
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                crate::toast::close(cx, toast);
                if cancel.is_cancelled() {
                    crate::toast::show(cx, "Cancelled", 1800, true);
                    cx.notify();
                    return;
                }
                match analysis {
                    Ok(plan) if !plan.needs_apply => {
                        crate::app_menu::show_text_dialog(
                            cx,
                            this.dark,
                            "Sync with TickTick",
                            &format!("{}\n\nNothing to sync.", plan.summary),
                        );
                    }
                    Ok(plan) => {
                        let view = cx.entity();
                        let dark = this.dark;
                        let apply_root = root.clone();
                        let apply_db = db_path.clone();
                        crate::dev::dialogs::open_yes_no(
                            cx,
                            dark,
                            "Sync with TickTick",
                            &format!("{}\n\nApply this sync now?", plan.summary),
                            move |cx, result| {
                                if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                                    return;
                                }
                                let (cancel, toast) =
                                    crate::toast::begin_progress(cx, "Syncing with TickTick…", 1);
                                crate::toast::set_progress(
                                    cx,
                                    toast,
                                    0,
                                    1,
                                    "Writing HSK and TickTick",
                                );
                                let view = view.clone();
                                let apply_root = apply_root.clone();
                                let apply_db = apply_db.clone();
                                cx.spawn(async move |cx| {
                                    let job_cancel = cancel.clone();
                                    let applied = cx
                                        .background_executor()
                                        .spawn(async move {
                                            crate::job_cancel::install(&job_cancel);
                                            let applied =
                                                ticktick_sync::apply(&apply_root, &apply_db);
                                            crate::job_cancel::clear();
                                            applied
                                        })
                                        .await;
                                    let _ = cx.update(|cx| {
                                        crate::toast::close(cx, toast);
                                        if cancel.is_cancelled() {
                                            crate::toast::show(cx, "Cancelled", 1800, true);
                                            return;
                                        }
                                        let _ = view.update(cx, |this, cx| {
                                            this.reload(cx);
                                            match applied {
                                                Ok(text) => crate::app_menu::show_text_dialog(
                                                    cx,
                                                    this.dark,
                                                    "Sync with TickTick",
                                                    &text,
                                                ),
                                                Err(err) => crate::app_menu::show_text_dialog(
                                                    cx,
                                                    this.dark,
                                                    "Sync with TickTick",
                                                    &err,
                                                ),
                                            }
                                        });
                                    });
                                })
                                .detach();
                            },
                        );
                    }
                    Err(err) => {
                        crate::app_menu::show_text_dialog(
                            cx,
                            this.dark,
                            "Sync with TickTick",
                            &err,
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn render_app_menus(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let dark = self.dark;
        let root = self.project_root.clone();
        let db_path = self.caption_db_path();
        let presentation = self.presentation_mode;
        crate::app_menu::menu_bar(
            crate::app_menu::menu_button("hab-menu-file", "File", {
                let root = root.clone();
                move |menu, _, _| {
                    crate::app_menu::file_menu(
                        menu,
                        Vec::new(),
                        db_path.clone(),
                        "habits",
                        "Habit tracker settings",
                        root.clone(),
                        dark,
                        |_cx| {
                            hsk_win::hide_gpui_window(WINDOW_TITLE);
                        },
                    )
                }
            }),
            crate::app_menu::menu_button("hab-menu-commands", "Commands", {
                let view = view.clone();
                move |menu, _, _| {
                    menu.item(crate::app_menu::view_item(
                        "Refresh Habits",
                        LucideIcon::RefreshCw,
                        view.clone(),
                        |this, _, cx| {
                            this.reload(cx);
                        },
                    ))
                    .item(crate::app_menu::view_item(
                        "Delete Habit",
                        LucideIcon::Trash,
                        view.clone(),
                        |this, _, cx| this.delete_selected(cx),
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Add habit",
                        LucideIcon::Plus,
                        view.clone(),
                        |this, _, cx| this.add_habit_from_menu(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Refresh",
                        LucideIcon::RefreshCw,
                        view.clone(),
                        |this, _, cx| {
                            this.reload(cx);
                        },
                    ))
                    .item(crate::app_menu::view_item(
                        "Backup habits",
                        LucideIcon::Download,
                        view.clone(),
                        |this, _, cx| this.backup(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Sync with TickTick",
                        LucideIcon::RefreshCw,
                        view.clone(),
                        |this, _, cx| this.sync_with_ticktick(cx),
                    ))
                    .separator()
                    .item(
                        PopupMenuItem::new("Presentation mode")
                            .icon(crate::app_menu::menu_icon(LucideIcon::Presentation))
                            .checked(presentation)
                            .on_click({
                                let view = view.clone();
                                move |_, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.set_presentation_mode(!this.presentation_mode, cx);
                                    });
                                }
                            }),
                    )
                }
            }),
            crate::app_menu::menu_button("hab-menu-help", "Help", {
                let root = root.clone();
                move |menu, _, _| {
                    crate::app_menu::help_menu(
                        menu,
                        "Habit tracker",
                        "Track habits and daily progress.",
                        crate::app_menu::tracker_shortcuts(&[
                            ("Habits", "↑ ↓", "Move among habits"),
                            ("Habits", "Enter", "Keep the current habit selected"),
                        ]),
                        root.clone(),
                        dark,
                    )
                }
            }),
        )
    }
}

fn ticktick_token(project_root: &std::path::Path) -> Option<String> {
    for env_name in ["TICKTICK_API_TOKEN", "TICKTICK_API_KEY"] {
        if let Ok(value) = std::env::var(env_name) {
            let token = value.trim().to_string();
            if !token.is_empty() {
                return Some(token);
            }
        }
    }
    if let Some(config) = crate::config::load_app_config(project_root) {
        if let Some(token) = config
            .get("ticktick_api_key")
            .and_then(|value| value.as_str())
        {
            let token = token.trim().to_string();
            if !token.is_empty() {
                return Some(token);
            }
        }
    }
    for filename in ["ticktick-api-key.txt", "ticktick-apy-key.txt"] {
        let path = project_root.join("api-keys").join(filename);
        if let Ok(text) = std::fs::read_to_string(path) {
            let token = text.trim().to_string();
            if !token.is_empty() {
                return Some(token);
            }
        }
    }
    None
}

impl Render for HabitsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl HabitsView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        crate::caption_chrome::sync_cached_theme(&mut self.dark, cx);
        if !self.presentation_mode && crate::take_presentation_launch(cx, "OnHabits") {
            let view = cx.entity();
            window.defer(cx, move |_, cx| {
                let _ = view.update(cx, |this, cx| this.set_presentation_mode(true, cx));
            });
        }
        let p = self.palette();
        let page = match self.page {
            Page::Dashboard => self.render_dashboard(window, &p, cx).into_any_element(),
            Page::Habits => self.render_habits_page(window, &p, cx).into_any_element(),
            Page::Charts => self.render_charts(window, &p, cx).into_any_element(),
            Page::TickTick => self.render_ticktick(window, &p, cx).into_any_element(),
        };
        let show_all_comments = self.all_comments.is_some();
        div()
            .relative()
            .size_full()
            .child(
                v_flex()
                    .size_full()
                    .bg(crate::caption_chrome::window_fill(self.dark, p.window_bg))
                    .child(self.render_titlebar(window, cx))
                    .child(div().flex_1().min_h_0().child(page))
                    .child(
                        div()
                            .px_3()
                            .py_1()
                            .text_xs()
                            .text_color(p.text_secondary)
                            .child(self.status.clone()),
                    ),
            )
            .when(show_all_comments, |el| {
                el.child(self.render_all_comments_overlay(cx))
            })
    }
}

fn preview(text: &str) -> String {
    let flat = text.replace('\n', " ");
    if flat.chars().count() <= 72 {
        flat
    } else {
        flat.chars().take(72).collect::<String>() + "…"
    }
}

fn habit_detail_menu(
    view: Entity<HabitsView>,
    show_assign_sport: bool,
    archived: bool,
    show_archived: bool,
    archived_list: &[i64],
) -> AnyElement {
    let mut items = v_flex().w(px(220.)).p_1().gap_0();
    items = items.child({
        let view = view.clone();
        Button::new("hab-detail-edit")
            .ghost()
            .w_full()
            .icon(LucideIcon::Pencil)
            .label("Edit habit")
            .on_click(move |_, window, cx| {
                view.update(cx, |this, cx| this.edit_selected_from_detail(window, cx));
            })
    });
    items = items.child({
        let view = view.clone();
        Button::new("hab-detail-comments")
            .ghost()
            .w_full()
            .icon(LucideIcon::MessageSquare)
            .label("All comments…")
            .on_click(move |_, _, cx| {
                view.update(cx, |this, cx| this.show_all_comments(cx));
            })
    });
    items = items.child({
        let view = view.clone();
        Button::new("hab-detail-archive")
            .ghost()
            .w_full()
            .icon(LucideIcon::Archive)
            .label(if archived {
                "Unarchive habit"
            } else {
                "Archive habit"
            })
            .on_click(move |_, _, cx| {
                view.update(cx, |this, cx| {
                    this.detail_menu_open = false;
                    this.archive_selected(!archived, cx);
                });
            })
    });
    if !archived_list.is_empty() {
        items = items.child({
            let view = view.clone();
            Button::new("hab-detail-show-archived")
                .ghost()
                .w_full()
                .icon(if show_archived {
                    LucideIcon::EyeOff
                } else {
                    LucideIcon::Eye
                })
                .label(if show_archived {
                    "Hide archived habits"
                } else {
                    "Show archived habits"
                })
                .on_click(move |_, _, cx| {
                    view.update(cx, |this, cx| {
                        this.detail_menu_open = false;
                        this.show_archived = !this.show_archived;
                        cx.notify();
                    });
                })
        });
    }
    if show_assign_sport {
        items = items.child({
            let view = view.clone();
            Button::new("hab-detail-sport")
                .ghost()
                .w_full()
                .icon(LucideIcon::PersonStanding)
                .label("Assign as sport habit")
                .on_click(move |_, _, cx| {
                    view.update(cx, |this, cx| this.assign_sport_habit(cx));
                })
        });
    }
    items = items.child({
        Button::new("hab-detail-delete")
            .ghost()
            .w_full()
            .icon(LucideIcon::Trash)
            .label("Delete habit")
            .on_click(move |_, _, cx| {
                view.update(cx, |this, cx| {
                    this.detail_menu_open = false;
                    this.delete_selected(cx);
                });
            })
    });
    items.into_any_element()
}

#[derive(Clone)]
struct HabitDrag {
    id: i64,
    name: String,
}

impl Render for HabitDrag {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        div()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(if dark {
                rgb(0x2A_3F_55)
            } else {
                rgb(0xEA_F1_F8)
            })
            .text_sm()
            .text_color(if dark {
                rgb(0xF3_F3_F3)
            } else {
                rgb(0x1A_1A_1A)
            })
            .child(self.name.clone())
    }
}

fn parse_habit_emoji_response(response_text: &str) -> String {
    for raw_line in response_text.trim().lines() {
        let line = raw_line
            .trim()
            .trim_matches('`')
            .trim_matches('"')
            .trim_matches('\'');
        if line.is_empty() || line.starts_with("```") {
            continue;
        }
        if let Some(emoji) = first_emoji(line) {
            return emoji;
        }
        let token = line.split_whitespace().next().unwrap_or("");
        if !token.is_empty() && !token.chars().any(|ch| ch.is_ascii_alphabetic()) {
            return token.to_string();
        }
    }
    String::new()
}

fn first_emoji(line: &str) -> Option<String> {
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if is_emoji_char(ch) {
            let mut emoji = ch.to_string();
            while let Some(next) = chars.peek().copied() {
                if next == '\u{FE0F}' || next == '\u{200D}' || is_emoji_char(next) {
                    emoji.push(next);
                    chars.next();
                } else {
                    break;
                }
            }
            return Some(emoji);
        }
    }
    None
}

fn is_emoji_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{1F1E6}'..='\u{1F1FF}'
            | '\u{1F300}'..='\u{1FAFF}'
            | '\u{2700}'..='\u{27BF}'
            | '\u{2600}'..='\u{26FF}'
    )
}

fn absent_dates_in_month(
    year: i32,
    month: u32,
    day_values: &HashMap<String, i64>,
    today: CivilDate,
) -> Vec<String> {
    let last = days_in_month(year, month);
    let mut dates = Vec::new();
    for day in 1..=last {
        let date = CivilDate::new(year, month, day);
        if date.format() > today.format() {
            break;
        }
        let key = date.format();
        if !day_values.contains_key(&key) {
            dates.push(key);
        }
    }
    dates
}

fn play_checkin_sound(root: &std::path::Path, value: Option<i64>) {
    use windows::core::HSTRING;
    use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_FILENAME, SND_NODEFAULT};

    let name = match value {
        Some(0) => "habit_not_done.wav",
        Some(value) if value > 0 => "habit_done.wav",
        _ => return,
    };
    let muted = std::env::var("HSK_MUTE_SOUNDS")
        .is_ok_and(|flag| matches!(flag.trim().to_lowercase().as_str(), "1" | "true" | "yes"));
    let sound = root.join("src/harrix_swiss_knife/assets/sounds").join(name);
    if muted || !sound.is_file() {
        return;
    }
    let sound = HSTRING::from(sound.as_os_str());
    unsafe {
        let _ = PlaySoundW(&sound, None, SND_FILENAME | SND_ASYNC | SND_NODEFAULT);
    }
}

fn day_checkin_menu(
    menu: gpui_kit::component::menu::PopupMenu,
    view: Entity<HabitsView>,
    habit_id: i64,
    date: CivilDate,
    cx: &mut App,
) -> gpui_kit::component::menu::PopupMenu {
    crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
    menu.item(crate::app_menu::view_item(
        "Done",
        LucideIcon::Check,
        view.clone(),
        move |this, _, cx| this.set_day_value(habit_id, date, Some(1), cx),
    ))
    .item(crate::app_menu::view_item(
        "Not done",
        LucideIcon::X,
        view.clone(),
        move |this, _, cx| this.set_day_value(habit_id, date, Some(0), cx),
    ))
    .item(crate::app_menu::view_item(
        "Clear",
        LucideIcon::Eraser,
        view,
        move |this, _, cx| this.set_day_value(habit_id, date, None, cx),
    ))
}

fn habit_lucide_grid(view: Entity<HabitsView>, hover: Hsla) -> AnyElement {
    let mut cells = Vec::new();
    cells.push({
        let view = view.clone();
        div()
            .id("hab-lucide-auto")
            .px_2()
            .h(px(32.))
            .rounded(px(4.))
            .flex()
            .items_center()
            .cursor_pointer()
            .hover(|el| el.bg(hover))
            .on_click(move |_, _, cx| {
                view.update(cx, |this, cx| {
                    this.edit_lucide.clear();
                    this.lucide_picker_open = false;
                    cx.notify();
                });
            })
            .child("Auto")
            .into_any_element()
    });
    for (index, name) in chrome::habit_lucide_choices().iter().enumerate() {
        let view = view.clone();
        let name = *name;
        cells.push(
            div()
                .id(("hab-lucide-cell", index))
                .w(px(36.))
                .h(px(36.))
                .rounded(px(4.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|el| el.bg(hover))
                .tooltip(crate::tooltip::hover(name.to_string()))
                .on_click(move |_, _, cx| {
                    view.update(cx, |this, cx| {
                        this.edit_lucide = name.to_string();
                        this.lucide_picker_open = false;
                        cx.notify();
                    });
                })
                .child(
                    gpui_kit::component::Icon::new(chrome::habit_lucide_icon(name))
                        .text_color(chrome::habit_lucide_color(name)),
                )
                .into_any_element(),
        );
    }
    h_flex()
        .w(px(320.))
        .p_2()
        .flex_wrap()
        .gap_1()
        .children(cells)
        .into_any_element()
}

fn habit_emoji_grid(view: Entity<HabitsView>, hover: Hsla) -> AnyElement {
    let mut cells = Vec::with_capacity(HABIT_EMOJI_PRESETS.len());
    for (index, glyph) in HABIT_EMOJI_PRESETS.iter().enumerate() {
        let view = view.clone();
        let glyph = *glyph;
        cells.push(
            div()
                .id(("hab-emoji-cell", index))
                .w(px(36.))
                .h(px(36.))
                .rounded(px(4.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|el| el.bg(hover))
                .on_click(move |_, window, cx| {
                    view.update(cx, |this, cx| {
                        this.emoji_input.update(cx, |input, cx| {
                            input.set_value(glyph, window, cx);
                        });
                        this.emoji_picker_open = false;
                        cx.notify();
                    });
                })
                .child(glyph)
                .into_any_element(),
        );
    }
    h_flex()
        .w(px(320.))
        .p_2()
        .flex_wrap()
        .gap_1()
        .children(cells)
        .into_any_element()
}

fn chart_group(title: &'static str, p: &Palette, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .w_full()
        .gap_2()
        .p_2()
        .rounded_md()
        .border_1()
        .border_color(p.border)
        .child(div().text_sm().child(title))
        .child(body)
}

fn period_chip(
    label: &str,
    selected: bool,
    p: &Palette,
    cx: &mut Context<HabitsView>,
    ticktick: bool,
    period: ChartPeriod,
) -> impl IntoElement {
    div()
        .id(SharedString::from(format!(
            "hab-period-{}-{label}",
            if ticktick { "tt" } else { "ch" }
        )))
        .px_2()
        .py_1()
        .rounded_md()
        .when(selected, |el| el.bg(p.selection))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| {
            if ticktick {
                this.ticktick_period = period;
            } else {
                this.chart_period = period;
                if let ChartPeriod::Year(year) = period {
                    this.chart_year = year;
                }
            }
            cx.notify();
        }))
        .child(label.to_string())
}

fn fmt_count(value: usize) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    out
}

fn period_bounds(period: ChartPeriod, oldest_year: Option<i32>) -> (CivilDate, CivilDate) {
    let today = CivilDate::today();
    match period {
        // Python habits charts use `today - timedelta(days=365)` through today.
        ChartPeriod::Last365 => (today.add_days(-365), today),
        ChartPeriod::All => {
            let start_year = oldest_year.unwrap_or(today.year);
            (CivilDate::new(start_year, 1, 1), today)
        }
        ChartPeriod::Year(year) => (CivilDate::new(year, 1, 1), CivilDate::new(year, 12, 31)),
    }
}

fn shift_period(period: ChartPeriod, delta: i32) -> ChartPeriod {
    let today = CivilDate::today();
    let year = match period {
        ChartPeriod::Year(year) => year,
        ChartPeriod::Last365 | ChartPeriod::All => today.year,
    };
    ChartPeriod::Year(year + delta)
}

fn ticktick_years(stats: &TickTickStats) -> Vec<i32> {
    let mut years: Vec<i32> = stats
        .by_day
        .keys()
        .filter_map(|date| date.get(..4)?.parse().ok())
        .collect();
    years.sort_unstable();
    years.dedup();
    years.reverse();
    years
}

fn years_in_range(start: CivilDate, end: CivilDate) -> Vec<i32> {
    (start.year..=end.year).rev().collect()
}

fn streak_pair(done: &HashSet<String>, start: CivilDate, last: CivilDate) -> (usize, usize) {
    let current = {
        let mut cursor = if done.contains(&last.format()) {
            last
        } else {
            last.add_days(-1)
        };
        let mut streak = 0;
        while cursor.format() >= start.format() && done.contains(&cursor.format()) {
            streak += 1;
            cursor = cursor.add_days(-1);
        }
        streak
    };
    let mut longest = 0;
    let mut run = 0;
    let mut cursor = start;
    while cursor.format() <= last.format() {
        if done.contains(&cursor.format()) {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
        cursor = cursor.add_days(1);
    }
    (current, longest)
}

fn month_totals(
    values: &HashMap<String, i64>,
    start: CivilDate,
    end: CivilDate,
    is_bool: bool,
) -> Vec<(String, f64)> {
    let mut totals: BTreeMap<String, f64> = BTreeMap::new();
    let mut cursor = start;
    while cursor.format() <= end.format() {
        let key = format!("{:04}-{:02}", cursor.year, cursor.month);
        let value = values.get(&cursor.format()).copied().unwrap_or(0);
        let add = if is_bool {
            if value > 0 {
                1.0
            } else {
                0.0
            }
        } else {
            value.max(0) as f64
        };
        *totals.entry(key).or_default() += add;
        cursor = cursor.add_days(1);
    }
    totals.into_iter().collect()
}

fn last_month_totals(
    values: &HashMap<String, i64>,
    count: usize,
    is_bool: bool,
) -> Vec<(String, f64)> {
    let today = CivilDate::today();
    let start = CivilDate::new(today.year, today.month, 1).add_months(-((count as i32) - 1));
    month_totals(values, start, today, is_bool)
}

fn same_month_totals(
    values: &HashMap<String, i64>,
    month: u32,
    is_bool: bool,
) -> Vec<(String, f64)> {
    let today = CivilDate::today();
    let mut out = Vec::new();
    for year in (today.year - 7)..=today.year {
        let start = CivilDate::new(year, month, 1);
        let end = CivilDate::new(year, month, days_in_month(year, month));
        let total = month_totals(values, start, end.min_date(today), is_bool)
            .into_iter()
            .map(|(_, value)| value)
            .sum();
        out.push((year.to_string(), total));
    }
    out
}

fn count_month_totals(
    counts: &BTreeMap<String, usize>,
    start: CivilDate,
    end: CivilDate,
) -> Vec<(String, f64)> {
    let values: HashMap<String, i64> = counts
        .iter()
        .map(|(date, count)| (date.clone(), *count as i64))
        .collect();
    month_totals(&values, start, end, false)
}

fn count_last_months(counts: &BTreeMap<String, usize>, months: usize) -> Vec<(String, f64)> {
    let values: HashMap<String, i64> = counts
        .iter()
        .map(|(date, count)| (date.clone(), *count as i64))
        .collect();
    last_month_totals(&values, months, false)
}

fn count_same_month(counts: &BTreeMap<String, usize>, month: u32) -> Vec<(String, f64)> {
    let values: HashMap<String, i64> = counts
        .iter()
        .map(|(date, count)| (date.clone(), *count as i64))
        .collect();
    same_month_totals(&values, month, false)
}

fn habit_year_totals(values: &HashMap<String, i64>, is_bool: bool) -> Vec<(String, f64)> {
    let today = CivilDate::today();
    let mut out = Vec::new();
    for year in (today.year - 8)..=today.year {
        let start = CivilDate::new(year, 1, 1);
        let end = CivilDate::new(year, 12, 31).min_date(today);
        let total = month_totals(values, start, end, is_bool)
            .into_iter()
            .map(|(_, value)| value)
            .sum();
        out.push((year.to_string(), total));
    }
    out
}

fn count_year_totals(counts: &BTreeMap<String, usize>) -> Vec<(String, f64)> {
    let today = CivilDate::today();
    let mut totals: BTreeMap<i32, f64> = BTreeMap::new();
    for (date, count) in counts {
        let Some(day) = parse_civil(date) else {
            continue;
        };
        if day.format() > today.format() {
            continue;
        }
        *totals.entry(day.year).or_default() += *count as f64;
    }
    let Some(start_year) = totals.keys().next().copied() else {
        return Vec::new();
    };
    (start_year..=today.year)
        .map(|year| (year.to_string(), totals.get(&year).copied().unwrap_or(0.0)))
        .collect()
}

fn week_end_saturday(day: CivilDate) -> CivilDate {
    day.add_days(6 - chrome::weekday_sun0(day, weekday_mon0) as i32)
}

fn month_label(cursor: CivilDate, previous: Option<CivilDate>) -> String {
    if previous.is_none_or(|day| day.month != cursor.month || day.year != cursor.year) {
        chrome::MONTHS_SHORT[(cursor.month as usize).saturating_sub(1)].to_string()
    } else {
        String::new()
    }
}

struct TimelineBar {
    label: String,
    value: f64,
    average: Option<f64>,
    tip: String,
}

fn habit_timeline_bars(
    values: &HashMap<String, i64>,
    start: CivilDate,
    end: CivilDate,
    is_bool: bool,
) -> Vec<TimelineBar> {
    let today = CivilDate::today();
    let last = end.min_date(today);
    let mut out = Vec::new();
    let mut cursor = start;
    let mut previous = None;
    while cursor.format() <= last.format() {
        let span_end = week_end_saturday(cursor).min_date(last);
        let mut counted = 0usize;
        let mut done = 0usize;
        let mut total = 0i64;
        let mut day = cursor;
        while day.format() <= span_end.format() {
            if let Some(value) = values.get(&day.format()).copied() {
                counted += 1;
                if value > 0 {
                    done += 1;
                }
                total += value.max(0);
            }
            day = day.add_days(1);
        }
        if counted > 0 {
            let (value, average, tip) = if is_bool {
                let percent = 100.0 * done as f64 / counted as f64;
                let window_start = span_end.add_days(-29);
                let mut window_done = 0usize;
                let mut window_counted = 0usize;
                let mut window_day = window_start;
                while window_day.format() <= span_end.format() {
                    if window_day.format() >= start.format() && window_day.format() <= last.format()
                    {
                        if let Some(window_value) = values.get(&window_day.format()).copied() {
                            window_counted += 1;
                            if window_value > 0 {
                                window_done += 1;
                            }
                        }
                    }
                    window_day = window_day.add_days(1);
                }
                let rolling = if window_counted == 0 {
                    None
                } else {
                    Some(100.0 * window_done as f64 / window_counted as f64)
                };
                (
                    percent,
                    rolling,
                    format!(
                        "{} - {}\nDone: {done}\nCounted days: {counted}\n{:.0}%",
                        cursor.format(),
                        span_end.format(),
                        percent
                    ),
                )
            } else {
                let window_start = span_end.add_days(-6);
                let mut window_sum = 0i64;
                let mut window_days = 0usize;
                let mut window_day = window_start;
                while window_day.format() <= span_end.format() {
                    if window_day.format() >= start.format() && window_day.format() <= last.format()
                    {
                        if let Some(window_value) = values.get(&window_day.format()).copied() {
                            window_sum += window_value;
                            window_days += 1;
                        }
                    }
                    window_day = window_day.add_days(1);
                }
                let average = if window_days == 0 {
                    None
                } else {
                    Some(window_sum as f64 / window_days as f64)
                };
                (
                    total as f64,
                    average,
                    format!(
                        "{} - {}\nTotal: {total}\nRecorded days: {counted}",
                        cursor.format(),
                        span_end.format()
                    ),
                )
            };
            out.push(TimelineBar {
                label: month_label(cursor, previous),
                value,
                average,
                tip,
            });
            previous = Some(cursor);
        }
        cursor = span_end.add_days(1);
    }
    out
}

fn ticktick_timeline_bars(
    counts: &BTreeMap<String, usize>,
    start: CivilDate,
    end: CivilDate,
) -> Vec<TimelineBar> {
    let today = CivilDate::today();
    let last = end.min_date(today);
    let mut out = Vec::new();
    let mut cursor = start;
    let mut previous = None;
    while cursor.format() <= last.format() {
        let span_end = week_end_saturday(cursor).min_date(last);
        let mut total = 0usize;
        let mut days = 0usize;
        let mut day = cursor;
        while day.format() <= span_end.format() {
            total += counts.get(&day.format()).copied().unwrap_or(0);
            days += 1;
            day = day.add_days(1);
        }
        let average = if days == 0 {
            None
        } else {
            Some(total as f64 / days as f64)
        };
        out.push(TimelineBar {
            label: month_label(cursor, previous),
            value: total as f64,
            average,
            tip: format!(
                "{} - {}\n{total} tasks\n7-day average, tasks/day: {:.1}",
                cursor.format(),
                span_end.format(),
                average.unwrap_or(0.0)
            ),
        });
        previous = Some(cursor);
        cursor = span_end.add_days(1);
    }
    out
}

fn selected_day_title(date: &str) -> String {
    let Some(day) = parse_civil(date) else {
        return "Selected day".into();
    };
    format!(
        "{}, {} {} {}",
        WEEKDAYS[weekday_mon0(day) as usize],
        day.day,
        chrome::MONTHS_SHORT[(day.month as usize).saturating_sub(1)],
        day.year
    )
}

fn heatmap_empty(dark: bool) -> Hsla {
    if dark {
        hexa(0x2D_33_3B, 1.0)
    } else {
        hexa(0xEB_ED_F0, 1.0)
    }
}

fn heatmap_zero() -> Hsla {
    hexa(0x5C_63_70, 0.32)
}

fn heatmap_day_before_activity(day: CivilDate, activity: Option<CivilDate>) -> bool {
    activity.is_some_and(|start| day.year == start.year && day.format() < start.format())
}

fn quantile_ranges(values: impl IntoIterator<Item = i32>) -> Vec<(i32, i32)> {
    let mut positive: Vec<i32> = values.into_iter().filter(|value| *value > 0).collect();
    positive.sort_unstable();
    positive.dedup();
    if positive.is_empty() {
        return Vec::new();
    }
    let bins = 4.min(positive.len());
    if positive.len() <= bins {
        return positive.into_iter().map(|value| (value, value)).collect();
    }
    let count = positive.len();
    let mut ranges: Vec<(i32, i32)> = Vec::new();
    for index in 0..bins {
        let start_index = py_round(index * count, bins);
        let end_index = py_round((index + 1) * count, bins).saturating_sub(1);
        if end_index < start_index || start_index >= count {
            continue;
        }
        let lo = positive[start_index];
        let hi = positive[end_index.min(count - 1)];
        if let Some(last) = ranges.last_mut() {
            if lo <= last.1 {
                last.1 = last.1.max(hi);
                continue;
            }
        }
        ranges.push((lo, hi));
    }
    ranges
}

fn py_round(numerator: usize, denominator: usize) -> usize {
    // Python 3 `round` sends a half to the nearest even integer.
    let denominator = denominator.max(1);
    let quotient = numerator / denominator;
    let remainder = numerator % denominator;
    let doubled = remainder * 2;
    if doubled < denominator {
        quotient
    } else if doubled > denominator {
        quotient + 1
    } else if quotient % 2 == 0 {
        quotient
    } else {
        quotient + 1
    }
}

fn bin_index(value: i32, ranges: &[(i32, i32)]) -> Option<usize> {
    ranges
        .iter()
        .position(|(lo, hi)| *lo <= value && value <= *hi)
}

fn accent_bin(index: usize, steps: usize) -> Hsla {
    let steps = steps.max(1);
    let t = if steps == 1 {
        1.0
    } else {
        0.32 + 0.68 * index as f32 / (steps - 1) as f32
    };
    let mix = |from: u32, to: u32| -> u32 {
        let channel = |shift: u32| {
            let a = ((from >> shift) & 0xFF) as f32;
            let b = ((to >> shift) & 0xFF) as f32;
            (a + (b - a) * t).round() as u32
        };
        (channel(16) << 16) | (channel(8) << 8) | channel(0)
    };
    hexa(mix(0xFF_FF_FF, 0x3A_78_BC), 1.0)
}

fn bin_label(lo: i32, hi: i32) -> String {
    if lo == hi {
        lo.to_string()
    } else {
        format!("{lo}-{hi}")
    }
}

fn habit_quantile_ranges(
    values: &HashMap<String, i64>,
    start: CivilDate,
    end: CivilDate,
    is_bool: bool,
) -> Vec<(i32, i32)> {
    if is_bool {
        return Vec::new();
    }
    let today = CivilDate::today();
    let last = end.min_date(today);
    let activity = values
        .keys()
        .filter_map(|date| parse_civil(date))
        .min_by_key(|day| day.format());
    quantile_ranges(values.iter().filter_map(|(date, value)| {
        let day = parse_civil(date)?;
        if day.format() < start.format()
            || day.format() > last.format()
            || heatmap_day_before_activity(day, activity)
            || *value <= 0
        {
            None
        } else {
            Some(*value as i32)
        }
    }))
}

fn ticktick_quantile_ranges(
    counts: &BTreeMap<String, usize>,
    start: CivilDate,
    end: CivilDate,
) -> Vec<(i32, i32)> {
    let today = CivilDate::today();
    let last = end.min_date(today);
    quantile_ranges(counts.iter().filter_map(|(date, count)| {
        let day = parse_civil(date)?;
        if day.format() < start.format() || day.format() > last.format() || *count == 0 {
            None
        } else {
            Some(*count as i32)
        }
    }))
}

fn habit_legend(
    values: &HashMap<String, i64>,
    start: CivilDate,
    end: CivilDate,
    is_bool: bool,
    ranges: &[(i32, i32)],
    dark: bool,
    p: &Palette,
) -> impl IntoElement {
    let today = CivilDate::today();
    let last = end.min_date(today);
    let activity = values
        .keys()
        .filter_map(|date| parse_civil(date))
        .min_by_key(|day| day.format());
    let mut saw_absent = false;
    let mut saw_zero = false;
    let mut saw_done = false;
    let mut saw_negative = false;
    let mut cursor = start;
    while cursor.format() <= end.format() {
        if cursor.format() > today.format()
            || heatmap_day_before_activity(cursor, activity)
            || !values.contains_key(&cursor.format())
        {
            saw_absent = true;
        } else {
            let value = values.get(&cursor.format()).copied().unwrap_or(0);
            if value == 0 || (is_bool && value <= 0) {
                saw_zero = true;
            } else if is_bool {
                saw_done = true;
            } else if value < 0 {
                saw_negative = true;
            }
        }
        cursor = cursor.add_days(1);
        if cursor.format() > last.format() && cursor.format() <= end.format() {
            // Future days after today stay empty outlines on the current year.
            saw_absent = true;
            break;
        }
    }
    let mut legend = h_flex().gap_3().flex_wrap();
    if saw_absent {
        legend = legend.child(chrome::legend_swatch(
            "No data",
            heatmap_empty(dark),
            p.text_secondary,
        ));
    }
    if is_bool {
        if saw_zero {
            legend = legend.child(chrome::legend_swatch(
                "Not done",
                heatmap_zero(),
                p.text_secondary,
            ));
        }
        if saw_done {
            legend = legend.child(chrome::legend_swatch("Done", p.done, p.text_secondary));
        }
    } else {
        if saw_zero {
            legend = legend.child(chrome::legend_swatch("0", heatmap_zero(), p.text_secondary));
        }
        if saw_negative {
            legend = legend.child(chrome::legend_swatch(
                "Negative",
                hexa(0xC4_9A_2A, 0.85),
                p.text_secondary,
            ));
        }
        for (index, (lo, hi)) in ranges.iter().enumerate() {
            legend = legend.child(chrome::legend_swatch(
                &bin_label(*lo, *hi),
                accent_bin(index, ranges.len()),
                p.text_secondary,
            ));
        }
    }
    legend
}

fn ticktick_legend(ranges: &[(i32, i32)], p: &Palette) -> impl IntoElement {
    let mut legend = h_flex().gap_3().flex_wrap().child(chrome::legend_swatch(
        "0",
        heatmap_zero(),
        p.text_secondary,
    ));
    for (index, (lo, hi)) in ranges.iter().enumerate() {
        legend = legend.child(chrome::legend_swatch(
            &bin_label(*lo, *hi),
            accent_bin(index, ranges.len()),
            p.text_secondary,
        ));
    }
    legend
}

fn stroke_line(window: &mut Window, points: &[Point<Pixels>], color: Hsla, width: f32) {
    let [first, rest @ ..] = points else {
        return;
    };
    if rest.is_empty() {
        return;
    }
    let mut builder = PathBuilder::stroke(px(width));
    builder.move_to(*first);
    for next in rest {
        builder.line_to(*next);
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

fn timeline_chart(
    title: &str,
    bars: &[TimelineBar],
    bar_label: &str,
    line_label: &str,
    percent_scale: bool,
    twin_line: bool,
    p: &Palette,
) -> impl IntoElement {
    let bar_peak = bars.iter().map(|bar| bar.value).fold(0.0_f64, f64::max);
    let bar_max = if percent_scale {
        let full = bars.iter().all(|bar| bar.value >= 99.99);
        if full {
            122.0
        } else {
            108.0
        }
    } else {
        bar_peak.max(1.0)
    } as f32;
    let line_peak = bars
        .iter()
        .filter_map(|bar| bar.average)
        .fold(0.0_f64, f64::max);
    let line_max = if percent_scale {
        bar_max
    } else if twin_line {
        (line_peak.max(1.0) as f32).max(1.0)
    } else {
        bar_max
    };
    let paint_line: Vec<Option<f32>> = bars
        .iter()
        .map(|bar| bar.average.map(|value| value as f32))
        .collect();
    let halo = p.tile_bg;
    let line_color = p.accent;
    let paint = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let left = f32::from(bounds.origin.x);
            let top = f32::from(bounds.origin.y);
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let count = paint_line.len().max(1) as f32;
            let slot = width / count;
            let points: Vec<_> = paint_line
                .iter()
                .enumerate()
                .filter_map(|(index, value)| {
                    value.map(|line| {
                        point(
                            px(left + slot * (index as f32 + 0.5)),
                            px(top + height * (1.0 - (line / line_max).clamp(0.0, 1.0))),
                        )
                    })
                })
                .collect();
            stroke_line(window, &points, halo, 3.6);
            stroke_line(window, &points, line_color, 2.0);
        },
    )
    .absolute()
    .inset_0();
    let mut columns = h_flex().w_full().h_full().flex_1().items_stretch().gap_1();
    for (index, bar) in bars.iter().enumerate() {
        let share = ((bar.value as f32 / bar_max).clamp(0.0, 1.0)).max(0.02);
        let tip = bar.tip.clone();
        columns = columns.child(
            v_flex()
                .id(SharedString::from(format!("hab-bar-{index}")))
                .flex_1()
                .h_full()
                .items_center()
                .justify_end()
                .gap_1()
                .child(
                    div()
                        .w_full()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .items_end()
                        .child(div().w_full().h(relative(share)).rounded_sm().bg(p.accent)),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(bar.label.clone()),
                )
                .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx)),
        );
    }
    let _ = (percent_scale, twin_line);
    v_flex()
        .w_full()
        .flex_1()
        .min_h(px(260.))
        .gap_2()
        .child(div().text_sm().child(title.to_string()))
        .child(
            h_flex()
                .gap_3()
                .child(chrome::legend_swatch(bar_label, p.accent, p.text_secondary))
                .child(chrome::legend_swatch(
                    line_label,
                    p.accent,
                    p.text_secondary,
                )),
        )
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .w_full()
                .flex_1()
                .min_h(px(220.))
                .child(columns)
                .child(paint),
        )
}

fn month_bars(title: &str, items: &[(String, f64)], p: &Palette) -> impl IntoElement {
    let max_v = items
        .iter()
        .map(|(_, value)| *value)
        .fold(1.0_f64, f64::max);
    let mut bars = h_flex()
        .w_full()
        .flex_1()
        .min_h(px(220.))
        .items_end()
        .gap_2();
    for (label, value) in items {
        let share = ((*value / max_v) as f32).clamp(0.0, 1.0).max(0.02);
        bars = bars.child(
            v_flex()
                .flex_1()
                .h_full()
                .items_center()
                .justify_end()
                .gap_1()
                .child(
                    div()
                        .w_full()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .items_end()
                        .child(div().w_full().h(relative(share)).rounded_sm().bg(p.accent)),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child(label.clone()),
                ),
        );
    }
    v_flex()
        .w_full()
        .flex_1()
        .min_h(px(260.))
        .gap_2()
        .child(div().text_sm().child(title.to_string()))
        .child(bars)
}

fn ticktick_heatmap(
    counts: &BTreeMap<String, usize>,
    start: CivilDate,
    end: CivilDate,
    ranges: &[(i32, i32)],
    dark: bool,
    p: &Palette,
    selected: Option<String>,
    cx: &mut Context<HabitsView>,
) -> impl IntoElement {
    let counts = counts.clone();
    let ranges = ranges.to_vec();
    let today = CivilDate::today();
    let activity = counts
        .keys()
        .filter_map(|date| parse_civil(date))
        .min_by_key(|day| day.format());
    let empty = heatmap_empty(dark);
    let zero = heatmap_zero();
    let view = cx.entity();
    chrome::contribution_heatmap_ex(
        start,
        end,
        |day| chrome::weekday_sun0(day, weekday_mon0),
        move |day| {
            if day.format() > today.format() || heatmap_day_before_activity(day, activity) {
                return (empty, true);
            }
            let count = counts.get(&day.format()).copied().unwrap_or(0);
            if count == 0 {
                (zero, false)
            } else {
                let index = bin_index(count as i32, &ranges).unwrap_or(0);
                (accent_bin(index, ranges.len()), false)
            }
        },
        p.text_secondary,
        empty,
        selected,
        p.accent,
        Rc::new(move |date, _, cx| {
            let _ = view.update(cx, |this, cx| {
                this.ticktick_day = Some(date);
                cx.notify();
            });
        }),
        true,
    )
}

trait CivilMin {
    fn min_date(self, other: CivilDate) -> CivilDate;
}

impl CivilMin for CivilDate {
    fn min_date(self, other: CivilDate) -> CivilDate {
        if self.format() <= other.format() {
            self
        } else {
            other
        }
    }
}

fn parse_civil(text: &str) -> Option<CivilDate> {
    let mut parts = text.split('-');
    let year = parts.next()?.parse().ok()?;
    let month = parts.next()?.parse().ok()?;
    let day = parts.next()?.parse().ok()?;
    Some(CivilDate::new(year, month, day))
}

fn weekday_mon0(date: CivilDate) -> u32 {
    // 1970-01-01 was Thursday.
    let mut days = 0_i32;
    let mut year = 1970;
    while year < date.year {
        days += if is_leap(year) { 366 } else { 365 };
        year += 1;
    }
    while year > date.year {
        year -= 1;
        days -= if is_leap(year) { 366 } else { 365 };
    }
    for month in 1..date.month {
        days += days_in_month(date.year, month) as i32;
    }
    days += date.day as i32 - 1;
    ((days + 3).rem_euclid(7)) as u32
}

fn is_leap(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn open_habits_window(
    dark: bool,
    icon_path: PathBuf,
    project_root: PathBuf,
    cx: &mut App,
) -> Task<anyhow::Result<AnyWindowHandle>> {
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(crate::window_placement::app_window_bounds(cx));
    options.window_background = WindowBackgroundAppearance::MicaBackdrop;
    options.window_min_size = Some(size(px(1100.), px(720.)));
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(WINDOW_TITLE.into());
    }
    let open = gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
        if icon_path.is_file() {
            let _ = hsk_win::apply_window_icons(Some(icon_path.as_path()));
        }
        let caption_icon = crate::caption_chrome::caption_icon_path(&icon_path);
        cx.new(|cx| HabitsView::new(caption_icon, project_root, dark, window, cx))
    });
    cx.spawn(async move |_| {
        let (handle, _view) = open.await.map_err(|err| anyhow::anyhow!("{err:#}"))?;
        Ok(handle)
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{
        absent_dates_in_month, bin_label, fmt_count, habit_timeline_bars,
        parse_habit_emoji_response, period_bounds, py_round, quantile_ranges,
        ticktick_timeline_bars, ChartPeriod,
    };
    use crate::soft_calendar::CivilDate;

    #[test]
    fn absent_days_stop_at_today() {
        let mut values = HashMap::new();
        values.insert("2026-12-01".to_string(), 1);
        let dates = absent_dates_in_month(2026, 12, &values, CivilDate::new(2026, 12, 3));
        assert_eq!(
            dates,
            vec!["2026-12-02".to_string(), "2026-12-03".to_string()]
        );
    }

    #[test]
    fn habit_emoji_parser_takes_first_emoji() {
        assert_eq!(parse_habit_emoji_response("Try 🏃 today"), "🏃");
    }

    #[test]
    fn last_365_starts_365_days_before_today() {
        let (start, end) = period_bounds(ChartPeriod::Last365, None);
        assert_eq!(start, end.add_days(-365));
    }

    #[test]
    fn all_period_starts_at_the_oldest_year() {
        let (start, _) = period_bounds(ChartPeriod::All, Some(2016));
        assert_eq!(start, CivilDate::new(2016, 1, 1));
    }

    #[test]
    fn fmt_count_uses_space_thousands() {
        assert_eq!(fmt_count(358), "358");
        assert_eq!(fmt_count(5701), "5 701");
    }

    #[test]
    fn quantile_ranges_match_python_bins() {
        assert!(quantile_ranges([0, 0, 0]).is_empty());
        assert_eq!(quantile_ranges([4, 4, 0]), vec![(4, 4)]);
        let ranges = quantile_ranges([1, 18, 19, 41, 42, 68, 72, 145]);
        assert_eq!(bin_label(ranges[0].0, ranges[0].1), "1-18");
        assert_eq!(ranges.last().copied(), Some((72, 145)));
        assert_eq!(py_round(37, 2), 18);
        assert_eq!(py_round(39, 2), 20);
    }

    #[test]
    fn habit_timeline_skips_weeks_without_records() {
        let mut values = HashMap::new();
        values.insert("2026-12-21".to_string(), 1);
        let bars = habit_timeline_bars(
            &values,
            CivilDate::new(2026, 12, 14),
            CivilDate::new(2026, 12, 26),
            true,
        );
        assert_eq!(bars.len(), 1);
        assert_eq!(bars[0].value, 100.0);
    }

    #[test]
    fn ticktick_week_average_is_tasks_per_day() {
        let mut counts = std::collections::BTreeMap::new();
        counts.insert("2026-12-21".to_string(), 7);
        let bars = ticktick_timeline_bars(
            &counts,
            CivilDate::new(2026, 12, 21),
            CivilDate::new(2026, 12, 26),
        );
        assert_eq!(bars.len(), 1);
        assert_eq!(bars[0].value, 7.0);
        assert_eq!(bars[0].average, Some(7.0 / 6.0));
    }
}
