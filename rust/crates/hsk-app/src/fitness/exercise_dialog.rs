//! Add/Edit exercise dialog with dumbbells, media, and Fill with AI.

use std::path::{Path, PathBuf};

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::db::Exercise;
use super::images::{fitness_img_dir, save_exercise_media};
use crate::identity_menu::{div, h_flex, v_flex};

/// Values collected from the exercise dialog.
#[derive(Clone, Debug)]
pub struct ExerciseDraft {
    pub name: String,
    pub name_local: String,
    pub unit: String,
    pub calories_per_unit: f64,
    pub type_required: bool,
    pub favorite: bool,
    pub dumbbells: bool,
    pub media_path: String,
}

struct ExerciseDialogView {
    title: String,
    name: Entity<InputState>,
    local: Entity<InputState>,
    unit: Entity<InputState>,
    calories: Entity<InputState>,
    media: Entity<InputState>,
    type_required: bool,
    favorite: bool,
    dumbbells: bool,
    fill_busy: bool,
    status: String,
    project_root: PathBuf,
    tx: std::sync::mpsc::Sender<Option<ExerciseDraft>>,
}

impl Render for ExerciseDialogView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl ExerciseDialogView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tx_ok = self.tx.clone();
        let tx_cancel = self.tx.clone();
        let name = self.name.clone();
        let local = self.local.clone();
        let unit = self.unit.clone();
        let calories = self.calories.clone();
        let media = self.media.clone();
        let type_required = self.type_required;
        let favorite = self.favorite;
        let dumbbells = self.dumbbells;
        let content = v_flex()
            .child(crate::dialog_chrome::title_bar(
                self.title.clone(),
                window,
                cx,
            ))
            .child(
                v_flex()
                    .id("fit-ex-dialog-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .gap_2()
                    .p_3()
                    .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                        if let Some(path) = paths.paths().first() {
                            this.media.update(cx, |input, cx| {
                                input.set_value(path.display().to_string(), window, cx);
                            });
                            cx.notify();
                        }
                    }))
                    .child(field("Name", &self.name, cx))
                    .child(field("Local", &self.local, cx))
                    .child(field("Unit", &self.unit, cx))
                    .child(field("Calories per unit", &self.calories, cx))
                    .child(
                        Checkbox::new("fit-ex-type-required")
                            .label("Type required")
                            .checked(self.type_required)
                            .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                this.type_required = *checked;
                                cx.notify();
                            })),
                    )
                    .child(
                        Checkbox::new("fit-ex-favorite")
                            .label("Favorite")
                            .checked(self.favorite)
                            .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                this.favorite = *checked;
                                cx.notify();
                            })),
                    )
                    .child(
                        Checkbox::new("fit-ex-dumbbells")
                            .label("Dumbbells")
                            .checked(self.dumbbells)
                            .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                this.dumbbells = *checked;
                                if *checked {
                                    this.type_required = true;
                                }
                                cx.notify();
                            })),
                    )
                    .child(field(
                        "Media (drop a video or image, or paste a path)",
                        &self.media,
                        cx,
                    ))
                    .child(
                        Button::new("fit-ex-fill-ai")
                            .icon(LucideIcon::Sparkles)
                            .label(if self.fill_busy {
                                "Filling…"
                            } else {
                                "Fill with AI"
                            })
                            .tooltip("Fill English/local names, unit, and calories from the entered name or media filename")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.fill_with_ai(window, cx);
                            })),
                    )
                    .when(!self.status.is_empty(), |el| {
                        el.child(div().text_sm().child(self.status.clone()))
                    }),
            )
            .child(
                h_flex()
                    .gap_2()
                    .p_3()
                    .justify_end()
                    .child(
                        Button::new("fit-ex-cancel")
                            .icon(LucideIcon::X)
                            .label("Cancel")
                            .on_click(move |_, window, _| {
                                let _ = tx_cancel.send(None);
                                window.remove_window();
                            }),
                    )
                    .child(
                        Button::new("fit-ex-ok")
                            .primary()
                            .icon(LucideIcon::CircleCheck)
                            .label("OK")
                            .on_click(move |_, window, cx| {
                                let draft = ExerciseDraft {
                                    name: name.read(cx).value().to_string(),
                                    name_local: local.read(cx).value().to_string(),
                                    unit: unit.read(cx).value().to_string(),
                                    calories_per_unit: calories
                                        .read(cx)
                                        .value()
                                        .trim()
                                        .replace(',', ".")
                                        .parse()
                                        .unwrap_or(0.0),
                                    type_required: type_required || dumbbells,
                                    favorite,
                                    dumbbells,
                                    media_path: media.read(cx).value().to_string(),
                                };
                                let _ = tx_ok.send(Some(draft));
                                window.remove_window();
                            }),
                    ),
            );
        crate::dialog_chrome::fit_height(content, 720., window, cx).into_any_element()
    }

    fn fill_with_ai(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if self.fill_busy {
            return;
        }
        let name = self.name.read(cx).value().to_string();
        let local = self.local.read(cx).value().to_string();
        let media = self.media.read(cx).value().to_string();
        let media_filename = Path::new(media.trim())
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("")
            .to_string();
        if name.trim().is_empty() && local.trim().is_empty() && media_filename.is_empty() {
            self.status = "Enter English name, local name, or attach a media file first".into();
            cx.notify();
            return;
        }
        let root = self.project_root.clone();
        let language =
            crate::ai::local_language_name(&crate::ai::local_language_code(&root)).to_string();
        self.fill_busy = true;
        self.status = "Filling exercise with AI…".into();
        cx.notify();
        let (cancel, toast) = crate::toast::begin_http(cx, "Filling exercise with AI…");
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let outcome = {
                        let prompt = crate::ai::build_prompt(
                            &root,
                            "fitness_exercise_fill",
                            &[
                                ("NAME", name.trim()),
                                ("NAME_LOCAL", local.trim()),
                                ("MEDIA_FILENAME", &media_filename),
                                ("LOCAL_LANGUAGE", &language),
                            ],
                        )?;
                        crate::ai::ask(&root, &prompt, &[], None)
                    };
                    crate::job_cancel::clear();
                    outcome
                })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.fill_busy = false;
                if crate::toast::finish_http(cx, toast, &cancel) {
                    this.status = "Cancelled".into();
                    cx.notify();
                    return;
                }
                match outcome {
                    Ok(text) => {
                        if let Some((filled_name, filled_local, unit, kcal)) =
                            parse_exercise_fill(&text)
                        {
                            this.name.update(cx, |input, cx| {
                                input.set_value(filled_name, window, cx);
                            });
                            this.local.update(cx, |input, cx| {
                                input.set_value(filled_local, window, cx);
                            });
                            this.unit.update(cx, |input, cx| {
                                input.set_value(unit, window, cx);
                            });
                            this.calories.update(cx, |input, cx| {
                                input.set_value(format!("{kcal}"), window, cx);
                            });
                            this.status = "Filled exercise fields".into();
                        } else {
                            this.status = "AI returned an invalid exercise fill response".into();
                        }
                    }
                    Err(err) => this.status = format!("Fill with AI failed: {err:#}"),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

fn field(label: &str, input: &Entity<InputState>, cx: &App) -> impl IntoElement {
    v_flex()
        .gap_1()
        .child(div().text_sm().child(label.to_string()))
        .child(
            Input::new(input)
                .w_full()
                .bg(crate::field_chrome::field_fill(cx)),
        )
}

/// Parse a TSV fill row: Name, NameLocal, Unit, CaloriesPerUnit.
pub fn parse_exercise_fill(text: &str) -> Option<(String, String, String, f64)> {
    let row = crate::ai::tsv_rows(text).into_iter().next()?;
    if row.len() < 4 {
        return None;
    }
    let name = row[0].trim().to_string();
    let local = row[1].trim().to_string();
    let unit = row[2].trim().to_string();
    let kcal = row[3].trim().replace(',', ".").parse::<f64>().ok()?;
    if name.is_empty() || unit.is_empty() || kcal < 0.0 {
        return None;
    }
    Some((name, local, unit, kcal))
}

/// Open the exercise dialog. Cancel sends nothing to `then`.
pub fn prompt_exercise(
    cx: &mut App,
    dark: bool,
    title: &str,
    existing: Option<&Exercise>,
    dumbbells: bool,
    media_path: String,
    project_root: PathBuf,
    then: impl FnOnce(&mut App, ExerciseDraft) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let title_owned = title.to_string();
    let bounds = Bounds::centered(None, size(px(480.), px(640.)), cx);
    let window_title = title_owned.clone();
    let name = existing.map(|item| item.name.clone()).unwrap_or_default();
    let local = existing
        .map(|item| item.name_local.clone())
        .unwrap_or_default();
    let unit = existing
        .map(|item| item.unit.clone())
        .unwrap_or_else(|| "times".into());
    let calories = existing
        .map(|item| format!("{}", item.calories_per_unit))
        .unwrap_or_else(|| "0".into());
    let type_required = existing.is_some_and(|item| item.is_type_required);
    let favorite = existing.is_some_and(|item| item.is_favorite);
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::window_options(bounds, window_title.clone()),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, &window_title);
            Theme::change(
                if dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                },
                None,
                cx,
            );
            crate::fonts::apply_ui_font(cx);
            cx.new(|cx| ExerciseDialogView {
                title: title_owned,
                name: cx.new(|cx| InputState::new(window, cx).default_value(name)),
                local: cx.new(|cx| InputState::new(window, cx).default_value(local)),
                unit: cx.new(|cx| InputState::new(window, cx).default_value(unit)),
                calories: cx.new(|cx| InputState::new(window, cx).default_value(calories)),
                media: cx.new(|cx| InputState::new(window, cx).default_value(media_path)),
                type_required,
                favorite,
                dumbbells,
                fill_busy: false,
                status: String::new(),
                project_root,
                tx,
            })
        },
    );
    cx.spawn(async move |cx| {
        let answer = cx
            .background_executor()
            .spawn(async move { rx.recv().ok().flatten() })
            .await;
        if let Some(draft) = answer {
            let _ = cx.update(|cx| then(cx, draft));
        }
    })
    .detach();
}

