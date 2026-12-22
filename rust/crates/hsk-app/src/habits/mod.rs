//! GPUI Habit tracker — Python `apps/habits` parity.

mod comments;
mod db;
mod ops;
mod ticktick_sync;

use std::collections::HashMap;
use std::path::PathBuf;

use comments::HabitCommentsStore;
use db::{
    last_seven_days, month_bounds, resolve_habits_db_path, Habit, HabitStats, HabitsDb, ProcessRow,
};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::component::popover::Popover;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::TitleBar;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use ops::{
    load_ticktick_stats, load_ticktick_stats_at, sync_sport_habit, write_habits_backup,
    TickTickStats,
};

use crate::identity_menu::{div, h_flex, v_flex};
use crate::soft_calendar::{days_in_month, CivilDate, WEEKDAYS};

const TITLEBAR_CONTROLS_W: f32 = 138.;
pub const WINDOW_TITLE: &str = "Habit tracker";
/// Python `POPULAR_EMOJI_PRESETS` — order matters for habit defaults.
const HABIT_EMOJI_PRESETS: &[&str] = &[
    "✅", "🏃", "🚶", "🚴", "🏋️", "🧘", "💧", "🥗", "🍎", "☕", "📚", "✍️", "🧠", "💤", "🌅", "🌙",
    "🧹", "🧺", "💊", "🦷", "🧴", "🎧", "🎸", "🎨", "📷", "💻", "📧", "📞", "💰", "🛒", "🌱", "🌳",
    "🐶", "🐱", "❤️", "🔥", "⭐", "🎯", "📌", "🗓️", "⏰", "📝", "📖", "🧩", "🎮", "⚽", "🎾", "🏊",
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
    content_bg: Hsla,
    tile_bg: Hsla,
    border: Hsla,
    text: Hsla,
    text_secondary: Hsla,
    accent: Hsla,
    selection: Hsla,
    hover: Hsla,
    done: Hsla,
    missed: Hsla,
}

