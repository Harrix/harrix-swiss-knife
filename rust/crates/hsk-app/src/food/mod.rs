//! GPUI Food tracker — Python `apps/food` parity, using gallery Fluent components.

mod day_macros;
mod db;
mod icons;
mod macros_view;

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

use day_macros::{
    calendar_week_bounds, day_macros_menu_label, days_needing_macros, food_day_input_hash,
    food_range_input_hash, format_day_menu_for_prompt, format_days_summary_for_range_prompt,
    macros_context_actions, parse_day_macros_response, parse_range_macros_response,
    range_day_hash_token, resolve_day_macros_status, unique_calendar_days, DayMacrosStatus,
};
use db::{
    resolve_calorie_thresholds, resolve_food_db_path, CalorieThresholds, DayCalories, DayMacros,
    FoodDb, FoodItem, FoodLogRow, RecipeIngredient,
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
use gpui_kit::component::{Icon, IndexPath, Sizable as _, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use icons::{ensure_icon, lucide_dir, normalize_icon, IconCache};

use crate::caption_chrome::{hexa, px_f32};
use crate::identity_menu::{div, h_flex, v_flex};
use crate::soft_calendar::{CivilDate, SoftCalendarModel, WEEKDAYS};

pub const WINDOW_TITLE: &str = "Food tracker";
const LOG_PAGE: i64 = 1000;
const LOG_LOAD_MORE: i64 = 500;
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
    Food,
    Charts,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DateTarget {
    Entry,
    FilterFrom,
    FilterTo,
    StatsFrom,
    StatsTo,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ChartMetric {
    Calories,
    FoodWeight,
    Drinks,
    Protein,
    Fat,
    Carb,
    Heatmap,
    CompareLast,
    CompareSame,
}

impl ChartMetric {
    fn label(self) -> &'static str {
        match self {
            Self::Calories => "Calories",
            Self::FoodWeight => "Food weight",
            Self::Drinks => "Drinks",
            Self::Protein => "Protein",
            Self::Fat => "Fat",
            Self::Carb => "Carbohydrates",
            Self::Heatmap => "Heatmap",
            Self::CompareLast => "Compare last months",
            Self::CompareSame => "Compare same months",
        }
    }

    fn chart_title(self) -> &'static str {
        match self {
            Self::Calories => "Calories Consumed",
            Self::FoodWeight => "Food Weight Consumed (excluding drinks)",
            Self::Drinks => "Drinks Consumed",
            Self::Protein => "Protein",
            Self::Fat => "Fat",
            Self::Carb => "Carbohydrates",
            Self::Heatmap => "Calories heatmap",
            Self::CompareLast => "Compare last months",
            Self::CompareSame => "Compare same months",
        }
    }

    fn unit(self) -> &'static str {
        match self {
            Self::Calories | Self::Heatmap | Self::CompareLast | Self::CompareSame => "kcal",
            Self::FoodWeight => "kg",
            Self::Drinks => "L",
            Self::Protein | Self::Fat | Self::Carb => "g",
        }
    }

    fn all() -> [Self; 9] {
        [
            Self::Calories,
            Self::FoodWeight,
            Self::Drinks,
            Self::Protein,
            Self::Fat,
            Self::Carb,
            Self::Heatmap,
            Self::CompareLast,
            Self::CompareSame,
        ]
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
    band_even: Hsla,
    band_odd: Hsla,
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
                band_even: hexa(0x2A_2A_2A, 0.55),
                band_odd: hexa(0x33_33_33, 0.55),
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
                band_even: hexa(0xFF_FF_FF, 0.92),
                band_odd: hexa(0xF3_F7_FB, 1.0),
            }
        }
    }
}

fn calorie_band_fill(kcal: f64, thresholds: CalorieThresholds) -> Hsla {
    if kcal <= thresholds.low {
        hexa(0x90_EE_90, 0.85)
    } else if kcal <= thresholds.medium_low {
        hexa(0xFF_FF_E0, 0.95)
    } else if kcal <= thresholds.medium_high {
        hexa(0xFF_E4_C4, 0.95)
    } else {
        hexa(0xFF_C0_CB, 0.9)
    }
}

fn macro_fill(value: f64, norm: f64) -> Option<Hsla> {
    if norm <= 0.0 {
        return None;
    }
    let pct = value / norm * 100.0;
    if (75.0..=125.0).contains(&pct) {
        Some(hexa(0x90_EE_90, 0.8))
    } else if (60.0..=150.0).contains(&pct) {
        Some(hexa(0xFF_FF_E0, 0.95))
    } else {
        Some(hexa(0xFF_C0_CB, 0.9))
    }
}

