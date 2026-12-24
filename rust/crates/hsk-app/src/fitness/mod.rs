//! GPUI Fitness tracker — Python `apps/fitness` parity, using gallery Fluent components.

mod db;
mod dumbbell_weights;
mod exercise_dialog;
mod images;

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use db::{
    resolve_fitness_db_path, resolve_initial_count, Exercise, ExerciseType, FitnessDb,
    LastExercise, ProcessRow, StatRecord, WeightRow, WorkoutItem, WorkoutRow,
};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::ElementExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState, NumberInput};
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::component::radio::Radio;
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectState};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{Disableable as _, Icon, IndexPath, Sizable as _, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use images::{
    avif_key, avifdec_path, decode_avif_animation, ensure_thumb, exercise_avif_path,
    fitness_img_dir, load_avif_still, thumb_key, ThumbCache,
};

use crate::identity_menu::{div, h_flex, v_flex};
use crate::soft_calendar::{days_in_month, CivilDate, SoftCalendarModel, WEEKDAYS};

pub const WINDOW_TITLE: &str = "Fitness tracker";
const STEPS_ID: i64 = 39;
const PICKER_PREVIEW: f32 = 140.;
const PICKER_TILE_W: f32 = 156.;
const PICKER_TILE_H: f32 = 214.;
const PICKER_GAP: f32 = 12.;
const CATALOG_ROW_H: f32 = 36.;
const LOAD_MORE: i64 = 500;
const COMPARE_COLORS: [u32; 6] = [
    0x3A_78_BC, 0xCC_58_4C, 0x4C_AF_50, 0xC4_9A_2A, 0x8E_6B_B5, 0x03_83_87,
];
const MONTHS_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const MONTHS_FULL: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Sets,
    Workouts,
    Charts,
    Exercises,
    Weight,
    Statistics,
}

impl Page {
    fn index(self) -> usize {
        match self {
            Self::Sets => 0,
            Self::Workouts => 1,
            Self::Charts => 2,
            Self::Exercises => 3,
            Self::Weight => 4,
            Self::Statistics => 5,
        }
    }

    fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Workouts,
            2 => Self::Charts,
            3 => Self::Exercises,
            4 => Self::Weight,
            5 => Self::Statistics,
            _ => Self::Sets,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DateTarget {
    Entry,
    ChartFrom,
    ChartTo,
    WeightDate,
    WeightFrom,
    WeightTo,
    FilterFrom,
    FilterTo,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ChartAxis {
    Sample,
    Day,
    Year,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ChartKind {
    Standard,
    Sets,
    Kcal,
    CompareLast,
    CompareSame,
}

impl ChartKind {
    fn label(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Sets => "Show Sets Chart",
            Self::Kcal => "Kcal",
            Self::CompareLast => "Compare last months",
            Self::CompareSame => "Compare same months",
        }
    }

    fn all() -> [Self; 5] {
        [
            Self::Standard,
            Self::Sets,
            Self::Kcal,
            Self::CompareLast,
            Self::CompareSame,
        ]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WeightChartKind {
    Weight,
    CompareLast,
    CompareSame,
}

impl WeightChartKind {
    fn label(self) -> &'static str {
        match self {
            Self::Weight => "Weight",
            Self::CompareLast => "Compare last months",
            Self::CompareSame => "Compare same months",
        }
    }

    fn all() -> [Self; 3] {
        [Self::Weight, Self::CompareLast, Self::CompareSame]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StatsMode {
    Records,
    LastExercises,
    CheckSteps,
    Goals,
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
}

impl Palette {
    fn from_dark(dark: bool) -> Self {
        if dark {
            Self {
                window_bg: hexa(0x20_20_20, 0.40),
                titlebar_bg: hexa(0x1C_1C_1C, 0.0),
                tile_bg: hexa(0x2A_2A_2A, 0.72),
                border: hexa(0xFF_FF_FF, 0.08),
                text: hexa(0xFF_FF_FF, 0.94),
                text_secondary: hexa(0xFF_FF_FF, 0.70),
                accent: hexa(0x8F_BB_E0, 1.0),
                selection: hexa(0x3A_78_BC, 0.28),
                hover: hexa(0xFF_FF_FF, 0.06),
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
            }
        }
    }
}

fn hexa(hex: u32, a: f32) -> Hsla {
    let mut c = rgb(hex);
    c.a = a;
    c.into()
}

fn px_f32(value: Pixels) -> f32 {
    value.into()
}

fn format_last(date: &str) -> String {
    if let Some(parsed) = CivilDate::parse(date.get(..10).unwrap_or(date)) {
        format!(
            "{} {:02}, {}",
            MONTHS_SHORT[(parsed.month as usize).saturating_sub(1)],
            parsed.day,
            parsed.year
        )
    } else {
        date.to_string()
    }
}

fn month_banner(month_key: &str, current_month: &str) -> String {
    let mut parts = month_key.split('-');
    let year = parts.next().unwrap_or("");
    let month = parts
        .next()
        .and_then(|m| m.parse::<usize>().ok())
        .unwrap_or(0);
    let label = if (1..=12).contains(&month) {
        format!("{} {year}", MONTHS_FULL[month - 1])
    } else {
        month_key.to_string()
    };
    if month_key == current_month {
        format!("Current month · {label}")
    } else {
        label
    }
}

fn format_weight_stat(value: f64) -> String {
    if (value - value.round()).abs() < 0.05 {
        format!("{:.0}", value.round())
    } else {
        format!("{value:.1}")
    }
}

fn sets_label(count: usize) -> String {
    if count == 1 {
        "1 set".into()
    } else {
        format!("{count} sets")
    }
}

fn format_goal(target: f64, current_month: f64, today_progress: f64, today: CivilDate) -> String {
    if target <= 0.0 {
        return String::new();
    }
    let days_in = days_in_month(today.year, today.month);
    let remaining_days = days_in.saturating_sub(today.day) + 1;
    let progress_without_today = current_month - today_progress;
    let remaining_to_goal = target - progress_without_today;
    if remaining_days > 0 && remaining_to_goal > 0.0 {
        let daily = (remaining_to_goal / remaining_days as f64).ceil();
        let remaining_for_today = daily - today_progress;
        if remaining_for_today > 0.0 {
            return format!("(+{})", remaining_for_today as i64);
        }
        return format!("✅ ({})", today_progress as i64);
    }
    if remaining_to_goal <= 0.0 {
        return format!("✅ ({})", today_progress as i64);
    }
    String::new()
}

fn is_seconds_unit(unit: &str) -> bool {
    matches!(
        unit.trim().to_ascii_lowercase().as_str(),
        "sec" | "second" | "seconds" | "secs" | "s"
    )
}

fn split_seconds(total: i64) -> (i64, i64) {
    let total = total.max(0);
    (total / 60, total % 60)
}

fn format_timer(seconds: i32) -> String {
    let seconds = seconds.max(0);
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

struct RecordHit {
    is_all_time: bool,
    current: f64,
    previous: f64,
    type_name: String,
}

fn record_text(exercise: &str, hit: &RecordHit, unit: &str) -> (String, String) {
    let unit_text = if unit.trim().is_empty() {
        String::new()
    } else {
        format!(" {unit}")
    };
    let exercise_display = if hit.type_name.trim().is_empty() {
        exercise.to_string()
    } else {
        format!("{exercise} ({})", hit.type_name)
    };
    let kind = if hit.is_all_time {
        "ALL-TIME"
    } else {
        "YEARLY"
    };
    let title = "NEW RECORD!".to_string();
    let text = if hit.previous == 0.0 {
        format!(
            "Congratulations! You've set your FIRST {kind} RECORD!\n\nExercise: {exercise_display}\nFirst Record: {}{unit_text}",
            hit.current
        )
    } else {
        format!(
            "Congratulations! You've set a new {kind} RECORD!\n\nExercise: {exercise_display}\nNew Record: {}{unit_text}\nPrevious Best: {}{unit_text}\nImprovement: +{}{unit_text}",
            hit.current,
            hit.previous,
            hit.current - hit.previous
        )
    };
    (title, text)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TimerPhase {
    Idle,
    Countdown,
    Running,
    Paused,
    Finished,
}

#[derive(Clone)]
enum PendingSave {
    Sets {
        date: String,
        rows: Vec<(String, String, String)>,
    },
    Workout {
        title: String,
        gender: String,
        duration: i64,
        date: String,
        rows: Vec<(String, String, String)>,
    },
}

fn find_duplicate_exercise(
    rows: &[Exercise],
    name: &str,
    name_local: &str,
    exclude_id: Option<i64>,
) -> Option<(String, String)> {
    let name = name.trim();
    let name_local = name_local.trim();
    rows.iter().find_map(|row| {
        if exclude_id == Some(row.id) {
            return None;
        }
        let english_hit = !name.is_empty()
            && (row.name.eq_ignore_ascii_case(name) || row.name_local.eq_ignore_ascii_case(name));
        let local_hit = !name_local.is_empty()
            && (row.name.eq_ignore_ascii_case(name_local)
                || row.name_local.eq_ignore_ascii_case(name_local));
        if english_hit || local_hit {
            Some((row.name.clone(), row.name_local.clone()))
        } else {
            None
        }
    })
}

fn exercise_label(name: &str, favorite: bool, extra: &str, dumbbell: bool) -> String {
    let mut prefixes = String::new();
    if favorite {
        prefixes.push_str("⭐ ");
    }
    if dumbbell {
        prefixes.push_str("🏋️ ");
    }
    if extra.is_empty() {
        format!("{prefixes}{name}")
    } else {
        format!("{prefixes}{name} {extra}")
    }
}

fn decorate_record_date(date: &str, today: CivilDate) -> String {
    let Some(parsed) = CivilDate::parse(date.get(..10).unwrap_or(date)) else {
        return date.to_string();
    };
    if parsed == today {
        return format!("{date} ← 🏆TODAY 📅");
    }
    if parsed == today.add_days(-1) {
        return format!("{date} ← 🏆YESTERDAY 📅");
    }
    if parsed.add_days(30).format() >= today.format() {
        return format!("{date} ← 🏆LAST 30 DAYS 📅");
    }
    if parsed.add_days(365).format() >= today.format() {
        return format!("{date} ← 🏆LAST 365 DAYS 📅");
    }
    date.to_string()
}

/// Measured preview slot, or `fallback` until the first layout pass.
fn preview_slot_size(slot: &Cell<(f32, f32)>, fallback: (f32, f32)) -> (f32, f32) {
    let (width, height) = slot.get();
    if width >= 1.0 && height >= 1.0 {
        (width, height)
    } else {
        fallback
    }
}

/// Store laid-out preview bounds. Returns whether the size changed.
fn store_preview_slot(slot: &Cell<(f32, f32)>, bounds: Bounds<Pixels>) -> bool {
    let next = (px_f32(bounds.size.width), px_f32(bounds.size.height));
    let prev = slot.get();
    if (prev.0 - next.0).abs() > 0.5 || (prev.1 - next.1).abs() > 0.5 {
        slot.set(next);
        true
    } else {
        false
    }
}

fn catalog_list_state() -> ListState {
    ListState::new(0, ListAlignment::Top, px(480.)).with_uniform_item_height(px(CATALOG_ROW_H))
}

fn sync_catalog_list(state: &ListState, count: usize) {
    if state.item_count() != count {
        state.reset_with_uniform_height(count, px(CATALOG_ROW_H));
    }
}

fn catalog_header(p: &Palette, columns: &[(&str, f32)]) -> impl IntoElement {
    let mut row = h_flex()
        .w_full()
        .px_2()
        .text_xs()
        .text_color(p.text_secondary);
    for (label, width) in columns {
        let cell = div().child((*label).to_string());
        row = if *width <= 0. {
            row.child(cell.flex_1())
        } else {
            row.child(cell.w(px(*width)))
        };
    }
    row
}

/// Fit a preview into a slot with absolute pixel bounds and aspect-preserving contain.
///
/// GPUI `img` fills in a missing axis from the bitmap aspect ratio, so percentage
/// sizes can grow past the slot. Absolute width and height keep the paint box fixed.
fn fitted_preview_image(
    image: Arc<RenderImage>,
    id: Option<&'static str>,
    slot: (f32, f32),
) -> AnyElement {
    let width = slot.0.max(1.0);
    let height = slot.1.max(1.0);
    match id {
        Some(id) => img(image)
            .id(id)
            .w(px(width))
            .h(px(height))
            .object_fit(ObjectFit::Contain)
            .into_any_element(),
        None => img(image)
            .w(px(width))
            .h(px(height))
            .object_fit(ObjectFit::Contain)
            .into_any_element(),
    }
}

struct ExercisePicker {
    multi: bool,
    names: Vec<String>,
    selected: Vec<String>,
    hover: Option<String>,
    filter: Entity<InputState>,
    list: ListState,
}

struct FitnessView {
    caption_icon: PathBuf,
    project_root: PathBuf,
    dark: bool,
    presentation_mode: bool,
    presentation_db: Option<PathBuf>,
    show_all_records: bool,
    session_active: bool,
    lightbox: Option<String>,
    lightbox_value: Entity<InputState>,
    lightbox_minutes: Entity<InputState>,
    lightbox_seconds: Entity<InputState>,
    count_minutes: Entity<InputState>,
    count_seconds: Entity<InputState>,
    cell_input: Entity<InputState>,
    cell_edit: Option<(i64, usize)>,
    timer_phase: TimerPhase,
    timer_seconds: i32,
    timer_target: Option<i32>,
    timer_loop: bool,
    pending_save: Option<PendingSave>,
    exercise_picker: Option<ExercisePicker>,
    page: Page,
    db: Option<FitnessDb>,
    img_dir: PathBuf,
    thumbs: RefCell<ThumbCache>,
    animations: RefCell<ThumbCache>,
    animation_pending: RefCell<HashSet<String>>,
    status: String,
    exercises: Vec<Exercise>,
    types: Vec<ExerciseType>,
    sets_names: Vec<String>,
    chart_names: Vec<String>,
    process: Vec<ProcessRow>,
    process_limit: i64,
    process_has_more: bool,
    workouts: Vec<WorkoutRow>,
    workout_items: Vec<WorkoutItem>,
    weights: Vec<WeightRow>,
    stats_records: Vec<(StatRecord, Option<StatRecord>)>,
    last_exercises: Vec<LastExercise>,
    steps_rows: Vec<(String, String, String)>,
    goal_rows: Vec<Vec<String>>,
    goal_labels: HashMap<String, String>,
    last_dates: HashMap<String, String>,
    favorites: HashSet<String>,
    dumbbells: HashSet<String>,
    selected_exercise: Option<String>,
    selected_type: Option<String>,
    selected_process: Option<i64>,
    selected_workout: Option<i64>,
    selected_workout_item: Option<i64>,
    selected_weight: Option<i64>,
    chart_exercise: Option<String>,
    chart_type: Option<String>,
    chart_kind: ChartKind,
    chart_period: usize,
    chart_max_not_sum: bool,
    compare_months: i64,
    chart_series: Vec<(String, Vec<(String, f64)>)>,
    chart_title: String,
    chart_info: String,
    weight_kind: WeightChartKind,
    weight_series: Vec<(String, Vec<(String, f64)>)>,
    stats_mode: StatsMode,
    sets_today: i64,
    count_input: Entity<InputState>,
    date_input: Entity<InputState>,
    exercise_filter: Entity<InputState>,
    process_search: Entity<InputState>,
    chart_from: Entity<InputState>,
    chart_to: Entity<InputState>,
    compare_input: Entity<InputState>,
    weight_value: Entity<InputState>,
    weight_date: Entity<InputState>,
    weight_from: Entity<InputState>,
    weight_to: Entity<InputState>,
    record_count: Entity<InputState>,
    new_exercise: Entity<InputState>,
    new_type: Entity<InputState>,
    type_select: Entity<SelectState<SearchableVec<String>>>,
    filter_exercise: Entity<SelectState<SearchableVec<String>>>,
    filter_type: Entity<SelectState<SearchableVec<String>>>,
    chart_period_select: Entity<SelectState<SearchableVec<String>>>,
    records_exercise: Entity<SelectState<SearchableVec<String>>>,
    filter_from: Entity<InputState>,
    filter_to: Entity<InputState>,
    process_filter_open: bool,
    process_date_filter: bool,
    filter_from_date: CivilDate,
    filter_to_date: CivilDate,
    entry_date: CivilDate,
    chart_from_date: CivilDate,
    chart_to_date: CivilDate,
    weight_date_value: CivilDate,
    weight_from_date: CivilDate,
    weight_to_date: CivilDate,
    date_popup: Option<DateTarget>,
    date_bounds: Bounds<Pixels>,
    preview_main_slot: Cell<(f32, f32)>,
    preview_stats_slot: Cell<(f32, f32)>,
    preview_lightbox_slot: Cell<(f32, f32)>,
    cal: SoftCalendarModel,
    process_items: Vec<ProcessItem>,
    process_list: ListState,
    process_loading_more: bool,
    process_autoload: Cell<bool>,
    sets_ex_list: ListState,
    chart_ex_list: ListState,
    exercises_list: ListState,
    types_list: ListState,
    workouts_scroll: ScrollHandle,
    workout_items_scroll: ScrollHandle,
    weight_scroll: ScrollHandle,
    stats_scroll: ScrollHandle,
    chart_types_scroll: ScrollHandle,
    form_w: f32,
    exercises_w: f32,
    charts_w: f32,
    catalog_w: f32,
    split_drag: Option<crate::splitter::Drag>,
    _f1_help: Subscription,
    _keys: Subscription,
    _picker_filter: Option<Subscription>,
}

#[derive(Clone)]
enum ProcessItem {
    Month { label: String, count: usize },
    Day { day: String, count: usize },
    Set { index: usize },
}

impl FitnessView {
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
        crate::fonts::apply_ui_font(cx);

        let today = CivilDate::today();
        let month_ago = today.add_months(-1);
        let count_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("30")
                .step(1.)
                .min(0.)
                .max(1_000_000.)
        });
        let count_minutes = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("0")
                .step(1.)
                .min(0.)
        });
        let count_seconds = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("30")
                .step(1.)
                .min(0.)
                .max(59.)
        });
        let lightbox_value = cx.new(|cx| InputState::new(window, cx).default_value("1"));
        let lightbox_minutes = cx.new(|cx| InputState::new(window, cx).default_value("0"));
        let lightbox_seconds = cx.new(|cx| InputState::new(window, cx).default_value("0"));
        let cell_input = cx.new(|cx| InputState::new(window, cx));
        let date_input = cx.new(|cx| InputState::new(window, cx).default_value(today.format()));
        let exercise_filter =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter exercises…"));
        let process_search = cx.new(|cx| InputState::new(window, cx).placeholder("Search sets…"));
        let filter_from =
            cx.new(|cx| InputState::new(window, cx).default_value(month_ago.format()));
        let filter_to = cx.new(|cx| InputState::new(window, cx).default_value(today.format()));
        let chart_from = cx.new(|cx| InputState::new(window, cx).default_value(month_ago.format()));
        let chart_to = cx.new(|cx| InputState::new(window, cx).default_value(today.format()));
        let compare_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("12")
                .step(1.)
                .min(1.)
        });
        let weight_value = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("89.00")
                .step(0.1)
                .min(0.)
                .max(300.)
        });
        let weight_date = cx.new(|cx| InputState::new(window, cx).default_value(today.format()));
        let weight_from =
            cx.new(|cx| InputState::new(window, cx).default_value(month_ago.format()));
        let weight_to = cx.new(|cx| InputState::new(window, cx).default_value(today.format()));
        let record_count = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("5")
                .step(1.)
                .min(1.)
                .max(100.)
        });
        let new_exercise = cx.new(|cx| InputState::new(window, cx).placeholder("Exercise"));
        let new_type = cx.new(|cx| InputState::new(window, cx).placeholder("Exercise type"));
        let type_select = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(vec!["—".to_string()]),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        let filter_exercise = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(vec!["All exercises".to_string()]),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        let filter_type = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(vec!["All types".to_string()]),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        let chart_period_select = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(vec![
                    "Days".to_string(),
                    "Months".to_string(),
                    "Years".to_string(),
                ]),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        let records_exercise = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(vec!["All exercises".to_string()]),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });

        cx.subscribe(&exercise_filter, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })
        .detach();
        cx.subscribe(&process_search, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.reload_process(cx);
            }
        })
        .detach();
        cx.subscribe_in(&count_input, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.add_set(window, cx);
            }
        })
        .detach();

        let db_path = resolve_fitness_db_path(&project_root);
        let img_dir = fitness_img_dir(&db_path);
        let process_limit = resolve_initial_count(&project_root);
        let (db, status) = match FitnessDb::open(db_path, &project_root) {
            Ok(db) => {
                let status = format!("Opened {}", db.path.display());
                (Some(db), status)
            }
            Err(err) => (None, format!("Database: {err:#}")),
        };

        let mut view = Self {
            caption_icon,
            project_root: project_root.clone(),
            dark,
            presentation_mode: false,
            presentation_db: None,
            show_all_records: false,
            session_active: false,
            lightbox: None,
            exercise_picker: None,
            page: Page::Sets,
            db,
            img_dir,
            thumbs: RefCell::new(HashMap::new()),
            animations: RefCell::new(HashMap::new()),
            animation_pending: RefCell::new(HashSet::new()),
            status,
            exercises: Vec::new(),
            types: Vec::new(),
            sets_names: Vec::new(),
            chart_names: Vec::new(),
            process: Vec::new(),
            process_items: Vec::new(),
            process_list: crate::table_list::new_state(),
            process_loading_more: false,
            process_autoload: Cell::new(false),
            sets_ex_list: crate::table_list::new_state(),
            chart_ex_list: crate::table_list::new_state(),
            exercises_list: catalog_list_state(),
            types_list: catalog_list_state(),
            process_limit,
            process_has_more: false,
            workouts: Vec::new(),
            workout_items: Vec::new(),
            weights: Vec::new(),
            stats_records: Vec::new(),
            last_exercises: Vec::new(),
            steps_rows: Vec::new(),
            goal_rows: Vec::new(),
            goal_labels: HashMap::new(),
            last_dates: HashMap::new(),
            favorites: HashSet::new(),
            dumbbells: HashSet::new(),
            selected_exercise: None,
            selected_type: None,
            selected_process: None,
            selected_workout: None,
            selected_workout_item: None,
            selected_weight: None,
            chart_exercise: None,
            chart_type: None,
            chart_kind: ChartKind::CompareLast,
            chart_period: 0,
            chart_max_not_sum: false,
            compare_months: 12,
            chart_series: Vec::new(),
            chart_title: String::new(),
            chart_info: String::new(),
            weight_kind: WeightChartKind::Weight,
            weight_series: Vec::new(),
            stats_mode: StatsMode::Records,
            sets_today: 0,
            count_input,
            count_minutes,
            count_seconds,
            lightbox_value,
            lightbox_minutes,
            lightbox_seconds,
            cell_input,
            cell_edit: None,
            timer_phase: TimerPhase::Idle,
            timer_seconds: 3,
            timer_target: None,
            timer_loop: false,
            pending_save: None,
            date_input,
            exercise_filter,
            process_search,
            chart_from,
            chart_to,
            compare_input,
            weight_value,
            weight_date,
            weight_from,
            weight_to,
            record_count,
            new_exercise,
            new_type,
            type_select,
            filter_exercise,
            filter_type,
            chart_period_select,
            records_exercise,
            filter_from,
            filter_to,
            process_filter_open: false,
            process_date_filter: false,
            filter_from_date: month_ago,
            filter_to_date: today,
            entry_date: today,
            chart_from_date: month_ago,
            chart_to_date: today,
            weight_date_value: today,
            weight_from_date: month_ago,
            weight_to_date: today,
            date_popup: None,
            date_bounds: Bounds::default(),
            preview_main_slot: Cell::new((0.0, 0.0)),
            preview_stats_slot: Cell::new((0.0, 0.0)),
            preview_lightbox_slot: Cell::new((0.0, 0.0)),
            cal: SoftCalendarModel::from_date(today),
            workouts_scroll: ScrollHandle::new(),
            workout_items_scroll: ScrollHandle::new(),
            weight_scroll: ScrollHandle::new(),
            stats_scroll: ScrollHandle::new(),
            chart_types_scroll: ScrollHandle::new(),
            form_w: crate::splitter::load_sizes(
                &project_root,
                "fitness_sets_splitter_sizes_v1",
                &[320., 340., 908.],
            )[0],
            exercises_w: crate::splitter::load_sizes(
                &project_root,
                "fitness_sets_splitter_sizes_v1",
                &[320., 340., 908.],
            )[1],
            charts_w: crate::splitter::load_sizes(
                &project_root,
                "fitness_charts_splitter_sizes_v1",
                &[320., 1248.],
            )[0],
            catalog_w: crate::splitter::load_sizes(
                &project_root,
                "fitness_exercises_splitter_sizes_v2",
                &[640., 640.],
            )[0],
            split_drag: None,
            _picker_filter: None,
            _f1_help: crate::app_menu::bind_f1_shortcuts(
                cx,
                window,
                "Fitness tracker",
                crate::app_menu::tracker_shortcuts(&[
                    (
                        "Workouts",
                        "Delete",
                        "Remove selected items in the workout sets table",
                    ),
                    (
                        "Lightbox",
                        "Space",
                        "Start or pause the timer in the exercise lightbox",
                    ),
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
                    if this.lightbox.is_some() && key == "space" {
                        if !this.any_form_input_focused(window, cx) {
                            this.toggle_lightbox_timer(cx);
                            window.refresh();
                        }
                        return;
                    }
                    if this.cell_edit.is_some() && key == "escape" {
                        this.cell_edit = None;
                        cx.notify();
                        return;
                    }
                    if this.cell_edit.is_some() && key == "enter" {
                        this.commit_process_edit(window, cx);
                        return;
                    }
                    if this.exercise_picker.is_some() {
                        if key == "escape" {
                            this.close_exercise_picker(cx);
                            window.refresh();
                        } else if key == "enter" {
                            this.accept_exercise_picker(window, cx);
                            window.refresh();
                        }
                        return;
                    }
                    if key == "c" && mods.control && !mods.alt && !mods.shift {
                        if this.any_form_input_focused(window, cx) {
                            return;
                        }
                        this.copy_selected_process(cx);
                        return;
                    }
                    if key == "delete" || key == "backspace" {
                        if this.any_form_input_focused(window, cx) {
                            return;
                        }
                        if this.page == Page::Workouts {
                            this.confirm_remove_workout_item(window, cx);
                        } else {
                            this.delete_selected_process(window, cx);
                        }
                    }
                })
            },
        };
        view.bind_process_scroll(cx);
        view.reload_all(window, cx);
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
        match (drag.key, drag.handle) {
            (0, 0) => {
                let max =
                    viewport - 24. - self.exercises_w - crate::splitter::HANDLE_PX * 2. - 400.;
                self.form_w = crate::splitter::clamp_size(next, 280., max);
            }
            (0, 1) => {
                let max = viewport - 24. - self.form_w - crate::splitter::HANDLE_PX * 2. - 400.;
                self.exercises_w = crate::splitter::clamp_size(next, 280., max);
            }
            (1, 0) => self.charts_w = crate::splitter::clamp_size(next, 280., viewport - 420.),
            (2, 0) => self.catalog_w = crate::splitter::clamp_size(next, 280., viewport - 320.),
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
            0 => {
                let table = (viewport - 24. - self.form_w - self.exercises_w - 16.).max(400.);
                crate::splitter::save_sizes(
                    &self.project_root,
                    "fitness_sets_splitter_sizes_v1",
                    &[self.form_w, self.exercises_w, table],
                );
            }
            1 => crate::splitter::save_sizes(
                &self.project_root,
                "fitness_charts_splitter_sizes_v1",
                &[self.charts_w, (viewport - self.charts_w - 32.).max(400.)],
            ),
            2 => crate::splitter::save_sizes(
                &self.project_root,
                "fitness_exercises_splitter_sizes_v2",
                &[self.catalog_w, (viewport - self.catalog_w - 32.).max(280.)],
            ),
            _ => {}
        }
        cx.notify();
    }

    fn parse_f64(text: &str) -> f64 {
        text.trim().replace(',', ".").parse().unwrap_or(0.0)
    }

    fn selected_text(select: &Entity<SelectState<SearchableVec<String>>>, cx: &App) -> String {
        select
            .read(cx)
            .selected_value()
            .cloned()
            .unwrap_or_default()
    }

    fn reload_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        match db.exercises() {
            Ok(items) => {
                self.favorites = items
                    .iter()
                    .filter(|e| e.is_favorite)
                    .map(|e| e.name.clone())
                    .collect();
                self.exercises = items;
            }
            Err(err) => self.status = format!("Exercises: {err:#}"),
        }
        self.types = db.all_types().unwrap_or_default();
        self.sets_names = db.exercises_by_frequency(500).unwrap_or_default();
        self.chart_names = db.exercises_by_last_execution().unwrap_or_default();
        self.last_dates = db.last_dates().unwrap_or_default();
        self.dumbbells = db.dumbbell_names().unwrap_or_default();
        self.workouts = db.workouts().unwrap_or_default();
        self.weights = db.weights().unwrap_or_default();
        self.sets_today = db.sets_today(&CivilDate::today().format()).unwrap_or(0);
        self.refresh_goals();
        if self.selected_exercise.is_none() {
            if let Some(name) = self.sets_names.first().cloned() {
                self.apply_exercise(&name, window, cx);
            }
        }
        if self.chart_exercise.is_none() {
            self.chart_exercise = self.chart_names.first().cloned();
        }
        if self.selected_workout.is_none() {
            self.selected_workout = self.workouts.first().map(|w| w.id);
        }
        self.reload_filter_selects(window, cx);
        self.reload_process(cx);
        self.reload_workout_items();
        self.reload_chart(cx);
        self.reload_weight_chart(window, cx);
        self.reload_statistics(cx);
        self.update_status(cx);
        cx.notify();
    }

    fn refresh_goals(&mut self) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let today = CivilDate::today();
        let mut month = today;
        let mut keys = Vec::new();
        for _ in 0..self.compare_months.max(1) {
            keys.push(format!("{:04}-{:02}", month.year, month.month));
            month = month.add_months(-1);
        }
        let date_from = format!("{}-01", keys.last().cloned().unwrap_or_default());
        let date_to = today.format();
        let monthly = db.monthly_totals(&date_from, &date_to).unwrap_or_default();
        let today_totals = db.totals_on(&date_to).unwrap_or_default();
        let current_month = keys.first().cloned().unwrap_or_default();
        let allowed: HashSet<String> = keys.into_iter().collect();
        let mut max_by: HashMap<String, f64> = HashMap::new();
        let mut current_by: HashMap<String, f64> = HashMap::new();
        for (name, key, total) in monthly {
            if !allowed.contains(&key) {
                continue;
            }
            max_by
                .entry(name.clone())
                .and_modify(|v| *v = v.max(total))
                .or_insert(total);
            if key == current_month {
                current_by.insert(name, total);
            }
        }
        self.goal_labels.clear();
        for (name, target) in max_by {
            let label = format_goal(
                target,
                current_by.get(&name).copied().unwrap_or(0.0),
                today_totals.get(&name).copied().unwrap_or(0.0),
                today,
            );
            if !label.is_empty() {
                self.goal_labels.insert(name, label);
            }
        }
    }

    fn exercise_goal_info(&self, name: &str) -> String {
        let Some(db) = self.db.as_ref() else {
            return String::new();
        };
        if name.is_empty() {
            return String::new();
        }
        let today = CivilDate::today();
        let count = self.compare_months.max(1);
        let mut month = today;
        let mut keys = Vec::new();
        for _ in 0..count {
            keys.push(format!("{:04}-{:02}", month.year, month.month));
            month = month.add_months(-1);
        }
        let date_from = format!("{}-01", keys.last().cloned().unwrap_or_default());
        let date_to = today.format();
        let monthly = db.monthly_totals(&date_from, &date_to).unwrap_or_default();
        let today_progress = db
            .totals_on(&date_to)
            .unwrap_or_default()
            .get(name)
            .copied()
            .unwrap_or(0.0);
        let current_key = keys.first().cloned().unwrap_or_default();
        let last_key = keys.get(1).cloned().unwrap_or_default();
        let mut current = 0.0;
        let mut last_month = 0.0;
        let mut max_value: f64 = 0.0;
        let mut max_month_index = 0usize;
        for (exercise, key, total) in monthly {
            if exercise != name {
                continue;
            }
            if let Some(index) = keys.iter().position(|item| item == &key) {
                if total > max_value {
                    max_value = total;
                    max_month_index = index;
                }
            }
            if key == current_key {
                current = total;
            }
            if key == last_key {
                last_month = total;
            }
        }
        let unit = self
            .exercises
            .iter()
            .find(|exercise| exercise.name == name)
            .map(|exercise| exercise.unit.as_str())
            .unwrap_or("");
        let unit_text = if unit.is_empty() {
            String::new()
        } else {
            format!(" {unit}")
        };
        let remaining_days = days_in_month(today.year, today.month).saturating_sub(today.day);
        let including_today = remaining_days + 1;
        let mut primary = format!(
            "Exercise goals · Current: {}{unit_text} · Max ({count} mo): {}{unit_text}",
            current as i64, max_value as i64
        );
        if last_month > 0.0 && max_month_index != 1 {
            primary.push_str(&format!(" · Last month: {}{unit_text}", last_month as i64));
        }
        let mut details = Vec::new();
        if last_month > 0.0 && max_month_index != 1 {
            let remaining_to_last = last_month - current;
            if remaining_to_last > 0.0 {
                details.push(format!(
                    "To last month: {}{unit_text}",
                    remaining_to_last as i64
                ));
                if remaining_days > 0 {
                    let daily = (remaining_to_last / f64::from(remaining_days)).ceil() as i64;
                    details.push(format!(
                        "Per day (last month, {remaining_days} left): {daily}{unit_text}"
                    ));
                }
            } else {
                details.push("Last month goal reached".into());
            }
        }
        let remaining_to_max = max_value - current;
        if remaining_to_max > 0.0 {
            details.push(format!("To max: {}{unit_text}", remaining_to_max as i64));
            if including_today > 0 {
                let daily = (remaining_to_max / f64::from(including_today)).ceil() as i64;
                details.push(format!(
                    "Per day incl. today ({including_today}d): {daily}{unit_text}"
                ));
                let still = daily as f64 - today_progress;
                if still > 0.0 {
                    details.push(format!("Still today: {}{unit_text}", still as i64));
                } else {
                    details.push(format!("Today done ({}{unit_text})", today_progress as i64));
                }
            }
            if remaining_days > 0 {
                let daily = (remaining_to_max / f64::from(remaining_days)).ceil() as i64;
                details.push(format!(
                    "Per day for max ({remaining_days} left): {daily}{unit_text}"
                ));
            } else {
                details.push("Month ending — reach max today".into());
            }
        } else if max_value > 0.0 {
            details.push("Max goal reached".into());
        }
        if details.is_empty() {
            primary
        } else {
            format!("{primary} · {}", details.join(" · "))
        }
    }

    fn reload_filter_selects(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut exercises = vec!["All exercises".to_string()];
        exercises.extend(self.sets_names.iter().cloned());
        let mut types = vec!["All types".to_string()];
        let mut seen = HashSet::new();
        for ty in &self.types {
            if seen.insert(ty.name.clone()) {
                types.push(ty.name.clone());
            }
        }
        self.filter_exercise = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(exercises.clone()),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        self.filter_type = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(types),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        let records_index = self
            .selected_exercise
            .as_ref()
            .and_then(|name| exercises.iter().position(|item| item == name))
            .unwrap_or(0);
        self.records_exercise = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(exercises),
                Some(IndexPath::new(records_index)),
                window,
                cx,
            )
        });
    }

    fn apply_exercise(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.selected_exercise = Some(name.to_string());
        let types = self
            .exercises
            .iter()
            .find(|e| e.name == name)
            .and_then(|ex| self.db.as_ref().and_then(|db| db.types_for(ex.id).ok()))
            .unwrap_or_default();
        let mut labels: Vec<String> = types.iter().map(|t| t.name.clone()).collect();
        if labels.is_empty() {
            labels.push(String::new());
        }
        self.selected_type = types.first().map(|t| t.name.clone());
        self.type_select = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(labels),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        if let Some(ex) = self.exercises.iter().find(|e| e.name == name) {
            if let Some(db) = self.db.as_ref() {
                if let Ok(Some((_, value, _))) = db.last_record(ex.id) {
                    self.count_input.update(cx, |input, cx| {
                        input.set_value(value.clone(), window, cx);
                    });
                    if is_seconds_unit(&ex.unit) {
                        let total = value.trim().parse::<f64>().unwrap_or(0.0).round() as i64;
                        let (minutes, seconds) = split_seconds(total);
                        self.count_minutes.update(cx, |input, cx| {
                            input.set_value(minutes.to_string(), window, cx);
                        });
                        self.count_seconds.update(cx, |input, cx| {
                            input.set_value(seconds.to_string(), window, cx);
                        });
                    }
                } else if is_seconds_unit(&ex.unit) {
                    self.count_minutes.update(cx, |input, cx| {
                        input.set_value("0", window, cx);
                    });
                    self.count_seconds.update(cx, |input, cx| {
                        input.set_value("0", window, cx);
                    });
                }
            }
        }
        if let Some(index) = self
            .sets_names
            .iter()
            .position(|item| item == name)
            .map(|i| i + 1)
        {
            let mut names = vec!["All exercises".to_string()];
            names.extend(self.sets_names.iter().cloned());
            self.records_exercise = cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(names),
                    Some(IndexPath::new(index)),
                    window,
                    cx,
                )
            });
        }
        self.reload_statistics(cx);
        self.update_status(cx);
        cx.notify();
    }

    fn bind_process_scroll(&self, cx: &mut Context<Self>) {
        let entity = cx.entity().downgrade();
        self.process_list.set_scroll_handler(move |event, _, cx| {
            if !crate::table_list::near_end(event.visible_range.end, event.count, event.is_scrolled)
            {
                return;
            }
            let _ = entity.update(cx, |this, cx| this.load_more_process(cx));
        });
    }

    fn request_process_autoload(&self, window: &Window, cx: &mut Context<Self>) {
        if !self.process_has_more
            || self.process_loading_more
            || self.process_autoload.get()
            || !crate::table_list::near_bottom(&self.process_list)
        {
            return;
        }
        self.process_autoload.set(true);
        cx.defer_in(window, |this, _, cx| {
            this.process_autoload.set(false);
            if crate::table_list::near_bottom(&this.process_list) {
                this.load_more_process(cx);
            }
        });
    }

    fn load_more_process(&mut self, cx: &mut Context<Self>) {
        if !self.process_has_more || self.process_loading_more {
            return;
        }
        self.process_loading_more = true;
        self.process_limit += LOAD_MORE;
        self.reload_process_with(cx, true);
        self.process_loading_more = false;
    }

    fn reload_process(&mut self, cx: &mut Context<Self>) {
        self.reload_process_with(cx, false);
    }

    fn reload_process_with(&mut self, cx: &mut Context<Self>, append: bool) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let exercise = Self::selected_text(&self.filter_exercise, cx);
        let type_name = Self::selected_text(&self.filter_type, cx);
        let search = self.process_search.read(cx).value().to_string();
        let from = self
            .process_date_filter
            .then(|| self.filter_from_date.format());
        let to = self
            .process_date_filter
            .then(|| self.filter_to_date.format());
        let previous_items = self.process_items.len();
        match db.process_page(
            Some(exercise.as_str()),
            Some(type_name.as_str()),
            &search,
            from.as_deref(),
            to.as_deref(),
            if self.show_all_records {
                1_000_000
            } else {
                self.process_limit
            },
        ) {
            Ok(rows) => {
                self.process_has_more =
                    !self.show_all_records && rows.len() as i64 >= self.process_limit;
                self.process = rows;
            }
            Err(err) => self.status = format!("Sets: {err:#}"),
        }
        self.rebuild_process_items();
        if append {
            crate::table_list::append(&self.process_list, previous_items, self.process_items.len());
        } else {
            crate::table_list::reset(&self.process_list, self.process_items.len());
        }
        self.update_status(cx);
        cx.notify();
    }

    fn rebuild_process_items(&mut self) {
        self.process_items.clear();
        let current_month = {
            let today = CivilDate::today();
            format!("{:04}-{:02}", today.year, today.month)
        };
        let mut month_counts: HashMap<String, usize> = HashMap::new();
        let mut day_counts: HashMap<String, usize> = HashMap::new();
        for row in &self.process {
            let day = row.day().to_string();
            let month = day.get(..7).unwrap_or("").to_string();
            *month_counts.entry(month).or_insert(0) += 1;
            *day_counts.entry(day).or_insert(0) += 1;
        }
        let mut last_month = String::new();
        let mut last_day = String::new();
        for (index, row) in self.process.iter().enumerate() {
            let day = row.day().to_string();
            let month = day.get(..7).unwrap_or("").to_string();
            if month != last_month {
                last_month = month.clone();
                last_day.clear();
                self.process_items.push(ProcessItem::Month {
                    label: month_banner(&month, &current_month),
                    count: month_counts.get(&month).copied().unwrap_or(0),
                });
            }
            if day != last_day {
                last_day = day.clone();
                self.process_items.push(ProcessItem::Day {
                    day: day.clone(),
                    count: day_counts.get(&day).copied().unwrap_or(0),
                });
            }
            self.process_items.push(ProcessItem::Set { index });
        }
    }

    fn reload_workout_items(&mut self) {
        self.workout_items.clear();
        let Some(id) = self.selected_workout else {
            return;
        };
        if let Some(db) = self.db.as_ref() {
            self.workout_items = db.workout_items(id).unwrap_or_default();
        }
    }

    fn reload_chart(&mut self, cx: &App) {
        self.compare_months = Self::parse_f64(&self.compare_input.read(cx).value()).max(1.0) as i64;
        let from = self.chart_from_date.format();
        let to = self.chart_to_date.format();
        let Some(db) = self.db.as_ref() else {
            return;
        };
        self.chart_series.clear();
        match self.chart_kind {
            ChartKind::Sets => {
                let points = db.chart_sets(&from, &to).unwrap_or_default();
                self.chart_title = "Sets".into();
                self.chart_info.clear();
                self.chart_series.push((
                    "Sets".into(),
                    group_points(points, self.chart_period, self.chart_max_not_sum),
                ));
            }
            ChartKind::Kcal => {
                let points = db.chart_kcal(&from, &to).unwrap_or_default();
                self.chart_title = "Kcal".into();
                self.chart_info.clear();
                self.chart_series.push((
                    "Kcal".into(),
                    group_points(points, self.chart_period, self.chart_max_not_sum),
                ));
            }
            ChartKind::Standard => {
                let name = self.chart_exercise.clone().unwrap_or_default();
                let ty = self.chart_type.clone();
                let raw = db
                    .chart_exercise(&name, ty.as_deref(), &from, &to)
                    .unwrap_or_default();
                self.chart_title = name.clone();
                self.chart_info = self.exercise_goal_info(&name);
                self.chart_series.push((
                    name,
                    group_points(sum_by_date(raw), self.chart_period, self.chart_max_not_sum),
                ));
            }
            ChartKind::CompareLast | ChartKind::CompareSame => {
                let name = self.chart_exercise.clone().unwrap_or_default();
                let ty = self.chart_type.clone();
                let today = CivilDate::today();
                let count = self.compare_months.max(1) as usize;
                for i in 0..count {
                    let month = if self.chart_kind == ChartKind::CompareSame {
                        today.add_months(-(i as i32) * 12)
                    } else {
                        today.add_months(-(i as i32))
                    };
                    let start = CivilDate::new(month.year, month.month, 1);
                    let last = days_in_month(month.year, month.month);
                    let end = if i == 0 {
                        today
                    } else {
                        CivilDate::new(month.year, month.month, last)
                    };
                    let raw = db
                        .chart_exercise(&name, ty.as_deref(), &start.format(), &end.format())
                        .unwrap_or_default();
                    let mut cumulative = 0.0;
                    let mut points: Vec<(String, f64)> = Vec::new();
                    for (date, value) in raw {
                        cumulative += value;
                        let day = date.get(8..10).unwrap_or("1").to_string();
                        if let Some(last) = points.last_mut() {
                            if last.0 == day {
                                last.1 = cumulative;
                                continue;
                            }
                        }
                        points.push((day, cumulative));
                    }
                    if let Some(last_pt) = points.last().cloned() {
                        let end_day = if i == 0 { today.day } else { last };
                        if last_pt.0.parse::<u32>().unwrap_or(0) < end_day {
                            points.push((end_day.to_string(), last_pt.1));
                        }
                    }
                    let label = format!(
                        "{} {}",
                        MONTHS_FULL[(month.month as usize).saturating_sub(1)],
                        month.year
                    );
                    self.chart_series.push((label, points));
                }
                self.chart_title = if self.chart_kind == ChartKind::CompareSame {
                    format!("{name} (Same months comparison)")
                } else {
                    format!("{name} (Last {count} months comparison)")
                };
                self.chart_info = self.exercise_goal_info(&name);
            }
        }
    }

    fn reload_weight_chart(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        if let Ok(Some(earliest)) = db.earliest_weight_date() {
            if let Some(date) = CivilDate::parse(&earliest) {
                if self.weight_from_date == CivilDate::today().add_months(-1) {
                    self.weight_from_date = date;
                    self.weight_from.update(cx, |input, cx| {
                        input.set_value(date.format(), window, cx);
                    });
                }
            }
        }
        let from = self.weight_from_date.format();
        let to = self.weight_to_date.format();
        self.weight_series.clear();
        match self.weight_kind {
            WeightChartKind::Weight => {
                let points = db.weight_chart(&from, &to).unwrap_or_default();
                self.weight_series.push(("Weight".into(), points));
            }
            WeightChartKind::CompareLast | WeightChartKind::CompareSame => {
                let today = CivilDate::today();
                for i in 0..self.compare_months.max(1) {
                    let month = if self.weight_kind == WeightChartKind::CompareSame {
                        today.add_months(-i as i32 * 12)
                    } else {
                        today.add_months(-i as i32)
                    };
                    let start = CivilDate::new(month.year, month.month, 1).format();
                    let end = if i == 0 {
                        today.format()
                    } else {
                        CivilDate::new(
                            month.year,
                            month.month,
                            days_in_month(month.year, month.month),
                        )
                        .format()
                    };
                    let raw = db.weight_chart(&start, &end).unwrap_or_default();
                    let points = raw
                        .into_iter()
                        .map(|(date, value)| (date.get(8..10).unwrap_or("1").to_string(), value))
                        .collect();
                    self.weight_series.push((
                        format!(
                            "{} {}",
                            MONTHS_FULL[(month.month as usize).saturating_sub(1)],
                            month.year
                        ),
                        points,
                    ));
                }
            }
        }
    }

    fn reload_statistics(&mut self, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let selected = Self::selected_text(&self.records_exercise, cx);
        let exercise = if selected.is_empty() || selected == "All exercises" {
            None
        } else {
            Some(selected)
        };
        let count = Self::parse_f64(&self.record_count.read(cx).value()).max(1.0) as i64;
        match self.stats_mode {
            StatsMode::Records => {
                let all = db
                    .top_records(exercise.as_deref(), count, None)
                    .unwrap_or_default();
                let year_from = CivilDate::today().add_days(-365).format();
                let year = db
                    .top_records(exercise.as_deref(), count, Some(&year_from))
                    .unwrap_or_default();
                let mut year_map: HashMap<(String, String, usize), StatRecord> = HashMap::new();
                let mut year_idx: HashMap<(String, String), usize> = HashMap::new();
                for row in year {
                    let key = (row.exercise_name.clone(), row.type_name.clone());
                    let idx = year_idx.entry(key.clone()).or_insert(0);
                    year_map.insert((key.0, key.1, *idx), row);
                    *idx += 1;
                }
                let mut all_idx: HashMap<(String, String), usize> = HashMap::new();
                self.stats_records = all
                    .into_iter()
                    .map(|row| {
                        let key = (row.exercise_name.clone(), row.type_name.clone());
                        let idx = all_idx.entry(key.clone()).or_insert(0);
                        let year_row = year_map.remove(&(key.0, key.1, *idx));
                        *idx += 1;
                        (row, year_row)
                    })
                    .collect();
            }
            StatsMode::LastExercises => {
                self.last_exercises = db
                    .last_exercises(&CivilDate::today().format())
                    .unwrap_or_default();
            }
            StatsMode::CheckSteps => {
                self.steps_rows = check_steps(db);
            }
            StatsMode::Goals => {
                self.goal_rows = self.build_goal_rows();
            }
        }
        cx.notify();
    }

    fn build_goal_rows(&self) -> Vec<Vec<String>> {
        let Some(db) = self.db.as_ref() else {
            return Vec::new();
        };
        let today = CivilDate::today();
        let mut month = today;
        let mut keys = Vec::new();
        for _ in 0..self.compare_months.max(1) {
            keys.push(format!("{:04}-{:02}", month.year, month.month));
            month = month.add_months(-1);
        }
        let date_from = format!("{}-01", keys.last().cloned().unwrap_or_default());
        let monthly = db
            .monthly_totals(&date_from, &today.format())
            .unwrap_or_default();
        let mut by_ex: HashMap<String, HashMap<String, f64>> = HashMap::new();
        for (name, key, total) in monthly {
            by_ex.entry(name).or_default().insert(key, total);
        }
        let remaining_days = days_in_month(today.year, today.month).saturating_sub(today.day);
        let current_key = format!("{:04}-{:02}", today.year, today.month);
        let last_key = {
            let last = today.add_months(-1);
            format!("{:04}-{:02}", last.year, last.month)
        };
        let mut rows = Vec::new();
        for ex in &self.exercises {
            let months = by_ex.get(&ex.name);
            let current = months
                .and_then(|m| m.get(&current_key).copied())
                .unwrap_or(0.0);
            let last = months
                .and_then(|m| m.get(&last_key).copied())
                .unwrap_or(0.0);
            let max = months
                .map(|m| m.values().copied().fold(0.0, f64::max))
                .unwrap_or(0.0);
            let unit = ex.unit.clone();
            if max <= 0.0 {
                rows.push(vec![
                    ex.name.clone(),
                    unit,
                    "0".into(),
                    "No data".into(),
                    "No data".into(),
                    "N/A".into(),
                    "N/A".into(),
                    "N/A".into(),
                    "N/A".into(),
                ]);
                continue;
            }
            let rem_last = (last - current).max(0.0);
            let rem_max = (max - current).max(0.0);
            let daily = |remaining: f64| {
                if remaining <= 0.0 {
                    "✅".into()
                } else if remaining_days == 0 {
                    format!("{remaining:.0} {unit}")
                } else {
                    format!("{:.0} {unit}", (remaining / remaining_days as f64).ceil())
                }
            };
            rows.push(vec![
                ex.name.clone(),
                unit.clone(),
                format!("{:.0} {unit}", current),
                if last > 0.0 {
                    format!("{:.0} {unit}", last)
                } else {
                    "No data".into()
                },
                format!("{:.0} {unit}", max),
                if rem_last > 0.0 {
                    format!("{:.0} {unit}", rem_last)
                } else {
                    "✅".into()
                },
                if rem_max > 0.0 {
                    format!("{:.0} {unit}", rem_max)
                } else {
                    "✅".into()
                },
                daily(rem_last),
                daily(rem_max),
            ]);
        }
        rows
    }

    fn update_status(&mut self, cx: &App) {
        let exercise = self.selected_exercise.clone().unwrap_or_default();
        let loaded = self.process.len();
        let more = if self.process_has_more {
            "more below"
        } else {
            ""
        };
        let search = self.process_search.read(cx).value();
        let filtered = if search.trim().is_empty() {
            format!("{loaded} loaded")
        } else {
            format!("{loaded} loaded · filtered")
        };
        self.status = [
            format!("{} sets today", self.sets_today),
            exercise,
            filtered,
            more.into(),
        ]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    }

    fn any_form_input_focused(&self, window: &Window, cx: &App) -> bool {
        [
            &self.count_input,
            &self.count_minutes,
            &self.count_seconds,
            &self.lightbox_value,
            &self.lightbox_minutes,
            &self.lightbox_seconds,
            &self.cell_input,
            &self.date_input,
            &self.exercise_filter,
            &self.process_search,
            &self.filter_from,
            &self.filter_to,
            &self.chart_from,
            &self.chart_to,
            &self.compare_input,
            &self.weight_value,
        ]
        .into_iter()
        .any(|input| input.read(cx).focus_handle(cx).is_focused(window))
    }

    fn copy_selected_process(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_process else {
            return;
        };
        let Some(row) = self.process.iter().find(|row| row.id == id) else {
            return;
        };
        let text = format!(
            "{}\t{}\t{}\t{}",
            row.day(),
            row.exercise_name,
            row.type_name,
            row.quantity_label()
        );
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.status = "Copied selected set".into();
        cx.notify();
    }

    fn add_set(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.selected_exercise.clone() else {
            self.status = "Please select an exercise".into();
            cx.notify();
            return;
        };
        let Some(ex) = self.exercises.iter().find(|e| e.name == name).cloned() else {
            return;
        };
        let type_name = Self::selected_text(&self.type_select, cx);
        let type_id = self
            .types
            .iter()
            .find(|t| t.exercise_id == ex.id && t.name == type_name)
            .map(|t| t.id)
            .unwrap_or(-1);
        if ex.is_type_required && type_id < 0 {
            self.status = "Please select a type".into();
            cx.notify();
            return;
        }
        let value = if is_seconds_unit(&ex.unit) {
            let minutes = Self::parse_f64(&self.count_minutes.read(cx).value()).max(0.0) as i64;
            let seconds =
                Self::parse_f64(&self.count_seconds.read(cx).value()).clamp(0.0, 59.0) as i64;
            (minutes * 60 + seconds).to_string()
        } else {
            self.count_input.read(cx).value().to_string()
        };
        let date = self.entry_date.format();
        let record = self.record_hit(ex.id, type_id, &value, &type_name);
        if let Some(db) = self.db.as_ref() {
            if let Err(err) = db.add_process(ex.id, type_id, value.trim(), &date) {
                self.status = format!("Add set: {err:#}");
                cx.notify();
                return;
            }
        }
        self.reload_all(window, cx);
        if let Some(hit) = record {
            let (title, text) = record_text(&ex.name, &hit, &ex.unit);
            crate::app_menu::show_text_dialog(cx, self.dark, &title, &text);
        }
    }

    fn record_hit(
        &self,
        exercise_id: i64,
        type_id: i64,
        value: &str,
        type_name: &str,
    ) -> Option<RecordHit> {
        let current = value.trim().parse::<f64>().ok()?;
        let year_from = CivilDate::today().add_days(-365).format();
        let (all_time, yearly) = self
            .db
            .as_ref()?
            .max_values(exercise_id, type_id, &year_from)
            .ok()?;
        if current > all_time {
            Some(RecordHit {
                is_all_time: true,
                current,
                previous: all_time,
                type_name: type_name.to_string(),
            })
        } else if current > yearly {
            Some(RecordHit {
                is_all_time: false,
                current,
                previous: yearly,
                type_name: type_name.to_string(),
            })
        } else {
            None
        }
    }

    #[allow(dead_code)]
    fn delete_selected_process(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.selected_process else {
            return;
        };
        if let Some(db) = self.db.as_ref() {
            let _ = db.delete_process(id);
        }
        self.selected_process = None;
        self.reload_all(window, cx);
    }

    fn add_weight(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let value = Self::parse_f64(&self.weight_value.read(cx).value());
        let date = self.weight_date_value.format();
        if let Some(db) = self.db.as_ref() {
            let _ = db.add_weight(value, &date);
        }
        self.weights = self
            .db
            .as_ref()
            .and_then(|db| db.weights().ok())
            .unwrap_or_default();
        self.reload_weight_chart(window, cx);
        cx.notify();
    }

    fn delete_weight(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.selected_weight else {
            return;
        };
        if let Some(db) = self.db.as_ref() {
            let _ = db.delete_weight(id);
        }
        self.selected_weight = None;
        self.weights = self
            .db
            .as_ref()
            .and_then(|db| db.weights().ok())
            .unwrap_or_default();
        self.reload_weight_chart(window, cx);
        cx.notify();
    }

    fn create_empty_workout(&mut self, cx: &mut Context<Self>) {
        let date = CivilDate::today().format();
        let name = format!("Workout {date}");
        if let Some(db) = self.db.as_ref() {
            if let Ok(id) = db.save_empty_workout(&name, "male", 0, &date) {
                self.selected_workout = Some(id);
            }
            self.workouts = db.workouts().unwrap_or_default();
        }
        self.reload_workout_items();
        cx.notify();
    }

    fn open_date_popup(&mut self, target: DateTarget, cx: &mut Context<Self>) {
        let date = match target {
            DateTarget::Entry => self.entry_date,
            DateTarget::ChartFrom => self.chart_from_date,
            DateTarget::ChartTo => self.chart_to_date,
            DateTarget::WeightDate => self.weight_date_value,
            DateTarget::WeightFrom => self.weight_from_date,
            DateTarget::WeightTo => self.weight_to_date,
            DateTarget::FilterFrom => self.filter_from_date,
            DateTarget::FilterTo => self.filter_to_date,
        };
        self.cal = SoftCalendarModel::from_date(date);
        self.date_popup = Some(target);
        cx.notify();
    }

    fn apply_calendar_date(
        &mut self,
        date: CivilDate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(target) = self.date_popup else {
            return;
        };
        match target {
            DateTarget::Entry => {
                self.entry_date = date;
                self.date_input.update(cx, |input, cx| {
                    input.set_value(date.format(), window, cx);
                });
            }
            DateTarget::ChartFrom => {
                self.chart_from_date = date;
                self.chart_from.update(cx, |input, cx| {
                    input.set_value(date.format(), window, cx);
                });
                self.reload_chart(cx);
            }
            DateTarget::ChartTo => {
                self.chart_to_date = date;
                self.chart_to.update(cx, |input, cx| {
                    input.set_value(date.format(), window, cx);
                });
                self.reload_chart(cx);
            }
            DateTarget::WeightDate => {
                self.weight_date_value = date;
                self.weight_date.update(cx, |input, cx| {
                    input.set_value(date.format(), window, cx);
                });
            }
            DateTarget::WeightFrom => {
                self.weight_from_date = date;
                self.weight_from.update(cx, |input, cx| {
                    input.set_value(date.format(), window, cx);
                });
                self.reload_weight_chart(window, cx);
            }
            DateTarget::WeightTo => {
                self.weight_to_date = date;
                self.weight_to.update(cx, |input, cx| {
                    input.set_value(date.format(), window, cx);
                });
                self.reload_weight_chart(window, cx);
            }
            DateTarget::FilterFrom => {
                self.filter_from_date = date;
                self.filter_from.update(cx, |input, cx| {
                    input.set_value(date.format(), window, cx);
                });
                self.reload_process(cx);
            }
            DateTarget::FilterTo => {
                self.filter_to_date = date;
                self.filter_to.update(cx, |input, cx| {
                    input.set_value(date.format(), window, cx);
                });
                self.reload_process(cx);
            }
        }
        self.date_popup = None;
        cx.notify();
    }

    fn date_field(
        &self,
        id: &'static str,
        target: DateTarget,
        state: &Entity<InputState>,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let entity = cx.entity();
        let calendar_icon = div()
            .id(format!("{id}-cal"))
            .cursor_pointer()
            .tooltip(crate::tooltip::hover("Open calendar"))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, _, cx| this.open_date_popup(target, cx)))
            .child(
                Icon::new(LucideIcon::Calendar)
                    .with_size(px(14.))
                    .text_color(p.accent),
            );
        let chevron = div()
            .id(format!("{id}-chevron"))
            .cursor_pointer()
            .tooltip(crate::tooltip::hover("Open calendar"))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, _, cx| this.open_date_popup(target, cx)))
            .child(
                Icon::new(LucideIcon::ChevronDown)
                    .with_size(px(12.))
                    .text_color(p.text_secondary),
            );
        div()
            .id(id)
            .relative()
            .on_prepaint(move |bounds, _, cx| {
                entity.update(cx, |this, _| this.date_bounds = bounds);
            })
            .child(crate::field_chrome::wrap_plain(
                state,
                window,
                cx,
                Input::new(state)
                    .w(px(148.))
                    .prefix(calendar_icon)
                    .suffix(chevron),
            ))
    }

    fn group(title: &'static str, p: &Palette, body: impl IntoElement) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap_2()
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(title),
            )
            .child(body)
    }

    fn thumb(&self, name: &str, preview: bool, size: f32) -> AnyElement {
        self.thumb_fitted(name, preview, (size, size))
    }

    fn thumb_fitted(&self, name: &str, preview: bool, slot: (f32, f32)) -> AnyElement {
        ensure_thumb(&mut self.thumbs.borrow_mut(), &self.img_dir, name, preview);
        let key = thumb_key(name, preview);
        if let Some(image) = self.thumbs.borrow().get(&key) {
            fitted_preview_image(image.clone(), None, slot).into_any_element()
        } else {
            div()
                .w(px(slot.0))
                .h(px(slot.1))
                .rounded_md()
                .bg(if self.dark {
                    hexa(0x2A_2A_2A, 1.0)
                } else {
                    hexa(0xF3_F7_FB, 1.0)
                })
                .into_any_element()
        }
    }

    /// Animated exercise AVIF, matching Python `AvifManager` preview slots.
    fn exercise_preview(
        &self,
        name: &str,
        high: bool,
        size: f32,
        id: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.exercise_preview_fitted(name, high, (size, size), id, cx)
    }

    fn exercise_preview_fitted(
        &self,
        name: &str,
        high: bool,
        slot: (f32, f32),
        id: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = avif_key(name, high);
        if let Some(image) = self.animations.borrow().get(&key).cloned() {
            return fitted_preview_image(image, Some(id), slot).into_any_element();
        }
        if let Some(path) = exercise_avif_path(&self.img_dir, name, high) {
            let still_key = format!("still:{key}");
            if !self.animations.borrow().contains_key(&still_key) {
                if let Some(still) = load_avif_still(&path) {
                    self.animations
                        .borrow_mut()
                        .insert(still_key.clone(), still);
                }
            }
            self.request_avif_animation(name, high, cx);
            if let Some(image) = self.animations.borrow().get(&still_key).cloned() {
                return fitted_preview_image(image, Some(id), slot).into_any_element();
            }
        }
        self.thumb_fitted(name, true, slot)
    }

    fn stats_preview_slot(&self, name: &str, cx: &mut Context<Self>) -> AnyElement {
        let entity = cx.entity();
        let slot = preview_slot_size(&self.preview_stats_slot, (298.0, 148.0));
        div()
            .id("fit-stats-preview")
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .on_prepaint(move |bounds, _, cx| {
                entity.update(cx, |this, cx| {
                    if store_preview_slot(&this.preview_stats_slot, bounds) {
                        cx.notify();
                    }
                });
            })
            .child(self.exercise_preview_fitted(name, false, slot, "fit-avif-stats", cx))
            .into_any_element()
    }

    fn request_avif_animation(&self, name: &str, high: bool, cx: &mut Context<Self>) {
        let key = avif_key(name, high);
        if self.animations.borrow().contains_key(&key)
            || !self.animation_pending.borrow_mut().insert(key.clone())
        {
            return;
        }
        let Some(path) = exercise_avif_path(&self.img_dir, name, high) else {
            self.animation_pending.borrow_mut().remove(&key);
            return;
        };
        let decoder = avifdec_path(&self.project_root);
        cx.spawn(async move |this, cx| {
            let decoded = cx
                .background_executor()
                .spawn(async move { decode_avif_animation(&decoder, &path) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.animation_pending.borrow_mut().remove(&key);
                if let Some(image) = decoded {
                    this.animations.borrow_mut().insert(key, image);
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn filtered_names(&self, names: &[String], cx: &App) -> Vec<String> {
        let needle = self.exercise_filter.read(cx).value().to_lowercase();
        names
            .iter()
            .filter(|name| {
                if needle.is_empty() {
                    return true;
                }
                let local = self
                    .exercises
                    .iter()
                    .find(|e| e.name == **name)
                    .map(|e| e.name_local.to_lowercase())
                    .unwrap_or_default();
                name.to_lowercase().contains(&needle) || local.contains(&needle)
            })
            .cloned()
            .collect()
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
                    .id("fit-caption")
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
                            "Fitness tracker - Harrix Swiss Knife — Presentation mode"
                        } else {
                            "Fitness tracker - Harrix Swiss Knife"
                        },
                        p.text,
                    ))
                    .child(crate::caption_chrome::caption_tabs(
                        "fit-tabs",
                        [
                            "Sets",
                            "Workouts",
                            "Charts",
                            "Exercises",
                            "Weight",
                            "Statistics",
                        ],
                        self.page.index(),
                        p.text_secondary,
                        p.text,
                        p.accent,
                        cx.listener(|this, index: &usize, window, cx| {
                            this.page = Page::from_index(*index);
                            if this.page == Page::Charts {
                                this.reload_chart(cx);
                            }
                            if this.page == Page::Weight {
                                this.reload_weight_chart(window, cx);
                            }
                            if this.page == Page::Statistics {
                                this.reload_statistics(cx);
                            }
                            cx.notify();
                        }),
                    ))
                    .child(div().flex_1())
                    // Match Python caption: File / Commands / Help only (Refresh is in Commands).
                    .child(self.render_app_menus(cx))
                    .child(crate::caption_chrome::caption_theme_toggle(
                        "fit-theme",
                        "fit-theme-btn",
                        self.dark,
                        p.text,
                        cx.listener(|this, _, _, cx| this.toggle_theme(cx)),
                    )),
            )
    }

    fn render_process_table(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.request_process_autoload(window, cx);
        let entity = cx.entity().downgrade();
        let palette = *p;
        let body = list(self.process_list.clone(), move |ix, _, cx| {
            entity
                .update(cx, |this, cx| this.render_process_item(ix, &palette, cx))
                .unwrap_or_else(|_| div().into_any_element())
        })
        .size_full();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .child(crate::table_list::frame(
                "fit-process-scroll",
                &self.process_list,
                body,
            ))
    }

    fn render_process_item(&self, ix: usize, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        match self.process_items.get(ix) {
            Some(ProcessItem::Month { label, count }) => h_flex()
                .w_full()
                .px_2()
                .py_1()
                .bg(p.selection)
                .justify_between()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(label.clone()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child(sets_label(*count)),
                )
                .into_any_element(),
            Some(ProcessItem::Day { day, count }) => h_flex()
                .w_full()
                .px_2()
                .py_1()
                .bg(p.hover)
                .justify_between()
                .child(
                    div()
                        .text_sm()
                        .text_color(p.text_secondary)
                        .child(day.clone()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child(sets_label(*count)),
                )
                .into_any_element(),
            Some(ProcessItem::Set { index }) => self
                .process
                .get(*index)
                .map(|row| self.process_set_row(row, *index, p, cx))
                .unwrap_or_else(|| div().into_any_element()),
            None => div().into_any_element(),
        }
    }

    fn process_set_row(
        &self,
        row: &ProcessRow,
        index: usize,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let selected_row = self.selected_process == Some(row.id);
        let id = row.id;
        let value = row.value.clone();
        let date = row.date.get(..10).unwrap_or(&row.date).to_string();
        let editing_value = self.cell_edit == Some((id, 0));
        let editing_date = self.cell_edit == Some((id, 1));
        let band = if self.dark {
            if index % 2 == 0 {
                hexa(0x2A_2A_2A, 0.55)
            } else {
                hexa(0x33_33_33, 0.55)
            }
        } else if index % 2 == 0 {
            hexa(0xFF_FF_FF, 0.92)
        } else {
            hexa(0xF3_F7_FB, 1.0)
        };
        h_flex()
            .id(("fit-set", index))
            .w_full()
            .h(px(30.))
            .px_2()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .bg(band)
            .when(selected_row, |el| el.bg(p.selection))
            .when(!selected_row, |el| el.hover(|el| el.bg(p.hover)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.selected_process = Some(id);
                cx.notify();
            }))
            .context_menu({
                let view = cx.entity();
                let exercise_name = row.exercise_name.clone();
                let type_name = row.type_name.clone();
                let date = date.clone();
                move |menu, _, cx| {
                    crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                    let _ = view.update(cx, |this, cx| {
                        this.selected_process = Some(id);
                        cx.notify();
                    });
                    menu.item(crate::app_menu::view_item(
                        "Filter by exercise",
                        LucideIcon::ListFilter,
                        view.clone(),
                        {
                            let exercise_name = exercise_name.clone();
                            move |this, window, cx| {
                                this.filter_process_exercise(&exercise_name, window, cx);
                            }
                        },
                    ))
                    .item(crate::app_menu::view_item(
                        "Filter by type",
                        LucideIcon::ListFilter,
                        view.clone(),
                        {
                            let type_name = type_name.clone();
                            move |this, window, cx| this.filter_process_type(&type_name, window, cx)
                        },
                    ))
                    .item(crate::app_menu::view_item(
                        "Filter by date",
                        LucideIcon::CalendarDays,
                        view.clone(),
                        {
                            let date = date.clone();
                            move |this, window, cx| this.filter_process_date(&date, window, cx)
                        },
                    ))
                    .item(crate::app_menu::view_item(
                        "Clear filters",
                        LucideIcon::ListX,
                        view.clone(),
                        |this, window, cx| this.clear_process_filters(window, cx),
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Set this date in main field",
                        LucideIcon::Calendar,
                        view.clone(),
                        {
                            let date = date.clone();
                            move |this, window, cx| this.set_form_date(&date, 0, window, cx)
                        },
                    ))
                    .item(crate::app_menu::view_item(
                        "Set this date − 1 day",
                        LucideIcon::Calendar,
                        view.clone(),
                        {
                            let date = date.clone();
                            move |this, window, cx| this.set_form_date(&date, -1, window, cx)
                        },
                    ))
                    .item(crate::app_menu::view_item(
                        "Set this date + 1 day",
                        LucideIcon::Calendar,
                        view.clone(),
                        {
                            let date = date.clone();
                            move |this, window, cx| this.set_form_date(&date, 1, window, cx)
                        },
                    ))
                    .item(crate::app_menu::view_item(
                        "Change date",
                        LucideIcon::CalendarDays,
                        view.clone(),
                        move |this, _, cx| this.prompt_process_date(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Export to Excel",
                        LucideIcon::FileSpreadsheet,
                        view.clone(),
                        |this, _, cx| this.export_sets_table(true, cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Refresh",
                        LucideIcon::RefreshCw,
                        view.clone(),
                        |this, window, cx| this.reload_all(window, cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Delete",
                        LucideIcon::Trash,
                        view.clone(),
                        |this, window, cx| this.confirm_delete_process(window, cx),
                    ))
                }
            })
            .child(
                div()
                    .w(px(64.))
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child(id.to_string()),
            )
            .child(self.thumb(&row.exercise_name, false, 22.))
            .child(
                div()
                    .flex_1()
                    .text_sm()
                    .text_color(p.text)
                    .child(row.exercise_name.clone()),
            )
            .child(
                div()
                    .w(px(120.))
                    .text_sm()
                    .text_color(p.text)
                    .child(row.type_name.clone()),
            )
            .child(
                div()
                    .w(px(100.))
                    .on_mouse_down(MouseButton::Left, {
                        let value = value.clone();
                        cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                            if event.click_count >= 2 {
                                this.begin_process_edit(id, 0, value.clone(), window, cx);
                                cx.stop_propagation();
                            }
                        })
                    })
                    .child(if editing_value {
                        Input::new(&self.cell_input)
                            .bg(crate::field_chrome::field_fill(cx))
                            .w_full()
                            .into_any_element()
                    } else {
                        div()
                            .text_sm()
                            .text_color(p.text)
                            .child(row.quantity_label())
                            .into_any_element()
                    }),
            )
            .child(
                div()
                    .w(px(96.))
                    .on_mouse_down(MouseButton::Left, {
                        let date = date.clone();
                        cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                            if event.click_count >= 2 {
                                this.begin_process_edit(id, 1, date.clone(), window, cx);
                                cx.stop_propagation();
                            }
                        })
                    })
                    .child(if editing_date {
                        Input::new(&self.cell_input)
                            .bg(crate::field_chrome::field_fill(cx))
                            .w_full()
                            .into_any_element()
                    } else {
                        div()
                            .text_sm()
                            .text_color(p.text)
                            .child(date)
                            .into_any_element()
                    }),
            )
            .into_any_element()
    }

    fn render_exercise_list(
        &self,
        id: &'static str,
        names: Vec<String>,
        selected: Option<&str>,
        state: ListState,
        p: &Palette,
        cx: &mut Context<Self>,
        on_pick: impl Fn(&mut Self, String, &mut Window, &mut Context<Self>) + Clone + 'static,
    ) -> impl IntoElement {
        crate::table_list::sync_len(&state, names.len());
        let entity = cx.entity().downgrade();
        let palette = *p;
        let selected = selected.map(str::to_string);
        let body = list(state.clone(), move |ix, _, cx| {
            let Some(name) = names.get(ix).cloned() else {
                return div().into_any_element();
            };
            entity
                .update(cx, |this, cx| {
                    this.exercise_row(
                        id,
                        ix,
                        name,
                        selected.as_deref(),
                        &palette,
                        cx,
                        on_pick.clone(),
                    )
                })
                .unwrap_or_else(|_| div().into_any_element())
        })
        .size_full();
        crate::table_list::frame(id, &state, body)
    }

    fn exercise_row(
        &self,
        id: &'static str,
        index: usize,
        name: String,
        selected: Option<&str>,
        p: &Palette,
        cx: &mut Context<Self>,
        pick: impl Fn(&mut Self, String, &mut Window, &mut Context<Self>) + Clone + 'static,
    ) -> AnyElement {
        let is_selected = selected == Some(name.as_str());
        let extra = self.goal_labels.get(&name).cloned().unwrap_or_default();
        let label = exercise_label(
            &name,
            self.favorites.contains(&name),
            &extra,
            self.dumbbells.contains(&name),
        );
        let local = self
            .exercises
            .iter()
            .find(|e| e.name == name)
            .map(|e| e.name_local.clone())
            .unwrap_or_default();
        let last = self
            .last_dates
            .get(&name)
            .map(|d| format!("Last: {}", format_last(d)))
            .unwrap_or_else(|| "Last: Never".into());
        let pick_name = name.clone();
        div()
            .id((id, index))
            .w_full()
            .px_2()
            .py_1()
            .rounded_md()
            .cursor_pointer()
            .when(is_selected, |el| {
                el.bg(p.selection).border_1().border_color(p.accent)
            })
            .when(!is_selected, |el| el.hover(|el| el.bg(p.hover)))
            .when(extra.contains("(+"), |el| {
                el.tooltip(crate::tooltip::hover(
                    "Remaining toward today's daily goal in this exercise's units — not the number of sets",
                ))
            })
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if event.click_count() >= 2 && this.page == Page::Exercises {
                    this.selected_exercise = Some(pick_name.clone());
                    this.edit_selected_exercise(cx);
                    return;
                }
                pick(this, pick_name.clone(), window, cx);
            }))
            .child(
                h_flex()
                    .w_full()
                    .gap_2()
                    .items_center()
                    .child(self.thumb(&name, false, 48.))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(div().text_sm().text_color(p.text).child(label))
                            .when(!local.trim().is_empty(), |el| {
                                el.child(
                                    div()
                                        .text_xs()
                                        .text_color(p.text_secondary)
                                        .child(local),
                                )
                            })
                            .child(div().text_xs().text_color(p.text_secondary).child(last)),
                    ),
            )
            .into_any_element()
    }

    fn render_sets(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.selected_exercise.as_deref();
        let exercise = selected.and_then(|name| self.exercises.iter().find(|e| e.name == name));
        let title = selected
            .map(|name| format!("Exercise: {name}"))
            .unwrap_or_else(|| "Exercise: not selected".into());
        let last_line = if let Some(name) = selected {
            let last = self
                .last_dates
                .get(name)
                .map(|d| format!("Last: {}", format_last(d)))
                .unwrap_or_else(|| "Last: Never".into());
            let today_total = exercise
                .and_then(|ex| {
                    self.db
                        .as_ref()
                        .and_then(|db| db.total_today(ex.id, &CivilDate::today().format()).ok())
                })
                .unwrap_or(0.0);
            if today_total > 0.0 {
                let unit = exercise.map(|e| e.unit.as_str()).unwrap_or("times");
                format!("{last}, Today: {today_total:.0} {unit}")
            } else {
                last
            }
        } else {
            "Choose an exercise in the adjacent panel".into()
        };
        let unit = exercise
            .map(|e| e.unit.clone())
            .unwrap_or_else(|| "times".into());
        let names = self.filtered_names(&self.sets_names, cx);

        let form_w = self.form_w;
        let exercises_w = self.exercises_w;
        let accent = p.accent;
        h_flex()
            .id("fit-sets-panes")
            .size_full()
            .items_start()
            .overflow_hidden()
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
                    .w(px(form_w))
                    .h_full()
                    .flex_shrink_0()
                    .gap_3()
                    .child(Self::group(
                        "New set",
                        p,
                        v_flex()
                            .w_full()
                            .gap_2()
                            .child(
                                div()
                                    .id("fit-exercise-now")
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text)
                                    .tooltip(crate::tooltip::hover(if selected.is_some() {
                                        title.clone()
                                    } else {
                                        "Choose an exercise in the adjacent panel".into()
                                    }))
                                    .child(title),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(p.text_secondary)
                                    .child(last_line),
                            )
                            .child(
                                h_flex()
                                    .w_full()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        div()
                                            .w(px(90.))
                                            .text_sm()
                                            .text_color(p.text_secondary)
                                            .child("Count:"),
                                    )
                                    .when(
                                        !self.selected_exercise.as_ref().is_some_and(|name| {
                                            self.exercises.iter().any(|ex| {
                                                ex.name == *name && is_seconds_unit(&ex.unit)
                                            })
                                        }),
                                        |el| {
                                            el.child(
                                                div().flex_1().child(
                                                    NumberInput::new(&self.count_input)
                                                        .bg(crate::field_chrome::field_fill(cx)),
                                                ),
                                            )
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(p.text_secondary)
                                                    .child(unit.clone()),
                                            )
                                        },
                                    )
                                    .when(
                                        self.selected_exercise.as_ref().is_some_and(|name| {
                                            self.exercises.iter().any(|ex| {
                                                ex.name == *name && is_seconds_unit(&ex.unit)
                                            })
                                        }),
                                        |el| {
                                            el.child(
                                                div().w(px(70.)).child(
                                                    NumberInput::new(&self.count_minutes)
                                                        .bg(crate::field_chrome::field_fill(cx)),
                                                ),
                                            )
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(p.text_secondary)
                                                    .child("min"),
                                            )
                                            .child(
                                                div().w(px(70.)).child(
                                                    NumberInput::new(&self.count_seconds)
                                                        .bg(crate::field_chrome::field_fill(cx)),
                                                ),
                                            )
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(p.text_secondary)
                                                    .child("sec"),
                                            )
                                        },
                                    ),
                            )
                            .child(
                                h_flex()
                                    .w_full()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        div()
                                            .w(px(90.))
                                            .text_sm()
                                            .text_color(p.text_secondary)
                                            .child("Type:"),
                                    )
                                    .child(
                                        div().flex_1().child(
                                            Select::new(&self.type_select)
                                                .bg(crate::field_chrome::field_fill(cx)),
                                        ),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .w_full()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        div()
                                            .w(px(90.))
                                            .text_sm()
                                            .text_color(p.text_secondary)
                                            .child("Date:"),
                                    )
                                    .child(self.date_field(
                                        "fit-date",
                                        DateTarget::Entry,
                                        &self.date_input,
                                        window,
                                        p,
                                        cx,
                                    )),
                            )
                            .child(
                                Button::new("fit-add-set")
                                    .primary()
                                    .icon(LucideIcon::Plus)
                                    .label("Add set")
                                    .on_click(
                                        cx.listener(|this, _, window, cx| this.add_set(window, cx)),
                                    ),
                            )
                            .child(
                                Button::new("fit-add-voice")
                                    .icon(LucideIcon::Mic)
                                    .label("Add by voice")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.add_sets_by_voice(window, cx);
                                    })),
                            ),
                    ))
                    .child(
                        div()
                            .w_full()
                            .h(px(150.))
                            .rounded_lg()
                            .border_1()
                            .border_color(p.border)
                            .bg(p.tile_bg)
                            .overflow_hidden()
                            .child(if let Some(name) = selected {
                                let entity = cx.entity();
                                let slot = preview_slot_size(
                                    &self.preview_main_slot,
                                    ((self.form_w - 2.0).max(1.0), 148.0),
                                );
                                div()
                                    .id("fit-exercise-preview")
                                    .size_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .overflow_hidden()
                                    .on_prepaint(move |bounds, _, cx| {
                                        entity.update(cx, |this, cx| {
                                            if store_preview_slot(&this.preview_main_slot, bounds) {
                                                cx.notify();
                                            }
                                        });
                                    })
                                    .tooltip(crate::tooltip::hover(
                                        "Double-click to open in lightbox",
                                    ))
                                    .child(self.exercise_preview_fitted(
                                        name,
                                        false,
                                        slot,
                                        "fit-avif-main",
                                        cx,
                                    ))
                                    .into_any_element()
                            } else {
                                div()
                                    .text_sm()
                                    .text_color(p.text_secondary)
                                    .child("No exercise selected")
                                    .into_any_element()
                            }),
                    )
                    .child(Self::group(
                        "Sets today",
                        p,
                        div()
                            .w_full()
                            .flex()
                            .justify_center()
                            .text_3xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text)
                            .child(self.sets_today.to_string()),
                    )),
            )
            .child(crate::splitter::handle(
                "fit-sets-h0",
                accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        0,
                        0,
                        this.form_w,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(
                v_flex()
                    .w(px(exercises_w))
                    .h_full()
                    .flex_shrink_0()
                    .gap_2()
                    .child(
                        Button::new("fit-select-exercise")
                            .w_full()
                            .icon(LucideIcon::Dumbbell)
                            .label("Select exercise")
                            .tooltip("Select the exercise for the new set")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.request_exercise_picker(false, window, cx);
                            })),
                    )
                    .child(crate::field_chrome::wrap_tip(
                        &self.exercise_filter,
                        window,
                        cx,
                        Input::new(&self.exercise_filter)
                            .prefix(crate::field_chrome::search_prefix(cx)),
                        None,
                        "Clear filter",
                    ))
                    .child(self.render_exercise_list(
                        "fit-sets-ex",
                        names,
                        selected,
                        self.sets_ex_list.clone(),
                        p,
                        cx,
                        |this, name, window, cx| this.apply_exercise(&name, window, cx),
                    )),
            )
            .child(crate::splitter::handle(
                "fit-sets-h1",
                accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        0,
                        1,
                        this.exercises_w,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(
                v_flex()
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .gap_2()
                    .child(
                        h_flex()
                            .w_full()
                            .gap_2()
                            .items_center()
                            .child(
                                div().flex_1().child(crate::field_chrome::wrap_tip(
                                    &self.process_search,
                                    window,
                                    cx,
                                    Input::new(&self.process_search)
                                        .prefix(crate::field_chrome::search_prefix(cx)),
                                    None,
                                    "Clear search",
                                )),
                            )
                            .child(
                                div()
                                    .id("fit-filter-exercise")
                                    .w(px(180.))
                                    .tooltip(crate::tooltip::hover("Exercise"))
                                    .child(
                                        Select::new(&self.filter_exercise)
                                            .bg(crate::field_chrome::field_fill(cx)),
                                    ),
                            )
                            .child(
                                div()
                                    .id("fit-filter-type")
                                    .w(px(140.))
                                    .tooltip(crate::tooltip::hover("Type"))
                                    .child(
                                        Select::new(&self.filter_type)
                                            .bg(crate::field_chrome::field_fill(cx)),
                                    ),
                            )
                            .child(
                                Button::new("fit-process-filter")
                                    .icon(LucideIcon::ListFilter)
                                    .label(if self.process_date_filter {
                                        "Filter (1)"
                                    } else {
                                        "Filter"
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.process_filter_open = !this.process_filter_open;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .when(self.process_filter_open, |el| {
                        el.child(
                            h_flex()
                                .w_full()
                                .gap_2()
                                .items_center()
                                .child(div().text_sm().text_color(p.text_secondary).child("From:"))
                                .child(
                                    div()
                                        .id("fit-filter-from-tip")
                                        .tooltip(crate::tooltip::hover("From date"))
                                        .child(self.date_field(
                                            "fit-filter-from",
                                            DateTarget::FilterFrom,
                                            &self.filter_from,
                                            window,
                                            p,
                                            cx,
                                        )),
                                )
                                .child(div().text_sm().text_color(p.text_secondary).child("To:"))
                                .child(
                                    div()
                                        .id("fit-filter-to-tip")
                                        .tooltip(crate::tooltip::hover("To date"))
                                        .child(self.date_field(
                                            "fit-filter-to",
                                            DateTarget::FilterTo,
                                            &self.filter_to,
                                            window,
                                            p,
                                            cx,
                                        )),
                                )
                                .child(
                                    Checkbox::new("fit-use-date-filter")
                                        .label("Date filter")
                                        .tooltip("Filter by date range")
                                        .checked(self.process_date_filter)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.process_date_filter = !this.process_date_filter;
                                            this.reload_process(cx);
                                        })),
                                ),
                        )
                    })
                    .child(
                        h_flex()
                            .w_full()
                            .px_2()
                            .text_xs()
                            .text_color(p.text_secondary)
                            .child(div().w(px(64.)).child("ID"))
                            .child(div().flex_1().child("Exercise"))
                            .child(div().w(px(120.)).child("Exercise Type"))
                            .child(div().w(px(100.)).child("Quantity"))
                            .child(div().w(px(96.)).child("Date")),
                    )
                    .child(self.render_process_table(window, p, cx))
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                Button::new("fit-del-set")
                                    .icon(LucideIcon::Trash)
                                    .label("Delete set")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.delete_process_now(window, cx);
                                    })),
                            )
                            .child(
                                Button::new("fit-fav")
                                    .icon(LucideIcon::Star)
                                    .label("Favorite")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.toggle_favorite(window, cx);
                                    })),
                            )
                            .child(
                                Button::new("fit-sync-db")
                                    .icon(LucideIcon::Dumbbell)
                                    .label("Sync dumbbells")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.sync_dumbbells(window, cx);
                                    })),
                            )
                            .child(
                                Button::new("fit-img-folder")
                                    .icon(LucideIcon::FolderOpen)
                                    .label("Images folder")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open_images_folder(cx);
                                    })),
                            )
                            .child(
                                Button::new("fit-export")
                                    .icon(LucideIcon::Upload)
                                    .label("Export")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.export_sets_table(false, cx)
                                    })),
                            ),
                    ),
            )
    }

    fn render_workouts(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let mut list = v_flex().id("fit-workouts").w_full().gap_0p5();
        for (index, workout) in self.workouts.iter().enumerate() {
            let selected = self.selected_workout == Some(workout.id);
            let id = workout.id;
            let caption = if workout.duration_min > 0 {
                format!("{} (~{} min)", workout.name, workout.duration_min)
            } else {
                workout.name.clone()
            };
            list = list.child(
                div()
                    .id(("fit-workout", index))
                    .w_full()
                    .px_2()
                    .py_2()
                    .rounded_md()
                    .cursor_pointer()
                    .when(selected, |el| {
                        el.bg(p.selection).border_1().border_color(p.accent)
                    })
                    .when(!selected, |el| el.hover(|el| el.bg(p.hover)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected_workout = Some(id);
                        this.selected_workout_item = None;
                        this.reload_workout_items();
                        cx.notify();
                    }))
                    .context_menu({
                        let view = cx.entity();
                        move |menu, _, cx| {
                            crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                            menu.item(
                                PopupMenuItem::new("Delete")
                                    .icon(crate::app_menu::menu_icon(LucideIcon::Trash))
                                    .on_click({
                                        let view = view.clone();
                                        move |_, _, cx| {
                                            let _ = view.update(cx, |this, cx| {
                                                this.selected_workout = Some(id);
                                                this.selected_workout_item = None;
                                                this.confirm_delete_workout(cx);
                                            });
                                        }
                                    }),
                            )
                        }
                    })
                    .child(div().text_sm().text_color(p.text).child(caption)),
            );
        }
        let workout = self
            .selected_workout
            .and_then(|id| self.workouts.iter().find(|w| w.id == id));
        let title = workout
            .map(|w| w.name.clone())
            .unwrap_or_else(|| "Select a workout".into());
        let meta = workout
            .map(|w| format!("{} · {}", w.created_date, w.gender))
            .unwrap_or_default();
        let duration = workout
            .map(|w| {
                if w.duration_min > 0 {
                    format!("~{} min", w.duration_min)
                } else {
                    String::new()
                }
            })
            .unwrap_or_default();
        let kcal: f64 = self.workout_items.iter().map(WorkoutItem::kcal).sum();
        let mut table = v_flex().w_full();
        table = table.child(
            h_flex()
                .w_full()
                .px_2()
                .text_xs()
                .text_color(p.text_secondary)
                .child(div().w(px(48.)).child("Done"))
                .child(div().w(px(48.)).child(""))
                .child(div().flex_1().child("Exercise"))
                .child(div().w(px(140.)).child("Type"))
                .child(div().w(px(64.)).child("Value"))
                .child(div().w(px(64.)).child("Unit"))
                .child(div().w(px(64.)).child("kcal")),
        );
        for (index, item) in self.workout_items.iter().enumerate() {
            let id = item.id;
            let done = item.is_done;
            table =
                table.child(
                    h_flex()
                        .id(("fit-witem", index))
                        .w_full()
                        .h(px(36.))
                        .px_2()
                        .items_center()
                        .gap_2()
                        .when(self.selected_workout_item == Some(id), |el| {
                            el.bg(p.selection)
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.selected_workout_item = Some(id);
                            cx.notify();
                        }))
                        .child(Checkbox::new(("fit-wdone", index)).checked(done).on_click(
                            cx.listener(move |this, _, window, cx| {
                                this.set_workout_item_done(id, !done, window, cx);
                            }),
                        ))
                        .child(self.thumb(&item.exercise_name, false, 28.))
                        .child(
                            div()
                                .id(("fit-wpreview", index))
                                .flex_1()
                                .text_sm()
                                .text_color(p.text)
                                .cursor_pointer()
                                .child(item.exercise_name.clone())
                                .on_click({
                                    let name = item.exercise_name.clone();
                                    cx.listener(move |this, _, window, cx| {
                                        this.open_lightbox(name.clone(), window, cx);
                                    })
                                }),
                        )
                        .child(
                            div()
                                .w(px(140.))
                                .text_sm()
                                .text_color(p.text)
                                .child(item.type_name.clone()),
                        )
                        .child(
                            div()
                                .w(px(64.))
                                .text_sm()
                                .text_color(p.text)
                                .child(item.target_value.clone()),
                        )
                        .child(
                            div()
                                .w(px(64.))
                                .text_sm()
                                .text_color(p.text)
                                .child(item.unit.clone()),
                        )
                        .child(
                            div()
                                .w(px(64.))
                                .text_sm()
                                .text_color(p.text)
                                .child(format!("{:.1}", item.kcal())),
                        ),
                );
        }

        h_flex()
            .size_full()
            .gap_3()
            .p_3()
            .child(
                v_flex()
                    .w(px(320.))
                    .h_full()
                    .flex_shrink_0()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child("Workouts"),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .gap_2()
                            .child(
                                Button::new("fit-workout-new")
                                    .primary()
                                    .icon(LucideIcon::Sparkles)
                                    .label("New")
                                    .tooltip("Generate a workout with AI")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.generate_workout(window, cx);
                                    })),
                            )
                            .child(
                                Button::new("fit-workout-empty")
                                    .icon(LucideIcon::File)
                                    .label("Empty")
                                    .tooltip("Create an empty workout")
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.create_empty_workout(cx)),
                                    ),
                            )
                            .child(
                                Button::new("fit-workout-delete")
                                    .icon(LucideIcon::Trash)
                                    .label("Delete")
                                    .tooltip("Delete the selected workout")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.confirm_delete_workout(cx);
                                    })),
                            ),
                    )
                    .child(crate::scroll_pane::vertical(
                        "fit-workouts-scroll",
                        &self.workouts_scroll,
                        list,
                    )),
            )
            .child(
                v_flex()
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .gap_2()
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .text_lg()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text)
                                    .child(title),
                            )
                            .child(
                                Button::new("fit-workout-add-ex")
                                    .icon(LucideIcon::Dumbbell)
                                    .label("Add exercise")
                                    .tooltip(
                                        "Add one or more exercises from the Select Exercise dialog",
                                    )
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.request_exercise_picker(true, window, cx);
                                    })),
                            )
                            .child(
                                Button::new("fit-workout-start")
                                    .primary()
                                    .icon(LucideIcon::Play)
                                    .label("Start")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.start_workout_session(window, cx);
                                    })),
                            ),
                    )
                    .child(div().text_sm().text_color(p.text_secondary).child(meta))
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(p.text_secondary)
                                    .child("Duration:"),
                            )
                            .child(div().text_sm().text_color(p.text).child(duration)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h_0()
                            .rounded_lg()
                            .border_1()
                            .border_color(p.border)
                            .bg(p.tile_bg)
                            .overflow_hidden()
                            .child(crate::scroll_pane::vertical(
                                "fit-witems-scroll",
                                &self.workout_items_scroll,
                                table,
                            )),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(p.text)
                            .child(format!("Estimated kcal: {kcal:.0}")),
                    ),
            )
    }

    fn render_chart_toolbar(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let compare = matches!(
            self.chart_kind,
            ChartKind::CompareLast | ChartKind::CompareSame
        );
        let refresh = Button::new("fit-update-chart")
            .icon(LucideIcon::RefreshCw)
            .label("Refresh")
            .on_click(cx.listener(|this, _, _, cx| {
                this.chart_period = this
                    .chart_period_select
                    .read(cx)
                    .selected_index(cx)
                    .map(|p| p.row)
                    .unwrap_or(0);
                this.refresh_goals();
                this.reload_chart(cx);
                cx.notify();
            }));
        if compare {
            h_flex()
                .w_full()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .text_sm()
                        .text_color(p.text_secondary)
                        .child("Labels:"),
                )
                .child(div().text_sm().text_color(p.text).child("Auto"))
                .child(div().text_sm().text_color(p.text_secondary).child(
                    if self.chart_kind == ChartKind::CompareSame {
                        "Number of years"
                    } else {
                        "Number of months"
                    },
                ))
                .child(div().w(px(80.)).child(
                    NumberInput::new(&self.compare_input).bg(crate::field_chrome::field_fill(cx)),
                ))
                .child(div().flex_1())
                .child(refresh)
                .child(if let Some(name) = self.chart_exercise.clone() {
                    div()
                        .size(px(56.))
                        .overflow_hidden()
                        .child(self.exercise_preview(&name, false, 56., "fit-avif-chart", cx))
                        .into_any_element()
                } else {
                    div().into_any_element()
                })
                .into_any_element()
        } else {
            v_flex()
                .w_full()
                .gap_2()
                .child(
                    h_flex()
                        .w_full()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .text_sm()
                                .text_color(p.text_secondary)
                                .child("Period:"),
                        )
                        .child(
                            div().w(px(110.)).child(
                                Select::new(&self.chart_period_select)
                                    .bg(crate::field_chrome::field_fill(cx)),
                            ),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(p.text_secondary)
                                .child("Labels:"),
                        )
                        .child(div().text_sm().text_color(p.text).child("Auto"))
                        .child(
                            Checkbox::new("fit-max-value")
                                .label("Max value, not sum")
                                .checked(self.chart_max_not_sum)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.chart_max_not_sum = !this.chart_max_not_sum;
                                    this.reload_chart(cx);
                                    cx.notify();
                                })),
                        )
                        .child(div().flex_1())
                        .child(refresh)
                        .child(if let Some(name) = self.chart_exercise.clone() {
                            div()
                                .size(px(56.))
                                .overflow_hidden()
                                .child(self.exercise_preview(
                                    &name,
                                    false,
                                    56.,
                                    "fit-avif-chart-alt",
                                    cx,
                                ))
                                .into_any_element()
                        } else {
                            div().into_any_element()
                        }),
                )
                .child(
                    h_flex()
                        .w_full()
                        .gap_2()
                        .items_center()
                        .child(div().text_sm().text_color(p.text_secondary).child("From:"))
                        .child(self.date_field(
                            "fit-chart-from",
                            DateTarget::ChartFrom,
                            &self.chart_from,
                            window,
                            p,
                            cx,
                        ))
                        .child(div().text_sm().text_color(p.text_secondary).child("To:"))
                        .child(self.date_field(
                            "fit-chart-to",
                            DateTarget::ChartTo,
                            &self.chart_to,
                            window,
                            p,
                            cx,
                        ))
                        .child(
                            Button::new("fit-chart-month")
                                .icon(LucideIcon::Calendar)
                                .label("Last month")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.chart_from_date = CivilDate::today().add_months(-1);
                                    this.chart_to_date = CivilDate::today();
                                    this.chart_from.update(cx, |i, cx| {
                                        i.set_value(this.chart_from_date.format(), window, cx)
                                    });
                                    this.chart_to.update(cx, |i, cx| {
                                        i.set_value(this.chart_to_date.format(), window, cx)
                                    });
                                    this.reload_chart(cx);
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("fit-chart-year")
                                .icon(LucideIcon::CalendarRange)
                                .label("Last year")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.chart_from_date = CivilDate::today().add_months(-12);
                                    this.chart_to_date = CivilDate::today();
                                    this.chart_from.update(cx, |i, cx| {
                                        i.set_value(this.chart_from_date.format(), window, cx)
                                    });
                                    this.chart_to.update(cx, |i, cx| {
                                        i.set_value(this.chart_to_date.format(), window, cx)
                                    });
                                    this.reload_chart(cx);
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("fit-chart-all")
                                .icon(LucideIcon::Infinity)
                                .label("All time")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    if let Some(db) = this.db.as_ref() {
                                        if let Ok(Some(date)) = db.earliest_process_date() {
                                            if let Some(parsed) = CivilDate::parse(&date) {
                                                this.chart_from_date = parsed;
                                            }
                                        }
                                    }
                                    this.chart_to_date = CivilDate::today();
                                    this.chart_from.update(cx, |i, cx| {
                                        i.set_value(this.chart_from_date.format(), window, cx)
                                    });
                                    this.chart_to.update(cx, |i, cx| {
                                        i.set_value(this.chart_to_date.format(), window, cx)
                                    });
                                    this.reload_chart(cx);
                                    cx.notify();
                                })),
                        ),
                )
                .into_any_element()
        }
    }

    fn render_charts(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut radios = v_flex().w_full().gap_1();
        for kind in ChartKind::all() {
            radios = radios.child(
                Radio::new(format!("fit-chart-{}", kind.label()))
                    .label(kind.label())
                    .checked(self.chart_kind == kind)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.chart_kind = kind;
                        this.reload_chart(cx);
                        cx.notify();
                    })),
            );
        }
        let names = self.chart_names.clone();
        let types: Vec<String> = self
            .chart_exercise
            .as_ref()
            .and_then(|name| self.exercises.iter().find(|e| e.name == *name))
            .map(|ex| {
                let mut list = vec!["All types".to_string()];
                list.extend(
                    self.types
                        .iter()
                        .filter(|t| t.exercise_id == ex.id)
                        .map(|t| t.name.clone()),
                );
                list
            })
            .unwrap_or_else(|| vec!["All types".into()]);
        let mut type_list = v_flex().w_full();
        for (index, ty) in types.into_iter().enumerate() {
            let selected = self.chart_type.as_deref().unwrap_or("All types") == ty;
            let pick = ty.clone();
            type_list = type_list.child(
                div()
                    .id(("fit-chart-type", index))
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .when(selected, |el| el.bg(p.selection))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.chart_type = if pick == "All types" {
                            None
                        } else {
                            Some(pick.clone())
                        };
                        this.reload_chart(cx);
                        cx.notify();
                    }))
                    .child(div().text_sm().text_color(p.text).child(ty)),
            );
        }

        let charts_w = self.charts_w;
        let accent = p.accent;
        h_flex()
            .id("fit-charts-panes")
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
                    .h_full()
                    .flex_shrink_0()
                    .gap_2()
                    .child(Self::group("Chart", p, radios))
                    .child(
                        div()
                            .id("fit-chart-ex-scroll")
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h_0()
                            .child(self.render_exercise_list(
                                "fit-chart-ex",
                                names,
                                self.chart_exercise.as_deref(),
                                self.chart_ex_list.clone(),
                                p,
                                cx,
                                |this, name, _, cx| {
                                    this.chart_exercise = Some(name);
                                    this.chart_type = None;
                                    this.reload_chart(cx);
                                    cx.notify();
                                },
                            )),
                    )
                    .child(Self::group(
                        "Type",
                        p,
                        v_flex().h(px(160.)).child(crate::scroll_pane::vertical(
                            "fit-chart-types",
                            &self.chart_types_scroll,
                            type_list,
                        )),
                    )),
            )
            .child(crate::splitter::handle(
                "fit-charts-h0",
                accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        1,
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
                    .h_full()
                    .min_w_0()
                    .gap_2()
                    .child(self.render_chart_toolbar(window, p, cx))
                    .when(!self.chart_info.is_empty(), |el| {
                        el.child(
                            div()
                                .w_full()
                                .px_3()
                                .py_2()
                                .rounded_lg()
                                .bg(p.hover)
                                .text_xs()
                                .text_color(p.text_secondary)
                                .child(self.chart_info.clone()),
                        )
                    })
                    .child(self.render_series_chart(
                        &self.chart_title,
                        &self.chart_series,
                        if matches!(
                            self.chart_kind,
                            ChartKind::CompareLast | ChartKind::CompareSame
                        ) {
                            ChartAxis::Day
                        } else {
                            ChartAxis::Sample
                        },
                        false,
                        None,
                        None,
                        matches!(
                            self.chart_kind,
                            ChartKind::CompareLast | ChartKind::CompareSame
                        ),
                        p,
                    )),
            )
    }

    fn render_exercises(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let catalog_w = self.catalog_w;
        let accent = p.accent;
        h_flex()
            .id("fit-ex-panes")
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
                    .w(px(catalog_w))
                    .h_full()
                    .flex_shrink_0()
                    .min_w_0()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child(format!("Exercises: ({})", self.exercises.len())),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(div().w(px(160.)).child(crate::field_chrome::wrap(
                                &self.new_exercise,
                                window,
                                cx,
                                Input::new(&self.new_exercise),
                            )))
                            .child(
                                Button::new("fit-add-exercise")
                                    .primary()
                                    .icon(LucideIcon::Plus)
                                    .label("Add exercise")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.add_exercise_from_menu(window, cx);
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h_0()
                            .rounded_lg()
                            .border_1()
                            .border_color(p.border)
                            .bg(p.tile_bg)
                            .overflow_hidden()
                            .child(self.render_catalog_exercises(p, cx)),
                    ),
            )
            .child(crate::splitter::handle(
                "fit-ex-h0",
                accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        2,
                        0,
                        this.catalog_w,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(
                v_flex()
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child(format!("Exercise Types: ({})", self.types.len())),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(div().w(px(160.)).child(crate::field_chrome::wrap(
                                &self.new_type,
                                window,
                                cx,
                                Input::new(&self.new_type),
                            )))
                            .child(
                                Button::new("fit-add-type")
                                    .icon(LucideIcon::Plus)
                                    .label("Add type")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let name = this.new_type.read(cx).value().to_string();
                                        let Some(ex_name) = this.selected_exercise.clone() else {
                                            return;
                                        };
                                        let Some(ex) =
                                            this.exercises.iter().find(|e| e.name == ex_name)
                                        else {
                                            return;
                                        };
                                        if name.trim().is_empty() {
                                            return;
                                        }
                                        if let Some(db) = this.db.as_ref() {
                                            let _ = db.add_type(ex.id, name.trim());
                                        }
                                        this.reload_all(window, cx);
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h_0()
                            .rounded_lg()
                            .border_1()
                            .border_color(p.border)
                            .bg(p.tile_bg)
                            .overflow_hidden()
                            .child(self.render_catalog_types(p, cx)),
                    ),
            )
    }

    fn render_catalog_exercises(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        sync_catalog_list(&self.exercises_list, self.exercises.len());
        let entity = cx.entity().downgrade();
        let palette = *p;
        let body = list(self.exercises_list.clone(), move |ix, _, cx| {
            entity
                .update(cx, |this, cx| this.catalog_exercise_row(ix, &palette, cx))
                .unwrap_or_else(|_| div().into_any_element())
        })
        .size_full();
        v_flex()
            .size_full()
            .child(catalog_header(
                p,
                &[
                    ("", 40.),
                    ("Exercise", 0.),
                    ("Unit", 64.),
                    ("Type Required", 90.),
                    ("Calories per Unit", 110.),
                    ("Local", 140.),
                ],
            ))
            .child(crate::table_list::frame(
                "fit-ex-scroll",
                &self.exercises_list,
                body,
            ))
    }

    fn render_catalog_types(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let visible = self.visible_type_indices();
        sync_catalog_list(&self.types_list, visible.len());
        let entity = cx.entity().downgrade();
        let palette = *p;
        let body = list(self.types_list.clone(), move |ix, _, cx| {
            entity
                .update(cx, |this, cx| {
                    let index = this.visible_type_indices().get(ix).copied().unwrap_or(ix);
                    this.catalog_type_row(index, &palette, cx)
                })
                .unwrap_or_else(|_| div().into_any_element())
        })
        .size_full();
        v_flex()
            .size_full()
            .child(catalog_header(
                p,
                &[
                    ("", 40.),
                    ("Exercise", 0.),
                    ("Exercise Type", 140.),
                    ("Calories Modifier", 110.),
                    ("Local", 140.),
                ],
            ))
            .child(crate::table_list::frame(
                "fit-ty-scroll",
                &self.types_list,
                body,
            ))
    }

    fn visible_type_indices(&self) -> Vec<usize> {
        let Some(name) = self.selected_exercise.as_deref() else {
            return (0..self.types.len()).collect();
        };
        self.types
            .iter()
            .enumerate()
            .filter(|(_, ty)| ty.exercise_name == name)
            .map(|(index, _)| index)
            .collect()
    }

    fn catalog_exercise_row(
        &self,
        index: usize,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(ex) = self.exercises.get(index) else {
            return div().into_any_element();
        };
        let selected = self.selected_exercise.as_deref() == Some(ex.name.as_str());
        let name = ex.name.clone();
        let edit_name = ex.name.clone();
        h_flex()
            .id(("fit-ex-row", index))
            .w_full()
            .h(px(CATALOG_ROW_H))
            .px_2()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .when(selected, |row| row.bg(p.selection))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.selected_exercise = Some(name.clone());
                cx.notify();
            }))
            .context_menu({
                let view = cx.entity();
                move |menu, _, cx| {
                    crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                    let edit_name = edit_name.clone();
                    menu.item(
                        PopupMenuItem::new("Edit exercise")
                            .icon(crate::app_menu::menu_icon(LucideIcon::Pencil))
                            .on_click({
                                let view = view.clone();
                                let edit_name = edit_name.clone();
                                move |_, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.selected_exercise = Some(edit_name.clone());
                                        this.edit_selected_exercise(cx);
                                    });
                                }
                            }),
                    )
                    .item(
                        PopupMenuItem::new("Add dumbbell weights")
                            .icon(crate::app_menu::menu_icon(LucideIcon::Dumbbell))
                            .on_click({
                                let view = view.clone();
                                let edit_name = edit_name.clone();
                                move |_, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.selected_exercise = Some(edit_name.clone());
                                        this.add_dumbbell_weights_to_selected(cx);
                                    });
                                }
                            }),
                    )
                    .item(
                        PopupMenuItem::new("Delete exercise")
                            .icon(crate::app_menu::menu_icon(LucideIcon::Trash))
                            .on_click({
                                let view = view.clone();
                                let edit_name = edit_name.clone();
                                move |_, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.selected_exercise = Some(edit_name.clone());
                                        this.confirm_delete_exercise(cx);
                                    });
                                }
                            }),
                    )
                }
            })
            .child(self.thumb(&ex.name, false, 28.))
            .child(
                div()
                    .flex_1()
                    .text_sm()
                    .text_color(p.text)
                    .child(ex.name.clone()),
            )
            .child(
                div()
                    .w(px(64.))
                    .text_sm()
                    .text_color(p.text)
                    .child(ex.unit.clone()),
            )
            .child(
                div()
                    .w(px(90.))
                    .child(Checkbox::new(("fit-ex-req", index)).checked(ex.is_type_required)),
            )
            .child(
                div()
                    .w(px(110.))
                    .text_sm()
                    .text_color(p.text)
                    .child(format!("{:.1}", ex.calories_per_unit)),
            )
            .child(
                div()
                    .w(px(140.))
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child(ex.name_local.clone()),
            )
            .into_any_element()
    }

    fn catalog_type_row(&self, index: usize, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(ty) = self.types.get(index) else {
            return div().into_any_element();
        };
        let selected = self.selected_type.as_deref() == Some(ty.name.as_str())
            && self.selected_exercise.as_deref() == Some(ty.exercise_name.as_str());
        let type_name = ty.name.clone();
        let exercise_name = ty.exercise_name.clone();
        let type_id = ty.id;
        h_flex()
            .id(("fit-ty-row", index))
            .w_full()
            .h(px(CATALOG_ROW_H))
            .px_2()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .when(selected, |row| row.bg(p.selection))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.selected_exercise = Some(exercise_name.clone());
                this.selected_type = Some(type_name.clone());
                let _ = window;
                cx.notify();
            }))
            .context_menu({
                let view = cx.entity();
                move |menu, _, cx| {
                    crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                    menu.item(
                        PopupMenuItem::new("Edit type")
                            .icon(crate::app_menu::menu_icon(LucideIcon::Pencil))
                            .on_click({
                                let view = view.clone();
                                move |_, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.edit_type(type_id, cx);
                                    });
                                }
                            }),
                    )
                    .item(
                        PopupMenuItem::new("Delete type")
                            .icon(crate::app_menu::menu_icon(LucideIcon::Trash))
                            .on_click({
                                let view = view.clone();
                                move |_, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.confirm_delete_type(type_id, cx);
                                    });
                                }
                            }),
                    )
                }
            })
            .child(self.thumb(&ty.exercise_name, false, 28.))
            .child(
                div()
                    .flex_1()
                    .text_sm()
                    .text_color(p.text)
                    .child(ty.exercise_name.clone()),
            )
            .child(
                div()
                    .w(px(140.))
                    .text_sm()
                    .text_color(p.text)
                    .child(ty.name.clone()),
            )
            .child(
                div()
                    .w(px(110.))
                    .text_sm()
                    .text_color(p.text)
                    .child(format!("{:.1}", ty.calories_modifier)),
            )
            .child(
                div()
                    .w(px(140.))
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child(ty.name_local.clone()),
            )
            .into_any_element()
    }

    fn render_weight(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut radios = v_flex().w_full().gap_1();
        for kind in WeightChartKind::all() {
            radios = radios.child(
                Radio::new(format!("fit-wchart-{}", kind.label()))
                    .label(kind.label())
                    .checked(self.weight_kind == kind)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.weight_kind = kind;
                        this.reload_weight_chart(window, cx);
                        cx.notify();
                    })),
            );
        }
        let mut table = v_flex().w_full();
        table = table.child(
            h_flex()
                .w_full()
                .px_2()
                .text_xs()
                .text_color(p.text_secondary)
                .child(div().w(px(40.)).child(""))
                .child(div().w(px(80.)).child("Weight"))
                .child(div().flex_1().child("Date")),
        );
        table = table.child(crate::scroll_pane::rows(
            &self.weight_scroll,
            window,
            28.,
            self.weights.len(),
            |index| {
                let row = &self.weights[index];
                let selected = self.selected_weight == Some(row.id);
                let id = row.id;

                h_flex()
                    .id(("fit-wrow", index))
                    .w_full()
                    .h(px(28.))
                    .px_2()
                    .items_center()
                    .cursor_pointer()
                    .when(selected, |el| el.bg(p.selection))
                    .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                        this.selected_weight = Some(id);
                        if event.click_count() >= 2 {
                            this.edit_weight_row(id, cx);
                            return;
                        }
                        if let Some(row) = this.weights.iter().find(|r| r.id == id) {
                            this.weight_value.update(cx, |input, cx| {
                                input.set_value(format!("{:.2}", row.value), window, cx);
                            });
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .w(px(40.))
                            .text_xs()
                            .text_color(p.text_secondary)
                            .child(id.to_string()),
                    )
                    .child(
                        div()
                            .w(px(80.))
                            .text_sm()
                            .text_color(p.text)
                            .child(format!("{:.1}", row.value)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_sm()
                            .text_color(p.text)
                            .child(row.date.clone()),
                    )
            },
        ));
        let charts_w = self.charts_w;
        let accent = p.accent;
        h_flex()
            .id("fit-weight-panes")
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
                    .h_full()
                    .flex_shrink_0()
                    .gap_2()
                    .child(Self::group("Chart", p, radios))
                    .child(Self::group(
                        "Add weight",
                        p,
                        v_flex()
                            .gap_2()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(div().w(px(70.)).text_sm().text_color(p.text_secondary).child("Weight:"))
                                    .child(NumberInput::new(&self.weight_value).bg(crate::field_chrome::field_fill(cx))),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(div().w(px(70.)).text_sm().text_color(p.text_secondary).child("Date:"))
                                    .child(self.date_field(
                                        "fit-weight-date",
                                        DateTarget::WeightDate,
                                        &self.weight_date,
                                        window,
                                        p,
                                        cx,
                                    )),
                            )
                            .child(
                                Button::new("fit-add-weight")
                                    .primary()
                                    .icon(LucideIcon::Plus)
                                    .label("Add weight")
                                    .on_click(cx.listener(|this, _, window, cx| this.add_weight(window, cx))),
                            ),
                    ))
                    .child(Self::group(
                        "Commands",
                        p,
                        h_flex()
                            .gap_2()
                            .child(
                                Button::new("fit-del-weight")
                                    .icon(LucideIcon::Trash)
                                    .label("Delete")
                                    .on_click(cx.listener(|this, _, window, cx| this.delete_weight(window, cx))),
                            )
                            .child(
                                Button::new("fit-refresh-weight")
                                    .icon(LucideIcon::RefreshCw)
                                    .label("Refresh")
                                    .on_click(cx.listener(|this, _, window, cx| this.reload_all(window, cx))),
                            ),
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h_0()
                            .rounded_lg()
                            .border_1()
                            .border_color(p.border)
                            .bg(p.tile_bg)
                            .overflow_hidden()
                            .child(crate::scroll_pane::vertical(
                                "fit-weight-scroll",
                                &self.weight_scroll,
                                table,
                            )),
                    ),
            )
            .child(crate::splitter::handle(
                "fit-weight-h0",
                accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        1,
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
                    .h_full()
                    .min_w_0()
                    .gap_2()
                    .child(if self.weight_kind == WeightChartKind::Weight {
                        h_flex()
                            .w_full()
                            .gap_2()
                            .items_center()
                            .child(div().text_sm().text_color(p.text_secondary).child("Period:"))
                            .child(div().text_sm().text_color(p.text).child("Months"))
                            .child(div().text_sm().text_color(p.text_secondary).child("Labels:"))
                            .child(div().text_sm().text_color(p.text).child("Auto"))
                            .child(div().text_sm().text_color(p.text_secondary).child("From:"))
                            .child(self.date_field("fit-w-from", DateTarget::WeightFrom, &self.weight_from, window, p, cx))
                            .child(div().text_sm().text_color(p.text_secondary).child("To:"))
                            .child(self.date_field("fit-w-to", DateTarget::WeightTo, &self.weight_to, window, p, cx))
                            .child(
                                Button::new("fit-w-month").icon(LucideIcon::Calendar).label("Last month").on_click(
                                    cx.listener(|this, _, window, cx| {
                                        this.weight_from_date = CivilDate::today().add_months(-1);
                                        this.weight_to_date = CivilDate::today();
                                        this.weight_from.update(cx, |i, cx| i.set_value(this.weight_from_date.format(), window, cx));
                                        this.weight_to.update(cx, |i, cx| i.set_value(this.weight_to_date.format(), window, cx));
                                        this.reload_weight_chart(window, cx);
                                        cx.notify();
                                    }),
                                ),
                            )
                            .child(
                                Button::new("fit-w-year").icon(LucideIcon::CalendarRange).label("Last year").on_click(
                                    cx.listener(|this, _, window, cx| {
                                        this.weight_from_date = CivilDate::today().add_months(-12);
                                        this.weight_to_date = CivilDate::today();
                                        this.weight_from.update(cx, |i, cx| i.set_value(this.weight_from_date.format(), window, cx));
                                        this.weight_to.update(cx, |i, cx| i.set_value(this.weight_to_date.format(), window, cx));
                                        this.reload_weight_chart(window, cx);
                                        cx.notify();
                                    }),
                                ),
                            )
                            .child(
                                Button::new("fit-w-all").icon(LucideIcon::Infinity).label("All time").on_click(
                                    cx.listener(|this, _, window, cx| {
                                        if let Some(db) = this.db.as_ref() {
                                            if let Ok(Some(date)) = db.earliest_weight_date() {
                                                if let Some(parsed) = CivilDate::parse(&date) {
                                                    this.weight_from_date = parsed;
                                                }
                                            }
                                        }
                                        this.weight_to_date = CivilDate::today();
                                        this.weight_from.update(cx, |i, cx| i.set_value(this.weight_from_date.format(), window, cx));
                                        this.weight_to.update(cx, |i, cx| i.set_value(this.weight_to_date.format(), window, cx));
                                        this.reload_weight_chart(window, cx);
                                        cx.notify();
                                    }),
                                ),
                            )
                            .child(
                                Button::new("fit-w-update")
                                    .icon(LucideIcon::RefreshCw)
                                    .label("Refresh")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.reload_weight_chart(window, cx);
                                        cx.notify();
                                    })),
                            )
                            .into_any_element()
                    } else {
                        h_flex()
                            .w_full()
                            .gap_2()
                            .items_center()
                            .child(div().text_sm().text_color(p.text_secondary).child("Labels:"))
                            .child(div().text_sm().text_color(p.text).child("Auto"))
                            .child(div().text_sm().text_color(p.text_secondary).child("Number of months"))
                            .child(div().w(px(80.)).child(NumberInput::new(&self.compare_input).bg(crate::field_chrome::field_fill(cx))))
                            .child(div().flex_1())
                            .child(
                                Button::new("fit-w-update-compare")
                                    .icon(LucideIcon::RefreshCw)
                                    .label("Refresh")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.reload_weight_chart(window, cx);
                                        cx.notify();
                                    })),
                            )
                            .into_any_element()
                    })
                    .child({
                        let values: Vec<f64> = self
                            .weight_series
                            .first()
                            .map(|(_, pts)| pts.iter().map(|(_, v)| *v).collect())
                            .unwrap_or_default();
                        let footer = if self.weight_kind == WeightChartKind::Weight && !values.is_empty() {
                            let min = values.iter().copied().fold(f64::MAX, f64::min);
                            let max = values.iter().copied().fold(f64::MIN, f64::max);
                            let avg = values.iter().sum::<f64>() / values.len() as f64;
                            let change = values.last().copied().unwrap_or(0.0)
                                - values.first().copied().unwrap_or(0.0);
                            Some(format!(
                                "Min: {} kg | Max: {} kg | Avg: {avg:.1} kg | Change: {change:+.1} kg",
                                format_weight_stat(min),
                                format_weight_stat(max),
                            ))
                        } else {
                            None
                        };
                        let hline = if self.weight_kind == WeightChartKind::Weight {
                            values.last().copied()
                        } else {
                            None
                        };
                        self.render_series_chart(
                            "Weight Progress",
                            &self.weight_series,
                            if self.weight_kind == WeightChartKind::Weight {
                                ChartAxis::Year
                            } else {
                                ChartAxis::Day
                            },
                            true,
                            hline,
                            footer,
                            false,
                            p,
                        )
                    }),
            )
    }

    fn render_statistics(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let preview = Self::selected_text(&self.records_exercise, cx);
        let mut table = v_flex().w_full();
        match self.stats_mode {
            StatsMode::Records => {
                table = table.child(
                    h_flex()
                        .w_full()
                        .px_2()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child(div().w(px(140.)).child("Exercise"))
                        .child(div().w(px(100.)).child("Type"))
                        .child(div().w(px(80.)).child("All-Time Value"))
                        .child(div().w(px(70.)).child("All-Time Unit"))
                        .child(div().w(px(180.)).child("All-Time Date"))
                        .child(div().w(px(80.)).child("Year Value"))
                        .child(div().w(px(70.)).child("Year Unit"))
                        .child(div().flex_1().child("Year Date")),
                );
                let today = CivilDate::today();
                table =
                    table.child(crate::scroll_pane::rows(
                        &self.stats_scroll,
                        window,
                        28.,
                        self.stats_records.len(),
                        |index| {
                            let (all, year) = &self.stats_records[index];
                            h_flex()
                                .id(("fit-stat", index))
                                .w_full()
                                .h(px(28.))
                                .px_2()
                                .items_center()
                                .child(
                                    div()
                                        .w(px(140.))
                                        .text_sm()
                                        .text_color(p.text)
                                        .truncate()
                                        .child(all.exercise_name.clone()),
                                )
                                .child(
                                    div()
                                        .w(px(100.))
                                        .text_sm()
                                        .text_color(p.text)
                                        .truncate()
                                        .child(all.type_name.clone()),
                                )
                                .child(
                                    div()
                                        .w(px(80.))
                                        .text_sm()
                                        .text_color(p.text)
                                        .child(format!("{:.0}", all.value)),
                                )
                                .child(
                                    div()
                                        .w(px(70.))
                                        .text_sm()
                                        .text_color(p.text)
                                        .child(all.unit.clone()),
                                )
                                .child(
                                    div()
                                        .w(px(180.))
                                        .text_xs()
                                        .text_color(p.text)
                                        .child(decorate_record_date(&all.date, today)),
                                )
                                .child(
                                    div().w(px(80.)).text_sm().text_color(p.text).child(
                                        year.as_ref()
                                            .map(|r| format!("{:.0}", r.value))
                                            .unwrap_or_default(),
                                    ),
                                )
                                .child(div().w(px(70.)).text_sm().text_color(p.text).child(
                                    year.as_ref().map(|r| r.unit.clone()).unwrap_or_default(),
                                ))
                                .child(
                                    div().flex_1().text_xs().text_color(p.text).child(
                                        year.as_ref()
                                            .map(|r| decorate_record_date(&r.date, today))
                                            .unwrap_or_default(),
                                    ),
                                )
                        },
                    ));
            }
            StatsMode::LastExercises => {
                table = table.child(
                    h_flex()
                        .w_full()
                        .px_2()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child(div().flex_1().child("Exercise"))
                        .child(div().w(px(160.)).child("Last Execution Date"))
                        .child(div().w(px(90.)).child("Days Ago")),
                );
                table = table.child(crate::scroll_pane::rows(
                    &self.stats_scroll,
                    window,
                    28.,
                    self.last_exercises.len(),
                    |index| {
                        let row = &self.last_exercises[index];
                        h_flex()
                            .id(("fit-last", index))
                            .w_full()
                            .h(px(28.))
                            .px_2()
                            .items_center()
                            .child(
                                div()
                                    .flex_1()
                                    .text_sm()
                                    .text_color(p.text)
                                    .truncate()
                                    .child(row.name.clone()),
                            )
                            .child(
                                div()
                                    .w(px(160.))
                                    .text_sm()
                                    .text_color(p.text)
                                    .child(row.date.clone()),
                            )
                            .child(
                                div()
                                    .w(px(90.))
                                    .text_sm()
                                    .text_color(p.text)
                                    .child(row.days_ago.to_string()),
                            )
                    },
                ));
            }
            StatsMode::CheckSteps => {
                table = table.child(
                    h_flex()
                        .w_full()
                        .px_2()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child(div().w(px(120.)).child("Issue Type"))
                        .child(div().w(px(120.)).child("Date"))
                        .child(div().flex_1().child("Details")),
                );
                table = table.child(crate::scroll_pane::rows(
                    &self.stats_scroll,
                    window,
                    28.,
                    self.steps_rows.len(),
                    |index| {
                        let (kind, date, details) = &self.steps_rows[index];
                        h_flex()
                            .id(("fit-steps", index))
                            .w_full()
                            .h(px(28.))
                            .px_2()
                            .items_center()
                            .child(
                                div()
                                    .w(px(120.))
                                    .text_sm()
                                    .text_color(p.text)
                                    .child(kind.clone()),
                            )
                            .child(
                                div()
                                    .w(px(120.))
                                    .text_sm()
                                    .text_color(p.text)
                                    .child(date.clone()),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .text_sm()
                                    .text_color(p.text)
                                    .child(details.clone()),
                            )
                    },
                ));
            }
            StatsMode::Goals => {
                table = table.child(
                    h_flex()
                        .w_full()
                        .px_2()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child(div().w(px(160.)).child("Exercise"))
                        .child(div().w(px(60.)).child("Unit"))
                        .child(div().w(px(110.)).child("Current Progress"))
                        .child(div().w(px(110.)).child("Last Month Goal"))
                        .child(div().w(px(90.)).child("Max Goal"))
                        .child(div().w(px(140.)).child("Remaining to Last Month"))
                        .child(div().w(px(120.)).child("Remaining to Max"))
                        .child(div().w(px(150.)).child("Daily Needed (Last Month)"))
                        .child(div().flex_1().child("Daily Needed (Max)")),
                );
                table = table.child(crate::scroll_pane::rows(
                    &self.stats_scroll,
                    window,
                    28.,
                    self.goal_rows.len(),
                    |index| {
                        let row = &self.goal_rows[index];
                        h_flex()
                            .id(("fit-goal", index))
                            .w_full()
                            .h(px(28.))
                            .px_2()
                            .items_center()
                            .child(
                                div()
                                    .w(px(160.))
                                    .text_sm()
                                    .text_color(p.text)
                                    .truncate()
                                    .child(row.first().cloned().unwrap_or_default()),
                            )
                            .child(
                                div()
                                    .w(px(60.))
                                    .text_sm()
                                    .text_color(p.text)
                                    .child(row.get(1).cloned().unwrap_or_default()),
                            )
                            .child(
                                div()
                                    .w(px(110.))
                                    .text_sm()
                                    .text_color(p.text)
                                    .child(row.get(2).cloned().unwrap_or_default()),
                            )
                            .child(
                                div()
                                    .w(px(110.))
                                    .text_sm()
                                    .text_color(p.text)
                                    .child(row.get(3).cloned().unwrap_or_default()),
                            )
                            .child(
                                div()
                                    .w(px(90.))
                                    .text_sm()
                                    .text_color(p.text)
                                    .child(row.get(4).cloned().unwrap_or_default()),
                            )
                            .child(
                                div()
                                    .w(px(140.))
                                    .text_sm()
                                    .text_color(p.text)
                                    .child(row.get(5).cloned().unwrap_or_default()),
                            )
                            .child(
                                div()
                                    .w(px(120.))
                                    .text_sm()
                                    .text_color(p.text)
                                    .child(row.get(6).cloned().unwrap_or_default()),
                            )
                            .child(
                                div()
                                    .w(px(150.))
                                    .text_sm()
                                    .text_color(p.text)
                                    .child(row.get(7).cloned().unwrap_or_default()),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .text_sm()
                                    .text_color(p.text)
                                    .child(row.get(8).cloned().unwrap_or_default()),
                            )
                    },
                ));
            }
        }

        h_flex()
            .size_full()
            .gap_3()
            .p_3()
            .child(
                v_flex()
                    .w(px(300.))
                    .h_full()
                    .flex_shrink_0()
                    .gap_2()
                    .child(Self::group(
                        "Records",
                        p,
                        v_flex()
                            .gap_2()
                            .child(
                                Select::new(&self.records_exercise)
                                    .bg(crate::field_chrome::field_fill(cx)),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(p.text_secondary)
                                            .child("Record count:"),
                                    )
                                    .child(
                                        NumberInput::new(&self.record_count)
                                            .bg(crate::field_chrome::field_fill(cx)),
                                    ),
                            )
                            .child(
                                Button::new("fit-records")
                                    .icon(LucideIcon::Trophy)
                                    .label("Refresh")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.stats_mode = StatsMode::Records;
                                        this.reload_statistics(cx);
                                    })),
                            ),
                    ))
                    .child(
                        Button::new("fit-last-ex")
                            .icon(LucideIcon::Calendar)
                            .label("Last exercises")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.stats_mode = StatsMode::LastExercises;
                                this.reload_statistics(cx);
                            })),
                    )
                    .child(
                        Button::new("fit-check-steps")
                            .icon(LucideIcon::Footprints)
                            .label("Check steps")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.stats_mode = StatsMode::CheckSteps;
                                this.reload_statistics(cx);
                            })),
                    )
                    .child(
                        Button::new("fit-goals")
                            .icon(LucideIcon::Target)
                            .label("Goal tips")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.stats_mode = StatsMode::Goals;
                                this.reload_statistics(cx);
                            })),
                    )
                    .child(
                        div()
                            .w_full()
                            .h(px(150.))
                            .rounded_lg()
                            .border_1()
                            .border_color(p.border)
                            .bg(p.tile_bg)
                            .overflow_hidden()
                            .child(if preview != "All exercises" && !preview.is_empty() {
                                self.stats_preview_slot(&preview, cx)
                            } else if let Some(name) = self.selected_exercise.clone() {
                                self.stats_preview_slot(&name, cx)
                            } else {
                                div().into_any_element()
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .h_full()
                    .min_h_0()
                    .min_w_0()
                    .rounded_lg()
                    .border_1()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .overflow_hidden()
                    .child(crate::scroll_pane::vertical(
                        "fit-stats-scroll",
                        &self.stats_scroll,
                        table,
                    )),
            )
    }

    fn render_series_chart(
        &self,
        title: &str,
        series: &[(String, Vec<(String, f64)>)],
        axis: ChartAxis,
        fit_y: bool,
        hline: Option<f64>,
        footer: Option<String>,
        compare_style: bool,
        p: &Palette,
    ) -> impl IntoElement {
        let by_day = axis == ChartAxis::Day;
        let mut y_min = if fit_y { f64::MAX } else { 0.0_f64 };
        let mut y_max = if fit_y { f64::MIN } else { 1.0_f64 };
        for (_, points) in series {
            for (_, value) in points {
                y_max = y_max.max(*value);
                y_min = y_min.min(*value);
            }
        }
        if fit_y {
            if !y_min.is_finite() || !y_max.is_finite() {
                y_min = 0.0;
                y_max = 1.0;
            } else {
                let pad = ((y_max - y_min) * 0.08).max(0.5);
                y_min = (y_min - pad).max(0.0);
                y_max += pad;
            }
        }
        if (y_max - y_min).abs() < 0.001 {
            y_max = y_min + 1.0;
        }
        let series = series.to_vec();
        let labels = series
            .first()
            .map(|(_, pts)| pts.clone())
            .unwrap_or_default();
        let paint = series.clone();
        v_flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .gap_2()
            .child(
                div()
                    .w_full()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .flex()
                    .justify_center()
                    .child(title.to_string()),
            )
            .child(
                h_flex()
                    .gap_3()
                    .children(series.iter().enumerate().map(|(i, (name, _))| {
                        div()
                            .text_xs()
                            .text_color(hexa(COMPARE_COLORS[i % COMPARE_COLORS.len()], 1.0))
                            .child(name.clone())
                    })),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h(px(280.))
                    .w_full()
                    .child({
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                paint_axes(window, bounds, y_min, y_max, hexa(0x00_00_00, 0.12));
                                if let Some(value) = hline {
                                    paint_hline(
                                        window,
                                        bounds,
                                        value,
                                        y_min,
                                        y_max,
                                        hexa(0xCC_58_4C, 0.85),
                                    );
                                }
                                // Python compare charts: older months dashed first, current solid on top.
                                let order: Vec<usize> = if compare_style && paint.len() > 1 {
                                    (1..paint.len()).chain(std::iter::once(0)).collect()
                                } else {
                                    (0..paint.len()).collect()
                                };
                                for i in order {
                                    let Some((_, points)) = paint.get(i) else {
                                        continue;
                                    };
                                    let color = hexa(COMPARE_COLORS[i % COMPARE_COLORS.len()], 1.0);
                                    let current = compare_style && i == 0;
                                    let dashed = compare_style && i != 0;
                                    paint_polyline(
                                        window,
                                        bounds,
                                        points,
                                        y_min,
                                        y_max,
                                        by_day,
                                        color,
                                        dashed,
                                        if current { 2.4 } else { 1.8 },
                                        compare_style,
                                    );
                                }
                            },
                        )
                        .absolute()
                        .inset_0()
                    })
                    .child(chart_axis_labels(
                        &labels,
                        y_min,
                        y_max,
                        axis,
                        p.text_secondary,
                    )),
            )
            .when(footer.is_some(), |el| {
                el.child(
                    div()
                        .w_full()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .flex()
                        .justify_center()
                        .child(footer.clone().unwrap_or_default()),
                )
            })
    }

    fn render_calendar(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let model = self.cal;
        let today = CivilDate::today();
        let weeks = model.weeks();
        let mut grid = v_flex().w(px(294.)).p_2().gap_1().child(
            h_flex()
                .w_full()
                .items_center()
                .child(
                    Button::new("fit-cal-prev")
                        .ghost()
                        .icon(LucideIcon::ChevronLeft)
                        .tooltip("Previous month")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.cal.shift_months(-1);
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .flex_1()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(format!("{} {}", model.title_month(), model.title_year())),
                )
                .child(
                    Button::new("fit-cal-next")
                        .ghost()
                        .icon(LucideIcon::ChevronRight)
                        .tooltip("Next month")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.cal.shift_months(1);
                            cx.notify();
                        })),
                ),
        );
        grid = grid.child(h_flex().w_full().children(WEEKDAYS.iter().map(|label| {
            div()
                .flex_1()
                .text_xs()
                .text_color(p.text_secondary)
                .flex()
                .justify_center()
                .child(*label)
        })));
        for (week_i, week) in weeks.iter().enumerate() {
            let mut row = h_flex().w_full().h(px(32.));
            for (day_i, date) in week.iter().copied().enumerate() {
                let selected = date == model.selected;
                let in_month = date.month == model.view_month;
                row = row.child(
                    div()
                        .id(("fit-cal", week_i * 7 + day_i))
                        .flex_1()
                        .h_full()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.apply_calendar_date(date, window, cx);
                        }))
                        .child(
                            div()
                                .size_full()
                                .rounded(px(4.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_sm()
                                .text_color(if in_month { p.text } else { p.text_secondary })
                                .when(selected, |el| {
                                    el.border_1().border_color(p.accent).bg(p.selection)
                                })
                                .when(!selected && date == today, |el| el.text_color(p.accent))
                                .child(date.day.to_string()),
                        ),
                );
            }
            grid = grid.child(row);
        }
        div()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .shadow_lg()
            .child(grid)
    }

    fn add_sets_by_voice(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let root = self.project_root.clone();
        let selected = self.selected_exercise.clone().unwrap_or_default();
        let selected_type = Self::selected_text(&self.type_select, cx);
        let catalog = self
            .exercises
            .iter()
            .map(|exercise| format!("{} ({})", exercise.name, exercise.name_local))
            .collect::<Vec<_>>()
            .join("\n");
        let date = CivilDate::parse(&self.date_input.read(cx).value())
            .unwrap_or(CivilDate::today())
            .format();
        self.status = "Recording voice…".into();
        cx.notify();
        let (cancel, toast) = crate::toast::begin_http(cx, "Recording voice…");
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let wav = crate::speech::record_wav(&root, 6)?;
                    let transcript = crate::ai::transcribe(&root, &wav, "audio/wav")?;
                    let prompt = crate::ai::build_prompt(
                        &root,
                        "fitness_voice_sets_to_tsv",
                        &[
                            ("RAW_DATA", &transcript),
                            ("EXERCISES", &catalog),
                            ("SELECTED_EXERCISE", &selected),
                            (
                                "SELECTED_TYPE",
                                if selected_type.is_empty() {
                                    "(none)"
                                } else {
                                    &selected_type
                                },
                            ),
                        ],
                    )?;
                    let outcome = crate::ai::ask(&root, &prompt, &[], None);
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
                        let mut rows = Vec::new();
                        for row in crate::ai::tsv_rows(&text) {
                            if row.len() < 3 {
                                continue;
                            }
                            rows.push((row[0].clone(), row[1].clone(), row[2].clone()));
                        }
                        if rows.is_empty() {
                            this.status = "Voice result has no sets".into();
                        } else {
                            this.pending_save = Some(PendingSave::Sets { date, rows });
                            this.status = "Review the voice sets before saving".into();
                        }
                        let _ = window;
                    }
                    Err(err) => this.status = format!("Voice failed: {err:#}"),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn generate_workout(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity();
        let dark = self.dark;
        crate::text_result::prompt_text(
            cx,
            dark,
            "Workout settings",
            "male\n28\nStrength",
            move |cx, settings| {
                let mut lines = settings.lines();
                let gender = lines.next().unwrap_or("male").trim().to_string();
                let duration = lines
                    .next()
                    .and_then(|value| value.trim().parse::<i64>().ok())
                    .unwrap_or(28);
                let preferences = lines.collect::<Vec<_>>().join("\n");
                let preferences = if preferences.trim().is_empty() {
                    "Strength".to_string()
                } else {
                    preferences
                };
                let _ = view.update(cx, |this, cx| {
                    this.generate_workout_with(gender, duration, preferences, cx);
                });
            },
        );
    }

    fn generate_workout_with(
        &mut self,
        gender: String,
        duration: i64,
        preferences: String,
        cx: &mut Context<Self>,
    ) {
        let root = self.project_root.clone();
        let catalog = self
            .exercises
            .iter()
            .map(|exercise| {
                format!(
                    "{} ({}) | unit {}",
                    exercise.name, exercise.name_local, exercise.unit
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let recent = self
            .db
            .as_ref()
            .and_then(|db| db.recent_sets(100).ok())
            .unwrap_or_default()
            .into_iter()
            .map(|row| {
                format!(
                    "{} {} {} {}",
                    row.exercise_name, row.type_name, row.value, row.date
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        self.status = "Generating workout…".into();
        cx.notify();
        let gender_save = gender.clone();
        let (cancel, toast) = crate::toast::begin_http(cx, "Generating workout…");
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let outcome = {
                        let prompt = crate::ai::build_prompt(
                            &root,
                            "fitness_workout_generate",
                            &[
                                ("GENDER", &gender),
                                ("DURATION_MIN", &duration.to_string()),
                                ("WORKOUT_PREFERENCES", &preferences),
                                ("EXERCISES", &catalog),
                                ("RECENT_SETS", &recent),
                            ],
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
                        let mut title = format!("Workout {}", CivilDate::today().format());
                        let mut items = Vec::new();
                        for row in crate::ai::tsv_rows(&text) {
                            if row.len() >= 2 && row[0].eq_ignore_ascii_case("Title") {
                                title = row[1].clone();
                            } else if row.len() >= 3 && !row[0].eq_ignore_ascii_case("Exercise") {
                                items.push(row);
                            }
                        }
                        let rows = items
                            .iter()
                            .filter(|row| row.len() >= 3)
                            .map(|row| (row[0].clone(), row[1].clone(), row[2].clone()))
                            .collect::<Vec<_>>();
                        this.pending_save = Some(PendingSave::Workout {
                            title: title.clone(),
                            gender: gender_save.clone(),
                            duration,
                            date: CivilDate::today().format(),
                            rows,
                        });
                        this.status = format!("Review {title} before saving");
                        let _ = window;
                    }
                    Err(err) => this.status = format!("Workout AI failed: {err:#}"),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn add_exercise_to_workout(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(workout_id) = self.selected_workout else {
            self.status = "Select a workout".into();
            cx.notify();
            return;
        };
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let Some(exercise) = db.exercise_by_name(name).ok().flatten() else {
            return;
        };
        let (type_id, value) = db
            .last_process_for(exercise.id)
            .ok()
            .flatten()
            .unwrap_or((-1, String::new()));
        let type_name = db
            .types_for(exercise.id)
            .unwrap_or_default()
            .into_iter()
            .find(|item| item.id == type_id)
            .map(|item| item.name)
            .unwrap_or_default();
        let order = self.workout_items.len() as i64;
        let _ = db.add_workout_item(workout_id, &exercise, type_id, &type_name, &value, order);
        self.reload_workout_items();
        self.status = format!("Added {name}");
        cx.notify();
    }

    fn request_exercise_picker(
        &mut self,
        multi: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = cx.entity();
        window.defer(cx, move |window, cx| {
            let _ = view.update(cx, |this, cx| {
                this.open_exercise_picker(multi, window, cx);
            });
        });
    }

    fn open_exercise_picker(&mut self, multi: bool, window: &mut Window, cx: &mut Context<Self>) {
        if multi && self.selected_workout.is_none() {
            self.status = "Select a workout".into();
            cx.notify();
            return;
        }
        let names = self
            .db
            .as_ref()
            .and_then(|db| db.exercises_by_frequency(500).ok())
            .unwrap_or_default();
        if names.is_empty() {
            self.status = "No exercises are available to select.".into();
            cx.notify();
            return;
        }
        let filter = cx.new(|cx| InputState::new(window, cx).placeholder("Filter exercises…"));
        self._picker_filter = Some(cx.subscribe(&filter, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        }));
        let selected = if multi {
            Vec::new()
        } else {
            self.selected_exercise.clone().into_iter().collect()
        };
        self.exercise_picker = Some(ExercisePicker {
            multi,
            names,
            selected,
            hover: None,
            filter,
            list: ListState::new(0, ListAlignment::Top, px(480.))
                .with_uniform_item_height(px(PICKER_TILE_H + PICKER_GAP)),
        });
        cx.notify();
        window.refresh();
        let filter = self
            .exercise_picker
            .as_ref()
            .map(|picker| picker.filter.clone());
        if let Some(filter) = filter {
            window.defer(cx, move |window, cx| {
                filter.update(cx, |input, cx| input.focus(window, cx));
                window.refresh();
            });
        }
    }

    fn close_exercise_picker(&mut self, cx: &mut Context<Self>) {
        self.exercise_picker = None;
        self._picker_filter = None;
        cx.notify();
    }

    fn picker_filtered_names(&self, cx: &App) -> Vec<String> {
        let Some(picker) = self.exercise_picker.as_ref() else {
            return Vec::new();
        };
        let needle = picker.filter.read(cx).value().to_lowercase();
        picker
            .names
            .iter()
            .filter(|name| {
                if needle.is_empty() {
                    return true;
                }
                let local = self
                    .exercises
                    .iter()
                    .find(|exercise| exercise.name == **name)
                    .map(|exercise| exercise.name_local.to_lowercase())
                    .unwrap_or_default();
                name.to_lowercase().contains(&needle) || local.contains(&needle)
            })
            .cloned()
            .collect()
    }

    fn picker_click(&mut self, name: String, cx: &mut Context<Self>) {
        let Some(picker) = self.exercise_picker.as_mut() else {
            return;
        };
        if picker.multi {
            if let Some(index) = picker.selected.iter().position(|item| item == &name) {
                picker.selected.remove(index);
            } else {
                picker.selected.push(name);
            }
        } else {
            picker.selected = vec![name];
        }
        cx.notify();
    }

    fn picker_activate(&mut self, name: String, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(picker) = self.exercise_picker.as_mut() {
            if picker.multi {
                if !picker.selected.iter().any(|item| item == &name) {
                    picker.selected.push(name);
                }
            } else {
                picker.selected = vec![name];
            }
        }
        self.accept_exercise_picker(window, cx);
        window.refresh();
    }

    fn accept_exercise_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(picker) = self.exercise_picker.as_ref() else {
            return;
        };
        if picker.selected.is_empty() {
            return;
        }
        let multi = picker.multi;
        let selected = picker.selected.clone();
        self.exercise_picker = None;
        self._picker_filter = None;
        if multi {
            for name in &selected {
                self.add_exercise_to_workout(name, cx);
            }
        } else if let Some(name) = selected.first() {
            self.apply_exercise(name, window, cx);
        }
        cx.notify();
    }

    fn render_exercise_picker(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let picker = self.exercise_picker.as_ref()?;
        let names = self.picker_filtered_names(cx);
        let dialog_w = (px_f32(window.viewport_size().width) * 0.92).clamp(520., 1400.);
        let dialog_h = (px_f32(window.viewport_size().height) * 0.90).clamp(420., 980.);
        let inner_w = (dialog_w - 48.).max(PICKER_TILE_W);
        let cols = ((inner_w + PICKER_GAP) / (PICKER_TILE_W + PICKER_GAP))
            .floor()
            .max(1.) as usize;
        let rows = names.len().div_ceil(cols);
        if picker.list.item_count() != rows {
            picker
                .list
                .reset_with_uniform_height(rows, px(PICKER_TILE_H + PICKER_GAP));
        }
        let title = if picker.multi {
            "Select Exercises"
        } else {
            "Select Exercise"
        };
        let count_label = if picker.multi {
            match picker.selected.len() {
                0 => "No exercises selected".to_string(),
                1 => "1 exercise selected".to_string(),
                count => format!("{count} exercises selected"),
            }
        } else {
            String::new()
        };
        let accept_label = if picker.multi {
            match picker.selected.len() {
                0 | 1 => "Add exercise".to_string(),
                count => format!("Add exercises ({count})"),
            }
        } else {
            "OK".to_string()
        };
        let can_accept = !picker.selected.is_empty();
        let multi = picker.multi;
        let selected = picker.selected.clone();
        let hover = picker.hover.clone();
        let list_state = picker.list.clone();
        let filter = picker.filter.clone();
        let entity = cx.entity().downgrade();
        let palette = *p;
        let row_names = names.clone();
        let body = list_state.clone();
        let grid = list(body, move |row, _, cx| {
            entity
                .update(cx, |this, cx| {
                    this.picker_row(
                        row,
                        cols,
                        &row_names,
                        &selected,
                        hover.as_deref(),
                        &palette,
                        cx,
                    )
                })
                .unwrap_or_else(|_| div().into_any_element())
        })
        .size_full();

        Some(
            div()
                .id("fit-exercise-picker")
                .absolute()
                .inset_0()
                .occlude()
                .bg(gpui_kit::hsla(0., 0., 0., 0.45))
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    v_flex()
                        .id("fit-exercise-picker-panel")
                        .w(px(dialog_w))
                        .h(px(dialog_h))
                        .gap_3()
                        .p_4()
                        .rounded_lg()
                        .border_1()
                        .border_color(p.border)
                        .bg(if self.dark {
                            hexa(0x1E_1E_1E, 1.0)
                        } else {
                            hexa(0xFF_FF_FF, 1.0)
                        })
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(
                            div()
                                .text_lg()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text)
                                .child(title),
                        )
                        .child(
                            Input::new(&filter)
                                .bg(crate::field_chrome::field_fill(cx))
                                .prefix(crate::field_chrome::search_prefix(cx)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_h_0()
                                .w_full()
                                .child(crate::table_list::frame(
                                    "fit-exercise-picker-grid",
                                    &list_state,
                                    grid,
                                )),
                        )
                        .child(
                            h_flex()
                                .w_full()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .flex_1()
                                        .text_sm()
                                        .text_color(p.text_secondary)
                                        .child(count_label),
                                )
                                .child(
                                    Button::new("fit-picker-cancel")
                                        .icon(LucideIcon::X)
                                        .label("Cancel")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.close_exercise_picker(cx);
                                            window.refresh();
                                        })),
                                )
                                .child(
                                    Button::new("fit-picker-ok")
                                        .primary()
                                        .icon(if multi {
                                            LucideIcon::Plus
                                        } else {
                                            LucideIcon::CircleCheck
                                        })
                                        .label(accept_label)
                                        .disabled(!can_accept)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.accept_exercise_picker(window, cx);
                                            window.refresh();
                                        })),
                                ),
                        ),
                )
                .into_any_element(),
        )
    }

    fn picker_row(
        &self,
        row: usize,
        cols: usize,
        names: &[String],
        selected: &[String],
        hover: Option<&str>,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let start = row * cols;
        let mut line = h_flex().w_full().gap(px(PICKER_GAP)).h(px(PICKER_TILE_H));
        for col in 0..cols {
            let Some(name) = names.get(start + col).cloned() else {
                break;
            };
            line = line.child(self.picker_tile(&name, selected, hover, p, cx));
        }
        line.into_any_element()
    }

    fn picker_tile(
        &self,
        name: &str,
        selected: &[String],
        hover: Option<&str>,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let is_selected = selected.iter().any(|item| item == name);
        let local = self
            .exercises
            .iter()
            .find(|exercise| exercise.name == name)
            .map(|exercise| exercise.name_local.clone())
            .unwrap_or_default();
        let label = if self.dumbbells.contains(name) {
            format!("🏋️ {name}")
        } else {
            name.to_string()
        };
        let preview = if hover == Some(name) {
            self.exercise_preview(name, false, PICKER_PREVIEW, "fit-avif-picker", cx)
        } else {
            self.thumb(name, true, PICKER_PREVIEW)
        };
        let click_name = name.to_string();
        let hover_name = name.to_string();
        div()
            .id(format!("fit-picker-tile-{name}"))
            .w(px(PICKER_TILE_W))
            .h(px(PICKER_TILE_H))
            .p_2()
            .rounded_md()
            .border_1()
            .overflow_hidden()
            .bg(if self.dark {
                hexa(0x2A_2A_2A, 1.0)
            } else {
                hexa(0xFF_FF_FF, 1.0)
            })
            .cursor_pointer()
            .when(is_selected, |el| el.bg(p.selection).border_color(p.accent))
            .when(!is_selected, |el| {
                el.border_color(p.border).hover(|el| el.bg(p.hover))
            })
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                let Some(picker) = this.exercise_picker.as_mut() else {
                    return;
                };
                if *hovered {
                    picker.hover = Some(hover_name.clone());
                } else if picker.hover.as_deref() == Some(hover_name.as_str()) {
                    picker.hover = None;
                }
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    if event.click_count >= 2 {
                        this.picker_activate(click_name.clone(), window, cx);
                    } else {
                        this.picker_click(click_name.clone(), cx);
                    }
                    cx.stop_propagation();
                }),
            )
            .child(
                v_flex()
                    .size_full()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .relative()
                            .size(px(PICKER_PREVIEW))
                            .overflow_hidden()
                            .child(preview)
                            .when(is_selected, |el| {
                                el.child(
                                    div()
                                        .absolute()
                                        .inset_0()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .bg(gpui_kit::hsla(0., 0., 0., 0.35))
                                        .child(
                                            Icon::new(LucideIcon::SquareCheck)
                                                .with_size(px(36.))
                                                .text_color(gpui_kit::white()),
                                        ),
                                )
                            }),
                    )
                    .child(div().w_full().text_xs().text_color(p.text).child(label))
                    .when(!local.is_empty(), |el| {
                        el.child(
                            div()
                                .w_full()
                                .text_xs()
                                .text_color(p.text_secondary)
                                .child(local),
                        )
                    }),
            )
            .into_any_element()
    }

    fn start_workout_session(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self
            .workout_items
            .iter()
            .find(|item| !item.is_done)
            .cloned()
        else {
            self.status = "No incomplete workout items".into();
            cx.notify();
            return;
        };
        // The session shows the exercise with the timer; Add set logs the confirmed value.
        self.session_active = true;
        self.selected_workout_item = Some(item.id);
        self.open_lightbox(item.exercise_name.clone(), window, cx);
        if is_seconds_unit(
            &self
                .exercises
                .iter()
                .find(|ex| ex.name == item.exercise_name)
                .map(|ex| ex.unit.clone())
                .unwrap_or_default(),
        ) {
            let total = item
                .target_value
                .trim()
                .parse::<f64>()
                .unwrap_or(0.0)
                .round() as i64;
            let (minutes, seconds) = split_seconds(total);
            self.lightbox_minutes.update(cx, |input, cx| {
                input.set_value(minutes.to_string(), window, cx);
            });
            self.lightbox_seconds.update(cx, |input, cx| {
                input.set_value(seconds.to_string(), window, cx);
            });
        } else if !item.target_value.trim().is_empty() {
            self.lightbox_value.update(cx, |input, cx| {
                input.set_value(item.target_value.clone(), window, cx);
            });
        }
        self.status = format!(
            "Next: {} · confirm the value when finished",
            item.exercise_name
        )
        .into();
        cx.notify();
    }

    /// Done logs the item's target as a set for today; clearing Done removes that set.
    fn set_workout_item_done(
        &mut self,
        item_id: i64,
        done: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(item) = self
            .workout_items
            .iter()
            .find(|row| row.id == item_id)
            .cloned()
        else {
            return;
        };
        if item.is_done == done {
            return;
        }
        let Some(db) = self.db.as_ref() else {
            return;
        };
        if done {
            let Some(exercise) = db.exercise_by_name(&item.exercise_name).ok().flatten() else {
                self.status = format!("Exercise {} not found", item.exercise_name).into();
                cx.notify();
                return;
            };
            let type_id = db.type_id(exercise.id, &item.type_name).unwrap_or(-1);
            match db.add_process_id(
                exercise.id,
                type_id,
                &item.target_value,
                &CivilDate::today().format(),
            ) {
                Ok(process_id) => {
                    let _ = db.mark_workout_item(item_id, Some(process_id), true);
                }
                Err(err) => {
                    self.status = format!("Failed to add process record: {err:#}").into();
                    cx.notify();
                    return;
                }
            }
        } else {
            if let Some(process_id) = item.process_id {
                let _ = db.delete_process(process_id);
            }
            let _ = db.mark_workout_item(item_id, None, false);
        }
        self.reload_all(window, cx);
        if self.session_active {
            match self.workout_items.iter().find(|row| !row.is_done) {
                Some(next) => {
                    self.selected_workout_item = Some(next.id);
                    self.status =
                        format!("Next: {} · mark Done when finished", next.exercise_name).into();
                }
                None => {
                    self.session_active = false;
                    self.status = "Workout session finished".into();
                }
            }
        }
        cx.notify();
    }

    /// Delete the selected workout and its rows, after a question.
    fn confirm_delete_workout(&mut self, cx: &mut Context<Self>) {
        if self.session_active {
            self.status = "Finish the workout session first".into();
            cx.notify();
            return;
        }
        let Some(workout) = self
            .selected_workout
            .and_then(|id| self.workouts.iter().find(|row| row.id == id))
            .cloned()
        else {
            self.status = "Select a workout to delete".into();
            cx.notify();
            return;
        };
        let view = cx.entity();
        crate::dev::dialogs::open_yes_no(
            cx,
            self.dark,
            "Delete workout?",
            &format!("Delete '{}'?", workout.name),
            move |cx, result| {
                if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                    return;
                }
                let _ = view.update(cx, |this, cx| {
                    if let Some(db) = this.db.as_ref() {
                        if let Err(err) = db.delete_workout(workout.id) {
                            this.status = format!("Workout: {err:#}");
                            cx.notify();
                            return;
                        }
                        this.workouts = db.workouts().unwrap_or_default();
                    }
                    this.selected_workout = this.workouts.first().map(|row| row.id);
                    this.selected_workout_item = None;
                    this.reload_workout_items();
                    this.status = format!("Deleted {}", workout.name);
                    cx.notify();
                });
            },
        );
    }

    /// Delete on the Workouts tab removes the selected workout row, after a question.
    fn confirm_remove_workout_item(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self
            .selected_workout_item
            .and_then(|id| self.workout_items.iter().find(|row| row.id == id))
            .cloned()
        else {
            self.status = "Select a row to remove".into();
            cx.notify();
            return;
        };
        let handle = window.window_handle();
        let view = cx.entity();
        crate::dev::dialogs::open_yes_no(
            cx,
            self.dark,
            "Remove exercise?",
            &format!("Remove {} from this workout?", item.exercise_name),
            move |cx, result| {
                if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                    return;
                }
                let _ = handle.update(cx, |_, window, cx| {
                    view.update(cx, |this, cx| {
                        if let Some(db) = this.db.as_ref() {
                            let _ = db.delete_workout_item(item.id);
                        }
                        this.selected_workout_item = None;
                        this.reload_workout_items();
                        cx.notify();
                    });
                    let _ = window;
                });
            },
        );
    }

    fn delete_process_now(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.delete_selected_process(window, cx);
    }

    fn toggle_favorite(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.selected_exercise.clone() else {
            return;
        };
        let favorite = !self.favorites.contains(&name);
        if let Some(db) = self.db.as_ref() {
            let _ = db.set_favorite(&name, favorite);
        }
        self.reload_all(window, cx);
    }

    fn countdown_seconds(&self) -> i32 {
        crate::config::load_app_config(&self.project_root)
            .and_then(|config| {
                config
                    .get("apps")
                    .and_then(|apps| apps.get("fitness_lightbox_countdown_seconds"))
                    .and_then(|value| value.as_i64())
            })
            .unwrap_or(5)
            .clamp(0, 30) as i32
    }

    fn set_form_date(
        &mut self,
        day: &str,
        delta: i32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(date) =
            CivilDate::parse(day.get(..10).unwrap_or(day)).map(|value| value.add_days(delta))
        else {
            return;
        };
        self.entry_date = date;
        self.date_input.update(cx, |input, cx| {
            input.set_value(date.format(), window, cx);
        });
        cx.notify();
    }

    fn add_dumbbell_weights_to_selected(&mut self, cx: &mut Context<Self>) {
        let Some(name) = self.selected_exercise.clone() else {
            self.status = "Select an exercise".into();
            cx.notify();
            return;
        };
        let Some(exercise) = self
            .exercises
            .iter()
            .find(|item| item.name == name)
            .cloned()
        else {
            return;
        };
        let Some(db) = self.db.as_ref() else {
            return;
        };
        match db.add_dumbbell_types_for(exercise.id) {
            Ok(0) => self.status = format!("No dumbbell weights added for {}", exercise.name),
            Ok(count) => {
                self.status = format!("Added {count} dumbbell weights to {}", exercise.name)
            }
            Err(err) => self.status = format!("Dumbbell weights failed: {err}"),
        }
        cx.notify();
    }

    fn sync_dumbbells(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Dumbbell Weight Types",
                "Database is not initialized",
            );
            return;
        };
        match db.template_exercise_id() {
            Ok(None) => {
                crate::app_menu::show_text_dialog(
                    cx,
                    self.dark,
                    "Dumbbell Weight Types",
                    "Template exercise 'Dumbbell bicep curls standing' was not found.",
                );
                return;
            }
            Ok(Some(template_id)) => match db.types_for(template_id) {
                Ok(types) if types.is_empty() => {
                    crate::app_menu::show_text_dialog(
                        cx,
                        self.dark,
                        "Dumbbell Weight Types",
                        "Template exercise 'Dumbbell bicep curls standing' has no weight types.",
                    );
                    return;
                }
                Err(err) => {
                    crate::app_menu::show_text_dialog(
                        cx,
                        self.dark,
                        "Dumbbell Weight Types",
                        &err.to_string(),
                    );
                    return;
                }
                Ok(_) => {}
            },
            Err(err) => {
                crate::app_menu::show_text_dialog(
                    cx,
                    self.dark,
                    "Dumbbell Weight Types",
                    &err.to_string(),
                );
                return;
            }
        }
        match db.sync_dumbbell_types() {
            Ok(0) => crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Dumbbell Weight Types",
                "Matching exercises already have the template dumbbell weights.",
            ),
            Ok(count) => crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Dumbbell Weight Types",
                &format!("Added {count} dumbbell weight type(s)."),
            ),
            Err(err) => crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Dumbbell Weight Types",
                &format!("Failed to add dumbbell weight types: {err:#}"),
            ),
        }
        self.reload_all(window, cx);
    }

    fn edit_dumbbell_weights(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Edit dumbbell weights",
                "Database is not initialized",
            );
            return;
        };
        let Some(template_id) = db.template_exercise_id().ok().flatten() else {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Edit dumbbell weights",
                "Template exercise 'Dumbbell bicep curls standing' was not found.",
            );
            return;
        };
        let specs = db.types_for(template_id).unwrap_or_default();
        let used = db.used_type_names().unwrap_or_default();
        let original_names: Vec<String> = specs.iter().map(|item| item.name.clone()).collect();
        let drafts: Vec<dumbbell_weights::WeightDraft> = specs
            .into_iter()
            .map(|item| dumbbell_weights::WeightDraft {
                original_name: Some(item.name.clone()),
                name: item.name,
                calories_modifier: item.calories_modifier,
                name_local: item.name_local,
            })
            .collect();
        let view = cx.entity();
        let dark = self.dark;
        dumbbell_weights::open_editor(cx, dark, drafts, used, move |cx, edited| {
            let Some(edited) = edited else {
                return;
            };
            let _ = view.update(cx, |this, cx| {
                this.apply_dumbbell_weight_edit(edited, &original_names, template_id, cx);
            });
        });
        let _ = window;
    }

    fn apply_dumbbell_weight_edit(
        &mut self,
        drafts: Vec<dumbbell_weights::WeightDraft>,
        original_names: &[String],
        template_id: i64,
        cx: &mut Context<Self>,
    ) {
        let plan = match dumbbell_weights::build_weight_edit_plan(&drafts, original_names) {
            Ok(plan) => plan,
            Err(message) => {
                crate::app_menu::show_text_dialog(cx, self.dark, "Edit dumbbell weights", &message);
                return;
            }
        };
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let used = db.used_type_names().unwrap_or_default();
        let blocked: Vec<String> = plan
            .to_delete
            .iter()
            .filter(|name| {
                used.iter()
                    .any(|used_name| used_name.trim().eq_ignore_ascii_case(name.trim()))
            })
            .cloned()
            .collect();
        if !blocked.is_empty() {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Edit dumbbell weights",
                &format!(
                    "These weights are used in sets and cannot be deleted: {}",
                    blocked.join(", ")
                ),
            );
            return;
        }
        for (old_name, new_name) in &plan.to_rename {
            if db.rename_types_by_name(old_name, new_name).is_err() {
                crate::app_menu::show_text_dialog(
                    cx,
                    self.dark,
                    "Edit dumbbell weights",
                    "Failed to save dumbbell weights.",
                );
                return;
            }
        }
        for name in &plan.to_delete {
            if db.count_process_for_type_name(name).unwrap_or(0) > 0
                || db.delete_types_by_name(name).is_err()
            {
                crate::app_menu::show_text_dialog(
                    cx,
                    self.dark,
                    "Edit dumbbell weights",
                    "Failed to save dumbbell weights.",
                );
                return;
            }
        }
        for draft in &plan.to_add {
            if db
                .add_type_spec(
                    template_id,
                    &draft.name,
                    draft.calories_modifier,
                    &draft.name_local,
                )
                .is_err()
            {
                crate::app_menu::show_text_dialog(
                    cx,
                    self.dark,
                    "Edit dumbbell weights",
                    "Failed to save dumbbell weights.",
                );
                return;
            }
        }
        let added = db.sync_dumbbell_types().unwrap_or(0);
        if added > 0 {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Edit dumbbell weights",
                &format!("Saved. Added {added} dumbbell weight type(s) to matching exercises."),
            );
        } else {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Edit dumbbell weights",
                "Dumbbell weights saved.",
            );
        }
        if let Some(db) = self.db.as_ref() {
            self.exercises = db.exercises().unwrap_or_default();
            self.types = db.all_types().unwrap_or_default();
            self.dumbbells = db.dumbbell_names().unwrap_or_default();
        }
        cx.notify();
    }

    fn open_images_folder(&mut self, cx: &mut Context<Self>) {
        let _ = std::fs::create_dir_all(&self.img_dir);
        let _ = std::process::Command::new("explorer")
            .arg(&self.img_dir)
            .spawn();
        self.status = format!("Opened {}", self.img_dir.display());
        cx.notify();
    }

    fn export_sets_table(&mut self, prefer_xlsx: bool, cx: &mut Context<Self>) {
        let headers = vec![
            "ID".into(),
            "Exercise".into(),
            "Type".into(),
            "Value".into(),
            "Date".into(),
        ];
        let rows = self
            .process
            .iter()
            .map(|row| {
                vec![
                    row.id.to_string(),
                    row.exercise_name.clone(),
                    row.type_name.clone(),
                    row.value.clone(),
                    row.date.clone(),
                ]
            })
            .collect::<Vec<_>>();
        let suggested = crate::table_export::suggested_name("fitness-sets", prefer_xlsx);
        let view = cx.entity();
        crate::table_export::save_with_dialog(
            cx,
            self.project_root.join("temp"),
            suggested,
            headers,
            rows,
            "Sets".into(),
            move |cx, result| {
                let _ = view.update(cx, |this, cx| {
                    this.status = match result {
                        Ok(path) => format!("Exported {}", path.display()),
                        Err(err) => format!("Export failed: {err}"),
                    };
                    cx.notify();
                });
            },
        );
    }

    fn begin_process_edit(
        &mut self,
        id: i64,
        col: usize,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_process = Some(id);
        self.cell_edit = Some((id, col));
        self.cell_input.update(cx, |state, cx| {
            state.set_value(text, window, cx);
            state.focus(window, cx);
        });
        cx.notify();
    }

    fn commit_process_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((id, col)) = self.cell_edit else {
            return;
        };
        let draft = self.cell_input.read(cx).value().trim().to_string();
        let Some(row) = self.process.iter().find(|row| row.id == id).cloned() else {
            self.cell_edit = None;
            return;
        };
        let mut value = row.value.clone();
        let mut date = row.date.get(..10).unwrap_or(&row.date).to_string();
        if col == 0 {
            if draft.parse::<f64>().is_err() {
                self.status = format!("Invalid value: {draft}");
                cx.notify();
                return;
            }
            value = draft;
        } else if CivilDate::parse(&draft).is_none() {
            self.status = "Use YYYY-MM-DD date format".into();
            cx.notify();
            return;
        } else {
            date = draft;
        }
        if let Some(db) = self.db.as_ref() {
            match db.update_process(id, row.exercise_id, row.type_id, &value, &date) {
                Ok(()) => self.status = "Set updated".into(),
                Err(err) => self.status = format!("Update failed: {err:#}"),
            }
        }
        self.cell_edit = None;
        self.reload_all(window, cx);
    }

    fn filter_process_exercise(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut exercises = vec!["All exercises".to_string()];
        exercises.extend(self.sets_names.iter().cloned());
        let index = exercises.iter().position(|item| item == name).unwrap_or(0);
        self.filter_exercise = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(exercises),
                Some(IndexPath::new(index)),
                window,
                cx,
            )
        });
        self.reload_process(cx);
        cx.notify();
    }

    fn filter_process_type(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut types = vec!["All types".to_string()];
        let mut seen = HashSet::new();
        for ty in &self.types {
            if seen.insert(ty.name.clone()) {
                types.push(ty.name.clone());
            }
        }
        let index = types.iter().position(|item| item == name).unwrap_or(0);
        self.filter_type = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(types),
                Some(IndexPath::new(index)),
                window,
                cx,
            )
        });
        self.reload_process(cx);
        cx.notify();
    }

    fn filter_process_date(&mut self, date: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(parsed) = CivilDate::parse(date) {
            self.process_date_filter = true;
            self.filter_from_date = parsed;
            self.filter_to_date = parsed;
            self.filter_from.update(cx, |input, cx| {
                input.set_value(parsed.format(), window, cx);
            });
            self.filter_to.update(cx, |input, cx| {
                input.set_value(parsed.format(), window, cx);
            });
        }
        self.reload_process(cx);
        cx.notify();
    }

    fn clear_process_filters(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.process_date_filter = false;
        self.reload_filter_selects(window, cx);
        self.reload_process(cx);
        cx.notify();
    }

    fn prompt_process_date(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_process else {
            return;
        };
        let current = self
            .process
            .iter()
            .find(|row| row.id == id)
            .map(|row| row.date.get(..10).unwrap_or(&row.date).to_string())
            .unwrap_or_else(|| CivilDate::today().format());
        let view = cx.entity();
        crate::text_result::prompt_text(cx, self.dark, "Change date", &current, move |cx, date| {
            let date = date.trim().to_string();
            if CivilDate::parse(&date).is_none() {
                return;
            }
            let _ = view.update(cx, |this, cx| {
                if let Some(db) = this.db.as_ref() {
                    let _ = db.update_process_date(id, &date);
                }
                this.status = format!("Date set to {date}");
                this.reload_process(cx);
                cx.notify();
            });
        });
    }

    fn confirm_delete_process(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.selected_process else {
            return;
        };
        let view = cx.entity();
        let dark = self.dark;
        let _ = window;
        crate::dev::dialogs::open_yes_no(
            cx,
            dark,
            "Delete set",
            "Delete the selected set?",
            move |cx, result| {
                if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                    return;
                }
                let _ = view.update(cx, |this, cx| {
                    if let Some(db) = this.db.as_ref() {
                        let _ = db.delete_process(id);
                    }
                    this.selected_process = None;
                    this.reload_process(cx);
                    cx.notify();
                });
            },
        );
    }

    fn open_lightbox(&mut self, name: String, window: &mut Window, cx: &mut Context<Self>) {
        let unit = self
            .exercises
            .iter()
            .find(|ex| ex.name == name)
            .map(|ex| ex.unit.clone())
            .unwrap_or_default();
        let last = self
            .exercises
            .iter()
            .find(|ex| ex.name == name)
            .and_then(|ex| {
                self.db
                    .as_ref()
                    .and_then(|db| db.last_record(ex.id).ok().flatten())
            })
            .map(|(_, value, _)| value)
            .unwrap_or_else(|| "1".into());
        if is_seconds_unit(&unit) {
            let total = last.trim().parse::<f64>().unwrap_or(0.0).round() as i64;
            let (minutes, seconds) = split_seconds(total);
            self.lightbox_minutes.update(cx, |input, cx| {
                input.set_value(minutes.to_string(), window, cx);
            });
            self.lightbox_seconds.update(cx, |input, cx| {
                input.set_value(seconds.to_string(), window, cx);
            });
            self.timer_target = Some(total.max(1) as i32);
        } else {
            self.lightbox_value.update(cx, |input, cx| {
                input.set_value(last, window, cx);
            });
            self.timer_target = None;
        }
        self.apply_exercise(&name, window, cx);
        self.timer_phase = TimerPhase::Idle;
        self.timer_seconds = self.countdown_seconds();
        self.lightbox = Some(name);
        self.ensure_timer_loop(cx);
        cx.notify();
    }

    fn ensure_timer_loop(&mut self, cx: &mut Context<Self>) {
        if self.timer_loop {
            return;
        }
        self.timer_loop = true;
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let keep = this
                .update(cx, |this, cx| {
                    if this.lightbox.is_none() {
                        this.timer_loop = false;
                        this.timer_phase = TimerPhase::Idle;
                        return false;
                    }
                    this.tick_lightbox_timer(cx);
                    true
                })
                .unwrap_or(false);
            if !keep {
                break;
            }
        })
        .detach();
    }

    fn tick_lightbox_timer(&mut self, cx: &mut Context<Self>) {
        match self.timer_phase {
            TimerPhase::Countdown => {
                self.timer_seconds -= 1;
                if self.timer_seconds <= 0 {
                    self.timer_phase = TimerPhase::Running;
                    self.timer_seconds = self.timer_target.unwrap_or(0);
                }
                cx.notify();
            }
            TimerPhase::Running => {
                if let Some(target) = self.timer_target {
                    self.timer_seconds -= 1;
                    if self.timer_seconds <= 0 {
                        self.timer_seconds = 0;
                        self.timer_phase = TimerPhase::Finished;
                        let _ = target;
                    }
                } else {
                    self.timer_seconds += 1;
                }
                cx.notify();
            }
            _ => {}
        }
    }

    fn toggle_lightbox_timer(&mut self, cx: &mut Context<Self>) {
        match self.timer_phase {
            TimerPhase::Idle | TimerPhase::Finished => {
                let seconds = self.countdown_seconds();
                if seconds <= 0 {
                    self.timer_phase = TimerPhase::Running;
                    self.timer_seconds = 0;
                } else {
                    self.timer_phase = TimerPhase::Countdown;
                    self.timer_seconds = seconds;
                }
            }
            TimerPhase::Countdown | TimerPhase::Running => {
                self.timer_phase = TimerPhase::Paused;
            }
            TimerPhase::Paused => {
                self.timer_phase = if self.timer_seconds > 0 && self.timer_target.is_none() {
                    TimerPhase::Running
                } else if self.timer_phase == TimerPhase::Paused && self.timer_seconds <= 3 {
                    TimerPhase::Countdown
                } else {
                    TimerPhase::Running
                };
            }
        }
        self.ensure_timer_loop(cx);
        cx.notify();
    }

    fn lightbox_value_text(&self, cx: &App) -> String {
        let unit = self
            .lightbox
            .as_ref()
            .and_then(|name| self.exercises.iter().find(|ex| ex.name == *name))
            .map(|ex| ex.unit.as_str())
            .unwrap_or("");
        if is_seconds_unit(unit) {
            let minutes = Self::parse_f64(&self.lightbox_minutes.read(cx).value()).max(0.0) as i64;
            let seconds =
                Self::parse_f64(&self.lightbox_seconds.read(cx).value()).clamp(0.0, 59.0) as i64;
            (minutes * 60 + seconds).to_string()
        } else {
            self.lightbox_value.read(cx).value().trim().to_string()
        }
    }

    fn confirm_lightbox_set(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.lightbox.clone() else {
            return;
        };
        let value = self.lightbox_value_text(cx);
        if value.parse::<f64>().is_err() {
            self.status = format!("Invalid value: {value}");
            cx.notify();
            return;
        }
        let Some(exercise) = self.exercises.iter().find(|ex| ex.name == name).cloned() else {
            return;
        };
        let type_name = if self.session_active {
            self.workout_items
                .iter()
                .find(|item| Some(item.id) == self.selected_workout_item)
                .map(|item| item.type_name.clone())
                .unwrap_or_default()
        } else {
            Self::selected_text(&self.type_select, cx)
        };
        let type_id = self
            .db
            .as_ref()
            .and_then(|db| db.type_id(exercise.id, &type_name).ok())
            .unwrap_or(-1);
        if exercise.is_type_required && type_id < 0 {
            self.status = "Please select a type".into();
            cx.notify();
            return;
        }
        let date = CivilDate::today().format();
        let record = self.record_hit(exercise.id, type_id, &value, &type_name);
        let process_id = self
            .db
            .as_ref()
            .and_then(|db| db.add_process_id(exercise.id, type_id, &value, &date).ok());
        let Some(process_id) = process_id else {
            self.status = "Failed to add set".into();
            cx.notify();
            return;
        };
        if self.session_active {
            if let Some(item_id) = self.selected_workout_item {
                if let Some(db) = self.db.as_ref() {
                    let _ = db.mark_workout_item(item_id, Some(process_id), true);
                }
            }
        }
        self.lightbox = None;
        self.timer_phase = TimerPhase::Idle;
        self.reload_all(window, cx);
        if self.session_active {
            if let Some(next) = self.workout_items.iter().find(|row| !row.is_done).cloned() {
                self.selected_workout_item = Some(next.id);
                self.open_lightbox(next.exercise_name.clone(), window, cx);
            } else {
                self.session_active = false;
                self.status = "Workout session finished".into();
            }
        } else {
            self.status = format!("Added {name} {value}");
        }
        if let Some(hit) = record {
            let (title, text) = record_text(&exercise.name, &hit, &exercise.unit);
            crate::app_menu::show_text_dialog(cx, self.dark, &title, &text);
        }
        cx.notify();
    }

    fn commit_pending_save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pending) = self.pending_save.take() else {
            return;
        };
        match pending {
            PendingSave::Sets { date, rows } => {
                let mut added = 0usize;
                if let Some(db) = self.db.as_ref() {
                    for (exercise_name, type_name, value) in rows {
                        let Some(exercise) = db.exercise_by_name(&exercise_name).ok().flatten()
                        else {
                            continue;
                        };
                        let type_id = db.type_id(exercise.id, &type_name).unwrap_or(-1);
                        if db.add_process(exercise.id, type_id, &value, &date).is_ok() {
                            added += 1;
                        }
                    }
                }
                self.status = format!("Added {added} sets");
            }
            PendingSave::Workout {
                title,
                gender,
                duration,
                date,
                rows,
            } => {
                if let Some(db) = self.db.as_ref() {
                    if let Ok(id) = db.save_workout(&title, &gender, duration, &date) {
                        for (index, (exercise_name, type_name, value)) in rows.iter().enumerate() {
                            if let Some(exercise) =
                                db.exercise_by_name(exercise_name).ok().flatten()
                            {
                                let type_id = db.type_id(exercise.id, type_name).unwrap_or(-1);
                                let _ = db.add_workout_item(
                                    id,
                                    &exercise,
                                    type_id,
                                    type_name,
                                    value,
                                    index as i64,
                                );
                            }
                        }
                        self.selected_workout = Some(id);
                    }
                }
                self.status = format!("Saved {title}");
            }
        }
        self.reload_all(window, cx);
    }

    fn edit_weight_row(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some(row) = self.weights.iter().find(|row| row.id == id).cloned() else {
            return;
        };
        let view = cx.entity();
        crate::finance::catalog::prompt_fields(
            cx,
            self.dark,
            "Edit weight",
            vec![
                ("Weight", format!("{:.2}", row.value)),
                ("Date", row.date.clone()),
            ],
            move |cx, values| {
                let value = values
                    .first()
                    .and_then(|text| text.trim().parse::<f64>().ok());
                let date = values.get(1).cloned().unwrap_or_default();
                let Some(value) = value else {
                    return;
                };
                if CivilDate::parse(date.trim()).is_none() {
                    return;
                }
                let _ = view.update(cx, |this, cx| {
                    if let Some(db) = this.db.as_ref() {
                        let _ = db.update_weight(id, value, date.trim());
                    }
                    this.weights = this
                        .db
                        .as_ref()
                        .and_then(|db| db.weights().ok())
                        .unwrap_or_default();
                    cx.notify();
                });
            },
        );
    }

    fn save_exercise_draft(
        &mut self,
        existing_id: Option<i64>,
        draft: exercise_dialog::ExerciseDraft,
        cx: &mut Context<Self>,
    ) {
        let name = draft.name.trim().to_string();
        if name.is_empty() {
            self.status = "Enter an exercise name".into();
            cx.notify();
            return;
        }
        let local = draft.name_local.trim().to_string();
        let unit = {
            let unit = draft.unit.trim();
            if unit.is_empty() {
                "times".into()
            } else {
                unit.to_string()
            }
        };
        let type_required = draft.type_required || draft.dumbbells;
        if let Some(db) = self.db.as_ref() {
            if let Some(duplicate) = db
                .exercises()
                .ok()
                .and_then(|rows| find_duplicate_exercise(&rows, &name, &local, existing_id))
            {
                crate::text_result::show_text(
                    cx,
                    self.dark,
                    "Exercise already exists",
                    &format!(
                        "An exercise with this name already exists.\nEnglish: {}\nLocal: {}",
                        if duplicate.0.is_empty() {
                            "—"
                        } else {
                            duplicate.0.as_str()
                        },
                        if duplicate.1.is_empty() {
                            "—"
                        } else {
                            duplicate.1.as_str()
                        }
                    ),
                );
                self.status = "Exercise already exists".into();
                cx.notify();
                return;
            }
            let result = if let Some(id) = existing_id {
                db.update_exercise(
                    id,
                    &name,
                    &local,
                    &unit,
                    type_required,
                    draft.calories_per_unit,
                    draft.favorite,
                )
            } else {
                db.add_exercise_full(
                    &name,
                    &local,
                    &unit,
                    type_required,
                    draft.calories_per_unit,
                    draft.favorite,
                )
            };
            if let Err(err) = result {
                self.status = format!("Exercise: {err:#}");
                cx.notify();
                return;
            }
            if draft.dumbbells {
                if let Ok(Some(id)) = db.exercise_id_by_name(&name) {
                    let _ = db.add_dumbbell_types_for(id);
                }
            }
            if let Some(path) = self.caption_db_path() {
                if let Err(err) =
                    exercise_dialog::save_draft_media(&draft, &path, &self.project_root)
                {
                    self.status = format!("Saved exercise {name}. Media: {err}");
                    self.exercises = db.exercises().unwrap_or_default();
                    self.dumbbells = db.dumbbell_names().unwrap_or_default();
                    cx.notify();
                    return;
                }
            }
            self.exercises = db.exercises().unwrap_or_default();
            self.dumbbells = db.dumbbell_names().unwrap_or_default();
            self.types = db.all_types().unwrap_or_default();
        }
        self.status = format!("Saved exercise {name}");
        cx.notify();
    }

    fn caption_db_path(&self) -> Option<PathBuf> {
        self.db
            .as_ref()
            .map(|db| db.path.clone())
            .or_else(|| Some(resolve_fitness_db_path(&self.project_root)))
    }

    fn reopen_database(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        match FitnessDb::open(path, &self.project_root) {
            Ok(db) => {
                self.status = format!("Opened {}", db.path.display());
                self.db = Some(db);
                self.reload_all(window, cx);
            }
            Err(err) => {
                self.db = None;
                self.status = format!("Database: {err:#}");
                cx.notify();
            }
        }
    }

    fn set_presentation_mode(
        &mut self,
        enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
                crate::presentation_mode::PresentationApp::Fitness,
                &self.project_root,
            ) {
                Ok(path) => {
                    self.presentation_mode = true;
                    self.presentation_db = Some(path.clone());
                    self.reopen_database(path, window, cx);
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
        self.reopen_database(resolve_fitness_db_path(&self.project_root), window, cx);
    }

    fn toggle_show_all_records(&mut self, cx: &mut Context<Self>) {
        self.show_all_records = !self.show_all_records;
        if !self.show_all_records {
            self.process_limit = resolve_initial_count(&self.project_root);
        }
        self.reload_process(cx);
        cx.notify();
    }

    fn add_exercise_from_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.page = Page::Exercises;
        self.prompt_exercise_dialog(None, cx);
        let _ = window;
        cx.notify();
    }

    fn prompt_exercise_dialog(&mut self, existing: Option<Exercise>, cx: &mut Context<Self>) {
        let view = cx.entity();
        let title = if existing.is_some() {
            "Edit Exercise"
        } else {
            "Add Exercise"
        };
        let existing_id = existing.as_ref().map(|exercise| exercise.id);
        let dumbbells = existing
            .as_ref()
            .is_some_and(|exercise| self.dumbbells.contains(&exercise.name));
        let media_path = existing
            .as_ref()
            .and_then(|exercise| {
                self.caption_db_path()
                    .map(|path| exercise_dialog::existing_media_path(&path, &exercise.name))
            })
            .unwrap_or_default();
        let project_root = self.project_root.clone();
        exercise_dialog::prompt_exercise(
            cx,
            self.dark,
            title,
            existing.as_ref(),
            dumbbells,
            media_path,
            project_root,
            move |cx, draft| {
                let _ = view.update(cx, |this, cx| {
                    this.save_exercise_draft(existing_id, draft, cx);
                });
            },
        );
    }

    fn edit_selected_exercise(&mut self, cx: &mut Context<Self>) {
        let Some(name) = self.selected_exercise.clone() else {
            self.status = "Select an exercise first".into();
            cx.notify();
            return;
        };
        let Some(exercise) = self
            .exercises
            .iter()
            .find(|item| item.name == name)
            .cloned()
        else {
            return;
        };
        self.prompt_exercise_dialog(Some(exercise), cx);
    }

    fn add_type_from_menu(&mut self, cx: &mut Context<Self>) {
        self.page = Page::Exercises;
        let Some(ex_name) = self.selected_exercise.clone() else {
            self.status = "Select an exercise first".into();
            cx.notify();
            return;
        };
        let view = cx.entity();
        crate::finance::catalog::prompt_fields(
            cx,
            self.dark,
            "Add Exercise Type",
            vec![
                ("Name", String::new()),
                ("Local", String::new()),
                ("Calories modifier", "1".into()),
            ],
            move |cx, values| {
                let name = values.first().cloned().unwrap_or_default();
                let name = name.trim().to_string();
                if name.is_empty() {
                    return;
                }
                let local = values.get(1).cloned().unwrap_or_default();
                let modifier = values
                    .get(2)
                    .and_then(|value| value.trim().replace(',', ".").parse::<f64>().ok())
                    .unwrap_or(1.0);
                let _ = view.update(cx, |this, cx| {
                    let Some(ex) = this.exercises.iter().find(|item| item.name == ex_name) else {
                        return;
                    };
                    if let Some(db) = this.db.as_ref() {
                        if db.type_id(ex.id, &name).unwrap_or(-1) > 0 {
                            this.status =
                                format!("Exercise type '{name}' already exists for '{ex_name}'");
                            cx.notify();
                            return;
                        }
                        let _ = db.add_type_spec(ex.id, &name, modifier, &local);
                        this.types = db.all_types().unwrap_or_default();
                    }
                    this.status = format!("Added type {name}");
                    cx.notify();
                });
            },
        );
    }

    fn confirm_delete_exercise(&mut self, cx: &mut Context<Self>) {
        let Some(name) = self.selected_exercise.clone() else {
            return;
        };
        let Some(exercise) = self
            .exercises
            .iter()
            .find(|item| item.name == name)
            .cloned()
        else {
            return;
        };
        if exercise.id == STEPS_ID {
            self.status = "Steps cannot be deleted".into();
            cx.notify();
            return;
        }
        let view = cx.entity();
        crate::dev::dialogs::open_yes_no(
            cx,
            self.dark,
            "Delete exercise",
            &format!("Delete {name} and its sets?"),
            move |cx, result| {
                if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                    return;
                }
                let _ = view.update(cx, |this, cx| {
                    if let Some(db) = this.db.as_ref() {
                        let _ = db.delete_exercise(exercise.id);
                        this.exercises = db.exercises().unwrap_or_default();
                        this.types = db.all_types().unwrap_or_default();
                    }
                    this.selected_exercise = None;
                    this.selected_type = None;
                    this.reload_process(cx);
                    this.status = format!("Deleted {name}");
                    cx.notify();
                });
            },
        );
    }

    fn confirm_delete_type(&mut self, type_id: i64, cx: &mut Context<Self>) {
        let Some(ty) = self.types.iter().find(|item| item.id == type_id).cloned() else {
            return;
        };
        let view = cx.entity();
        crate::dev::dialogs::open_yes_no(
            cx,
            self.dark,
            "Delete type",
            &format!("Delete type {} and its sets?", ty.name),
            move |cx, result| {
                if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                    return;
                }
                let _ = view.update(cx, |this, cx| {
                    if let Some(db) = this.db.as_ref() {
                        let _ = db.delete_type(type_id);
                        this.types = db.all_types().unwrap_or_default();
                    }
                    this.selected_type = None;
                    this.reload_process(cx);
                    this.status = format!("Deleted type {}", ty.name);
                    cx.notify();
                });
            },
        );
    }

    fn edit_type(&mut self, type_id: i64, cx: &mut Context<Self>) {
        let Some(ty) = self.types.iter().find(|item| item.id == type_id).cloned() else {
            return;
        };
        let view = cx.entity();
        crate::finance::catalog::prompt_fields(
            cx,
            self.dark,
            "Edit Exercise Type",
            vec![
                ("Name", ty.name.clone()),
                ("Local", ty.name_local.clone()),
                ("Calories modifier", format!("{}", ty.calories_modifier)),
            ],
            move |cx, values| {
                let name = values.first().cloned().unwrap_or_default();
                if name.trim().is_empty() {
                    return;
                }
                let local = values.get(1).cloned().unwrap_or_default();
                let modifier = values
                    .get(2)
                    .and_then(|value| value.trim().replace(',', ".").parse::<f64>().ok())
                    .unwrap_or(1.0);
                let _ = view.update(cx, |this, cx| {
                    if let Some(db) = this.db.as_ref() {
                        let _ = db.update_type(type_id, name.trim(), modifier, local.trim());
                        this.types = db.all_types().unwrap_or_default();
                    }
                    this.status = format!("Updated type {}", name.trim());
                    cx.notify();
                });
            },
        );
    }

    fn open_lightbox_from_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(name) = self.selected_exercise.clone() {
            self.open_lightbox(name, window, cx);
        } else {
            self.status = "Select an exercise first".into();
            cx.notify();
        }
    }

    fn render_app_menus(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let dark = self.dark;
        let root = self.project_root.clone();
        let db_path = self.caption_db_path();
        let show_all = self.show_all_records;
        let initial = resolve_initial_count(&self.project_root);
        let presentation = self.presentation_mode;
        crate::app_menu::menu_bar(
            crate::app_menu::menu_button("fit-menu-file", "File", {
                let root = root.clone();
                let view = view.clone();
                move |menu, _, _| {
                    crate::app_menu::file_menu(
                        menu,
                        vec![crate::app_menu::view_item(
                            "Open exercise images folder",
                            LucideIcon::FolderOpen,
                            view.clone(),
                            |this, _, cx| this.open_images_folder(cx),
                        )],
                        db_path.clone(),
                        "fitness",
                        "Fitness tracker settings",
                        root.clone(),
                        dark,
                        |cx| {
                            let _ = cx;
                            hsk_win::hide_gpui_window(WINDOW_TITLE);
                        },
                    )
                }
            }),
            crate::app_menu::menu_button("fit-menu-commands", "Commands", {
                let view = view.clone();
                move |menu, _, _| {
                    let show_label = if show_all {
                        format!("Show Last {initial} Set Records")
                    } else {
                        "Show All Set Records".to_string()
                    };
                    menu.item(crate::app_menu::view_item(
                        show_label,
                        LucideIcon::ClipboardList,
                        view.clone(),
                        |this, _, cx| this.toggle_show_all_records(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Refresh Set Table",
                        LucideIcon::RefreshCw,
                        view.clone(),
                        |this, window, cx| this.reload_all(window, cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Export Set Table",
                        LucideIcon::Upload,
                        view.clone(),
                        |this, _, cx| this.export_sets_table(false, cx),
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Add Exercise",
                        LucideIcon::Plus,
                        view.clone(),
                        |this, window, cx| this.add_exercise_from_menu(window, cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Refresh Exercises Table",
                        LucideIcon::RefreshCw,
                        view.clone(),
                        |this, window, cx| this.reload_all(window, cx),
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Add Exercise Type",
                        LucideIcon::Plus,
                        view.clone(),
                        |this, _, cx| this.add_type_from_menu(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Refresh Types Table",
                        LucideIcon::RefreshCw,
                        view.clone(),
                        |this, window, cx| this.reload_all(window, cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Open image in lightbox",
                        LucideIcon::Image,
                        view.clone(),
                        |this, window, cx| this.open_lightbox_from_menu(window, cx),
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Sync dumbbell weight types",
                        LucideIcon::Dumbbell,
                        view.clone(),
                        |this, window, cx| this.sync_dumbbells(window, cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Edit dumbbell weights",
                        LucideIcon::Dumbbell,
                        view.clone(),
                        |this, window, cx| this.edit_dumbbell_weights(window, cx),
                    ))
                    .separator()
                    .item(
                        PopupMenuItem::new("Presentation mode")
                            .icon(crate::app_menu::menu_icon(LucideIcon::Presentation))
                            .checked(presentation)
                            .on_click({
                                let view = view.clone();
                                move |_, window, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.set_presentation_mode(
                                            !this.presentation_mode,
                                            window,
                                            cx,
                                        );
                                    });
                                }
                            }),
                    )
                }
            }),
            crate::app_menu::menu_button("fit-menu-help", "Help", {
                let root = root.clone();
                move |menu, _, _| {
                    crate::app_menu::help_menu(
                        menu,
                        "Fitness tracker",
                        "Track workouts, exercises, weight, and progress.",
                        crate::app_menu::tracker_shortcuts(&[
                            (
                                "Workouts",
                                "Delete",
                                "Remove selected items in the workout sets table",
                            ),
                            (
                                "Lightbox",
                                "Space",
                                "Start or pause the timer in the exercise lightbox",
                            ),
                        ]),
                        root.clone(),
                        dark,
                    )
                }
            }),
        )
    }
}

impl Render for FitnessView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl FitnessView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        crate::caption_chrome::sync_cached_theme(&mut self.dark, cx);
        if !self.presentation_mode && crate::take_presentation_launch(cx, "OnFitness") {
            let view = cx.entity();
            window.defer(cx, move |window, cx| {
                let _ = view.update(cx, |this, cx| {
                    this.set_presentation_mode(true, window, cx);
                });
            });
        }
        let p = self.palette();
        let page = match self.page {
            Page::Sets => self.render_sets(window, &p, cx).into_any_element(),
            Page::Workouts => self.render_workouts(&p, cx).into_any_element(),
            Page::Charts => self.render_charts(window, &p, cx).into_any_element(),
            Page::Exercises => self.render_exercises(window, &p, cx).into_any_element(),
            Page::Weight => self.render_weight(window, &p, cx).into_any_element(),
            Page::Statistics => self.render_statistics(window, &p, cx).into_any_element(),
        };
        v_flex()
            .size_full()
            .bg(crate::caption_chrome::window_fill(self.dark, p.window_bg))
            .child(self.render_titlebar(window, cx))
            .child(div().flex_1().min_h_0().child(page))
            .when_some(self.render_exercise_picker(window, &p, cx), |el, picker| {
                el.child(picker)
            })
            .when_some(self.lightbox.clone(), |el, name| {
                let unit = self
                    .exercises
                    .iter()
                    .find(|ex| ex.name == name)
                    .map(|ex| ex.unit.clone())
                    .unwrap_or_default();
                let seconds_mode = is_seconds_unit(&unit);
                let timer_label = match self.timer_phase {
                    TimerPhase::Countdown => format!("Ready {}", self.timer_seconds),
                    TimerPhase::Finished => "Done".to_string(),
                    _ => format_timer(self.timer_seconds),
                };
                el.child(
                    div()
                        .id("fit-lightbox")
                        .absolute()
                        .inset_0()
                        .bg(gpui_kit::hsla(0., 0., 0., 0.55))
                        .flex()
                        .items_center()
                        .justify_center()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.lightbox = None;
                            this.timer_phase = TimerPhase::Idle;
                            cx.notify();
                        }))
                        .child(
                            h_flex()
                                .id("fit-lightbox-card")
                                .gap_3()
                                .p_4()
                                .rounded_lg()
                                .bg(crate::caption_chrome::popup_fill(self.dark))
                                .on_click(|_, _, cx| cx.stop_propagation())
                                .child(
                                    v_flex()
                                        .gap_2()
                                        .child({
                                            let entity = cx.entity();
                                            let slot = preview_slot_size(
                                                &self.preview_lightbox_slot,
                                                (420.0, 420.0),
                                            );
                                            div()
                                                .id("fit-lightbox-preview")
                                                .w(px(420.))
                                                .h(px(420.))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .overflow_hidden()
                                                .on_prepaint(move |bounds, _, cx| {
                                                    entity.update(cx, |this, cx| {
                                                        if store_preview_slot(
                                                            &this.preview_lightbox_slot,
                                                            bounds,
                                                        ) {
                                                            cx.notify();
                                                        }
                                                    });
                                                })
                                                .child(self.exercise_preview_fitted(
                                                    &name,
                                                    true,
                                                    slot,
                                                    "fit-avif-lightbox",
                                                    cx,
                                                ))
                                        })
                                        .child(
                                            div().text_sm().text_color(p.text).child(name.clone()),
                                        ),
                                )
                                .child(
                                    v_flex()
                                        .w(px(240.))
                                        .gap_2()
                                        .child(
                                            div()
                                                .text_lg()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(p.text)
                                                .child(timer_label),
                                        )
                                        .child(
                                            h_flex()
                                                .gap_1()
                                                .child(
                                                    Button::new("fit-timer-start")
                                                        .icon(LucideIcon::Play)
                                                        .label("Start")
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            let seconds = this.countdown_seconds();
                                                            if seconds <= 0 {
                                                                this.timer_phase =
                                                                    TimerPhase::Running;
                                                                this.timer_seconds = 0;
                                                            } else {
                                                                this.timer_phase =
                                                                    TimerPhase::Countdown;
                                                                this.timer_seconds = seconds;
                                                            }
                                                            this.ensure_timer_loop(cx);
                                                            cx.notify();
                                                        })),
                                                )
                                                .child(
                                                    Button::new("fit-timer-pause")
                                                        .icon(LucideIcon::Pause)
                                                        .label("Pause")
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            if matches!(
                                                                this.timer_phase,
                                                                TimerPhase::Countdown
                                                                    | TimerPhase::Running
                                                            ) {
                                                                this.timer_phase =
                                                                    TimerPhase::Paused;
                                                                cx.notify();
                                                            }
                                                        })),
                                                ),
                                        )
                                        .child(
                                            h_flex()
                                                .gap_1()
                                                .child(
                                                    Button::new("fit-timer-stop")
                                                        .icon(LucideIcon::Square)
                                                        .label("Stop")
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            this.timer_phase = TimerPhase::Finished;
                                                            cx.notify();
                                                        })),
                                                )
                                                .child(
                                                    Button::new("fit-timer-restart")
                                                        .icon(LucideIcon::RotateCw)
                                                        .label("Restart")
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            this.timer_phase = TimerPhase::Idle;
                                                            this.timer_seconds =
                                                                this.countdown_seconds();
                                                            cx.notify();
                                                        })),
                                                ),
                                        )
                                        .child(
                                            div().flex_1().child(
                                                Select::new(&self.type_select)
                                                    .bg(crate::field_chrome::field_fill(cx)),
                                            ),
                                        )
                                        .when(!seconds_mode, |col| {
                                            col.child(
                                                Input::new(&self.lightbox_value)
                                                    .bg(crate::field_chrome::field_fill(cx)),
                                            )
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(p.text_secondary)
                                                    .child(unit.clone()),
                                            )
                                        })
                                        .when(seconds_mode, |col| {
                                            col.child(
                                                h_flex()
                                                    .gap_1()
                                                    .child(
                                                        Input::new(&self.lightbox_minutes).bg(
                                                            crate::field_chrome::field_fill(cx),
                                                        ),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_sm()
                                                            .text_color(p.text_secondary)
                                                            .child("min"),
                                                    )
                                                    .child(
                                                        Input::new(&self.lightbox_seconds).bg(
                                                            crate::field_chrome::field_fill(cx),
                                                        ),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_sm()
                                                            .text_color(p.text_secondary)
                                                            .child("sec"),
                                                    ),
                                            )
                                        })
                                        .child(
                                            h_flex()
                                                .gap_2()
                                                .justify_end()
                                                .child(
                                                    Button::new("fit-lightbox-close")
                                                        .icon(LucideIcon::X)
                                                        .label("Close")
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            this.lightbox = None;
                                                            this.timer_phase = TimerPhase::Idle;
                                                            cx.notify();
                                                        })),
                                                )
                                                .child(
                                                    Button::new("fit-lightbox-add")
                                                        .primary()
                                                        .icon(LucideIcon::CircleCheck)
                                                        .label("Add set")
                                                        .on_click(cx.listener(
                                                            |this, _, window, cx| {
                                                                this.confirm_lightbox_set(
                                                                    window, cx,
                                                                );
                                                            },
                                                        )),
                                                ),
                                        ),
                                ),
                        ),
                )
            })
            .when_some(self.pending_save.clone(), |el, pending| {
                let (title, lines) = match &pending {
                    PendingSave::Sets { date, rows } => (
                        format!("Save voice sets · {date}"),
                        rows.iter()
                            .map(|(exercise, kind, value)| format!("{exercise}  {kind}  {value}"))
                            .collect::<Vec<_>>(),
                    ),
                    PendingSave::Workout { title, rows, .. } => (
                        format!("Save workout · {title}"),
                        rows.iter()
                            .map(|(exercise, kind, value)| format!("{exercise}  {kind}  {value}"))
                            .collect::<Vec<_>>(),
                    ),
                };
                let mut list = v_flex().w_full().gap_1();
                for line in lines {
                    list = list.child(div().text_sm().text_color(p.text).child(line));
                }
                el.child(
                    div()
                        .id("fit-preview")
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(hexa(0x00_00_00, 0.28))
                        .child(
                            v_flex()
                                .w(px(520.))
                                .max_h(px(520.))
                                .gap_2()
                                .p_4()
                                .rounded_lg()
                                .border_1()
                                .border_color(p.border)
                                .bg(crate::caption_chrome::popup_fill(self.dark))
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.text)
                                        .child(title),
                                )
                                .child(list)
                                .child(
                                    h_flex()
                                        .justify_end()
                                        .gap_2()
                                        .child(
                                            Button::new("fit-preview-cancel")
                                                .icon(LucideIcon::X)
                                                .label("Cancel")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.pending_save = None;
                                                    this.status = "Save cancelled".into();
                                                    cx.notify();
                                                })),
                                        )
                                        .child(
                                            Button::new("fit-preview-save")
                                                .primary()
                                                .icon(LucideIcon::CircleCheck)
                                                .label("Save")
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.commit_pending_save(window, cx);
                                                })),
                                        ),
                                ),
                        ),
                )
            })
            .child(
                div()
                    .w_full()
                    .px_3()
                    .py_1()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child(self.status.clone()),
            )
            .when(self.date_popup.is_some(), |el| {
                let position = point(
                    self.date_bounds.origin.x,
                    self.date_bounds.bottom() + px(4.),
                );
                el.child(
                    deferred(
                        anchored()
                            .position(position)
                            .snap_to_window_with_margin(px(8.))
                            .child(
                                div()
                                    .id("fit-date-popup")
                                    .occlude()
                                    .on_mouse_down_out(cx.listener(
                                        |this, ev: &MouseDownEvent, _, cx| {
                                            if !this.date_bounds.contains(&ev.position) {
                                                this.date_popup = None;
                                                cx.notify();
                                            }
                                        },
                                    ))
                                    .child(self.render_calendar(&p, cx)),
                            ),
                    )
                    .with_priority(gpui_kit::base::POPUP_PRIORITY),
                )
            })
    }
}

