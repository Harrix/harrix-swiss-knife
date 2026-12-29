//! Pictures collected from files, drag and drop, the clipboard and screenshots.
//!
//! The owner puts [`PictureList::zone`] and [`PictureList::buttons`] into its own layout.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::Theme;
use gpui_kit::component::Sizable as _;

use crate::dialog_parts::muted_text;
use crate::identity_menu::{div, h_flex, v_flex};
use crate::path_picker::{self, Filters, PathRequest};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

const THUMB: f32 = 168.;
const SMALL_THUMB: f32 = 120.;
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

pub struct Picture {
    pub path: PathBuf,
    /// Link of a picture that a note has already.
    pub note_path: Option<String>,
    /// The picture of a note will be deleted on saving.
    pub removed: bool,
    preview: Preview,
}

pub enum PictureEvent {
    Added(Vec<PathBuf>),
    Changed,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ZoneSize {
    /// Take the free height of the window and scroll.
    Fill,
    /// Take the height of the pictures, as a field of a form.
    Content,
}

pub struct PictureList {
    pictures: Vec<Picture>,
    start: PathBuf,
    single: bool,
    size: ZoneSize,
    hint: Option<&'static str>,
}

impl EventEmitter<PictureEvent> for PictureList {}

impl PictureList {
    pub fn new(start: PathBuf, single: bool, size: ZoneSize) -> Self {
        Self {
            pictures: Vec::new(),
            start,
            single,
            size,
            hint: None,
        }
    }

    /// Text of the empty zone.
    pub fn hint(mut self, hint: &'static str) -> Self {
        self.hint = Some(hint);
        self
    }

    pub fn pictures(&self) -> &[Picture] {
        &self.pictures
    }

    /// Paths without the removed ones.
    pub fn paths(&self) -> Vec<PathBuf> {
        let kept = self.pictures.iter().filter(|picture| !picture.removed);
        kept.map(|picture| picture.path.clone()).collect()
    }

    /// Replace all pictures with those of a note: `(file, link)`.
    pub fn set_note_pictures(&mut self, pictures: Vec<(PathBuf, String)>, cx: &mut Context<Self>) {
        self.pictures.clear();
        for (path, link) in pictures {
            self.push(path, Some(link), cx);
        }
        cx.notify();
    }

    /// Append pictures. Other files and repeats are skipped.
    pub fn add(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let mut added = Vec::new();
        for path in paths {
            let known = self.pictures.iter().any(|picture| picture.path == path);
            if !known && !added.contains(&path) && is_picture(&path) {
                added.push(path);
            }
        }
        if self.single {
            added.truncate(1);
            if !added.is_empty() {
                self.pictures.retain(|picture| picture.note_path.is_some());
                for picture in &mut self.pictures {
                    picture.removed = true;
                }
            }
        }
        if added.is_empty() {
            return;
        }
        for path in &added {
            self.push(path.clone(), None, cx);
        }
        cx.emit(PictureEvent::Added(added));
        cx.notify();
    }

