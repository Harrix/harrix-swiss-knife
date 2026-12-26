//! Window that collects pictures: files, drag and drop, clipboard and screenshots.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::Arc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::Theme;
use gpui_kit::component::{Disableable as _, Sizable as _};

use crate::dialog_parts::{finish, main_text, muted_text, open_dialog, wait_result};
use crate::identity_menu::{div, h_flex, v_flex};
use crate::path_picker::{self, Filters, PathRequest};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

const WIDTH: f32 = 720.;
const HEIGHT: f32 = 560.;
const THUMB: f32 = 168.;
/// Raster side of a thumbnail, enough for a display scale of 200%.
const THUMB_RASTER: u32 = 320;
const EXTENSIONS: [&str; 8] = ["png", "jpg", "jpeg", "gif", "bmp", "svg", "webp", "avif"];
const FILTERS: Filters = &[
    (
        "Images",
        "*.png;*.jpg;*.jpeg;*.gif;*.bmp;*.svg;*.webp;*.avif",
    ),
    ("All files", "*.*"),
];

enum Preview {
    Loading,
    Ready(Arc<RenderImage>),
    Failed,
}

struct Picture {
    path: PathBuf,
    preview: Preview,
}

struct ImagePickerView {
    title: String,
    start: PathBuf,
    pictures: Vec<Picture>,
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
        let empty = self.pictures.is_empty();
        v_flex()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let key = &event.keystroke;
                match key.key.as_str() {
                    "escape" => window.remove_window(),
                    "enter" if this.focus.is_focused(window) => this.accept(window),
                    "v" if key.modifiers.secondary(cx) => this.paste(cx),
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
                    .child(self.drop_zone(dark, cx))
                    .child(
                        h_flex()
                            .flex_shrink_0()
                            .gap_2()
                            .child(
                                Button::new("pictures-add")
                                    .icon(LucideIcon::Plus)
                                    .label("Add Images")
                                    .on_click(cx.listener(|this, _, _, cx| this.browse(cx))),
                            )
                            .child(
                                Button::new("pictures-screenshot")
                                    .icon(LucideIcon::Camera)
                                    .label("Screenshot")
                                    .on_click(cx.listener(|_, _, window, cx| {
                                        Self::take_screenshot(window, cx);
                                    })),
                            )
                            .child(
                                Button::new("pictures-paste")
                                    .icon(LucideIcon::ClipboardPaste)
                                    .label("Paste")
                                    .on_click(cx.listener(|this, _, _, cx| this.paste(cx))),
                            )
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
                                        cx.listener(|this, _, window, _| this.accept(window)),
                                    ),
                            ),
                    ),
            )
    }

    fn drop_zone(&self, dark: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let empty = self.pictures.is_empty();
        let mut thumbs = h_flex().w_full().flex_wrap().items_start().gap_2().p_3();
        for index in 0..self.pictures.len() {
            thumbs = thumbs.child(self.thumbnail(index, dark, cx));
        }
        v_flex()
            .id("pictures-drop")
            .flex_1()
            .min_h_0()
            .w_full()
            .rounded(px(10.))
            .border_2()
            .border_dashed()
            .border_color(if dark {
                rgb(0x3A_3A_3A)
            } else {
                rgb(0xDB_DB_DB)
            })
            .bg(crate::field_chrome::field_fill(cx))
            .drag_over::<ExternalPaths>(|style, _, _, _| style.border_color(rgb(0x3A_78_BC)))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                this.add(paths.paths().to_vec(), cx);
            }))
            .when(empty, |el| {
                el.items_center().justify_center().child(
                    div()
                        .text_sm()
                        .text_color(muted_text(dark))
                        .child("Drag and drop images here, or paste (Ctrl+V)"),
                )
            })
            .when(!empty, |el| {
                el.child(
                    v_flex()
                        .id("pictures-scroll")
                        .size_full()
                        .child(thumbs)
                        .overflow_y_scrollbar(),
                )
            })
    }

    fn thumbnail(&self, index: usize, dark: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let picture = &self.pictures[index];
        let name = picture
            .path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let preview = match &picture.preview {
            Preview::Ready(image) => img(Arc::clone(image))
                .size_full()
                .object_fit(ObjectFit::Contain)
                .into_any_element(),
            Preview::Loading => div().into_any_element(),
            Preview::Failed => div()
                .text_xs()
                .text_color(muted_text(dark))
                .child("No preview")
                .into_any_element(),
        };
        v_flex()
            .relative()
            .flex_shrink_0()
            .w(px(THUMB))
            .h(px(THUMB))
            .p_1()
            .gap_1()
            .rounded_md()
            .border_1()
            .border_color(if dark {
                rgb(0x3A_3A_3A)
            } else {
                rgb(0xDB_DB_DB)
            })
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(preview),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .w_full()
                    .truncate()
                    .text_xs()
                    .text_color(muted_text(dark))
                    .child(name),
            )
            .child(
                div().absolute().top_1().right_1().child(
                    Button::new(("picture-remove", index))
                        .small()
                        .icon(LucideIcon::X)
                        .tooltip("Remove")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.pictures.remove(index);
                            cx.notify();
                        })),
                ),
            )
    }

    fn accept(&mut self, window: &mut Window) {
        if self.pictures.is_empty() {
            return;
        }
        let pictures = std::mem::take(&mut self.pictures);
        let paths = pictures.into_iter().map(|picture| picture.path).collect();
        finish(&self.tx, paths, window);
    }

    /// Append pictures. Other files and repeats are skipped.
    fn add(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        for path in paths {
            let known = self.pictures.iter().any(|picture| picture.path == path);
            if known || !is_picture(&path) {
                continue;
            }
            self.pictures.push(Picture {
                path: path.clone(),
                preview: Preview::Loading,
            });
            cx.spawn(async move |this, cx| {
                let source = path.clone();
                let raster = cx
                    .background_executor()
                    .spawn(async move {
                        let image = crate::image_decode::thumbnail(&source, THUMB_RASTER).ok()?;
                        let (width, height) = image.dimensions();
                        crate::screenshot::rgba_to_render_image(width, height, image.as_raw())
                    })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    let picture = this.pictures.iter_mut().find(|item| item.path == path);
                    if let Some(picture) = picture {
                        picture.preview = raster.map_or(Preview::Failed, Preview::Ready);
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    /// Add copied files, or save a copied picture to a temporary file.
    fn paste(&mut self, cx: &mut Context<Self>) {
        let files: Vec<PathBuf> = cx
            .read_from_clipboard()
            .into_iter()
            .flat_map(ClipboardItem::into_entries)
            .filter_map(|entry| match entry {
                ClipboardEntry::ExternalPaths(files) => Some(files.paths().to_vec()),
                _ => None,
            })
            .flatten()
            .filter(|path| is_picture(path))
            .collect();
        if !files.is_empty() {
            return self.add(files, cx);
        }
        let image = crate::clipboard_image::read_image(cx).and_then(|(bytes, mime)| {
            crate::images::optimize::clipboard_bytes_to_png(&bytes, &mime).ok()
        });
        match image {
            Some(png) => self.add_png(&png, cx),
            None => {
                crate::toast::show(cx, "❌ No image found in the clipboard", 2000, true);
            }
        }
    }

    fn add_png(&mut self, png: &[u8], cx: &mut Context<Self>) {
        let folder = crate::images::optimize::temp_folder("hsk_picture");
        let path = folder.join("image.png");
        let saved = std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(&path, png));
        match saved {
            Ok(()) => self.add(vec![path], cx),
            Err(err) => {
                crate::toast::show(cx, &format!("❌ {err}"), 3000, false);
            }
        }
    }

    fn browse(&mut self, cx: &mut Context<Self>) {
        let request = PathRequest {
            title: "Select Images".into(),
            start: self.start.clone(),
            multiple: true,
            filters: FILTERS,
            ..Default::default()
        };
        let view = cx.weak_entity();
        path_picker::ask_paths(cx, request, move |cx, paths| {
            let _ = view.update(cx, |view, cx| view.add(paths, cx));
        });
    }

    /// The capture hides this window, so it starts after the click is handled.
    fn take_screenshot(window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.weak_entity();
        window.defer(cx, move |_, cx| {
            crate::screenshot::capture_image(cx, move |cx, png| {
                if let Some(png) = png {
                    let _ = view.update(cx, |view, cx| view.add_png(&png, cx));
                }
            });
        });
    }
}

fn is_picture(path: &Path) -> bool {
    let extension = path.extension().unwrap_or_default().to_string_lossy();
    EXTENSIONS.contains(&extension.to_lowercase().as_str()) && path.is_file()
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
    open_dialog(cx, dark, title, WIDTH, HEIGHT, move |focus| {
        ImagePickerView {
            title: view_title,
            start,
            pictures: Vec::new(),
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