pub fn open_fitness_window(
    dark: bool,
    icon_path: PathBuf,
    project_root: PathBuf,
    cx: &mut App,
) -> Task<anyhow::Result<AnyWindowHandle>> {
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(crate::window_placement::app_window_bounds(cx));
    options.window_background = WindowBackgroundAppearance::MicaBackdrop;
    options.window_min_size = Some(size(px(1200.), px(760.)));
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(WINDOW_TITLE.into());
    }
    let open = gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
        if icon_path.is_file() {
            let _ = hsk_win::apply_window_icons(Some(icon_path.as_path()));
        }
        let caption_icon = crate::caption_chrome::caption_icon_path(&icon_path);
        cx.new(|cx| FitnessView::new(caption_icon, project_root, dark, window, cx))
    });
    cx.spawn(async move |_| {
        let (handle, _view) = open.await.map_err(|err| anyhow::anyhow!("{err:#}"))?;
        Ok(handle)
    })
}

fn sum_by_date(rows: Vec<(String, f64)>) -> Vec<(String, f64)> {
    let mut out: Vec<(String, f64)> = Vec::new();
    for (date, value) in rows {
        let day = date.get(..10).unwrap_or(&date).to_string();
        if let Some(last) = out.last_mut() {
            if last.0 == day {
                last.1 += value;
                continue;
            }
        }
        out.push((day, value));
    }
    out
}

