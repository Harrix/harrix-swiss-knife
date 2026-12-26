//! Checkbox with a number: the largest image side in pixels.

use std::sync::mpsc::Sender;

use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{InputState, NumberInput};
use gpui_kit::component::theme::Theme;
use gpui_kit::component::Disableable as _;

use crate::dialog_parts::{
    dialog_shell, finish, main_text, open_dialog_with, primary_ok_with, wait_result, DialogKey,
};
use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::*;

const MAX_SIZE: i64 = 100_000;

/// State of the checkbox and the number near it.
pub(crate) struct SizeLimit {
    pub enabled: bool,
    default: i64,
    input: Entity<InputState>,
}

impl SizeLimit {
    pub fn new(enabled: bool, default: i64, window: &mut Window, cx: &mut App) -> Self {
        let default = default.clamp(1, MAX_SIZE);
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(default.to_string())
                .step(1.)
                .min(1.)
                .max(MAX_SIZE as f64)
        });
        Self {
            enabled,
            default,
            input,
        }
    }

    /// Entered number, or the default one when the field holds something else.
    pub fn value(&self, cx: &App) -> i64 {
        parse_size(&self.input.read(cx).value(), self.default)
    }

    /// The number when the checkbox is on.
    pub fn max_size(&self, cx: &App) -> Option<i32> {
        self.enabled.then(|| self.value(cx) as i32)
    }

    pub fn row(
        &self,
        label: &'static str,
        on_toggle: impl Fn(&bool, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> impl IntoElement {
        h_flex()
            .flex_shrink_0()
            .items_center()
            .gap_3()
            .child(
                Checkbox::new("size-limit")
                    .label(label)
                    .checked(self.enabled)
                    .on_click(on_toggle),
            )
            .child(
                div().w(px(130.)).child(
                    NumberInput::new(&self.input)
                        .disabled(!self.enabled)
                        .bg(crate::field_chrome::field_fill(cx)),
                ),
            )
    }
}

fn parse_size(text: &str, default: i64) -> i64 {
    text.trim()
        .parse::<i64>()
        .ok()
        .filter(|value| *value > 0)
        .map_or(default, |value| value.min(MAX_SIZE))
}

struct LimitView {
    title: String,
    limit: SizeLimit,
    focus: FocusHandle,
    tx: Sender<(bool, i64)>,
}

impl Render for LimitView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl LimitView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let on_key = cx.listener(|this, key: &DialogKey, window, cx| match key {
            DialogKey::Accept => this.accept(window, cx),
            DialogKey::Cancel => window.remove_window(),
            DialogKey::Move(_) => {}
        });
        let toggle = cx.listener(|this, checked: &bool, _, cx| {
            this.limit.enabled = *checked;
            cx.notify();
        });
        dialog_shell(
            &self.title,
            v_flex()
                .w_full()
                .p_3()
                .gap_4()
                .text_sm()
                .text_color(main_text(dark))
                .child(self.limit.row("Limit max image size (px)", toggle, cx))
                .child(
                    h_flex()
                        .gap_2()
                        .child(div().flex_1())
                        .child(
                            Button::new("limit-cancel")
                                .icon(LucideIcon::X)
                                .label("Cancel")
                                .on_click(|_, window, _| window.remove_window()),
                        )
                        .child(primary_ok_with(
                            "OK",
                            cx.listener(|this, _: &ClickEvent, window, cx| this.accept(window, cx)),
                        )),
                ),
            300.,
            &self.focus,
            on_key,
            window,
            cx,
        )
    }

    fn accept(&mut self, window: &mut Window, cx: &App) {
        let answer = (self.limit.enabled, self.limit.value(cx));
        finish(&self.tx, answer, window);
    }
}

/// Ask for the size limit: whether it is on, and the number to remember.
pub(crate) fn ask(
    cx: &mut App,
    dark: bool,
    title: &str,
    default: i64,
    then: impl FnOnce(&mut App, bool, i64) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let view_title = title.to_string();
    open_dialog_with(cx, dark, title, 460., 150., move |focus, window, cx| {
        LimitView {
            title: view_title,
            limit: SizeLimit::new(true, default, window, cx),
            focus,
            tx,
        }
    });
    wait_result(cx, rx, |cx, answer| {
        if let Some((enabled, value)) = answer {
            then(cx, enabled, value);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::parse_size;

    #[test]
    fn wrong_numbers_become_the_default() {
        assert_eq!(parse_size(" 800 ", 1024), 800);
        assert_eq!(parse_size("", 1024), 1024);
        assert_eq!(parse_size("0", 1024), 1024);
        assert_eq!(parse_size("999999999", 1024), super::MAX_SIZE);
    }
}
