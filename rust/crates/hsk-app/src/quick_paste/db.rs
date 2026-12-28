//! Quick paste SQLite — Python `apps/snippets/database_manager.py`.

use std::path::{Path, PathBuf};

use rusqlite::{params, Connection};

pub const ZONE_PHRASE: &str = "phrase";
pub const ZONE_EMOJI: &str = "emoji";
pub const ZONE_SYMBOL: &str = "symbol";
pub const ZONE_COLOR: &str = "color";
pub const ZONES: [&str; 4] = [ZONE_PHRASE, ZONE_EMOJI, ZONE_SYMBOL, ZONE_COLOR];

#[derive(Clone)]
pub struct SnippetItem {
    pub id: i64,
    pub zone: String,
    pub value: String,
    pub hint: String,
    pub created_at: String,
    pub last_used_at: Option<String>,
}

pub struct SnippetsDb {
    pub path: PathBuf,
    recover_sql: PathBuf,
}

impl SnippetsDb {
    pub fn open(path: PathBuf, project_root: &Path) -> Self {
        let db = Self {
            path,
            recover_sql: project_root.join("src/harrix_swiss_knife/apps/snippets/recover.sql"),
        };
        db.ensure_schema();
        db.ensure_seed();
        db
    }

    fn conn(&self) -> rusqlite::Result<Connection> {
        Connection::open(&self.path)
    }

    fn ensure_schema(&self) {
        let Ok(conn) = self.conn() else {
            return;
        };
        let exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'items'",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);
        if exists > 0 {
            return;
        }
        if let Ok(sql) = std::fs::read_to_string(&self.recover_sql) {
            let _ = conn.execute_batch(&sql);
        }
    }

    /// Python `ensure_seed_emojis` / `ensure_seed_colors`: insert recover.sql emoji and colors that are missing.
    fn ensure_seed(&self) {
        let Ok(sql) = std::fs::read_to_string(&self.recover_sql) else {
            return;
        };
        for line in sql.lines() {
            let Some((zone, value, hint)) = parse_recover_insert(line) else {
                continue;
            };
            if zone != ZONE_EMOJI && zone != ZONE_COLOR {
                continue;
            }
            if !self.has_value(&zone, &value, None) {
                self.add_item(&zone, &value, &hint);
            }
        }
    }