fn group_points(
    mut daily: Vec<(String, f64)>,
    period: usize,
    max_not_sum: bool,
) -> Vec<(String, f64)> {
    daily.sort_by(|a, b| a.0.cmp(&b.0));
    if period == 0 {
        return daily;
    }
    let mut grouped: Vec<(String, f64)> = Vec::new();
    for (date, value) in daily {
        let key = if period == 2 {
            date.get(..4).unwrap_or(&date).to_string()
        } else {
            date.get(..7).unwrap_or(&date).to_string()
        };
        if let Some(last) = grouped.last_mut() {
            if last.0 == key {
                last.1 = if max_not_sum {
                    last.1.max(value)
                } else {
                    last.1 + value
                };
                continue;
            }
        }
        grouped.push((key, value));
    }
    grouped
}

fn check_steps(db: &FitnessDb) -> Vec<(String, String, String)> {
    let records = db.steps_by_date(STEPS_ID).unwrap_or_default();
    if records.is_empty() {
        return vec![(
            "No Data".into(),
            String::new(),
            "No records found for steps".into(),
        )];
    }
    let recorded: HashSet<String> = records.iter().map(|r| r.0.clone()).collect();
    let yesterday = CivilDate::today().add_days(-1);
    let mut rows = Vec::new();
    if let Some(first) = CivilDate::parse(&records[0].0) {
        let mut current = first;
        while current.format() <= yesterday.format() {
            let date = current.format();
            if !recorded.contains(&date) {
                rows.push(("Missing".into(), date, "No steps record".into()));
            }
            current = current.add_days(1);
        }
    }
    for (date, count, values) in records {
        if count > 1 {
            rows.push((
                "Duplicate".into(),
                date,
                format!("{count} records: {values}"),
            ));
        }
    }
    if rows.is_empty() {
        rows.push((
            "OK".into(),
            String::new(),
            "No missing or duplicate days".into(),
        ));
    }
    rows
}

