//! Dialogs of the Fitness tracker: sets, workouts, types of exercises, and weight.

use std::path::PathBuf;
use std::sync::mpsc::Sender;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::radio::Radio;
use gpui_kit::component::select::Select;
use gpui_kit::component::theme::Theme;
use gpui_kit::component::Disableable as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::db::{ExerciseType, WeightRow};
use super::plan::{
    clean_value, parse_rows, Catalog, PlannedSet, Preferences, SetCells, PREFERENCE_NAMES,
};
use crate::dialog_parts::{
    dialog_shell, finish, muted_text, open_dialog_with, open_message, primary_ok_with, wait_result,
};
use crate::field_chrome::field_fill;
use crate::finance::forms::{
    accept_on_enter, bad_date, body, buttons, cancel_button, capitalize_first, choice, chosen,
    date_field, dialog_view, form_key, line_input, row, Choice,
};
use crate::finance::grid::{self, Col};
use crate::finance::{spin_field, Palette, Spin};
use crate::identity_menu::{div, h_flex, v_flex};
use crate::markdown::date_field::DateField;
use crate::soft_calendar::CivilDate;

/// Run an AI request with a toast. An error is shown in a dialog named `title`.
pub(super) fn ask_ai(
    cx: &mut App,
    toast: &str,
    title: &str,
    job: impl FnOnce() -> anyhow::Result<String> + Send + 'static,
    then: impl FnOnce(&mut App, String) + 'static,
) {
    let (cancel, id) = crate::toast::begin_http(cx, toast);
    let title = title.to_string();
    cx.spawn(async move |cx| {
        let token = cancel.clone();
        let outcome = cx
            .background_executor()
            .spawn(async move {
                crate::job_cancel::install(&token);
                let outcome = job();
                crate::job_cancel::clear();
                outcome
            })
            .await;
        let _ = cx.update(|cx| {
            if crate::toast::finish_http(cx, id, &cancel) {
                return;
            }
            match outcome {
                Ok(text) => then(cx, text),
                Err(err) => {
                    let dark = Theme::global(cx).is_dark();
                    open_message(cx, dark, &title, &format!("{err:#}"));
                }
            }
        });
    })
    .detach();
}

// Review of sets

const SET_COLS: [Col; 3] = [
    grid::share("Exercise", 2.),
    grid::grow("Type"),
    grid::fixed("Value", 120.),
];
const SETS_NOTE: &str = "Review and edit set rows before saving. One set per line: Exercise, Type, Value (tab-separated). Type may be empty. Exercise names must match the catalog.";
const SETS_HINT: &str = "Pull-up\t\t12\nSquat\t\t20\n";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Review {
    Sets,
    Workout,
}

pub(super) struct Answer {
    pub sets: Vec<PlannedSet>,
    pub date: String,
    pub title: String,
}

struct ReviewView {
    kind: Review,
    catalog: Catalog,
    name: Entity<InputState>,
    date: Entity<DateField>,
    text_mode: bool,
    rows: Vec<[Entity<InputState>; 3]>,
    selected: Option<usize>,
    text: Entity<TextareaState>,
    scroll: ScrollHandle,
    focus: FocusHandle,
    tx: Sender<Answer>,
}
dialog_view!(ReviewView);

fn is_empty_row(cells: &SetCells) -> bool {
    cells.iter().all(|cell| cell.trim().is_empty())
}

impl ReviewView {
    fn push_row(&mut self, cells: SetCells, window: &mut Window, cx: &mut Context<Self>) {
        let inputs = cells.map(|cell| line_input(&cell, "", window, cx));
        for input in &inputs {
            cx.subscribe_in(input, window, |this, input, event, _, cx| match event {
                InputEvent::Focus => {
                    this.selected = this.rows.iter().position(|row| row.contains(input));
                    cx.notify();
                }
                InputEvent::Change => cx.notify(),
                _ => {}
            })
            .detach();
        }
        self.rows.push(inputs);
    }

    fn fill_table(&mut self, rows: Vec<SetCells>, window: &mut Window, cx: &mut Context<Self>) {
        self.rows.clear();
        self.selected = None;
        for cells in rows.into_iter().filter(|cells| !is_empty_row(cells)) {
            self.push_row(cells, window, cx);
        }
        if self.rows.is_empty() {
            self.push_row(Default::default(), window, cx);
        }
    }

