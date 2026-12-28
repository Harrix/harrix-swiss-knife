//! Window that takes coordinates out of a map link.

use std::sync::mpsc::Sender;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::theme::Theme;
use gpui_kit::component::Disableable as _;
use gpui_kit::*;

use super::geo;
use crate::dialog_parts::{
    dialog_shell, finish, main_text, muted_text, open_dialog_with, wait_result, DialogKey,
};
use crate::identity_menu::{div, h_flex, v_flex};

struct ExtractView {
    title: String,
    hint: String,
    link: Entity<InputState>,
    focus: FocusHandle,
    tx: Sender<String>,
}

impl Render for ExtractView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl ExtractView {
    fn coordinates(&self, cx: &App) -> Option<String> {
        let (lat, lon) = geo::parse_coordinates_from_map_url(&self.link.read(cx).value())?;
        Some(geo::format_coordinates(lat, lon))
    }

    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = self.coordinates(cx) {
            finish(&self.tx, text, window);
        }
    }

    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let found = self.coordinates(cx);
        let ready = found.is_some();
        let body = v_flex()
            .w_full()
            .p_3()
            .gap_3()
            .text_sm()
            .text_color(main_text(dark))
            .child(self.hint.clone())
            .child(Input::new(&self.link).bg(crate::field_chrome::field_fill(cx)))
            .child(
                div()
                    .text_color(if ready {
                        main_text(dark)
                    } else {
                        muted_text(dark)
                    })
                    .child(format!("Coordinates: {}", found.as_deref().unwrap_or("—"))),
            )
            .child(
                h_flex()
                    .gap_2()
                    .justify_end()
                    .child(
                        Button::new("extract-cancel")
                            .icon(LucideIcon::X)
                            .label("Cancel")
                            .on_click(|_, window, _| window.remove_window()),
                    )
                    .child(
                        Button::new("extract-ok")
                            .primary()
                            .icon(LucideIcon::CircleCheck)
                            .label("OK")
                            .disabled(!ready)
                            .on_click(cx.listener(|this, _, window, cx| this.accept(window, cx))),
                    ),
            );
        let on_key = |key: &DialogKey, window: &mut Window, _: &mut App| {
            if matches!(key, DialogKey::Cancel) {
                window.remove_window();
            }
        };
        dialog_shell(&self.title, body, 480., &self.focus, on_key, window, cx)
    }
}

/// Ask for a link of a map service. Nothing happens on cancel.
pub fn open(
    cx: &mut App,
    dark: bool,
    service: &str,
    then: impl FnOnce(&mut App, String) + 'static,
) {
    let title = format!("Extract coordinates — {service}");
    let hint = format!("Paste a {service} link. Extracted coordinates appear below.");
    let (tx, rx) = std::sync::mpsc::channel();
    open_dialog_with(
        cx,
        dark,
        &title.clone(),
        640.,
        190.,
        move |focus, window, cx| {
            let link = cx.new(|cx| InputState::new(window, cx).placeholder("https://…"));
            link.read(cx).focus_handle(cx).focus(window, cx);
            cx.subscribe_in(
                &link,
                window,
                |this: &mut ExtractView, _, event, window, cx| match event {
                    InputEvent::PressEnter { .. } => this.accept(window, cx),
                    InputEvent::Change => cx.notify(),
                    _ => {}
                },
            )
            .detach();
            ExtractView {
                title,
                hint,
                link,
                focus,
                tx,
            }
        },
    );
    wait_result(cx, rx, |cx, text| {
        if let Some(text) = text {
            then(cx, text);
        }
    });
}