fn chart_plot_rect(bounds: Bounds<Pixels>) -> (f32, f32, f32, f32) {
    let left = px_f32(bounds.origin.x) + 48.0;
    let top = px_f32(bounds.origin.y) + 16.0;
    let right = px_f32(bounds.origin.x) + px_f32(bounds.size.width) - 16.0;
    let bottom = px_f32(bounds.origin.y) + px_f32(bounds.size.height) - 28.0;
    (left, top, right, bottom)
}

fn y_to_px(value: f64, y_min: f64, y_max: f64, top: f32, bottom: f32) -> f32 {
    let t = ((value - y_min) / (y_max - y_min)).clamp(0.0, 1.0) as f32;
    bottom - t * (bottom - top)
}

fn paint_axes(window: &mut Window, bounds: Bounds<Pixels>, y_min: f64, y_max: f64, color: Hsla) {
    let (left, top, right, bottom) = chart_plot_rect(bounds);
    let mut builder = PathBuilder::stroke(px(1.));
    builder.move_to(point(px(left), px(top)));
    builder.line_to(point(px(left), px(bottom)));
    builder.line_to(point(px(right), px(bottom)));
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
    for i in 0..=4 {
        let value = y_min + (y_max - y_min) * (i as f64 / 4.0);
        let y = y_to_px(value, y_min, y_max, top, bottom);
        let mut grid = PathBuilder::stroke(px(1.));
        grid.move_to(point(px(left), px(y)));
        grid.line_to(point(px(right), px(y)));
        if let Ok(path) = grid.build() {
            window.paint_path(path, color);
        }
    }
}

