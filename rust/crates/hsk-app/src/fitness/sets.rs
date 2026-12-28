//! Sets tab: the form of a new set, the list of exercises, and saving with congratulations.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::ElementExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent};
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenu};
use gpui_kit::component::select::Select;
use gpui_kit::component::Icon;

use super::goals::{month_keys, reached_now, Goal};
use super::media::{preview_slot_size, store_preview_slot};
use super::plan::{number, PlannedSet};
use super::stopwatch::is_seconds_unit;
use super::*;
use crate::app_menu::view_item;
use crate::field_chrome::{field_fill, search_prefix};
use crate::finance::{spin_field, Spin};
use crate::habits::chrome::MONTHS_SHORT;

pub(super) const EXERCISE_ROW_H: f32 = 72.;
const THUMB: f32 = 64.;
/// Months back for the "max" of monthly goals.
const GOAL_MONTHS: i64 = 12;

/// `Dec 02, 2026`.
pub(super) fn short_date(date: &str) -> String {
    match CivilDate::parse(date.get(..10).unwrap_or(date)) {
        Some(day) => format!(
            "{} {:02}, {}",
            MONTHS_SHORT[day.month as usize - 1],
            day.day,
            day.year
        ),
        None => date.to_string(),
    }
}

/// Text after the name: what is left for today to reach the best month.
fn goal_label(goal: &Goal) -> String {
    if goal.max <= 0. {
        return String::new();
    }
    let left = goal.max - (goal.current - goal.today);
    if left > 0. {
        let daily = (left / f64::from(goal.days_left + 1)).ceil();
        if daily > goal.today {
            return format!("(+{})", (daily - goal.today) as i64);
        }
    }
    format!("✅ ({})", goal.today as i64)
}

/// Value of a set that beats the previous ones.
struct Record {
    all_time: bool,
    current: f64,
    previous: f64,
}

fn record_text(shown_name: &str, record: &Record, unit: &str) -> String {
    let kind = if record.all_time {
        "ALL-TIME"
    } else {
        "YEARLY"
    };
    let value = |value: f64| format!("{}{unit}", number(value));
    if record.previous == 0. {
        return format!(
            "🎉 Congratulations! You've set your FIRST {kind} RECORD! 🎉\n\nExercise: {shown_name}\nFirst Record: {}\n\n🚀 Great start! Keep up the momentum! 🚀",
            value(record.current)
        );
    }
    format!(
        "🎉 Congratulations! You've set a new {kind} RECORD! 🎉\n\nExercise: {shown_name}\nNew Record: {}\nPrevious Best: {}\nImprovement: +{}\n\n🔥 Amazing achievement! Keep it up! 🔥",
        value(record.current),
        value(record.previous),
        value(record.current - record.previous)
    )
}