fn month_label(month_key: &str, current_month: &str) -> String {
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

pub(crate) struct FoodView {
    caption_icon: PathBuf,
    project_root: PathBuf,
    lucide_dir: PathBuf,
    dark: bool,
    presentation_mode: bool,
    presentation_db: Option<PathBuf>,
    check_mode: bool,
    page: Page,
    db: Option<FoodDb>,
    status: String,
    items: Vec<FoodItem>,
    log: Vec<FoodLogRow>,
    log_items: Vec<LogItem>,
    log_list: ListState,
    item_list: ListState,
    log_limit: i64,
    log_has_more: bool,
    log_loading_more: bool,
    log_autoload: Cell<bool>,
    stats: Vec<DayCalories>,
    macros: HashMap<String, DayMacros>,
    macros_queue: Vec<String>,
    macros_after_day: Option<String>,
    macros_after_range: Option<(String, String)>,
    macros_running: bool,
    chart_points: Vec<(String, f64)>,
    recipes: Vec<(i64, String, Option<f64>)>,
    icon_cache: IconCache,
    thresholds: CalorieThresholds,
    show_recipes: bool,
    show_items_catalog: bool,
    show_all: bool,
    is_drink: bool,
    use_date_filter: bool,
    filter_open: bool,
    filter_kind: usize,
    selected_log: Option<i64>,
    selected_logs: HashSet<i64>,
    selected_recipe: Option<i64>,
    selected_item: Option<i64>,
    today_kcal: f64,
    today_drinks: i64,
    yesterday_kcal: f64,
    yesterday_drinks: i64,
    chart_metric: ChartMetric,
    stats_period_kind: usize,
    stats_label_kind: usize,
    name_input: Entity<InputState>,
    weight_input: Entity<InputState>,
    kcal_input: Entity<InputState>,
    date_input: Entity<InputState>,
    catalog_search: Entity<InputState>,
    filter_name: Entity<InputState>,
    filter_from: Entity<InputState>,
    filter_to: Entity<InputState>,
    filter_type: Entity<SelectState<SearchableVec<String>>>,
    stats_from: Entity<InputState>,
    stats_to: Entity<InputState>,
    stats_period: Entity<SelectState<SearchableVec<String>>>,
    stats_labels: Entity<SelectState<SearchableVec<String>>>,
    portion_weight: Entity<InputState>,
    portion_kcal: Entity<InputState>,
    portion_open: bool,
    entry_date: CivilDate,
    filter_from_date: CivilDate,
    filter_to_date: CivilDate,
    stats_from_date: CivilDate,
    stats_to_date: CivilDate,
    date_popup: Option<DateTarget>,
    date_bounds: Bounds<Pixels>,
    cal: SoftCalendarModel,
    stats_scroll: ScrollHandle,
    heatmap_scroll: ScrollHandle,
    recipes_scroll: ScrollHandle,
    form_w: f32,
    items_w: f32,
    stats_w: f32,
    split_drag: Option<crate::splitter::Drag>,
    _f1_help: Subscription,
    _keys: Subscription,
}

#[derive(Clone)]
enum LogItem {
    Month {
        month: String,
        kcal: f64,
    },
    Day {
        day: String,
        day_index: usize,
        kcal: f64,
        drinks: f64,
    },
    Row {
        index: usize,
        day_index: usize,
    },
    Empty,
}

impl FoodView {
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
        window.on_window_should_close(cx, |_window, cx| {
            hsk_win::hide_gpui_window(WINDOW_TITLE);
            crate::ai_screenshot_fab::hide_app(cx, crate::ai_screenshot_fab::FabApp::Food);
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
        let month_ago = today.add_months(-1);
        let name_input = cx.new(|cx| InputState::new(window, cx).placeholder("What did you eat?"));
        let weight_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("100")
                .step(1.)
                .min(0.)
                .max(10000.)
        });
        let kcal_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("0")
                .step(1.)
                .min(0.)
                .max(10000.)
        });
        let date_input = cx.new(|cx| InputState::new(window, cx).default_value(today.format()));
        let catalog_search =
            cx.new(|cx| InputState::new(window, cx).placeholder("Search catalog…"));
        let filter_name = cx.new(|cx| InputState::new(window, cx).placeholder("Search by name…"));
        let filter_from =
            cx.new(|cx| InputState::new(window, cx).default_value(month_ago.format()));
        let filter_to = cx.new(|cx| InputState::new(window, cx).default_value(today.format()));
        let stats_from = cx.new(|cx| InputState::new(window, cx).default_value(month_ago.format()));
        let stats_to = cx.new(|cx| InputState::new(window, cx).default_value(today.format()));
        let portion_weight = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("100")
                .step(1.)
                .min(0.)
        });
        let portion_kcal = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("0")
                .step(1.)
                .min(0.)
        });
        let filter_type = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(vec![
                    "All types".to_string(),
                    "Food".to_string(),
                    "Drink".to_string(),
                ]),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        let stats_period = cx.new(|cx| {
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
        let stats_labels = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(vec![
                    "Auto".to_string(),
                    "All".to_string(),
                    "Off".to_string(),
                ]),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });

        cx.subscribe_in(&name_input, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.add_log(window, cx);
            }
        })
        .detach();
        cx.subscribe_in(&weight_input, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.add_log(window, cx);
            }
        })
        .detach();
        cx.subscribe_in(&kcal_input, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.add_log(window, cx);
            }
        })
        .detach();
        cx.subscribe(&catalog_search, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })
        .detach();
        cx.subscribe(&filter_name, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.reload_log(cx);
            }
        })
        .detach();

        let db_path = resolve_food_db_path(&project_root);
        let thresholds = resolve_calorie_thresholds(&project_root);
        let lucide = lucide_dir(&project_root);
        let (db, status) = match FoodDb::open(db_path, &project_root) {
            Ok(db) => {
                let status = format!("Opened {}", db.path.display());
                (Some(db), status)
            }
            Err(err) => (None, format!("Database: {err:#}")),
        };

        let mut view = Self {
            caption_icon,
            project_root: project_root.clone(),
            lucide_dir: lucide,
            dark,
            presentation_mode: false,
            presentation_db: None,
            check_mode: false,
            page: Page::Food,
            db,
            status,
            items: Vec::new(),
            log: Vec::new(),
            log_items: Vec::new(),
            log_list: crate::table_list::new_state(),
            item_list: crate::table_list::new_state(),
            log_limit: LOG_PAGE,
            log_has_more: false,
            log_loading_more: false,
            log_autoload: Cell::new(false),
            stats: Vec::new(),
            macros: HashMap::new(),
            macros_queue: Vec::new(),
            macros_after_day: None,
            macros_after_range: None,
            macros_running: false,
            chart_points: Vec::new(),
            recipes: Vec::new(),
            icon_cache: HashMap::new(),
            thresholds,
            show_recipes: false,
            show_items_catalog: false,
            show_all: false,
            is_drink: false,
            use_date_filter: false,
            filter_open: false,
            filter_kind: 0,
            selected_log: None,
            selected_logs: HashSet::new(),
            selected_recipe: None,
            selected_item: None,
            today_kcal: 0.0,
            today_drinks: 0,
            yesterday_kcal: 0.0,
            yesterday_drinks: 0,
            chart_metric: ChartMetric::Calories,
            stats_period_kind: 0,
            stats_label_kind: 0,
            name_input,
            weight_input,
            kcal_input,
            date_input,
            catalog_search,
            filter_name,
            filter_from,
            filter_to,
            filter_type,
            stats_from,
            stats_to,
            stats_period,
            stats_labels,
            portion_weight,
            portion_kcal,
            portion_open: false,
            entry_date: today,
            filter_from_date: month_ago,
            filter_to_date: today,
            stats_from_date: month_ago,
            stats_to_date: today,
            date_popup: None,
            date_bounds: Bounds::default(),
            cal: SoftCalendarModel::from_date(today),
            stats_scroll: ScrollHandle::new(),
            heatmap_scroll: ScrollHandle::new(),
            recipes_scroll: ScrollHandle::new(),
            form_w: crate::splitter::load_sizes(
                &project_root,
                "food_log_splitter_sizes_v1",
                &[420., 280., 968.],
            )[0]
            .max(420.),
            items_w: crate::splitter::load_sizes(
                &project_root,
                "food_log_splitter_sizes_v1",
                &[420., 280., 968.],
            )[1],
            stats_w: crate::splitter::load_sizes(
                &project_root,
                "food_stats_splitter_sizes_v1",
                &[640., 928.],
            )[0]
            .max(560.),
            split_drag: None,
            _f1_help: crate::app_menu::bind_f1_shortcuts(
                cx,
                window,
                "Food tracker",
                crate::app_menu::tracker_shortcuts(&[
                    ("Items", "↑ ↓", "Move among food items"),
                    ("Items", "Enter", "Fill the form from the selected item"),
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
                        this.copy_selected_log(cx);
                    }
                    if this.page != Page::Food || mods.modified() {
                        return;
                    }
                    let catalog_focused =
                        crate::keyboard_nav::input_focused(&this.catalog_search, window, cx);
                    if this.any_form_input_focused(window, cx) && !catalog_focused {
                        return;
                    }
                    match key {
                        "up" => this.move_food_item(-1, window, cx),
                        "down" => this.move_food_item(1, window, cx),
                        "enter" if catalog_focused || !this.any_form_input_focused(window, cx) => {
                            this.activate_food_item(window, cx);
                        }
                        _ => {}
                    }
                })
            },
        };
        view.bind_log_scroll(cx);
        view.reload_all(cx);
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
                let max = viewport - 24. - self.items_w - crate::splitter::HANDLE_PX * 2. - 400.;
                self.form_w = crate::splitter::clamp_size(next, 420., max);
            }
            (0, 1) => {
                let max = viewport - 24. - self.form_w - crate::splitter::HANDLE_PX * 2. - 400.;
                self.items_w = crate::splitter::clamp_size(next, 240., max);
            }
            (1, 0) => self.stats_w = crate::splitter::clamp_size(next, 480., viewport - 420.),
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
                let table = (viewport - 24. - self.form_w - self.items_w - 16.).max(400.);
                crate::splitter::save_sizes(
                    &self.project_root,
                    "food_log_splitter_sizes_v1",
                    &[self.form_w, self.items_w, table],
                );
            }
            1 => crate::splitter::save_sizes(
                &self.project_root,
                "food_stats_splitter_sizes_v1",
                &[self.stats_w, (viewport - self.stats_w - 32.).max(400.)],
            ),
            _ => {}
        }
        cx.notify();
    }

    fn reload_all(&mut self, cx: &mut Context<Self>) {
        self.reload_items();
        self.reload_log(cx);
        self.reload_summaries();
        self.reload_stats(cx);
        if let Some(db) = &self.db {
            self.recipes = db.recipes().unwrap_or_default();
        }
        cx.notify();
    }

    fn reload_items(&mut self) {
        let Some(db) = &self.db else {
            self.items.clear();
            return;
        };
        match db.food_items() {
            Ok(items) => {
                for item in &items {
                    let id = normalize_icon(item.icon_lucide.as_deref(), item.is_drink);
                    ensure_icon(&mut self.icon_cache, &self.lucide_dir, id);
                }
                ensure_icon(&mut self.icon_cache, &self.lucide_dir, "coffee");
                ensure_icon(&mut self.icon_cache, &self.lucide_dir, "salad");
                self.items = items;
            }
            Err(err) => self.status = format!("Items: {err:#}"),
        }
    }

    fn current_filter_kind(&self, cx: &App) -> usize {
        self.filter_type
            .read(cx)
            .selected_index(cx)
            .map(|path| path.row)
            .unwrap_or(0)
    }

    fn bind_log_scroll(&self, cx: &mut Context<Self>) {
        let entity = cx.entity().downgrade();
        self.log_list.set_scroll_handler(move |event, window, cx| {
            if !crate::table_list::near_end(event.visible_range.end, event.count, event.is_scrolled)
            {
                return;
            }
            // The list stays mutably borrowed for this scroll, so loading waits.
            let _ = entity.update(cx, |this, cx| {
                if this.show_all
                    || this.check_mode
                    || !this.log_has_more
                    || this.log_loading_more
                    || this.log_autoload.get()
                {
                    return;
                }
                this.log_autoload.set(true);
                cx.defer_in(window, |this, _, cx| {
                    this.log_autoload.set(false);
                    this.load_more_log(cx);
                });
            });
        });
    }

    fn request_log_autoload(&self, window: &Window, cx: &mut Context<Self>) {
        if self.show_all
            || self.check_mode
            || !self.log_has_more
            || self.log_loading_more
            || self.log_autoload.get()
            || !crate::table_list::near_bottom(&self.log_list)
        {
            return;
        }
        self.log_autoload.set(true);
        cx.defer_in(window, |this, _, cx| {
            this.log_autoload.set(false);
            if crate::table_list::near_bottom(&this.log_list) {
                this.load_more_log(cx);
            }
        });
    }

    fn load_more_log(&mut self, cx: &mut Context<Self>) {
        if self.show_all || self.check_mode || !self.log_has_more || self.log_loading_more {
            return;
        }
        self.log_loading_more = true;
        self.log_limit += LOG_LOAD_MORE;
        self.apply_log_filter_with(cx, true);
        self.log_loading_more = false;
        cx.notify();
    }

    fn reload_log(&mut self, cx: &mut Context<Self>) {
        if !self.show_all && !self.check_mode {
            self.log_limit = LOG_PAGE;
        }
        self.apply_log_filter_with(cx, false);
        cx.notify();
    }

    fn apply_log_filter(&mut self, cx: &App) {
        self.apply_log_filter_with(cx, false);
    }

    fn apply_log_filter_with(&mut self, cx: &App, append: bool) {
        self.commit_typed_dates(cx);
        let name = self.filter_name.read(cx).value().to_string();
        let kind = self.current_filter_kind(cx);
        self.filter_kind = kind;
        let from = self.filter_from_date.format();
        let to = self.filter_to_date.format();
        let use_dates = self.use_date_filter;
        let name_filter = !name.trim().is_empty();
        let filtered = name_filter || kind != 0 || use_dates;
        let limit = if self.show_all || self.check_mode {
            None
        } else {
            Some(self.log_limit)
        };
        let previous_items = self.log_items.len();
        let Some(db) = &self.db else {
            self.log.clear();
            self.log_items.clear();
            self.log_has_more = false;
            crate::table_list::reset(&self.log_list, 0);
            return;
        };
        let loaded = if self.check_mode {
            db.problematic_log()
        } else if filtered {
            let fetch_limit = if name_filter { None } else { limit };
            db.filtered_log(
                match kind {
                    1 => Some(false),
                    2 => Some(true),
                    _ => None,
                },
                use_dates.then_some(from.as_str()),
                use_dates.then_some(to.as_str()),
                fetch_limit,
            )
        } else {
            db.recent_log(limit)
        };
        match loaded {
            Ok(rows) => {
                let fetched = rows.len();
                self.log = rows
                    .into_iter()
                    .filter(|row| {
                        if name_filter {
                            let needle = name.to_lowercase();
                            let hit = row.name.to_lowercase().contains(&needle)
                                || row
                                    .name_en
                                    .as_deref()
                                    .unwrap_or("")
                                    .to_lowercase()
                                    .contains(&needle);
                            if !hit {
                                return false;
                            }
                        }
                        if self.check_mode {
                            if kind == 1 && row.is_drink {
                                return false;
                            }
                            if kind == 2 && !row.is_drink {
                                return false;
                            }
                            let day = row.day();
                            if use_dates && (day < from.as_str() || day > to.as_str()) {
                                return false;
                            }
                        }
                        true
                    })
                    .collect();
                if name_filter {
                    if let Some(cap) = limit {
                        self.log_has_more = self.log.len() as i64 > cap;
                        self.log.truncate(cap as usize);
                    } else {
                        self.log_has_more = false;
                    }
                } else {
                    self.log_has_more = limit.is_some_and(|cap| fetched as i64 >= cap);
                }
                let filtered = !name.trim().is_empty() || kind != 0 || use_dates;
                let mut parts = Vec::new();
                if filtered {
                    parts.push("Filtered".to_string());
                }
                if !self.log.is_empty() {
                    parts.push(format!("{} loaded", self.log.len()));
                }
                if self.log_has_more {
                    parts.push("more below".into());
                }
                if !parts.is_empty() {
                    self.status = parts.join(" · ");
                }
            }
            Err(err) => self.status = format!("Log: {err:#}"),
        }
        self.reload_log_macros();
        self.rebuild_log_items();
        if append {
            crate::table_list::append(&self.log_list, previous_items, self.log_items.len());
        } else {
            crate::table_list::reset(&self.log_list, self.log_items.len());
        }
    }

    fn rebuild_log_items(&mut self) {
        self.log_items.clear();
        let mut day_kcal: HashMap<String, f64> = HashMap::new();
        let mut day_drinks: HashMap<String, f64> = HashMap::new();
        let mut month_kcal: HashMap<String, f64> = HashMap::new();
        for row in &self.log {
            let day = row.day().to_string();
            *day_kcal.entry(day.clone()).or_insert(0.0) += row.kcal();
            if row.is_drink {
                if let Some(weight) = row.weight {
                    if weight > 0.0 {
                        *day_drinks.entry(day.clone()).or_insert(0.0) += weight;
                    }
                }
            }
            if day.len() >= 7 {
                *month_kcal.entry(day[..7].to_string()).or_insert(0.0) += row.kcal();
            }
        }
        let mut last_month = String::new();
        let mut last_day = String::new();
        let mut day_index = 0usize;
        for (index, row) in self.log.iter().enumerate() {
            let day = row.day().to_string();
            let month = day.get(..7).unwrap_or("").to_string();
            if month != last_month {
                last_month = month.clone();
                self.log_items.push(LogItem::Month {
                    month: month.clone(),
                    kcal: month_kcal.get(&month).copied().unwrap_or(0.0),
                });
            }
            if day != last_day {
                if !last_day.is_empty() {
                    day_index += 1;
                }
                last_day = day.clone();
                self.log_items.push(LogItem::Day {
                    day: day.clone(),
                    day_index,
                    kcal: day_kcal.get(&day).copied().unwrap_or(0.0),
                    drinks: day_drinks.get(&day).copied().unwrap_or(0.0),
                });
            }
            self.log_items.push(LogItem::Row { index, day_index });
        }
        if self.log.is_empty() {
            self.log_items.push(LogItem::Empty);
        }
    }

    fn reload_log_macros(&mut self) {
        let Some(db) = &self.db else {
            return;
        };
        let days: Vec<&str> = self.log.iter().map(FoodLogRow::day).collect();
        let Some(from) = days.iter().copied().min() else {
            return;
        };
        let Some(to) = days.iter().copied().max() else {
            return;
        };
        if let Ok(rows) = db.macros_between(from, to) {
            for row in rows {
                self.macros.insert(row.date.clone(), row);
            }
        }
    }

    fn reload_summaries(&mut self) {
        let Some(db) = &self.db else {
            return;
        };
        let today = CivilDate::today().format();
        let yesterday = CivilDate::today().add_days(-1).format();
        self.today_kcal = db.calories_on(&today).unwrap_or(0.0);
        self.today_drinks = db.drinks_on(&today).unwrap_or(0);
        self.yesterday_kcal = db.calories_on(&yesterday).unwrap_or(0.0);
        self.yesterday_drinks = db.drinks_on(&yesterday).unwrap_or(0);
    }

    fn stats_period_index(&self, cx: &App) -> usize {
        self.stats_period
            .read(cx)
            .selected_index(cx)
            .map(|path| path.row)
            .unwrap_or(0)
    }

    fn stats_label_index(&self, cx: &App) -> usize {
        self.stats_labels
            .read(cx)
            .selected_index(cx)
            .map(|path| path.row)
            .unwrap_or(0)
    }

    fn commit_typed_dates(&mut self, cx: &App) {
        if let Some(date) = CivilDate::parse(&self.filter_from.read(cx).value()) {
            self.filter_from_date = date;
        }
        if let Some(date) = CivilDate::parse(&self.filter_to.read(cx).value()) {
            self.filter_to_date = date;
        }
        if let Some(date) = CivilDate::parse(&self.stats_from.read(cx).value()) {
            self.stats_from_date = date;
        }
        if let Some(date) = CivilDate::parse(&self.stats_to.read(cx).value()) {
            self.stats_to_date = date;
        }
    }

    fn reload_stats(&mut self, cx: &App) {
        self.commit_typed_dates(cx);
        let Some(db) = &self.db else {
            self.stats.clear();
            self.macros.clear();
            self.chart_points.clear();
            return;
        };
        let from = self.stats_from_date.format();
        let to = self.stats_to_date.format();
        self.stats = db.calories_between(&from, &to).unwrap_or_default();
        for row in db.macros_between(&from, &to).unwrap_or_default() {
            self.macros.insert(row.date.clone(), row);
        }
        let period = self.stats_period_index(cx);
        self.stats_period_kind = period;
        self.chart_points = self.build_chart_points(db, &from, &to, period);
        if self.page == Page::Charts {
            self.status = self.chart_status();
        }
    }

    fn build_chart_points(
        &self,
        db: &FoodDb,
        from: &str,
        to: &str,
        period: usize,
    ) -> Vec<(String, f64)> {
        let daily: Vec<(String, f64)> = match self.chart_metric {
            ChartMetric::Calories
            | ChartMetric::Heatmap
            | ChartMetric::CompareLast
            | ChartMetric::CompareSame => self
                .stats
                .iter()
                .map(|day| (day.date.clone(), day.calories))
                .collect(),
            ChartMetric::FoodWeight => db
                .food_weight_between(from, to)
                .unwrap_or_default()
                .into_iter()
                .map(|row| (row.date, row.value / 1000.0))
                .collect(),
            ChartMetric::Drinks => db
                .drinks_weight_between(from, to)
                .unwrap_or_default()
                .into_iter()
                .map(|row| (row.date, row.value / 1000.0))
                .collect(),
            ChartMetric::Protein => self
                .macros
                .values()
                .filter(|row| row.date.as_str() >= from && row.date.as_str() <= to)
                .map(|row| (row.date.clone(), row.protein_g))
                .collect(),
            ChartMetric::Fat => self
                .macros
                .values()
                .filter(|row| row.date.as_str() >= from && row.date.as_str() <= to)
                .map(|row| (row.date.clone(), row.fat_g))
                .collect(),
            ChartMetric::Carb => self
                .macros
                .values()
                .filter(|row| row.date.as_str() >= from && row.date.as_str() <= to)
                .map(|row| (row.date.clone(), row.carb_g))
                .collect(),
        };
        let grouped = group_points(daily, period);
        grouped
    }

    fn chart_status(&self) -> String {
        if self.chart_points.is_empty() {
            return "No chart data".into();
        }
        let mut min_v = f64::MAX;
        let mut max_v = f64::MIN;
        let mut sum = 0.0;
        for (_, value) in &self.chart_points {
            min_v = min_v.min(*value);
            max_v = max_v.max(*value);
            sum += *value;
        }
        let avg = sum / self.chart_points.len() as f64;
        let unit = self.chart_metric.unit();
        format!("Min: {min_v:.1} {unit} | Max: {max_v:.1} {unit} | Avg: {avg:.1} {unit}")
    }

    fn parse_f64(text: &str) -> f64 {
        text.trim().replace(',', ".").parse().unwrap_or(0.0)
    }

    fn calculated_kcal(&self, cx: &App) -> f64 {
        let weight = Self::parse_f64(&self.weight_input.read(cx).value());
        let kcal = Self::parse_f64(&self.kcal_input.read(cx).value());
        if weight > 0.0 && kcal > 0.0 {
            weight * kcal / 100.0
        } else {
            0.0
        }
    }

    fn capitalize_name(text: &str) -> String {
        let mut chars = text.trim().chars();
        match chars.next() {
            Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            None => String::new(),
        }
    }

    fn move_food_item(&mut self, delta: i32, window: &mut Window, cx: &mut Context<Self>) {
        let ids = self.filtered_item_ids(cx);
        let current = self
            .selected_item
            .and_then(|id| ids.iter().position(|item| *item == id));
        let Some(next) = crate::keyboard_nav::list_step(current, delta, ids.len()) else {
            return;
        };
        if let Some(item) = self.items.iter().find(|item| item.id == ids[next]).cloned() {
            self.fill_from_item(&item, window, cx);
            self.item_list.scroll_to_reveal_item(next);
        }
    }

    fn activate_food_item(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_item.is_none() {
            self.move_food_item(1, window, cx);
            return;
        }
        if let Some(id) = self.selected_item {
            if let Some(item) = self.items.iter().find(|item| item.id == id).cloned() {
                self.fill_from_item(&item, window, cx);
            }
        }
    }

    fn fill_from_item(&mut self, item: &FoodItem, window: &mut Window, cx: &mut Context<Self>) {
        self.selected_item = Some(item.id);
        self.is_drink = item.is_drink;
        self.name_input.update(cx, |input, cx| {
            input.set_value(item.name.clone(), window, cx);
        });
        if let Some(weight) = item.default_portion_weight {
            self.weight_input.update(cx, |input, cx| {
                input.set_value(format!("{weight:.0}"), window, cx);
            });
        }
        if let Some(kcal) = item.calories_per_100g {
            self.kcal_input.update(cx, |input, cx| {
                input.set_value(format!("{kcal:.1}"), window, cx);
            });
        }
        cx.notify();
    }

    fn any_form_input_focused(&self, window: &Window, cx: &App) -> bool {
        [
            &self.name_input,
            &self.weight_input,
            &self.kcal_input,
            &self.date_input,
            &self.catalog_search,
            &self.filter_name,
            &self.portion_weight,
            &self.portion_kcal,
        ]
        .into_iter()
        .any(|input| input.read(cx).focus_handle(cx).is_focused(window))
    }

    fn copy_selected_log(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_log else {
            return;
        };
        let Some(row) = self.log.iter().find(|row| row.id == id) else {
            return;
        };
        let text = format!(
            "{}\t{}\t{}\t{:.0}\t{}",
            row.day(),
            row.name,
            row.weight.map(|w| format!("{w}")).unwrap_or_default(),
            row.kcal(),
            if row.is_drink { "drink" } else { "food" }
        );
        crate::toast::copy_text(cx, text);
        self.status = "Copied selected log row".into();
        cx.notify();
    }

    fn add_log(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = Self::capitalize_name(&self.name_input.read(cx).value());
        let weight = Self::parse_f64(&self.weight_input.read(cx).value());
        let kcal = Self::parse_f64(&self.kcal_input.read(cx).value());
        let date = CivilDate::parse(&self.date_input.read(cx).value()).unwrap_or(self.entry_date);
        if name.is_empty() {
            self.status = "Enter food name".into();
            cx.notify();
            return;
        }
        if weight <= 0.0 {
            self.status = "Weight is required".into();
            cx.notify();
            return;
        }
        let Some(db) = &self.db else {
            self.status = "Database is not open".into();
            cx.notify();
            return;
        };
        let name_en = db
            .food_item_by_name(&name)
            .ok()
            .flatten()
            .and_then(|item| item.name_en);
        match db.add_log(
            &date.format(),
            &name,
            name_en.as_deref(),
            weight,
            kcal,
            self.is_drink,
        ) {
            Ok(()) => {
                self.status = format!("Added {name}");
                self.name_input.update(cx, |input, cx| {
                    input.set_value("", window, cx);
                });
                self.weight_input.update(cx, |input, cx| {
                    input.set_value("0", window, cx);
                });
                self.kcal_input.update(cx, |input, cx| {
                    input.set_value("0", window, cx);
                });
                self.is_drink = false;
                self.selected_item = None;
                self.reload_all(cx);
            }
            Err(err) => {
                self.status = format!("Add failed: {err:#}");
                cx.notify();
            }
        }
    }

    fn add_catalog_item(&mut self, cx: &mut Context<Self>) {
        let name = Self::capitalize_name(&self.name_input.read(cx).value());
        if name.is_empty() {
            self.status = "Enter food name".into();
            cx.notify();
            return;
        }
        let kcal = Self::parse_f64(&self.kcal_input.read(cx).value());
        let weight = Self::parse_f64(&self.weight_input.read(cx).value());
        let Some(db) = &self.db else {
            return;
        };
        match db.add_item(
            &name,
            self.is_drink,
            if kcal > 0.0 { Some(kcal) } else { None },
            if weight > 0.0 { Some(weight) } else { None },
        ) {
            Ok(()) => {
                self.status = format!("Catalog item {name} added");
                self.reload_items();
                cx.notify();
            }
            Err(err) => {
                self.status = format!("Catalog add failed: {err:#}");
                cx.notify();
            }
        }
    }

    fn delete_selected(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_log else {
            self.status = "Select a food log row".into();
            cx.notify();
            return;
        };
        let Some(db) = &self.db else {
            return;
        };
        match db.delete_log(id) {
            Ok(()) => {
                self.selected_log = None;
                self.status = "Deleted food log row".into();
                self.reload_all(cx);
            }
            Err(err) => {
                self.status = format!("Delete failed: {err:#}");
                cx.notify();
            }
        }
    }

    fn apply_portion(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let weight = Self::parse_f64(&self.portion_weight.read(cx).value());
        let portion = Self::parse_f64(&self.portion_kcal.read(cx).value());
        if weight <= 0.0 {
            self.status = "Portion weight is required".into();
            cx.notify();
            return;
        }
        let kcal = portion * 100.0 / weight;
        self.weight_input.update(cx, |input, cx| {
            input.set_value(format!("{weight:.0}"), window, cx);
        });
        self.kcal_input.update(cx, |input, cx| {
            input.set_value(format!("{kcal:.1}"), window, cx);
        });
        self.portion_open = false;
        self.status = format!("kcal/100g = {kcal:.1}");
        cx.notify();
    }

    fn open_date_popup(&mut self, target: DateTarget, cx: &mut Context<Self>) {
        let date = match target {
            DateTarget::Entry => self.entry_date,
            DateTarget::FilterFrom => self.filter_from_date,
            DateTarget::FilterTo => self.filter_to_date,
            DateTarget::StatsFrom => self.stats_from_date,
            DateTarget::StatsTo => self.stats_to_date,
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
        let text = date.format();
        match target {
            DateTarget::Entry => {
                self.entry_date = date;
                self.date_input.update(cx, |input, cx| {
                    input.set_value(text, window, cx);
                });
            }
            DateTarget::FilterFrom => {
                self.filter_from_date = date;
                self.filter_from.update(cx, |input, cx| {
                    input.set_value(text, window, cx);
                });
                self.reload_log(cx);
            }
            DateTarget::FilterTo => {
                self.filter_to_date = date;
                self.filter_to.update(cx, |input, cx| {
                    input.set_value(text, window, cx);
                });
                self.reload_log(cx);
            }
            DateTarget::StatsFrom => {
                self.stats_from_date = date;
                self.stats_from.update(cx, |input, cx| {
                    input.set_value(text, window, cx);
                });
                self.reload_stats(cx);
            }
            DateTarget::StatsTo => {
                self.stats_to_date = date;
                self.stats_to.update(cx, |input, cx| {
                    input.set_value(text, window, cx);
                });
                self.reload_stats(cx);
            }
        }
        self.date_popup = None;
        cx.notify();
    }

    fn set_stats_range(
        &mut self,
        from: CivilDate,
        to: CivilDate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.stats_from_date = from;
        self.stats_to_date = to;
        self.stats_from.update(cx, |input, cx| {
            input.set_value(from.format(), window, cx);
        });
        self.stats_to.update(cx, |input, cx| {
            input.set_value(to.format(), window, cx);
        });
        self.reload_stats(cx);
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

    fn summary_card(
        title: &'static str,
        kcal: f64,
        drinks_ml: i64,
        large: bool,
        p: &Palette,
    ) -> impl IntoElement {
        let liters = drinks_ml as f64 / 1000.0;
        Self::group(
            title,
            p,
            v_flex()
                .w_full()
                .items_start()
                .child(
                    div()
                        .text_color(p.text)
                        .font_weight(FontWeight::BOLD)
                        .when(large, |el| el.text_2xl())
                        .when(!large, |el| el.text_xl())
                        .child(format!("{kcal:.1} kcal")),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(p.text_secondary)
                        .child(format!("{liters:.1} L drinks")),
                ),
        )
    }

    fn icon_image(&self, id: &str, size: f32) -> AnyElement {
        if let Some(image) = self.icon_cache.get(id) {
            img(image.clone())
                .size(px(size))
                .object_fit(ObjectFit::Contain)
                .into_any_element()
        } else {
            div().size(px(size)).into_any_element()
        }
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
                    .id("food-caption")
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
                            "Food tracker - Harrix Swiss Knife — Presentation mode"
                        } else {
                            "Food tracker - Harrix Swiss Knife"
                        },
                        p.text,
                    ))
                    .child(crate::caption_chrome::caption_tabs(
                        "food-tabs",
                        ["Food", "Charts"],
                        if self.page == Page::Food { 0 } else { 1 },
                        p.text_secondary,
                        p.text,
                        p.accent,
                        cx.listener(|this, index: &usize, _, cx| {
                            this.page = if *index == 0 {
                                Page::Food
                            } else {
                                Page::Charts
                            };
                            if this.page == Page::Charts {
                                this.reload_stats(cx);
                            }
                            cx.notify();
                        }),
                    ))
                    .child(div().flex_1())
                    // Match Python caption: File / Commands / Help live in menus only —
                    // no duplicate action strip next to the theme toggle.
                    .child(self.render_app_menus(cx))
                    .child(crate::caption_chrome::caption_theme_toggle(
                        "food-theme",
                        "food-theme-btn",
                        self.dark,
                        p.text,
                        cx.listener(|this, _, _, cx| this.toggle_theme(cx)),
                    )),
            )
    }

    fn filtered_item_ids(&self, cx: &App) -> Vec<i64> {
        let needle = self.catalog_search.read(cx).value().to_lowercase();
        self.items
            .iter()
            .filter(|item| {
                needle.is_empty()
                    || item.name.to_lowercase().contains(&needle)
                    || item
                        .name_en
                        .as_deref()
                        .unwrap_or("")
                        .to_lowercase()
                        .contains(&needle)
            })
            .map(|item| item.id)
            .collect()
    }

    fn render_food_items(
        &self,
        catalog_ids: Vec<i64>,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let entity = cx.entity().downgrade();
        let palette = *p;
        let body = list(self.item_list.clone(), move |ix, _, cx| {
            let Some(id) = catalog_ids.get(ix).copied() else {
                return div().into_any_element();
            };
            entity
                .update(cx, |this, cx| this.render_food_item(id, &palette, cx))
                .unwrap_or_else(|_| div().into_any_element())
        })
        .size_full();
        div()
            .id("food-items-scroll")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .p_1()
            .child(crate::table_list::frame(
                "food-items-list",
                &self.item_list,
                body,
            ))
    }

    fn render_food_item(&self, id: i64, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(item) = self.items.iter().find(|item| item.id == id) else {
            return div().into_any_element();
        };
        let selected = self.selected_item == Some(item.id);
        let icon_id = normalize_icon(item.icon_lucide.as_deref(), item.is_drink);
        let kcal_label = if let Some(portion) = item.default_portion_calories {
            format!("{portion:.0} kcal/portion")
        } else if let Some(kcal) = item.calories_per_100g {
            format!("{kcal:.0} kcal/100g")
        } else {
            String::new()
        };
        let name = item.name.clone();
        div()
            .id(("food-item", id as usize))
            .w_full()
            .px_2()
            .py_1()
            .rounded_md()
            .cursor_pointer()
            .when(selected, |el| {
                el.bg(p.selection).border_1().border_color(p.accent)
            })
            .when(!selected, |el| el.hover(|el| el.bg(p.hover)))
            .tooltip(crate::tooltip::hover({
                let mut parts = vec![name.clone()];
                if !kcal_label.is_empty() {
                    parts.push(kcal_label.clone());
                }
                parts.join(" · ")
            }))
            .on_click(cx.listener(move |this, _, window, cx| {
                if let Some(item) = this.items.iter().find(|item| item.id == id).cloned() {
                    this.fill_from_item(&item, window, cx);
                }
            }))
            .child(
                h_flex()
                    .w_full()
                    .gap_2()
                    .items_center()
                    .child(self.icon_image(icon_id, 22.))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(div().text_sm().text_color(p.text).child(name))
                            .when(!kcal_label.is_empty(), |el| {
                                el.child(
                                    div()
                                        .text_xs()
                                        .text_color(p.text_secondary)
                                        .child(kcal_label),
                                )
                            }),
                    ),
            )
            .into_any_element()
    }

    fn selected_item_caption(&self) -> (String, String) {
        if let Some(id) = self.selected_item {
            if let Some(item) = self.items.iter().find(|item| item.id == id) {
                return (
                    format!("Item: {}", item.name),
                    item.name_en.clone().unwrap_or_default(),
                );
            }
        }
        (
            "Item: not selected".into(),
            "Choose a food item in the adjacent panel".into(),
        )
    }

    fn render_food_page(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let calc = self.calculated_kcal(cx);
        let kcal_100 = Self::parse_f64(&self.kcal_input.read(cx).value());
        let catalog_ids = self.filtered_item_ids(cx);
        crate::table_list::sync_len(&self.item_list, catalog_ids.len());
        let (item_title, item_hint) = self.selected_item_caption();

        let advanced_count = usize::from(self.filter_kind != 0) + usize::from(self.use_date_filter);
        let filter_label = if advanced_count == 0 {
            "Filter".to_string()
        } else {
            format!("Filter ({advanced_count})")
        };

        let form_w = self.form_w;
        let items_w = self.items_w;
        let accent = p.accent;
        h_flex()
            .id("food-log-panes")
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
                        "New food entry",
                        p,
                        v_flex()
                            .w_full()
                            .gap_2()
                            .child(
                                v_flex()
                                    .w_full()
                                    .child(
                                        div()
                                            .id("food-item-now")
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(if self.selected_item.is_some() {
                                                p.text
                                            } else {
                                                p.text_secondary
                                            })
                                            .tooltip(crate::tooltip::hover(if self.selected_item.is_some() {
                                                item_title.clone()
                                            } else {
                                                "Choose a food item in the adjacent panel".into()
                                            }))
                                            .child(item_title),
                                    )
                                    .when(!item_hint.is_empty(), |el| {
                                        el.child(
                                            div()
                                                .text_xs()
                                                .text_color(p.text_secondary)
                                                .child(item_hint),
                                        )
                                    }),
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
                                            .child("Description:"),
                                    )
                                    .child(div().flex_1().min_w_0().child(
                                        crate::field_chrome::wrap_tip(
                                            &self.name_input,
                                            window,
                                            cx,
                                            Input::new(&self.name_input),
                                            Some("Food or drink name"),
                                            "Clear food name input",
                                        ),
                                    ))
                                    .child({
                                        let view = cx.entity();
                                        div()
                                            .id("food-kcal-ai-wrap")
                                            .context_menu(move |menu, _, cx| {
                                                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                                                menu.item(crate::app_menu::view_item(
                                                    "Determine portion weight from calories",
                                                    LucideIcon::Sparkles,
                                                    view.clone(),
                                                    |this, _, cx| {
                                                        this.portion_weight_from_calories_with_ai(cx);
                                                    },
                                                ))
                                            })
                                            .child(
                                                Button::new("food-kcal-ai")
                                                    .ghost()
                                                    .icon(LucideIcon::Sparkles)
                                                    .tooltip("Look up calories, drink flag, weight, and entry mode via AI from the food name. Right-click to determine portion weight from calories.")
                                                    .on_click(cx.listener(|this, _, window, cx| {
                                                        this.kcal_with_ai(window, cx);
                                                    })),
                                            )
                                    }),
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
                                            .child("Weight:"),
                                    )
                                    .child(
                                        div().flex_1().child(NumberInput::new(&self.weight_input).bg(crate::field_chrome::field_fill(cx))),
                                    )
                                    .child(div().text_sm().text_color(p.text_secondary).child("g")),
                            )
                            .child(
                                Checkbox::new("food-drink")
                                    .label("Drink")
                                    .checked(self.is_drink)
                                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                        this.is_drink = *checked;
                                        cx.notify();
                                    })),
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
                                            .child("Calories:"),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(px(120.))
                                            .child(NumberInput::new(&self.kcal_input).bg(crate::field_chrome::field_fill(cx))),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(p.text_secondary)
                                            .child("kcal/100g"),
                                    )
                                    .child(
                                        Button::new("food-portion")
                                            .ghost()
                                            .icon(LucideIcon::Calculator)
                                            .tooltip("From portion: enter weight and portion calories to compute kcal/100g")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.portion_open = true;
                                                cx.notify();
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(p.text_secondary)
                                    .child(format!("{kcal_100:.1} kcal / 100g")),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text)
                                    .child(format!("Total: {calc:.1} kcal")),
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
                                        "food-date",
                                        DateTarget::Entry,
                                        &self.date_input,
                                        window,
                                        p,
                                        cx,
                                    )),
                            )
                            .child(
                                Button::new("food-add")
                                    .primary()
                                    .w_full()
                                    .icon(LucideIcon::Plus)
                                    .label("Add food")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.add_log(window, cx);
                                    })),
                            )
                            .when(self.selected_log.is_some(), |el| {
                                el.child(
                                    Button::new("food-save-log")
                                        .w_full()
                                        .icon(LucideIcon::Save)
                                        .label("Save selected row")
                                        .on_click(cx.listener(|this, _, _, cx| this.apply_log_edit(cx))),
                                )
                            }),
                    ))
                    .child(
                        v_flex()
                            .w_full()
                            .gap_2()
                            .child(
                                h_flex()
                                    .w_full()
                                    .gap_2()
                                    .child(
                                        Button::new("food-ai")
                                            .flex_1()
                                            .icon(LucideIcon::Sparkles)
                                            .label("Add with AI")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.add_food_with_ai(false, cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("food-voice")
                                            .flex_1()
                                            .icon(LucideIcon::Mic)
                                            .label("Add by voice")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.add_food_with_ai(true, cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("food-macros")
                                            .flex_1()
                                            .icon(LucideIcon::ChartPie)
                                            .label("Analyze macros")
                                            .tooltip("Analyze missing or outdated day macros for the current week, then open the week report")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.analyze_week_macros(cx);
                                            })),
                                    ),
                            ),
                    )
                    .child({
                        let accent = p.accent;
                        div()
                            .id("food-drop-zone")
                            .w_full()
                            .h(px(56.))
                            .rounded_lg()
                            .border_1()
                            .border_color(p.border)
                            .bg(p.tile_bg)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .text_color(p.text_secondary)
                            .drag_over::<ExternalPaths>(move |style, _, _, _| {
                                style.border_color(accent)
                            })
                            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                                this.handle_dropped_paths(paths.paths(), cx);
                            }))
                            .child("Drop images or food-log JSON here")
                    })
                    .child(Self::summary_card(
                        "Today",
                        self.today_kcal,
                        self.today_drinks,
                        true,
                        p,
                    ))
                    .when(!self.today_macros_status_text().is_empty(), |el| {
                        el.child(
                            div()
                                .text_xs()
                                .text_color(p.text_secondary)
                                .child(self.today_macros_status_text()),
                        )
                    })
                    .child(Self::summary_card(
                        "Yesterday",
                        self.yesterday_kcal,
                        self.yesterday_drinks,
                        false,
                        p,
                    )),
            )
            .child(crate::splitter::handle(
                "food-log-h0",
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
                    .w(px(items_w))
                    .h_full()
                    .flex_shrink_0()
                    .gap_1()
                    .child(
                        div()
                            .id("food-items-header")
                            .text_sm()
                            .text_color(p.text)
                            .tooltip(crate::tooltip::hover(
                                "Select a catalog item for the new food log entry",
                            ))
                            .child("Food item"),
                    )
                    .child(crate::field_chrome::wrap_tip(
                        &self.catalog_search,
                        window,
                        cx,
                        Input::new(&self.catalog_search)
                            .prefix(crate::field_chrome::search_prefix(cx)),
                        None,
                        "Clear catalog search",
                    ))
                    .child(self.render_food_items(catalog_ids, p, cx)),
            )
            .child(crate::splitter::handle(
                "food-log-h1",
                accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        0,
                        1,
                        this.items_w,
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
                            .child(div().flex_1().min_w_0().child(crate::field_chrome::wrap_tip(
                                &self.filter_name,
                                window,
                                cx,
                                Input::new(&self.filter_name)
                                    .prefix(crate::field_chrome::search_prefix(cx)),
                                Some("Filters Name and English Name"),
                                "Clear filter",
                            )))
                            .child(
                                Button::new("food-filter-toggle")
                                    .icon(LucideIcon::Funnel)
                                    .label(filter_label)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.filter_open = !this.filter_open;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("food-delete")
                                    .ghost()
                                    .icon(LucideIcon::Trash)
                                    .tooltip("Delete")
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.delete_selected(cx)),
                                    ),
                            ),
                    )
                    .when(self.filter_open, |el| {
                        el.child(
                            h_flex()
                                .w_full()
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .id("food-filter-type")
                                        .tooltip(crate::tooltip::hover("Type"))
                                        .child(Select::new(&self.filter_type).bg(crate::field_chrome::field_fill(cx)).w(px(120.))),
                                )
                                .child(
                                    div()
                                        .id("food-filter-from-tip")
                                        .tooltip(crate::tooltip::hover("From date"))
                                        .child(self.date_field(
                                            "food-filter-from",
                                            DateTarget::FilterFrom,
                                            &self.filter_from,
                                            window,
                                            p,
                                            cx,
                                        )),
                                )
                                .child(div().text_sm().text_color(p.text_secondary).child("to"))
                                .child(
                                    div()
                                        .id("food-filter-to-tip")
                                        .tooltip(crate::tooltip::hover("To date"))
                                        .child(self.date_field(
                                            "food-filter-to",
                                            DateTarget::FilterTo,
                                            &self.filter_to,
                                            window,
                                            p,
                                            cx,
                                        )),
                                )
                                .child(
                                    Checkbox::new("food-date-filter")
                                        .label("Use date")
                                        .tooltip("Filter by date range")
                                        .checked(self.use_date_filter)
                                        .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                            this.use_date_filter = *checked;
                                            this.reload_log(cx);
                                        })),
                                )
                                .child(
                                    Button::new("food-apply-filter").icon(LucideIcon::Check).label("Apply").on_click(
                                        cx.listener(|this, _, _, cx| this.reload_log(cx)),
                                    ),
                                )
                                .child(
                                    Button::new("food-clear-filter")
                                        .ghost()
                                        .icon(LucideIcon::Broom)
                                        .label("Clear filter")
                                        .tooltip("Clear filter")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.use_date_filter = false;
                                            this.filter_name.update(cx, |input, cx| {
                                                input.set_value("", window, cx);
                                            });
                                            this.filter_type.update(cx, |select, cx| {
                                                select.set_selected_index(
                                                    Some(IndexPath::new(0)),
                                                    window,
                                                    cx,
                                                );
                                            });
                                            this.reload_log(cx);
                                        })),
                                ),
                        )
                    })
                    .child(self.render_food_log(window, p, cx)),
            )
    }

    fn render_food_log(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.request_log_autoload(window, cx);
        let entity = cx.entity().downgrade();
        let palette = *p;
        let body = list(self.log_list.clone(), move |ix, _, cx| {
            entity
                .update(cx, |this, cx| this.render_log_item(ix, &palette, cx))
                .unwrap_or_else(|_| div().into_any_element())
        })
        .size_full();
        v_flex()
            .flex_1()
            .min_h_0()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .child(self.log_header_row(p))
            .child(crate::table_list::frame(
                "food-log-scroll",
                &self.log_list,
                body,
            ))
    }

    fn render_log_item(&self, ix: usize, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let current_month = {
            let today = CivilDate::today();
            format!("{:04}-{:02}", today.year, today.month)
        };
        match self.log_items.get(ix) {
            Some(LogItem::Month { month, kcal }) => h_flex()
                .w_full()
                .h(px(32.))
                .px_2()
                .items_center()
                .justify_between()
                .bg(p.hover)
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(month_label(month, &current_month)),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(p.text)
                        .child(format!("{kcal:.1} kcal")),
                )
                .into_any_element(),
            Some(LogItem::Day {
                day,
                day_index,
                kcal,
                drinks,
            }) => {
                let mut summary = format!("{kcal:.1} kcal");
                if *drinks > 0.0 {
                    summary.push_str(&format!(" · {:.1} L", drinks / 1000.0));
                }
                let macros_label = day_macros_menu_label(self.macros_status(day));
                let chip = calorie_band_fill(*kcal, self.thresholds);
                let day_for_btn = day.clone();
                h_flex()
                    .w_full()
                    .h(px(30.))
                    .px_2()
                    .items_center()
                    .gap_2()
                    .bg(if day_index % 2 == 0 {
                        p.band_even
                    } else {
                        p.band_odd
                    })
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child(day.clone()),
                    )
                    .child(div().flex_1())
                    .child(div().text_sm().text_color(p.text).child(summary))
                    .child(div().size(px(8.)).rounded(px(2.)).bg(chip))
                    .child(
                        Button::new(format!("food-day-macros-{day}"))
                            .ghost()
                            .icon(LucideIcon::ChartPie)
                            .label(macros_label)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.analyze_day_macros(day_for_btn.clone(), cx);
                            })),
                    )
                    .into_any_element()
            }
            Some(LogItem::Row { index, day_index }) => self
                .log
                .get(*index)
                .map(|row| self.log_data_row(row, *day_index, p, cx).into_any_element())
                .unwrap_or_else(|| div().into_any_element()),
            Some(LogItem::Empty) => div()
                .w_full()
                .py_6()
                .flex()
                .justify_center()
                .text_sm()
                .text_color(p.text_secondary)
                .child("Nothing found")
                .into_any_element(),
            None => div().into_any_element(),
        }
    }

    fn log_header_row(&self, p: &Palette) -> impl IntoElement {
        h_flex()
            .w_full()
            .h(px(28.))
            .px_2()
            .items_center()
            .border_b_1()
            .border_color(p.border)
            .bg(p.hover)
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.text_secondary)
            .child(div().w(px(64.)).child("ID"))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child("Name"),
            )
            .child(div().w(px(72.)).child("Is Drink"))
            .child(div().w(px(72.)).child("Weight"))
            .child(div().w(px(88.)).child("kcal/100g"))
            .child(div().w(px(64.)).child("kcal"))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child("English Name"),
            )
    }

    fn log_data_row(
        &self,
        row: &FoodLogRow,
        day_index: usize,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.selected_logs.contains(&row.id) || self.selected_log == Some(row.id);
        let id = row.id;
        let day = row.day().to_string();
        let macros_label = match self.macros_status(row.day()) {
            DayMacrosStatus::Missing => "Analyze day macros",
            status => day_macros_menu_label(status),
        };
        let band = if day_index % 2 == 0 {
            p.band_even
        } else {
            p.band_odd
        };
        h_flex()
            .id(("food-log-row", id as usize))
            .w_full()
            .h(px(30.))
            .px_2()
            .items_center()
            .cursor_pointer()
            .bg(if selected { p.selection } else { band })
            .when(selected, |el| el.border_1().border_color(p.accent))
            .hover(|el| el.bg(p.hover))
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                if event.modifiers().control {
                    if !this.selected_logs.insert(id) {
                        this.selected_logs.remove(&id);
                    }
                } else {
                    this.selected_logs.clear();
                    this.selected_logs.insert(id);
                }
                this.selected_log = Some(id);
                cx.notify();
            }))
            .context_menu({
                let view = cx.entity();
                move |menu, _, cx| {
                    crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                    let _ = view.update(cx, |this, cx| {
                        if !this.selected_logs.contains(&id) {
                            this.selected_logs.clear();
                            this.selected_logs.insert(id);
                        }
                        this.selected_log = Some(id);
                        cx.notify();
                    });
                    let mut menu = menu
                        .item(crate::app_menu::view_item(
                            "Filter by name",
                            LucideIcon::ListFilter,
                            view.clone(),
                            move |this, window, cx| this.filter_selected_name(window, cx),
                        ))
                        .item(crate::app_menu::view_item(
                            "Filter by date",
                            LucideIcon::CalendarDays,
                            view.clone(),
                            move |this, window, cx| this.filter_selected_date(window, cx),
                        ))
                        .item(crate::app_menu::view_item(
                            "Set this date in main field",
                            LucideIcon::Calendar,
                            view.clone(),
                            {
                                let day = day.clone();
                                move |this, window, cx| this.set_form_date(&day, 0, window, cx)
                            },
                        ))
                        .item(crate::app_menu::view_item(
                            "Set this date − 1 day",
                            LucideIcon::Calendar,
                            view.clone(),
                            {
                                let day = day.clone();
                                move |this, window, cx| this.set_form_date(&day, -1, window, cx)
                            },
                        ))
                        .item(crate::app_menu::view_item(
                            "Set this date + 1 day",
                            LucideIcon::Calendar,
                            view.clone(),
                            {
                                let day = day.clone();
                                move |this, window, cx| this.set_form_date(&day, 1, window, cx)
                            },
                        ))
                        .item(crate::app_menu::view_item(
                            "I ate half",
                            LucideIcon::Utensils,
                            view.clone(),
                            |this, _, cx| this.scale_selected_logs(0.5, cx),
                        ))
                        .item(crate::app_menu::view_item(
                            "I ate a third",
                            LucideIcon::Utensils,
                            view.clone(),
                            |this, _, cx| this.scale_selected_logs(1.0 / 3.0, cx),
                        ))
                        .item(crate::app_menu::view_item(
                            "I ate two thirds",
                            LucideIcon::Utensils,
                            view.clone(),
                            |this, _, cx| this.scale_selected_logs(2.0 / 3.0, cx),
                        ))
                        .item(crate::app_menu::view_item(
                            "I ate %…",
                            LucideIcon::Percent,
                            view.clone(),
                            |this, _, cx| this.prompt_eaten_percent(cx),
                        ))
                        .item(crate::app_menu::view_item(
                            "Move to date…",
                            LucideIcon::Calendar,
                            view.clone(),
                            |this, _, cx| this.prompt_move_log_date(cx),
                        ))
                        .item(crate::app_menu::view_item(
                            "Recalculate from catalog",
                            LucideIcon::RefreshCw,
                            view.clone(),
                            |this, _, cx| this.recalc_selected_logs(cx),
                        ));
                    let (multi, actions) = view.update(cx, |this, _| {
                        (
                            this.selected_logs.len() > 1,
                            this.selected_macros_actions(&day),
                        )
                    });
                    if multi {
                        if actions.fill_count > 0 {
                            menu = menu.item(crate::app_menu::view_item(
                                format!("Fill in macros ({})", actions.fill_count),
                                LucideIcon::ChartColumn,
                                view.clone(),
                                |this, _, cx| this.fill_selected_macros(cx),
                            ));
                        }
                        menu = menu.item(crate::app_menu::view_item(
                            format!("Recalculate macros ({})", actions.recalculate_count),
                            LucideIcon::RefreshCw,
                            view.clone(),
                            |this, _, cx| this.recalculate_selected_macros(cx),
                        ));
                        if !actions.period_from.is_empty() {
                            menu = menu.item(crate::app_menu::view_item(
                                format!(
                                    "Period macros ({} … {})",
                                    actions.period_from, actions.period_to
                                ),
                                LucideIcon::ChartPie,
                                view.clone(),
                                {
                                    let from = actions.period_from.clone();
                                    let to = actions.period_to.clone();
                                    move |this, _, cx| {
                                        this.open_period_macros(from.clone(), to.clone(), cx)
                                    }
                                },
                            ));
                        }
                    } else {
                        menu = menu.item(crate::app_menu::view_item(
                            macros_label,
                            LucideIcon::ChartColumn,
                            view.clone(),
                            {
                                let day = day.clone();
                                move |this, _, cx| this.analyze_day_macros(day.clone(), cx)
                            },
                        ));
                    }
                    menu.item(crate::app_menu::view_item(
                        "Recalculate calories with AI",
                        LucideIcon::Sparkles,
                        view.clone(),
                        |this, _, cx| this.recalculate_selected_log_calories_with_ai(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Add to Food Items (with weight)",
                        LucideIcon::Plus,
                        view.clone(),
                        |this, _, cx| this.add_selected_log_to_items(true, cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Add to Food Items (without weight)",
                        LucideIcon::Plus,
                        view.clone(),
                        |this, _, cx| this.add_selected_log_to_items(false, cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Merge into recipe",
                        LucideIcon::Layers,
                        view.clone(),
                        |this, _, cx| this.merge_selected_into_recipe(cx),
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Export to Excel…",
                        LucideIcon::FileSpreadsheet,
                        view.clone(),
                        |this, _, cx| this.export_log_excel(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Refresh",
                        LucideIcon::RefreshCw,
                        view.clone(),
                        |this, _, cx| this.reload_all(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Delete",
                        LucideIcon::Trash,
                        view.clone(),
                        |this, _, cx| this.confirm_delete_selected(cx),
                    ))
                }
            })
            .text_sm()
            .text_color(p.text)
            .child(div().w(px(64.)).child(id.to_string()))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(row.name.clone()),
            )
            .child(
                div()
                    .w(px(72.))
                    .flex()
                    .justify_center()
                    .when(row.is_drink, |el| el.child(self.icon_image("coffee", 18.))),
            )
            .child(
                div().w(px(72.)).child(
                    row.weight
                        .map(|value| format!("{value:.0}"))
                        .unwrap_or_default(),
                ),
            )
            .child(
                div().w(px(88.)).child(
                    row.calories_per_100g
                        .map(|value| format!("{value:.1}"))
                        .unwrap_or_default(),
                ),
            )
            .child(div().w(px(64.)).child(format!("{:.1}", row.kcal())))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_color(p.text_secondary)
                    .child(row.name_en.clone().unwrap_or_default()),
            )
    }

    fn render_stats_page(
        &self,
        window: &mut Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        const STATS_TABLE_W: f32 = 640.;
        let mut table_rows = v_flex().w(px(STATS_TABLE_W)).flex_shrink_0();
        table_rows = table_rows.child(
            h_flex()
                .w_full()
                .h(px(26.))
                .px_2()
                .items_center()
                .overflow_hidden()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_secondary)
                .child(div().w(px(96.)).flex_shrink_0().child("Date"))
                .child(div().w(px(72.)).flex_shrink_0().child("Calories"))
                .child(div().w(px(48.)).flex_shrink_0().child("P"))
                .child(div().w(px(48.)).flex_shrink_0().child("F"))
                .child(div().w(px(48.)).flex_shrink_0().child("C"))
                .child(div().w(px(48.)).flex_shrink_0().child("Fi"))
                .child(div().w(px(64.)).flex_shrink_0().child("kcal"))
                .child(div().w(px(180.)).flex_shrink_0().child("Notes")),
        );
        let stats_days: Rc<Vec<String>> =
            Rc::new(self.stats.iter().map(|row| row.date.clone()).collect());
        table_rows = table_rows.child(crate::scroll_pane::rows(
            &self.stats_scroll,
            window,
            26.,
            self.stats.len(),
            |index| {
                let day = &self.stats[index];
                let analysis = self.macros.get(&day.date);
                let (
                    p_text,
                    f_text,
                    c_text,
                    fi_text,
                    kcal_text,
                    notes_text,
                    p_fill,
                    f_fill,
                    c_fill,
                ) = if let Some(row) = analysis {
                    (
                        format!("{:.1}", row.protein_g),
                        format!("{:.1}", row.fat_g),
                        format!("{:.1}", row.carb_g),
                        row.fiber_g
                            .map(|value| format!("{value:.1}"))
                            .unwrap_or_else(|| "—".into()),
                        format!("{:.0}", row.kcal),
                        if row.notes.trim().is_empty() {
                            "—".into()
                        } else {
                            row.notes.clone()
                        },
                        macro_fill(row.protein_g, row.norm_protein_g),
                        macro_fill(row.fat_g, row.norm_fat_g),
                        macro_fill(row.carb_g, row.norm_carb_g),
                    )
                } else {
                    (
                        "—".into(),
                        "—".into(),
                        "—".into(),
                        "—".into(),
                        "—".into(),
                        "—".into(),
                        None,
                        None,
                        None,
                    )
                };
                let stats_day = day.date.clone();
                let view = cx.entity();
                h_flex()
                    .id(SharedString::from(format!("food-stats-{}", day.date)))
                    .w_full()
                    .h(px(26.))
                    .px_2()
                    .items_center()
                    .overflow_hidden()
                    .text_sm()
                    .text_color(p.text)
                    .cursor_pointer()
                    .on_click({
                        let day = stats_day.clone();
                        cx.listener(move |this, _, _, cx| {
                            this.analyze_day_macros(day.clone(), cx);
                        })
                    })
                    .context_menu({
                        let day = stats_day.clone();
                        let stats_days = stats_days.clone();
                        move |menu, _, cx| {
                            crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                            // The status reads the database, so it waits for the menu.
                            let (stats_label, actions) = view.update(cx, |this, _| {
                                (
                                    day_macros_menu_label(this.macros_status(&day)),
                                    this.macros_actions_for_days(&stats_days, &day),
                                )
                            });
                            let mut menu = menu.item(crate::app_menu::view_item(
                                stats_label,
                                LucideIcon::ChartColumn,
                                view.clone(),
                                {
                                    let day = day.clone();
                                    move |this, _, cx| this.analyze_day_macros(day.clone(), cx)
                                },
                            ));
                            if actions.fill_count > 0 {
                                menu = menu.item(crate::app_menu::view_item(
                                    format!("Fill in macros ({})", actions.fill_count),
                                    LucideIcon::ChartColumn,
                                    view.clone(),
                                    {
                                        let days = stats_days.clone();
                                        move |this, _, cx| {
                                            this.fill_macros_for_days(days.to_vec(), cx)
                                        }
                                    },
                                ));
                            }
                            if actions.recalculate_count > 0 {
                                menu = menu.item(crate::app_menu::view_item(
                                    format!("Recalculate macros ({})", actions.recalculate_count),
                                    LucideIcon::RefreshCw,
                                    view.clone(),
                                    {
                                        let days = stats_days.clone();
                                        move |this, _, cx| {
                                            this.recalculate_macros_for_days(days.to_vec(), cx)
                                        }
                                    },
                                ));
                            }
                            if !actions.period_from.is_empty() {
                                menu = menu.item(crate::app_menu::view_item(
                                    format!(
                                        "Period macros ({} … {})",
                                        actions.period_from, actions.period_to
                                    ),
                                    LucideIcon::ChartPie,
                                    view.clone(),
                                    {
                                        let from = actions.period_from.clone();
                                        let to = actions.period_to.clone();
                                        move |this, _, cx| {
                                            this.open_period_macros(from.clone(), to.clone(), cx)
                                        }
                                    },
                                ));
                            }
                            menu.item(crate::app_menu::view_item(
                                "Update table and chart",
                                LucideIcon::RefreshCw,
                                view.clone(),
                                |this, _, cx| this.reload_all(cx),
                            ))
                            .item(crate::app_menu::view_item(
                                "Export stats table to Excel",
                                LucideIcon::FileSpreadsheet,
                                view.clone(),
                                |this, _, cx| this.export_stats_table(cx),
                            ))
                        }
                    })
                    .child(div().w(px(96.)).flex_shrink_0().child(day.date.clone()))
                    .child(
                        div()
                            .w(px(72.))
                            .flex_shrink_0()
                            .rounded_sm()
                            .bg(calorie_band_fill(day.calories, self.thresholds))
                            .child(format!("{:.1}", day.calories)),
                    )
                    .child({
                        let mut cell = div().w(px(48.)).flex_shrink_0().child(p_text);
                        if let Some(fill) = p_fill {
                            cell = cell.rounded_sm().bg(fill);
                        }
                        cell
                    })
                    .child({
                        let mut cell = div().w(px(48.)).flex_shrink_0().child(f_text);
                        if let Some(fill) = f_fill {
                            cell = cell.rounded_sm().bg(fill);
                        }
                        cell
                    })
                    .child({
                        let mut cell = div().w(px(48.)).flex_shrink_0().child(c_text);
                        if let Some(fill) = c_fill {
                            cell = cell.rounded_sm().bg(fill);
                        }
                        cell
                    })
                    .child(div().w(px(48.)).flex_shrink_0().child(fi_text))
                    .child(div().w(px(64.)).flex_shrink_0().child(kcal_text))
                    .child(
                        div()
                            .w(px(180.))
                            .flex_shrink_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(notes_text),
                    )
            },
        ));

        let mut radios = v_flex().w_full().gap_1();
        for metric in ChartMetric::all() {
            let checked = self.chart_metric == metric;
            radios = radios.child(
                Radio::new(metric.label())
                    .label(metric.label())
                    .checked(checked)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.chart_metric = metric;
                        this.reload_stats(cx);
                        cx.notify();
                    })),
            );
        }

        let stats_w = self.stats_w;
        let accent = p.accent;
        h_flex()
            .id("food-stats-panes")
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
                    .w(px(stats_w))
                    .h_full()
                    .flex_shrink_0()
                    .min_h_0()
                    .gap_2()
                    .child(Self::group("Chart", p, radios))
                    .child(div().text_sm().text_color(p.text).child("Daily calories"))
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
                            .child(crate::scroll_pane::both(
                                "food-stats-table",
                                &self.stats_scroll,
                                table_rows,
                            )),
                    ),
            )
            .child(crate::splitter::handle(
                "food-stats-h0",
                accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        1,
                        0,
                        this.stats_w,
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
                                            .child("Period"),
                                    )
                                    .child(
                                        Select::new(&self.stats_period)
                                            .bg(crate::field_chrome::field_fill(cx))
                                            .w(px(110.)),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(p.text_secondary)
                                            .child("Labels"),
                                    )
                                    .child(
                                        Select::new(&self.stats_labels)
                                            .bg(crate::field_chrome::field_fill(cx))
                                            .w(px(90.)),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .w_full()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        div().text_sm().text_color(p.text_secondary).child("From:"),
                                    )
                                    .child(self.date_field(
                                        "food-stats-from",
                                        DateTarget::StatsFrom,
                                        &self.stats_from,
                                        window,
                                        p,
                                        cx,
                                    ))
                                    .child(
                                        div().text_sm().text_color(p.text_secondary).child("To:"),
                                    )
                                    .child(self.date_field(
                                        "food-stats-to",
                                        DateTarget::StatsTo,
                                        &self.stats_to,
                                        window,
                                        p,
                                        cx,
                                    ))
                                    .child(
                                        Button::new("food-week")
                                            .icon(LucideIcon::CalendarDays)
                                            .label("Last week")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                let today = CivilDate::today();
                                                this.set_stats_range(
                                                    today.add_days(-6),
                                                    today,
                                                    window,
                                                    cx,
                                                );
                                            })),
                                    )
                                    .child(
                                        Button::new("food-month")
                                            .icon(LucideIcon::Calendar)
                                            .label("Last month")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                let today = CivilDate::today();
                                                this.set_stats_range(
                                                    today.add_months(-1),
                                                    today,
                                                    window,
                                                    cx,
                                                );
                                            })),
                                    )
                                    .child(
                                        Button::new("food-year")
                                            .icon(LucideIcon::CalendarRange)
                                            .label("Last year")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                let today = CivilDate::today();
                                                this.set_stats_range(
                                                    today.add_months(-12),
                                                    today,
                                                    window,
                                                    cx,
                                                );
                                            })),
                                    )
                                    .child(
                                        Button::new("food-all-time")
                                            .icon(LucideIcon::Infinity)
                                            .label("All time")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                let today = CivilDate::today();
                                                let from = this
                                                    .db
                                                    .as_ref()
                                                    .and_then(|db| {
                                                        db.earliest_date().ok().flatten()
                                                    })
                                                    .and_then(|text| CivilDate::parse(&text))
                                                    .unwrap_or(today);
                                                this.set_stats_range(from, today, window, cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("food-stats-update")
                                            .primary()
                                            .icon(LucideIcon::RefreshCw)
                                            .label("Refresh")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.reload_stats(cx);
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    )
                    .child(self.render_chart_body(p)),
            )
    }

    fn render_chart_body(&self, p: &Palette) -> AnyElement {
        match self.chart_metric {
            ChartMetric::Heatmap => self.render_heatmap(p).into_any_element(),
            ChartMetric::CompareLast | ChartMetric::CompareSame => {
                self.render_compare(p).into_any_element()
            }
            _ => self.render_line_chart(p).into_any_element(),
        }
    }

    fn render_heatmap(&self, p: &Palette) -> impl IntoElement {
        let mut grid = h_flex().w_full().flex_wrap().gap_1();
        let by_date: HashMap<&str, f64> = self
            .stats
            .iter()
            .map(|day| (day.date.as_str(), day.calories))
            .collect();
        let mut cursor = self.stats_from_date;
        let end = self.stats_to_date;
        let mut guard = 0;
        while cursor.day_number() <= end.day_number() && guard < 4000 {
            let key = cursor.format();
            let calories = by_date.get(key.as_str()).copied();
            let fill = calories
                .map(|value| calorie_band_fill(value, self.thresholds))
                .unwrap_or(p.hover);
            let label = if cursor.day == 1 {
                format!("{:02}-{:02}", cursor.month, cursor.day)
            } else {
                format!("{:02}", cursor.day)
            };
            grid = grid.child(
                v_flex()
                    .w(px(52.))
                    .h(px(44.))
                    .rounded_md()
                    .bg(fill)
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .text_xs()
                            .text_color(if calories.is_some() {
                                hexa(0x1A_1A_1A, 0.9)
                            } else {
                                p.text_secondary
                            })
                            .child(label),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(if calories.is_some() {
                                hexa(0x1A_1A_1A, 0.94)
                            } else {
                                p.text_secondary
                            })
                            .child(
                                calories
                                    .map(|value| format!("{value:.0}"))
                                    .unwrap_or_else(|| "—".into()),
                            ),
                    ),
            );
            cursor = cursor.add_days(1);
            guard += 1;
        }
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
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child("Calories heatmap"),
            )
            .child(crate::scroll_pane::vertical(
                "food-heatmap-scroll",
                &self.heatmap_scroll,
                grid,
            ))
    }

    fn render_compare(&self, p: &Palette) -> impl IntoElement {
        let series = self.compare_series();
        let mut y_max = 1.0_f64;
        for (_, points) in &series {
            for (_, value) in points {
                y_max = y_max.max(*value);
            }
        }
        y_max *= 1.08;
        let y_min = 0.0;
        let colors = [
            hexa(0x3A_78_BC, 0.95),
            hexa(0x4C_AF_50, 0.85),
            hexa(0xC4_9A_2A, 0.85),
            hexa(0xCC_58_4C, 0.85),
            hexa(0x7B_61_FF, 0.85),
            hexa(0x2A_9D_8F, 0.85),
        ];
        let paint_series = series.clone();
        let grid = p.border;
        let mut legend = h_flex().w_full().flex_wrap().gap_2();
        for (index, (label, _)) in series.iter().enumerate() {
            legend = legend.child(
                div()
                    .text_xs()
                    .text_color(colors[index % colors.len()])
                    .child(label.clone()),
            );
        }
        let axis_labels = (1..=31)
            .map(|day| (day.to_string(), 0.0))
            .collect::<Vec<_>>();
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
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(format!(
                        "{} · cumulative kcal by day of month",
                        self.chart_metric.label()
                    )),
            )
            .child(legend)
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
                                paint_axes(window, bounds, y_min, y_max, grid);
                                for (index, (_, points)) in paint_series.iter().enumerate() {
                                    paint_day_series(
                                        window,
                                        bounds,
                                        points,
                                        y_min,
                                        y_max,
                                        colors[index % colors.len()],
                                    );
                                }
                            },
                        )
                        .absolute()
                        .inset_0()
                    })
                    .child(chart_axis_labels(
                        &axis_labels,
                        y_min,
                        y_max,
                        p.text_secondary,
                        p.text,
                        self.stats_label_kind,
                    )),
            )
    }

    fn compare_series(&self) -> Vec<(String, Vec<(u32, f64)>)> {
        let Some(db) = self.db.as_ref() else {
            return Vec::new();
        };
        let today = CivilDate::today();
        let mut series = Vec::new();
        if self.chart_metric == ChartMetric::CompareSame {
            for index in 0..8 {
                let year = today.year - index;
                let dim = crate::soft_calendar::days_in_month(year, today.month);
                let from = CivilDate::new(year, today.month, 1).format();
                let to = CivilDate::new(year, today.month, dim).format();
                let points = db.calories_between(&from, &to).unwrap_or_default();
                let extend = if index == 0 { today.day.min(dim) } else { dim };
                series.push((
                    format!("{} {year}", MONTHS_FULL[today.month as usize - 1]),
                    cumulative_by_day(&points, extend),
                ));
            }
        } else {
            for index in 0..6 {
                let month_start = CivilDate::new(today.year, today.month, 1).add_months(-index);
                let dim = crate::soft_calendar::days_in_month(month_start.year, month_start.month);
                let from = month_start.format();
                let to = if index == 0 {
                    today.format()
                } else {
                    CivilDate::new(month_start.year, month_start.month, dim).format()
                };
                let extend = if index == 0 { today.day.min(dim) } else { dim };
                let points = db.calories_between(&from, &to).unwrap_or_default();
                let label = format!(
                    "{} {}",
                    MONTHS_FULL[month_start.month as usize - 1],
                    month_start.year
                );
                series.push((
                    if index == 0 {
                        format!("{label} (Current)")
                    } else {
                        label
                    },
                    cumulative_by_day(&points, extend),
                ));
            }
        }
        series
    }

    fn render_line_chart(&self, p: &Palette) -> impl IntoElement {
        let mut points = self.chart_points.clone();
        points.sort_by(|a, b| a.0.cmp(&b.0));
        let period = match self.stats_period_kind {
            1 => "Months",
            2 => "Years",
            _ => "Days",
        };
        let title = format!("{} ({period})", self.chart_metric.chart_title());
        let show_thresholds = self.chart_metric == ChartMetric::Calories;
        let thresholds = self.thresholds;
        let line = p.accent;
        let grid = p.border;
        let text = p.text_secondary;
        let mut y_min = points.iter().map(|p| p.1).fold(f64::MAX, f64::min);
        let mut y_max = points.iter().map(|p| p.1).fold(f64::MIN, f64::max);
        if points.is_empty() {
            y_min = 0.0;
            y_max = 1.0;
        }
        if show_thresholds {
            y_min = y_min.min(thresholds.low);
            y_max = y_max.max(thresholds.medium_high);
        }
        if (y_max - y_min).abs() < 1.0 {
            y_max = y_min + 1.0;
        }
        let pad = (y_max - y_min) * 0.08;
        y_min = (y_min - pad).max(0.0);
        y_max += pad;
        let labels = points.clone();
        let paint_points = points.clone();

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
                    .child(title),
            )
            .when(show_thresholds, |el| {
                el.child(
                    h_flex()
                        .w_full()
                        .gap_3()
                        .justify_center()
                        .child(threshold_legend(
                            "Low",
                            thresholds.low,
                            hexa(0x4C_AF_50, 0.95),
                        ))
                        .child(threshold_legend(
                            "Medium-low",
                            thresholds.medium_low,
                            hexa(0xC4_9A_2A, 0.95),
                        ))
                        .child(threshold_legend(
                            "Medium-high",
                            thresholds.medium_high,
                            hexa(0xCC_58_4C, 0.95),
                        )),
                )
            })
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
                                paint_axes(window, bounds, y_min, y_max, grid);
                                if show_thresholds {
                                    paint_threshold(
                                        window,
                                        bounds,
                                        y_min,
                                        y_max,
                                        thresholds.low,
                                        hexa(0x4C_AF_50, 0.9),
                                    );
                                    paint_threshold(
                                        window,
                                        bounds,
                                        y_min,
                                        y_max,
                                        thresholds.medium_low,
                                        hexa(0xC4_9A_2A, 0.9),
                                    );
                                    paint_threshold(
                                        window,
                                        bounds,
                                        y_min,
                                        y_max,
                                        thresholds.medium_high,
                                        hexa(0xCC_58_4C, 0.9),
                                    );
                                }
                                paint_polyline(window, bounds, &paint_points, y_min, y_max, line);
                            },
                        )
                        .absolute()
                        .inset_0()
                    })
                    .child(chart_axis_labels(
                        &labels,
                        y_min,
                        y_max,
                        text,
                        p.text,
                        self.stats_label_kind,
                    )),
            )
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
                    Button::new("food-cal-prev")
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
                    Button::new("food-cal-next")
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
                        .id(("food-cal", week_i * 7 + day_i))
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

    fn apply_log_edit(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_log else {
            self.status = "Select a food log row".into();
            cx.notify();
            return;
        };
        let name = Self::capitalize_name(&self.name_input.read(cx).value());
        let weight = Self::parse_f64(&self.weight_input.read(cx).value());
        let kcal = Self::parse_f64(&self.kcal_input.read(cx).value());
        let date = CivilDate::parse(&self.date_input.read(cx).value())
            .unwrap_or(self.entry_date)
            .format();
        if name.is_empty() || weight <= 0.0 {
            self.status = "Name and weight are required".into();
            cx.notify();
            return;
        }
        if let Some(db) = self.db.as_ref() {
            match db.update_log(id, &date, &name, weight, kcal, self.is_drink) {
                Ok(()) => self.status = "Food log row updated".into(),
                Err(err) => self.status = format!("Update failed: {err:#}"),
            }
        }
        self.reload_all(cx);
    }

    fn save_selected_item(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_item else {
            self.status = "Select a catalog item".into();
            cx.notify();
            return;
        };
        let name = Self::capitalize_name(&self.name_input.read(cx).value());
        let kcal = Self::parse_f64(&self.kcal_input.read(cx).value());
        let weight = Self::parse_f64(&self.weight_input.read(cx).value());
        if let Some(db) = self.db.as_ref() {
            let name_en = self
                .items
                .iter()
                .find(|item| item.id == id)
                .and_then(|item| {
                    if item.name.trim().to_lowercase() == name.trim().to_lowercase() {
                        item.name_en.clone()
                    } else {
                        None
                    }
                });
            let portion_calories = self
                .items
                .iter()
                .find(|item| item.id == id)
                .and_then(|item| item.default_portion_calories);
            let _ = db.update_item(
                id,
                &name,
                name_en.as_deref(),
                self.is_drink,
                (kcal > 0.0).then_some(kcal),
                (weight > 0.0).then_some(weight),
                portion_calories,
            );
        }
        self.reload_all(cx);
        self.status = "Catalog item saved".into();
        cx.notify();
    }

    fn toggle_check(&mut self, cx: &mut Context<Self>) {
        if self.check_mode {
            self.check_mode = false;
            self.reload_log(cx);
            self.status = "Showing food log".into();
            cx.notify();
            return;
        }
        self.check_problematic_from_menu(cx);
    }

    fn export_log_csv(&mut self, cx: &mut Context<Self>) {
        let mut text = String::from("id;date;name;weight;kcal100;drink\n");
        for row in &self.log {
            text.push_str(&format!(
                "{};{};{};{};{};{}\n",
                row.id,
                row.date,
                row.name,
                row.weight.unwrap_or(0.0),
                row.calories_per_100g.unwrap_or(0.0),
                i64::from(row.is_drink)
            ));
        }
        let path = self.project_root.join("temp").join("food-log.csv");
        let _ = std::fs::create_dir_all(path.parent().unwrap());
        match std::fs::write(&path, text) {
            Ok(()) => self.status = format!("Exported {}", path.display()),
            Err(err) => self.status = format!("Export failed: {err}"),
        }
        cx.notify();
    }

    fn export_log_json(&mut self, cx: &mut Context<Self>) {
        let day = self.entry_date.format();
        let mut items = Vec::new();
        for row in &self.log {
            if row.date != day {
                continue;
            }
            let Some(weight) = row.weight.filter(|value| *value > 0.0) else {
                continue;
            };
            let Some(calories) = row.calories_per_100g.filter(|value| *value >= 0.0) else {
                continue;
            };
            items.push(serde_json::json!({
                "name": row.name,
                "name_en": row.name_en,
                "is_drink": row.is_drink,
                "weight": weight,
                "calorie_mode": "weight",
                "calories_per_100g": calories,
                "portion_calories": null,
                "date": row.date,
            }));
        }
        let payload = serde_json::json!({
            "format": "harrix-food-log",
            "version": 1,
            "exported_at": day,
            "default_date": day,
            "items": items,
        });
        let path = self
            .project_root
            .join("temp")
            .join(format!("food-log-{day}.json"));
        let _ = std::fs::create_dir_all(path.parent().unwrap());
        match serde_json::to_string_pretty(&payload)
            .map_err(|err| err.to_string())
            .and_then(|text| {
                std::fs::write(&path, format!("{text}\n")).map_err(|err| err.to_string())
            }) {
            Ok(()) => self.status = format!("Exported {}", path.display()),
            Err(err) => self.status = format!("Export failed: {err}"),
        }
        cx.notify();
    }

    fn handle_dropped_paths(&mut self, paths: &[std::path::PathBuf], cx: &mut Context<Self>) {
        if let Some(json) = paths.iter().find(|path| {
            path.extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        }) {
            match self.apply_food_log_json(json) {
                Ok(added) => {
                    self.status = format!("Imported {added} food rows");
                    self.reload_all(cx);
                }
                Err(err) => self.status = format!("Import failed: {err}"),
            }
            cx.notify();
            return;
        }
        let images: Vec<(Vec<u8>, String)> = paths
            .iter()
            .filter(|path| {
                path.extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| {
                        matches!(
                            ext.to_ascii_lowercase().as_str(),
                            "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif"
                        )
                    })
            })
            .filter_map(|path| {
                std::fs::read(path)
                    .ok()
                    .map(|bytes| (bytes, "image/png".into()))
            })
            .collect();
        if images.is_empty() {
            self.status = "Drop images or a food-log JSON file".into();
            cx.notify();
            return;
        }
        self.add_food_with_ai_images(cx, images);
    }

    fn import_log_json(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Food log JSON".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                match this.apply_food_log_json(&path) {
                    Ok(added) => {
                        this.status = format!("Imported {added} food rows");
                        this.reload_all(cx);
                    }
                    Err(err) => this.status = format!("Import failed: {err}"),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn apply_food_log_json(&mut self, path: &std::path::Path) -> Result<usize, String> {
        let text = std::fs::read_to_string(path).map_err(|err| err.to_string())?;
        let payload: serde_json::Value =
            serde_json::from_str(&text).map_err(|err| err.to_string())?;
        if payload.get("format").and_then(|value| value.as_str()) != Some("harrix-food-log") {
            return Err("Unsupported food log format".into());
        }
        let default_date = payload
            .get("default_date")
            .and_then(|value| value.as_str())
            .unwrap_or("")
            .to_string();
        let items = payload
            .get("items")
            .and_then(|value| value.as_array())
            .ok_or_else(|| "items must be a list".to_string())?;
        let Some(db) = self.db.as_ref() else {
            return Err("Food database is not open".into());
        };
        let mut added = 0usize;
        for item in items {
            let name = item
                .get("name")
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .trim();
            if name.is_empty() {
                continue;
            }
            let date = item
                .get("date")
                .and_then(|value| value.as_str())
                .filter(|value| !value.is_empty())
                .unwrap_or(&default_date);
            let weight = item
                .get("weight")
                .and_then(|value| value.as_f64())
                .unwrap_or(0.0);
            let calories = item
                .get("calories_per_100g")
                .and_then(|value| value.as_f64())
                .unwrap_or(0.0);
            let drink = item
                .get("is_drink")
                .and_then(|value| value.as_bool())
                .unwrap_or(false);
            let name_en = item.get("name_en").and_then(|value| value.as_str());
            if weight <= 0.0 {
                continue;
            }
            if db
                .add_log(date, name, name_en, weight, calories, drink)
                .is_ok()
            {
                added += 1;
            }
        }
        Ok(added)
    }

    fn open_photos(&mut self, cx: &mut Context<Self>) {
        let config = crate::config::load_app_config(&self.project_root);
        let viewer = config
            .as_ref()
            .and_then(|value| value.get("path_image_viewer"))
            .and_then(|value| value.as_str())
            .unwrap_or("");
        let photos = config
            .as_ref()
            .and_then(|value| value.get("path_photos"))
            .and_then(|value| value.as_str())
            .unwrap_or("");
        if viewer.is_empty() || photos.is_empty() {
            self.status = "path_image_viewer or path_photos is not configured".into();
        } else if std::process::Command::new(viewer)
            .arg(photos)
            .spawn()
            .is_ok()
        {
            self.status = format!("Opened {photos}");
        } else {
            self.status = "Could not open photos".into();
        }
        cx.notify();
    }

    fn kcal_with_ai(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name_input.read(cx).value().to_string();
        if name.trim().is_empty() {
            self.status = "Enter food name".into();
            cx.notify();
            return;
        }
        let root = self.project_root.clone();
        self.status = "Looking up calories…".into();
        cx.notify();
        let (cancel, toast) = crate::toast::begin_http(cx, "Looking up calories…");
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let outcome = {
                        let prompt = crate::ai::build_prompt(
                            &root,
                            "food_kcal_lookup",
                            &[("FOOD_NAME", &name)],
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
                        if let Some(row) = crate::ai::tsv_rows(&text).into_iter().next() {
                            if row.len() >= 2 {
                                let calories =
                                    row[0].replace(',', ".").parse::<f64>().unwrap_or(0.0);
                                let mode = row.get(1).map(String::as_str).unwrap_or("weight");
                                let weight = row
                                    .get(3)
                                    .and_then(|value| value.replace(',', ".").parse::<f64>().ok())
                                    .unwrap_or(0.0);
                                let kcal = if mode.eq_ignore_ascii_case("portion") && weight > 0.0 {
                                    calories * 100.0 / weight
                                } else {
                                    calories
                                };
                                this.kcal_input.update(cx, |input, cx| {
                                    input.set_value(format!("{kcal:.1}"), window, cx);
                                });
                                if weight > 0.0 {
                                    this.weight_input.update(cx, |input, cx| {
                                        input.set_value(format!("{weight:.0}"), window, cx);
                                    });
                                }
                                if row.get(2).is_some_and(|value| {
                                    matches!(
                                        value.to_ascii_lowercase().as_str(),
                                        "yes" | "true" | "1"
                                    )
                                }) {
                                    this.is_drink = true;
                                }
                                this.status = format!("kcal/100g = {kcal:.1}");
                            }
                        }
                    }
                    Err(err) => this.status = format!("kcal AI failed: {err:#}"),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn recalculate_selected_log_calories_with_ai(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<i64> = if self.selected_logs.is_empty() {
            self.selected_log.into_iter().collect()
        } else {
            self.selected_logs.iter().copied().collect()
        };
        let targets: Vec<(i64, String)> = self
            .log
            .iter()
            .filter(|row| ids.contains(&row.id) && !row.name.trim().is_empty())
            .map(|row| (row.id, row.name.clone()))
            .collect();
        if targets.is_empty() {
            self.status = "Select one or more food log rows with a name.".into();
            cx.notify();
            return;
        }
        let root = self.project_root.clone();
        let total = targets.len();
        self.status = format!("Recalculating calories with AI (1/{total})…");
        cx.notify();
        let (cancel, toast) = crate::toast::begin_http(cx, "Recalculating calories with AI…");
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let mut results = Vec::new();
                    for (id, name) in targets {
                        let prompt = crate::ai::build_prompt(
                            &root,
                            "food_kcal_lookup",
                            &[("FOOD_NAME", &name)],
                        )?;
                        let text = crate::ai::ask(&root, &prompt, &[], None)?;
                        results.push((id, name, calories_from_kcal_lookup(&text)));
                    }
                    crate::job_cancel::clear();
                    Ok::<_, anyhow::Error>(results)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if crate::toast::finish_http(cx, toast, &cancel) {
                    this.status = "Cancelled".into();
                    cx.notify();
                    return;
                }
                match outcome {
                    Ok(rows) => {
                        let mut updated = 0usize;
                        let mut failed = Vec::new();
                        if let Some(db) = this.db.as_ref() {
                            for (id, name, kcal) in rows {
                                match kcal {
                                    Some(value) if db.set_log_calories(id, value).is_ok() => {
                                        updated += 1;
                                    }
                                    _ => failed.push(name),
                                }
                            }
                        }
                        this.reload_all(cx);
                        this.status = if failed.is_empty() {
                            format!("Updated calories for {updated} row(s)")
                        } else {
                            format!("Updated {updated} row(s). Failed: {}", failed.join(", "))
                        };
                    }
                    Err(err) => this.status = format!("Calorie AI failed: {err:#}"),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn portion_weight_from_calories_with_ai(&mut self, cx: &mut Context<Self>) {
        let name = self.name_input.read(cx).value().to_string();
        if name.trim().is_empty() {
            self.status = "Enter a food name first.".into();
            cx.notify();
            return;
        }
        let calories = if self.portion_open {
            Self::parse_f64(&self.portion_kcal.read(cx).value())
        } else {
            Self::parse_f64(&self.kcal_input.read(cx).value())
        };
        if calories <= 0.0 {
            self.status = "Enter portion calories first.".into();
            cx.notify();
            return;
        }
        let drink = if self.is_drink { "yes" } else { "no" };
        let root = self.project_root.clone();
        self.status = "Determining portion weight…".into();
        cx.notify();
        let (cancel, toast) = crate::toast::begin_http(cx, "Determining portion weight…");
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let calories_text = format!("{calories:.1}");
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let outcome = {
                        let prompt = crate::ai::build_prompt(
                            &root,
                            "food_portion_weight_from_calories",
                            &[
                                ("FOOD_NAME", &name),
                                ("CALORIES_TOTAL", &calories_text),
                                ("DRINK", drink),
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
                        if let Some((is_drink, weight)) = parse_portion_weight_response(&text) {
                            this.is_drink = is_drink;
                            if weight > 0.0 {
                                let target = if this.portion_open {
                                    this.portion_weight.clone()
                                } else {
                                    this.weight_input.clone()
                                };
                                target.update(cx, |input, cx| {
                                    input.set_value(format!("{weight:.0}"), window, cx);
                                });
                            }
                            this.status = format!("Portion weight = {weight:.0} g");
                        } else {
                            this.status = "Could not parse portion weight response".into();
                        }
                    }
                    Err(err) => this.status = format!("Portion weight AI failed: {err:#}"),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn macros_status(&self, day: &str) -> DayMacrosStatus {
        let Some(db) = self.db.as_ref() else {
            return DayMacrosStatus::Missing;
        };
        let current = food_day_input_hash(&db.day_log_lines(day).unwrap_or_default());
        match db.day_macros(day).ok().flatten() {
            Some(analysis) => resolve_day_macros_status(
                Some(analysis.input_hash.as_str()),
                analysis.fiber_g,
                analysis.norm_fiber_g,
                &current,
            ),
            None => DayMacrosStatus::Missing,
        }
    }

    fn macros_statuses(&self, days: &[String]) -> Vec<(String, DayMacrosStatus)> {
        days.iter()
            .map(|day| (day.clone(), self.macros_status(day)))
            .collect()
    }

    fn macros_actions_for_days(
        &self,
        days: &[String],
        focused: &str,
    ) -> day_macros::MacrosContextActions {
        let shown = unique_calendar_days(days);
        macros_context_actions(&shown, &self.macros_statuses(&shown), focused)
    }

    fn selected_log_days(&self) -> Vec<String> {
        let ids = self.selected_log_ids();
        unique_calendar_days(
            &self
                .log
                .iter()
                .filter(|row| ids.contains(&row.id))
                .map(|row| row.day().to_string())
                .collect::<Vec<_>>(),
        )
    }

    fn selected_macros_actions(&self, focused: &str) -> day_macros::MacrosContextActions {
        self.macros_actions_for_days(&self.selected_log_days(), focused)
    }

    fn today_macros_status_text(&self) -> String {
        let day = CivilDate::today().format();
        match self.macros_status(&day) {
            DayMacrosStatus::Missing => {
                if self
                    .db
                    .as_ref()
                    .and_then(|db| db.day_log_lines(&day).ok())
                    .is_some_and(|rows| !rows.is_empty())
                {
                    "Macros: not analyzed".into()
                } else {
                    String::new()
                }
            }
            DayMacrosStatus::Stale => "Macros: stale — refresh".into(),
            DayMacrosStatus::Ok => self
                .macros
                .get(&day)
                .map(|analysis| {
                    let fiber = analysis
                        .fiber_g
                        .map(|value| format!(" · Fi {value:.0}"))
                        .unwrap_or_default();
                    format!(
                        "P {:.0} · F {:.0} · C {:.0}{fiber} g",
                        analysis.protein_g, analysis.fat_g, analysis.carb_g
                    )
                })
                .unwrap_or_default(),
        }
    }

    fn show_saved_day_macros(&self, day: &str, cx: &mut Context<Self>) {
        let Some(analysis) = self
            .db
            .as_ref()
            .and_then(|db| db.day_macros(day).ok().flatten())
        else {
            return;
        };
        let food = cx.entity();
        macros_view::show_day_macros(
            cx,
            food,
            self.dark,
            day,
            analysis,
            self.macros_status(day).as_str(),
        );
    }

    fn analyze_day_macros(&mut self, day: String, cx: &mut Context<Self>) {
        match self.macros_status(&day) {
            DayMacrosStatus::Ok => self.show_saved_day_macros(&day, cx),
            DayMacrosStatus::Stale | DayMacrosStatus::Missing => {
                self.start_macros_queue(vec![day.clone()], Some(day), None, cx);
            }
        }
    }

    fn refresh_day_macros(&mut self, day: String, cx: &mut Context<Self>) {
        self.start_macros_queue(vec![day.clone()], Some(day), None, cx);
    }

    fn fill_selected_macros(&mut self, cx: &mut Context<Self>) {
        self.fill_macros_for_days(self.selected_log_days(), cx);
    }

    fn fill_macros_for_days(&mut self, days: Vec<String>, cx: &mut Context<Self>) {
        let needing = days_needing_macros(&days, &self.macros_statuses(&days));
        if needing.is_empty() {
            self.status = "Selected days already have up-to-date macros.".into();
            cx.notify();
            return;
        }
        self.start_macros_queue(needing, None, None, cx);
    }

    fn recalculate_selected_macros(&mut self, cx: &mut Context<Self>) {
        self.recalculate_macros_for_days(self.selected_log_days(), cx);
    }

    fn recalculate_macros_for_days(&mut self, days: Vec<String>, cx: &mut Context<Self>) {
        if days.is_empty() {
            return;
        }
        self.start_macros_queue(days, None, None, cx);
    }

    fn analyze_week_macros(&mut self, cx: &mut Context<Self>) {
        let (from, to) = calendar_week_bounds(CivilDate::today());
        let days = self
            .db
            .as_ref()
            .and_then(|db| db.dates_with_log_between(&from, &to).ok())
            .unwrap_or_default();
        if days.is_empty() {
            self.status = format!("No food log days in the current week ({from} … {to}).");
            cx.notify();
            return;
        }
        let needing = days_needing_macros(&days, &self.macros_statuses(&days));
        if needing.is_empty() {
            self.open_range_macros(from, to, cx);
            return;
        }
        self.start_macros_queue(needing, None, Some((from, to)), cx);
    }

    fn open_period_macros(&mut self, from: String, to: String, cx: &mut Context<Self>) {
        let days = self
            .db
            .as_ref()
            .and_then(|db| db.dates_with_log_between(&from, &to).ok())
            .unwrap_or_default();
        if days.is_empty() {
            self.status = "No food log days in the selected range.".into();
            cx.notify();
            return;
        }
        let needing = days_needing_macros(&days, &self.macros_statuses(&days));
        if needing.is_empty() {
            self.open_range_macros(from, to, cx);
            return;
        }
        let view = cx.entity();
        crate::dev::dialogs::open_yes_no(
            cx,
            self.dark,
            "Period macros",
            &format!(
                "{} day(s) from {from} to {to} are missing or stale.\n\nAnalyze/refresh them first, then build the period summary?",
                needing.len()
            ),
            move |cx, result| {
                if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                    return;
                }
                let _ = view.update(cx, |this, cx| {
                    this.start_macros_queue(needing.clone(), None, Some((from.clone(), to.clone())), cx);
                });
            },
        );
    }

    fn refresh_range_macros(&mut self, from: String, to: String, cx: &mut Context<Self>) {
        self.request_range_macros(from, to, cx);
    }

    fn start_macros_queue(
        &mut self,
        days: Vec<String>,
        after_day: Option<String>,
        after_range: Option<(String, String)>,
        cx: &mut Context<Self>,
    ) {
        if self.macros_running {
            self.status = "Wait for the current macros request to finish.".into();
            cx.notify();
            return;
        }
        self.macros_queue = days;
        self.macros_after_day = after_day;
        self.macros_after_range = after_range;
        self.run_next_macros(cx);
    }

    fn run_next_macros(&mut self, cx: &mut Context<Self>) {
        if self.macros_queue.is_empty() {
            self.finish_macros_queue(cx);
            return;
        }
        let day = self.macros_queue.remove(0);
        self.request_day_macros(day, cx);
    }

    fn finish_macros_queue(&mut self, cx: &mut Context<Self>) {
        self.macros_running = false;
        if let Some(day) = self.macros_after_day.take() {
            self.show_saved_day_macros(&day, cx);
        }
        if let Some((from, to)) = self.macros_after_range.take() {
            self.open_range_macros(from, to, cx);
        }
        cx.notify();
    }

    fn request_day_macros(&mut self, day: String, cx: &mut Context<Self>) {
        let lines = self
            .db
            .as_ref()
            .and_then(|db| db.day_log_lines(&day).ok())
            .unwrap_or_default();
        if lines.is_empty() {
            self.status = format!("No food on {day}");
            self.run_next_macros(cx);
            return;
        }
        let total = self
            .db
            .as_ref()
            .and_then(|db| db.calories_on(&day).ok())
            .unwrap_or(0.0);
        let menu = format_day_menu_for_prompt(&lines, total);
        let input_hash = food_day_input_hash(&lines);
        let root = self.project_root.clone();
        let thresholds = self.thresholds;
        let code = crate::ai::local_language_code(&root);
        let language = crate::ai::local_language_name(&code).to_string();
        let low = thresholds.low.to_string();
        let mid = thresholds.medium_low.to_string();
        let high = thresholds.medium_high.to_string();
        self.macros_running = true;
        self.status = format!("Analyzing macros for {day}…");
        cx.notify();
        let toast_message = format!("Analyzing macros for {day}…");
        let (cancel, toast) = crate::toast::begin_http(cx, &toast_message);
        cx.spawn(async move |this, cx| {
            let day_for_job = day.clone();
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let outcome = {
                        let prompt = crate::ai::build_prompt(
                            &root,
                            "food_day_macros",
                            &[
                                ("DATE", &day_for_job),
                                ("DAY_MENU", &menu),
                                ("LOCAL_LANGUAGE", &language),
                                ("KCAL_LOW", &low),
                                ("KCAL_MEDIUM_LOW", &mid),
                                ("KCAL_MEDIUM_HIGH", &high),
                            ],
                        )?;
                        crate::ai::ask(&root, &prompt, &[], None)
                    };
                    crate::job_cancel::clear();
                    outcome
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if crate::toast::finish_http(cx, toast, &cancel) {
                    this.macros_queue.clear();
                    this.macros_after_day = None;
                    this.macros_after_range = None;
                    this.macros_running = false;
                    this.status = "Cancelled".into();
                    cx.notify();
                    return;
                }
                match outcome {
                    Ok(text) => {
                        if let Some(parsed) = parse_day_macros_response(&text) {
                            if let Some(db) = this.db.as_ref() {
                                let _ = db.save_day_macros(&day, &parsed, &input_hash);
                            }
                            this.reload_log_macros();
                            this.status = format!("Macros saved for {day}");
                            this.run_next_macros(cx);
                        } else {
                            this.macros_running = false;
                            this.status = format!("Could not parse macros for {day}");
                            crate::text_result::show_text(
                                cx,
                                this.dark,
                                &format!("Macros {day}"),
                                &text,
                            );
                            cx.notify();
                        }
                    }
                    Err(err) => {
                        this.macros_running = false;
                        this.status = format!("Macros failed: {err:#}");
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    fn range_input_hash(&self, from: &str, to: &str) -> String {
        let days = self
            .db
            .as_ref()
            .and_then(|db| db.dates_with_log_between(from, to).ok())
            .unwrap_or_default();
        let pairs = days
            .iter()
            .map(|day| {
                let food = self
                    .db
                    .as_ref()
                    .map(|db| food_day_input_hash(&db.day_log_lines(day).unwrap_or_default()))
                    .unwrap_or_default();
                let analysis = self
                    .db
                    .as_ref()
                    .and_then(|db| db.day_macros(day).ok().flatten());
                (
                    day.clone(),
                    range_day_hash_token(
                        &food,
                        analysis.as_ref().and_then(|row| row.fiber_g),
                        analysis.as_ref().and_then(|row| row.norm_fiber_g),
                    ),
                )
            })
            .collect::<Vec<_>>();
        food_range_input_hash(&pairs)
    }

    fn range_status(&self, from: &str, to: &str) -> DayMacrosStatus {
        let current = self.range_input_hash(from, to);
        match self
            .db
            .as_ref()
            .and_then(|db| db.range_macros(from, to).ok().flatten())
        {
            Some(analysis) if analysis.input_hash == current => DayMacrosStatus::Ok,
            Some(_) => DayMacrosStatus::Stale,
            None => DayMacrosStatus::Missing,
        }
    }

    fn open_range_macros(&mut self, from: String, to: String, cx: &mut Context<Self>) {
        match self.range_status(&from, &to) {
            DayMacrosStatus::Ok => {
                if let Some(analysis) = self
                    .db
                    .as_ref()
                    .and_then(|db| db.range_macros(&from, &to).ok().flatten())
                {
                    let food = cx.entity();
                    macros_view::show_range_macros(
                        cx,
                        food,
                        self.dark,
                        &from,
                        &to,
                        analysis,
                        DayMacrosStatus::Ok.as_str(),
                    );
                }
            }
            DayMacrosStatus::Missing | DayMacrosStatus::Stale => {
                self.request_range_macros(from, to, cx);
            }
        }
    }

    fn request_range_macros(&mut self, from: String, to: String, cx: &mut Context<Self>) {
        let analyses = self
            .db
            .as_ref()
            .and_then(|db| db.macros_between(&from, &to).ok())
            .unwrap_or_default();
        if analyses.is_empty() {
            self.status = "No day macros analyses in the selected range.".into();
            cx.notify();
            return;
        }
        let summary = format_days_summary_for_range_prompt(&analyses);
        let input_hash = self.range_input_hash(&from, &to);
        let root = self.project_root.clone();
        let thresholds = self.thresholds;
        let code = crate::ai::local_language_code(&root);
        let language = crate::ai::local_language_name(&code).to_string();
        let low = thresholds.low.to_string();
        let mid = thresholds.medium_low.to_string();
        let high = thresholds.medium_high.to_string();
        self.macros_running = true;
        self.status = format!("Analyzing period macros: {from} … {to}…");
        cx.notify();
        let toast_message = self.status.clone();
        let (cancel, toast) = crate::toast::begin_http(cx, &toast_message);
        cx.spawn(async move |this, cx| {
            let from_job = from.clone();
            let to_job = to.clone();
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let outcome = {
                        let prompt = crate::ai::build_prompt(
                            &root,
                            "food_range_macros",
                            &[
                                ("DATE_FROM", &from_job),
                                ("DATE_TO", &to_job),
                                ("DAYS_SUMMARY", &summary),
                                ("LOCAL_LANGUAGE", &language),
                                ("KCAL_LOW", &low),
                                ("KCAL_MEDIUM_LOW", &mid),
                                ("KCAL_MEDIUM_HIGH", &high),
                            ],
                        )?;
                        crate::ai::ask(&root, &prompt, &[], None)
                    };
                    crate::job_cancel::clear();
                    outcome
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.macros_running = false;
                if crate::toast::finish_http(cx, toast, &cancel) {
                    this.status = "Cancelled".into();
                    cx.notify();
                    return;
                }
                match outcome {
                    Ok(text) => {
                        if let Some(parsed) = parse_range_macros_response(&text) {
                            if let Some(db) = this.db.as_ref() {
                                let _ = db.save_range_macros(&from, &to, &parsed, &input_hash);
                            }
                            if let Some(analysis) = this
                                .db
                                .as_ref()
                                .and_then(|db| db.range_macros(&from, &to).ok().flatten())
                            {
                                let food = cx.entity();
                                macros_view::show_range_macros(
                                    cx,
                                    food,
                                    this.dark,
                                    &from,
                                    &to,
                                    analysis,
                                    DayMacrosStatus::Ok.as_str(),
                                );
                            }
                            this.status = format!("Period macros saved for {from} … {to}");
                        } else {
                            this.status = "Could not parse the AI period summary.".into();
                            crate::text_result::show_text(cx, this.dark, "Period macros", &text);
                        }
                    }
                    Err(err) => this.status = format!("Period macros failed: {err:#}"),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn add_food_with_ai(&mut self, voice: bool, cx: &mut Context<Self>) {
        let root = self.project_root.clone();
        let date = self.entry_date.format();
        self.status = if voice {
            "Recording voice…".into()
        } else {
            "Add with AI…".into()
        };
        cx.notify();
        let clipboard = if voice {
            None
        } else {
            crate::clipboard_image::read_image(cx)
        };
        let rx = if voice || clipboard.is_some() {
            None
        } else {
            Some(cx.prompt_for_paths(PathPromptOptions {
                files: true,
                directories: false,
                multiple: true,
                prompt: Some("Food images".into()),
            }))
        };
        cx.spawn(async move |this, cx| {
            let paths = if let Some(rx) = rx {
                rx.await
                    .ok()
                    .and_then(Result::ok)
                    .flatten()
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            let clipboard_image = clipboard.clone();
            let toast_label = if voice {
                "Recording voice…"
            } else {
                "Add with AI…"
            };
            let Ok((cancel, toast)) =
                this.update(cx, |_, cx| crate::toast::begin_http(cx, toast_label))
            else {
                return;
            };
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let outcome = {
                        let raw = if voice {
                            let wav = crate::speech::record_wav(&root, 6)?;
                            crate::ai::transcribe(&root, &wav, "audio/wav")?
                        } else {
                            String::new()
                        };
                        let mut images = Vec::new();
                        if let Some(image) = clipboard_image {
                            images.push(image);
                        }
                        for path in paths {
                            if let Ok(bytes) = std::fs::read(path) {
                                images.push((bytes, "image/png".into()));
                            }
                        }
                        let key = if voice {
                            "food_voice_log_to_tsv"
                        } else {
                            "food_log_to_tsv"
                        };
                        let prompt = crate::ai::build_prompt(&root, key, &[("RAW_DATA", &raw)])?;
                        crate::ai::ask(&root, &prompt, &images, None)
                    };
                    crate::job_cancel::clear();
                    outcome
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if crate::toast::finish_http(cx, toast, &cancel) {
                    this.status = "Cancelled".into();
                    cx.notify();
                    return;
                }
                match outcome {
                    Ok(text) => {
                        let view = cx.entity();
                        let dark = this.dark;
                        crate::text_result::prompt_text(
                            cx,
                            dark,
                            "Review food rows",
                            &text,
                            move |cx, edited| {
                                let _ = view.update(cx, |this, cx| {
                                    let added = this.apply_food_tsv(&date, &edited);
                                    this.status = format!("Added {added} food rows");
                                    this.reload_all(cx);
                                    cx.notify();
                                });
                            },
                        );
                    }
                    Err(err) => {
                        this.status = format!("Food AI failed: {err:#}");
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    pub(crate) fn add_food_with_ai_images(
        &mut self,
        cx: &mut Context<Self>,
        images: Vec<(Vec<u8>, String)>,
    ) {
        let root = self.project_root.clone();
        let date = self.entry_date.format();
        self.status = "Add with AI…".into();
        cx.notify();
        let (cancel, toast) = crate::toast::begin_http(cx, "Add with AI…");
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let outcome = {
                        let prompt =
                            crate::ai::build_prompt(&root, "food_log_to_tsv", &[("RAW_DATA", "")])?;
                        crate::ai::ask(&root, &prompt, &images, None)
                    };
                    crate::job_cancel::clear();
                    outcome
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if crate::toast::finish_http(cx, toast, &cancel) {
                    this.status = "Cancelled".into();
                    cx.notify();
                    return;
                }
                match outcome {
                    Ok(text) => {
                        let view = cx.entity();
                        let dark = this.dark;
                        crate::text_result::prompt_text(
                            cx,
                            dark,
                            "Review food rows",
                            &text,
                            move |cx, edited| {
                                let _ = view.update(cx, |this, cx| {
                                    let added = this.apply_food_tsv(&date, &edited);
                                    this.status = format!("Added {added} food rows");
                                    this.reload_all(cx);
                                    cx.notify();
                                });
                            },
                        );
                    }
                    Err(err) => {
                        this.status = format!("Food AI failed: {err:#}");
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    fn apply_food_tsv(&mut self, date: &str, text: &str) -> usize {
        let mut added = 0usize;
        if let Some(db) = self.db.as_ref() {
            for row in crate::ai::tsv_rows(text) {
                if row.len() < 3 {
                    continue;
                }
                let weight = row[1].replace(',', ".").parse::<f64>().unwrap_or(0.0);
                let calories = row[2].replace(',', ".").parse::<f64>().unwrap_or(0.0);
                let mode = row.get(3).map(String::as_str).unwrap_or("weight");
                let drink = row.get(4).is_some_and(|value| {
                    matches!(
                        value.to_ascii_lowercase().as_str(),
                        "yes" | "true" | "1" | "y"
                    )
                });
                if weight <= 0.0 {
                    continue;
                }
                let kcal = if mode.eq_ignore_ascii_case("portion") {
                    (calories / weight) * 100.0
                } else {
                    calories
                };
                if db.add_log(date, &row[0], None, weight, kcal, drink).is_ok() {
                    added += 1;
                }
            }
        }
        added
    }

    fn translate_food_names(&mut self, cx: &mut Context<Self>) {
        let names = self
            .db
            .as_ref()
            .and_then(|db| db.names_missing_en(250).ok())
            .unwrap_or_default();
        if names.is_empty() {
            self.status = "No food names to translate".into();
            cx.notify();
            return;
        }
        let root = self.project_root.clone();
        let joined = names.join("\n");
        self.status = "Translating food names…".into();
        cx.notify();
        let (cancel, toast) = crate::toast::begin_http(cx, "Translating food names…");
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let outcome = {
                        let prompt = crate::ai::build_prompt(
                            &root,
                            "food_log_translate_names",
                            &[("FOOD_NAMES", &joined)],
                        )?;
                        crate::ai::ask(&root, &prompt, &[], None)
                    };
                    crate::job_cancel::clear();
                    outcome
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if crate::toast::finish_http(cx, toast, &cancel) {
                    this.status = "Cancelled".into();
                    cx.notify();
                    return;
                }
                match outcome {
                    Ok(text) => {
                        let pairs: Vec<(String, String)> = crate::ai::tsv_rows(&text)
                            .into_iter()
                            .filter(|row| row.len() >= 2 && !row[1].trim().is_empty())
                            .map(|row| (row[0].clone(), row[1].clone()))
                            .collect();
                        if pairs.is_empty() {
                            this.status = "Translate returned no names".into();
                        } else {
                            let mut preview = String::from("Name\tEnglish\n");
                            for (name, english) in &pairs {
                                preview.push_str(&format!("{name}\t{english}\n"));
                            }
                            crate::text_result::show_text(
                                cx,
                                this.dark,
                                "Translate with AI — preview",
                                &preview,
                            );
                            let view = cx.entity();
                            crate::dev::dialogs::open_yes_no(
                                cx,
                                this.dark,
                                "Translate with AI — preview",
                                &format!("Save {} translation(s)?", pairs.len()),
                                move |cx, result| {
                                    if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                                        return;
                                    }
                                    let _ = view.update(cx, |this, cx| {
                                        if let Some(db) = this.db.as_ref() {
                                            for (name, english) in &pairs {
                                                let _ = db.set_name_en(name, english);
                                            }
                                        }
                                        this.status = "Food names translated".into();
                                        this.reload_all(cx);
                                    });
                                },
                            );
                        }
                    }
                    Err(err) => this.status = format!("Translate failed: {err:#}"),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

fn group_points(mut daily: Vec<(String, f64)>, period: usize) -> Vec<(String, f64)> {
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
                last.1 += value;
                continue;
            }
        }
        grouped.push((key, value));
    }
    grouped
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

fn paint_threshold(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    y_min: f64,
    y_max: f64,
    value: f64,
    color: Hsla,
) {
    let (left, top, right, bottom) = chart_plot_rect(bounds);
    let y = y_to_px(value, y_min, y_max, top, bottom);
    let mut x = left;
    while x < right {
        let x2 = (x + 8.0).min(right);
        let mut builder = PathBuilder::stroke(px(1.2));
        builder.move_to(point(px(x), px(y)));
        builder.line_to(point(px(x2), px(y)));
        if let Ok(path) = builder.build() {
            window.paint_path(path, color);
        }
        x += 14.0;
    }
}

fn cumulative_by_day(points: &[DayCalories], extend_to: u32) -> Vec<(u32, f64)> {
    let mut daily: Vec<(u32, f64)> = points
        .iter()
        .filter_map(|row| {
            let day = row.date.get(8..10)?.parse().ok()?;
            Some((day, row.calories))
        })
        .collect();
    daily.sort_by_key(|row| row.0);
    let mut cumulative = 0.0;
    let mut series = Vec::new();
    for (day, value) in daily {
        cumulative += value;
        series.push((day, cumulative));
    }
    if let Some((last_day, last_value)) = series.last().copied() {
        if last_day < extend_to {
            series.push((extend_to, last_value));
        }
    }
    series
}

fn paint_day_series(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    points: &[(u32, f64)],
    y_min: f64,
    y_max: f64,
    color: Hsla,
) {
    if points.is_empty() {
        return;
    }
    let (left, top, right, bottom) = chart_plot_rect(bounds);
    let mut builder = PathBuilder::stroke(px(1.8));
    for (index, (day, value)) in points.iter().enumerate() {
        let t = ((*day).clamp(1, 31) as f32 - 1.0) / 30.0;
        let x = left + (right - left) * t;
        let y = y_to_px(*value, y_min, y_max, top, bottom);
        if index == 0 {
            builder.move_to(point(px(x), px(y)));
        } else {
            builder.line_to(point(px(x), px(y)));
        }
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

fn round_kcal(value: f64) -> i64 {
    let rounded = (value / 50.0).round() as i64 * 50;
    rounded.max(50)
}

fn estimate_calorie_bands(
    sex: &str,
    age: i64,
    height_cm: f64,
    weight_kg: f64,
    activity: &str,
    lose_weight: bool,
) -> Option<(f64, f64, f64)> {
    if !(10..=120).contains(&age)
        || !(100.0..=250.0).contains(&height_cm)
        || !(30.0..=300.0).contains(&weight_kg)
    {
        return None;
    }
    let sex = sex.trim().to_lowercase();
    if sex != "male" && sex != "female" {
        return None;
    }
    let mut bmr = 10.0 * weight_kg + 6.25 * height_cm - 5.0 * age as f64;
    bmr += if sex == "male" { 5.0 } else { -161.0 };
    let factor = match activity.trim().to_lowercase().as_str() {
        "sedentary" => 1.2,
        "light" => 1.375,
        "active" => 1.725,
        "very_active" => 1.9,
        _ => 1.55,
    };
    let tdee = bmr * factor;
    let scale = if lose_weight { 0.85 } else { 1.0 };
    Some((
        round_kcal(tdee * 0.85 * scale) as f64,
        round_kcal(tdee * scale) as f64,
        round_kcal(tdee * 1.2 * scale) as f64,
    ))
}

fn paint_polyline(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    points: &[(String, f64)],
    y_min: f64,
    y_max: f64,
    color: Hsla,
) {
    if points.is_empty() {
        return;
    }
    let (left, top, right, bottom) = chart_plot_rect(bounds);
    let n = points.len().max(1) as f32;
    let mut builder = PathBuilder::stroke(px(1.8));
    for (i, (_, value)) in points.iter().enumerate() {
        let x = if points.len() == 1 {
            (left + right) / 2.0
        } else {
            left + (right - left) * (i as f32 / (n - 1.0))
        };
        let y = y_to_px(*value, y_min, y_max, top, bottom);
        if i == 0 {
            builder.move_to(point(px(x), px(y)));
        } else {
            builder.line_to(point(px(x), px(y)));
        }
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

fn threshold_legend(label: &'static str, value: f64, color: Hsla) -> impl IntoElement {
    h_flex()
        .gap_1()
        .items_center()
        .child(div().w(px(16.)).h(px(2.)).bg(color))
        .child(
            div()
                .text_xs()
                .text_color(color)
                .child(format!("{label} ≤ {value:.0} kcal")),
        )
}

fn chart_value_label_indexes(points: &[(String, f64)], mode: usize) -> Vec<usize> {
    if points.is_empty() || mode == 2 {
        return Vec::new();
    }
    if mode == 1 && points.len() <= 40 {
        return (0..points.len()).collect();
    }
    let mut indexes = vec![0, points.len() - 1];
    if let Some((min_at, _)) = points
        .iter()
        .enumerate()
        .min_by(|left, right| left.1 .1.total_cmp(&right.1 .1))
    {
        indexes.push(min_at);
    }
    if let Some((max_at, _)) = points
        .iter()
        .enumerate()
        .max_by(|left, right| left.1 .1.total_cmp(&right.1 .1))
    {
        indexes.push(max_at);
    }
    indexes.sort_unstable();
    indexes.dedup();
    indexes
}

fn chart_axis_labels(
    points: &[(String, f64)],
    y_min: f64,
    y_max: f64,
    muted: Hsla,
    text: Hsla,
    label_mode: usize,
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
    if !points.is_empty() {
        let step = (points.len() / 8).max(1);
        let value_indexes = chart_value_label_indexes(points, label_mode);
        for (i, (date, value)) in points.iter().enumerate() {
            let x_pct = if points.len() == 1 {
                0.5
            } else {
                i as f32 / (points.len() - 1) as f32
            };
            if i % step == 0 || i + 1 == points.len() {
                labels = labels.child(
                    div()
                        .absolute()
                        .left(relative(0.08 + x_pct * 0.86))
                        .bottom(px(4.))
                        .text_xs()
                        .text_color(muted)
                        .child(date.get(5..).unwrap_or(date).to_string()),
                );
            }
            if value_indexes.contains(&i) {
                let t = ((*value - y_min) / (y_max - y_min)).clamp(0.0, 1.0) as f32;
                let top_pct = (0.02 + (1.0 - t) * 0.78 - 0.045).max(0.0);
                labels = labels.child(
                    div()
                        .absolute()
                        .left(relative(0.08 + x_pct * 0.86))
                        .top(relative(top_pct))
                        .text_xs()
                        .text_color(text)
                        .child(format!("{value:.0}")),
                );
            }
        }
    }
    labels
}

fn calories_from_kcal_lookup(text: &str) -> Option<f64> {
    let row = crate::ai::tsv_rows(text).into_iter().next()?;
    if row.len() < 2 {
        return None;
    }
    let calories = row[0].replace(',', ".").parse::<f64>().ok()?;
    let mode = row[1].trim();
    let weight = row
        .get(3)
        .and_then(|value| value.replace(',', ".").parse::<f64>().ok())
        .unwrap_or(0.0);
    if mode.eq_ignore_ascii_case("portion") {
        if weight <= 0.0 || calories <= 0.0 {
            return None;
        }
        let implied = calories * 100.0 / weight;
        if implied > 900.0 {
            return Some(calories);
        }
        return Some(implied);
    }
    (calories > 0.0).then_some(calories)
}

fn parse_portion_weight_response(text: &str) -> Option<(bool, f64)> {
    let row = crate::ai::tsv_rows(text).into_iter().next()?;
    if row.len() < 2 {
        return None;
    }
    let drink = row[0].trim().eq_ignore_ascii_case("yes");
    let weight = row[1].replace(',', ".").parse::<f64>().ok()?;
    Some((drink, weight.max(0.0)))
}

impl FoodView {
    fn caption_db_path(&self) -> Option<PathBuf> {
        self.db
            .as_ref()
            .map(|db| db.path.clone())
            .or_else(|| Some(resolve_food_db_path(&self.project_root)))
    }

    fn reopen_database(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        match FoodDb::open(path, &self.project_root) {
            Ok(db) => {
                self.status = format!("Opened {}", db.path.display());
                self.db = Some(db);
                self.reload_all(cx);
            }
            Err(err) => {
                self.db = None;
                self.status = format!("Database: {err:#}");
                cx.notify();
            }
        }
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
                crate::presentation_mode::PresentationApp::Food,
                &self.project_root,
            ) {
                Ok(path) => {
                    self.presentation_mode = true;
                    self.presentation_db = Some(path.clone());
                    self.reopen_database(path, cx);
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
        self.reopen_database(resolve_food_db_path(&self.project_root), cx);
    }

    fn add_food_item_from_menu(&mut self, cx: &mut Context<Self>) {
        let name = Self::capitalize_name(&self.name_input.read(cx).value());
        if !name.is_empty() {
            self.add_catalog_item(cx);
            return;
        }
        let view = cx.entity();
        crate::text_result::prompt_text(cx, self.dark, "Add Food Item", "", move |cx, name| {
            let name = FoodView::capitalize_name(&name);
            if name.is_empty() {
                return;
            }
            let _ = view.update(cx, |this, cx| {
                let kcal = FoodView::parse_f64(&this.kcal_input.read(cx).value());
                let weight = FoodView::parse_f64(&this.weight_input.read(cx).value());
                let Some(db) = &this.db else {
                    return;
                };
                match db.add_item(
                    &name,
                    this.is_drink,
                    if kcal > 0.0 { Some(kcal) } else { None },
                    if weight > 0.0 { Some(weight) } else { None },
                ) {
                    Ok(()) => {
                        this.status = format!("Catalog item {name} added");
                        this.reload_items();
                    }
                    Err(err) => this.status = format!("Add failed: {err:#}"),
                }
                cx.notify();
            });
        });
    }

    fn show_food_items_catalog(&mut self, cx: &mut Context<Self>) {
        self.page = Page::Food;
        self.show_items_catalog = true;
        cx.notify();
    }

    fn add_as_text(&mut self, cx: &mut Context<Self>) {
        let view = cx.entity();
        crate::text_result::prompt_text(
            cx,
            self.dark,
            "Add As Text",
            "Oatmeal\t150\t350\tweight\tno",
            move |cx, text| {
                let _ = view.update(cx, |this, cx| this.apply_food_text(&text, cx));
            },
        );
    }

    fn apply_food_text(&mut self, text: &str, cx: &mut Context<Self>) {
        let date = self.entry_date.format();
        let mut added = 0usize;
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() {
                continue;
            }
            let cols: Vec<&str> = if line.contains('\t') {
                line.split('\t').collect()
            } else {
                line.split(';').collect()
            };
            let name = Self::capitalize_name(cols.first().copied().unwrap_or(""));
            if name.is_empty() {
                continue;
            }
            let weight = cols
                .get(1)
                .and_then(|value| value.trim().parse::<f64>().ok())
                .unwrap_or(100.0);
            let mut kcal = cols
                .get(2)
                .and_then(|value| value.trim().parse::<f64>().ok())
                .unwrap_or(0.0);
            let drink = cols
                .get(4)
                .map(|value| {
                    matches!(
                        value.trim().to_lowercase().as_str(),
                        "yes" | "y" | "1" | "true"
                    )
                })
                .unwrap_or(false);
            let Some(db) = self.db.as_ref() else {
                continue;
            };
            if kcal <= 0.0 {
                if let Ok(Some(item)) = db.food_item_by_name(&name) {
                    kcal = item.calories_per_100g.unwrap_or(0.0);
                }
            }
            let name_en = db
                .food_item_by_name(&name)
                .ok()
                .flatten()
                .and_then(|item| item.name_en);
            if db
                .add_log(&date, &name, name_en.as_deref(), weight, kcal, drink)
                .is_ok()
            {
                added += 1;
            }
        }
        self.reload_all(cx);
        self.status = format!("Added {added} food rows");
        cx.notify();
    }

    fn check_problematic_from_menu(&mut self, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Error",
                "Database connection not available",
            );
            return;
        };
        let rows = db.problematic_log().unwrap_or_default();
        if rows.is_empty() {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "No Issues",
                "No problematic records found!",
            );
            return;
        }
        let missing_weight = rows
            .iter()
            .filter(|row| row.weight.unwrap_or(0.0) <= 0.0)
            .count();
        let missing_calories = rows
            .iter()
            .filter(|row| !row.is_drink && row.calories_per_100g.unwrap_or(0.0) <= 0.0)
            .count();
        self.check_mode = true;
        self.reload_log(cx);
        crate::app_menu::show_text_dialog(
            cx,
            self.dark,
            "Problematic Records",
            &format!(
                "Found {} problematic record(s).\n• Missing or zero weight: {missing_weight}\n• Missing calories (non-drink): {missing_calories}",
                rows.len()
            ),
        );
    }

    fn setup_calorie_thresholds(&mut self, cx: &mut Context<Self>) {
        let current = format!(
            "{:.0};{:.0};{:.0}   or   male;30;180;80;moderate;no",
            self.thresholds.low, self.thresholds.medium_low, self.thresholds.medium_high
        );
        let view = cx.entity();
        crate::text_result::prompt_text(
            cx,
            self.dark,
            "Recalculate calorie thresholds",
            &current,
            move |cx, text| {
                let parts: Vec<&str> = text.split(';').map(str::trim).collect();
                let bands = if parts.len() >= 5 {
                    estimate_calorie_bands(
                        parts[0],
                        parts[1].parse().unwrap_or(0),
                        parts[2].replace(',', ".").parse().unwrap_or(0.0),
                        parts[3].replace(',', ".").parse().unwrap_or(0.0),
                        parts.get(4).copied().unwrap_or("moderate"),
                        parts
                            .get(5)
                            .is_some_and(|value| matches!(*value, "yes" | "1" | "true")),
                    )
                } else {
                    let nums: Vec<f64> =
                        parts.iter().filter_map(|part| part.parse().ok()).collect();
                    if nums.len() < 3 {
                        None
                    } else {
                        Some((nums[0], nums[1], nums[2]))
                    }
                };
                let Some((low, medium_low, medium_high)) = bands else {
                    return;
                };
                let _ = view.update(cx, |this, cx| {
                    let dark = this.dark;
                    let view = cx.entity();
                    crate::dev::dialogs::open_yes_no(
                        cx,
                        dark,
                        "Calorie thresholds",
                        &format!("Save bands {low:.0} / {medium_low:.0} / {medium_high:.0} kcal?"),
                        move |cx, result| {
                            if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                                return;
                            }
                            let _ = view.update(cx, |this, cx| {
                                this.save_calorie_thresholds(low, medium_low, medium_high, cx);
                            });
                        },
                    );
                });
            },
        );
    }

    fn save_calorie_thresholds(
        &mut self,
        low: f64,
        medium_low: f64,
        medium_high: f64,
        cx: &mut Context<Self>,
    ) {
        let path = crate::config::config_file_path(&self.project_root);
        let mut data = crate::config::load_app_config(&self.project_root)
            .unwrap_or(serde_json::Value::Object(Default::default()));
        if let Some(obj) = data.as_object_mut() {
            obj.insert(
                "food_calorie_thresholds".into(),
                serde_json::json!({
                    "low": low,
                    "medium_low": medium_low,
                    "medium_high": medium_high,
                }),
            );
        }
        match std::fs::write(&path, harrix_rslib::dev::dumps_pretty_json(&data)) {
            Ok(()) => {
                self.thresholds = resolve_calorie_thresholds(&self.project_root);
                self.status = "Saved calorie thresholds".into();
            }
            Err(err) => self.status = format!("Could not save calorie thresholds: {err}"),
        }
        cx.notify();
    }

    fn export_stats_table(&mut self, cx: &mut Context<Self>) {
        let headers = vec![
            "Date".into(),
            "Calories".into(),
            "Protein".into(),
            "Fat".into(),
            "Carbohydrates".into(),
        ];
        let rows: Vec<Vec<String>> = self
            .stats
            .iter()
            .map(|day| {
                let macros = self.macros.get(&day.date);
                vec![
                    day.date.clone(),
                    format!("{:.1}", day.calories),
                    macros
                        .map(|row| format!("{:.1}", row.protein_g))
                        .unwrap_or_default(),
                    macros
                        .map(|row| format!("{:.1}", row.fat_g))
                        .unwrap_or_default(),
                    macros
                        .map(|row| format!("{:.1}", row.carb_g))
                        .unwrap_or_default(),
                ]
            })
            .collect();
        let start = self.project_root.join("temp");
        let suggested = crate::table_export::suggested_name("food-stats", true);
        let view = cx.entity();
        crate::table_export::save_with_dialog(
            cx,
            start,
            suggested,
            headers,
            rows,
            "Food stats".into(),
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

    fn selected_log_ids(&self) -> Vec<i64> {
        if !self.selected_logs.is_empty() {
            let mut ids: Vec<i64> = self.selected_logs.iter().copied().collect();
            ids.sort_unstable();
            ids
        } else {
            self.selected_log.into_iter().collect()
        }
    }

    fn filter_selected_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.selected_log else {
            return;
        };
        let Some(name) = self
            .log
            .iter()
            .find(|row| row.id == id)
            .map(|row| row.name.clone())
        else {
            return;
        };
        self.filter_name.update(cx, |input, cx| {
            input.set_value(name, window, cx);
        });
        self.reload_log(cx);
        cx.notify();
    }

    fn set_form_date(
        &mut self,
        day: &str,
        delta: i32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(date) = CivilDate::parse(day).map(|value| value.add_days(delta)) else {
            return;
        };
        self.entry_date = date;
        self.date_input.update(cx, |input, cx| {
            input.set_value(date.format(), window, cx);
        });
        cx.notify();
    }

    fn filter_selected_date(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.selected_log else {
            return;
        };
        let Some(date) = self
            .log
            .iter()
            .find(|row| row.id == id)
            .and_then(|row| CivilDate::parse(row.day()))
        else {
            return;
        };
        self.use_date_filter = true;
        self.filter_from_date = date;
        self.filter_to_date = date;
        self.filter_from.update(cx, |input, cx| {
            input.set_value(date.format(), window, cx);
        });
        self.filter_to.update(cx, |input, cx| {
            input.set_value(date.format(), window, cx);
        });
        self.reload_log(cx);
        cx.notify();
    }

    fn scale_selected_logs(&mut self, fraction: f64, cx: &mut Context<Self>) {
        if !(fraction > 0.0 && fraction <= 1.0) {
            return;
        }
        let ids = self.selected_log_ids();
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let mut changed = 0usize;
        for id in ids {
            let Some(weight) = self
                .log
                .iter()
                .find(|row| row.id == id)
                .and_then(|row| row.weight)
            else {
                continue;
            };
            let scaled = (weight * fraction * 10.0).round() / 10.0;
            if db.set_log_weight(id, scaled).is_ok() {
                changed += 1;
            }
        }
        self.status = format!("Updated weight for {changed} row(s)");
        self.reload_all(cx);
    }

    fn prompt_eaten_percent(&mut self, cx: &mut Context<Self>) {
        let view = cx.entity();
        crate::text_result::prompt_text(cx, self.dark, "I ate %", "50", move |cx, text| {
            let Ok(percent) = text.trim().replace(',', ".").parse::<f64>() else {
                return;
            };
            if !(percent > 0.0 && percent <= 100.0) {
                return;
            }
            let _ = view.update(cx, |this, cx| {
                this.scale_selected_logs(percent / 100.0, cx);
            });
        });
    }

    fn prompt_move_log_date(&mut self, cx: &mut Context<Self>) {
        let current = self
            .selected_log
            .and_then(|id| self.log.iter().find(|row| row.id == id))
            .map(|row| row.day().to_string())
            .unwrap_or_else(|| CivilDate::today().format());
        let view = cx.entity();
        crate::text_result::prompt_text(
            cx,
            self.dark,
            "Move to date",
            &current,
            move |cx, text| {
                let Some(date) = CivilDate::parse(&text) else {
                    return;
                };
                let _ = view.update(cx, |this, cx| {
                    let ids = this.selected_log_ids();
                    if let Some(db) = this.db.as_ref() {
                        for id in ids {
                            let _ = db.set_log_date(id, &date.format());
                        }
                    }
                    this.reload_all(cx);
                });
            },
        );
    }

    fn recalc_selected_logs(&mut self, cx: &mut Context<Self>) {
        let ids = self.selected_log_ids();
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let mut changed = 0usize;
        for id in &ids {
            let Some(name) = self
                .log
                .iter()
                .find(|row| row.id == *id)
                .map(|row| row.name.clone())
            else {
                continue;
            };
            if let Ok(Some(item)) = db.food_item_by_name(&name) {
                if let Some(kcal) = item.calories_per_100g {
                    if db.set_log_calories(*id, kcal).is_ok() {
                        changed += 1;
                    }
                }
            }
        }
        self.status = format!("Recalculated {changed} row(s) from catalog");
        self.reload_all(cx);
    }

    fn add_selected_log_to_items(&mut self, include_weight: bool, cx: &mut Context<Self>) {
        let Some(id) = self.selected_log else {
            return;
        };
        let Some(row) = self.log.iter().find(|row| row.id == id).cloned() else {
            return;
        };
        if row.name.trim().is_empty() {
            self.status = "Food name cannot be empty".into();
            cx.notify();
            return;
        }
        if let Some(db) = self.db.as_ref() {
            if db
                .food_item_by_name(row.name.trim())
                .ok()
                .flatten()
                .is_some()
            {
                self.status = format!(
                    "Food item '{}' already exists in food items table",
                    row.name.trim()
                );
                cx.notify();
                return;
            }
            let weight = if include_weight {
                row.weight.filter(|value| *value > 0.0)
            } else {
                None
            };
            let _ = db.add_item(&row.name, row.is_drink, row.calories_per_100g, weight);
        }
        self.reload_all(cx);
        self.status = format!("Added {} to Food Items", row.name);
        cx.notify();
    }

    fn merge_selected_into_recipe(&mut self, cx: &mut Context<Self>) {
        let ids = self.selected_log_ids();
        if ids.len() < 2 {
            self.status = "Select at least 2 food log rows".into();
            cx.notify();
            return;
        }
        let ingredients: Vec<(String, Option<String>, f64, f64, bool)> = ids
            .iter()
            .filter_map(|id| self.log.iter().find(|row| row.id == *id))
            .filter(|row| !row.name.trim().is_empty())
            .map(|row| {
                (
                    row.name.clone(),
                    row.name_en.clone(),
                    row.weight.unwrap_or(0.0),
                    row.calories_per_100g.unwrap_or(0.0),
                    row.is_drink,
                )
            })
            .collect();
        if ingredients.len() < 2 {
            self.status = "Select at least 2 ingredients with names".into();
            cx.notify();
            return;
        }
        let view = cx.entity();
        crate::text_result::prompt_text(
            cx,
            self.dark,
            "Merge into Recipe",
            "Recipe name",
            move |cx, text| {
                let name = text.trim().to_string();
                if name.is_empty() {
                    return;
                }
                let _ = view.update(cx, |this, cx| {
                    if let Some(db) = this.db.as_ref() {
                        match db.save_recipe(&name, false, &ingredients) {
                            Ok(_) => this.status = format!("Saved recipe {name}"),
                            Err(err) => this.status = format!("Recipe failed: {err:#}"),
                        }
                    }
                    this.show_recipes = true;
                    this.reload_all(cx);
                });
            },
        );
    }

    fn export_log_excel(&mut self, cx: &mut Context<Self>) {
        let headers = vec![
            "Id".into(),
            "Date".into(),
            "Name".into(),
            "Weight".into(),
            "kcal/100g".into(),
            "kcal".into(),
            "Drink".into(),
            "English".into(),
        ];
        let rows: Vec<Vec<String>> = self
            .log
            .iter()
            .map(|row| {
                vec![
                    row.id.to_string(),
                    row.date.clone(),
                    row.name.clone(),
                    row.weight
                        .map(|value| format!("{value:.1}"))
                        .unwrap_or_default(),
                    row.calories_per_100g
                        .map(|value| format!("{value:.1}"))
                        .unwrap_or_default(),
                    format!("{:.1}", row.kcal()),
                    if row.is_drink { "yes" } else { "no" }.into(),
                    row.name_en.clone().unwrap_or_default(),
                ]
            })
            .collect();
        let start = self.project_root.join("temp");
        let suggested = crate::table_export::suggested_name("food-log", true);
        let view = cx.entity();
        crate::table_export::save_with_dialog(
            cx,
            start,
            suggested,
            headers,
            rows,
            "Food log".into(),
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

    fn confirm_delete_selected(&mut self, cx: &mut Context<Self>) {
        let ids = self.selected_log_ids();
        if ids.is_empty() {
            self.status = "Select a food log row".into();
            cx.notify();
            return;
        }
        let view = cx.entity();
        crate::dev::dialogs::open_yes_no(
            cx,
            self.dark,
            "Delete",
            &format!("Delete {} food log row(s)?", ids.len()),
            move |cx, result| {
                if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                    return;
                }
                let _ = view.update(cx, |this, cx| {
                    if let Some(db) = this.db.as_ref() {
                        for id in &ids {
                            let _ = db.delete_log(*id);
                        }
                    }
                    this.selected_log = None;
                    this.selected_logs.clear();
                    this.reload_all(cx);
                });
            },
        );
    }

    fn prompt_rename_recipe(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_recipe else {
            return;
        };
        let current = self
            .recipes
            .iter()
            .find(|row| row.0 == id)
            .map(|row| row.1.clone())
            .unwrap_or_default();
        let view = cx.entity();
        crate::text_result::prompt_text(
            cx,
            self.dark,
            "Rename recipe",
            &current,
            move |cx, text| {
                let name = text.trim().to_string();
                if name.is_empty() {
                    return;
                }
                let _ = view.update(cx, |this, cx| {
                    if let Some(db) = this.db.as_ref() {
                        let _ = db.rename_recipe(id, &name);
                    }
                    this.reload_all(cx);
                });
            },
        );
    }

    fn confirm_delete_recipe(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_recipe else {
            return;
        };
        let name = self
            .recipes
            .iter()
            .find(|row| row.0 == id)
            .map(|row| row.1.clone())
            .unwrap_or_default();
        let view = cx.entity();
        crate::dev::dialogs::open_yes_no(
            cx,
            self.dark,
            "Delete recipe",
            &format!("Delete recipe {name}?"),
            move |cx, result| {
                if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                    return;
                }
                let _ = view.update(cx, |this, cx| {
                    if let Some(db) = this.db.as_ref() {
                        let _ = db.delete_recipe(id);
                    }
                    this.selected_recipe = None;
                    this.reload_all(cx);
                });
            },
        );
    }

    fn prompt_add_recipe_ingredient(&mut self, cx: &mut Context<Self>) {
        let Some(recipe_id) = self.selected_recipe else {
            self.status = "Select a recipe first".into();
            cx.notify();
            return;
        };
        self.prompt_recipe_ingredient(recipe_id, None, cx);
    }

    fn prompt_recipe_ingredient(
        &mut self,
        recipe_id: i64,
        index: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        let current = index.and_then(|index| {
            self.db
                .as_ref()
                .and_then(|db| db.recipe_ingredients(recipe_id).ok())
                .and_then(|rows| rows.get(index).cloned())
        });
        let fields = vec![
            (
                "Name",
                current
                    .as_ref()
                    .map(|row| row.name.clone())
                    .unwrap_or_default(),
            ),
            (
                "Weight",
                current
                    .as_ref()
                    .map(|row| format!("{}", row.weight))
                    .unwrap_or_else(|| "100".into()),
            ),
            (
                "kcal / 100 g",
                current
                    .as_ref()
                    .and_then(|row| row.calories_per_100g)
                    .map(|value| format!("{value}"))
                    .unwrap_or_default(),
            ),
            (
                "Drink (yes/no)",
                if current.as_ref().is_some_and(|row| row.is_drink) {
                    "yes"
                } else {
                    "no"
                }
                .into(),
            ),
        ];
        let view = cx.entity();
        crate::finance::catalog::prompt_fields(
            cx,
            self.dark,
            if index.is_some() {
                "Edit ingredient"
            } else {
                "Add ingredient"
            },
            fields,
            move |cx, values| {
                let name = values.first().cloned().unwrap_or_default();
                let name = FoodView::capitalize_name(&name);
                if name.is_empty() {
                    return;
                }
                let weight = values
                    .get(1)
                    .and_then(|value| value.trim().replace(',', ".").parse::<f64>().ok())
                    .unwrap_or(0.0);
                if weight <= 0.0 {
                    return;
                }
                let kcal = values.get(2).and_then(|value| {
                    value
                        .trim()
                        .replace(',', ".")
                        .parse::<f64>()
                        .ok()
                        .filter(|n| *n > 0.0)
                });
                let drink = values.get(3).is_some_and(|value| {
                    matches!(
                        value.trim().to_ascii_lowercase().as_str(),
                        "yes" | "true" | "1"
                    )
                });
                let _ = view.update(cx, |this, cx| {
                    if let Some(db) = this.db.as_ref() {
                        let mut rows = db.recipe_ingredients(recipe_id).unwrap_or_default();
                        let ingredient = RecipeIngredient {
                            name,
                            name_en: current.as_ref().and_then(|row| row.name_en.clone()),
                            weight,
                            calories_per_100g: kcal,
                            is_drink: drink,
                        };
                        if let Some(index) = index {
                            if let Some(slot) = rows.get_mut(index) {
                                *slot = ingredient;
                            }
                        } else {
                            rows.push(ingredient);
                        }
                        let _ = db.replace_recipe_ingredients(recipe_id, &rows);
                    }
                    this.reload_all(cx);
                });
            },
        );
    }

    fn remove_recipe_ingredient(&mut self, recipe_id: i64, index: usize, cx: &mut Context<Self>) {
        let name = self
            .db
            .as_ref()
            .and_then(|db| db.recipe_ingredients(recipe_id).ok())
            .and_then(|rows| rows.get(index).map(|row| row.name.clone()))
            .unwrap_or_default();
        if name.is_empty() {
            return;
        }
        let view = cx.entity();
        crate::dev::dialogs::open_yes_no(
            cx,
            self.dark,
            "Remove ingredient",
            &format!("Remove {name}?"),
            move |cx, result| {
                if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                    return;
                }
                let _ = view.update(cx, |this, cx| {
                    if let Some(db) = this.db.as_ref() {
                        let mut rows = db.recipe_ingredients(recipe_id).unwrap_or_default();
                        if index < rows.len() {
                            rows.remove(index);
                            let _ = db.replace_recipe_ingredients(recipe_id, &rows);
                        }
                    }
                    this.reload_all(cx);
                });
            },
        );
    }

    fn prompt_edit_catalog_item(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_item else {
            self.status = "Select a catalog item".into();
            cx.notify();
            return;
        };
        let Some(item) = self.items.iter().find(|item| item.id == id).cloned() else {
            return;
        };
        let view = cx.entity();
        let fields = vec![
            ("Name", item.name.clone()),
            ("English name", item.name_en.clone().unwrap_or_default()),
            (
                "Drink (yes/no)",
                if item.is_drink { "yes" } else { "no" }.into(),
            ),
            (
                "kcal / 100 g",
                item.calories_per_100g
                    .map(|value| format!("{value}"))
                    .unwrap_or_default(),
            ),
            (
                "Portion weight",
                item.default_portion_weight
                    .map(|value| format!("{value}"))
                    .unwrap_or_default(),
            ),
            (
                "Portion calories",
                item.default_portion_calories
                    .map(|value| format!("{value}"))
                    .unwrap_or_default(),
            ),
        ];
        crate::finance::catalog::prompt_fields(
            cx,
            self.dark,
            "Edit food item",
            fields,
            move |cx, values| {
                let name = values.first().cloned().unwrap_or_default();
                let name = FoodView::capitalize_name(&name);
                if name.is_empty() {
                    return;
                }
                let name_en = values.get(1).cloned().unwrap_or_default();
                let drink = values.get(2).is_some_and(|value| {
                    matches!(
                        value.trim().to_ascii_lowercase().as_str(),
                        "yes" | "true" | "1"
                    )
                });
                let parse = |index: usize| {
                    values.get(index).and_then(|value| {
                        value
                            .trim()
                            .replace(',', ".")
                            .parse::<f64>()
                            .ok()
                            .filter(|n| *n > 0.0)
                    })
                };
                let _ = view.update(cx, |this, cx| {
                    if let Some(db) = this.db.as_ref() {
                        let _ = db.update_item(
                            id,
                            &name,
                            (!name_en.trim().is_empty()).then_some(name_en.trim()),
                            drink,
                            parse(3),
                            parse(4),
                            parse(5),
                        );
                    }
                    this.reload_all(cx);
                });
            },
        );
    }

    fn confirm_delete_catalog_item(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_item else {
            return;
        };
        let name = self
            .items
            .iter()
            .find(|item| item.id == id)
            .map(|item| item.name.clone())
            .unwrap_or_default();
        let view = cx.entity();
        crate::dev::dialogs::open_yes_no(
            cx,
            self.dark,
            "Delete food item",
            &format!("Delete {name}?"),
            move |cx, result| {
                if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                    return;
                }
                let _ = view.update(cx, |this, cx| {
                    if let Some(db) = this.db.as_ref() {
                        let _ = db.delete_item(id);
                    }
                    this.selected_item = None;
                    this.reload_all(cx);
                });
            },
        );
    }

    fn render_app_menus(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let dark = self.dark;
        let root = self.project_root.clone();
        let db_path = self.caption_db_path();
        let show_all = self.show_all;
        let presentation = self.presentation_mode;
        crate::app_menu::menu_bar(
            crate::app_menu::menu_button("food-menu-file", "File", {
                let root = root.clone();
                move |menu, _, _| {
                    crate::app_menu::file_menu(
                        menu,
                        Vec::new(),
                        db_path.clone(),
                        "food",
                        "Food tracker settings",
                        root.clone(),
                        dark,
                        |cx| {
                            hsk_win::hide_gpui_window(WINDOW_TITLE);
                            crate::ai_screenshot_fab::hide_app(
                                cx,
                                crate::ai_screenshot_fab::FabApp::Food,
                            );
                        },
                    )
                }
            }),
            crate::app_menu::menu_button("food-menu-commands", "Commands", {
                let view = view.clone();
                move |menu, _, _| {
                    let show_label = if show_all {
                        format!("Show Last {LOG_PAGE}")
                    } else {
                        "Show All Records".to_string()
                    };
                    menu.item(crate::app_menu::view_item(
                        "Refresh",
                        LucideIcon::RefreshCw,
                        view.clone(),
                        |this, _, cx| this.reload_all(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Add Food Item",
                        LucideIcon::Plus,
                        view.clone(),
                        |this, _, cx| this.add_food_item_from_menu(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Show Food Items",
                        LucideIcon::ClipboardList,
                        view.clone(),
                        |this, _, cx| this.show_food_items_catalog(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Show Recipes",
                        LucideIcon::CookingPot,
                        view.clone(),
                        |this, _, cx| {
                            this.page = Page::Food;
                            this.show_recipes = true;
                            if this.selected_recipe.is_none() {
                                this.selected_recipe = this.recipes.first().map(|row| row.0);
                            }
                            cx.notify();
                        },
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Translate with AI",
                        LucideIcon::Sparkles,
                        view.clone(),
                        |this, _, cx| this.translate_food_names(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Add As Text",
                        LucideIcon::NotebookPen,
                        view.clone(),
                        |this, _, cx| this.add_as_text(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        show_label,
                        LucideIcon::ChartColumn,
                        view.clone(),
                        |this, _, cx| {
                            this.show_all = !this.show_all;
                            this.reload_log(cx);
                            cx.notify();
                        },
                    ))
                    .item(crate::app_menu::view_item(
                        "Check",
                        LucideIcon::Search,
                        view.clone(),
                        |this, _, cx| this.toggle_check(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Save catalog item",
                        LucideIcon::Save,
                        view.clone(),
                        |this, _, cx| this.save_selected_item(cx),
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Recalculate calorie thresholds",
                        LucideIcon::Flame,
                        view.clone(),
                        |this, _, cx| this.setup_calorie_thresholds(cx),
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Export food log CSV",
                        LucideIcon::FileSpreadsheet,
                        view.clone(),
                        |this, _, cx| this.export_log_csv(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Export selected as JSON",
                        LucideIcon::Upload,
                        view.clone(),
                        |this, _, cx| this.export_log_json(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Import food log JSON",
                        LucideIcon::Download,
                        view.clone(),
                        |this, _, cx| this.import_log_json(cx),
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Export stats table to Excel",
                        LucideIcon::FileSpreadsheet,
                        view.clone(),
                        |this, _, cx| this.export_stats_table(cx),
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Open photos",
                        LucideIcon::Image,
                        view.clone(),
                        |this, _, cx| this.open_photos(cx),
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
            crate::app_menu::menu_button("food-menu-help", "Help", {
                let root = root.clone();
                move |menu, _, _| {
                    crate::app_menu::help_menu(
                        menu,
                        "Food tracker",
                        "Track food intake, calories, macros, and drinks.",
                        crate::app_menu::tracker_shortcuts(&[
                            ("Items", "↑ ↓", "Move among food items"),
                            ("Items", "Enter", "Fill the form from the selected item"),
                        ]),
                        root.clone(),
                        dark,
                    )
                }
            }),
        )
    }
}

impl Render for FoodView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl FoodView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        crate::caption_chrome::sync_cached_theme(&mut self.dark, cx);
        if !self.presentation_mode && crate::take_presentation_launch(cx, "OnFood") {
            let view = cx.entity();
            window.defer(cx, move |_, cx| {
                let _ = view.update(cx, |this, cx| this.set_presentation_mode(true, cx));
            });
        }
        crate::ai_screenshot_fab::set_food_page(cx, self.page == Page::Food);
        let p = self.palette();
        let kind = self.current_filter_kind(cx);
        if self.page == Page::Food && kind != self.filter_kind {
            self.apply_log_filter(cx);
        }
        let period = self.stats_period_index(cx);
        if self.page == Page::Charts && period != self.stats_period_kind {
            self.reload_stats(cx);
        }
        self.stats_label_kind = self.stats_label_index(cx);

        let page = match self.page {
            Page::Food => self.render_food_page(window, &p, cx).into_any_element(),
            Page::Charts => self.render_stats_page(window, &p, cx).into_any_element(),
        };

        v_flex()
            .size_full()
            .bg(crate::caption_chrome::window_fill(self.dark, p.window_bg))
            .child(self.render_titlebar(window, cx))
            .child(div().flex_1().min_h_0().child(page))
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
                                    .id("food-date-popup")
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
            .when(self.portion_open, |el| {
                el.child(
                    div()
                        .id("food-portion-overlay")
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(hexa(0x00_00_00, 0.28))
                        .child(
                            v_flex()
                                .w(px(320.))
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
                                        .child("From portion"),
                                )
                                .child(
                                    NumberInput::new(&self.portion_weight)
                                        .bg(crate::field_chrome::field_fill(cx)),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(p.text_secondary)
                                        .child("Weight, g"),
                                )
                                .child(
                                    NumberInput::new(&self.portion_kcal)
                                        .bg(crate::field_chrome::field_fill(cx)),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(p.text_secondary)
                                        .child("Portion calories"),
                                )
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .justify_end()
                                        .child(
                                            Button::new("food-portion-cancel")
                                                .icon(LucideIcon::X)
                                                .label("Cancel")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.portion_open = false;
                                                    cx.notify();
                                                })),
                                        )
                                        .child(
                                            Button::new("food-portion-ok")
                                                .primary()
                                                .icon(LucideIcon::CircleCheck)
                                                .label("OK")
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.apply_portion(window, cx);
                                                })),
                                        ),
                                ),
                        ),
                )
            })
            .when(self.show_recipes, |el| {
                let mut list = v_flex().w_full().gap_1();
                for (id, name, kcal) in &self.recipes {
                    let selected = self.selected_recipe == Some(*id);
                    let recipe_id = *id;
                    list = list.child(
                        div()
                            .id(("food-recipe", recipe_id as usize))
                            .w_full()
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .cursor_pointer()
                            .when(selected, |row| {
                                row.bg(p.selection).border_1().border_color(p.accent)
                            })
                            .text_sm()
                            .text_color(p.text)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.selected_recipe = Some(recipe_id);
                                cx.notify();
                            }))
                            .child(format!(
                                "{name}  {}",
                                kcal.map(|value| format!("{value:.0} kcal/100g"))
                                    .unwrap_or_default()
                            )),
                    );
                }
                let mut ingredients = v_flex().w_full().gap_1();
                if let Some(recipe_id) = self.selected_recipe {
                    if let Some(db) = self.db.as_ref() {
                        for (index, ingredient) in db
                            .recipe_ingredients(recipe_id)
                            .unwrap_or_default()
                            .into_iter()
                            .enumerate()
                        {
                            ingredients = ingredients.child(
                                h_flex()
                                    .w_full()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_xs()
                                            .text_color(p.text_secondary)
                                            .child(format!(
                                                "{}  {:.0} g  {}",
                                                ingredient.name,
                                                ingredient.weight,
                                                ingredient
                                                    .calories_per_100g
                                                    .map(|value| format!("{value:.0} kcal/100g"))
                                                    .unwrap_or_else(|| "—".into())
                                            )),
                                    )
                                    .child(
                                        Button::new(("food-recipe-ing-edit", index))
                                            .icon(LucideIcon::Pencil)
                                            .tooltip("Edit ingredient")
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.prompt_recipe_ingredient(
                                                    recipe_id,
                                                    Some(index),
                                                    cx,
                                                );
                                            })),
                                    )
                                    .child(
                                        Button::new(("food-recipe-ing-del", index))
                                            .icon(LucideIcon::Trash)
                                            .tooltip("Remove ingredient")
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.remove_recipe_ingredient(recipe_id, index, cx);
                                            })),
                                    ),
                            );
                        }
                    }
                }
                el.child(
                    div()
                        .id("food-recipes-overlay")
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(hexa(0x00_00_00, 0.28))
                        .child(
                            v_flex()
                                .w(px(560.))
                                .h(px(560.))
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
                                        .child("Recipes"),
                                )
                                .child(crate::scroll_pane::vertical(
                                    "food-recipes-scroll",
                                    &self.recipes_scroll,
                                    list,
                                ))
                                .child(ingredients)
                                .child(
                                    h_flex()
                                        .justify_end()
                                        .gap_2()
                                        .child(
                                            Button::new("food-recipes-add-ing")
                                                .icon(LucideIcon::Plus)
                                                .label("Add ingredient")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.prompt_add_recipe_ingredient(cx);
                                                })),
                                        )
                                        .child(
                                            Button::new("food-recipes-rename")
                                                .icon(LucideIcon::Pencil)
                                                .label("Rename")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.prompt_rename_recipe(cx);
                                                })),
                                        )
                                        .child(
                                            Button::new("food-recipes-delete")
                                                .icon(LucideIcon::Trash)
                                                .label("Delete")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.confirm_delete_recipe(cx);
                                                })),
                                        )
                                        .child(
                                            Button::new("food-recipes-close")
                                                .icon(LucideIcon::X)
                                                .label("Close")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.show_recipes = false;
                                                    cx.notify();
                                                })),
                                        ),
                                ),
                        ),
                )
            })
            .when(self.show_items_catalog, |el| {
                let mut list = v_flex().w_full();
                list = list.child(crate::scroll_pane::rows(
                    &self.recipes_scroll,
                    window,
                    35.,
                    self.items.len(),
                    |index| {
                        let item = &self.items[index];
                        let selected = self.selected_item == Some(item.id);
                        let item_id = item.id;
                        let kcal = item
                            .calories_per_100g
                            .map(|value| format!("{value:.0} kcal/100g"))
                            .unwrap_or_else(|| "—".into());

                        div()
                            .id(("food-catalog-item", item_id as usize))
                            .w_full()
                            .px_2()
                            .h(px(31.))
                            .flex()
                            .items_center()
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .rounded_md()
                            .cursor_pointer()
                            .when(selected, |row| {
                                row.bg(p.selection).border_1().border_color(p.accent)
                            })
                            .text_sm()
                            .text_color(p.text)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.selected_item = Some(item_id);
                                cx.notify();
                            }))
                            .child(format!("{}  ·  {kcal}", item.name))
                    },
                ));
                el.child(
                    div()
                        .id("food-items-overlay")
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(hexa(0x00_00_00, 0.28))
                        .child(
                            v_flex()
                                .w(px(480.))
                                .h(px(520.))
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
                                        .child("Food items"),
                                )
                                .child(crate::scroll_pane::vertical(
                                    "food-items-catalog-scroll",
                                    &self.recipes_scroll,
                                    list,
                                ))
                                .child(
                                    h_flex()
                                        .justify_end()
                                        .gap_2()
                                        .child(
                                            Button::new("food-items-add")
                                                .icon(LucideIcon::Plus)
                                                .label("Add")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.add_food_item_from_menu(cx);
                                                })),
                                        )
                                        .child(
                                            Button::new("food-items-edit")
                                                .icon(LucideIcon::Pencil)
                                                .label("Edit")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.prompt_edit_catalog_item(cx);
                                                })),
                                        )
                                        .child(
                                            Button::new("food-items-delete")
                                                .icon(LucideIcon::Trash)
                                                .label("Delete")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.confirm_delete_catalog_item(cx);
                                                })),
                                        )
                                        .child(
                                            Button::new("food-items-close")
                                                .icon(LucideIcon::X)
                                                .label("Close")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.show_items_catalog = false;
                                                    cx.notify();
                                                })),
                                        ),
                                ),
                        ),
                )
            })
    }
}