    fn cells(&self, cx: &App) -> Vec<SetCells> {
        if self.text_mode {
            return parse_rows(&self.text.read(cx).value()).1;
        }
        self.rows
            .iter()
            .map(|row| {
                row.each_ref()
                    .map(|input| input.read(cx).value().trim().to_string())
            })
            .filter(|cells| !is_empty_row(cells))
            .collect()
    }

    fn set_mode(&mut self, text_mode: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.text_mode == text_mode {
            return;
        }
        let rows = self.cells(cx);
        if text_mode {
            let lines: Vec<String> = rows.iter().map(|cells| cells.join("\t")).collect();
            self.text.update(cx, |state, cx| {
                state.set_value(lines.join("\n"), window, cx);
            });
        } else {
            self.fill_table(rows, window, cx);
        }
        self.text_mode = text_mode;
        cx.notify();
    }

    fn delete_row(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let last = self.rows.len().saturating_sub(1);
        let index = self.selected.take().unwrap_or(last);
        if index < self.rows.len() {
            self.rows.remove(index);
        }
        if self.rows.is_empty() {
            self.push_row(Default::default(), window, cx);
        }
        cx.notify();
    }

    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dark = Theme::global(cx).is_dark();
        let date = self.date.read(cx).text(cx);
        if self.kind == Review::Sets && CivilDate::parse(&date).is_none() {
            return bad_date(cx);
        }
        let title = self.name.read(cx).value().trim().to_string();
        if self.kind == Review::Workout && title.is_empty() {
            return open_message(cx, dark, "Validation Error", "Enter workout name");
        }
        let (sets, errors) = self.catalog.read(&self.cells(cx));
        if !errors.is_empty() {
            return open_message(cx, dark, "Validation Error", &errors.join("\n"));
        }
        if sets.is_empty() {
            return open_message(cx, dark, "Validation Error", "Add at least one set");
        }
        finish(&self.tx, Answer { sets, date, title }, window);
    }

    fn render_table(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let fill = field_fill(cx);
        let rows = self.rows.iter().enumerate().map(|(index, row)| {
            let line = grid::line().when(self.selected == Some(index), |el| el.bg(p.selection));
            line.children(
                SET_COLS
                    .iter()
                    .zip(row)
                    .map(|(col, input)| grid::cell(col).child(Input::new(input).w_full().bg(fill))),
            )
        });
        let table = v_flex()
            .flex_1()
            .min_h_0()
            .rounded_md()
            .border_1()
            .border_color(p.border)
            .child(grid::header(&SET_COLS, p))
            .child(crate::scroll_pane::vertical(
                "fit-review-rows",
                &self.scroll,
                v_flex().w_full().pr(px(12.)).children(rows),
            ));
        let add = Button::new("fit-review-add")
            .icon(LucideIcon::Plus)
            .label("Add row")
            .on_click(cx.listener(|this, _, window, cx| {
                this.push_row(Default::default(), window, cx);
                this.scroll.scroll_to_bottom();
                cx.notify();
            }));
        let delete = Button::new("fit-review-delete")
            .icon(LucideIcon::Trash)
            .label("Delete row")
            .on_click(cx.listener(|this, _, window, cx| this.delete_row(window, cx)));
        v_flex()
            .flex_1()
            .min_h_0()
            .gap_2()
            .child(table)
            .child(h_flex().flex_shrink_0().gap_2().child(add).child(delete))
    }

    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let p = Palette::from_dark(dark);
        let sets = self.kind == Review::Sets;
        let mode = |id, label, text_mode: bool| {
            Radio::new(id)
                .label(label)
                .checked(self.text_mode == text_mode)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.set_mode(text_mode, window, cx);
                }))
        };
        let modes = h_flex()
            .flex_shrink_0()
            .gap_3()
            .child(div().text_sm().child("Input mode:"))
            .child(mode("fit-review-table", "Table", false))
            .child(mode("fit-review-text", "Text", true));
        let (_, errors) = self.catalog.read(&self.cells(cx));
        let input = if self.text_mode {
            let text = Textarea::new(&self.text).h_full().w_full();
            div()
                .flex_1()
                .min_h_0()
                .child(text.bg(field_fill(cx)))
                .into_any_element()
        } else {
            self.render_table(&p, cx).into_any_element()
        };
        let red = rgb(if dark { 0xE5_73_73 } else { 0xC6_28_28 });
        let content = body(dark)
            .flex_1()
            .when(sets, |el| {
                el.child(
                    div()
                        .flex_shrink_0()
                        .text_sm()
                        .text_color(muted_text(dark))
                        .child(SETS_NOTE),
                )
                .child(row("Date:", self.date.clone()))
            })
            .when(!sets, |el| {
                let name = Input::new(&self.name).w_full().bg(field_fill(cx));
                el.child(row("Name:", name))
            })
            .child(modes)
            .child(input)
            .when_some(errors.first().cloned(), |el, first| {
                let more = errors.len() - 1;
                let text = if more == 0 {
                    first
                } else {
                    format!("{first} (and {more} more)")
                };
                el.child(div().flex_shrink_0().text_sm().text_color(red).child(text))
            })
            .child(buttons().child(cancel_button()).child(primary_ok_with(
                if sets { "OK" } else { "Save" },
                cx.listener(|this, _, window, cx| this.accept(window, cx)),
            )));
        let on_key = form_key(Self::accept, cx);
        let focus = self.focus.clone();
        let title = review_title(self.kind);
        dialog_shell(title, content, 700., &focus, on_key, window, cx)
    }
}

