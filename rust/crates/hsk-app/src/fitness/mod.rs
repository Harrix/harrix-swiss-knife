//! GPUI Fitness tracker — Python `apps/fitness` parity, using gallery Fluent components.

mod catalog;
mod chart_model;
mod charts;
mod chrome;
mod db;
mod dumbbell_weights;
mod dumbbells;
mod exercise_dialog;
mod forms;
mod goals;
mod history;
mod images;
mod lightbox;
mod media;
mod picker;
mod plan;
mod sets;
mod statistics;
mod stopwatch;
mod weight;
mod workouts;

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use db::{resolve_fitness_db_path, resolve_initial_count, Exercise, FitnessDb, ProcessRow};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{SelectEvent, SelectState};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{IndexPath, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use images::{fitness_img_dir, ThumbCache};

use crate::finance::{hexa, px_f32, Palette, TextSelect, MONTHS_FULL};
use crate::identity_menu::{div, h_flex, v_flex, IdentityDiv};
use crate::soft_calendar::{CivilDate, SoftCalendarModel};

pub const WINDOW_TITLE: &str = "Fitness tracker";
const STEPS_ID: i64 = 39;
/// Empty first item of the type list: no type.
const NO_TYPE: &str = "";
const ALL_EXERCISES: &str = "All exercises";
const ALL_TYPES: &str = "All types";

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
    const ALL: [Self; 6] = [
        Self::Sets,
        Self::Workouts,
        Self::Charts,
        Self::Exercises,
        Self::Weight,
        Self::Statistics,
    ];

    fn index(self) -> usize {
        self as usize
    }

    fn from_index(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or(Self::Sets)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum DateTarget {
    Entry,
    FilterFrom,
    FilterTo,
    ChartFrom,
    ChartTo,
    WeightDate,
    WeightFrom,
    WeightTo,
}

/// Panes with a splitter: the key in the config, the default sizes, and the least width.
const PANES: [(&str, [f32; 2], f32); 5] = [
    ("fitness_workouts_splitter_sizes_v1", [300., 1268.], 220.),
    ("fitness_charts_splitter_sizes_v1", [320., 1248.], 280.),
    ("fitness_exercises_splitter_sizes_v2", [640., 640.], 280.),
    ("fitness_weight_splitter_sizes_v1", [320., 1248.], 280.),
    ("fitness_statistics_splitter_sizes_v1", [320., 1248.], 280.),
];
const SETS_SPLITTER: &str = "fitness_sets_splitter_sizes_v1";

/// Row of a table and the column that is being edited.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CellTarget {
    Set(i64, history::SetCol),
    WorkoutValue(i64),
}

struct FitnessView {
    caption_icon: PathBuf,
    project_root: PathBuf,
    dark: bool,
    presentation_mode: bool,
    page: Page,
    db: Option<FitnessDb>,
    status: String,
    /// The lists of the selects changed; they are filled again on the next frame.
    selects_stale: bool,

    // Pictures
    img_dir: PathBuf,
    thumbs: RefCell<ThumbCache>,
    animations: RefCell<ThumbCache>,
    animation_pending: RefCell<HashSet<String>>,

    // Catalog
    catalog: plan::Catalog,
    dumbbells: HashSet<String>,
    exercises_view: catalog::CatalogState,

    // Sets
    sets_names: Vec<String>,
    goal_labels: HashMap<String, String>,
    selected_exercise: Option<String>,
    type_select: TextSelect,
    last_line: String,
    count_input: Entity<InputState>,
    count_minutes: Entity<InputState>,
    count_seconds: Entity<InputState>,
    date_input: Entity<InputState>,
    exercise_filter: Entity<InputState>,
    exercise_list: ListState,
    entry_scroll: ScrollHandle,
    preview_slot: Cell<(f32, f32)>,
    history: history::HistoryState,
    process: Vec<ProcessRow>,
    cell_edit: Option<CellTarget>,
    cell_input: Entity<InputState>,

    workouts: workouts::WorkoutState,
    lightbox: Option<lightbox::Lightbox>,
    lightbox_slot: Cell<(f32, f32)>,
    exercise_picker: Option<picker::ExercisePicker>,
    _picker_filter: Option<Subscription>,

    charts: charts::ChartState,
    weight: weight::WeightState,
    stats: statistics::StatsState,
    /// Point under the pointer: plot, line, and point.
    plot_hover: Option<(usize, usize, usize)>,
    plot_bounds: crate::finance::plot::PlotBounds,

    // Layout
    date_popup: Option<DateTarget>,
    date_bounds: HashMap<DateTarget, Bounds<Pixels>>,
    cal: SoftCalendarModel,
    form_w: f32,
    exercises_w: f32,
    /// Widths of the left panes; without one the pane takes half of the window.
    pane_w: [Option<f32>; PANES.len()],
    viewport_w: f32,
    split_drag: Option<crate::splitter::Drag>,
    _f1_help: Subscription,
    _keys: Subscription,
}

fn text_field(
    value: impl Into<SharedString>,
    hint: &'static str,
    window: &mut Window,
    cx: &mut Context<FitnessView>,
) -> Entity<InputState> {
    let value = value.into();
    cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder(hint)
            .default_value(value)
    })
}

