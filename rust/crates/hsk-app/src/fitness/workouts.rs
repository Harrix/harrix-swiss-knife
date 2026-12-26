//! Workouts tab: the list, the exercises of a workout, and the session.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::Input;
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenu};
use gpui_kit::component::Disableable as _;

use super::db::{WorkoutItem, WorkoutRow};
use super::plan::{estimate_minutes, recent_sets, unused_exercises, with_local, Preferences};
use super::stopwatch::{clock, Stopwatch};
use super::*;
use crate::app_menu::view_item;
use crate::dialog_parts::{open_question, YES_NO};
use crate::field_chrome::field_fill;
use crate::finance::grid::{self, Col};

const COLS: [Col; 7] = [
    grid::fixed("Done", 40.),
    grid::fixed("", 64.),
    grid::share_from("Exercise", 1., 160.),
    grid::fixed("Type", 140.),
    grid::fixed("Value", 90.),
    grid::fixed("Unit", 80.),
    grid::fixed("kcal", 70.),
];
const ROW_H: f32 = 72.;
const ICON: f32 = 64.;

/// A workout that is going on.
struct Session {
    workout: i64,
    started: Instant,
}

pub(super) struct WorkoutState {
    rows: Vec<WorkoutRow>,
    pub items: Vec<WorkoutItem>,
    pub selected: Option<i64>,
    marked: HashSet<i64>,
    anchor: Option<i64>,
    session: Option<Session>,
    /// Timer of the exercise whose lightbox was closed, to go on with it.
    timer: Option<(i64, Stopwatch)>,
    list_scroll: ScrollHandle,
    items_scroll: ScrollHandle,
}

impl WorkoutState {
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
            items: Vec::new(),
            selected: None,
            marked: HashSet::new(),
            anchor: None,
            session: None,
            timer: None,
            list_scroll: ScrollHandle::new(),
            items_scroll: ScrollHandle::new(),
        }
    }

    fn current(&self) -> Option<&WorkoutRow> {
        let id = self.selected?;
        self.rows.iter().find(|row| row.id == id)
    }

    /// Planned length of the chosen workout.
    pub fn minutes(&self) -> i64 {
        self.current().map_or(0, |row| row.duration_min)
    }

    fn next_item(&self) -> Option<&WorkoutItem> {
        self.items.iter().find(|item| !item.is_done)
    }
}

impl FitnessView {
    pub(super) fn in_session(&self) -> bool {
        self.workouts.session.is_some()
    }

    pub(super) fn reload_workouts(&mut self, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let state = &mut self.workouts;
        match db.workouts() {
            Ok(rows) => state.rows = rows,
            Err(err) => self.status = format!("Workouts: {err:#}"),
        }
        if state.current().is_none() {
            state.selected = state.rows.first().map(|row| row.id);
            state.marked.clear();
        }
        let id = state.selected.unwrap_or(-1);
        state.items = db.workout_items(id).unwrap_or_default();
        let known: HashSet<i64> = state.items.iter().map(|item| item.id).collect();
        state.marked.retain(|id| known.contains(id));
        // Python keeps the estimated time of a workout up to date with its exercises.
        let minutes = estimate_minutes(&state.items);
        if let Some(row) = state.rows.iter_mut().find(|row| row.id == id) {
            if !state.items.is_empty() && row.duration_min != minutes {
                row.duration_min = minutes;
                if let Err(err) = db.update_workout_duration(id, minutes) {
                    self.status = format!("Workouts: {err:#}");
                }
            }
        }
        cx.notify();
    }

    fn select_workout(&mut self, id: i64, cx: &mut Context<Self>) {
        if self.in_session() || self.workouts.selected == Some(id) {
            return;
        }
        self.workouts.selected = Some(id);
        self.workouts.marked.clear();
        self.cell_edit = None;
        self.reload_workouts(cx);
    }

    // New workouts

    fn workout_defaults(&self) -> (String, i64) {
        let gender = app_setting(&self.project_root, "fitness_workout_gender")
            .and_then(|value| value.as_str().map(str::to_lowercase))
            .filter(|gender| matches!(gender.as_str(), "male" | "female"));
        let duration = app_setting(&self.project_root, "fitness_workout_duration_min")
            .and_then(|value| value.as_i64())
            .unwrap_or(28);
        (gender.unwrap_or_default(), duration.clamp(10, 240))
    }

