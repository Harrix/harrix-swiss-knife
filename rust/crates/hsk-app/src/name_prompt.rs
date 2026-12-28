//! One-line name with an Auto button, like `get_text_input_with_auto` in Python.

use std::sync::mpsc::Sender;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::theme::Theme;
use gpui_kit::*;

use crate::dialog_parts::{
    dialog_shell, finish, main_text, open_dialog_with, open_message, primary_ok_with, wait_result,
    DialogKey,
};
use crate::identity_menu::{div, h_flex, v_flex};

struct NameView {
    title: String,
    label: String,
    name: Entity<InputState>,
    auto_name: Box<dyn Fn() -> String>,
    /// Text of the mistake in a name, or `None` when the name is good.
    validate: fn(&str) -> Option<String>,
    dark: bool,
    focus: FocusHandle,
    tx: Sender<String>,
}

impl Render for NameView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl NameView {
    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value().trim().to_string();
        match (self.validate)(&name) {
            None => finish(&self.tx, name, window),
            // The window stays open, so the name can be corrected.
            Some(error) => {
                let (dark, title) = (self.dark, self.title.clone());
                cx.defer(move |cx| open_message(cx, dark, &title, &error));
            }
        }
    }

    fn fill_auto(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = (self.auto_name)();
        self.name.update(cx, |input, cx| {
            input.set_value(name, window, cx);
        });
    }

    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let body = v_flex()
            .w_full()
            .p_3()
            .gap_3()
            .text_sm()
            .text_color(main_text(dark))
            .child(self.label.clone())
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Input::new(&self.name).bg(crate::field_chrome::field_fill(cx))),
                    )
                    .child(
                        Button::new("name-auto")
                            .icon(LucideIcon::Sparkles)
                            .label("Auto")
                            .on_click(
                                cx.listener(|this, _, window, cx| this.fill_auto(window, cx)),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .justify_end()
                    .child(
                        Button::new("name-cancel")
                            .icon(LucideIcon::X)
                            .label("Cancel")
                            .on_click(|_, window, _| window.remove_window()),
                    )
                    .child(primary_ok_with(
                        "OK",
                        cx.listener(|this, _: &ClickEvent, window, cx| this.accept(window, cx)),
                    )),
            );
        let on_key = |key: &DialogKey, window: &mut Window, _: &mut App| {
            if matches!(key, DialogKey::Cancel) {
                window.remove_window();
            }
        };
        dialog_shell(&self.title, body, 480., &self.focus, on_key, window, cx)
    }
}

/// Ask for a name that passes `validate`. The field starts with `auto_name`.
pub(crate) fn ask(
    cx: &mut App,
    dark: bool,
    title: &str,
    label: &str,
    auto_name: impl Fn() -> String + 'static,
    validate: fn(&str) -> Option<String>,
    then: impl FnOnce(&mut App, String) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let view_title = title.to_string();
    let label = label.to_string();
    open_dialog_with(cx, dark, title, 520., 164., move |focus, window, cx| {
        let first = auto_name();
        let name = cx.new(|cx| InputState::new(window, cx).default_value(first));
        name.read(cx).focus_handle(cx).focus(window, cx);
        name.update(cx, |input, cx| {
            let end = input.value().len();
            input.set_selected_range(end..end, cx);
        });
        cx.subscribe_in(
            &name,
            window,
            |this: &mut NameView, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.accept(window, cx);
                }
            },
        )
        .detach();
        NameView {
            title: view_title,
            label,
            name,
            auto_name: Box::new(auto_name),
            validate,
            dark,
            focus,
            tx,
        }
    });
    wait_result(cx, rx, |cx, name| {
        if let Some(name) = name {
            then(cx, name);
        }
    });
}
