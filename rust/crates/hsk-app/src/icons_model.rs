//! Vector Icons catalog snapshot for the GPUI browser.

use std::collections::HashMap;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, Default)]
pub struct IconsSnapshot {
    #[serde(default)]
    pub root: String,
    #[serde(default)]
    pub message: String,
    #[serde(default = "default_icon_size")]
    pub icon_size: u32,
    #[serde(default = "default_view_mode")]
    pub view_mode: String,
    #[serde(default = "default_sort")]
    pub sort: String,
    #[serde(default)]
    pub sort_reverse: bool,
    #[serde(default)]
    pub show_numbers: bool,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub folders: Vec<String>,
    #[serde(default)]
    pub favorites: Vec<String>,
    #[serde(default)]
    pub pinned: Vec<String>,
    #[serde(default)]
    pub recent: Vec<String>,
    #[serde(default)]
    pub root_pinned: bool,
    #[serde(default)]
    pub view_modes: Vec<ViewMode>,
    #[serde(default)]
    pub families: Vec<IconFamily>,
    #[serde(default)]
    pub grid: Vec<GridTile>,
    /// Sidebar category → icon file shown next to its name.
    #[serde(default)]
    pub category_icons: HashMap<String, String>,
    /// Families per date, category, or tag, keyed by [`meta_key`].
    #[serde(default)]
    pub meta_counts: HashMap<String, usize>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ViewMode {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub label: String,
    /// Example icon file for the View list.
    #[serde(default)]
    pub example: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct IconFamily {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub folder: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub trademark: bool,
    #[serde(default)]
    pub featured_path: String,
    /// Catalog license name, shown in Icon details.
    #[serde(default)]
    pub license: String,
    /// Catalog license URL, shown in Icon details.
    #[serde(default)]
    pub license_url: String,
    /// Featured file name from the catalog, for example `featured-image.svg`.
    #[serde(default)]
    pub featured: String,
    /// Featured content hash from the catalog.
    #[serde(default)]
    pub featured_hash: String,
    #[serde(default)]
    pub variants: Vec<IconVariant>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct IconVariant {
    #[serde(default)]
    pub file: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub path: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct GridTile {
    #[serde(default)]
    pub family_id: String,
    #[serde(default)]
    pub path: String,
    /// The family has no variant for the current View.
    #[serde(default)]
    pub is_fallback: bool,
}

/// Lookup key for [`IconsSnapshot::meta_counts`].
pub fn meta_key(kind: &str, value: &str) -> String {
    format!("{kind}:{}", value.trim().to_lowercase())
}

fn default_icon_size() -> u32 {
    160
}
fn default_view_mode() -> String {
    "featured".into()
}
fn default_sort() -> String {
    "default".into()
}

impl IconsSnapshot {
    pub fn family(&self, id: &str) -> Option<&IconFamily> {
        self.families.iter().find(|f| f.id == id)
    }

    /// How many families share a date, category, or tag.
    pub fn meta_count(&self, kind: &str, value: &str) -> usize {
        self.meta_counts
            .get(&meta_key(kind, value))
            .copied()
            .unwrap_or(0)
    }

    pub fn is_favorite(&self, id: &str) -> bool {
        self.favorites.iter().any(|f| f == id)
    }
}