/// Existing UI AVIF path for an exercise, if present.
pub fn existing_media_path(db_path: &Path, name: &str) -> String {
    let path = fitness_img_dir(db_path).join(format!("{name}.avif"));
    if path.is_file() {
        path.display().to_string()
    } else {
        String::new()
    }
}

/// Copy or convert dropped media into `fitness_img/{name}.avif`.
pub fn save_draft_media(
    draft: &ExerciseDraft,
    db_path: &Path,
    project_root: &Path,
) -> Result<(), String> {
    let source = draft.media_path.trim();
    if source.is_empty() {
        return Ok(());
    }
    let path = Path::new(source);
    if !path.is_file() {
        return Err(format!("Media file not found: {source}"));
    }
    save_exercise_media(
        path,
        draft.name.trim(),
        &fitness_img_dir(db_path),
        project_root,
    )
}

#[cfg(test)]
mod tests {
    use super::parse_exercise_fill;

    #[test]
    fn parse_exercise_fill_reads_tsv() {
        let parsed = parse_exercise_fill("Push-ups\tОтжимания\ttimes\t0.4\n").unwrap();
        assert_eq!(parsed.0, "Push-ups");
        assert_eq!(parsed.2, "times");
        assert!((parsed.3 - 0.4).abs() < f64::EPSILON);
    }
}
