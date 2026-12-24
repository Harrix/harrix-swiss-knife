//! GPUI dialogs for Dev tray actions.

use std::sync::mpsc::Sender;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::Disableable as _;
use gpui_kit::component::Icon;

use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

#[derive(Clone)]
pub struct ChoiceItem {
    pub label: String,
    pub description: String,
}

#[derive(Clone)]
pub struct CheckItem {
    pub label: String,
    pub checked: bool,
    pub disabled: bool,
}

#[derive(Clone)]
pub enum DialogResult {
    Cancel,
    Choice(usize),
    Yes,
    No,
    Checks(Vec<bool>),
    Dual { first: Vec<bool>, second: Vec<bool> },
}

struct ListView {
    title: String,
    prompt: String,
    items: Vec<ChoiceItem>,
    selected: usize,
    tx: Sender<DialogResult>,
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
        let mut list = v_flex()
            .id("dev-choice-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scrollbar()
            .gap_1();
        for (index, item) in self.items.iter().enumerate() {
            let selected = index == self.selected;
            let label = if item.description.is_empty() {
                item.label.clone()
            } else {
                format!("{}\n{}", item.label, item.description)
            };
            list = list.child(select_row(
                format!("dev-choice-{index}"),
                &label,
                selected,
                Theme::global(cx).is_dark(),
                cx.listener(move |this, _, _, cx| {
                    this.selected = index;
                    cx.notify();
                }),
            ));
        }
        dialog_shell(
            &self.title,
            v_flex()
                .w_full()
                .min_h_0()
                .p_3()
                .gap_2()
                .child(div().text_sm().child(self.prompt.clone()))
                .child(list)
                .child(footer(self.tx.clone(), DialogResult::Choice(self.selected))),
            520.,
            window,
            cx,
        )
    }
}

struct YesNoView {
    title: String,
    message: String,
    tx: Sender<DialogResult>,
}

impl Render for YesNoView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl YesNoView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tx_no = self.tx.clone();
        let tx_yes = self.tx.clone();
        dialog_shell(
            &self.title,
            v_flex()
                .w_full()
                .min_h_0()
                .p_3()
                .gap_3()
                .child(div().text_sm().child(self.message.clone()))
                .child(
                    h_flex()
                        .gap_2()
                        .child(
                            Button::new("dev-no")
                                .icon(LucideIcon::X)
                                .label("No")
                                .on_click(move |_, window, _| {
                                    let _ = tx_no.send(DialogResult::No);
                                    window.remove_window();
                                }),
                        )
                        .child(primary_ok("Yes", move |window| {
                            let _ = tx_yes.send(DialogResult::Yes);
                            window.remove_window();
                        })),
                ),
            720.,
            window,
            cx,
        )
    }
}

struct ChecksView {
    title: String,
    prompt: String,
    items: Vec<CheckItem>,
    presets: Vec<(String, Vec<String>)>,
    tx: Sender<DialogResult>,
}

impl Render for ChecksView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl ChecksView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut body = v_flex()
            .id("dev-checks")
            .flex_1()
            .min_h_0()
            .overflow_y_scrollbar()
            .gap_1();
        for (index, item) in self.items.iter().enumerate() {
            let checked = item.checked;
            let disabled = item.disabled;
            body = body.child(
                Checkbox::new(format!("dev-check-{index}"))
                    .label(item.label.clone())
                    .checked(checked)
                    .disabled(disabled)
                    .on_click(cx.listener(move |this, checked, _, cx| {
                        if let Some(row) = this.items.get_mut(index) {
                            if !row.disabled {
                                row.checked = *checked;
                            }
                        }
                        cx.notify();
                    })),
            );
        }
        let select_row = h_flex()
            .gap_2()
            .child(
                Button::new("dev-select-all")
                    .icon(LucideIcon::ListChecks)
                    .label("Select All")
                    .on_click(cx.listener(|this, _, _, cx| {
                        for item in &mut this.items {
                            if !item.disabled {
                                item.checked = true;
                            }
                        }
                        cx.notify();
                    })),
            )
            .child(
                Button::new("dev-deselect-all")
                    .icon(LucideIcon::ListX)
                    .label("Deselect All")
                    .on_click(cx.listener(|this, _, _, cx| {
                        for item in &mut this.items {
                            if !item.disabled {
                                item.checked = false;
                            }
                        }
                        cx.notify();
                    })),
            );
        let mut preset_row = h_flex().gap_2();
        for (index, (label, labels)) in self.presets.iter().enumerate() {
            let labels = labels.clone();
            preset_row = preset_row.child(
                Button::new(format!("dev-preset-{index}"))
                    .icon(LucideIcon::ListChecks)
                    .label(label.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        for item in &mut this.items {
                            item.checked =
                                !item.disabled && labels.iter().any(|name| name == &item.label);
                        }
                        cx.notify();
                    })),
            );
        }
        let flags: Vec<bool> = self.items.iter().map(|item| item.checked).collect();
        dialog_shell(
            &self.title,
            v_flex()
                .w_full()
                .min_h_0()
                .p_3()
                .gap_2()
                .child(div().text_sm().child(self.prompt.clone()))
                .child(select_row)
                .when(!self.presets.is_empty(), |el| el.child(preset_row))
                .child(body)
                .child(footer(self.tx.clone(), DialogResult::Checks(flags))),
            640.,
            window,
            cx,
        )
    }
}