fn review_title(kind: Review) -> &'static str {
    match kind {
        Review::Sets => "Add sets",
        Review::Workout => "Save workout",
    }
}

/// Table or text of sets that can be corrected before saving.
pub(super) fn review_rows(
    cx: &mut App,
    kind: Review,
    title: String,
    rows: Vec<SetCells>,
    catalog: Catalog,
    then: impl FnOnce(&mut App, Answer) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let dark = Theme::global(cx).is_dark();
    let build = move |focus, window: &mut Window, cx: &mut Context<ReviewView>| {
        let text = cx.new(|cx| TextareaState::new(window, cx).placeholder(SETS_HINT));
        cx.observe(&text, |_, _, cx| cx.notify()).detach();
        let mut view = ReviewView {
            kind,
            catalog,
            name: line_input(&title, "Workout name", window, cx),
            date: date_field(&CivilDate::today().format(), window, cx),
            text_mode: false,
            rows: Vec::new(),
            selected: None,
            text,
            scroll: ScrollHandle::new(),
            focus,
            tx,
        };
        view.fill_table(rows, window, cx);
        view
    };
    open_dialog_with(cx, dark, review_title(kind), 800., 640., build);
    wait_result(cx, rx, |cx, answer| {
        if let Some(answer) = answer {
            then(cx, answer);
        }
    });
}

// New workout

struct WorkoutView {
    /// The gender is asked only when the config has none.
    ask_gender: bool,
    male: bool,
    duration: Entity<InputState>,
    flags: [bool; 6],
    notes: Entity<TextareaState>,
    focus: FocusHandle,
    tx: Sender<Preferences>,
}
dialog_view!(WorkoutView);

impl WorkoutView {
    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let minutes = self.duration.read(cx).value().trim().parse::<f64>();
        let answer = Preferences {
            gender: if self.male { "male" } else { "female" }.into(),
            duration_min: minutes.map_or(28, |value| value as i64).clamp(10, 240),
            flags: self.flags,
            notes: self.notes.read(cx).value().trim().to_string(),
        };
        finish(&self.tx, answer, window);
    }

    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let p = Palette::from_dark(dark);
        let gender = |id, label, male: bool| {
            Radio::new(id)
                .label(label)
                .checked(self.male == male)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.male = male;
                    cx.notify();
                }))
        };
        let genders = h_flex()
            .gap_4()
            .child(gender("fit-new-male", "Male", true))
            .child(gender("fit-new-female", "Female", false));
        let flags = PREFERENCE_NAMES.iter().enumerate().map(|(index, name)| {
            Checkbox::new(("fit-new-flag", index))
                .label(*name)
                .checked(self.flags[index])
                .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                    this.flags[index] = *checked;
                    cx.notify();
                }))
        });
        let flags = v_flex().gap_2().children(flags).into_any_element();
        let duration = spin_field(
            "fit-new-duration",
            &self.duration,
            Spin::new(1., 0).min(10.),
            &p,
            cx,
        );
        let duration = h_flex()
            .gap_2()
            .items_center()
            .child(div().w(px(120.)).child(duration))
            .child(div().text_sm().child("min"));
        let notes = Textarea::new(&self.notes).h(px(72.)).w_full();
        let content = body(dark)
            .when(self.ask_gender, |el| el.child(row("Gender:", genders)))
            .child(row("Duration:", duration))
            .child(
                v_flex()
                    .flex_shrink_0()
                    .p_3()
                    .gap_2()
                    .rounded_md()
                    .border_1()
                    .border_color(p.border)
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Preferences"),
                    )
                    .child(flags),
            )
            .child(row("Notes:", notes.bg(field_fill(cx))).items_start())
            .child(buttons().child(cancel_button()).child(primary_ok_with(
                "OK",
                cx.listener(|this, _, window, cx| this.accept(window, cx)),
            )));
        let on_key = form_key(Self::accept, cx);
        let focus = self.focus.clone();
        dialog_shell("New workout", content, 640., &focus, on_key, window, cx)
    }
}

