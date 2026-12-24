//! GPUI dialogs for Android tray actions.

use std::sync::mpsc::Sender;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::{Theme, ThemeMode};

use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

const SELECT_FOLDER: &str = "📁 Select folder …";

#[derive(Clone)]
pub struct ChoiceItem {
    pub label: String,
    pub description: String,
}

pub enum DialogResult {
    Cancel,
    Choice(usize),
    Checkbox(bool),
    Yes,
    No,
    Build(BuildChoice),
}

#[derive(Clone)]
pub struct BuildChoice {
    pub folder_index: usize,
    pub build_all: bool,
    pub release: bool,
    pub device_index: usize,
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
        let dark = Theme::global(cx).is_dark();
        let mut list = v_flex()
            .id("android-choice-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scrollbar()
            .gap_1();
        for (index, item) in self.items.iter().enumerate() {
            let selected = index == self.selected;
            let tx = self.tx.clone();
            list = list.child(
                v_flex()
                    .id(SharedString::from(format!("android-choice-{index}")))
                    .px_2()
                    .py_1()
                    .rounded_md()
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
                    .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                        this.selected = index;
                        if event.click_count() >= 2 {
                            let _ = tx.send(DialogResult::Choice(index));
                            window.remove_window();
                        } else {
                            cx.notify();
                        }
                    }))
                    .child(div().text_sm().child(item.label.clone()))
                    .when(!item.description.is_empty(), |el| {
                        el.child(
                            div()
                                .text_xs()
                                .text_color(if dark {
                                    rgb(0xA1_A7_B3)
                                } else {
                                    rgb(0x5C_63_70)
                                })
                                .child(item.description.clone()),
                        )
                    }),
            );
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

struct CheckboxView {
    title: String,
    prompt: String,
    choice: String,
    checked: bool,
    tx: Sender<DialogResult>,
}