impl Palette {
    fn from_dark(dark: bool) -> Self {
        if dark {
            Self {
                window_bg: hexa(0x20_20_20, 0.30),
                titlebar_bg: hexa(0x2A_2A_2A, 0.0),
                content_bg: hexa(0x1A_1A_1A, 0.45),
                tile_bg: hexa(0x2A_2A_2A, 0.72),
                border: hexa(0xFF_FF_FF, 0.08),
                text: hexa(0xFF_FF_FF, 0.94),
                text_secondary: hexa(0xFF_FF_FF, 0.70),
                accent: hexa(0x8F_BB_E0, 1.0),
                selection: hexa(0x3A_78_BC, 0.28),
                hover: hexa(0xFF_FF_FF, 0.06),
                done: hexa(0x4C_AF_50, 0.85),
                missed: hexa(0xCC_58_4C, 0.55),
            }
        } else {
            Self {
                window_bg: hexa(0xF3_F3_F3, 0.30),
                titlebar_bg: hexa(0xEB_EB_EB, 0.0),
                content_bg: hexa(0xFF_FF_FF, 0.50),
                tile_bg: hexa(0xFF_FF_FF, 0.78),
                border: hexa(0x00_00_00, 0.07),
                text: hexa(0x1A_1A_1A, 0.94),
                text_secondary: hexa(0x5C_63_70, 1.0),
                accent: hexa(0x3A_78_BC, 1.0),
                selection: hexa(0xEA_F1_F8, 1.0),
                hover: hexa(0xF3_F7_FB, 1.0),
                done: hexa(0x4C_AF_50, 0.80),
                missed: hexa(0xCC_58_4C, 0.35),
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

struct HabitsView {
    caption_icon: PathBuf,
    project_root: PathBuf,
    dark: bool,
    presentation_mode: bool,
    presentation_db: Option<PathBuf>,
    page: Page,
    db: Option<HabitsDb>,
    comments: HabitCommentsStore,
    habits: Vec<Habit>,
    archived: Vec<Habit>,
    show_archived: bool,
    selected: Option<i64>,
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
    status: String,
    name_input: Entity<InputState>,
    emoji_input: Entity<InputState>,
    emoji_picker_open: bool,
    detail_menu_open: bool,
    all_comments: Option<Vec<(String, String)>>,
    dashboard_scroll: ScrollHandle,
    table_scroll: ScrollHandle,
    process_scroll: ScrollHandle,
    heat_scroll: ScrollHandle,
    ticktick_scroll: ScrollHandle,
    dashboard_w: f32,
    habits_w: f32,
    charts_w: f32,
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
            comments: HabitCommentsStore::from_config(&config),
            habits: Vec::new(),
            archived: Vec::new(),
            show_archived: false,
            selected: None,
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
            status: String::new(),
            name_input: cx.new(|cx| InputState::new(window, cx).placeholder("Habit name")),
            emoji_input: cx.new(|cx| InputState::new(window, cx).placeholder("Emoji")),
            emoji_picker_open: false,
            detail_menu_open: false,
            all_comments: None,
            dashboard_scroll: ScrollHandle::new(),
            table_scroll: ScrollHandle::new(),
            process_scroll: ScrollHandle::new(),
            heat_scroll: ScrollHandle::new(),
            ticktick_scroll: ScrollHandle::new(),
            dashboard_w: crate::splitter::load_sizes(
                &project_root,
                "habits_dashboard_splitter_sizes_v1",
                &[720., 480.],
            )[0],
            habits_w: 350.,
            charts_w: crate::splitter::load_sizes(
                &project_root,
                "habits_charts_splitter_sizes_v2",
                &[280., 1348.],
            )[0],
            split_drag: None,
            _f1_help: crate::app_menu::bind_f1_shortcuts(
                cx,
                window,
                "Habits tracker",
                crate::app_menu::tracker_shortcuts(&[]),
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
                })
            },
        };
        cx.subscribe_in(&view.name_input, window, |this, _, event, _, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.add_habit(cx);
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
            0 => self.dashboard_w = crate::splitter::clamp_size(next, 280., viewport - 280.),
            1 => self.habits_w = crate::splitter::clamp_size(next, 240., viewport - 280.),
            2 => self.charts_w = crate::splitter::clamp_size(next, 200., viewport - 280.),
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
                    self.dashboard_w,
                    (viewport - self.dashboard_w - 16.).max(240.),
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

    fn reload(&mut self, cx: &mut Context<Self>) {
        let path = self
            .presentation_db
            .clone()
            .unwrap_or_else(|| resolve_habits_db_path(&self.project_root));
        match HabitsDb::open(&path) {
            Ok(db) => {
                let synced = if self.presentation_mode {
                    0
                } else {
                    sync_sport_habit(&db, &self.project_root)
                };
                self.db = Some(db);
                self.status = if synced > 0 {
                    format!("Sport habit synced · {synced} day(s) · {}", path.display())
                } else {
                    path.display().to_string()
                };
            }
            Err(err) => {
                self.db = None;
                self.status = format!("❌ {err}");
            }
        }
        self.refresh_data();
        cx.notify();
    }

    fn refresh_data(&mut self) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        self.habits = db.habits(false).unwrap_or_default();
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
            self.year_values = db
                .values_between(
                    id,
                    &format!("{}-01-01", self.chart_year),
                    &format!("{}-12-31", self.chart_year),
                )
                .unwrap_or_default();
            self.month_comments =
                self.comments
                    .comments_in_month(id, self.view_year, self.view_month);
        } else {
            self.month_values.clear();
            self.year_values.clear();
            self.month_comments.clear();
        }
        self.process_rows = db.process_rows(400).unwrap_or_default();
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

    fn toggle_day(&mut self, habit_id: i64, date: CivilDate, cx: &mut Context<Self>) {
        if date.format() > CivilDate::today().format() {
            return;
        }
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let is_bool = self
            .habits
            .iter()
            .chain(self.archived.iter())
            .find(|item| item.id == habit_id)
            .map(|item| item.is_bool)
            .unwrap_or(true);
        if is_bool {
            let _ = db.toggle_checkin(habit_id, &date.format());
            self.refresh_data();
            cx.notify();
            return;
        }
        let current = db.value_on(habit_id, &date.format()).ok().flatten();
        let initial = current.map(|value| value.to_string()).unwrap_or_default();
        let view = cx.entity();
        let dark = self.dark;
        let date_str = date.format();
        crate::text_result::prompt_text(cx, dark, "Habit value", &initial, move |cx, text| {
            let _ = view.update(cx, |this, cx| {
                let Some(db) = this.db.as_ref() else {
                    return;
                };
                let trimmed = text.trim();
                if trimmed.is_empty() {
                    let _ = db.set_checkin(habit_id, &date_str, None);
                } else if let Ok(value) = trimmed.parse::<i64>() {
                    let _ = db.set_checkin(habit_id, &date_str, Some(value));
                }
                this.refresh_data();
                cx.notify();
            });
        });
    }

    fn any_form_input_focused(&self, window: &Window, cx: &App) -> bool {
        [&self.name_input, &self.emoji_input]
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
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.status = "Copied selected habit".into();
        cx.notify();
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
            match db.add_habit(&name, true, &emoji) {
                Ok(id) => {
                    self.selected = Some(id);
                    self.status = format!("Added {name}");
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
            let _ = db.update_habit(habit.id, &name, habit.is_bool, habit.is_archived, &emoji);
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
        let path = self.project_root.join("config").join("config.json");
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
        let content_w = (px_f32(window.viewport_size().width) - TITLEBAR_CONTROLS_W).max(200.);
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
                        cx.listener(|this, _, _, cx| this.toggle_theme(cx)),
                    )),
            )
    }

