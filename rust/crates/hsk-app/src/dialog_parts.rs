//! Parts shared by the action dialogs: rows, keys, buttons, a list, and a question.

use std::sync::mpsc::{Receiver, Sender};

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::Icon;

use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Row of a choice list. The description is optional.
#[derive(Clone)]
pub struct ChoiceItem {
    pub label: String,
    pub description: String,
}

/// Card of a choice with a large emoji.
#[derive(Clone)]
pub struct ChoiceCard {
    pub emoji: &'static str,
    pub label: &'static str,
    pub description: &'static str,
}

struct ListView {
    title: String,
    prompt: String,
    items: Vec<ChoiceItem>,
    selected: usize,
    /// Label of the checkbox under the list, when there is one.
    check: Option<&'static str>,
    checked: bool,
    focus: FocusHandle,
    tx: Sender<(usize, bool)>,
}

impl Render for ListView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl ListView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let mut list = scroll_list("choice-list");
        for (index, item) in self.items.iter().enumerate() {
            list = list.child(select_row(
                format!("choice-{index}"),
                &item.label,
                &item.description,
                index == self.selected,
                dark,
                cx.listener(move |this, event: &ClickEvent, window, cx| {
                    this.selected = index;
                    if event.click_count() >= 2 {
                        finish(&this.tx, (index, this.checked), window);
                    } else {
                        cx.notify();
                    }
                }),
            ));
        }
        let on_key = cx.listener(|this, key: &DialogKey, window, cx| match key {
            DialogKey::Accept => finish(&this.tx, (this.selected, this.checked), window),
            DialogKey::Cancel => window.remove_window(),
            DialogKey::Move(step) => {
                this.selected = step_index(this.selected, *step, this.items.len());
                cx.notify();
            }
        });
        dialog_shell(
            &self.title,
            v_flex()
                .w_full()
                .min_h_0()
                .p_3()
                .gap_2()
                .child(div().text_sm().child(self.prompt.clone()))
                .child(list_frame(list, dark, cx).flex_1())
                .when_some(self.check, |el, label| {
                    el.child(
                        h_flex().flex_shrink_0().child(
                            Checkbox::new("choice-check")
                                .label(label)
                                .checked(self.checked)
                                .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                    this.checked = *checked;
                                    cx.notify();
                                })),
                        ),
                    )
                })
                .child(footer(self.tx.clone(), (self.selected, self.checked))),
            520.,
            &self.focus,
            on_key,
            window,
            cx,
        )
    }
}

struct CardsView {
    title: String,
    prompt: String,
    cards: Vec<ChoiceCard>,
    selected: usize,
    focus: FocusHandle,
    tx: Sender<usize>,
}

impl Render for CardsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl CardsView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let mut row = h_flex().items_stretch().gap_2();
        for (index, card) in self.cards.iter().enumerate() {
            row = row.child(
                select_row_base(format!("card-{index}"), index == self.selected, dark)
                    .flex_1()
                    .min_w_0()
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, _| {
                        // As in Python, one click on a card is the answer.
                        finish(&this.tx, index, window);
                    }))
                    .child(
                        h_flex()
                            .items_start()
                            .gap_3()
                            .p_1()
                            .child(div().flex_shrink_0().text_size(px(30.)).child(card.emoji))
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_1()
                                    .child(
                                        div().font_weight(FontWeight::SEMIBOLD).child(card.label),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted_text(dark))
                                            .child(card.description),
                                    ),
                            ),
                    ),
            );
        }
        let on_key = cx.listener(|this, key: &DialogKey, window, cx| match key {
            DialogKey::Accept => finish(&this.tx, this.selected, window),
            DialogKey::Cancel => window.remove_window(),
            DialogKey::Move(step) => {
                this.selected = step_index(this.selected, *step, this.cards.len());
                cx.notify();
            }
        });
        dialog_shell(
            &self.title,
            v_flex()
                .w_full()
                .p_3()
                .gap_3()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(self.prompt.clone()),
                )
                .child(row)
                .child(footer(self.tx.clone(), self.selected)),
            520.,
            &self.focus,
            on_key,
            window,
            cx,
        )
    }
}

/// Buttons of a question and what Enter means.
#[derive(Clone, Copy)]
pub struct QuestionButtons {
    pub accept: &'static str,
    pub dismiss: &'static str,
    /// Enter confirms. Otherwise Enter dismisses, as with a `No` default in Python.
    pub enter_accepts: bool,
}

pub const YES_NO: QuestionButtons = QuestionButtons {
    accept: "Yes",
    dismiss: "No",
    enter_accepts: false,
};

pub const OK_CANCEL: QuestionButtons = QuestionButtons {
    accept: "OK",
    dismiss: "Cancel",
    enter_accepts: true,
};

