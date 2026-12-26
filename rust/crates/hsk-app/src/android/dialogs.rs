//! GPUI dialogs for Android tray actions.

use std::sync::mpsc::Sender;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::theme::Theme;
use gpui_kit::component::Disableable as _;

use crate::dialog_parts::{
    self, dialog_shell, finish, footer, list_frame, open_dialog, scroll_list, select_row,
    step_index, wait_result, DialogKey, SELECT_FOLDER,
};
pub use crate::dialog_parts::{folder_choices, ChoiceItem};
use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::*;

/// Height of the two lists in the build dialog, about the same as in Python.
const BUILD_LISTS_HEIGHT: f32 = 600.;
/// Same header row above both lists, so that the lists start on one line.
const BUILD_HEADER_HEIGHT: f32 = 32.;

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
    dialog_parts::open_list(cx, dark, title, prompt, items, selected, |cx, index| {
        then(cx, index.map_or(DialogResult::Cancel, DialogResult::Choice));
    });
}

pub fn open_yes_no(
    cx: &mut App,
    dark: bool,
    title: &str,
    message: &str,
    then: impl FnOnce(&mut App, DialogResult) + 'static,
) {
    let buttons = dialog_parts::YES_NO;
    dialog_parts::open_question(cx, dark, title, message, buttons, |cx, yes| {
        let result = if yes {
            DialogResult::Yes
        } else {
            DialogResult::No
        };
        then(cx, result);
    });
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
    wait_result(cx, rx, |cx, result| {
        let result = result.unwrap_or(DialogResult::Cancel);
        if matches!(result, DialogResult::Cancel) {
            crate::bg_jobs::mark_cancelled();
        }
        then(cx, result);
    });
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
    wait_result(cx, rx, |cx, result| {
        let result = result.unwrap_or(DialogResult::Cancel);
        if matches!(result, DialogResult::Cancel) {
            crate::bg_jobs::mark_cancelled();
        }
        then(cx, result);
    });
}

#[cfg(test)]
mod tests {
    use super::{default_device_index, folder_path, is_select_folder, SELECT_FOLDER};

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