const COMPARE_MARKER_MAX_POINTS: usize = 10;

fn paint_polyline(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    points: &[(String, f64)],
    y_min: f64,
    y_max: f64,
    by_day: bool,
    color: Hsla,
    dashed: bool,
    width: f32,
    draw_markers: bool,
) {
    if points.is_empty() {
        return;
    }
    let (left, top, right, bottom) = chart_plot_rect(bounds);
    let n = points.len().max(1) as f32;
    let day_axis = by_day
        || points.iter().all(|(label, _)| {
            label
                .parse::<u32>()
                .ok()
                .is_some_and(|day| (1..=31).contains(&day))
        });
    let mut coords = Vec::with_capacity(points.len());
    for (i, (label, value)) in points.iter().enumerate() {
        let x = if day_axis {
            let day = label.parse::<f32>().unwrap_or(1.0).clamp(1.0, 31.0);
            left + (right - left) * ((day - 1.0) / 30.0)
        } else if points.len() == 1 {
            (left + right) / 2.0
        } else {
            left + (right - left) * (i as f32 / (n - 1.0))
        };
        let y = y_to_px(*value, y_min, y_max, top, bottom);
        coords.push((x, y));
    }
    let mut builder = PathBuilder::stroke(px(width));
    if dashed {
        builder = builder.dash_array(&[px(6.), px(4.)]);
    }
    for (i, (x, y)) in coords.iter().enumerate() {
        if i == 0 {
            builder.move_to(point(px(*x), px(*y)));
        } else {
            builder.line_to(point(px(*x), px(*y)));
        }
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
    if draw_markers && coords.len() <= COMPARE_MARKER_MAX_POINTS {
        for (x, y) in coords {
            let mut marker = PathBuilder::fill();
            let r = 2.6_f32;
            marker.move_to(point(px(x + r), px(y)));
            marker.arc_to(
                point(px(r), px(r)),
                px(0.),
                false,
                false,
                point(px(x - r), px(y)),
            );
            marker.arc_to(
                point(px(r), px(r)),
                px(0.),
                false,
                false,
                point(px(x + r), px(y)),
            );
            if let Ok(path) = marker.build() {
                window.paint_path(path, color);
            }
        }
    }
}

fn paint_hline(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    value: f64,
    y_min: f64,
    y_max: f64,
    color: Hsla,
) {
    let (left, top, right, bottom) = chart_plot_rect(bounds);
    let y = y_to_px(value, y_min, y_max, top, bottom);
    let mut builder = PathBuilder::stroke(px(1.2));
    builder.move_to(point(px(left), px(y)));
    builder.line_to(point(px(right), px(y)));
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

fn chart_axis_labels(
    points: &[(String, f64)],
    y_min: f64,
    y_max: f64,
    axis: ChartAxis,
    muted: Hsla,
) -> impl IntoElement {
    let mut labels = div().absolute().inset_0();
    for i in 0..=4 {
        let value = y_min + (y_max - y_min) * (i as f64 / 4.0);
        let top_pct = 1.0 - (i as f32 / 4.0);
        labels = labels.child(
            div()
                .absolute()
                .left(px(4.))
                .top(relative(top_pct * 0.82 + 0.04))
                .text_xs()
                .text_color(muted)
                .child(format!("{value:.0}")),
        );
    }
    if axis == ChartAxis::Day {
        for day in [
            1_u32, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31,
        ] {
            let x_pct = (day as f32 - 1.0) / 30.0;
            labels = labels.child(
                div()
                    .absolute()
                    .left(relative(0.08 + x_pct * 0.86))
                    .bottom(px(4.))
                    .text_xs()
                    .text_color(muted)
                    .child(day.to_string()),
            );
        }
    } else if !points.is_empty() {
        let step = (points.len() / 8).max(1);
        for (i, (date, _)) in points.iter().enumerate() {
            if i % step != 0 && i + 1 != points.len() {
                continue;
            }
            let x_pct = if points.len() == 1 {
                0.5
            } else {
                i as f32 / (points.len() - 1) as f32
            };
            let text = if axis == ChartAxis::Year {
                date.get(..4).unwrap_or(date).to_string()
            } else {
                date.get(5..).unwrap_or(date).to_string()
            };
            labels = labels.child(
                div()
                    .absolute()
                    .left(relative(0.08 + x_pct * 0.86))
                    .bottom(px(4.))
                    .text_xs()
                    .text_color(muted)
                    .child(text),
            );
        }
    }
    labels
}

#[cfg(test)]
mod tests {
    use super::{is_seconds_unit, record_text, split_seconds, RecordHit};

    #[test]
    fn seconds_units_and_split() {
        assert!(is_seconds_unit("sec"));
        assert!(is_seconds_unit("Seconds"));
        assert!(!is_seconds_unit("min"));
        assert!(!is_seconds_unit("m"));
        assert_eq!(split_seconds(125), (2, 5));
    }

    #[test]
    fn record_text_names_the_previous_best() {
        let hit = RecordHit {
            is_all_time: true,
            current: 12.0,
            previous: 10.0,
            type_name: "10 kg".into(),
        };
        let (title, text) = record_text("Curl", &hit, "times");
        assert_eq!(title, "NEW RECORD!");
        assert!(text.contains("ALL-TIME"));
        assert!(text.contains("Previous Best: 10 times"));
        assert!(text.contains("Curl (10 kg)"));
    }
}
