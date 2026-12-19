//! Colored Lucide catalog icons matching Python `food_item_icons`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui_kit::RenderImage;
use image::{Frame, RgbaImage};
use smallvec::SmallVec;

const ICON_RASTER_PX: u32 = 44;

const ALLOWED: &[&str] = &[
    "coffee",
    "cup-soda",
    "glass-water",
    "milk",
    "wine",
    "beer",
    "leaf",
    "salad",
    "carrot",
    "bean",
    "apple",
    "banana",
    "cherry",
    "citrus",
    "grape",
    "beef",
    "drumstick",
    "fish",
    "egg",
    "wheat",
    "croissant",
    "sandwich",
    "cookie",
    "cake",
    "cupcake",
    "candy",
    "ice-cream-cone",
    "ice-cream-bowl",
    "popcorn",
    "utensils",
    "soup",
    "pizza",
    "cooking-pot",
    "nut",
];

/// Return a valid Lucide ID, preferring stored value then drink/food defaults.
pub fn normalize_icon(icon_lucide: Option<&str>, is_drink: bool) -> &'static str {
    if let Some(raw) = icon_lucide {
        let key = raw.trim();
        if let Some(found) = ALLOWED
            .iter()
            .copied()
            .find(|id| id.eq_ignore_ascii_case(key))
        {
            return found;
        }
    }
    if is_drink {
        "coffee"
    } else {
        "salad"
    }
}

/// Category stroke for a Lucide ID.
pub fn icon_color(icon_lucide: &str) -> u32 {
    match icon_lucide {
        "coffee" | "cup-soda" | "glass-water" | "wine" | "beer" => 0x79_B1_D1,
        "leaf" | "salad" | "carrot" | "bean" => 0x4C_AF_50,
        "apple" | "banana" | "cherry" | "citrus" | "grape" => 0xFF_A0_00,
        "beef" | "drumstick" => 0xCC_58_4C,
        "fish" => 0x3A_78_BC,
        "egg" | "milk" => 0x03_83_87,
        "wheat" | "croissant" | "sandwich" | "cookie" | "cake" | "cupcake" => 0xC4_9A_2A,
        "candy" | "ice-cream-cone" | "ice-cream-bowl" | "popcorn" => 0x8E_6B_B5,
        "utensils" | "soup" | "pizza" | "cooking-pot" | "nut" => 0x35_96_5F,
        _ => 0x12_2A_3A,
    }
}

/// Raster cache keyed by Lucide ID.
pub type IconCache = HashMap<String, Arc<RenderImage>>;

/// Ensure `id` is rasterized into `cache` from `lucide_dir`.
pub fn ensure_icon(cache: &mut IconCache, lucide_dir: &Path, id: &str) {
    if cache.contains_key(id) {
        return;
    }
    if let Some(image) = raster_icon(lucide_dir, id) {
        cache.insert(id.to_string(), image);
    }
}

fn raster_icon(lucide_dir: &Path, id: &str) -> Option<Arc<RenderImage>> {
    let path = lucide_dir.join(format!("{id}.svg"));
    let data = std::fs::read(&path).ok()?;
    let color = icon_color(id);
    let hex = format!("#{:06X}", color);
    let text = String::from_utf8_lossy(&data).replace("currentColor", &hex);
    let (w, h, rgba) = hsk_win::svg_bytes_to_rgba_scaled(text.as_bytes(), ICON_RASTER_PX, 1.0)?;
    rgba_to_render_image(w, h, rgba)
}

fn rgba_to_render_image(w: u32, h: u32, mut rgba: Vec<u8>) -> Option<Arc<RenderImage>> {
    for px in rgba.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    let buffer = RgbaImage::from_raw(w, h, rgba)?;
    Some(Arc::new(RenderImage::new(SmallVec::from_const([
        Frame::new(buffer),
    ]))))
}

/// Lucide SVG folder under the project root.
pub fn lucide_dir(project_root: &Path) -> PathBuf {
    project_root
        .join("src")
        .join("harrix_swiss_knife")
        .join("assets")
        .join("lucide")
}