fn text_select(
    items: &[&str],
    index: usize,
    window: &mut Window,
    cx: &mut Context<FitnessView>,
) -> TextSelect {
    let items: Vec<String> = items.iter().map(ToString::to_string).collect();
    cx.new(|cx| {
        let index = Some(IndexPath::new(index));
        SelectState::new(SearchableVec::new(items), index, window, cx)
    })
}

fn selected_text(select: &TextSelect, cx: &App) -> String {
    select
        .read(cx)
        .selected_value()
        .cloned()
        .unwrap_or_default()
}

fn selected_index(select: &TextSelect, cx: &App) -> usize {
    select
        .read(cx)
        .selected_index(cx)
        .map_or(0, |index| index.row)
}

fn select_text(select: &TextSelect, text: &str, window: &mut Window, cx: &mut App) {
    let text = text.to_string();
    select.update(cx, |state, cx| {
        state.set_selected_value(&text, window, cx);
    });
}

/// Replace the items of a select and keep the chosen one when it is still there.
fn fill_select(
    select: &TextSelect,
    items: Vec<String>,
    fallback: usize,
    window: &mut Window,
    cx: &mut App,
) {
    let current = selected_text(select, cx);
    let index = items.iter().position(|item| *item == current);
    let index = IndexPath::new(index.unwrap_or(fallback));
    select.update(cx, |state, cx| {
        state.set_items(SearchableVec::new(items), window, cx);
        state.set_selected_index(Some(index), window, cx);
    });
}

fn input_text(input: &Entity<InputState>, cx: &App) -> String {
    input.read(cx).value().trim().to_string()
}

fn input_date(input: &Entity<InputState>, cx: &App) -> Option<CivilDate> {
    CivilDate::parse(&input_text(input, cx))
}

fn set_input(input: &Entity<InputState>, text: &str, window: &mut Window, cx: &mut App) {
    let text = text.to_string();
    input.update(cx, |state, cx| state.set_value(text, window, cx));
}

/// A number of the config from the `apps` section.
fn app_setting(root: &std::path::Path, key: &str) -> Option<serde_json::Value> {
    crate::config::load_app_config(root)?
        .get("apps")?
        .get(key)
        .cloned()
}

/// Play a sound of the timer and the achievements.
fn play_sound(root: &std::path::Path, name: &str) {
    use windows::core::HSTRING;
    use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_FILENAME, SND_NODEFAULT};

    let muted = std::env::var("HSK_MUTE_SOUNDS")
        .is_ok_and(|flag| matches!(flag.trim().to_lowercase().as_str(), "1" | "true" | "yes"));
    let sound = root
        .join("src/harrix_swiss_knife/assets/sounds")
        .join(format!("fitness_{name}.wav"));
    if muted || !sound.is_file() {
        return;
    }
    let sound = HSTRING::from(sound.as_os_str());
    unsafe {
        let _ = PlaySoundW(&sound, None, SND_FILENAME | SND_ASYNC | SND_NODEFAULT);
    }
}

