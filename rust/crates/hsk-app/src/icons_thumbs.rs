//! Async SVG → `RenderImage` cache for the Vector Icons grid (Python thumb cache parity).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui_kit::*;
use image::{Frame, RgbaImage};
use parking_lot::Mutex;
use smallvec::SmallVec;

type CacheKey = (String, u32);

struct Inner {
    ready: HashMap<CacheKey, Arc<RenderImage>>,
    inflight: HashSet<CacheKey>,
    /// Files that did not rasterize; asking again on every frame would never end.
    failed: HashSet<CacheKey>,
}

/// Shared thumbnail store: memory hit or background resvg rasterize.
#[derive(Clone)]
pub struct IconThumbCache {
    inner: Arc<Mutex<Inner>>,
}

impl Default for IconThumbCache {
    fn default() -> Self {
        Self::new()
    }
}

impl IconThumbCache {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(Inner {
                ready: HashMap::new(),
                inflight: HashSet::new(),
                failed: HashSet::new(),
            })),
        }
    }

    /// Return a cached image, or start a background load and return `None`.
    pub fn get_or_request<V: 'static>(
        &self,
        path: &str,
        size: u32,
        cx: &mut Context<V>,
        on_ready: impl FnOnce(&mut V, &mut Context<V>) + 'static,
    ) -> Option<Arc<RenderImage>> {
        if size == 0 || path.is_empty() {
            return None;
        }
        let key = (path.to_string(), size);
        {
            let mut guard = self.inner.lock();
            if let Some(img) = guard.ready.get(&key).cloned() {
                return Some(img);
            }
            if guard.failed.contains(&key) || !guard.inflight.insert(key.clone()) {
                return None;
            }
        }

        let cache = self.clone();
        let path_buf = PathBuf::from(path);
        let path_owned = path.to_string();
        cx.spawn(async move |view, cx| {
            let rendered = cx
                .background_executor()
                .spawn(async move { rasterize_svg_file(&path_buf, size) })
                .await;
            let _ = view.update(cx, |this, cx| {
                cache.finish(&path_owned, size, rendered);
                on_ready(this, cx);
            });
        })
        .detach();
        None
    }

    fn finish(&self, path: &str, size: u32, image: Option<Arc<RenderImage>>) {
        let key = (path.to_string(), size);
        let mut guard = self.inner.lock();
        guard.inflight.remove(&key);
        if let Some(img) = image {
            guard.ready.insert(key, img);
        } else {
            guard.failed.insert(key);
        }
    }

    pub fn clear(&self) {
        let mut guard = self.inner.lock();
        guard.ready.clear();
        guard.inflight.clear();
        guard.failed.clear();
    }
}

fn rasterize_svg_file(path: &Path, size: u32) -> Option<Arc<RenderImage>> {
    let data = std::fs::read(path).ok()?;
    let (w, h, rgba) = hsk_win::svg_bytes_to_rgba_scaled(&data, size, 1.0)?;
    rgba_to_render_image(w, h, rgba)
}

fn rgba_to_render_image(w: u32, h: u32, mut rgba: Vec<u8>) -> Option<Arc<RenderImage>> {
    // GPUI GPU path expects premultiplied BGRA (same as its SVG renderer).
    for px in rgba.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    let buffer = RgbaImage::from_raw(w, h, rgba)?;
    Some(Arc::new(RenderImage::new(SmallVec::from_const([
        Frame::new(buffer),
    ]))))
}