/// Ask how the AI should make a workout. `gender` is empty when it is not set in the config.
pub(super) fn ask_workout(
    cx: &mut App,
    dark: bool,
    gender: &str,
    duration_min: i64,
    then: impl FnOnce(&mut App, Preferences) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let gender = gender.to_string();
    let build = move |focus, window: &mut Window, cx: &mut Context<WorkoutView>| WorkoutView {
        ask_gender: gender.is_empty(),
        male: gender != "female",
        duration: line_input(&duration_min.to_string(), "", window, cx),
        flags: [false; 6],
        notes: cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Optional notes, e.g. focus on back, no jumping")
        }),
        focus,
        tx,
    };
    open_dialog_with(cx, dark, "New workout", 460., 440., build);
    wait_result(cx, rx, |cx, answer| {
        if let Some(answer) = answer {
            then(cx, answer);
        }
    });
}

// Name of an empty workout

struct NameView {
    name: Entity<InputState>,
    focus: FocusHandle,
    tx: Sender<String>,
}
dialog_view!(NameView);

impl NameView {
    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value().trim().to_string();
        if !name.is_empty() {
            finish(&self.tx, name, window);
        }
    }

    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let name = Input::new(&self.name).w_full().bg(field_fill(cx));
        let content = body(dark)
            .child(div().text_sm().child("Workout name:"))
            .child(name)
            .child(buttons().child(cancel_button()).child(primary_ok_with(
                "OK",
                cx.listener(|this, _, window, cx| this.accept(window, cx)),
            )));
        let on_key = form_key(Self::accept, cx);
        let focus = self.focus.clone();
        dialog_shell("Empty workout", content, 300., &focus, on_key, window, cx)
    }
}

pub(super) fn ask_workout_name(
    cx: &mut App,
    dark: bool,
    current: String,
    then: impl FnOnce(&mut App, String) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let build = move |focus, window: &mut Window, cx: &mut Context<NameView>| {
        let name = line_input(&current, "Workout name", window, cx);
        name.update(cx, |input, cx| input.focus(window, cx));
        accept_on_enter(&[&name], NameView::accept, window, cx);
        NameView { name, focus, tx }
    };
    open_dialog_with(cx, dark, "Empty workout", 440., 180., build);
    wait_result(cx, rx, |cx, answer| {
        if let Some(answer) = answer {
            then(cx, answer);
        }
    });
}

// Weight record

struct WeightView {
    value: Entity<InputState>,
    date: Entity<DateField>,
    focus: FocusHandle,
    tx: Sender<(f64, String)>,
}
dialog_view!(WeightView);

impl WeightView {
    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dark = Theme::global(cx).is_dark();
        let value = clean_value(&self.value.read(cx).value())
            .and_then(|value| value.parse::<f64>().ok())
            .filter(|value| *value > 0.);
        let Some(value) = value else {
            return open_message(cx, dark, "Validation Error", "Enter a number");
        };
        match CivilDate::parse(&self.date.read(cx).text(cx)) {
            Some(date) => finish(&self.tx, (value, date.format()), window),
            None => bad_date(cx),
        }
    }

    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let value = Input::new(&self.value).w_full().bg(field_fill(cx));
        let content = body(dark)
            .child(row("Weight (kg):", value))
            .child(row("Date:", self.date.clone()))
            .child(buttons().child(cancel_button()).child(primary_ok_with(
                "OK",
                cx.listener(|this, _, window, cx| this.accept(window, cx)),
            )));
        let on_key = form_key(Self::accept, cx);
        let focus = self.focus.clone();
        dialog_shell("Edit weight", content, 400., &focus, on_key, window, cx)
    }
}