    pub fn list_items(&self, zone: &str) -> Vec<SnippetItem> {
        let Ok(conn) = self.conn() else {
            return Vec::new();
        };
        let Ok(mut stmt) = conn.prepare(
            "SELECT _id, zone, value, hint, created_at, last_used_at FROM items WHERE zone = ?1 ORDER BY sort_index, _id",
        ) else {
            return Vec::new();
        };
        stmt.query_map([zone], |row| {
            Ok(SnippetItem {
                id: row.get(0)?,
                zone: row.get(1)?,
                value: row.get(2)?,
                hint: row.get(3)?,
                created_at: row.get(4)?,
                last_used_at: row.get(5)?,
            })
        })
        .ok()
        .map(|rows| rows.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    pub fn zone_sort(&self, zone: &str) -> (String, bool) {
        let Ok(conn) = self.conn() else {
            return ("alpha".into(), false);
        };
        conn.query_row(
            "SELECT mode, descending FROM zone_sort WHERE zone = ?1",
            [zone],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)? != 0)),
        )
        .unwrap_or_else(|_| ("alpha".into(), false))
    }

    pub fn set_zone_sort(&self, zone: &str, mode: &str, descending: bool) {
        let Ok(conn) = self.conn() else {
            return;
        };
        let _ = conn.execute(
            "INSERT INTO zone_sort (zone, mode, descending) VALUES (?1, ?2, ?3)
             ON CONFLICT(zone) DO UPDATE SET mode = excluded.mode, descending = excluded.descending",
            params![zone, mode, i64::from(descending)],
        );
    }

    pub fn add_item(&self, zone: &str, value: &str, hint: &str) {
        let value = normalize_value(zone, value);
        if value.is_empty() || self.has_value(zone, &value, None) {
            return;
        }
        let Ok(conn) = self.conn() else {
            return;
        };
        let next: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(sort_index), -1) + 1 FROM items WHERE zone = ?1",
                [zone],
                |row| row.get(0),
            )
            .unwrap_or(0);
        let created = utc_now_iso();
        let _ = conn.execute(
            "INSERT INTO items (zone, value, hint, created_at, last_used_at, sort_index)
             VALUES (?1, ?2, ?3, ?4, NULL, ?5)",
            params![zone, value, hint.trim(), created, next],
        );
    }

    pub fn update_item(&self, id: i64, zone: &str, value: &str, hint: &str) {
        let value = normalize_value(zone, value);
        if value.is_empty() || self.has_value(zone, &value, Some(id)) {
            return;
        }
        let Ok(conn) = self.conn() else {
            return;
        };
        let _ = conn.execute(
            "UPDATE items SET value = ?1, hint = ?2 WHERE _id = ?3",
            params![value, hint.trim(), id],
        );
    }

    pub fn delete_item(&self, id: i64) {
        let Ok(conn) = self.conn() else {
            return;
        };
        let _ = conn.execute("DELETE FROM items WHERE _id = ?1", [id]);
    }

    pub fn mark_used(&self, id: i64) {
        let Ok(conn) = self.conn() else {
            return;
        };
        let _ = conn.execute(
            "UPDATE items SET last_used_at = ?1 WHERE _id = ?2",
            params![utc_now_iso(), id],
        );
    }

    pub fn has_value(&self, zone: &str, value: &str, exclude: Option<i64>) -> bool {
        let needle = normalize_value(zone, value);
        self.list_items(zone)
            .into_iter()
            .any(|item| exclude != Some(item.id) && values_equal(zone, &item.value, &needle))
    }

    pub fn replace_zone(&self, zone: &str, items: &[(String, String)]) {
        let Ok(conn) = self.conn() else {
            return;
        };
        let _ = conn.execute("DELETE FROM items WHERE zone = ?1", [zone]);
        let created = utc_now_iso();
        for (index, (value, hint)) in items.iter().enumerate() {
            let value = normalize_value(zone, value);
            if value.is_empty() {
                continue;
            }
            let _ = conn.execute(
                "INSERT INTO items (zone, value, hint, created_at, last_used_at, sort_index)
                 VALUES (?1, ?2, ?3, ?4, NULL, ?5)",
                params![zone, value, hint.trim(), created, index as i64],
            );
        }
    }
}

pub fn normalize_value(zone: &str, value: &str) -> String {
    let text = value.trim();
    if zone == ZONE_COLOR {
        let text = strip_brackets(text);
        if let Some(rest) = text.strip_prefix('#') {
            if !rest.is_empty() {
                return format!("#{}", rest.to_lowercase());
            }
        }
        return text.to_lowercase();
    }
    text.to_string()
}

pub fn values_equal(zone: &str, left: &str, right: &str) -> bool {
    let left = normalize_value(zone, left);
    let right = normalize_value(zone, right);
    if zone == ZONE_COLOR {
        left.eq_ignore_ascii_case(&right)
    } else {
        left == right
    }
}

pub fn strip_brackets(text: &str) -> String {
    let value = text.trim();
    if value.starts_with('[') && value.ends_with(']') && value.len() >= 2 {
        value[1..value.len() - 1].trim().to_string()
    } else {
        value.to_string()
    }
}

pub fn matches_search(item: &SnippetItem, query: &str) -> bool {
    let needle = query.trim();
    if needle.is_empty() {
        return true;
    }
    let folded = needle.to_lowercase();
    let swapped = harrix_rslib::text::swap_keyboard_layout(needle).to_lowercase();
    let hay = item.value.to_lowercase();
    let hint = item.hint.to_lowercase();
    hay.contains(&folded)
        || hay.contains(&swapped)
        || hint.contains(&folded)
        || hint.contains(&swapped)
}

