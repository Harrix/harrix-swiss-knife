//! Markdown store for per-habit daily comments in a Notes-Habits repo.

use std::path::{Path, PathBuf};

use regex::Regex;
use serde_json::Value;

const DEFAULT_DIR: &str = "Notes-Habits";
const DEFAULT_BEGINNING: &str = "---\nlang: ru\n---\n";

#[derive(Clone, Debug)]
pub struct HabitDayComment {
    pub date: String,
    pub text: String,
}

pub struct HabitCommentsStore {
    root: Option<PathBuf>,
    beginning: String,
}

impl HabitCommentsStore {
    pub fn from_config(config: &Value) -> Self {
        Self {
            root: resolve_habit_comments_root(config),
            beginning: config
                .get("beginning_of_md")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .unwrap_or(DEFAULT_BEGINNING)
                .to_string(),
        }
    }

    pub fn is_configured(&self) -> bool {
        self.root.is_some()
    }

    pub fn comment(&self, habit_id: i64, date: &str) -> String {
        self.comments_for_habit(habit_id)
            .into_iter()
            .find(|item| item.date == date)
            .map(|item| item.text)
            .unwrap_or_default()
    }

    pub fn comments_for_habit(&self, habit_id: i64) -> Vec<HabitDayComment> {
        let Some(path) = self.find_habit_file(habit_id) else {
            return Vec::new();
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            return Vec::new();
        };
        let mut items = parse_habit_comment_file(&text);
        items.sort_by(|left, right| right.date.cmp(&left.date));
        items
    }

    pub fn comments_in_month(&self, habit_id: i64, year: i32, month: u32) -> Vec<HabitDayComment> {
        let prefix = format!("{year:04}-{month:02}-");
        self.comments_for_habit(habit_id)
            .into_iter()
            .filter(|item| item.date.starts_with(&prefix))
            .collect()
    }

    pub fn set_comment(
        &self,
        habit_id: i64,
        date: &str,
        text: &str,
        habit_name: &str,
    ) -> Result<Option<PathBuf>, String> {
        let Some(root) = &self.root else {
            return Ok(None);
        };
        let cleaned = text.trim();
        let existing_path = self.find_habit_file(habit_id);
        if existing_path.is_none() && cleaned.is_empty() {
            return Ok(None);
        }
        std::fs::create_dir_all(root).map_err(|err| err.to_string())?;
        let path = existing_path.unwrap_or_else(|| new_habit_file(root, habit_id, habit_name));
        let previous = std::fs::read_to_string(&path).unwrap_or_default();
        let mut items = parse_habit_comment_file(&previous);
        items.retain(|item| item.date != date);
        if !cleaned.is_empty() {
            items.push(HabitDayComment {
                date: date.to_string(),
                text: cleaned.to_string(),
            });
        }
        let rendered = render_habit_comment_file(&items, habit_id, habit_name, &self.beginning);
        if rendered == previous {
            return Ok(Some(path));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        std::fs::write(&path, rendered).map_err(|err| err.to_string())?;
        Ok(Some(path))
    }

    fn find_habit_file(&self, habit_id: i64) -> Option<PathBuf> {
        let root = self.root.as_ref()?;
        if !root.is_dir() {
            return None;
        }
        let prefix = format!("{habit_id:04}");
        let mut matches: Vec<PathBuf> = std::fs::read_dir(root)
            .ok()?
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| {
                path.is_dir()
                    && path
                        .file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| {
                            name == prefix || name.starts_with(&format!("{prefix}-"))
                        })
            })
            .collect();
        matches.sort();
        for folder in matches {
            let named = folder.join(format!(
                "{}.md",
                folder
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("")
            ));
            if named.is_file() {
                return Some(named);
            }
            if let Ok(entries) = std::fs::read_dir(&folder) {
                let mut md: Vec<PathBuf> = entries
                    .filter_map(|entry| entry.ok())
                    .map(|entry| entry.path())
                    .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("md"))
                    .collect();
                md.sort();
                if let Some(first) = md.into_iter().next() {
                    return Some(first);
                }
            }
        }
        None
    }
}