impl FitnessView {
    pub(super) fn watch_sets(&self, window: &mut Window, cx: &mut Context<Self>) {
        Self::on_input(&self.exercise_filter, cx, |_, cx| cx.notify());
        for input in [
            &self.count_input,
            &self.count_minutes,
            &self.count_seconds,
            &self.date_input,
        ] {
            cx.subscribe_in(input, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.add_set(window, cx);
                }
            })
            .detach();
        }
        self.watch_filter(window, cx);
    }

    /// Items of a type list; the first one is empty.
    pub(super) fn type_items(&self, exercise: Option<&str>) -> Vec<String> {
        let mut items = vec![NO_TYPE.to_string()];
        items.extend(
            exercise
                .map(|name| self.type_names(name))
                .unwrap_or_default(),
        );
        items
    }

    /// Type to begin with: the wanted one, the last used one, or the first required one.
    pub(super) fn default_type(&self, exercise: &str, wanted: Option<&str>) -> String {
        let names = self.type_names(exercise);
        let known = |name: &str| names.iter().find(|item| *item == name).cloned();
        if let Some(name) = wanted.and_then(known) {
            return name;
        }
        let Some(row) = self.exercise(exercise) else {
            return String::new();
        };
        let last = self
            .db
            .as_ref()
            .and_then(|db| db.last_record(row.id).ok().flatten());
        if let Some(name) = last.and_then(|(name, _, _)| known(&name)) {
            return name;
        }
        if row.is_type_required {
            names.first().cloned().unwrap_or_default()
        } else {
            String::new()
        }
    }

    pub(super) fn last_value(&self, exercise: &str) -> Option<String> {
        let id = self.exercise(exercise)?.id;
        let (_, value, _) = self.db.as_ref()?.last_record(id).ok()??;
        Some(value)
    }

    fn set_count(&self, unit: &str, value: &str, window: &mut Window, cx: &mut App) {
        set_input(&self.count_input, value, window, cx);
        if is_seconds_unit(unit) {
            let total = value.trim().parse::<f64>().unwrap_or(0.).round() as i64;
            set_input(&self.count_minutes, &(total / 60).to_string(), window, cx);
            set_input(&self.count_seconds, &(total % 60).to_string(), window, cx);
        }
    }

    pub(super) fn apply_exercise(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(row) = self.exercise(name).cloned() else {
            return;
        };
        self.selected_exercise = Some(name.to_string());
        let wanted = self.default_type(name, None);
        fill_select(
            &self.type_select,
            self.type_items(Some(name)),
            0,
            window,
            cx,
        );
        select_text(&self.type_select, &wanted, window, cx);
        self.fill_form_value(&row, window, cx);
        self.refresh_last_line();
        cx.notify();
    }

    fn fill_form_value(&mut self, row: &Exercise, window: &mut Window, cx: &mut Context<Self>) {
        if row.id == STEPS_ID {
            self.set_count(&row.unit, "0", window, cx);
            // The day after the last record, when the date was not chosen.
            let today = CivilDate::today();
            let last = self
                .db
                .as_ref()
                .and_then(|db| db.steps_by_date(STEPS_ID).ok())
                .and_then(|rows| CivilDate::parse(&rows.last()?.0));
            if let Some(last) = last.filter(|_| input_date(&self.date_input, cx) == Some(today)) {
                let next = last.add_days(1).day_number().min(today.day_number());
                let next = CivilDate::from_day_number(next).format();
                set_input(&self.date_input, &next, window, cx);
            }
            return;
        }
        let value = self.last_value(&row.name).unwrap_or_else(|| "1".into());
        self.set_count(&row.unit, &value, window, cx);
    }

    /// Copy a set from the history to the form.
    pub(super) fn copy_to_form(
        &mut self,
        row: &ProcessRow,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(exercise) = self.exercise(&row.exercise_name).cloned() else {
            return;
        };
        self.selected_exercise = Some(exercise.name.clone());
        fill_select(
            &self.type_select,
            self.type_items(Some(&exercise.name)),
            0,
            window,
            cx,
        );
        select_text(&self.type_select, &row.type_name, window, cx);
        self.set_count(&exercise.unit, &row.value, window, cx);
        self.refresh_last_line();
        cx.notify();
    }

    pub(super) fn refresh_last_line(&mut self) {
        let Some(name) = self.selected_exercise.clone() else {
            self.last_line = "Choose an exercise in the adjacent panel".into();
            return;
        };
        let found = self.exercise(&name).zip(self.db.as_ref()).map(|(row, db)| {
            let last = db.last_record(row.id).ok().flatten();
            let today = db
                .total_today(row.id, &CivilDate::today().format())
                .unwrap_or(0.);
            (last.map(|(_, _, date)| date), today)
        });
        let (last, today) = found.unwrap_or_default();
        self.last_line = match last {
            Some(date) => format!("Last: {}", short_date(&date)),
            None => "Last: Never".into(),
        };
        if today > 0. {
            self.last_line.push_str(&format!(
                ", Today: {} {}",
                number(today),
                self.unit_of(&name)
            ));
        }
    }

    /// Goals of all exercises from the totals of the last months.
    pub(super) fn goals_by_exercise(&self, months: i64) -> HashMap<String, Goal> {
        let Some(db) = self.db.as_ref() else {
            return HashMap::new();
        };
        let today = CivilDate::today();
        let keys = month_keys(today, months);
        let from = format!("{}-01", keys.last().cloned().unwrap_or_default());
        // Dates may have the time after the day.
        let to = today.add_days(1).format();
        let mut totals: HashMap<String, Vec<f64>> = HashMap::new();
        for (name, key, total) in db.monthly_totals(&from, &to).unwrap_or_default() {
            if let Some(index) = keys.iter().position(|item| *item == key) {
                totals.entry(name).or_insert_with(|| vec![0.; keys.len()])[index] = total;
            }
        }
        let done = db.totals_on(&today.format()).unwrap_or_default();
        totals
            .into_iter()
            .map(|(name, totals)| {
                let done = done.get(&name).copied().unwrap_or(0.);
                (name, Goal::new(&totals, done, today))
            })
            .collect()
    }

    pub(super) fn refresh_goal_labels(&mut self) {
        self.goal_labels = self
            .goals_by_exercise(GOAL_MONTHS)
            .into_iter()
            .map(|(name, goal)| (name, goal_label(&goal)))
            .filter(|(_, label)| !label.is_empty())
            .collect();
    }

    pub(super) fn filtered_names(&self, names: &[String], cx: &App) -> Vec<String> {
        let needle = input_text(&self.exercise_filter, cx).to_lowercase();
        names
            .iter()
            .filter(|name| {
                needle.is_empty()
                    || name.to_lowercase().contains(&needle)
                    || self
                        .exercise(name)
                        .is_some_and(|row| row.name_local.to_lowercase().contains(&needle))
            })
            .cloned()
            .collect()
    }

    // Saving

    fn add_set(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = self
            .selected_exercise
            .as_deref()
            .and_then(|name| self.exercise(name))
            .cloned()
        else {
            return self.message("Error", "Please select an exercise", cx);
        };
        let Some(date) = input_date(&self.date_input, cx) else {
            return self.message("Error", "The date must look like 2026-01-31.", cx);
        };
        let whole = |input: &Entity<InputState>| input_text(input, cx).parse::<i64>().unwrap_or(0);
        let value = if is_seconds_unit(&row.unit) {
            let total = whole(&self.count_minutes).max(0) * 60 + whole(&self.count_seconds).max(0);
            total.to_string()
        } else {
            input_text(&self.count_input, cx)
        };
        let Some(value) = super::plan::clean_value(&value) else {
            return self.message("Error", "Enter a number", cx);
        };
        let type_name = selected_text(&self.type_select, cx);
        if self
            .save_set(&row, &type_name, &value, &date.format(), cx)
            .is_none()
        {
            return;
        }
        // The next set usually belongs to the next day when old days are being filled.
        if date.day_number() < CivilDate::today().day_number() {
            let next = date.add_days(1).format();
            set_input(&self.date_input, &next, window, cx);
        }
        self.after_sets_change(cx);
    }

    /// Add one set and congratulate. Returns the id of the set.
    pub(super) fn save_set(
        &self,
        row: &Exercise,
        type_name: &str,
        value: &str,
        date: &str,
        cx: &mut App,
    ) -> Option<i64> {
        if row.is_type_required && type_name.is_empty() {
            let text = format!(
                "Exercise type is required for '{}'. Please select a type.",
                row.name
            );
            self.message("Error", &text, cx);
            return None;
        }
        let db = self.db.as_ref()?;
        let type_id = self
            .catalog
            .types_of(row.id)
            .find(|item| item.name == type_name)
            .map_or(-1, |item| item.id);
        let number: f64 = value.parse().unwrap_or(0.);
        let year_ago = CivilDate::today().add_days(-365).format();
        let (all_time, yearly) = db
            .max_values(row.id, type_id, &year_ago)
            .unwrap_or((f64::MAX, f64::MAX));
        let id = match db.add_process_id(row.id, type_id, value, date) {
            Ok(id) => id,
            Err(err) => {
                self.database_error("Failed to add process record", &err, cx);
                return None;
            }
        };
        let record = if number > all_time {
            Some((true, all_time))
        } else {
            (number > yearly).then_some((false, yearly))
        };
        let shown = if type_name.is_empty() {
            row.name.clone()
        } else {
            format!("{} ({type_name})", row.name)
        };
        let unit = if row.unit.trim().is_empty() {
            String::new()
        } else {
            format!(" {}", row.unit.trim())
        };
        if let Some((all_time, previous)) = record {
            play_sound(&self.project_root, "applause");
            let record = Record {
                all_time,
                current: number,
                previous,
            };
            let text = record_text(&shown, &record, &unit);
            self.message("🏆 NEW RECORD! 🏆", &text, cx);
        }
        self.congratulate_month(row, &shown, &unit, number, date, cx);
        Some(id)
    }

    fn congratulate_month(
        &self,
        row: &Exercise,
        shown: &str,
        unit: &str,
        added: f64,
        date: &str,
        cx: &mut App,
    ) {
        if date != CivilDate::today().format() {
            return;
        }
        let goals = self.goals_by_exercise(GOAL_MONTHS);
        let Some(goal) = goals.get(&row.name) else {
            return;
        };
        // The best of the months before this one, or of this one before the set.
        let before = self.best_other_month(row, cx).max(0.);
        if reached_now(before, goal.current, added) {
            play_sound(&self.project_root, "applause");
            let text = format!(
                "🎉 Congratulations! You've achieved your MONTHLY GOAL! 🎉\n\nExercise: {shown}\nCurrent Month Progress: {}{unit}\n\n🌟 Great job! Keep up the excellent work! 🌟",
                goal.current as i64
            );
            self.message("✅ MONTHLY GOAL ACHIEVED! ✅", &text, cx);
        }
    }

    fn best_other_month(&self, row: &Exercise, _cx: &App) -> f64 {
        let Some(db) = self.db.as_ref() else {
            return 0.;
        };
        let today = CivilDate::today();
        let keys = month_keys(today, GOAL_MONTHS);
        let from = format!("{}-01", keys.last().cloned().unwrap_or_default());
        db.monthly_totals(&from, &today.format())
            .unwrap_or_default()
            .into_iter()
            .filter(|(name, key, _)| *name == row.name && *key != keys[0])
            .map(|(_, _, total)| total)
            .fold(0., f64::max)
    }

    // Many sets at once

    fn add_sets_by_voice(&mut self, cx: &mut Context<Self>) {
        let view = cx.entity();
        let root = self.project_root.clone();
        let vars = [
            ("EXERCISES", self.catalog.for_sets()),
            (
                "SELECTED_EXERCISE",
                self.selected_exercise.clone().unwrap_or_default(),
            ),
            ("SELECTED_TYPE", selected_text(&self.type_select, cx)),
        ];
        crate::speech_dialog::prompt_audio(cx, root.clone(), self.dark, move |cx, path| {
            let job = move || {
                let audio = std::fs::read(&path)?;
                let mime = match path.extension().and_then(|ext| ext.to_str()) {
                    Some("mp3") => "audio/mpeg",
                    Some("m4a" | "mp4") => "audio/mp4",
                    Some("ogg") => "audio/ogg",
                    Some("webm") => "audio/webm",
                    _ => "audio/wav",
                };
                let speech = crate::ai::transcribe(&root, &audio, mime)?;
                let mut pairs = vec![("RAW_DATA", speech.as_str())];
                pairs.extend(vars.iter().map(|(key, value)| (*key, value.as_str())));
                let prompt = crate::ai::build_prompt(&root, "fitness_voice_sets_to_tsv", &pairs)?;
                crate::ai::ask(&root, &prompt, &[], None)
            };
            forms::ask_ai(
                cx,
                "Recognizing speech…",
                "Add by voice",
                job,
                move |cx, text| {
                    view.update(cx, |this, cx| this.review_sets(&text, cx));
                },
            );
        });
    }

    fn review_sets(&mut self, text: &str, cx: &mut Context<Self>) {
        let (_, rows) = plan::parse_rows(text);
        let view = cx.entity();
        forms::review_rows(
            cx,
            forms::Review::Sets,
            String::new(),
            rows,
            self.catalog.clone(),
            move |cx, answer| {
                view.update(cx, |this, cx| {
                    this.save_reviewed_sets(&answer.sets, &answer.date, cx);
                });
            },
        );
    }

    fn save_reviewed_sets(&mut self, sets: &[PlannedSet], date: &str, cx: &mut Context<Self>) {
        let mut added = 0;
        for set in sets {
            let saved = self.save_set(&set.exercise, &set.type_name, &set.value, date, cx);
            added += usize::from(saved.is_some());
        }
        self.status = format!("Added {added} sets");
        self.after_sets_change(cx);
    }

    // Rendering

    pub(super) fn render_sets(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let form = self.render_set_form(window, p, cx).into_any_element();
        let preview = self.render_preview(p, cx).into_any_element();
        let exercises = self.render_exercise_panel(window, p, cx).into_any_element();
        let history = self.render_history(window, p, cx).into_any_element();
        let first = self.split_handle("fit-sets-h0", 0, 0, self.form_w, p, cx);
        let second = self.split_handle("fit-sets-h1", 0, 1, self.exercises_w, p, cx);
        self.pane_frame("fit-sets-panes", cx)
            .child(
                div().w(px(self.form_w)).flex_shrink_0().h_full().child(
                    crate::scroll_pane::vertical(
                        "fit-form-scroll",
                        &self.entry_scroll,
                        v_flex()
                            .w_full()
                            .gap_3()
                            .child(form)
                            .child(preview)
                            .child(self.render_today_card(p)),
                    ),
                ),
            )
            .child(first)
            .child(
                div()
                    .w(px(self.exercises_w))
                    .flex_shrink_0()
                    .h_full()
                    .child(exercises),
            )
            .child(second)
            .child(div().flex_1().min_w_0().h_full().child(history))
    }

    fn render_set_form(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.selected_exercise.as_deref();
        let title = match selected {
            Some(name) => format!("Exercise: {}", self.marked_name(name, false)),
            None => "Exercise: not selected".into(),
        };
        let unit = selected
            .map_or("times", |name| self.unit_of(name))
            .to_string();
        let row = |label: &'static str, field: AnyElement| {
            h_flex()
                .w_full()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .w(px(64.))
                        .flex_shrink_0()
                        .text_sm()
                        .text_color(p.text)
                        .child(label),
                )
                .child(div().flex_1().min_w_0().child(field))
        };
        let muted = |text: String| {
            div()
                .text_sm()
                .flex_shrink_0()
                .text_color(p.text_secondary)
                .child(text)
        };
        let count = if is_seconds_unit(&unit) {
            let whole = Spin::new(1., 0);
            let minutes = spin_field("fit-min", &self.count_minutes, whole, p, cx);
            let seconds = spin_field("fit-sec", &self.count_seconds, whole, p, cx);
            h_flex()
                .gap_2()
                .items_center()
                .child(div().w(px(76.)).child(minutes))
                .child(muted("min".into()))
                .child(div().w(px(76.)).child(seconds))
                .child(muted("sec".into()))
        } else {
            let decimals = usize::from(input_text(&self.count_input, cx).contains('.'));
            let count = spin_field(
                "fit-count",
                &self.count_input,
                Spin::new(1., decimals),
                p,
                cx,
            );
            h_flex()
                .gap_2()
                .items_center()
                .child(div().flex_1().min_w_0().child(count))
                .child(muted(unit))
        };
        let types = Select::new(&self.type_select).bg(field_fill(cx));
        let date = self
            .date_field(
                "fit-date",
                DateTarget::Entry,
                &self.date_input,
                window,
                p,
                cx,
            )
            .into_any_element();
        let body = v_flex()
            .w_full()
            .gap_2()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(title),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child(self.last_line.clone()),
            )
            .child(row("Count:", count.into_any_element()))
            .child(row("Type:", types.into_any_element()))
            .child(row("Date:", date))
            .child(
                Button::new("fit-add-set")
                    .primary()
                    .icon(LucideIcon::Plus)
                    .label("Add set")
                    .on_click(cx.listener(|this, _, window, cx| this.add_set(window, cx))),
            )
            .child(
                Button::new("fit-add-voice")
                    .icon(LucideIcon::Mic)
                    .label("Add by voice")
                    .on_click(cx.listener(|this, _, _, cx| this.add_sets_by_voice(cx))),
            );
        Self::group("New set", p, body)
    }

    fn render_today_card(&self, p: &Palette) -> impl IntoElement {
        v_flex()
            .w_full()
            .p_3()
            .gap_1()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .child(
                h_flex()
                    .gap_2()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child(plain_icon(LucideIcon::Dumbbell, 14., p.text_secondary))
                    .child("Sets today"),
            )
            .child(
                div()
                    .text_2xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(self.history.today.to_string()),
            )
    }

    fn render_preview(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = div()
            .id("fit-exercise-preview")
            .w_full()
            .h(px(220.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .overflow_hidden();
        let Some(name) = self.selected_exercise.clone() else {
            return frame
                .text_sm()
                .text_color(p.text_secondary)
                .child("No exercise selected")
                .into_any_element();
        };
        let entity = cx.entity();
        let slot = preview_slot_size(&self.preview_slot, (self.form_w - 2., 218.));
        let menu_name = name.clone();
        let view = cx.entity();
        let picture = self.exercise_preview_fitted(&name, false, slot, "fit-avif-main", cx);
        frame
            .on_prepaint(move |bounds, _, cx| {
                entity.update(cx, |this, cx| {
                    if store_preview_slot(&this.preview_slot, bounds) {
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
            .context_menu(move |menu, _, cx| exercise_menu(menu, &menu_name, false, &view, cx))
            .into_any_element()
    }

    fn render_exercise_panel(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let names = self.filtered_names(&self.sets_names, cx);
        if self.exercise_list.item_count() != names.len() {
            self.exercise_list
                .reset_with_uniform_height(names.len(), px(EXERCISE_ROW_H));
        }
        let filter = crate::field_chrome::wrap_fill_tip(
            &self.exercise_filter,
            window,
            cx,
            Input::new(&self.exercise_filter).prefix(search_prefix(cx)),
            None,
            "Clear filter",
        )
        .into_any_element();
        let entity = cx.entity().downgrade();
        let palette = *p;
        let body = list(self.exercise_list.clone(), move |index, _, cx| {
            let Some(name) = names.get(index).cloned() else {
                return div().into_any_element();
            };
            entity
                .update(cx, |this, cx| this.exercise_row(index, name, &palette, cx))
                .unwrap_or_else(|_| div().into_any_element())
        })
        .size_full();
        v_flex()
            .size_full()
            .gap_2()
            .child(
                h_flex()
                    .w_full()
                    .gap_2()
                    .items_center()
                    .child(div().flex_1().min_w_0().child(filter))
                    .child(
                        Button::new("fit-pick-exercise")
                            .icon(LucideIcon::Images)
                            .tooltip("Select an exercise by picture")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.request_exercise_picker(false, window, cx);
                            })),
                    ),
            )
            .child(crate::table_list::frame(
                "fit-exercise-list",
                &self.exercise_list,
                body,
            ))
    }

    fn exercise_row(
        &self,
        index: usize,
        name: String,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let selected = self.selected_exercise.as_deref() == Some(name.as_str());
        let goal = self.goal_labels.get(&name).cloned().unwrap_or_default();
        let local = self
            .exercise(&name)
            .map(|row| row.name_local.clone())
            .unwrap_or_default();
        let mut label = self.marked_name(&name, true);
        if !goal.is_empty() {
            label = format!("{label} {goal}");
        }
        let (view, menu_name) = (cx.entity(), name.clone());
        let hover = p.hover;
        div()
            .h(px(EXERCISE_ROW_H))
            .w_full()
            .pr(px(12.))
            .py(px(1.))
            .child(
                h_flex()
                    .id(("fit-exercise", index))
                    .size_full()
                    .px_1()
                    .gap_2()
                    .items_center()
                    .rounded_md()
                    .cursor_pointer()
                    .border_1()
                    .border_color(if selected {
                        p.accent
                    } else {
                        transparent_black()
                    })
                    .when(selected, |el| el.bg(p.selection))
                    .when(!selected, |el| el.hover(|style| style.bg(hover)))
                    .child(self.thumb(&name, false, THUMB))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(div().text_sm().text_color(p.text).child(label))
                            .when(!local.is_empty(), |el| {
                                el.child(
                                    div()
                                        .text_xs()
                                        .truncate()
                                        .text_color(p.text_secondary)
                                        .child(local),
                                )
                            }),
                    )
                    .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                        this.apply_exercise(&name, window, cx);
                        if event.click_count() == 2 {
                            this.open_lightbox(&name, window, cx);
                        }
                    }))
                    .context_menu(move |menu, _, cx| {
                        exercise_menu(menu, &menu_name, true, &view, cx)
                    }),
            )
            .into_any_element()
    }

    pub(super) fn toggle_favorite(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(row) = self.exercise(name) else {
            return;
        };
        let favorite = !row.is_favorite;
        let Some(db) = self.db.as_ref() else {
            return;
        };
        if let Err(err) = db.set_favorite(name, favorite) {
            self.database_error("Failed to change favorites", &err, cx);
        }
        self.reload_catalog(cx);
    }

    pub(super) fn open_exercise_chart(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.charts.exercise = Some(name.to_string());
        self.charts.type_name.clear();
        if !self.charts.kind.uses_exercise() {
            self.charts.kind = charts::ChartKind::Standard;
        }
        self.set_page(Page::Charts, window, cx);
    }
}

