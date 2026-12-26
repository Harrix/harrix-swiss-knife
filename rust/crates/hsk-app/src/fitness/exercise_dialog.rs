//! Dialog of an exercise: names, unit, calories, media, and filling with AI.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::theme::Theme;
use gpui_kit::component::Disableable as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::db::Exercise;
use super::forms::ask_ai_done;
use super::images::{ensure_thumb, is_media, thumb_key, ThumbCache, MEDIA_FILTERS};
use crate::dialog_parts::{
    dialog_shell, muted_text, open_dialog_with, open_message, primary_ok_with, DialogKey,
};
use crate::field_chrome::field_fill;
use crate::finance::forms::{
    accept_on_enter, body, buttons, cancel_button, capitalize_first, dialog_view, form_key,
    line_input, row,
};
use crate::finance::{spin_field, Palette, Spin};
use crate::identity_menu::{div, h_flex, v_flex};

/// Largest number of calories the field takes.
const MAX_CALORIES: f64 = 999.9;

/// Values collected from the dialog.
#[derive(Clone, Debug)]
pub(super) struct ExerciseDraft {
    pub name: String,
    pub name_local: String,
    pub unit: String,
    pub calories_per_unit: f64,
    pub type_required: bool,
    pub dumbbells: bool,
    pub media: Option<PathBuf>,
}

/// What the dialog starts with.
pub(super) struct Request {
    /// Exercise to edit; without it a new one is added.
    pub existing: Option<Exercise>,
    pub media: Option<PathBuf>,
    pub root: PathBuf,
    pub img_dir: PathBuf,
    /// English and local names of the other exercises.
    pub taken: Vec<(String, String)>,
}

type Save = Rc<dyn Fn(&mut App, ExerciseDraft)>;

struct ExerciseView {
    editing: bool,
    name: Entity<InputState>,
    local: Entity<InputState>,
    unit: Entity<InputState>,
    calories: Entity<InputState>,
    type_required: bool,
    dumbbells: bool,
    media: Option<PathBuf>,
    /// The local name was checked and is free.
    is_free: bool,
    busy: bool,
    root: PathBuf,
    img_dir: PathBuf,
    taken: Vec<(String, String)>,
    save: Save,
    focus: FocusHandle,
}
dialog_view!(ExerciseView);

fn has_cyrillic(text: &str) -> bool {
    text.chars().any(|ch| ('\u{400}'..='\u{4ff}').contains(&ch))
}

/// Exercise with the same English or local name.
fn find_taken(taken: &[(String, String)], name: &str, local: &str) -> Option<(String, String)> {
    let same = |a: &str, b: &str| {
        let (a, b) = (a.trim().to_lowercase(), b.trim().to_lowercase());
        !a.is_empty() && a == b
    };
    taken
        .iter()
        .find(|item| same(&item.0, name) || same(&item.1, local))
        .cloned()
}

/// Answer of the AI: Name, NameLocal, Unit, CaloriesPerUnit.
fn parse_fill(text: &str) -> Option<(String, String, String, f64)> {
    let cells = crate::ai::tsv_rows(text).into_iter().next()?;
    let [name, local, unit, calories] = cells.as_slice() else {
        return None;
    };
    let calories: f64 = calories.trim().replace(',', ".").parse().ok()?;
    if name.trim().is_empty() || unit.trim().is_empty() || calories < 0. {
        return None;
    }
    let [name, local, unit] = [name, local, unit].map(|text| text.trim().to_string());
    Some((name, local, unit, calories))
}

impl ExerciseView {
    fn text(input: &Entity<InputState>, cx: &App) -> String {
        input.read(cx).value().trim().to_string()
    }

    fn set(input: &Entity<InputState>, text: String, window: &mut Window, cx: &mut App) {
        input.update(cx, |input, cx| input.set_value(text, window, cx));
    }

