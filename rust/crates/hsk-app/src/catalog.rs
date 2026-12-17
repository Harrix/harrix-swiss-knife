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
    pub group_icon: String,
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

    pub fn is_main(&self) -> bool {
        self.group.trim().is_empty()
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

    /// Unique group labels: Main first, then alphabetical (Python Commands window).
    pub fn groups_for_ui(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = Vec::new();
        for item in &self.items {
            let g = item.display_group().to_string();
            if item.is_main() {
                if !out.iter().any(|x| x == &g) {
                    out.push(g);
                }
            } else if !rest.iter().any(|x| x == &g) && !out.iter().any(|x| x == &g) {
                rest.push(g);
            }
        }
        rest.sort_by_key(|a| a.to_lowercase());
        out.extend(rest);
        out
    }

    /// Tray menu like Python: alphabetical submenus, then root Main actions as leaves.
    pub fn to_tray_menu(&self) -> Vec<MenuItem> {
        let mut submenu_titles: Vec<(String, String)> = Vec::new();
        for item in &self.items {
            if item.is_main() {
                continue;
            }
            let title = item.display_group().to_string();
            if !submenu_titles.iter().any(|(t, _)| t == &title) {
                submenu_titles.push((title, item.group_icon.clone()));
            }
        }
        submenu_titles.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));

        let mut out: Vec<MenuItem> = submenu_titles
            .into_iter()
            .map(|(group, group_icon)| {
                let mut children: Vec<MenuItem> = self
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
                children.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
                let label = if group_icon.is_empty() {
                    group
                } else {
                    format!("{group_icon} {group}")
                };
                MenuItem {
                    id: String::new(),
                    title: label,
                    children,
                }
            })
            .collect();

        // Root-level Main actions (Python keeps these outside submenus).
        let mut main_leaves: Vec<MenuItem> = self
            .items
            .iter()
            .filter(|item| item.is_main())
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
        // Keep menu_structure order for Main (not alphabetical) — matches Python.
        out.extend(main_leaves.drain(..));
        out
    }
}