/// Menu of an exercise in a list or under its picture.
pub(super) fn exercise_menu(
    menu: PopupMenu,
    name: &str,
    with_favorite: bool,
    view: &Entity<FitnessView>,
    cx: &App,
) -> PopupMenu {
    crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
    let favorite = view
        .read(cx)
        .exercise(name)
        .is_some_and(|row| row.is_favorite);
    let label = if favorite {
        "Remove from favorites"
    } else {
        "Add to favorites"
    };
    let [star, lightbox, chart, folder] = [(); 4].map(|()| name.to_string());
    menu.when(with_favorite, |menu| {
        menu.item(view_item(
            label,
            LucideIcon::Star,
            view.clone(),
            move |this, _, cx| this.toggle_favorite(&star, cx),
        ))
        .separator()
    })
    .item(view_item(
        "Open image in lightbox",
        LucideIcon::Image,
        view.clone(),
        move |this, window, cx| this.open_lightbox(&lightbox, window, cx),
    ))
    .item(view_item(
        "Open exercise chart",
        LucideIcon::ChartLine,
        view.clone(),
        move |this, window, cx| this.open_exercise_chart(&chart, window, cx),
    ))
    .item(view_item(
        "Reveal in File Explorer",
        LucideIcon::FolderOpen,
        view.clone(),
        move |this, _, cx| this.reveal_media(&folder, cx),
    ))
}

