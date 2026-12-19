//! Action catalog types shared with the Python worker JSON protocol.

use std::collections::HashMap;
use std::sync::OnceLock;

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
    #[serde(default)]
    pub quick_launcher: bool,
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

    fn tray_icon_emoji(&self) -> String {
        if self.tray_icon_emoji.is_empty() {
            self.icon.clone()
        } else {
            self.tray_icon_emoji.clone()
        }
    }

    fn to_leaf_menu_item(&self) -> MenuItem {
        MenuItem {
            id: self.id.clone(),
            title: self.title.clone(),
            icon_path: self.tray_icon_path.clone(),
            icon_emoji: self.tray_icon_emoji(),
            children: Vec::new(),
        }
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
        let mut main = Vec::new();
        let mut rest = Vec::new();
        for item in &self.items {
            let group = item.display_group().to_string();
            if item.is_main() {
                if !main.iter().any(|existing| existing == &group) {
                    main.push(group);
                }
            } else if !rest.iter().any(|existing| existing == &group)
                && !main.iter().any(|existing| existing == &group)
            {
                rest.push(group);
            }
        }
        rest.sort_by_key(|label| label.to_lowercase());
        main.extend(rest);
        main
    }

    /// Tray menu like Python: alphabetical submenus, then root Main actions as leaves.
    pub fn to_tray_menu(&self) -> Vec<MenuItem> {
        let mut submenu_meta: Vec<(String, String, String)> = Vec::new();
        for item in &self.items {
            if item.is_main() {
                continue;
            }
            let title = item.display_group().to_string();
            if !submenu_meta
                .iter()
                .any(|(existing, _, _)| existing == &title)
            {
                submenu_meta.push((title, item.group_icon_path.clone(), item.group_icon.clone()));
            }
        }
        submenu_meta.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));

        let mut out: Vec<MenuItem> = submenu_meta
            .into_iter()
            .map(|(group, icon_path, icon_emoji)| {
                let mut children: Vec<MenuItem> = self
                    .items
                    .iter()
                    .filter(|item| item.display_group() == group)
                    .map(CatalogItem::to_leaf_menu_item)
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

        out.extend(
            self.items
                .iter()
                .filter(|item| item.is_main())
                .map(CatalogItem::to_leaf_menu_item),
        );
        out
    }
}

/// Physical QWERTY ↔ Russian JCUKEN pairs (lowercase; search folds before swap).
const LAYOUT_PAIRS: &[(char, char)] = &[
    ('q', 'й'),
    ('w', 'ц'),
    ('e', 'у'),
    ('r', 'к'),
    ('t', 'е'),
    ('y', 'н'),
    ('u', 'г'),
    ('i', 'ш'),
    ('o', 'щ'),
    ('p', 'з'),
    ('[', 'х'),
    (']', 'ъ'),
    ('a', 'ф'),
    ('s', 'ы'),
    ('d', 'в'),
    ('f', 'а'),
    ('g', 'п'),
    ('h', 'р'),
    ('j', 'о'),
    ('k', 'л'),
    ('l', 'д'),
    (';', 'ж'),
    ('\'', 'э'),
    ('z', 'я'),
    ('x', 'ч'),
    ('c', 'с'),
    ('v', 'м'),
    ('b', 'и'),
    ('n', 'т'),
    ('m', 'ь'),
    (',', 'б'),
    ('.', 'ю'),
];

fn layout_swap_map() -> &'static HashMap<char, char> {
    static MAP: OnceLock<HashMap<char, char>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut map = HashMap::with_capacity(LAYOUT_PAIRS.len() * 2);
        for &(en, ru) in LAYOUT_PAIRS {
            map.insert(en, ru);
            map.insert(ru, en);
        }
        map
    })
}

/// EN↔RU QWERTY layout swap (same idea as Python `swap_keyboard_layout`).
fn swap_keyboard_layout(text: &str) -> String {
    let map = layout_swap_map();
    text.chars()
        .map(|ch| {
            let lower = ch.to_lowercase().next().unwrap_or(ch);
            map.get(&lower).copied().unwrap_or(ch)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, title: &str, group: &str) -> CatalogItem {
        CatalogItem {
            id: id.into(),
            title: title.into(),
            title_plain: String::new(),
            description: String::new(),
            icon: "⭐".into(),
            icon_svg: String::new(),
            tray_icon_path: String::new(),
            tray_icon_emoji: String::new(),
            group: group.into(),
            group_icon: String::new(),
            group_icon_path: String::new(),
            added_at: String::new(),
            added_date: String::new(),
            missing_added_at: false,
            cli_available: false,
            cli_copy: String::new(),
            bold_title: false,
            identity_name: String::new(),
            identity_class: String::new(),
            identity_path: String::new(),
            search_haystack: String::new(),
            quick_launcher: false,
        }
    }

    #[test]
    fn swap_keyboard_layout_qwerty_to_russian() {
        assert_eq!(swap_keyboard_layout("qwerty"), "йцукен");
        assert_eq!(swap_keyboard_layout("йцукен"), "qwerty");
    }

    #[test]
    fn swap_keyboard_layout_preserves_unknown_chars() {
        assert_eq!(swap_keyboard_layout("abc 123"), "фис 123");
    }

    #[test]
    fn matches_query_wrong_layout() {
        let finance = item("finance", "Finance", "");
        assert!(finance.matches_query("аштфтсу"));
        let greeting = item("hi", "Привет", "Chat");
        assert!(greeting.matches_query("ghbdtn"));
    }

    #[test]
    fn groups_for_ui_main_first_then_alpha() {
        let catalog = Catalog {
            items: vec![
                item("b", "B", "Zoo"),
                item("a", "A", ""),
                item("c", "C", "Apps"),
                item("d", "D", ""),
            ],
        };
        assert_eq!(catalog.groups_for_ui(), vec!["Main", "Apps", "Zoo"]);
    }

    #[test]
    fn to_tray_menu_submenus_then_main_leaves() {
        let catalog = Catalog {
            items: vec![
                item("main-2", "Zulu", ""),
                item("g-1", "Beta", "Tools"),
                item("main-1", "Alpha", ""),
                item("g-2", "Alpha", "Tools"),
            ],
        };
        let menu = catalog.to_tray_menu();
        assert_eq!(menu.len(), 3);
        assert_eq!(menu[0].title, "Tools");
        assert_eq!(
            menu[0]
                .children
                .iter()
                .map(|c| c.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Alpha", "Beta"]
        );
        assert_eq!(menu[1].id, "main-2");
        assert_eq!(menu[1].title, "Zulu");
        assert_eq!(menu[2].id, "main-1");
        assert_eq!(menu[2].title, "Alpha");
    }
}
