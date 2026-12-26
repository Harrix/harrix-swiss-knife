//! Window "New Markdown" with a card for every kind of note.

use std::path::PathBuf;
use std::sync::mpsc::Sender;

use gpui_kit::component::theme::Theme;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::dialog_parts::{finish, footer, main_text, open_dialog, step_index, wait_result};
use crate::identity_menu::{div, h_flex, v_flex};
use crate::quick_launcher::{self, EmojiIcons, MarkdownChoice, Palette};

const TITLE: &str = "New Markdown";
const WIDTH: f32 = 1024.;
const PADDING: f32 = 12.;

/// A chosen card and whether its camera button was used.
type Answer = (usize, bool);

struct PickerView {
    choices: Vec<MarkdownChoice>,
    icons: EmojiIcons,
    selected: usize,
    focus: FocusHandle,
    tx: Sender<Answer>,
}

impl Render for PickerView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl PickerView {
    fn on_key(&mut self, key: &str, columns: usize, window: &mut Window, cx: &mut Context<Self>) {
        let columns = isize::try_from(columns).unwrap_or(1);
        let step = match key {
            "escape" => return window.remove_window(),
            "enter" if self.focus.is_focused(window) => {
                return finish(&self.tx, (self.selected, false), window);
            }
            "left" => -1,
            "right" => 1,
            "up" => -columns,
            "down" => columns,
            _ => return,
        };
        self.selected = step_index(self.selected, step, self.choices.len());
        cx.notify();
    }

    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let palette = Palette::from_dark(dark);
        // Not the viewport: it is narrower in the first frame, and the cards would jump.
        let inner = WIDTH - 2. * PADDING;
        let (columns, tile_w) = quick_launcher::fit_columns(inner);
        let mut grid = h_flex().w(px(inner)).flex_shrink_0().gap_2().flex_wrap();
        for (index, choice) in self.choices.iter().enumerate() {
            let tile = quick_launcher::tile(
                SharedString::from(format!("new-md-{index}")),
                quick_launcher::emoji_icon(&self.icons, &choice.icon),
                choice.title.clone(),
                self.selected == index,
                &palette,
                tile_w,
            )
            // As in Python, one click on a card is the answer.
            .on_click(cx.listener(move |this, _, window, _| {
                finish(&this.tx, (index, false), window);
            }));
            grid = grid.child(
                div()
                    .relative()
                    .child(tile)
                    .when(choice.ai_screenshot, |el| {
                        el.child(quick_launcher::ai_screenshot_button(
                            ("new-md-ai", index),
                            cx.listener(move |this, _, window, _| {
                                finish(&this.tx, (index, true), window);
                            }),
                        ))
                    }),
            );
        }
        let content = v_flex()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                this.on_key(&event.keystroke.key, columns, window, cx);
            }))
            .child(crate::dialog_chrome::title_bar(
                format!("{TITLE} - Harrix Swiss Knife"),
                window,
                cx,
            ))
            .child(
                v_flex()
                    .w_full()
                    .p(px(PADDING))
                    .gap_3()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(main_text(dark))
                            .child("Choose a command to create new Markdown content:"),
                    )
                    .child(grid)
                    .child(footer(self.tx.clone(), (self.selected, false))),
            );
        crate::dialog_chrome::fit_height(content, 900., window, cx)
    }
}

/// Ask what to create, then create it.
pub fn open(cx: &mut App, root: PathBuf, dark: bool) {
    let (_, choices) = quick_launcher::load_markdown_choices(&root);
    let titles: Vec<String> = choices.iter().map(|choice| choice.title.clone()).collect();
    let icons = quick_launcher::raster_emoji_icons(&[], &choices);
    let (tx, rx) = std::sync::mpsc::channel();
    open_dialog(cx, dark, TITLE, WIDTH, 520., move |focus| PickerView {
        choices,
        icons,
        selected: 0,
        focus,
        tx,
    });
    wait_result(cx, rx, move |cx, answer| {
        if let Some((index, ai_screenshot)) = answer {
            super::new_note::run(cx, root, dark, titles[index].clone(), ai_screenshot);
        }
    });
}