    fn create_empty_workout(&mut self, cx: &mut Context<Self>) {
        let view = cx.entity();
        let today = CivilDate::today().format();
        let name = format!("Workout {today}");
        forms::ask_workout_name(cx, self.dark, name, move |cx, name| {
            view.update(cx, |this, cx| {
                let (gender, duration) = this.workout_defaults();
                let gender = if gender.is_empty() { "male" } else { &gender };
                this.save_workout(&name, gender, duration, &[], cx);
            });
        });
    }

    fn generate_workout(&mut self, cx: &mut Context<Self>) {
        let (gender, duration) = self.workout_defaults();
        let view = cx.entity();
        let fixed = gender.clone();
        forms::ask_workout(cx, self.dark, &gender, duration, move |cx, mut answer| {
            if !fixed.is_empty() {
                answer.gender = fixed;
            }
            view.update(cx, |this, cx| this.generate_workout_with(answer, cx));
        });
    }

    fn generate_workout_with(&mut self, answer: Preferences, cx: &mut Context<Self>) {
        let config = crate::config::config_file_path(&self.project_root);
        for (key, value) in [
            (
                "apps.fitness_workout_gender",
                serde_json::json!(answer.gender),
            ),
            (
                "apps.fitness_workout_duration_min",
                serde_json::json!(answer.duration_min),
            ),
        ] {
            let _ = harrix_rslib::dev::config_update_value(key, value, &config, false);
        }
        let count = app_setting(&self.project_root, "fitness_workout_history_count")
            .and_then(|value| value.as_i64())
            .unwrap_or(100);
        let recent = self
            .db
            .as_ref()
            .and_then(|db| db.recent_sets(count).ok())
            .unwrap_or_default();
        let unused = unused_exercises(&self.catalog, &recent);
        let vars = [
            ("GENDER", answer.gender.clone()),
            ("DURATION_MIN", answer.duration_min.to_string()),
            ("WORKOUT_PREFERENCES", answer.text(&unused)),
            ("EXERCISES", self.catalog.for_workout()),
            ("RECENT_SETS", recent_sets(&recent)),
        ];
        let root = self.project_root.clone();
        let job = move || {
            let vars: Vec<(&str, &str)> = vars
                .iter()
                .map(|(key, value)| (*key, value.as_str()))
                .collect();
            let prompt = crate::ai::build_prompt(&root, "fitness_workout_generate", &vars)?;
            crate::ai::ask(&root, &prompt, &[], None)
        };
        let view = cx.entity();
        forms::ask_ai(
            cx,
            "Generating workout…",
            "New workout",
            job,
            move |cx, text| {
                view.update(cx, |this, cx| this.review_workout(&text, answer, cx));
            },
        );
    }

    fn review_workout(&mut self, text: &str, answer: Preferences, cx: &mut Context<Self>) {
        let (title, rows) = plan::parse_rows(text);
        let title = title.unwrap_or_else(|| format!("Workout {}", CivilDate::today().format()));
        let view = cx.entity();
        forms::review_rows(
            cx,
            forms::Review::Workout,
            answer.title(&title),
            rows,
            self.catalog.clone(),
            move |cx, reviewed| {
                view.update(cx, |this, cx| {
                    this.save_workout(
                        &reviewed.title,
                        &answer.gender,
                        answer.duration_min,
                        &reviewed.sets,
                        cx,
                    );
                });
            },
        );
    }