struct DualView {
    title: String,
    first_title: String,
    first_label: String,
    second_title: String,
    second_label: String,
    first: Vec<CheckItem>,
    second: Vec<CheckItem>,
    tx: Sender<DialogResult>,
}

impl Render for DualView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl DualView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let first = checkbox_column("dev-dual-a", &self.first, true, cx);
        let second = checkbox_column("dev-dual-b", &self.second, false, cx);
        let payload = DialogResult::Dual {
            first: self.first.iter().map(|item| item.checked).collect(),
            second: self.second.iter().map(|item| item.checked).collect(),
        };
        dialog_shell(
            &self.title,
            v_flex()
                .w_full()
                .min_h_0()
                .p_3()
                .gap_2()
                .child(
                    h_flex()
                        .items_stretch()
                        .flex_1()
                        .min_h_0()
                        .gap_3()
                        .child(
                            v_flex()
                                .flex_1()
                                .min_h_0()
                                .gap_1()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(self.first_title.clone()),
                                )
                                .child(div().text_sm().child(self.first_label.clone()))
                                .child(first),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_h_0()
                                .gap_1()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(self.second_title.clone()),
                                )
                                .child(div().text_sm().child(self.second_label.clone()))
                                .child(second),
                        ),
                )
                .child(footer(self.tx.clone(), payload)),
            620.,
            window,
            cx,
        )
    }
}

fn checkbox_column(
    prefix: &str,
    items: &[CheckItem],
    first: bool,
    cx: &mut Context<DualView>,
) -> impl IntoElement {
    let mut col = v_flex()
        .id(SharedString::from(prefix.to_string()))
        .flex_1()
        .min_h_0()
        .overflow_y_scrollbar()
        .gap_1();
    for (index, item) in items.iter().enumerate() {
        col = col.child(
            Checkbox::new(format!("{prefix}-{index}"))
                .label(item.label.clone())
                .checked(item.checked)
                .disabled(item.disabled)
                .on_click(cx.listener(move |this, checked, _, cx| {
                    let list = if first {
                        &mut this.first
                    } else {
                        &mut this.second
                    };
                    if let Some(row) = list.get_mut(index) {
                        if !row.disabled {
                            row.checked = *checked;
                        }
                    }
                    cx.notify();
                })),
        );
    }
    col
}

