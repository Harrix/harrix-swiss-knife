//! GPUI dialogs for Android tray actions.

use std::sync::mpsc::Sender;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{Disableable as _, Icon};

use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

const SELECT_FOLDER: &str = "📁 Select folder …";
/// Height of the two lists in the build dialog, about the same as in Python.
const BUILD_LISTS_HEIGHT: f32 = 600.;
/// Same header row above both lists, so that the lists start on one line.
const BUILD_HEADER_HEIGHT: f32 = 32.;

#[derive(Clone)]
pub struct ChoiceItem {
    pub label: String,
    pub description: String,
}

#[derive(Clone)]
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
    /// Row text of the folder list, see [`folder_path`] and [`is_select_folder`].
    pub folder: String,
    pub build_all: bool,
    pub release: bool,
    /// Install target as `kind:key`. An index would go stale when the list changes.
    pub target_id: String,
}

struct ListView {
    title: String,
    prompt: String,
    items: Vec<ChoiceItem>,
    selected: usize,
    focus: FocusHandle,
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
        let mut list = scroll_list("android-choice-list");
        for (index, item) in self.items.iter().enumerate() {
            list = list.child(select_row(
                format!("android-choice-{index}"),
                &item.label,
                &item.description,
                index == self.selected,
                dark,
                cx.listener(move |this, event: &ClickEvent, window, cx| {
                    this.selected = index;
                    if event.click_count() >= 2 {
                        finish(&this.tx, DialogResult::Choice(index), window);
                    } else {
                        cx.notify();
                    }
                }),
            ));
        }
        let on_key = cx.listener(|this, key: &DialogKey, window, cx| match key {
            DialogKey::Accept => finish(&this.tx, DialogResult::Choice(this.selected), window),
            DialogKey::Cancel => finish(&this.tx, DialogResult::Cancel, window),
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
                .child(footer(self.tx.clone(), DialogResult::Choice(self.selected))),
            520.,
            &self.focus,
            on_key,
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
    focus: FocusHandle,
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
        let on_key = cx.listener(|this, key: &DialogKey, window, _| match key {
            DialogKey::Accept => finish(&this.tx, DialogResult::Checkbox(this.checked), window),
            DialogKey::Cancel => finish(&this.tx, DialogResult::Cancel, window),
            DialogKey::Move(_) => {}
        });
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
            &self.focus,
            on_key,
            window,
            cx,
        )
    }
}