    fn save_workout(
        &mut self,
        name: &str,
        gender: &str,
        duration: i64,
        sets: &[plan::PlannedSet],
        cx: &mut Context<Self>,
    ) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let today = CivilDate::today().format();
        let saved = db.in_transaction(|| {
            let id = db.save_workout(name, gender, duration, &today)?;
            for (order, set) in sets.iter().enumerate() {
                db.add_workout_item(
                    id,
                    &set.exercise,
                    set.type_id,
                    &set.type_name,
                    &set.value,
                    order as i64,
                )?;
            }
            Ok(id)
        });
        match saved {
            Ok(id) => {
                self.workouts.selected = Some(id);
                self.workouts.marked.clear();
                self.status = format!("Workout '{name}' saved");
            }
            Err(err) => self.database_error("Failed to save workout", &err, cx),
        }
        self.reload_workouts(cx);
    }

    fn delete_workout(&mut self, id: Option<i64>, cx: &mut Context<Self>) {
        let row = self.workouts.rows.iter().find(|row| Some(row.id) == id);
        let Some(row) = row else {
            return self.message("Error", "Select a workout to delete", cx);
        };
        let (id, text) = (row.id, format!("Delete '{}'?", row.name));
        let view = cx.entity();
        open_question(
            cx,
            self.dark,
            "Delete workout?",
            &text,
            YES_NO,
            move |cx, yes| {
                if !yes {
                    return;
                }
                view.update(cx, |this, cx| {
                    let deleted = this.db.as_ref().map(|db| db.delete_workout(id));
                    if let Some(Err(err)) = deleted {
                        this.database_error("Failed to delete workout", &err, cx);
                    }
                    this.reload_workouts(cx);
                });
            },
        );
    }

    // Exercises of the workout

    fn pick_workout_exercises(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.workouts.selected.is_none() {
            return self.message("Error", "Select a workout first", cx);
        }
        self.request_exercise_picker(true, window, cx);
    }

    pub(super) fn add_exercise_to_workout(&mut self, name: &str, cx: &mut Context<Self>) {
        let (Some(workout), Some(row)) = (self.workouts.selected, self.exercise(name).cloned())
        else {
            return;
        };
        let type_name = self.default_type(name, None);
        let type_id = self
            .catalog
            .types_of(row.id)
            .find(|item| item.name == type_name)
            .map_or(-1, |item| item.id);
        let value = self.last_value(name).unwrap_or_default();
        let order = self.workouts.items.len() as i64;
        let Some(db) = self.db.as_ref() else {
            return;
        };
        if let Err(err) =
            db.add_workout_item(workout, &row, type_id, &type_name, value.trim(), order)
        {
            self.database_error(&format!("Failed to add {name}"), &err, cx);
        }
        self.reload_workouts(cx);
    }

    fn marked_items(&self) -> Vec<&WorkoutItem> {
        self.workouts
            .items
            .iter()
            .filter(|item| self.workouts.marked.contains(&item.id))
            .collect()
    }

    pub(super) fn remove_selected_items(&mut self, cx: &mut Context<Self>) {
        let items = self.marked_items();
        if items.is_empty() {
            return self.message("Error", "Select a row to remove", cx);
        }
        let ids: Vec<i64> = items.iter().map(|item| item.id).collect();
        let names: Vec<&str> = items
            .iter()
            .map(|item| item.exercise_name.as_str())
            .collect();
        let text = format!("Remove {} from this workout?", names.join(", "));
        let view = cx.entity();
        open_question(
            cx,
            self.dark,
            "Remove exercise?",
            &text,
            YES_NO,
            move |cx, yes| {
                if !yes {
                    return;
                }
                view.update(cx, |this, cx| {
                    let removed = this.db.as_ref().map(|db| {
                        db.in_transaction(|| {
                            ids.iter().try_for_each(|id| db.delete_workout_item(*id))
                        })
                    });
                    if let Some(Err(err)) = removed {
                        this.database_error("Failed to remove exercise", &err, cx);
                    }
                    this.reload_workouts(cx);
                });
            },
        );
    }

    pub(super) fn selected_items_text(&self) -> String {
        self.marked_items()
            .into_iter()
            .map(|item| {
                let kcal = format!("{:.1}", item.kcal());
                [
                    &item.exercise_name,
                    &item.type_name,
                    &item.target_value,
                    &item.unit,
                    &kcal,
                ]
                .map(String::as_str)
                .join("\t")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub(super) fn save_item_value(&mut self, id: i64, draft: &str, cx: &mut Context<Self>) {
        let Some(value) = plan::clean_value(draft) else {
            return self.message("Validation Error", "Enter a number", cx);
        };
        let saved = self
            .db
            .as_ref()
            .map(|db| db.update_workout_item_value(id, &value));
        if let Some(Err(err)) = saved {
            self.database_error("Failed to save value", &err, cx);
        }
        self.reload_workouts(cx);
    }

    /// Done logs the planned value as a set for today; clearing it removes that set.
    fn set_item_done(&mut self, id: i64, done: bool, window: &mut Window, cx: &mut Context<Self>) {
        let item = self.workouts.items.iter().find(|item| item.id == id);
        let Some(item) = item.filter(|item| item.is_done != done).cloned() else {
            return;
        };
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let saved = if done {
            let Some(row) = self.exercise(&item.exercise_name) else {
                let text = format!("Exercise '{}' not found in database", item.exercise_name);
                return self.message("Error", &text, cx);
            };
            let row = row.clone();
            let today = CivilDate::today().format();
            db.in_transaction(|| {
                let kind = db.type_id(row.id, &item.type_name)?;
                let set = db.add_process_id(row.id, kind, &item.target_value, &today)?;
                db.mark_workout_item(id, Some(set), true)
            })
        } else {
            db.in_transaction(|| {
                if let Some(set) = item.process_id {
                    db.delete_process(set)?;
                }
                db.mark_workout_item(id, None, false)
            })
        };
        if let Err(err) = saved {
            self.database_error("Failed to change workout item", &err, cx);
        }
        self.after_sets_change(cx);
        self.reload_workouts(cx);
        if done {
            self.session_progress(window, cx);
        }
    }

    // Session

    fn start_session(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(workout) = self.workouts.selected else {
            return self.message("Error", "Select a workout first", cx);
        };
        let Some(first) = self.workouts.next_item().map(|item| item.id) else {
            return self.message("Workout", "All exercises are already done", cx);
        };
        self.workouts.timer = None;
        self.workouts.session = Some(Session {
            workout,
            started: Instant::now(),
        });
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let active = this.update(cx, |this, cx| {
                if this.lightbox.is_none() {
                    if let Some((_, timer)) = this.workouts.timer.as_mut() {
                        timer.advance(1000);
                    }
                }
                cx.notify();
                let session = this.workouts.session.as_ref();
                session.is_some_and(|session| session.workout == workout)
            });
            if !active.unwrap_or(false) {
                break;
            }
        })
        .detach();
        self.open_item_lightbox(first, window, cx);
    }

    fn continue_session(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.workouts.next_item().map(|item| item.id) {
            Some(id) => self.open_item_lightbox(id, window, cx),
            None => self.stop_session(true, cx),
        }
    }

    fn stop_session(&mut self, completed: bool, cx: &mut Context<Self>) {
        let Some(session) = self.workouts.session.take() else {
            return;
        };
        self.workouts.timer = None;
        if completed {
            play_sound(&self.project_root, "congratulations");
            let time = clock(session.started.elapsed().as_secs() as u32);
            let text = format!("All exercises finished in {time}.");
            self.message("Workout complete", &text, cx);
        }
        cx.notify();
    }

    /// Open the next exercise of the session, or finish it.
    pub(super) fn session_progress(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.in_session() {
            self.workouts.timer = None;
            self.continue_session(window, cx);
        }
    }

    pub(super) fn keep_timer(&mut self, item: i64, timer: Stopwatch) {
        let open = self
            .workouts
            .items
            .iter()
            .any(|row| row.id == item && !row.is_done);
        let started = timer.phase != stopwatch::Phase::Idle;
        self.workouts.timer = (open && started && self.in_session()).then_some((item, timer));
    }

    pub(super) fn take_timer(&mut self, item: i64) -> Option<Stopwatch> {
        let (id, timer) = self.workouts.timer.take()?;
        (id == item).then_some(timer)
    }

    // Rendering

    pub(super) fn render_workouts(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let list = self.render_workout_list(p, cx).into_any_element();
        let items = self.render_items(p, cx).into_any_element();
        let session = self
            .workouts
            .session
            .as_ref()
            .map(|session| self.render_session(session, p, cx));
        let panes = self
            .panes("fit-workout-panes", Page::Workouts, list, items, p, cx)
            .into_any_element();
        v_flex()
            .size_full()
            .children(session)
            .child(div().flex_1().min_h_0().child(panes))
    }

    fn render_session(
        &self,
        session: &Session,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let time = clock(session.started.elapsed().as_secs() as u32);
        let timer = self.workouts.timer.as_ref().filter(|(_, t)| t.running);
        h_flex()
            .mx_2()
            .mt_2()
            .px_3()
            .py_2()
            .gap_4()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .rounded_lg()
            .border_1()
            .border_color(p.accent)
            .bg(p.selection)
            .text_color(p.text)
            .child(
                div()
                    .min_w(px(120.))
                    .text_size(px(22.))
                    .text_center()
                    .font_weight(FontWeight::BOLD)
                    .child(time),
            )
            .when_some(timer, |el, (_, timer)| {
                el.child(
                    div()
                        .id("fit-session-exercise")
                        .min_w(px(72.))
                        .text_size(px(16.))
                        .text_center()
                        .font_weight(FontWeight::BOLD)
                        .tooltip(crate::tooltip::hover("Current exercise timer"))
                        .child(clock(timer.seconds())),
                )
            })
            .child(
                Button::new("fit-session-continue")
                    .primary()
                    .icon(LucideIcon::Play)
                    .label("Continue")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.continue_session(window, cx);
                    })),
            )
            .child(
                Button::new("fit-session-stop")
                    .danger()
                    .icon(LucideIcon::SquareStop)
                    .label("Stop")
                    .on_click(cx.listener(|this, _, _, cx| this.stop_session(false, cx))),
            )
    }

    fn render_workout_list(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let locked = self.in_session();
        let view = cx.entity();
        let rows = self.workouts.rows.iter().map(|row| {
            let id = row.id;
            let selected = self.workouts.selected == Some(id);
            let view = view.clone();
            grid::row(selected, p)
                .id(("fit-workout", id as usize))
                .text_sm()
                .text_color(if locked && !selected {
                    p.text_secondary
                } else {
                    p.text
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(format!("{} (~{} min)", row.name, row.duration_min)),
                )
                .on_click(cx.listener(move |this, _, _, cx| this.select_workout(id, cx)))
                .context_menu(move |menu, _, cx| {
                    crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                    if view.read(cx).in_session() {
                        return menu;
                    }
                    list_menu(menu, id, &view)
                })
        });
        let list = v_flex().w_full().children(rows).into_any_element();
        let buttons = h_flex()
            .w_full()
            .flex_shrink_0()
            .gap_2()
            .child(
                Button::new("fit-workout-new")
                    .primary()
                    .flex_1()
                    .icon(LucideIcon::Sparkles)
                    .label("New")
                    .tooltip("Generate a workout with AI")
                    .disabled(locked)
                    .on_click(cx.listener(|this, _, _, cx| this.generate_workout(cx))),
            )
            .child(
                Button::new("fit-workout-empty")
                    .flex_1()
                    .icon(LucideIcon::File)
                    .label("Empty")
                    .tooltip("Create an empty workout")
                    .disabled(locked)
                    .on_click(cx.listener(|this, _, _, cx| this.create_empty_workout(cx))),
            );
        v_flex()
            .size_full()
            .gap_2()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child("Workouts"),
            )
            .child(buttons)
            .child(crate::scroll_pane::vertical(
                "fit-workout-list",
                &self.workouts.list_scroll,
                list,
            ))
    }

    fn render_items(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let locked = self.in_session();
        let current = self.workouts.current();
        let title = current.map_or("Select a workout".into(), |row| row.name.clone());
        let (meta, duration) = current.map_or_else(Default::default, |row| {
            (
                format!("{} · {}", row.gender, row.created_date),
                format!("Duration: ~{} min", row.duration_min),
            )
        });
        let ready = current.is_some() && self.workouts.next_item().is_some();
        let head = h_flex()
            .w_full()
            .flex_shrink_0()
            .gap_2()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .font_weight(FontWeight::BOLD)
                    .text_color(p.text)
                    .child(title),
            )
            .child(
                Button::new("fit-workout-add")
                    .icon(LucideIcon::Dumbbell)
                    .label("Add exercise")
                    .tooltip("Add one or more exercises from the Select Exercise dialog")
                    .disabled(locked || current.is_none())
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.pick_workout_exercises(window, cx);
                    })),
            )
            .when(!locked, |el| {
                el.child(
                    Button::new("fit-workout-start")
                        .primary()
                        .icon(LucideIcon::Play)
                        .label("Start")
                        .disabled(!ready)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.start_session(window, cx);
                        })),
                )
            });
        let muted = |text: String| {
            div()
                .text_sm()
                .flex_shrink_0()
                .text_color(p.text_secondary)
                .child(text)
        };
        let next = self.workouts.next_item().map(|item| item.id);
        let rows: Vec<AnyElement> = self
            .workouts
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| self.item_row(index, item, locked && next == Some(item.id), p, cx))
            .collect();
        let list = v_flex().w_full().children(rows).into_any_element();
        let kcal: f64 = self.workouts.items.iter().map(WorkoutItem::kcal).sum();
        v_flex()
            .size_full()
            .gap_1()
            .child(head)
            .child(muted(meta))
            .child(muted(duration))
            .child(grid::header(&COLS, p))
            .child(crate::scroll_pane::vertical(
                "fit-workout-items",
                &self.workouts.items_scroll,
                list,
            ))
            .when(!self.workouts.items.is_empty(), |el| {
                el.child(muted(format!("Estimated: {kcal:.0} kcal")))
            })
    }

    fn item_row(
        &self,
        index: usize,
        item: &WorkoutItem,
        is_next: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = item.id;
        let selected = self.workouts.marked.contains(&id);
        let fill = if is_next {
            hexa(0xFF_C1_07, if self.dark { 0.25 } else { 0.35 })
        } else {
            grid::band(index % 2 == 1, self.dark)
        };
        let done = Checkbox::new(("fit-item-done", id as usize))
            .checked(item.is_done)
            .on_click(cx.listener(move |this, checked: &bool, window, cx| {
                this.set_item_done(id, *checked, window, cx);
            }));
        let local = self
            .exercise(&item.exercise_name)
            .map(|row| row.name_local.clone())
            .unwrap_or_default();
        let name = with_local(&item.exercise_name, &local);
        let editing = self.cell_edit == Some(CellTarget::WorkoutValue(id));
        let value = if editing {
            let input = Input::new(&self.cell_input).w_full().bg(field_fill(cx));
            grid::cell(&COLS[4]).child(input).into_any_element()
        } else {
            let (value, is_done) = (item.target_value.clone(), item.is_done);
            grid::text(&COLS[4], item.target_value.clone(), p.text)
                .id(("fit-item-value", id as usize))
                .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                    if event.click_count() == 2 && !is_done {
                        cx.stop_propagation();
                        this.begin_item_edit(id, &value, window, cx);
                    }
                }))
                .into_any_element()
        };
        let view = cx.entity();
        grid::row(selected, p)
            .id(("fit-item", id as usize))
            .h(px(ROW_H))
            .flex_shrink_0()
            .rounded_none()
            .when(!selected || is_next, |el| el.bg(fill))
            .child(grid::cell(&COLS[0]).child(done))
            .child(grid::cell(&COLS[1]).child(self.thumb(&item.exercise_name, false, ICON)))
            .child(
                grid::cell(&COLS[2])
                    .text_sm()
                    .text_color(p.text)
                    .child(name),
            )
            .child(grid::text(&COLS[3], item.type_name.clone(), p.text))
            .child(value)
            .child(grid::text(&COLS[5], item.unit.clone(), p.text))
            .child(grid::text(&COLS[6], format!("{:.1}", item.kcal()), p.text))
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if event.click_count() == 2 {
                    return this.open_item_lightbox(id, window, cx);
                }
                window.blur(cx);
                let state = &mut this.workouts;
                let ids: Vec<i64> = state.items.iter().map(|item| item.id).collect();
                let (marked, anchor) = (&mut state.marked, &mut state.anchor);
                history::select_row(&ids, id, event.modifiers(), marked, anchor);
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, _, cx| {
                    if !this.workouts.marked.contains(&id) {
                        this.workouts.marked = [id].into();
                        cx.notify();
                    }
                }),
            )
            .context_menu(move |menu, _, cx| item_menu(menu, id, &view, cx))
            .into_any_element()
    }
}