    fn push(&mut self, path: PathBuf, note_path: Option<String>, cx: &mut Context<Self>) {
        self.pictures.push(Picture {
            path: path.clone(),
            note_path,
            removed: false,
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

    /// Add copied files, or save a copied picture to a temporary file.
    /// Returns `false` when the clipboard has no pictures.
    pub fn paste(&mut self, cx: &mut Context<Self>) -> bool {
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
            self.add(files, cx);
            return true;
        }
        let image = crate::clipboard_image::read_image(cx).and_then(|(bytes, mime)| {
            crate::images::optimize::clipboard_bytes_to_png(&bytes, &mime).ok()
        });
        if let Some(png) = &image {
            self.add_png(png, cx);
        }
        image.is_some()
    }

    pub fn add_png(&mut self, png: &[u8], cx: &mut Context<Self>) {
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
            multiple: !self.single,
            filters: FILTERS,
            from_dialog: true,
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

    /// A new picture leaves the list; a picture of a note is only marked.
    fn toggle_removed(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(picture) = self.pictures.get_mut(index) else {
            return;
        };
        if picture.note_path.is_some() {
            picture.removed = !picture.removed;
            if self.single && !picture.removed {
                self.pictures.retain(|picture| picture.note_path.is_some());
            }
        } else {
            self.pictures.remove(index);
        }
        cx.emit(PictureEvent::Changed);
        cx.notify();
    }

    /// Buttons that add pictures.
    pub fn buttons(&self, cx: &mut Context<Self>) -> [Button; 3] {
        let id = cx.entity_id();
        let small = self.size == ZoneSize::Content;
        let button = |name: &'static str, icon: LucideIcon, label: &'static str| {
            let button = Button::new((name, id)).icon(icon).label(label);
            if small {
                button.small()
            } else {
                button
            }
        };
        let add = if self.single {
            "Select Image"
        } else {
            "Add Images"
        };
        [
            button("pictures-add", LucideIcon::Plus, add)
                .on_click(cx.listener(|this, _, _, cx| this.browse(cx))),
            button("pictures-screenshot", LucideIcon::Camera, "Screenshot").on_click(cx.listener(
                |_, _, window, cx| {
                    Self::take_screenshot(window, cx);
                },
            )),
            button("pictures-paste", LucideIcon::ClipboardPaste, "Paste").on_click(cx.listener(
                |this, _, _, cx| {
                    if !this.paste(cx) {
                        let text = "❌ No image found in the clipboard";
                        crate::toast::show(cx, text, 2000, true);
                    }
                },
            )),
        ]
    }

    /// Place for dropping with thumbnails.
    pub fn zone(&self, cx: &mut Context<Self>) -> AnyElement {
        let dark = Theme::global(cx).is_dark();
        let fill = self.size == ZoneSize::Fill;
        let empty = self.pictures.is_empty();
        let mut thumbs = h_flex().w_full().flex_wrap().items_start().gap_2();
        thumbs = if fill { thumbs.p_3() } else { thumbs.p_2() };
        for index in 0..self.pictures.len() {
            thumbs = thumbs.child(self.thumbnail(index, dark, cx));
        }
        v_flex()
            .id(("pictures-drop", cx.entity_id()))
            .w_full()
            .map(|el| {
                if fill {
                    el.flex_1().min_h_0()
                } else {
                    el.flex_shrink_0().min_h(px(64.))
                }
            })
            .rounded(px(10.))
            .border_2()
            .border_dashed()
            .border_color(border(dark))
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
                        .child(self.hint.unwrap_or(if self.single {
                            "Drag and drop an image here, or paste (Ctrl+V)"
                        } else {
                            "Drag and drop images here, or paste (Ctrl+V)"
                        })),
                )
            })
            .when(!empty, |el| {
                if !fill {
                    return el.child(thumbs);
                }
                el.child(
                    v_flex()
                        .id("pictures-scroll")
                        .size_full()
                        .child(thumbs)
                        .overflow_y_scrollbar()
                        .id(("pictures-scroll", cx.entity_id())),
                )
            })
            .into_any_element()
    }

    fn thumbnail(&self, index: usize, dark: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let picture = &self.pictures[index];
        let name = picture.path.file_name().unwrap_or_default();
        let name = name.to_string_lossy().into_owned();
        let side = if self.size == ZoneSize::Fill {
            THUMB
        } else {
            SMALL_THUMB
        };
        let removed = picture.removed;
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
        let path = picture.path.clone();
        let (icon, tip) = if removed {
            (LucideIcon::Undo2, "Restore")
        } else {
            (LucideIcon::X, "Remove")
        };
        v_flex()
            .relative()
            .flex_shrink_0()
            .w(px(side))
            .h(px(side))
            .p_1()
            .gap_1()
            .rounded_md()
            .border_1()
            .border_color(border(dark))
            .child(
                div()
                    .id(("picture-open", index))
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(removed, |el| el.opacity(0.35))
                    .cursor_pointer()
                    .tooltip(crate::tooltip::hover("Open image"))
                    .on_click(move |_, _, cx| cx.open_with_system(&path))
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
                // The click must not open the image under the button.
                div().absolute().top_1().right_1().occlude().child(
                    Button::new(("picture-remove", index))
                        .small()
                        .icon(icon)
                        .tooltip(tip)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_removed(index, cx);
                        })),
                ),
            )
    }
}

fn border(dark: bool) -> Rgba {
    if dark {
        rgb(0x3A_3A_3A)
    } else {
        rgb(0xDB_DB_DB)
    }
}

fn is_picture(path: &Path) -> bool {
    let extension = path.extension().unwrap_or_default().to_string_lossy();
    EXTENSIONS.contains(&extension.to_lowercase().as_str()) && path.is_file()
}
