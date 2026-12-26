//! Pictures of exercises: thumbnails and animated previews.

use gpui_kit::*;

use super::images::{
    avif_key, avifdec_path, decode_avif_animation, ensure_thumb, exercise_avif_path,
    load_avif_still, thumb_key,
};
use super::*;
use crate::dialog_parts::{open_question, YES_NO};
use crate::identity_menu::div;
use std::sync::Arc;

/// Measured preview slot, or `fallback` until the first layout pass.
pub(super) fn preview_slot_size(slot: &Cell<(f32, f32)>, fallback: (f32, f32)) -> (f32, f32) {
    let (width, height) = slot.get();
    if width >= 1.0 && height >= 1.0 {
        (width, height)
    } else {
        fallback
    }
}

/// Store laid-out preview bounds. Returns whether the size changed.
pub(super) fn store_preview_slot(slot: &Cell<(f32, f32)>, bounds: Bounds<Pixels>) -> bool {
    let next = (px_f32(bounds.size.width), px_f32(bounds.size.height));
    let prev = slot.get();
    if (prev.0 - next.0).abs() > 0.5 || (prev.1 - next.1).abs() > 0.5 {
        slot.set(next);
        true
    } else {
        false
    }
}

/// Fit a preview into a slot with absolute pixel bounds and aspect-preserving contain.
///
/// GPUI `img` fills in a missing axis from the bitmap aspect ratio, so percentage
/// sizes can grow past the slot. Absolute width and height keep the paint box fixed.
pub(super) fn fitted_preview_image(
    image: Arc<RenderImage>,
    id: Option<&'static str>,
    slot: (f32, f32),
) -> AnyElement {
    let width = slot.0.max(1.0);
    let height = slot.1.max(1.0);
    match id {
        Some(id) => img(image)
            .id(id)
            .w(px(width))
            .h(px(height))
            .object_fit(ObjectFit::Contain)
            .into_any_element(),
        None => img(image)
            .w(px(width))
            .h(px(height))
            .object_fit(ObjectFit::Contain)
            .into_any_element(),
    }
}

impl FitnessView {
    pub(super) fn thumb(&self, name: &str, preview: bool, size: f32) -> AnyElement {
        self.thumb_fitted(name, preview, (size, size))
    }

    pub(super) fn thumb_fitted(&self, name: &str, preview: bool, slot: (f32, f32)) -> AnyElement {
        ensure_thumb(&mut self.thumbs.borrow_mut(), &self.img_dir, name, preview);
        let key = thumb_key(name, preview);
        if let Some(image) = self.thumbs.borrow().get(&key) {
            fitted_preview_image(image.clone(), None, slot).into_any_element()
        } else {
            div()
                .w(px(slot.0))
                .h(px(slot.1))
                .rounded_md()
                .bg(if self.dark {
                    hexa(0x2A_2A_2A, 1.0)
                } else {
                    hexa(0xF3_F7_FB, 1.0)
                })
                .into_any_element()
        }
    }

    /// Animated exercise AVIF, matching Python `AvifManager` preview slots.
    pub(super) fn exercise_preview(
        &self,
        name: &str,
        high: bool,
        size: f32,
        id: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.exercise_preview_fitted(name, high, (size, size), id, cx)
    }

    pub(super) fn exercise_preview_fitted(
        &self,
        name: &str,
        high: bool,
        slot: (f32, f32),
        id: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = avif_key(name, high);
        if let Some(image) = self.animations.borrow().get(&key).cloned() {
            return fitted_preview_image(image, Some(id), slot).into_any_element();
        }
        if let Some(path) = exercise_avif_path(&self.img_dir, name, high) {
            let still_key = format!("still:{key}");
            if !self.animations.borrow().contains_key(&still_key) {
                if let Some(still) = load_avif_still(&path) {
                    self.animations
                        .borrow_mut()
                        .insert(still_key.clone(), still);
                }
            }
            self.request_avif_animation(name, high, cx);
            if let Some(image) = self.animations.borrow().get(&still_key).cloned() {
                return fitted_preview_image(image, Some(id), slot).into_any_element();
            }
        }
        self.thumb_fitted(name, true, slot)
    }

