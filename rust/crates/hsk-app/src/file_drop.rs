//! Window that collects files by drag and drop or with the file picker.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::theme::Theme;

use crate::dialog_parts::{
    dialog_shell, finish, list_frame, main_text, muted_text, open_dialog, primary_ok_with,
    scroll_list, wait_result, DialogKey,
};
use crate::identity_menu::{div, h_flex, v_flex};
use crate::path_picker::{self, Filters, PathRequest};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Tallest list of chosen files before it starts to scroll.
const FILES_HEIGHT: f32 = 160.;

struct FileDropView {
    title: String,
    start: PathBuf,
    filters: Filters,
    files: Vec<PathBuf>,
    focus: FocusHandle,
    tx: Sender<Vec<PathBuf>>,
}

impl Render for FileDropView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl FileDropView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let on_key = cx.listener(|this, key: &DialogKey, window, _| match key {
            DialogKey::Accept => this.accept(window),
            DialogKey::Cancel => window.remove_window(),
            DialogKey::Move(_) => {}
        });
        let mut list = scroll_list("drop-files");
        for file in &self.files {
            list = list.child(
                div()
                    .flex_shrink_0()
                    .px_2()
                    .text_sm()
                    .child(file.display().to_string()),
            );
        }
        dialog_shell(
            &self.title,
            v_flex()
                .w_full()
                .min_h_0()
                .p_3()
                .gap_3()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::BOLD)
                        .text_color(main_text(dark))
                        .child("Select files for processing"),
                )
                .child(
                    div()
                        .id("drop-zone")
                        .w_full()
                        .h(px(150.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(10.))
                        .border_2()
                        .border_dashed()
                        .border_color(if dark {
                            rgb(0x3A_3A_3A)
                        } else {
                            rgb(0xDB_DB_DB)
                        })
                        .bg(crate::field_chrome::field_fill(cx))
                        .text_sm()
                        .text_color(muted_text(dark))
                        .child("Drag files here or click 'Select Files' button")
                        .drag_over::<ExternalPaths>(|style, _, _, _| {
                            style.border_color(rgb(0x3A_78_BC))
                        })
                        .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                            this.add(paths.paths().to_vec());
                            cx.notify();
                        })),
                )
                .when(!self.files.is_empty(), |el| {
                    el.child(list_frame(list, dark, cx).max_h(px(FILES_HEIGHT)))
                })
                .child(
                    h_flex()
                        .flex_shrink_0()
                        .gap_2()
                        .child(
                            Button::new("drop-select")
                                .icon(LucideIcon::Folder)
                                .label("Select Files")
                                .on_click(cx.listener(|this, _, _, cx| this.browse(cx))),
                        )
                        .child(
                            Button::new("drop-clear")
                                .danger()
                                .icon(LucideIcon::Broom)
                                .label("Clear")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.files.clear();
                                    cx.notify();
                                })),
                        )
                        .child(div().flex_1())
                        .child(
                            Button::new("drop-cancel")
                                .icon(LucideIcon::X)
                                .label("Cancel")
                                .on_click(|_, window, _| window.remove_window()),
                        )
                        .child(primary_ok_with(
                            "OK",
                            cx.listener(|this, _: &ClickEvent, window, _| this.accept(window)),
                        )),
                ),
            640.,
            &self.focus,
            on_key,
            window,
            cx,
        )
    }

    fn accept(&mut self, window: &mut Window) {
        finish(&self.tx, std::mem::take(&mut self.files), window);
    }

    fn add(&mut self, paths: Vec<PathBuf>) {
        add_files(&mut self.files, paths);
    }

    fn browse(&mut self, cx: &mut Context<Self>) {
        let request = PathRequest {
            title: "Select Files".into(),
            start: self.start.clone(),
            multiple: true,
            filters: self.filters,
            ..Default::default()
        };
        let view = cx.weak_entity();
        path_picker::ask_paths(cx, request, move |cx, paths| {
            let _ = view.update(cx, |view, cx| {
                view.add(paths);
                cx.notify();
            });
        });
    }
}

/// Append new files. Folders and files that are already in the list are skipped.
fn add_files(files: &mut Vec<PathBuf>, paths: Vec<PathBuf>) {
    for path in paths {
        if Path::is_file(&path) && !files.contains(&path) {
            files.push(path);
        }
    }
}

/// Collect files, then run `then`. Nothing happens on cancel or with an empty list.
pub fn open(
    cx: &mut App,
    dark: bool,
    title: &str,
    start: PathBuf,
    filters: Filters,
    then: impl FnOnce(&mut App, Vec<PathBuf>) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let view_title = title.to_string();
    open_dialog(cx, dark, title, 720., 300., move |focus| FileDropView {
        title: view_title,
        start,
        filters,
        files: Vec::new(),
        focus,
        tx,
    });
    wait_result(cx, rx, |cx, files: Option<Vec<PathBuf>>| {
        if let Some(files) = files.filter(|files| !files.is_empty()) {
            then(cx, files);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::add_files;

    #[test]
    fn folders_and_repeats_are_skipped() {
        let root = std::env::temp_dir().join(format!("hsk-drop-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let file = root.join("a.pdf");
        std::fs::write(&file, "x").unwrap();
        let mut files = Vec::new();
        add_files(&mut files, vec![file.clone(), root.clone(), file.clone()]);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(files, [file]);
    }
}
