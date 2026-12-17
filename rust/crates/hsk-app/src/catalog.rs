//! Action catalog types shared with the Python worker JSON protocol.

use serde::{Deserialize, Serialize};

use hsk_win::MenuItem;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CatalogItem {
    pub id: String,
    pub title: String,
    pub description: String,
    pub icon: String,
    #[serde(default)]
    pub icon_svg: String,
    #[serde(default)]
    pub group: String,
    #[serde(default)]
    pub added_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Catalog {
    pub items: Vec<CatalogItem>,
}

impl CatalogItem {
    pub fn display_group(&self) -> &str {
        if self.group.trim().is_empty() {
            "Main"
        } else {
            self.group.as_str()
        }
    }
}

impl Catalog {
    pub fn filtered(&self, query: &str) -> Vec<&CatalogItem> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return self.items.iter().collect();
        }
        self.items
            .iter()
            .filter(|item| {
                item.title.to_lowercase().contains(&q)
                    || item.description.to_lowercase().contains(&q)
                    || item.id.to_lowercase().contains(&q)
                    || item.display_group().to_lowercase().contains(&q)
            })
            .collect()
    }

    /// Unique group labels in first-seen order (empty → `Main`).
    pub fn groups(&self) -> Vec<String> {
        let mut out = Vec::new();
        for item in &self.items {
            let g = item.display_group().to_string();
            if !out.iter().any(|x| x == &g) {
                out.push(g);
            }
        }
        out
    }

    /// Nested Win32 / tray menu tree matching Python tray groups.
    pub fn to_tray_menu(&self) -> Vec<MenuItem> {
        self.groups()
            .into_iter()
            .map(|group| {
                let children = self
                    .items
                    .iter()
                    .filter(|item| item.display_group() == group)
                    .map(|item| MenuItem {
                        id: item.id.clone(),
                        title: format!(
                            "{} {}",
                            if item.icon.is_empty() {
                                "•"
                            } else {
                                item.icon.as_str()
                            },
                            item.title
                        ),
                        children: Vec::new(),
                    })
                    .collect();
                MenuItem {
                    id: String::new(),
                    title: group,
                    children,
                }
            })
            .collect()
    }
}