pub fn sort_items(mut items: Vec<SnippetItem>, mode: &str, descending: bool) -> Vec<SnippetItem> {
    if mode == "used" {
        items.sort_by(
            |left, right| match (&left.last_used_at, &right.last_used_at) {
                (Some(a), Some(b)) => {
                    if descending {
                        a.cmp(b)
                    } else {
                        b.cmp(a)
                    }
                }
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => left.value.to_lowercase().cmp(&right.value.to_lowercase()),
            },
        );
    } else if mode == "added" {
        items.sort_by(|left, right| {
            let order = left
                .created_at
                .cmp(&right.created_at)
                .then(left.id.cmp(&right.id));
            if descending {
                order
            } else {
                order.reverse()
            }
        });
    } else {
        items.sort_by(|left, right| {
            let order = left.value.to_lowercase().cmp(&right.value.to_lowercase());
            if descending {
                order.reverse()
            } else {
                order
            }
        });
    }
    if items.iter().any(|item| item.zone == ZONE_SYMBOL) {
        pin_dashes(items)
    } else {
        items
    }
}

fn pin_dashes(items: Vec<SnippetItem>) -> Vec<SnippetItem> {
    let mut dashes = Vec::new();
    let mut rest = Vec::new();
    for item in items {
        if let Some(rank) = dash_rank(&item.value) {
            dashes.push((rank, item));
        } else {
            rest.push(item);
        }
    }
    dashes.sort_by_key(|(rank, _)| *rank);
    dashes
        .into_iter()
        .map(|(_, item)| item)
        .chain(rest)
        .collect()
}

fn dash_rank(value: &str) -> Option<u8> {
    Some(match value.trim() {
        "-" => 0,
        "‐" | "‑" => 1,
        "−" => 2,
        "‒" => 3,
        "–" | "－" => 4,
        "—" => 5,
        "―" => 6,
        "⸺" => 7,
        "⸻" => 8,
        _ => return None,
    })
}

fn utc_now_iso() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = tod / 3600;
    let minute = (tod % 3600) / 60;
    let second = tod % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}+00:00")
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };
    (year as i32, month, day)
}

fn parse_recover_insert(line: &str) -> Option<(String, String, String)> {
    let marker = "VALUES ('";
    let start = line.find(marker)? + marker.len();
    let rest = &line[start..];
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut chars = rest.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\'' {
            if chars.peek() == Some(&'\'') {
                chars.next();
                current.push('\'');
                continue;
            }
            parts.push(std::mem::take(&mut current));
            if parts.len() == 3 {
                break;
            }
            continue;
        }
        if parts.len() < 3 {
            current.push(ch);
        }
    }
    if parts.len() < 3 {
        return None;
    }
    Some((parts[0].clone(), parts[1].clone(), parts[2].clone()))
}

pub fn parse_bulk(text: &str, zone: &str) -> Vec<(String, String)> {
    let mut items = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if zone == ZONE_PHRASE || zone == ZONE_EMOJI {
            items.push((line.to_string(), String::new()));
            continue;
        }
        if let Some((value, hint)) = line.split_once(" | ") {
            items.push((value.trim().to_string(), hint.trim().to_string()));
        } else if line.starts_with('#') && line.contains(':') {
            let (value, hint) = line.split_once(':').unwrap_or((line, ""));
            items.push((value.trim().to_string(), hint.trim().to_string()));
        } else {
            items.push((line.to_string(), String::new()));
        }
    }
    items
}

pub fn serialize_items(items: &[SnippetItem]) -> String {
    items
        .iter()
        .map(|item| {
            if (item.zone == ZONE_SYMBOL || item.zone == ZONE_COLOR) && !item.hint.is_empty() {
                format!("{} | {}", item.value, item.hint)
            } else {
                item.value.clone()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn parse_hex_color(value: &str) -> Option<u32> {
    let text = value.trim().trim_start_matches('#');
    if text.len() != 6 {
        return None;
    }
    u32::from_str_radix(text, 16).ok()
}
