//! Vector Icons catalog snapshot from the Python worker.

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, Default)]
pub struct IconsSnapshot {
    #[serde(default)]
    pub root: String,
    #[serde(default)]
    pub kind: String,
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
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ViewMode {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub label: String,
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
    pub license: String,
    #[serde(default)]
    pub license_url: String,
    #[serde(default)]
    pub trademark: bool,
    #[serde(default)]
    pub featured_path: String,
    #[serde(default)]
    pub note_path: String,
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
    #[serde(default)]
    pub is_fallback: bool,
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

    pub fn is_favorite(&self, id: &str) -> bool {
        self.favorites.iter().any(|f| f == id)
    }
}