fn list_menu(menu: PopupMenu, id: i64, view: &Entity<FitnessView>) -> PopupMenu {
    menu.item(view_item(
        "New",
        LucideIcon::Sparkles,
        view.clone(),
        |this: &mut FitnessView, _, cx| this.generate_workout(cx),
    ))
    .item(view_item(
        "Empty",
        LucideIcon::File,
        view.clone(),
        |this: &mut FitnessView, _, cx| this.create_empty_workout(cx),
    ))
    .separator()
    .item(view_item(
        "Delete",
        LucideIcon::Trash,
        view.clone(),
        move |this: &mut FitnessView, _, cx| this.delete_workout(Some(id), cx),
    ))
}

fn item_menu(menu: PopupMenu, id: i64, view: &Entity<FitnessView>, cx: &App) -> PopupMenu {
    crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
    let locked = view.read(cx).in_session();
    menu.when(!locked, |menu| {
        menu.item(view_item(
            "Add exercise",
            LucideIcon::Dumbbell,
            view.clone(),
            |this: &mut FitnessView, window, cx| this.pick_workout_exercises(window, cx),
        ))
    })
    .item(view_item(
        "Open image in lightbox",
        LucideIcon::Image,
        view.clone(),
        move |this: &mut FitnessView, window, cx| this.open_item_lightbox(id, window, cx),
    ))
    .separator()
    .item(view_item(
        "Delete",
        LucideIcon::Trash,
        view.clone(),
        |this: &mut FitnessView, _, cx| this.remove_selected_items(cx),
    ))
}