pub(super) fn edit_weight(
    cx: &mut App,
    dark: bool,
    current: &WeightRow,
    then: impl FnOnce(&mut App, f64, String) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let current = current.clone();
    let build = move |focus, window: &mut Window, cx: &mut Context<WeightView>| {
        let value = line_input(&super::plan::number(current.value), "", window, cx);
        value.update(cx, |input, cx| input.focus(window, cx));
        accept_on_enter(&[&value], WeightView::accept, window, cx);
        WeightView {
            value,
            date: date_field(&current.date, window, cx),
            focus,
            tx,
        }
    };
    open_dialog_with(cx, dark, "Edit weight", 520., 220., build);
    wait_result(cx, rx, |cx, answer: Option<(f64, String)>| {
        if let Some((value, date)) = answer {
            then(cx, value, date);
        }
    });
}

// Type of an exercise

#[derive(Clone)]
pub(super) struct TypeDraft {
    pub exercise: String,
    pub name: String,
    pub local: String,
    pub modifier: f64,
}

struct TypeView {
    title: &'static str,
    names: Vec<String>,
    exercise: Choice,
    /// An existing type stays with its exercise.
    fixed: bool,
    name: Entity<InputState>,
    local: Entity<InputState>,
    modifier: Entity<InputState>,
    /// Types that exist, to refuse duplicates.
    taken: Vec<(String, String)>,
    busy: bool,
    root: PathBuf,
    focus: FocusHandle,
    tx: Sender<TypeDraft>,
}
dialog_view!(TypeView);

impl TypeView {
    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dark = Theme::global(cx).is_dark();
        let text = |input: &Entity<InputState>| input.read(cx).value().trim().to_string();
        let exercise = self.names.get(chosen(&self.exercise, cx)).cloned();
        let name = capitalize_first(&text(&self.name));
        let local = capitalize_first(&text(&self.local));
        let modifier = text(&self.modifier).replace(',', ".").parse::<f64>();
        let modifier = modifier.unwrap_or(1.).clamp(0.1, 10.);
        let Some(exercise) = exercise else {
            return open_message(cx, dark, "Validation Error", "Select an exercise");
        };
        if name.is_empty() {
            return open_message(cx, dark, "Validation Error", "Enter type name");
        }
        let same = |item: &(String, String)| {
            item.0 == exercise && item.1.to_lowercase() == name.to_lowercase()
        };
        if self.taken.iter().any(same) {
            let text = format!("Exercise type '{name}' already exists for '{exercise}'");
            return open_message(cx, dark, "Validation Error", &text);
        }
        let draft = TypeDraft {
            exercise,
            name,
            local,
            modifier,
        };
        finish(&self.tx, draft, window);
    }

    /// English to the local language, or back when there is no English name yet.
    fn translate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value().trim().to_string();
        let local = self.local.read(cx).value().trim().to_string();
        if name.is_empty() && local.is_empty() {
            let dark = Theme::global(cx).is_dark();
            return open_message(cx, dark, "Validation Error", "Enter type name");
        }
        let to_local = !name.is_empty();
        let source = if to_local { name } else { local };
        self.busy = true;
        cx.notify();
        let (view, handle) = (cx.weak_entity(), window.window_handle());
        let root = self.root.clone();
        let job = move || translate_name(&root, &source, to_local);
        ask_ai_done(
            cx,
            "Translating…",
            "Translate",
            job,
            move |cx, text: Option<String>| {
                let _ = handle.update(cx, |_, window, cx| {
                    let _ = view.update(cx, |this, cx| {
                        this.busy = false;
                        let input = if to_local { &this.local } else { &this.name };
                        if let Some(text) = text.filter(|text| !text.is_empty()) {
                            input.update(cx, |input, cx| {
                                input.set_value(capitalize_first(&text), window, cx);
                            });
                        }
                        cx.notify();
                    });
                });
            },
        );
    }

    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let p = Palette::from_dark(dark);
        let fill = field_fill(cx);
        let modifier = spin_field(
            "fit-type-modifier",
            &self.modifier,
            Spin::new(0.1, 1).min(0.1),
            &p,
            cx,
        );
        let translate = Button::new("fit-type-translate")
            .icon(LucideIcon::Languages)
            .tooltip("Translate English → local, or local → English when Type is empty")
            .disabled(self.busy)
            .on_click(cx.listener(|this, _, window, cx| this.translate(window, cx)));
        let local = h_flex()
            .w_full()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Input::new(&self.local).w_full().bg(fill)),
            )
            .child(translate);
        let exercise = Select::new(&self.exercise).bg(fill).disabled(self.fixed);
        let content = body(dark)
            .child(row("Exercise:", exercise))
            .child(row("Type:", Input::new(&self.name).w_full().bg(fill)))
            .child(row("Local:", local))
            .child(row("Calories modifier:", div().w(px(120.)).child(modifier)))
            .child(buttons().child(cancel_button()).child(primary_ok_with(
                "OK",
                cx.listener(|this, _, window, cx| this.accept(window, cx)),
            )));
        let on_key = form_key(Self::accept, cx);
        let focus = self.focus.clone();
        dialog_shell(self.title, content, 480., &focus, on_key, window, cx)
    }
}