impl Render for CheckboxView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl CheckboxView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        dialog_shell(
            &self.title,
            v_flex()
                .w_full()
                .min_h_0()
                .p_3()
                .gap_3()
                .child(div().text_sm().child(self.prompt.clone()))
                .child(
                    Checkbox::new("android-studio")
                        .label(self.choice.clone())
                        .checked(self.checked)
                        .on_click(cx.listener(|this, checked: &bool, _, cx| {
                            this.checked = *checked;
                            cx.notify();
                        })),
                )
                .child(footer(
                    self.tx.clone(),
                    DialogResult::Checkbox(self.checked),
                )),
            720.,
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
                        .justify_end()
                        .child(
                            Button::new("android-no")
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

pub struct BuildView {
    title: String,
    folders: Vec<String>,
    folder_index: usize,
    devices: Vec<(String, String)>,
    device_index: usize,
    build_all: bool,
    release: bool,
    refreshing: bool,
    root: std::path::PathBuf,
    tx: Sender<DialogResult>,
}

impl BuildView {
    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.refreshing = true;
        cx.notify();
        let root = self.root.clone();
        cx.spawn(async move |this, cx| {
            let devices = cx
                .background_executor()
                .spawn(async move { super::collect_install_targets(&root) })
                .await;
            let _ = this.update(cx, |view, cx| {
                let prefer = view
                    .devices
                    .get(view.device_index)
                    .map(|item| item.1.clone());
                view.devices = devices;
                view.device_index = prefer
                    .and_then(|id| view.devices.iter().position(|item| item.1 == id))
                    .unwrap_or(0);
                view.refreshing = false;
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for BuildView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl BuildView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let mut folders = v_flex()
            .id("android-folders")
            .flex_1()
            .min_h_0()
            .overflow_y_scrollbar()
            .gap_1()
            .p_1()
            .rounded_md()
            .border_1()
            .border_color(if dark {
                rgb(0x3A_3A_3A)
            } else {
                rgb(0xDB_DB_DB)
            })
            .bg(if dark {
                rgb(0x20_20_20)
            } else {
                rgb(0xFF_FF_FF)
            });
        for (index, folder) in self.folders.iter().enumerate() {
            let selected = index == self.folder_index;
            let tx = self.tx.clone();
            let choice = self.current_choice();
            folders = folders.child(select_row(
                format!("android-folder-{index}"),
                folder,
                selected,
                dark,
                cx.listener(move |this, event: &ClickEvent, window, cx| {
                    this.folder_index = index;
                    if event.click_count() >= 2 {
                        let mut accepted = choice.clone();
                        accepted.folder_index = index;
                        let _ = tx.send(DialogResult::Build(accepted));
                        window.remove_window();
                    } else {
                        cx.notify();
                    }
                }),
            ));
        }
        let mut devices = v_flex()
            .id("android-devices")
            .flex_1()
            .min_h_0()
            .overflow_y_scrollbar()
            .gap_1()
            .p_1()
            .rounded_md()
            .border_1()
            .border_color(if dark {
                rgb(0x3A_3A_3A)
            } else {
                rgb(0xDB_DB_DB)
            })
            .bg(if dark {
                rgb(0x20_20_20)
            } else {
                rgb(0xFF_FF_FF)
            });
        if self.devices.is_empty() {
            devices = devices.child(
                div()
                    .text_sm()
                    .text_color(rgb(0x5C_63_70))
                    .child("No adb devices or AVDs found"),
            );
        }
        for (index, (label, _)) in self.devices.iter().enumerate() {
            let selected = index == self.device_index;
            let tx = self.tx.clone();
            let choice = self.current_choice();
            devices = devices.child(select_row(
                format!("android-device-{index}"),
                label,
                selected,
                dark,
                cx.listener(move |this, event: &ClickEvent, window, cx| {
                    this.device_index = index;
                    if event.click_count() >= 2 {
                        let mut accepted = choice.clone();
                        accepted.device_index = index;
                        let _ = tx.send(DialogResult::Build(accepted));
                        window.remove_window();
                    } else {
                        cx.notify();
                    }
                }),
            ));
        }
        dialog_shell(
            &self.title,
            v_flex()
                .w_full()
                .min_h_0()
                .p_4()
                .gap_3()
                .child(
                    h_flex()
                        .items_stretch()
                        .flex_1()
                        .min_h_0()
                        .gap_4()
                        .child(
                            v_flex()
                                .flex_1()
                                .min_h_0()
                                .gap_2()
                                .child(section_label("Folders", dark))
                                .child(folders)
                                .child(
                                    Checkbox::new("android-build-all")
                                        .label("Build and install all projects sequentially")
                                        .checked(self.build_all)
                                        .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                            this.build_all = *checked;
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Checkbox::new("android-release")
                                        .label("Release")
                                        .checked(self.release)
                                        .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                            this.release = *checked;
                                            persist_variant(&this.root, *checked);
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_h_0()
                                .gap_2()
                                .child(
                                    h_flex()
                                        .items_center()
                                        .child(section_label("Install device", dark))
                                        .child(div().flex_1())
                                        .child(
                                            Button::new("android-refresh")
                                                .icon(LucideIcon::RefreshCw)
                                                .label(if self.refreshing {
                                                    "Refreshing…"
                                                } else {
                                                    "Refresh devices"
                                                })
                                                .on_click(
                                                    cx.listener(|this, _, _, cx| this.refresh(cx)),
                                                ),
                                        ),
                                )
                                .child(devices),
                        ),
                )
                .child(footer(
                    self.tx.clone(),
                    DialogResult::Build(self.current_choice()),
                )),
            768.,
            window,
            cx,
        )
    }
}

impl BuildView {
    fn current_choice(&self) -> BuildChoice {
        BuildChoice {
            folder_index: self.folder_index,
            build_all: self.build_all,
            release: self.release,
            device_index: self.device_index,
        }
    }
}

fn persist_variant(root: &std::path::Path, release: bool) {
    let key = if release { "release" } else { "debug" };
    let path = root.join("config").join("config.json");
    let _ = harrix_rslib::dev::config_update_value(
        "android_build_variant",
        serde_json::json!(key),
        path,
        false,
    );
}

fn section_label(text: &'static str, dark: bool) -> impl IntoElement {
    div()
        .text_sm()
        .text_color(if dark {
            rgb(0xF3_F3_F3)
        } else {
            rgb(0x1A_1A_1A)
        })
        .child(text)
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
        .py_1p5()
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
            el.border_1()
                .border_color(gpui_kit::transparent_black())
                .hover(|style| {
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
    let dark = Theme::global(cx).is_dark();
    let content = v_flex()
        .bg(if dark {
            rgb(0x20_20_20)
        } else {
            rgb(0xFF_FF_FF)
        })
        .child(crate::dialog_chrome::title_bar(
            format!("{title} - Harrix Swiss Knife"),
            window,
            cx,
        ))
        .child(body);
    crate::dialog_chrome::fit_height(content, max_height, window, cx)
}

fn footer(tx: Sender<DialogResult>, accept: DialogResult) -> impl IntoElement {
    let tx_cancel = tx.clone();
    h_flex()
        .gap_2()
        .child(
            Button::new("android-cancel")
                .icon(LucideIcon::X)
                .label("Cancel")
                .on_click(move |_, window, _| {
                    let _ = tx_cancel.send(DialogResult::Cancel);
                    window.remove_window();
                }),
        )
        .child(
            Button::new("android-ok")
                .primary()
                .icon(LucideIcon::CircleCheck)
                .label("OK")
                .tooltip("OK")
                .on_click(move |_, window, _| {
                    let payload = match &accept {
                        DialogResult::Choice(index) => DialogResult::Choice(*index),
                        DialogResult::Checkbox(checked) => DialogResult::Checkbox(*checked),
                        DialogResult::Build(choice) => DialogResult::Build(choice.clone()),
                        DialogResult::Yes => DialogResult::Yes,
                        DialogResult::No => DialogResult::No,
                        DialogResult::Cancel => DialogResult::Cancel,
                    };
                    let _ = tx.send(payload);
                    window.remove_window();
                }),
        )
}

fn primary_ok(label: &'static str, on_click: impl Fn(&mut Window) + 'static) -> impl IntoElement {
    Button::new(SharedString::from(format!("android-ok-{label}")))
        .primary()
        .icon(LucideIcon::CircleCheck)
        .label(label)
        .on_click(move |_, window, _| on_click(window))
}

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

pub fn is_select_folder(label: &str) -> bool {
    label == SELECT_FOLDER
}

pub fn strip_folder_prefix(label: &str) -> String {
    label.strip_prefix("📁 ").unwrap_or(label).to_string()
}

pub fn open_choice(
    cx: &mut App,
    dark: bool,
    title: &str,
    prompt: &str,
    items: Vec<ChoiceItem>,
    selected: usize,
    then: impl FnOnce(&mut App, DialogResult) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    open_dialog(cx, dark, title, 720., 420., {
        let title = title.to_string();
        let prompt = prompt.to_string();
        move |_window, _cx| ListView {
            title,
            prompt,
            items,
            selected,
            tx,
        }
    });
    wait_result(cx, rx, then);
}

pub fn open_checkbox(
    cx: &mut App,
    dark: bool,
    title: &str,
    prompt: &str,
    choice: &str,
    checked: bool,
    then: impl FnOnce(&mut App, DialogResult) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    open_dialog(cx, dark, title, 720., 180., {
        let title = title.to_string();
        let prompt = prompt.to_string();
        let choice = choice.to_string();
        move |_window, _cx| CheckboxView {
            title,
            prompt,
            choice,
            checked,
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

pub fn open_build(
    cx: &mut App,
    dark: bool,
    root: std::path::PathBuf,
    folders: Vec<String>,
    devices: Vec<(String, String)>,
    release: bool,
    then: impl FnOnce(&mut App, DialogResult) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let folder_index = if folders.len() > 1 { 1 } else { 0 };
    let device_index = devices
        .iter()
        .position(|item| !item.1.starts_with("apk_folder:"))
        .unwrap_or(0);
    open_dialog(cx, dark, SELECT_FOLDER, 1024., 768., move |_window, _cx| {
        BuildView {
            title: "📁 Select folder …".into(),
            folders,
            folder_index,
            devices,
            device_index,
            build_all: false,
            release,
            refreshing: false,
            root,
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
    let mut options = crate::dialog_chrome::window_options(bounds, window_title.clone());
    options.window_background = WindowBackgroundAppearance::Opaque;
    let _ = gpui_kit::open_window(options, cx, move |window, cx| {
        crate::dialog_chrome::apply_taskbar_chrome(window, &window_title);
        window.set_background_appearance(WindowBackgroundAppearance::Opaque);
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
        cx.new(|cx| build(window, cx))
    });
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