    fn render_dashboard(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let today = CivilDate::today();
        let week = last_seven_days(today);
        let habit_count = self.habits.len().max(1);
        let dashboard_w = self.dashboard_w;
        let accent = p.accent;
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
                            .id("hab-week-row")
                            .gap_2()
                            .items_center()
                            .tooltip(crate::tooltip::hover(
                                "Shared progress for the last seven days (ending today): completed habits ÷ all habits.",
                            ))
                            .child(div().text_sm().child("Habit"))
                            .child(div().flex_1())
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
                                div()
                                    .id(SharedString::from(format!("hab-week-head-{}", day.format())))
                                    .w(px(36.))
                                    .text_xs()
                                    .text_color(p.text_secondary)
                                    .tooltip(crate::tooltip::hover(format!(
                                        "{}: {done} of {habit_count} habits done",
                                        WEEKDAYS[weekday_mon0(*day) as usize]
                                    )))
                                    .child(format!(
                                        "{}\n{done}/{habit_count}",
                                        WEEKDAYS[weekday_mon0(*day) as usize]
                                    ))
                            })),
                    )
                    .child(crate::scroll_pane::vertical(
                        "hab-list",
                        &self.dashboard_scroll,
                        v_flex().w_full().gap_1().children(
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
                        this.dashboard_w,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(
                v_flex()
                    .flex_1()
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
        h_flex()
            .id(SharedString::from(format!("hab-row-{id}")))
            .gap_1()
            .items_center()
            .px_2()
            .py_1()
            .rounded_md()
            .when(selected, |el| {
                el.bg(p.selection).border_1().border_color(p.accent)
            })
            .when(!selected, |el| el.hover(|style| style.bg(p.hover)))
            .cursor_pointer()
            .tooltip(crate::tooltip::hover(habit.name.clone()))
            .on_click(cx.listener(move |this, _, _, cx| this.select_habit(id, cx)))
            .child(div().w(px(28.)).child(habit.emoji.clone()))
            .child(
                v_flex()
                    .flex_1()
                    .child(div().text_sm().child(habit.name.clone()))
                    .child(div().text_xs().text_color(p.text_secondary).child(format!(
                        "streak {} · {}",
                        stats.streak, stats.total_checkins
                    ))),
            )
            .children(week.iter().copied().map(|day| {
                let value = self
                    .week_values
                    .get(&habit.id)
                    .and_then(|map| map.get(&day.format()))
                    .copied();
                let fill = match value {
                    Some(v) if v > 0 => p.done,
                    Some(_) => p.missed,
                    None => p.tile_bg,
                };
                let label = match value {
                    Some(v) if v > 1 || (!habit.is_bool && v != 0) => v.to_string(),
                    Some(v) if v > 0 => "✓".into(),
                    Some(_) => "·".into(),
                    None => String::new(),
                };
                div()
                    .id(SharedString::from(format!(
                        "hab-week-{id}-{}",
                        day.format()
                    )))
                    .w(px(36.))
                    .h(px(28.))
                    .rounded_md()
                    .bg(fill)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.toggle_day(id, day, cx);
                        }),
                    )
                    .child(label)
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
        let (from, _) = month_bounds(self.view_year, self.view_month);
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
        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(div().text_2xl().child(habit.emoji.clone()))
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
                            .content(move |_, _, _| {
                                habit_detail_menu(view.clone(), show_assign_sport)
                            })
                    }),
            )
            .child(h_flex().gap_2().children([
                stat_card("Monthly", &month_done.to_string(), p),
                stat_card("Total", &stats.total_checkins.to_string(), p),
                stat_card("Rate", &format!("{rate}%"), p),
                stat_card("Streak", &stats.streak.to_string(), p),
            ]))
            .child(
                h_flex()
                    .gap_2()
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
                            .text_sm()
                            .tooltip(crate::tooltip::hover(
                                "Double-click for the current month. Right-click to choose a year or fill empty days.",
                            ))
                            .child(format!(
                                "{} {}",
                                MONTHS_FULL[(self.view_month as usize).saturating_sub(1)],
                                self.view_year
                            )),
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
                            .text_xs()
                            .text_color(p.text_secondary)
                            .child(format!("Habit Log on {from}")),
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
                v_flex()
                    .id("hab-comments")
                    .max_h(px(160.))
                    .overflow_y_scroll()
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
                    }))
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
                    .bg(p.content_bg)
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
                    .child(
                        div()
                            .id("hab-all-cmt-list")
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .overflow_y_scroll()
                            .p_2()
                            .child(v_flex().w_full().gap_1().children(rows)),
                    ),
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
        v_flex()
            .gap_1()
            .child(h_flex().gap_1().children(WEEKDAYS.iter().map(|name| {
                div()
                    .w(px(36.))
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child(*name)
            })))
            .children(cells.chunks(7).enumerate().map(|(row, chunk)| {
                h_flex()
                    .gap_1()
                    .children(chunk.iter().enumerate().map(|(col, day)| match day {
                        None => div().w(px(36.)).h(px(32.)).into_any_element(),
                        Some(day) => {
                            let date = CivilDate::new(self.view_year, self.view_month, *day);
                            let value = self.month_values.get(&date.format()).copied();
                            let fill = match value {
                                Some(v) if v > 0 => p.done,
                                Some(_) => p.missed,
                                None => p.tile_bg,
                            };
                            let has_comment = self
                                .month_comments
                                .iter()
                                .any(|item| item.date == date.format());
                            div()
                                .id(SharedString::from(format!("hab-cal-{row}-{col}")))
                                .w(px(36.))
                                .h(px(32.))
                                .rounded_md()
                                .bg(fill)
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_xs()
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                                    if event.modifiers().shift {
                                        this.edit_comment(date.format(), cx);
                                    } else {
                                        this.toggle_day(habit_id, date, cx);
                                    }
                                }))
                                .child(if has_comment {
                                    format!("{day}·")
                                } else {
                                    day.to_string()
                                })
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
        let _ = window;
        v_flex()
            .size_full()
            .p_3()
            .gap_2()
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(div().w(px(220.)).child(crate::field_chrome::wrap(
                        &self.name_input,
                        window,
                        cx,
                        Input::new(&self.name_input),
                    )))
                    .child(div().w(px(80.)).child(crate::field_chrome::wrap(
                        &self.emoji_input,
                        window,
                        cx,
                        Input::new(&self.emoji_input),
                    )))
                    .child({
                        let view = cx.entity();
                        let hover = p.hover;
                        Popover::new("hab-emoji-picker")
                            .open(self.emoji_picker_open)
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                this.emoji_picker_open = *open;
                                cx.notify();
                            }))
                            .trigger(
                                Button::new("hab-choose-emoji")
                                    .icon(LucideIcon::Sticker)
                                    .label("Choose…")
                                    .tooltip("Choose emoji"),
                            )
                            .content(move |_, _, _| habit_emoji_grid(view.clone(), hover))
                    })
                    .child(
                        Button::new("hab-add")
                            .primary()
                            .icon(LucideIcon::Plus)
                            .label("Add habit")
                            .on_click(cx.listener(|this, _, _, cx| this.add_habit(cx))),
                    )
                    .child(
                        Button::new("hab-save")
                            .ghost()
                            .icon(LucideIcon::Save)
                            .label("Save selected")
                            .on_click(cx.listener(|this, _, _, cx| this.save_selected(cx))),
                    )
                    .child(
                        Button::new("hab-archive")
                            .ghost()
                            .icon(LucideIcon::Archive)
                            .label("Archive")
                            .on_click(
                                cx.listener(|this, _, _, cx| this.archive_selected(true, cx)),
                            ),
                    )
                    .child(
                        Button::new("hab-unarchive")
                            .ghost()
                            .icon(LucideIcon::ArchiveRestore)
                            .label("Unarchive")
                            .on_click(
                                cx.listener(|this, _, _, cx| this.archive_selected(false, cx)),
                            ),
                    )
                    .child(
                        Button::new("hab-delete")
                            .ghost()
                            .icon(LucideIcon::Trash)
                            .label("Delete")
                            .on_click(cx.listener(|this, _, _, cx| this.delete_selected(cx))),
                    )
                    .child(
                        Button::new("hab-show-arch")
                            .ghost()
                            .icon(LucideIcon::List)
                            .label(if self.show_archived {
                                "Hide archived"
                            } else {
                                "Show archived"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.show_archived = !this.show_archived;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                h_flex()
                    .id("hab-process-panes")
                    .flex_1()
                    .min_h_0()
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
                        div()
                            .flex()
                            .flex_col()
                            .w(px(self.habits_w))
                            .flex_shrink_0()
                            .h_full()
                            .min_h_0()
                            .child(crate::scroll_pane::vertical(
                                "hab-table",
                                &self.table_scroll,
                                v_flex().w_full().gap_1().children(
                                    self.habits
                                        .iter()
                                        .chain(self.archived.iter().filter(|_| self.show_archived))
                                        .map(|habit| {
                                            let id = habit.id;
                                            let selected = self.selected == Some(id);
                                            h_flex()
                                                .id(SharedString::from(format!("hab-tbl-{id}")))
                                                .px_2()
                                                .py_1()
                                                .rounded_md()
                                                .when(selected, |el| el.bg(p.selection))
                                                .cursor_pointer()
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        this.select_habit(id, cx);
                                                        if let Some(habit) = this.selected_habit() {
                                                            this.name_input.update(
                                                                cx,
                                                                |input, cx| {
                                                                    input.set_value(
                                                                        habit.name.clone(),
                                                                        window,
                                                                        cx,
                                                                    );
                                                                },
                                                            );
                                                            this.emoji_input.update(
                                                                cx,
                                                                |input, cx| {
                                                                    input.set_value(
                                                                        habit.emoji.clone(),
                                                                        window,
                                                                        cx,
                                                                    );
                                                                },
                                                            );
                                                        }
                                                    },
                                                ))
                                                .child(div().w(px(28.)).child(habit.emoji.clone()))
                                                .child(div().flex_1().child(habit.name.clone()))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(p.text_secondary)
                                                        .child(if habit.is_bool {
                                                            "bool"
                                                        } else {
                                                            "count"
                                                        }),
                                                )
                                        }),
                                ),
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
                        div().flex().flex_col().flex_1().h_full().min_h_0().child(
                            crate::scroll_pane::vertical(
                                "hab-process",
                                &self.process_scroll,
                                v_flex()
                                    .w_full()
                                    .gap_1()
                                    .children(self.process_rows.iter().map(|row| {
                                        let id = row.id;
                                        h_flex()
                                            .id(SharedString::from(format!("hab-proc-{id}")))
                                            .px_2()
                                            .py_1()
                                            .gap_2()
                                            .child(
                                                div().w(px(96.)).text_sm().child(row.date.clone()),
                                            )
                                            .child(div().flex_1().child(row.habit_name.clone()))
                                            .child(div().child(row.value.to_string()))
                                            .child(
                                                Button::new(("hab-del-proc", id as usize))
                                                    .ghost()
                                                    .icon(LucideIcon::X)
                                                    .on_click(cx.listener(
                                                        move |this, _, _, cx| {
                                                            if let Some(db) = this.db.as_ref() {
                                                                let _ = db.delete_process(id);
                                                            }
                                                            this.refresh_data();
                                                            cx.notify();
                                                        },
                                                    )),
                                            )
                                    })),
                            ),
                        ),
                    ),
            )
    }

    fn render_charts(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let charts_w = self.charts_w;
        let accent = p.accent;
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
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                Button::new("hab-prev-year")
                                    .ghost()
                                    .icon(LucideIcon::ChevronLeft)
                                    .tooltip("Previous year")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.chart_year -= 1;
                                        this.refresh_data();
                                        cx.notify();
                                    })),
                            )
                            .child(div().child(self.chart_year.to_string()))
                            .child(
                                Button::new("hab-next-year")
                                    .ghost()
                                    .icon(LucideIcon::ChevronRight)
                                    .tooltip("Next year")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.chart_year += 1;
                                        this.refresh_data();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div().text_sm().text_color(p.text_secondary).child(
                                    self.selected_habit()
                                        .map(|habit| habit.name.clone())
                                        .unwrap_or_else(|| "Select a habit".into()),
                                ),
                            ),
                    ),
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
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(crate::scroll_pane::vertical(
                        "hab-heat",
                        &self.heat_scroll,
                        v_flex().w_full().gap_2().children((1..=12).map(|month| {
                            let days = days_in_month(self.chart_year, month);
                            h_flex()
                                .gap_1()
                                .items_center()
                                .child(
                                    div()
                                        .w(px(36.))
                                        .text_xs()
                                        .text_color(p.text_secondary)
                                        .child(MONTHS_FULL[(month as usize) - 1][..3].to_string()),
                                )
                                .children((1..=days).map(|day| {
                                    let date = CivilDate::new(self.chart_year, month, day).format();
                                    let value = self.year_values.get(&date).copied().unwrap_or(0);
                                    let fill = if value > 0 { p.done } else { p.tile_bg };
                                    div().w(px(10.)).h(px(10.)).rounded_sm().bg(fill)
                                }))
                        })),
                    )),
            )
    }

    fn render_ticktick(&self, p: &Palette) -> impl IntoElement {
        if !self.ticktick.error.is_empty() {
            return v_flex()
                .p_3()
                .child(div().text_sm().child(self.ticktick.error.clone()))
                .into_any_element();
        }
        v_flex()
            .size_full()
            .p_3()
            .gap_2()
            .child(h_flex().gap_2().children([
                stat_card("Completed", &self.ticktick.total.to_string(), p),
                stat_card("Today", &self.ticktick.today.to_string(), p),
                stat_card("Last 30 days", &self.ticktick.last_30.to_string(), p),
            ]))
            .child(crate::scroll_pane::vertical(
                "hab-tt",
                &self.ticktick_scroll,
                v_flex()
                    .w_full()
                    .gap_1()
                    .children(self.ticktick.by_project.iter().map(|(name, count)| {
                        h_flex()
                            .justify_between()
                            .child(div().text_sm().child(name.clone()))
                            .child(div().text_sm().child(count.to_string()))
                    })),
            ))
            .into_any_element()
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
        let analysis = ticktick_sync::analyze(&self.project_root, &db_path);
        match analysis {
            Ok(plan) if !plan.needs_apply => {
                crate::app_menu::show_text_dialog(
                    cx,
                    self.dark,
                    "Sync with TickTick",
                    &format!("{}\n\nNothing to sync.", plan.summary),
                );
            }
            Ok(plan) => {
                let view = cx.entity();
                let dark = self.dark;
                let root = self.project_root.clone();
                crate::dev::dialogs::open_yes_no(
                    cx,
                    dark,
                    "Sync with TickTick",
                    &format!("{}\n\nApply this sync now?", plan.summary),
                    move |cx, result| {
                        if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                            return;
                        }
                        let applied = ticktick_sync::apply(&root, &db_path);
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
                    },
                );
            }
            Err(err) => {
                crate::app_menu::show_text_dialog(cx, self.dark, "Sync with TickTick", &err)
            }
        }
        cx.notify();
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
                        crate::app_menu::tracker_shortcuts(&[]),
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
            Page::Dashboard => self.render_dashboard(&p, cx).into_any_element(),
            Page::Habits => self.render_habits_page(window, &p, cx).into_any_element(),
            Page::Charts => self.render_charts(&p, cx).into_any_element(),
            Page::TickTick => self.render_ticktick(&p).into_any_element(),
        };
        let show_all_comments = self.all_comments.is_some();
        div()
            .relative()
            .size_full()
            .child(
                v_flex()
                    .size_full()
                    .bg(p.window_bg)
                    .child(self.render_titlebar(window, cx))
                    .child(div().flex_1().min_h_0().bg(p.content_bg).child(page))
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

fn stat_card(label: &str, value: &str, p: &Palette) -> impl IntoElement {
    v_flex()
        .flex_1()
        .p_2()
        .rounded_md()
        .bg(p.tile_bg)
        .border_1()
        .border_color(p.border)
        .child(
            div()
                .text_xs()
                .text_color(p.text_secondary)
                .child(label.to_string()),
        )
        .child(div().text_lg().child(value.to_string()))
}

fn preview(text: &str) -> String {
    let flat = text.replace('\n', " ");
    if flat.chars().count() <= 72 {
        flat
    } else {
        flat.chars().take(72).collect::<String>() + "…"
    }
}

fn habit_detail_menu(view: Entity<HabitsView>, show_assign_sport: bool) -> AnyElement {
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
            .label("Archive habit")
            .on_click(move |_, _, cx| {
                view.update(cx, |this, cx| {
                    this.detail_menu_open = false;
                    this.archive_selected(true, cx);
                });
            })
    });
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