pub fn parse_habit_comment_file(content: &str) -> Vec<HabitDayComment> {
    let re = Regex::new(r"(?m)^## (\d{4}-\d{2}-\d{2})\s*$").expect("date heading");
    let matches: Vec<_> = re.captures_iter(content).collect();
    let mut comments = Vec::new();
    for (index, caps) in matches.iter().enumerate() {
        let Some(found) = caps.get(0) else {
            continue;
        };
        let start = found.end();
        let end = matches
            .get(index + 1)
            .and_then(|next| next.get(0))
            .map(|item| item.start())
            .unwrap_or(content.len());
        let text = content[start..end].trim();
        if !text.is_empty() {
            comments.push(HabitDayComment {
                date: caps[1].to_string(),
                text: text.to_string(),
            });
        }
    }
    comments
}

fn render_habit_comment_file(
    items: &[HabitDayComment],
    habit_id: i64,
    habit_name: &str,
    beginning: &str,
) -> String {
    let mut ordered = items.to_vec();
    ordered.sort_by(|left, right| left.date.cmp(&right.date));
    let mut front = beginning.replace("\r\n", "\n").trim().to_string();
    if !front.contains("habit-id:") {
        if front.ends_with("---") {
            front.insert_str(front.len() - 3, &format!("habit-id: {habit_id}\n"));
        } else {
            front = format!("---\nhabit-id: {habit_id}\n---");
        }
    }
    let mut lines = vec![
        front,
        String::new(),
        format!("# {}", habit_name.trim()),
        String::new(),
    ];
    for item in ordered {
        lines.push(format!("## {}", item.date));
        lines.push(String::new());
        lines.push(item.text.trim_end().to_string());
        lines.push(String::new());
    }
    let mut text = lines.join("\n");
    while text.ends_with('\n') {
        text.pop();
    }
    text.push('\n');
    text
}

fn new_habit_file(root: &Path, habit_id: i64, habit_name: &str) -> PathBuf {
    let folder_name = format!("{habit_id:04}-{}", folder_slug(habit_name));
    root.join(&folder_name).join(format!("{folder_name}.md"))
}

fn folder_slug(name: &str) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .filter(|ch| !matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'))
        .collect();
    let slug = cleaned
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-")
        .trim_matches(|ch| ch == '.' || ch == '-')
        .to_string();
    if slug.is_empty() {
        "habit".into()
    } else {
        slug
    }
}

pub fn resolve_habit_comments_root(config: &Value) -> Option<PathBuf> {
    let raw = config
        .get("path_habit_comments")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if !raw.is_empty() {
        return Some(PathBuf::from(raw));
    }
    notes_parent(config).map(|parent| parent.join(DEFAULT_DIR))
}

fn notes_parent(config: &Value) -> Option<PathBuf> {
    let diary = config
        .get("path_diary")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if !diary.is_empty() {
        let path = PathBuf::from(diary);
        if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("diary"))
        {
            return path.parent().and_then(Path::parent).map(Path::to_path_buf);
        }
        if path.file_name().and_then(|name| name.to_str()) == Some("Notes-Diaries") {
            return path.parent().map(Path::to_path_buf);
        }
    }
    let notes = config
        .get("path_notes")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if !notes.is_empty() {
        return notes_parent_from_path(Path::new(notes));
    }
    config
        .get("paths_notes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::trim)
        .find(|item| !item.is_empty())
        .and_then(|item| notes_parent_from_path(Path::new(item)))
}

fn notes_parent_from_path(path: &Path) -> Option<PathBuf> {
    if path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with("Notes"))
    {
        path.parent().map(Path::to_path_buf)
    } else {
        Some(path.to_path_buf())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn write_and_parse_comment_file() {
        let root = std::env::temp_dir().join(format!("hsk-habit-comments-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let store = HabitCommentsStore::from_config(&json!({
            "path_habit_comments": root.to_string_lossy(),
        }));
        store
            .set_comment(7, "2026-12-20", "Felt good", "Run")
            .unwrap();
        assert_eq!(store.comment(7, "2026-12-20"), "Felt good");
        store.set_comment(7, "2026-12-20", "", "Run").unwrap();
        assert!(store.comment(7, "2026-12-20").is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }
}
