//! Small GPUI window that shows AI / OCR text and copies it to the clipboard.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::theme::{Theme, ThemeMode};

use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

struct ResultView {
    title: String,
    body: Entity<TextareaState>,
    extra: String,
}

impl Render for ResultView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl ResultView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let copy = self.body.read(cx).value().to_string();
        v_flex()
            .size_full()
            .child(crate::dialog_chrome::title_bar(
                self.title.clone(),
                window,
                cx,
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap_2()
                    .child(Textarea::new(&self.body).h_full())
                    .when(!self.extra.is_empty(), |el| {
                        el.child(div().text_sm().child(self.extra.clone()))
                    })
                    .child(
                        h_flex().gap_2().child(
                            Button::new("result-copy")
                                .primary()
                                .icon(LucideIcon::ClipboardCopy)
                                .label("Copy")
                                .tooltip("Copy")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()));
                                    this.extra = "Copied".into();
                                    cx.notify();
                                })),
                        ),
                    ),
            )
    }
}

struct PromptView {
    title: String,
    body: Entity<TextareaState>,
    tx: std::sync::mpsc::Sender<String>,
}

impl Render for PromptView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl PromptView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tx = self.tx.clone();
        v_flex()
            .size_full()
            .child(crate::dialog_chrome::title_bar(
                self.title.clone(),
                window,
                cx,
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap_2()
                    .child(Textarea::new(&self.body).h_full())
                    .child(
                        h_flex().gap_2().child(
                            Button::new("prompt-ok")
                                .primary()
                                .icon(LucideIcon::CircleCheck)
                                .label("OK")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    let text = this.body.read(cx).value().to_string();
                                    let _ = tx.send(text);
                                    window.remove_window();
                                })),
                        ),
                    ),
            )
    }
}

/// Ask for multiline text, then run `then` with the submitted value.
pub fn prompt_text(
    cx: &mut App,
    dark: bool,
    title: &str,
    initial: &str,
    then: impl FnOnce(&mut App, String) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let title_owned = title.to_string();
    let initial = initial.to_string();
    let bounds = Bounds::centered(None, size(px(720.), px(520.)), cx);
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::window_options(bounds),
        cx,
        move |window, cx| {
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
            let body = cx.new(|cx| TextareaState::new(window, cx).default_value(initial.clone()));
            cx.new(|_| PromptView {
                title: title_owned,
                body,
                tx,
            })
        },
    );
    cx.spawn(async move |cx| {
        let received = cx
            .background_executor()
            .spawn(async move { rx.recv() })
            .await;
        if let Ok(text) = received {
            let _ = cx.update(|cx| then(cx, text));
        }
    })
    .detach();
}

/// Show `text` in a result window and copy it to the clipboard.
pub fn show_text(cx: &mut App, dark: bool, title: &str, text: &str) {
    cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
    let title = title.to_string();
    let body_text = text.to_string();
    let bounds = Bounds::centered(None, size(px(720.), px(520.)), cx);
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::window_options(bounds),
        cx,
        move |window, cx| {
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
            let body = cx.new(|cx| TextareaState::new(window, cx).default_value(body_text.clone()));
            cx.new(|_| ResultView {
                title,
                body,
                extra: "Copied to clipboard".into(),
            })
        },
    );
}