impl FitnessView {
    fn new(
        caption_icon: PathBuf,
        project_root: PathBuf,
        dark: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mode = if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        Theme::change(mode, Some(window), cx);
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

        let day = CivilDate::today();
        let today = day.format();
        let db_path = resolve_fitness_db_path(&project_root);
        let img_dir = fitness_img_dir(&db_path);
        let (db, status) = match FitnessDb::open(db_path, &project_root) {
            Ok(db) => {
                let status = format!("Opened {}", db.path.display());
                (Some(db), status)
            }
            Err(err) => (None, format!("Database: {err:#}")),
        };
        let sets_sizes =
            crate::splitter::load_sizes(&project_root, SETS_SPLITTER, &[320., 340., 908.]);
        let pane_w = PANES.map(|(key, default, _)| {
            let sizes = crate::splitter::load_sizes(&project_root, key, &default);
            let half = sizes[0] == default[0] && default[0] == default[1];
            (!half).then_some(sizes[0])
        });
        let shortcuts = Self::shortcuts();

        let mut view = Self {
            dark,
            presentation_mode: false,
            page: Page::Sets,
            db,
            status,
            selects_stale: false,

            img_dir,
            thumbs: RefCell::default(),
            animations: RefCell::default(),
            animation_pending: RefCell::default(),

            catalog: plan::Catalog::default(),
            dumbbells: HashSet::new(),
            exercises_view: catalog::CatalogState::new(),

            sets_names: Vec::new(),
            goal_labels: HashMap::new(),
            selected_exercise: None,
            type_select: text_select(&[NO_TYPE], 0, window, cx),
            last_line: String::new(),
            count_input: text_field("1", "", window, cx),
            count_minutes: text_field("0", "", window, cx),
            count_seconds: text_field("0", "", window, cx),
            date_input: text_field(today.clone(), "", window, cx),
            exercise_filter: text_field("", "Filter exercises…", window, cx),
            exercise_list: ListState::new(0, ListAlignment::Top, px(480.))
                .with_uniform_item_height(px(sets::EXERCISE_ROW_H)),
            entry_scroll: ScrollHandle::new(),
            preview_slot: Cell::default(),
            history: history::HistoryState::new(&project_root, window, cx),
            process: Vec::new(),
            cell_edit: None,
            cell_input: text_field("", "", window, cx),

            workouts: workouts::WorkoutState::new(),
            lightbox: None,
            lightbox_slot: Cell::default(),
            exercise_picker: None,
            _picker_filter: None,

            charts: charts::ChartState::new(window, cx),
            weight: weight::WeightState::new(window, cx),
            stats: statistics::StatsState::new(window, cx),
            plot_hover: None,
            plot_bounds: Default::default(),

            date_popup: None,
            date_bounds: HashMap::new(),
            cal: SoftCalendarModel::today(),
            form_w: sets_sizes[0],
            exercises_w: sets_sizes[1],
            pane_w,
            viewport_w: px_f32(window.viewport_size().width),
            split_drag: None,
            _f1_help: crate::app_menu::bind_f1_shortcuts(
                cx,
                window,
                "Fitness tracker",
                shortcuts,
                |this: &Self| this.dark,
            ),
            _keys: {
                let handle = window.window_handle();
                cx.observe_keystrokes(move |this, event, window, cx| {
                    if window.window_handle() == handle {
                        this.on_key(&event.keystroke, window, cx);
                    }
                })
            },
            caption_icon,
            project_root,
        };
        view.watch_sets(window, cx);
        view.watch_charts(window, cx);
        view.watch_weight(window, cx);
        view.watch_statistics(window, cx);
        view.reload_all(window, cx);
        if let Some(name) = view.sets_names.first().cloned() {
            view.apply_exercise(&name, window, cx);
        }
        cx.defer_in(window, |this, _, cx| this.check_missing_pictures(cx));
        view
    }