/// `ask_ai` that also reports a failure, so the form can be used again.
pub(super) fn ask_ai_done(
    cx: &mut App,
    toast: &str,
    title: &str,
    job: impl FnOnce() -> anyhow::Result<String> + Send + 'static,
    then: impl FnOnce(&mut App, Option<String>) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let done = tx.clone();
    wait_result(cx, rx, then);
    // The error leaves the channel closed, which gives `None`.
    drop(tx);
    ask_ai(cx, toast, title, job, move |_, text| {
        let _ = done.send(text);
    });
}

/// One translated name.
pub(super) fn translate_name(
    root: &std::path::Path,
    name: &str,
    to_local: bool,
) -> anyhow::Result<String> {
    let language = crate::ai::local_language_name(&crate::ai::local_language_code(root));
    let key = if to_local {
        "fitness_name_translate_local"
    } else {
        "fitness_name_translate_from_local"
    };
    let source = if to_local { "NAME" } else { "NAME_LOCAL" };
    let vars = [(source, name), ("LOCAL_LANGUAGE", language)];
    let prompt = crate::ai::build_prompt(root, key, &vars)?;
    let answer = crate::ai::ask(root, &prompt, &[], None)?;
    let line = answer.lines().map(str::trim).find(|line| !line.is_empty());
    Ok(line
        .unwrap_or_default()
        .trim_matches(['"', '«', '»', '`'])
        .to_string())
}

/// Add a type, or change `current`.
pub(super) fn edit_type(
    cx: &mut App,
    dark: bool,
    root: PathBuf,
    catalog: &Catalog,
    exercise: Option<&str>,
    current: Option<&ExerciseType>,
    then: impl FnOnce(&mut App, TypeDraft) + 'static,
) {
    let mut names: Vec<String> = catalog
        .exercises
        .iter()
        .map(|item| item.name.clone())
        .collect();
    names.sort_by_key(|name| name.to_lowercase());
    if names.is_empty() {
        return open_message(cx, dark, "Error", "No exercises available");
    }
    let title = if current.is_some() {
        "Edit Exercise Type"
    } else {
        "Add New Exercise Type"
    };
    let wanted = current.map(|item| item.exercise_name.as_str()).or(exercise);
    let index = names
        .iter()
        .position(|name| Some(name.as_str()) == wanted)
        .unwrap_or(0);
    let taken = catalog
        .types
        .iter()
        .filter(|item| current.is_none_or(|current| current.id != item.id))
        .map(|item| (item.exercise_name.clone(), item.name.clone()))
        .collect();
    let current = current.cloned();
    let (tx, rx) = std::sync::mpsc::channel();
    let build = move |focus, window: &mut Window, cx: &mut Context<TypeView>| {
        let (name, local, modifier) = match &current {
            Some(item) => (
                item.name.as_str(),
                item.name_local.as_str(),
                item.calories_modifier,
            ),
            None => ("", "", 1.),
        };
        let name = line_input(name, "English type name", window, cx);
        let local = line_input(local, "Local name", window, cx);
        let modifier = line_input(&format!("{modifier:.1}"), "", window, cx);
        name.update(cx, |input, cx| input.focus(window, cx));
        accept_on_enter(&[&name, &local, &modifier], TypeView::accept, window, cx);
        TypeView {
            title,
            exercise: choice(names.clone(), index, window, cx),
            names,
            fixed: current.is_some(),
            name,
            local,
            modifier,
            taken,
            busy: false,
            root,
            focus,
            tx,
        }
    };
    open_dialog_with(cx, dark, title, 480., 300., build);
    wait_result(cx, rx, |cx, answer| {
        if let Some(answer) = answer {
            then(cx, answer);
        }
    });
}