struct YesNoView {
    title: String,
    message: String,
    focus: FocusHandle,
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
        let copied = self.message.clone();
        // `No` is the default button in Python, so Enter must not confirm.
        let on_key = cx.listener(|this, key: &DialogKey, window, _| match key {
            DialogKey::Accept | DialogKey::Cancel => finish(&this.tx, DialogResult::No, window),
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
                        .items_start()
                        .gap_3()
                        .child(
                            Icon::new(LucideIcon::CircleQuestionMark)
                                .size(px(28.))
                                .flex_shrink_0()
                                .text_color(rgb(0x3A_78_BC)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_sm()
                                .child(self.message.clone()),
                        ),
                )
                .child(
                    h_flex()
                        .flex_shrink_0()
                        .gap_2()
                        .child(
                            Button::new("android-no")
                                .icon(LucideIcon::X)
                                .label("No")
                                .on_click(move |_, window, _| {
                                    finish(&tx_no, DialogResult::No, window);
                                }),
                        )
                        .child(
                            Button::new("android-copy")
                                .icon(LucideIcon::ClipboardCopy)
                                .label("Copy")
                                .on_click(move |_, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        copied.clone(),
                                    ));
                                }),
                        )
                        .child(primary_ok("Yes", move |window| {
                            finish(&tx_yes, DialogResult::Yes, window);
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
    focus: FocusHandle,
    tx: Sender<DialogResult>,
}

impl BuildView {
    fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.refreshing {
            return;
        }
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
                    .unwrap_or_else(|| default_device_index(&view.devices));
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
        let mut folders = scroll_list("android-folders");
        for (index, folder) in self.folders.iter().enumerate() {
            folders = folders.child(select_row(
                format!("android-folder-{index}"),
                folder,
                "",
                index == self.folder_index,
                dark,
                cx.listener(move |this, event: &ClickEvent, window, cx| {
                    this.folder_index = index;
                    this.clicked(event, window, cx);
                }),
            ));
        }
        let mut devices = scroll_list("android-devices");
        if self.devices.is_empty() {
            devices = devices.child(
                div()
                    .text_sm()
                    .text_color(rgb(0x5C_63_70))
                    .child("No adb devices or AVDs found"),
            );
        }
        for (index, (label, _)) in self.devices.iter().enumerate() {
            devices = devices.child(select_row(
                format!("android-device-{index}"),
                label,
                "",
                index == self.device_index,
                dark,
                cx.listener(move |this, event: &ClickEvent, window, cx| {
                    this.device_index = index;
                    this.clicked(event, window, cx);
                }),
            ));
        }
        let on_key = cx.listener(|this, key: &DialogKey, window, cx| match key {
            DialogKey::Accept => {
                let choice = this.current_choice();
                finish(&this.tx, DialogResult::Build(choice), window);
            }
            DialogKey::Cancel => finish(&this.tx, DialogResult::Cancel, window),
            DialogKey::Move(step) => {
                this.folder_index = step_index(this.folder_index, *step, this.folders.len());
                cx.notify();
            }
        });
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
                        .h(px(BUILD_LISTS_HEIGHT))
                        .flex_shrink(1.)
                        .min_h_0()
                        .gap_4()
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .min_h_0()
                                .gap_2()
                                .child(
                                    h_flex()
                                        .h(px(BUILD_HEADER_HEIGHT))
                                        .child(section_label("Folders", dark)),
                                )
                                .child(list_frame(folders, dark, cx).flex_1())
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
                                            super::persist_variant(&this.root, *checked);
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .min_h_0()
                                .gap_2()
                                .child(
                                    h_flex()
                                        .h(px(BUILD_HEADER_HEIGHT))
                                        .child(section_label("Install device", dark))
                                        .child(div().flex_1())
                                        .child(
                                            Button::new("android-refresh")
                                                .icon(LucideIcon::RefreshCw)
                                                .disabled(self.refreshing)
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
                                .child(list_frame(devices, dark, cx).flex_1()),
                        ),
                )
                .child(footer(
                    self.tx.clone(),
                    DialogResult::Build(self.current_choice()),
                )),
            768.,
            &self.focus,
            on_key,
            window,
            cx,
        )
    }
}

impl BuildView {
    fn current_choice(&self) -> BuildChoice {
        BuildChoice {
            folder: self
                .folders
                .get(self.folder_index)
                .cloned()
                .unwrap_or_default(),
            build_all: self.build_all,
            release: self.release,
            target_id: self
                .devices
                .get(self.device_index)
                .map(|item| item.1.clone())
                .unwrap_or_default(),
        }
    }

    /// A row was clicked and is already selected. A double click also starts the build.
    fn clicked(&mut self, event: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.click_count() >= 2 {
            finish(&self.tx, DialogResult::Build(self.current_choice()), window);
        } else {
            cx.notify();
        }
    }
}

/// Prefer a real device or AVD over the APKs-only row.
fn default_device_index(devices: &[(String, String)]) -> usize {
    devices
        .iter()
        .position(|item| !item.1.starts_with("apk_folder:"))
        .unwrap_or(0)
}

/// Selected row after an arrow key. It stops at both ends like a Qt list.
fn step_index(current: usize, step: isize, len: usize) -> usize {
    current
        .saturating_add_signed(step)
        .min(len.saturating_sub(1))
}

fn finish(tx: &Sender<DialogResult>, result: DialogResult, window: &mut Window) {
    let _ = tx.send(result);
    window.remove_window();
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

/// Scrolling column of rows. Put it into [`list_frame`].
fn scroll_list(id: &'static str) -> Stateful<crate::identity_menu::IdentityDiv> {
    v_flex().id(id).flex_1().min_h_0().gap_1()
}

/// Bordered list background, as around a Qt list.
fn list_frame(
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
        .child(list.overflow_y_scrollbar())
}

fn select_row(
    id: String,
    label: &str,
    description: &str,
    selected: bool,
    dark: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    v_flex()
        .id(SharedString::from(id))
        .flex_shrink_0()
        .px_2()
        .py_1p5()
        .rounded_md()
        .text_sm()
        .text_color(if dark {
            rgb(0xF3_F3_F3)
        } else {
            rgb(0x1A_1A_1A)
        })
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
                    .text_color(if dark {
                        rgb(0xA1_A7_B3)
                    } else {
                        rgb(0x5C_63_70)
                    })
                    .child(description.to_string()),
            )
        })
}

