//! Text field with a list of known values that filters while typing.

use std::ops::Range;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::input::{Enter, Escape, MoveDown, MoveUp};
use gpui_kit::base::ElementExt as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::theme::Theme;
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::dialog_parts::{main_text, muted_text, step_index};
use crate::identity_menu::{div, v_flex};

const ROW_HEIGHT: f32 = 30.;
const VISIBLE_ROWS: usize = 9;

pub enum FieldEvent {
    Changed,
    /// Enter that did not pick a row of a list.
    Enter,
}

pub struct ComboField {
    input: Entity<InputState>,
    options: Vec<String>,
    matches: Vec<String>,
    selected: Option<usize>,
    open: bool,
    bounds: Bounds<Pixels>,
    scroll: UniformListScrollHandle,
}

impl EventEmitter<FieldEvent> for ComboField {}

impl ComboField {
    pub fn new(
        options: Vec<String>,
        placeholder: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        cx.subscribe(&input, |this, input, event, cx| match event {
            InputEvent::Change => {
                let text = input.read(cx).value().to_string();
                this.show(&text, cx);
                cx.emit(FieldEvent::Changed);
            }
            InputEvent::PressEnter { .. } => cx.emit(FieldEvent::Enter),
            InputEvent::Blur => this.close(cx),
            InputEvent::Focus => {}
        })
        .detach();
        Self {
            input,
            options,
            matches: Vec::new(),
            selected: None,
            open: false,
            bounds: Bounds::default(),
            scroll: UniformListScrollHandle::new(),
        }
    }

    pub fn text(&self, cx: &App) -> String {
        self.input.read(cx).value().trim().to_string()
    }

    pub fn set_text(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let text = text.to_string();
        self.input
            .update(cx, |input, cx| input.set_value(text, window, cx));
        self.close(cx);
    }

    pub fn set_options(&mut self, options: Vec<String>) {
        self.options = options;
    }

    pub fn input_focus(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }

    fn show(&mut self, text: &str, cx: &mut Context<Self>) {
        self.matches = matching(&self.options, text);
        self.selected = None;
        self.open = !self.matches.is_empty();
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        cx.notify();
    }

    fn step(&mut self, step: isize, cx: &mut Context<Self>) {
        if !self.open {
            self.show("", cx);
            return;
        }
        let index = match self.selected {
            Some(index) => step_index(index, step, self.matches.len()),
            None => 0,
        };
        self.selected = Some(index);
        self.scroll.scroll_to_item(index, ScrollStrategy::Center);
        cx.notify();
    }

    fn pick(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = self.matches.get(index).cloned() {
            self.set_text(&text, window, cx);
            cx.emit(FieldEvent::Changed);
        }
    }

    fn popup(&self, dark: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = uniform_list(
            "combo-rows",
            self.matches.len(),
            cx.processor(move |this, range: Range<usize>, _, cx| {
                range
                    .map(|index| this.row(index, dark, cx).into_any_element())
                    .collect()
            }),
        )
        .track_scroll(&self.scroll)
        .size_full();
        let height = self.matches.len().min(VISIBLE_ROWS) as f32 * ROW_HEIGHT;
        let position = point(self.bounds.origin.x, self.bounds.bottom() + px(4.));
        deferred(
            anchored()
                .position(position)
                .snap_to_window_with_margin(px(8.))
                .child(
                    v_flex()
                        .id("combo-popup")
                        .occlude()
                        .w(self.bounds.size.width)
                        .p_1()
                        .rounded_md()
                        .border_1()
                        .border_color(if dark {
                            rgb(0x3A_3A_3A)
                        } else {
                            rgb(0xDB_DB_DB)
                        })
                        .bg(crate::caption_chrome::popup_fill(dark))
                        .shadow_lg()
                        .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                            if !this.bounds.contains(&event.position) {
                                this.close(cx);
                            }
                        }))
                        .child(div().w_full().h(px(height)).child(rows)),
                ),
        )
        .with_priority(gpui_kit::base::POPUP_PRIORITY)
    }

    fn row(&self, index: usize, dark: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected == Some(index);
        div()
            .id(("combo-row", index))
            .w_full()
            .h(px(ROW_HEIGHT))
            .px_2()
            .flex()
            .items_center()
            .rounded_md()
            .text_sm()
            .text_color(main_text(dark))
            .cursor_pointer()
            .when(selected, |el| {
                el.bg(if dark {
                    rgb(0x2A_3F_55)
                } else {
                    rgb(0xEA_F1_F8)
                })
            })
            .when(!selected, |el| {
                el.hover(|style| {
                    style.bg(if dark {
                        rgb(0x2A_2A_2A)
                    } else {
                        rgb(0xF3_F7_FB)
                    })
                })
            })
            // The press must not take the focus away from the field.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_click(cx.listener(move |this, _, window, cx| this.pick(index, window, cx)))
            .child(div().w_full().truncate().child(self.matches[index].clone()))
    }
}

impl Render for ComboField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let entity = cx.entity();
        let chevron = div()
            .id("combo-chevron")
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                    this.input_focus(cx).focus(window, cx);
                    if this.open {
                        this.close(cx);
                    } else {
                        this.show("", cx);
                    }
                }),
            )
            .child(
                Icon::new(LucideIcon::ChevronDown)
                    .small()
                    .text_color(muted_text(dark)),
            );
        let field = Input::new(&self.input).suffix(chevron);
        div()
            .w_full()
            .on_prepaint(move |bounds, _, cx| {
                entity.update(cx, |this, _| this.bounds = bounds);
            })
            .capture_action(cx.listener(|this, _: &MoveDown, _, cx| {
                cx.stop_propagation();
                this.step(1, cx);
            }))
            .capture_action(cx.listener(|this, _: &MoveUp, _, cx| {
                cx.stop_propagation();
                this.step(-1, cx);
            }))
            .capture_action(cx.listener(|this, _: &Enter, window, cx| {
                if let (true, Some(index)) = (this.open, this.selected) {
                    cx.stop_propagation();
                    this.pick(index, window, cx);
                }
            }))
            .capture_action(cx.listener(|this, _: &Escape, _, cx| {
                if this.open {
                    cx.stop_propagation();
                    this.close(cx);
                }
            }))
            .child(crate::field_chrome::wrap_fill_plain(
                &self.input,
                window,
                cx,
                field,
            ))
            .when(self.open, |el| el.child(self.popup(dark, cx)))
    }
}

/// Values that start with the text, then those that contain it.
fn matching(options: &[String], text: &str) -> Vec<String> {
    let text = text.trim().to_lowercase();
    let mut first = Vec::new();
    let mut other = Vec::new();
    for option in options {
        let lower = option.to_lowercase();
        if lower.starts_with(&text) {
            first.push(option.clone());
        } else if text.chars().count() >= 2 && lower.contains(&text) {
            other.push(option.clone());
        }
    }
    first.append(&mut other);
    // A list with only the typed text helps nobody.
    if first.len() == 1 && first[0].to_lowercase() == text {
        first.clear();
    }
    first
}

#[cfg(test)]
mod tests {
    use super::matching;
    use core::prelude::v1::test;

    #[test]
    fn prefix_matches_go_first() {
        let options: Vec<String> = ["Alien", "Dark", "Aliens", "Night dark"]
            .map(Into::into)
            .into();
        assert_eq!(matching(&options, "dark"), ["Dark", "Night dark"]);
        assert_eq!(matching(&options, "k"), Vec::<String>::new());
        assert_eq!(matching(&options, "").len(), 4);
        assert_eq!(matching(&options, "aliens"), Vec::<String>::new());
    }
}
