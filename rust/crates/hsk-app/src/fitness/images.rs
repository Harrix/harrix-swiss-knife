//! Exercise thumbnails from `fitness_img/min` and `fitness_img/static`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui_kit::RenderImage;
use image::{Frame, RgbaImage};
use smallvec::SmallVec;

/// Raster cache keyed by exercise English name + preview flag.
pub type ThumbCache = HashMap<String, Arc<RenderImage>>;

/// Folder next to `fitness.db`.
pub fn fitness_img_dir(db_path: &Path) -> PathBuf {
    db_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("fitness_img")
}

/// Decode a min icon or static preview into a GPUI image.
pub fn ensure_thumb(cache: &mut ThumbCache, img_dir: &Path, name: &str, preview: bool) {
    let key = thumb_key(name, preview);
    if cache.contains_key(&key) {
        return;
    }
    if let Some(image) = load_thumb(img_dir, name, preview) {
        cache.insert(key, image);
    }
}

fn thumb_key(name: &str, preview: bool) -> String {
    if preview {
        format!("static:{name}")
    } else {
        format!("min:{name}")
    }
}

fn load_thumb(img_dir: &Path, name: &str, preview: bool) -> Option<Arc<RenderImage>> {
    let folders: &[&str] = if preview {
        &["static", "min"]
    } else {
        &["min", "static"]
    };
    for folder in folders {
        let path = img_dir.join(folder).join(format!("{name}.webp"));
        if path.is_file() {
            if let Some(image) = decode_path(&path) {
                return Some(image);
            }
        }
    }
    None
}

fn decode_path(path: &Path) -> Option<Arc<RenderImage>> {
    let decoded = image::open(path).ok()?.to_rgba8();
    let (w, h) = decoded.dimensions();
    let mut rgba = decoded.into_raw();
    for px in rgba.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    let buffer = RgbaImage::from_raw(w, h, rgba)?;
    Some(Arc::new(RenderImage::new(SmallVec::from_const([
        Frame::new(buffer),
    ]))))
}