/// A message has nothing to dismiss, only OK.
const OK_ONLY: QuestionButtons = QuestionButtons {
    accept: "OK",
    dismiss: "",
    enter_accepts: true,
};

struct QuestionView {
    title: String,
    message: String,
    buttons: QuestionButtons,
    focus: FocusHandle,
    tx: Sender<bool>,
}

impl Render for QuestionView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl QuestionView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let tx_dismiss = self.tx.clone();
        let tx_accept = self.tx.clone();
        let copied = self.message.clone();
        let question = !self.buttons.dismiss.is_empty();
        let on_key = cx.listener(|this, key: &DialogKey, window, _| match key {
            DialogKey::Accept => finish(&this.tx, this.buttons.enter_accepts, window),
            DialogKey::Cancel => finish(&this.tx, false, window),
            DialogKey::Move(_) => {}
        });
        dialog_shell(
            &self.title,
            v_flex()
                .w_full()
                .min_h_0()
                .p_3()
                .gap_3()
                .child(
                    h_flex()
                        .flex_1()
                        .min_h_0()
                        .items_start()
                        .gap_3()
                        .child(
                            Icon::new(if question {
                                LucideIcon::CircleQuestionMark
                            } else {
                                LucideIcon::Info
                            })
                            .size(px(28.))
                            .flex_shrink_0()
                            .text_color(rgb(0x3A_78_BC)),
                        )
                        .child(
                            // A long list of names scrolls, so the buttons stay visible.
                            v_flex()
                                .id("question-text")
                                .flex_1()
                                .h_full()
                                .min_w_0()
                                .min_h_0()
                                .text_sm()
                                .text_color(main_text(dark))
                                .child(self.message.clone())
                                .overflow_y_scrollbar(),
                        ),
                )
                .child(
                    h_flex()
                        .w_full()
                        .flex_shrink_0()
                        .justify_end()
                        .gap_2()
                        .when(question, |el| {
                            el.child(
                                Button::new("question-dismiss")
                                    .icon(LucideIcon::X)
                                    .label(self.buttons.dismiss)
                                    .on_click(move |_, window, _| {
                                        finish(&tx_dismiss, false, window);
                                    }),
                            )
                        })
                        .child(
                            Button::new("question-copy")
                                .icon(LucideIcon::ClipboardCopy)
                                .label("Copy")
                                .on_click(move |_, _, cx| {
                                    crate::toast::copy_text(cx, copied.clone());
                                }),
                        )
                        .child(primary_ok(self.buttons.accept, move |window| {
                            finish(&tx_accept, true, window);
                        })),
                ),
            720.,
            &self.focus,
            on_key,
            window,
            cx,
        )
    }
}

/// Ask to pick one row. `then` gets `None` on cancel.
pub fn open_list(
    cx: &mut App,
    dark: bool,
    title: &str,
    prompt: &str,
    items: Vec<ChoiceItem>,
    selected: usize,
    then: impl FnOnce(&mut App, Option<usize>) + 'static,
) {
    open_list_with(
        cx,
        dark,
        title,
        prompt,
        items,
        selected,
        None,
        |cx, answer| {
            then(cx, answer.map(|(index, _)| index));
        },
    );
}

/// Same with a checkbox under the list, off at first. `then` gets the row and the checkbox.
#[allow(clippy::too_many_arguments)]
pub fn open_list_with(
    cx: &mut App,
    dark: bool,
    title: &str,
    prompt: &str,
    items: Vec<ChoiceItem>,
    selected: usize,
    check: Option<&'static str>,
    then: impl FnOnce(&mut App, Option<(usize, bool)>) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    open_dialog(cx, dark, title, 720., 420., {
        let title = title.to_string();
        let prompt = prompt.to_string();
        move |focus| ListView {
            title,
            prompt,
            items,
            selected,
            check,
            checked: false,
            focus,
            tx,
        }
    });
    wait_result(cx, rx, then);
}

/// Ask to pick one of a few cards in a row. `then` gets `None` on cancel.
pub fn open_cards(
    cx: &mut App,
    dark: bool,
    title: &str,
    prompt: &str,
    cards: Vec<ChoiceCard>,
    then: impl FnOnce(&mut App, Option<usize>) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    open_dialog(cx, dark, title, 960., 220., {
        let title = title.to_string();
        let prompt = prompt.to_string();
        move |focus| CardsView {
            title,
            prompt,
            cards,
            selected: 0,
            focus,
            tx,
        }
    });
    wait_result(cx, rx, then);
}