    pub(super) fn request_avif_animation(&self, name: &str, high: bool, cx: &mut Context<Self>) {
        let key = avif_key(name, high);
        if self.animations.borrow().contains_key(&key)
            || !self.animation_pending.borrow_mut().insert(key.clone())
        {
            return;
        }
        let Some(path) = exercise_avif_path(&self.img_dir, name, high) else {
            self.animation_pending.borrow_mut().remove(&key);
            return;
        };
        let decoder = avifdec_path(&self.project_root);
        cx.spawn(async move |this, cx| {
            let decoded = cx
                .background_executor()
                .spawn(async move { decode_avif_animation(&decoder, &path) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.animation_pending.borrow_mut().remove(&key);
                if let Some(image) = decoded {
                    this.animations.borrow_mut().insert(key, image);
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Tell how to add pictures when no exercise has one.
    pub(super) fn check_missing_pictures(&self, cx: &mut Context<Self>) {
        const TITLE: &str = "Exercise Images";
        let has_avif = |dir: PathBuf| {
            std::fs::read_dir(dir).is_ok_and(|files| {
                files
                    .flatten()
                    .any(|file| file.path().extension().is_some_and(|ext| ext == "avif"))
            })
        };
        if has_avif(self.img_dir.clone()) || has_avif(self.img_dir.join("high")) {
            return;
        }
        let hint = "No exercise images were found.\n\nYou can add them by dropping a photo or \
                    video onto an exercise (or in the add/edit exercise dialog).";
        let Some(zip) = crate::dev::exercise_data_zip(&self.project_root) else {
            let text = format!(
                "{hint}\n\nYou can also import a catalog and images with Transfer private data \
                 from the Development menu."
            );
            return self.message(TITLE, &text, cx);
        };
        let text = format!(
            "{hint}\n\nA private-data ZIP with exercise images was found. Import it now with \
             Transfer private data?"
        );
        let (view, dark, root) = (cx.weak_entity(), self.dark, self.project_root.clone());
        open_question(cx, dark, TITLE, &text, YES_NO, move |cx, yes| {
            if !yes {
                return;
            }
            let job = cx
                .background_executor()
                .spawn(async move { crate::dev::import_exercise_data(&root, &zip) });
            cx.spawn(async move |cx| {
                let result = job.await;
                cx.update(|cx| {
                    let text = result.unwrap_or_else(|err| format!("❌ {err}"));
                    let _ = view.update(cx, |this, cx| {
                        this.thumbs.borrow_mut().clear();
                        this.reload_catalog(cx);
                        this.message(TITLE, &text, cx);
                    });
                });
            })
            .detach();
        });
    }

    /// Forget the loaded pictures of an exercise after its files changed.
    pub(super) fn forget_pictures(&self, name: &str) {
        let mut thumbs = self.thumbs.borrow_mut();
        let mut animations = self.animations.borrow_mut();
        for preview in [false, true] {
            thumbs.remove(&thumb_key(name, preview));
        }
        for high in [false, true] {
            let key = avif_key(name, high);
            animations.remove(&format!("still:{key}"));
            animations.remove(&key);
        }
    }

    /// Show the media file of an exercise in Explorer.
    pub(super) fn reveal_media(&self, name: &str, cx: &mut Context<Self>) {
        if name.trim().is_empty() {
            return self.message("Error", "Select a record with an exercise name", cx);
        }
        let Some(path) = exercise_avif_path(&self.img_dir, name, false) else {
            let text = format!("No media file found for '{name}'");
            return self.message("Error", &text, cx);
        };
        if let Err(err) = crate::icons_catalog::reveal(&path) {
            self.message("Error", &format!("{err:#}"), cx);
        }
    }
}