    /// A local name typed in the English field goes to its own field.
    fn move_cyrillic(&mut self, focus: bool, window: &mut Window, cx: &mut Context<Self>) {
        let name = Self::text(&self.name, cx);
        if self.editing || !has_cyrillic(&name) || !Self::text(&self.local, cx).is_empty() {
            return;
        }
        Self::set(&self.local, name, window, cx);
        Self::set(&self.name, String::new(), window, cx);
        if focus {
            self.local.update(cx, |input, cx| {
                input.focus(window, cx);
                let end = input.value().len();
                input.set_selected_range(end..end, cx);
            });
        }
    }

    fn check_local(&mut self, cx: &mut Context<Self>) {
        let dark = Theme::global(cx).is_dark();
        let local = capitalize_first(&Self::text(&self.local, cx));
        if local.is_empty() {
            return open_message(cx, dark, "Validation Error", "Enter local name");
        }
        match find_taken(&self.taken, "", &local) {
            Some(found) => self.show_taken(found, cx),
            None => self.is_free = true,
        }
        cx.notify();
    }

    fn show_taken(&self, (name, local): (String, String), cx: &mut App) {
        show_taken(cx, &self.img_dir, name, local);
    }

    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.finish(false, window, cx);
    }

    fn finish(&mut self, again: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.move_cyrillic(false, window, cx);
        let dark = Theme::global(cx).is_dark();
        let name = capitalize_first(&Self::text(&self.name, cx));
        let local = capitalize_first(&Self::text(&self.local, cx));
        let can_fill = !self.editing && !local.is_empty() && self.media.is_some();
        if name.is_empty() && !can_fill {
            let text = if self.editing {
                "Enter exercise name"
            } else {
                "Enter English name, or add both local name and media so OK can fill the rest with AI"
            };
            return open_message(cx, dark, "Validation Error", text);
        }
        if let Some(found) = find_taken(&self.taken, &name, &local) {
            return self.show_taken(found, cx);
        }
        if name.is_empty() {
            return self.fill(Some(again), window, cx);
        }
        let calories = Self::text(&self.calories, cx).replace(',', ".");
        let draft = ExerciseDraft {
            name: name.clone(),
            name_local: local.clone(),
            unit: Self::text(&self.unit, cx),
            calories_per_unit: calories.parse().unwrap_or(0_f64).clamp(0., MAX_CALORIES),
            type_required: self.type_required || self.dumbbells,
            dumbbells: self.dumbbells,
            media: self.media.take(),
        };
        let save = self.save.clone();
        cx.defer(move |cx| save(cx, draft));
        if !again {
            return window.remove_window();
        }
        self.taken.push((name, local));
        for input in [&self.name, &self.local, &self.unit] {
            Self::set(input, String::new(), window, cx);
        }
        Self::set(&self.calories, "0.0".into(), window, cx);
        self.type_required = false;
        self.dumbbells = false;
        self.is_free = false;
        self.name.update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    /// Fill the fields with AI, and save after that when `then_save` is set.
    fn fill(&mut self, then_save: Option<bool>, window: &mut Window, cx: &mut Context<Self>) {
        let name = Self::text(&self.name, cx);
        let local = Self::text(&self.local, cx);
        let file = self
            .media
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if name.is_empty() && local.is_empty() && file.is_empty() {
            let dark = Theme::global(cx).is_dark();
            let text = "Enter English name, local name, or attach a media file first";
            return open_message(cx, dark, "Fill with AI", text);
        }
        self.busy = true;
        cx.notify();
        let root = self.root.clone();
        let job = move || {
            let language = crate::ai::local_language_name(&crate::ai::local_language_code(&root));
            let vars = [
                ("NAME", name.as_str()),
                ("NAME_LOCAL", &local),
                ("MEDIA_FILENAME", &file),
                ("LOCAL_LANGUAGE", language),
            ];
            let prompt = crate::ai::build_prompt(&root, "fitness_exercise_fill", &vars)?;
            let answer = crate::ai::ask(&root, &prompt, &[], None)?;
            if parse_fill(&answer).is_none() {
                anyhow::bail!("AI returned an invalid exercise fill response:\n{answer}");
            }
            Ok(answer)
        };
        let (view, handle) = (cx.weak_entity(), window.window_handle());
        let toast = "Filling exercise with AI…";
        ask_ai_done(cx, toast, "Fill with AI", job, move |cx, answer| {
            let _ = handle.update(cx, |_, window, cx| {
                let _ = view.update(cx, |this, cx| {
                    this.busy = false;
                    cx.notify();
                    let Some(filled) = answer.as_deref().and_then(parse_fill) else {
                        return;
                    };
                    let (name, local, unit, calories) = filled;
                    Self::set(&this.name, name, window, cx);
                    Self::set(&this.local, local, window, cx);
                    Self::set(&this.unit, unit, window, cx);
                    Self::set(&this.calories, format!("{calories:.1}"), window, cx);
                    if let Some(again) = then_save {
                        this.finish(again, window, cx);
                    }
                });
            });
        });
    }

    fn attach(&mut self, path: Option<&PathBuf>, cx: &mut Context<Self>) {
        let Some(path) = path else {
            return;
        };
        if is_media(path) {
            self.media = Some(path.clone());
        } else {
            let dark = Theme::global(cx).is_dark();
            let text = format!("Unsupported media type: {}", path.display());
            open_message(cx, dark, "Error", &text);
        }
        cx.notify();
    }

    fn browse(&mut self, cx: &mut Context<Self>) {
        let request = crate::path_picker::PathRequest {
            title: "Select exercise media".into(),
            filters: MEDIA_FILTERS,
            from_dialog: true,
            ..Default::default()
        };
        let view = cx.weak_entity();
        crate::path_picker::ask_paths(cx, request, move |cx, paths| {
            let _ = view.update(cx, |this, cx| this.attach(paths.first(), cx));
        });
    }

    fn drop_zone(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let accent = p.accent;
        let text = match &self.media {
            Some(path) => path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
            None if self.editing => {
                "Optional: drag and drop new video/image to replace media".into()
            }
            None => "Drag and drop video/image (mp4, avif, gif, png, jpeg…)".into(),
        };
        h_flex()
            .id("fit-exercise-media")
            .w_full()
            .h(px(84.))
            .flex_shrink_0()
            .px_3()
            .gap_2()
            .items_center()
            .justify_center()
            .rounded_md()
            .border_1()
            .border_dashed()
            .border_color(p.border)
            .bg(p.tile_bg)
            .cursor_pointer()
            .drag_over::<ExternalPaths>(move |style, _, _, _| style.border_color(accent))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                this.attach(paths.paths().first(), cx);
            }))
            .on_click(cx.listener(|this, _, _, cx| this.browse(cx)))
            .child(
                div()
                    .min_w_0()
                    .text_sm()
                    .text_center()
                    .text_color(if self.media.is_some() {
                        p.text
                    } else {
                        p.text_secondary
                    })
                    .child(text),
            )
            .when(self.media.is_some(), |el| {
                el.child(
                    Button::new("fit-exercise-media-clear")
                        .ghost()
                        .icon(LucideIcon::X)
                        .tooltip("Remove the file")
                        .on_click(cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.media = None;
                            cx.notify();
                        })),
                )
            })
    }

    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let p = Palette::from_dark(dark);
        let fill = field_fill(cx);
        let check = Button::new("fit-exercise-check")
            .icon(if self.is_free {
                LucideIcon::CircleCheck
            } else {
                LucideIcon::Search
            })
            .label("Check")
            .tooltip(if self.is_free {
                "Local name is available"
            } else {
                "Check whether this local name is already used"
            })
            .on_click(cx.listener(|this, _, _, cx| this.check_local(cx)));
        let local = h_flex()
            .w_full()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Input::new(&self.local).w_full().bg(fill)),
            )
            .child(check);
        let calories = spin_field(
            "fit-exercise-calories",
            &self.calories,
            Spin::new(1., 1),
            &p,
            cx,
        );
        let checks = v_flex()
            .flex_shrink_0()
            .gap_2()
            .child(
                Checkbox::new("fit-exercise-required")
                    .label("Type is required")
                    .checked(self.type_required || self.dumbbells)
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.type_required = *checked;
                        cx.notify();
                    })),
            )
            .when(!self.editing, |el| {
                el.child(
                    Checkbox::new("fit-exercise-dumbbells")
                        .label("Dumbbells")
                        .tooltip(
                            "Add all template dumbbell weight types and mark this exercise with 🏋️",
                        )
                        .checked(self.dumbbells)
                        .on_click(cx.listener(|this, checked: &bool, _, cx| {
                            this.dumbbells = *checked;
                            this.type_required |= *checked;
                            cx.notify();
                        })),
                )
            });
        let busy = self.busy;
        let footer = buttons()
            .child(cancel_button())
            .child(
                Button::new("fit-exercise-fill")
                    .icon(LucideIcon::Sparkles)
                    .label("Fill with AI")
                    .tooltip("Fill English/local names, unit, and calories from the entered name or media filename")
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, window, cx| this.fill(None, window, cx))),
            )
            .when(!self.editing, |el| {
                el.child(
                    Button::new("fit-exercise-again")
                        .primary()
                        .icon(LucideIcon::Plus)
                        .label("OK and Add Another")
                        .tooltip("Save this exercise and open Add New Exercise again")
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.finish(true, window, cx);
                        })),
                )
            })
            .child(primary_ok_with(
                "OK",
                cx.listener(|this, _, window, cx| this.accept(window, cx)),
            ));
        let zone = self.drop_zone(&p, cx).into_any_element();
        let content = body(dark)
            .child(row("Name:", Input::new(&self.name).w_full().bg(fill)))
            .child(row("Local:", local))
            .child(row("Unit:", Input::new(&self.unit).w_full().bg(fill)))
            .child(row("Calories per unit:", div().w(px(140.)).child(calories)))
            .child(checks)
            .child(zone)
            .child(footer);
        let on_key = form_key(Self::accept, cx);
        let focus = self.focus.clone();
        dialog_shell(
            dialog_title(self.editing),
            content,
            640.,
            &focus,
            on_key,
            window,
            cx,
        )
    }
}