/// Ask to confirm. Closing the window means no.
pub fn open_question(
    cx: &mut App,
    dark: bool,
    title: &str,
    message: &str,
    buttons: QuestionButtons,
    then: impl FnOnce(&mut App, bool) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    open_dialog(cx, dark, title, 640., 140., {
        let title = title.to_string();
        let message = message.to_string();
        move |focus| QuestionView {
            title,
            message,
            buttons,
            focus,
            tx,
        }
    });
    wait_result(cx, rx, move |cx, answer| {
        then(cx, answer.unwrap_or(false));
    });
}

/// Show a short message with OK, like a Python message box.
pub fn open_message(cx: &mut App, dark: bool, title: &str, message: &str) {
    open_question(cx, dark, title, message, OK_ONLY, |_, _| {});
}

/// Rows of a folder list: the picker first, then the folders from the config.
pub fn folder_choices(folders: &[String]) -> Vec<ChoiceItem> {
    let mut items = vec![ChoiceItem {
        label: SELECT_FOLDER.into(),
        description: String::new(),
    }];
    items.extend(folders.iter().map(|folder| ChoiceItem {
        label: format!("📁 {folder}"),
        description: String::new(),
    }));
    items
}

/// Row that opens the folder picker.
pub const SELECT_FOLDER: &str = "📁 Select folder …";

pub(crate) fn main_text(dark: bool) -> Rgba {
    if dark {
        rgb(0xF3_F3_F3)
    } else {
        rgb(0x1A_1A_1A)
    }
}

pub(crate) fn muted_text(dark: bool) -> Rgba {
    if dark {
        rgb(0xA1_A7_B3)
    } else {
        rgb(0x5C_63_70)
    }
}

/// Send the answer and close the window.
pub(crate) fn finish<T>(tx: &Sender<T>, result: T, window: &mut Window) {
    let _ = tx.send(result);
    window.remove_window();
}

/// Cancel and OK. OK sends `accept`; Cancel only closes the window.
pub(crate) fn footer<T: Clone + 'static>(tx: Sender<T>, accept: T) -> impl IntoElement {
    h_flex()
        .w_full()
        .flex_shrink_0()
        .justify_end()
        .gap_2()
        .child(
            Button::new("dialog-cancel")
                .icon(LucideIcon::X)
                .label("Cancel")
                .on_click(|_, window, _| window.remove_window()),
        )
        .child(primary_ok("OK", move |window| {
            finish(&tx, accept.clone(), window);
        }))
}

pub(crate) fn primary_ok(
    label: &'static str,
    on_click: impl Fn(&mut Window) + 'static,
) -> impl IntoElement {
    primary_ok_with(label, move |_, window, _| on_click(window))
}

/// Same button for a handler that needs the app, for example `cx.listener`.
pub(crate) fn primary_ok_with(
    label: &'static str,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    Button::new(SharedString::from(format!("dialog-ok-{label}")))
        .primary()
        .icon(LucideIcon::CircleCheck)
        .label(label)
        .on_click(on_click)
}

/// Open a dialog window whose root holds the keyboard focus.
pub(crate) fn open_dialog<V: Render>(
    cx: &mut App,
    dark: bool,
    title: &str,
    width: f32,
    height: f32,
    build: impl FnOnce(FocusHandle) -> V + 'static,
) {
    open_dialog_with(cx, dark, title, width, height, move |focus, _, _| {
        build(focus)
    });
}

/// Same for a view that creates inputs and moves the focus to one of them.
pub(crate) fn open_dialog_with<V: Render>(
    cx: &mut App,
    dark: bool,
    title: &str,
    width: f32,
    height: f32,
    build: impl FnOnce(FocusHandle, &mut Window, &mut Context<V>) -> V + 'static,
) {
    let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
    let window_title = format!("{title} - Harrix Swiss Knife");
    let options = crate::dialog_chrome::window_options_for_height(bounds, window_title.clone());
    let _ = gpui_kit::open_window(options, cx, move |window, cx| {
        crate::dialog_chrome::apply_taskbar_chrome(window, cx, &window_title);
        Theme::change(
            if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            Some(window),
            cx,
        );
        crate::fonts::apply_ui_font(cx);
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        cx.new(|cx| build(focus, window, cx))
    });
}

/// Run `then` with the answer, or with `None` when the window was closed.
///
/// The wait counts as a background job so Maintenance checklist stays busy until
/// the dialog finishes, and a closed dialog is recorded as cancelled.
pub(crate) fn wait_result<T: Send + 'static>(
    cx: &mut App,
    rx: Receiver<T>,
    then: impl FnOnce(&mut App, Option<T>) + 'static,
) {
    crate::bg_jobs::begin();
    cx.spawn(async move |cx| {
        let received = cx
            .background_executor()
            .spawn(async move { rx.recv().ok() })
            .await;
        let _ = cx.update(|cx| {
            if received.is_none() {
                crate::bg_jobs::mark_cancelled();
            }
            then(cx, received);
        });
        crate::bg_jobs::end();
    })
    .detach();
}
/// Selected row after an arrow key. It stops at both ends like a Qt list.
pub(crate) fn step_index(current: usize, step: isize, len: usize) -> usize {
    current
        .saturating_add_signed(step)
        .min(len.saturating_sub(1))
}

