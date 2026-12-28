//! Choice of exercises by pictures.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Disableable as _, Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::*;
use crate::identity_menu::{div, h_flex, v_flex};

const PICKER_PREVIEW: f32 = 140.;
const PICKER_TILE_W: f32 = 156.;
const PICKER_TILE_H: f32 = 214.;
const PICKER_GAP: f32 = 12.;

pub(super) struct ExercisePicker {
    multi: bool,
    names: Vec<String>,
    selected: Vec<String>,
    hover: Option<String>,
    filter: Entity<InputState>,
    list: ListState,
}

impl FitnessView {
    pub(super) fn request_exercise_picker(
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

    pub(super) fn open_exercise_picker(
        &mut self,
        multi: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if multi && self.workouts.selected.is_none() {
            return self.message("Error", "Select a workout first", cx);
        }
        let names = self
            .db
            .as_ref()
            .and_then(|db| db.exercises_by_frequency(500).ok())
            .unwrap_or_default();
        if names.is_empty() {
            return self.message("Error", "No exercises are available to select.", cx);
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

    pub(super) fn close_exercise_picker(&mut self, cx: &mut Context<Self>) {
        self.exercise_picker = None;
        self._picker_filter = None;
        cx.notify();
    }

    pub(super) fn picker_filtered_names(&self, cx: &App) -> Vec<String> {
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
                    .catalog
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

    pub(super) fn picker_click(&mut self, name: String, cx: &mut Context<Self>) {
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

    pub(super) fn picker_activate(
        &mut self,
        name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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

    pub(super) fn accept_exercise_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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

    pub(super) fn render_exercise_picker(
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

    pub(super) fn picker_row(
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

    pub(super) fn picker_tile(
        &self,
        name: &str,
        selected: &[String],
        hover: Option<&str>,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let is_selected = selected.iter().any(|item| item == name);
        let local = self
            .catalog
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
}