pub fn open_food_window(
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
        let view = cx.new(|cx| FoodView::new(caption_icon, project_root, dark, window, cx));
        crate::ai_screenshot_fab::attach_food(view.clone(), cx);
        view
    });
    cx.spawn(async move |_| {
        let (handle, _view) = open.await.map_err(|err| anyhow::anyhow!("{err:#}"))?;
        // Match Python: Food is a normal app window, not always-on-top.
        let _ = hsk_win::clear_gpui_window_topmost(WINDOW_TITLE);
        Ok(handle)
    })
}

#[cfg(test)]
mod tests {
    use super::{
        calories_from_kcal_lookup, cumulative_by_day, estimate_calorie_bands,
        parse_portion_weight_response, round_kcal,
    };
    use crate::food::db::DayCalories;

    #[test]
    fn male_moderate_bands_round_to_fifty() {
        let bands = estimate_calorie_bands("male", 30, 180.0, 80.0, "moderate", false).unwrap();
        assert_eq!(bands, (2350.0, 2750.0, 3300.0));
        assert_eq!(round_kcal(2147.0), 2150);
    }

    #[test]
    fn cumulative_extends_to_requested_day() {
        let points = vec![
            DayCalories {
                date: "2026-12-02".into(),
                calories: 100.0,
            },
            DayCalories {
                date: "2026-12-01".into(),
                calories: 50.0,
            },
        ];
        let series = cumulative_by_day(&points, 4);
        assert_eq!(series, vec![(1, 50.0), (2, 150.0), (4, 150.0)]);
    }

    #[test]
    fn kcal_lookup_converts_portion_mode() {
        let kcal = calories_from_kcal_lookup("250\tportion\tno\t200").unwrap();
        assert!((kcal - 125.0).abs() < f64::EPSILON);
    }

    #[test]
    fn portion_weight_parser_reads_tsv() {
        assert_eq!(
            parse_portion_weight_response("yes\t250"),
            Some((true, 250.0))
        );
    }
}