/// Small icon with the color of the text.
pub(super) fn plain_icon(icon: LucideIcon, size: f32, color: Hsla) -> Icon {
    use gpui_kit::component::Sizable as _;
    Icon::new(icon).with_size(px(size)).text_color(color)
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn goal_label_shows_what_is_left_today() {
        let day = CivilDate::new(2026, 12, 21);
        let label = |totals: &[f64], today| goal_label(&Goal::new(totals, today, day));
        // 200 are left for 11 days: 19 a day.
        assert_eq!(label(&[100., 300.], 0.), "(+19)");
        assert_eq!(label(&[110., 300.], 10.), "(+9)");
        assert_eq!(label(&[120., 300.], 20.), "✅ (20)");
        assert_eq!(label(&[0., 0.], 0.), "");
    }

    #[test]
    fn record_text_names_the_previous_best() {
        let record = Record {
            all_time: false,
            current: 12.5,
            previous: 10.,
        };
        let text = record_text("Curl (10 kg)", &record, " kg");
        assert!(text.contains("new YEARLY RECORD"));
        assert!(text.contains("New Record: 12.5 kg\nPrevious Best: 10 kg\nImprovement: +2.5 kg"));
        assert_eq!(short_date("2026-12-02"), "Dec 02, 2026");
    }
}