fn dialog_title(editing: bool) -> &'static str {
    if editing {
        "Edit Exercise"
    } else {
        "Add New Exercise"
    }
}

/// Open the dialog. `save` runs for each exercise that is accepted.
pub(super) fn open(
    cx: &mut App,
    dark: bool,
    request: Request,
    save: impl Fn(&mut App, ExerciseDraft) + 'static,
) {
    let editing = request.existing.is_some();
    let title = dialog_title(editing);
    let build = move |focus, window: &mut Window, cx: &mut Context<ExerciseView>| {
        let row = request.existing.as_ref();
        let text = |value: Option<&String>| value.cloned().unwrap_or_default();
        let name = text(row.map(|row| &row.name));
        let local = text(row.map(|row| &row.name_local));
        let unit = text(row.map(|row| &row.unit));
        let calories = row.map_or(0., |row| row.calories_per_unit);
        let name = line_input(&name, "English name", window, cx);
        let local = line_input(&local, "Local name", window, cx);
        let unit = line_input(&unit, "times, kg, m…", window, cx);
        let calories = line_input(&format!("{calories:.1}"), "", window, cx);
        name.update(cx, |input, cx| input.focus(window, cx));
        let fields = [&name, &local, &unit, &calories];
        accept_on_enter(&fields, ExerciseView::accept, window, cx);
        cx.subscribe_in(
            &name,
            window,
            |this: &mut ExerciseView, _, event, window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.move_cyrillic(true, window, cx);
                }
            },
        )
        .detach();
        cx.subscribe(&local, |this: &mut ExerciseView, _, event, cx| {
            if matches!(event, InputEvent::Change) && this.is_free {
                this.is_free = false;
                cx.notify();
            }
        })
        .detach();
        ExerciseView {
            editing,
            name,
            local,
            unit,
            calories,
            type_required: row.is_some_and(|row| row.is_type_required),
            dumbbells: false,
            media: request.media.filter(|path| is_media(path)),
            is_free: false,
            busy: false,
            root: request.root,
            img_dir: request.img_dir,
            taken: request.taken,
            save: Rc::new(save),
            focus,
        }
    };
    open_dialog_with(cx, dark, title, 560., 440., build);
}

