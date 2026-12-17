//! Action catalog types shared with the Python worker JSON protocol.

use serde::{Deserialize, Serialize};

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
                    || item.group.to_lowercase().contains(&q)
            })
            .collect()
    }
}