/// Scrolling column of rows. Put it into [`list_frame`].
pub(crate) fn scroll_list(id: &'static str) -> Stateful<crate::identity_menu::IdentityDiv> {
    v_flex().id(id).flex_1().min_h_0().gap_1()
}

/// Bordered list background, as around a Qt list.
pub(crate) fn list_frame(
    list: Stateful<crate::identity_menu::IdentityDiv>,
    dark: bool,
    cx: &App,
) -> crate::identity_menu::IdentityDiv {
    v_flex()
        .min_h_0()
        .p_1()
        .rounded_md()
        .border_1()
        .border_color(if dark {
            rgb(0x3A_3A_3A)
        } else {
            rgb(0xDB_DB_DB)
        })
        .bg(crate::field_chrome::field_fill(cx))
        .child({
            // `overflow_y_scrollbar` keys the scroll position and the thumb drag
            // by the call site. Two lists in one dialog would otherwise share both.
            let scroll_id = match Element::id(&list) {
                Some(id) => ElementId::NamedChild(std::sync::Arc::new(id), "bar".into()),
                None => ElementId::from("list-frame-bar"),
            };
            list.overflow_y_scrollbar().id(scroll_id)
        })
}

/// One row of a [`scroll_list`]: a label and an optional description under it.
pub(crate) fn select_row(
    id: String,
    label: &str,
    description: &str,
    selected: bool,
    dark: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    select_row_base(id, selected, dark)
        .on_click(on_click)
        .map(|el| {
            if description.is_empty() {
                return el.child(label.to_string());
            }
            el.child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(label.to_string()),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(muted_text(dark))
                    .child(description.to_string()),
            )
        })
}

fn select_row_base(
    id: String,
    selected: bool,
    dark: bool,
) -> Stateful<crate::identity_menu::IdentityDiv> {
    v_flex()
        .id(SharedString::from(id))
        .flex_shrink_0()
        .px_2()
        .py_1p5()
        .rounded_md()
        .text_sm()
        .text_color(main_text(dark))
        .border_1()
        .when(selected, |el| {
            el.bg(if dark {
                rgb(0x2A_3F_55)
            } else {
                rgb(0xEA_F1_F8)
            })
            .border_color(rgb(0x3A_78_BC))
        })
        .when(!selected, |el| {
            el.border_color(gpui_kit::transparent_black())
                .hover(|style| {
                    style.bg(if dark {
                        rgb(0x2A_2A_2A)
                    } else {
                        rgb(0xF3_F7_FB)
                    })
                })
        })
        .cursor_pointer()
}
/// Keys that work in every Python dialog too.
pub(crate) enum DialogKey {
    Accept,
    Cancel,
    Move(isize),
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn dialog_shell(
    title: &str,
    body: impl IntoElement,
    max_height: f32,
    focus: &FocusHandle,
    on_key: impl Fn(&DialogKey, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> crate::identity_menu::IdentityDiv {
    let root_focus = focus.clone();
    let content = v_flex()
        .track_focus(focus)
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            // A focused button or checkbox handles its own keys.
            if !root_focus.is_focused(window) {
                if event.keystroke.key == "escape" {
                    on_key(&DialogKey::Cancel, window, cx);
                }
                return;
            }
            let key = match event.keystroke.key.as_str() {
                "enter" => DialogKey::Accept,
                "escape" => DialogKey::Cancel,
                "up" => DialogKey::Move(-1),
                "down" => DialogKey::Move(1),
                _ => return,
            };
            on_key(&key, window, cx);
        })
        .child(crate::dialog_chrome::title_bar(
            format!("{title} - Harrix Swiss Knife"),
            window,
            cx,
        ))
        .child(v_flex().flex_1().min_h_0().w_full().child(body));
    crate::dialog_chrome::fit_height(content, max_height, window, cx)
}

#[cfg(test)]
mod tests {
    use super::{folder_choices, step_index, SELECT_FOLDER};

    #[test]
    fn arrow_keys_stop_at_list_ends() {
        assert_eq!(step_index(0, -1, 3), 0);
        assert_eq!(step_index(0, 1, 3), 1);
        assert_eq!(step_index(2, 1, 3), 2);
        assert_eq!(step_index(0, 1, 0), 0);
    }

    #[test]
    fn folder_list_starts_with_the_picker() {
        let rows = folder_choices(&["D:/GitHub".into()]);
        assert_eq!(rows[0].label, SELECT_FOLDER);
        assert_eq!(rows[1].label, "📁 D:/GitHub");
    }
}