fn select_row(
    id: String,
    label: &str,
    selected: bool,
    dark: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(SharedString::from(id))
        .px_2()
        .py_1()
        .rounded_md()
        .text_sm()
        .text_color(if dark {
            rgb(0xF3_F3_F3)
        } else {
            rgb(0x1A_1A_1A)
        })
        .when(selected, |el| {
            el.bg(if dark {
                rgb(0x2A_3F_55)
            } else {
                rgb(0xEA_F1_F8)
            })
            .border_1()
            .border_color(rgb(0x3A_78_BC))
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
        .cursor_pointer()
        .on_click(on_click)
        .child(label.to_string())
}

fn dialog_shell(
    title: &str,
    body: impl IntoElement,
    max_height: f32,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let content = v_flex()
        .child(crate::dialog_chrome::title_bar(
            format!("{title} - Harrix Swiss Knife"),
            window,
            cx,
        ))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .w_full()
                .flex()
                .flex_col()
                .child(body),
        );
    crate::dialog_chrome::fit_height(content, max_height, window, cx)
}

fn footer(tx: Sender<DialogResult>, accept: DialogResult) -> impl IntoElement {
    let tx_cancel = tx.clone();
    h_flex()
        .flex_shrink_0()
        .gap_2()
        .child(
            Button::new("dev-cancel")
                .icon(LucideIcon::X)
                .label("Cancel")
                .on_click(move |_, window, _| {
                    let _ = tx_cancel.send(DialogResult::Cancel);
                    window.remove_window();
                }),
        )
        .child(primary_ok("OK", move |window| {
            let payload = match &accept {
                DialogResult::Choice(index) => DialogResult::Choice(*index),
                DialogResult::Checks(flags) => DialogResult::Checks(flags.clone()),
                DialogResult::Dual { first, second } => DialogResult::Dual {
                    first: first.clone(),
                    second: second.clone(),
                },
                DialogResult::Yes => DialogResult::Yes,
                DialogResult::No => DialogResult::No,
                DialogResult::Cancel => DialogResult::Cancel,
            };
            let _ = tx.send(payload);
            window.remove_window();
        }))
}

fn primary_ok(label: &'static str, on_click: impl Fn(&mut Window) + 'static) -> impl IntoElement {
    div()
        .id(SharedString::from(format!("dev-ok-{label}")))
        .h(px(32.))
        .px_3()
        .flex()
        .items_center()
        .gap_1()
        .rounded_md()
        .bg(rgb(0x3A_78_BC))
        .text_sm()
        .text_color(rgb(0xFF_FF_FF))
        .cursor_pointer()
        .hover(|style| style.bg(crate::field_chrome::primary_button_hover()))
        .on_click(move |_, window, _| on_click(window))
        .child(Icon::new(LucideIcon::CircleCheck).text_color(rgb(0xFF_FF_FF)))
        .child(label)
}

pub fn open_choice(
    cx: &mut App,
    dark: bool,
    title: &str,
    prompt: &str,
    items: Vec<ChoiceItem>,
    then: impl FnOnce(&mut App, DialogResult) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    open_dialog(cx, dark, title, 720., 520., {
        let title = title.to_string();
        let prompt = prompt.to_string();
        move |_window, _cx| ListView {
            title,
            prompt,
            items,
            selected: 0,
            tx,
        }
    });
    wait_result(cx, rx, then);
}

pub fn open_yes_no(
    cx: &mut App,
    dark: bool,
    title: &str,
    message: &str,
    then: impl FnOnce(&mut App, DialogResult) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    open_dialog(cx, dark, title, 640., 140., {
        let title = title.to_string();
        let message = message.to_string();
        move |_window, _cx| YesNoView { title, message, tx }
    });
    wait_result(cx, rx, then);
}

pub fn open_checks(
    cx: &mut App,
    dark: bool,
    title: &str,
    prompt: &str,
    items: Vec<CheckItem>,
    presets: Vec<(String, Vec<String>)>,
    then: impl FnOnce(&mut App, DialogResult) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    open_dialog(cx, dark, title, 820., 640., {
        let title = title.to_string();
        let prompt = prompt.to_string();
        move |_window, _cx| ChecksView {
            title,
            prompt,
            items,
            presets,
            tx,
        }
    });
    wait_result(cx, rx, then);
}

pub fn open_dual(
    cx: &mut App,
    dark: bool,
    title: &str,
    first_title: &str,
    first_label: &str,
    first: Vec<CheckItem>,
    second_title: &str,
    second_label: &str,
    second: Vec<CheckItem>,
    then: impl FnOnce(&mut App, DialogResult) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    open_dialog(cx, dark, title, 920., 620., {
        let title = title.to_string();
        let first_title = first_title.to_string();
        let first_label = first_label.to_string();
        let second_title = second_title.to_string();
        let second_label = second_label.to_string();
        move |_window, _cx| DualView {
            title,
            first_title,
            first_label,
            second_title,
            second_label,
            first,
            second,
            tx,
        }
    });
    wait_result(cx, rx, then);
}

fn open_dialog<V: Render>(
    cx: &mut App,
    dark: bool,
    title: &str,
    width: f32,
    height: f32,
    build: impl FnOnce(&mut Window, &mut App) -> V + 'static,
) {
    let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
    let window_title = format!("{title} - Harrix Swiss Knife");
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
            cx.new(|cx| build(window, cx))
        },
    );
}

fn wait_result(
    cx: &mut App,
    rx: std::sync::mpsc::Receiver<DialogResult>,
    then: impl FnOnce(&mut App, DialogResult) + 'static,
) {
    cx.spawn(async move |cx| {
        let received = cx
            .background_executor()
            .spawn(async move { rx.recv() })
            .await;
        let result = received.unwrap_or(DialogResult::Cancel);
        let _ = cx.update(|cx| then(cx, result));
    })
    .detach();
}

pub fn pick_folder(
    cx: &mut App,
    prompt: &str,
    then: impl FnOnce(&mut App, Option<std::path::PathBuf>) + 'static,
) {
    let rx = cx.prompt_for_paths(PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some(prompt.to_string().into()),
    });
    cx.spawn(async move |cx| {
        let path = match rx.await {
            Ok(Ok(Some(paths))) => paths.into_iter().next(),
            _ => None,
        };
        let _ = cx.update(|cx| then(cx, path));
    })
    .detach();
}

pub fn pick_files(
    cx: &mut App,
    prompt: &str,
    then: impl FnOnce(&mut App, Vec<std::path::PathBuf>) + 'static,
) {
    let rx = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: true,
        prompt: Some(prompt.to_string().into()),
    });
    cx.spawn(async move |cx| {
        let paths = match rx.await {
            Ok(Ok(Some(paths))) => paths,
            _ => Vec::new(),
        };
        let _ = cx.update(|cx| then(cx, paths));
    })
    .detach();
}

pub fn pick_file(
    cx: &mut App,
    prompt: &str,
    then: impl FnOnce(&mut App, Option<std::path::PathBuf>) + 'static,
) {
    let rx = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: false,
        prompt: Some(prompt.to_string().into()),
    });
    cx.spawn(async move |cx| {
        let path = match rx.await {
            Ok(Ok(Some(paths))) => paths.into_iter().next(),
            _ => None,
        };
        let _ = cx.update(|cx| then(cx, path));
    })
    .detach();
}