/// Keys that work in every Python dialog too.
enum DialogKey {
    Accept,
    Cancel,
    Move(isize),
}

#[allow(clippy::too_many_arguments)]
fn dialog_shell(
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
        .child(body);
    crate::dialog_chrome::fit_height(content, max_height, window, cx)
}

fn footer(tx: Sender<DialogResult>, accept: DialogResult) -> impl IntoElement {
    let tx_cancel = tx.clone();
    h_flex()
        .flex_shrink_0()
        .gap_2()
        .child(
            Button::new("android-cancel")
                .icon(LucideIcon::X)
                .label("Cancel")
                .on_click(move |_, window, _| finish(&tx_cancel, DialogResult::Cancel, window)),
        )
        .child(primary_ok("OK", move |window| {
            finish(&tx, accept.clone(), window);
        }))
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

/// Path of a folder row, with Windows separators as Python `Path` prints it.
pub fn folder_path(label: &str) -> std::path::PathBuf {
    let text = label.strip_prefix("📁 ").unwrap_or(label);
    crate::icons_catalog::plain_path(std::path::Path::new(text))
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
        move |focus| ListView {
            title,
            prompt,
            items,
            selected,
            focus,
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
        move |focus| CheckboxView {
            title,
            prompt,
            choice,
            checked,
            focus,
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
        move |focus| YesNoView {
            title,
            message,
            focus,
            tx,
        }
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
    let device_index = default_device_index(&devices);
    open_dialog(cx, dark, SELECT_FOLDER, 1024., 768., move |focus| {
        BuildView {
            title: SELECT_FOLDER.into(),
            folders,
            folder_index,
            devices,
            device_index,
            build_all: false,
            release,
            refreshing: false,
            root,
            focus,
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
    build: impl FnOnce(FocusHandle) -> V + 'static,
) {
    let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
    let window_title = format!("{title} - Harrix Swiss Knife");
    let options = crate::dialog_chrome::window_options(bounds, window_title.clone());
    let _ = gpui_kit::open_window(options, cx, move |window, cx| {
        crate::dialog_chrome::apply_taskbar_chrome(window, &window_title);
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
        cx.new(|_| build(focus))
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

#[cfg(test)]
mod tests {
    use super::{default_device_index, folder_path, is_select_folder, step_index, SELECT_FOLDER};

    #[test]
    fn arrow_keys_stop_at_list_ends() {
        assert_eq!(step_index(0, -1, 3), 0);
        assert_eq!(step_index(0, 1, 3), 1);
        assert_eq!(step_index(2, 1, 3), 2);
        assert_eq!(step_index(0, 1, 0), 0);
    }

    #[test]
    fn real_device_is_preselected() {
        let apk = ("APKs only".to_string(), "apk_folder:outputs".to_string());
        let phone = ("Phone".to_string(), "adb:123".to_string());
        assert_eq!(default_device_index(&[apk.clone(), phone]), 1);
        assert_eq!(default_device_index(&[apk]), 0);
    }

    #[test]
    fn folder_row_becomes_path() {
        let path = folder_path("📁 D:/GitHub/app");
        if cfg!(windows) {
            assert_eq!(path, std::path::PathBuf::from(r"D:\GitHub\app"));
        }
        assert!(is_select_folder(SELECT_FOLDER));
    }
}