    fn shortcuts() -> String {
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
            ("Exercises", "↑ ↓", "Move among catalog rows"),
            ("Exercises", "Enter", "Edit the selected catalog row"),
        ])
    }

    fn on_key(&mut self, keystroke: &Keystroke, window: &mut Window, cx: &mut Context<Self>) {
        let mods = &keystroke.modifiers;
        let ctrl = mods.control && !mods.alt && !mods.shift;
        let key = keystroke.key.as_str();
        let typing = self.typing(window, cx);
        if self.exercise_picker.is_some() {
            match key {
                "escape" => self.close_exercise_picker(cx),
                "enter" => self.accept_exercise_picker(window, cx),
                _ => return,
            }
            window.refresh();
            return;
        }
        if self.lightbox.is_some() {
            self.lightbox_key(key, typing, window, cx);
            return;
        }
        match key {
            "escape" if self.date_popup.is_some() => {
                self.date_popup = None;
                cx.notify();
            }
            "escape" if self.cell_edit.is_some() => {
                self.cell_edit = None;
                cx.notify();
            }
            "c" if ctrl && !typing => self.copy_selection(cx),
            "delete" if !typing && !mods.modified() && self.page == Page::Workouts => {
                self.remove_selected_items(cx);
            }
            "up" | "down" | "enter"
                if !mods.modified()
                    && self.page == Page::Exercises
                    && (!typing
                        || crate::keyboard_nav::input_focused(
                            &self.exercise_filter,
                            window,
                            cx,
                        )) =>
            {
                match key {
                    "up" => self.move_catalog_selection(-1, cx),
                    "down" => self.move_catalog_selection(1, cx),
                    "enter" => self.open_catalog_selection(cx),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// Rows of the table on this page for the clipboard.
    fn copy_selection(&mut self, cx: &mut Context<Self>) {
        let text = match self.page {
            Page::Sets => self.selected_sets_text(),
            Page::Workouts => self.selected_items_text(),
            Page::Weight => self.selected_weight_text(),
            Page::Statistics => self.stats_text(),
            Page::Exercises => self.selected_catalog_text(),
            Page::Charts => String::new(),
        };
        if !text.is_empty() {
            crate::toast::copy_text(cx, text);
        }
    }

    /// Call `change` when the user picks something in `select`.
    fn on_select(
        select: &TextSelect,
        window: &mut Window,
        cx: &mut Context<Self>,
        change: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        cx.subscribe_in(
            select,
            window,
            move |this, _, _: &SelectEvent<SearchableVec<String>>, window, cx| {
                change(this, window, cx);
            },
        )
        .detach();
    }

    fn on_input(
        input: &Entity<InputState>,
        cx: &mut Context<Self>,
        change: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) {
        cx.subscribe(input, move |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                change(this, cx);
            }
        })
        .detach();
    }

    fn palette(&self) -> Palette {
        Palette::from_dark(self.dark)
    }

    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        crate::caption_chrome::toggle_cached_theme(&mut self.dark, cx);
        cx.notify();
    }

    fn exercise(&self, name: &str) -> Option<&Exercise> {
        self.catalog.exercises.iter().find(|row| row.name == name)
    }

    fn unit_of(&self, name: &str) -> &str {
        self.exercise(name)
            .map_or("", |row| plan::unit_or_times(&row.unit))
    }

    fn type_names(&self, name: &str) -> Vec<String> {
        let id = self.exercise(name).map_or(-1, |row| row.id);
        self.catalog
            .types_of(id)
            .map(|row| row.name.clone())
            .collect()
    }

    /// Name with the marks of favorites and dumbbell exercises.
    fn marked_name(&self, name: &str, with_star: bool) -> String {
        let mut text = String::new();
        if with_star && self.exercise(name).is_some_and(|row| row.is_favorite) {
            text.push_str("⭐ ");
        }
        if self.dumbbells.contains(name) {
            text.push_str("🏋️ ");
        }
        text.push_str(name);
        text
    }

    /// Dialog with an error of the database.
    fn database_error(&self, text: &str, err: &anyhow::Error, cx: &mut App) {
        let text = format!("{text}: {err:#}");
        crate::dialog_parts::open_message(cx, self.dark, "Database Error", &text);
    }

    fn message(&self, title: &str, text: &str, cx: &mut App) {
        crate::dialog_parts::open_message(cx, self.dark, title, text);
    }

    // Reading

    fn reload_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reload_catalog(cx);
        self.refresh_selects(window, cx);
        self.reload_process(cx);
        self.reload_workouts(cx);
        self.reload_weight(window, cx);
        self.reload_chart(cx);
        self.reload_statistics(cx);
        cx.notify();
    }

    /// Exercises and types. The selects are filled on the next frame.
    fn reload_catalog(&mut self, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        match db.exercises() {
            Ok(rows) => self.catalog.exercises = rows,
            Err(err) => self.status = format!("Exercises: {err:#}"),
        }
        self.catalog.types = db.all_types().unwrap_or_default();
        self.dumbbells = db.dumbbell_names().unwrap_or_default();
        self.refresh_exercise_order();
        self.sync_catalog_rows();
        self.selects_stale = true;
        cx.notify();
    }

    fn refresh_exercise_order(&mut self) {
        let window = crate::config::load_app_config(&self.project_root)
            .map_or(500, |config| crate::config::load_more_count(&config));
        if let Some(db) = self.db.as_ref() {
            self.sets_names = db.exercises_by_frequency(window).unwrap_or_default();
            self.charts.names = db.exercises_by_last_execution().unwrap_or_default();
        }
        // Steps are entered for the next free day, so another exercise goes first.
        let is_steps = |name: &String| self.exercise(name).is_some_and(|row| row.id == STEPS_ID);
        if self.sets_names.len() > 1 && self.sets_names.first().is_some_and(is_steps) {
            self.sets_names.swap(0, 1);
        }
        let known = |name: &String| self.catalog.exercises.iter().any(|row| row.name == *name);
        self.selected_exercise = self.selected_exercise.take().filter(known);
        self.charts.exercise = self
            .charts
            .exercise
            .take()
            .filter(known)
            .or_else(|| self.charts.names.first().cloned());
        self.refresh_goal_labels();
    }

    fn refresh_selects(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.selects_stale = false;
        let mut names: Vec<String> = self
            .catalog
            .exercises
            .iter()
            .map(|row| row.name.clone())
            .collect();
        names.sort_by_key(|name| name.to_lowercase());
        let with_first = |first: &str| {
            let mut items = vec![first.to_string()];
            items.extend(names.iter().cloned());
            items
        };
        let exercises = with_first(ALL_EXERCISES);
        fill_select(&self.history.filter_exercise, exercises, 0, window, cx);
        fill_select(&self.stats.exercise, with_first(""), 0, window, cx);
        self.fill_filter_types(window, cx);
        let types = self.type_items(self.selected_exercise.as_deref());
        fill_select(&self.type_select, types, 0, window, cx);
    }

    /// Everything that depends on sets, after they changed.
    fn after_sets_change(&mut self, cx: &mut Context<Self>) {
        self.refresh_exercise_order();
        self.refresh_last_line();
        self.reload_process(cx);
        self.reload_chart(cx);
        self.reload_statistics(cx);
        cx.notify();
    }

    fn set_page(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        self.page = page;
        window.blur(cx);
        self.date_popup = None;
        self.plot_hover = None;
        self.commit_cell_edit(cx);
        match page {
            Page::Charts => self.reload_chart(cx),
            Page::Weight => self.open_weight_page(window, cx),
            Page::Statistics => self.open_statistics(window, cx),
            _ => {}
        }
        cx.notify();
    }

    fn typing(&self, window: &Window, cx: &App) -> bool {
        let mut inputs = vec![
            &self.count_input,
            &self.count_minutes,
            &self.count_seconds,
            &self.date_input,
            &self.exercise_filter,
            &self.cell_input,
            &self.history.search,
            &self.history.from,
            &self.history.to,
            &self.charts.from,
            &self.charts.to,
            &self.charts.count,
            &self.weight.value,
            &self.weight.date,
            &self.weight.from,
            &self.weight.to,
            &self.weight.count,
            &self.stats.count,
        ];
        if let Some(lightbox) = &self.lightbox {
            inputs.extend(lightbox.inputs());
        }
        inputs
            .into_iter()
            .any(|input| input.read(cx).focus_handle(cx).is_focused(window))
    }

    // Splitters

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
        let rest = viewport - 16. - crate::splitter::HANDLE_PX * 2. - 400.;
        match (drag.key as usize, drag.handle) {
            (0, 0) => {
                self.form_w = crate::splitter::clamp_size(next, 280., rest - self.exercises_w);
            }
            (0, _) => {
                self.exercises_w = crate::splitter::clamp_size(next, 260., rest - self.form_w);
            }
            (pane, _) => self.pane_w[pane - 1] = Some(next),
        }
        cx.notify();
    }

    fn end_split(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(drag) = self.split_drag.take() else {
            return;
        };
        let viewport = px_f32(window.viewport_size().width);
        if drag.key == 0 {
            let table = (viewport - 32. - self.form_w - self.exercises_w).max(400.);
            crate::splitter::save_sizes(
                &self.project_root,
                SETS_SPLITTER,
                &[self.form_w, self.exercises_w, table],
            );
        } else {
            let pane = drag.key as usize - 1;
            let width = self.pane_width(pane);
            crate::splitter::save_sizes(
                &self.project_root,
                PANES[pane].0,
                &[width, (viewport - width - 24.).max(280.)],
            );
        }
        cx.notify();
    }

    /// Width of a left pane that leaves room for the right one in the current window.
    fn pane_width(&self, pane: usize) -> f32 {
        let least = PANES[pane].2;
        let width = self.pane_w[pane].unwrap_or(self.viewport_w / 2.);
        crate::splitter::clamp_size(width, least, self.viewport_w - 100. - least)
    }

    /// Row of panes that can be resized with splitter handles.
    fn pane_frame(&self, id: &'static str, cx: &mut Context<Self>) -> Stateful<IdentityDiv> {
        h_flex()
            .id(id)
            .size_full()
            .p_2()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.end_split(window, cx)),
            )
    }

    fn split_handle(
        &self,
        id: &'static str,
        key: u8,
        handle: usize,
        width: f32,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        crate::splitter::handle(
            id,
            p.accent,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                let x = crate::splitter::down_x(event);
                crate::splitter::begin(&mut this.split_drag, key, handle, width, x);
                cx.notify();
            }),
        )
        .into_any_element()
    }

    /// Left pane of a saved width, a splitter handle, and the rest.
    fn panes(
        &self,
        id: &'static str,
        page: Page,
        left: impl IntoElement,
        right: impl IntoElement,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let key = page.index() as u8;
        let width = self.pane_width(page.index() - 1);
        let handle = self.split_handle(id, key, 0, width, p, cx);
        self.pane_frame(id, cx)
            .child(div().w(px(width)).flex_shrink_0().h_full().child(left))
            .child(handle)
            .child(div().flex_1().min_w_0().h_full().child(right))
    }

    fn group(title: &'static str, p: &Palette, body: impl IntoElement) -> impl IntoElement {
        v_flex()
            .w_full()
            .flex_shrink_0()
            .gap_2()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(title),
            )
            .child(body)
    }

    // Dates

    fn date_state(&self, target: DateTarget) -> &Entity<InputState> {
        match target {
            DateTarget::Entry => &self.date_input,
            DateTarget::FilterFrom => &self.history.from,
            DateTarget::FilterTo => &self.history.to,
            DateTarget::ChartFrom => &self.charts.from,
            DateTarget::ChartTo => &self.charts.to,
            DateTarget::WeightDate => &self.weight.date,
            DateTarget::WeightFrom => &self.weight.from,
            DateTarget::WeightTo => &self.weight.to,
        }
    }

    fn toggle_date_popup(&mut self, target: DateTarget, cx: &mut Context<Self>) {
        if self.date_popup == Some(target) {
            self.date_popup = None;
        } else {
            let date = input_date(self.date_state(target), cx);
            self.cal = SoftCalendarModel::from_date(date.unwrap_or_else(CivilDate::today));
            self.date_popup = Some(target);
        }
        cx.notify();
    }

    fn apply_calendar_date(
        &mut self,
        date: CivilDate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(target) = self.date_popup.take() else {
            return;
        };
        let input = self.date_state(target).clone();
        set_input(&input, &date.format(), window, cx);
        match target {
            DateTarget::Entry | DateTarget::WeightDate => {}
            DateTarget::FilterFrom | DateTarget::FilterTo => self.apply_filter(cx),
            DateTarget::ChartFrom | DateTarget::ChartTo => self.reload_chart(cx),
            DateTarget::WeightFrom | DateTarget::WeightTo => self.reload_weight_chart(cx),
        }
        cx.notify();
    }

    // Rendering

    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        crate::caption_chrome::sync_cached_theme(&mut self.dark, cx);
        if !self.presentation_mode && crate::take_presentation_launch(cx, "OnFitness") {
            cx.defer_in(window, |this, window, cx| {
                this.set_presentation_mode(true, window, cx);
            });
        }
        if self.selects_stale {
            cx.defer_in(window, |this, window, cx| {
                if this.selects_stale {
                    this.refresh_selects(window, cx);
                }
            });
        }
        let p = self.palette();
        let page = match self.page {
            Page::Sets => self.render_sets(window, &p, cx).into_any_element(),
            Page::Workouts => self.render_workouts(&p, cx).into_any_element(),
            Page::Charts => self.render_charts(window, &p, cx).into_any_element(),
            Page::Exercises => self.render_exercises(&p, cx).into_any_element(),
            Page::Weight => self.render_weight(window, &p, cx).into_any_element(),
            Page::Statistics => self.render_statistics(&p, cx).into_any_element(),
        };
        let popup = self
            .date_popup
            .and_then(|target| self.date_bounds.get(&target).copied());
        let lightbox = self
            .lightbox
            .is_some()
            .then(|| self.render_lightbox(window, &p, cx).into_any_element());
        let picker = self.render_exercise_picker(window, &p, cx);
        v_flex()
            .size_full()
            .relative()
            .bg(crate::caption_chrome::window_fill(self.dark, p.window_bg))
            .child(self.render_titlebar(window, cx))
            .child(div().flex_1().min_h_0().child(page))
            .child(self.render_status_bar(&p))
            .children(lightbox)
            .children(picker)
            .when_some(popup, |el, bounds| {
                el.child(self.render_date_popup(bounds, &p, cx))
            })
    }

    fn render_status_bar(&self, p: &Palette) -> impl IntoElement {
        h_flex()
            .w_full()
            .flex_shrink_0()
            .px_3()
            .py_1()
            .gap_4()
            .text_xs()
            .text_color(p.text_secondary)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(self.status.clone()),
            )
            .when(self.page == Page::Sets, |el| el.child(self.sets_status()))
    }
}

impl crate::finance::plot::PlotHost for FitnessView {
    fn plot_hover(&mut self) -> &mut Option<(usize, usize, usize)> {
        &mut self.plot_hover
    }

    fn plot_bounds(&self) -> &crate::finance::plot::PlotBounds {
        &self.plot_bounds
    }
}

impl Render for FitnessView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.viewport_w = px_f32(window.viewport_size().width);
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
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