// The name is taken

struct TakenView {
    name: String,
    local: String,
    picture: Option<std::sync::Arc<RenderImage>>,
    focus: FocusHandle,
}
dialog_view!(TakenView);

impl TakenView {
    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let p = Palette::from_dark(dark);
        let or_dash = |text: &str| {
            if text.trim().is_empty() {
                "—".to_string()
            } else {
                text.trim().to_string()
            }
        };
        let picture = match self.picture.clone() {
            Some(picture) => img(picture)
                .w(px(240.))
                .h(px(240.))
                .object_fit(ObjectFit::Contain)
                .into_any_element(),
            None => div()
                .text_sm()
                .text_color(muted_text(dark))
                .child("No media")
                .into_any_element(),
        };
        let content = body(dark)
            .text_sm()
            .child("An exercise with this name already exists.")
            .child(
                h_flex().w_full().justify_center().child(
                    div()
                        .w(px(240.))
                        .h(px(240.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_lg()
                        .bg(p.tile_bg)
                        .overflow_hidden()
                        .child(picture),
                ),
            )
            .child(format!("English: {}", or_dash(&self.name)))
            .child(format!("Local: {}", or_dash(&self.local)))
            .child(buttons().child(primary_ok_with("OK", |_, window, _| window.remove_window())));
        let focus = self.focus.clone();
        dialog_shell(
            "Exercise already exists",
            content,
            520.,
            &focus,
            |key, window, _| {
                if !matches!(key, DialogKey::Move(_)) {
                    window.remove_window();
                }
            },
            window,
            cx,
        )
    }
}

fn show_taken(cx: &mut App, img_dir: &Path, name: String, local: String) {
    let dark = Theme::global(cx).is_dark();
    let mut cache = ThumbCache::default();
    ensure_thumb(&mut cache, img_dir, &name, true);
    let picture = cache.get(&thumb_key(&name, true)).cloned();
    let title = "Exercise already exists";
    open_dialog_with(cx, dark, title, 420., 440., move |focus, _, _| TakenView {
        name,
        local,
        picture,
        focus,
    });
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn fill_answer_has_four_columns() {
        let parsed = parse_fill("Push-ups\tОтжимания\ttimes\t0,4\n").unwrap();
        assert_eq!(parsed.0, "Push-ups");
        assert_eq!(parsed.2, "times");
        assert!((parsed.3 - 0.4).abs() < f64::EPSILON);
        assert!(parse_fill("Push-ups\tОтжимания\ttimes").is_none());
        assert!(parse_fill("Push-ups\t\t\t1").is_none());
    }

    #[test]
    fn taken_names_ignore_case_and_blanks() {
        let taken = [
            ("Squat".to_string(), "Присед".to_string()),
            ("Plank".into(), String::new()),
        ];
        assert_eq!(find_taken(&taken, "squat ", "").unwrap().0, "Squat");
        assert_eq!(find_taken(&taken, "", "присед").unwrap().0, "Squat");
        assert!(find_taken(&taken, "Lunge", "").is_none());
        assert!(has_cyrillic("Жим") && !has_cyrillic("Press"));
    }
}
