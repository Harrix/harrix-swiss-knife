//! Action catalog types shared with the Python worker JSON protocol.

use serde::{Deserialize, Serialize};

use hsk_win::MenuItem;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CatalogItem {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub title_plain: String,
    pub description: String,
    pub icon: String,
    #[serde(default)]
    pub icon_svg: String,
    #[serde(default)]
    pub tray_icon_path: String,
    #[serde(default)]
    pub tray_icon_emoji: String,
    #[serde(default)]
    pub group: String,
    #[serde(default)]
    pub group_icon: String,
    #[serde(default)]
    pub group_icon_path: String,
    #[serde(default)]
    pub added_at: String,
    #[serde(default)]
    pub added_date: String,
    #[serde(default)]
    pub missing_added_at: bool,
    #[serde(default)]
    pub cli_available: bool,
    #[serde(default)]
    pub cli_copy: String,
    #[serde(default)]
    pub bold_title: bool,
    #[serde(default)]
    pub identity_name: String,
    #[serde(default)]
    pub identity_class: String,
    #[serde(default)]
    pub identity_path: String,
    #[serde(default)]
    pub search_haystack: String,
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

    pub fn plain_title(&self) -> &str {
        if self.title_plain.is_empty() {
            self.title.as_str()
        } else {
            self.title_plain.as_str()
        }
    }

    pub fn matches_query(&self, query: &str) -> bool {
        let q = query.trim();
        if q.is_empty() {
            return true;
        }
        let q_fold = q.to_lowercase();
        let swapped = swap_keyboard_layout(&q_fold);
        let hay = if self.search_haystack.is_empty() {
            self.title.to_lowercase()
        } else {
            self.search_haystack.clone()
        };
        let desc = self.description.to_lowercase();
        let id = self.id.to_lowercase();
        let group = self.display_group().to_lowercase();
        hay.contains(&q_fold)
            || hay.contains(&swapped)
            || desc.contains(&q_fold)
            || desc.contains(&swapped)
            || id.contains(&q_fold)
            || group.contains(&q_fold)
    }
}

impl Catalog {
    pub fn filtered(&self, query: &str) -> Vec<&CatalogItem> {
        self.items
            .iter()
            .filter(|item| item.matches_query(query))
            .collect()
    }

    pub fn by_id(&self, id: &str) -> Option<&CatalogItem> {
        self.items.iter().find(|item| item.id == id)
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
        let mut submenu_titles: Vec<(String, String, String)> = Vec::new();
        for item in &self.items {
            if item.is_main() {
                continue;
            }
            let title = item.display_group().to_string();
            if !submenu_titles.iter().any(|(t, _, _)| t == &title) {
                submenu_titles.push((
                    title,
                    item.group_icon_path.clone(),
                    item.group_icon.clone(),
                ));
            }
        }
        submenu_titles.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));

        let mut out: Vec<MenuItem> = submenu_titles
            .into_iter()
            .map(|(group, icon_path, icon_emoji)| {
                let mut children: Vec<MenuItem> = self
                    .items
                    .iter()
                    .filter(|item| item.display_group() == group)
                    .map(|item| MenuItem {
                        id: item.id.clone(),
                        title: item.title.clone(),
                        icon_path: item.tray_icon_path.clone(),
                        icon_emoji: if item.tray_icon_emoji.is_empty() {
                            item.icon.clone()
                        } else {
                            item.tray_icon_emoji.clone()
                        },
                        children: Vec::new(),
                    })
                    .collect();
                children.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
                MenuItem {
                    id: String::new(),
                    title: group,
                    icon_path,
                    icon_emoji,
                    children,
                }
            })
            .collect();

        let mut main_leaves: Vec<MenuItem> = self
            .items
            .iter()
            .filter(|item| item.is_main())
            .map(|item| MenuItem {
                id: item.id.clone(),
                title: item.title.clone(),
                icon_path: item.tray_icon_path.clone(),
                icon_emoji: if item.tray_icon_emoji.is_empty() {
                    item.icon.clone()
                } else {
                    item.tray_icon_emoji.clone()
                },
                children: Vec::new(),
            })
            .collect();
        out.extend(main_leaves.drain(..));
        out
    }
}

/// EN↔RU QWERTY layout swap (same idea as Python `swap_keyboard_layout`).
fn swap_keyboard_layout(text: &str) -> String {
    const EN: &[char] = &[
        'q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p', '[', ']', 'a', 's', 'd', 'f', 'g', 'h',
        'j', 'k', 'l', ';', '\'', 'z', 'x', 'c', 'v', 'b', 'n', 'm', ',', '.',
    ];
    const RU: &[char] = &[
        'й', 'ц', 'у', 'к', 'е', 'н', 'г', 'ш', 'щ', 'з', 'х', 'ъ', 'ф', 'ы', 'в', 'а', 'п', 'р',
        'о', 'л', 'д', 'ж', 'э', 'я', 'ч', 'с', 'м', 'и', 'т', 'ь', 'б', 'ю',
    ];
    text.chars()
        .map(|ch| {
            let lower = ch.to_lowercase().next().unwrap_or(ch);
            if let Some(i) = EN.iter().position(|&c| c == lower) {
                return RU[i];
            }
            if let Some(i) = RU.iter().position(|&c| c == lower) {
                return EN[i];
            }
            ch
        })
        .collect()
}
