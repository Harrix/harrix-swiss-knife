//! Window that collects pictures: files, drag and drop, clipboard and screenshots.

use std::path::PathBuf;
use std::sync::mpsc::Sender;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::theme::Theme;
use gpui_kit::component::Disableable as _;

use crate::dialog_parts::{finish, main_text, open_dialog_with, wait_result};
use crate::identity_menu::{div, h_flex, v_flex};
use crate::picture_list::{PictureList, ZoneSize};
use gpui_kit::*;

const WIDTH: f32 = 720.;
const HEIGHT: f32 = 560.;

struct ImagePickerView {
    title: String,
    pictures: Entity<PictureList>,
    focus: FocusHandle,
    tx: Sender<Vec<PathBuf>>,
}

impl Render for ImagePickerView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl ImagePickerView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let empty = self.pictures.read(cx).pictures().is_empty();
        let (zone, buttons) = self
            .pictures
            .update(cx, |list, cx| (list.zone(cx), list.buttons(cx)));
        v_flex()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let key = &event.keystroke;
                match key.key.as_str() {
                    "escape" => window.remove_window(),
                    "enter" if this.focus.is_focused(window) => this.accept(window, cx),
                    "v" if key.modifiers.secondary(cx) => {
                        if !this.pictures.update(cx, PictureList::paste) {
                            let text = "❌ No image found in the clipboard";
                            crate::toast::show(cx, text, 2000, true);
                        }
                    }
                    _ => {}
                }
            }))
            .bg(crate::dialog_chrome::fill(cx))
            .child(crate::dialog_chrome::title_bar(
                format!("{} - Harrix Swiss Knife", self.title),
                window,
                cx,
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap_3()
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_sm()
                            .text_color(main_text(dark))
                            .child("Images (drag, paste Ctrl+V, screenshot, or add files):"),
                    )
                    .child(zone)
                    .child(
                        h_flex()
                            .flex_shrink_0()
                            .gap_2()
                            .children(buttons)
                            .child(div().flex_1())
                            .child(
                                Button::new("pictures-cancel")
                                    .icon(LucideIcon::X)
                                    .label("Cancel")
                                    .on_click(|_, window, _| window.remove_window()),
                            )
                            .child(
                                Button::new("pictures-ok")
                                    .primary()
                                    .icon(LucideIcon::CircleCheck)
                                    .label("OK")
                                    .disabled(empty)
                                    .on_click(
                                        cx.listener(|this, _, window, cx| this.accept(window, cx)),
                                    ),
                            ),
                    ),
            )
    }

    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paths = self.pictures.read(cx).paths();
        if !paths.is_empty() {
            finish(&self.tx, paths, window);
        }
    }
}

/// Collect pictures, then run `then`. Nothing happens on cancel.
pub fn open(
    cx: &mut App,
    dark: bool,
    title: &str,
    start: PathBuf,
    then: impl FnOnce(&mut App, Vec<PathBuf>) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let view_title = title.to_string();
    open_dialog_with(cx, dark, title, WIDTH, HEIGHT, move |focus, _, cx| {
        let pictures = cx.new(|_| PictureList::new(start, false, ZoneSize::Fill));
        cx.observe(&pictures, |_, _, cx| cx.notify()).detach();
        ImagePickerView {
            title: view_title,
            pictures,
            focus,
            tx,
        }
    });
    wait_result(cx, rx, |cx, paths: Option<Vec<PathBuf>>| {
        if let Some(paths) = paths {
            then(cx, paths);
        }
    });
}
