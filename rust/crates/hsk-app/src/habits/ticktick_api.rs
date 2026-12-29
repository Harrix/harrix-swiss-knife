//! TickTick Open API client for habit list, create, and check-in.

use std::path::Path;
use std::time::Duration;

use serde_json::{json, Value};

use super::ticktick_local::stamp_to_iso_date;
use super::ticktick_plan::{TickTickHabit, TickTickPayload};

const TICKTICK_API_BASE: &str = "https://api.ticktick.com/open/v1";
const TICKTICK_DONE_STATUS: i64 = 2;
pub const DEFAULT_HABIT_COLOR: &str = "#4D8CF5";
pub const DEFAULT_HABIT_ICON_RES: &str = "habit_reading";
pub const FALLBACK_FROM_STAMP: i32 = 20_000_101;
const TOKEN_FILENAMES: [&str; 2] = ["ticktick-api-key.txt", "ticktick-apy-key.txt"];
const STAMP_LENGTH: usize = 8;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);

/// TickTick Open API operations used by habit sync.
pub trait HabitsClient {
    fn export_habits_payload(
        &self,
        to_stamp: i32,
        from_stamp: i32,
    ) -> Result<TickTickPayload, String>;
    fn checkin_done(&self, habit_id: &str, stamp: i32) -> Result<(), String>;
    fn create_boolean_habit(&self, name: &str) -> Result<String, String>;
    fn ensure_habit_icon(&self, habit_id: &str) -> Result<(), String>;
}

/// Minimal TickTick Open API client for habits.
pub struct TickTickHabitsClient {
    token: String,
}

impl TickTickHabitsClient {
    /// Create a client authenticated with a personal `tp_*` Bearer token.
    pub fn new(token: &str) -> Result<Self, String> {
        let cleaned = token.trim();
        if cleaned.is_empty() {
            return Err("TickTick API token is empty".into());
        }
        Ok(Self {
            token: cleaned.to_string(),
        })
    }

    fn list_habits(&self) -> Result<Vec<Value>, String> {
        let payload = self.request("GET", "/habit", None, None)?;
        let Some(items) = payload.as_array() else {
            return Err("TickTick habit list response must be a list".into());
        };
        Ok(items
            .iter()
            .filter(|item| item.is_object())
            .cloned()
            .collect())
    }

    fn get_done_dates_by_habit(
        &self,
        habit_ids: &[String],
        from_stamp: i32,
        to_stamp: i32,
    ) -> Result<std::collections::HashMap<String, Vec<String>>, String> {
        if habit_ids.is_empty() {
            return Ok(std::collections::HashMap::new());
        }
        let query = format!(
            "habitIds={}&from={from_stamp}&to={to_stamp}",
            encode_query(&habit_ids.join(","))
        );
        let raw = self.request("GET", "/habit/checkins", Some(&query), None)?;
        let Some(blocks) = raw.as_array() else {
            return Err("TickTick check-ins response must be a list".into());
        };
        let mut grouped: std::collections::HashMap<String, std::collections::BTreeSet<String>> =
            std::collections::HashMap::new();
        for block in blocks {
            let Some(block) = block.as_object() else {
                continue;
            };
            let habit_id = json_text(block.get("habitId").or_else(|| block.get("id")));
            if habit_id.is_empty() {
                continue;
            }
            let Some(checkins) = block.get("checkins").and_then(Value::as_array) else {
                continue;
            };
            for checkin in checkins {
                let Some(checkin) = checkin.as_object() else {
                    continue;
                };
                if !checkin_is_done(checkin) {
                    continue;
                }
                let Some(iso) = stamp_to_iso_date(checkin.get("stamp")) else {
                    continue;
                };
                grouped.entry(habit_id.clone()).or_default().insert(iso);
            }
        }
        Ok(grouped
            .into_iter()
            .map(|(habit_id, dates)| (habit_id, dates.into_iter().collect()))
            .collect())
    }

    fn request(
        &self,
        method: &str,
        path: &str,
        query: Option<&str>,
        body: Option<&Value>,
    ) -> Result<Value, String> {
        if crate::job_cancel::cancelled() {
            return Err("Cancelled".into());
        }
        let mut url = format!("{TICKTICK_API_BASE}{path}");
        if let Some(query) = query {
            url = format!("{url}?{query}");
        }
        let auth = format!("Bearer {}", self.token);
        let result = if method == "POST" {
            let payload = body.cloned().unwrap_or(Value::Null);
            ureq::post(&url)
                .header("Authorization", &auth)
                .header("Accept", "application/json")
                .header("Content-Type", "application/json")
                .config()
                .timeout_global(Some(REQUEST_TIMEOUT))
                .build()
                .send_json(&payload)
        } else {
            ureq::get(&url)
                .header("Authorization", &auth)
                .header("Accept", "application/json")
                .config()
                .timeout_global(Some(REQUEST_TIMEOUT))
                .build()
                .call()
        };
        let mut response = match result {
            Ok(response) => response,
            Err(ureq::Error::StatusCode(code)) => {
                return Err(format!("TickTick API HTTP {code} for {method} {path}"));
            }
            Err(err) => {
                return Err(format!(
                    "TickTick API network error for {method} {path}: {err}"
                ));
            }
        };
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|err| format!("TickTick API read error for {method} {path}: {err}"))?;
        if text.trim().is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&text)
            .map_err(|_| format!("TickTick API returned invalid JSON for {method} {path}"))
    }
}

impl HabitsClient for TickTickHabitsClient {
    fn export_habits_payload(
        &self,
        to_stamp: i32,
        from_stamp: i32,
    ) -> Result<TickTickPayload, String> {
        let habits = self.list_habits()?;
        let habit_ids: Vec<String> = habits
            .iter()
            .filter_map(|habit| {
                let id = json_text(habit.get("id"));
                if id.is_empty() {
                    None
                } else {
                    Some(id)
                }
            })
            .collect();
        let dates_by_id = self.get_done_dates_by_habit(&habit_ids, from_stamp, to_stamp)?;
        let mut payload_habits = Vec::new();
        for habit in habits {
            let habit_id = json_text(habit.get("id"));
            let dates = dates_by_id.get(&habit_id).cloned().unwrap_or_default();
            let status = habit.get("status");
            let archived = !matches!(status, None | Some(Value::Null))
                && status.and_then(Value::as_i64) != Some(0)
                && status.and_then(Value::as_str) != Some("0");
            payload_habits.push(TickTickHabit {
                id: habit_id,
                name: json_text(habit.get("name")),
                icon_res: Some(json_text(habit.get("iconRes")).trim().to_string()),
                habit_type: json_text(habit.get("type")),
                archived,
                archived_time: None,
                created_time: {
                    let created = json_text(habit.get("createdTime"));
                    if created.trim().is_empty() {
                        None
                    } else {
                        Some(created)
                    }
                },
                total_check_ins: habit
                    .get("totalCheckIns")
                    .and_then(Value::as_i64)
                    .unwrap_or(0),
                date_count: dates.len(),
                dates,
            });
        }
        Ok(TickTickPayload {
            database: "ticktick-open-api".into(),
            source: String::new(),
            habit_count: payload_habits.len(),
            habits: payload_habits,
        })
    }

    fn checkin_done(&self, habit_id: &str, stamp: i32) -> Result<(), String> {
        self.request(
            "POST",
            &format!("/habit/{habit_id}/checkin"),
            None,
            Some(&json!({
                "stamp": stamp,
                "value": 1.0,
                "goal": 1.0,
                "status": TICKTICK_DONE_STATUS,
            })),
        )?;
        Ok(())
    }

    fn create_boolean_habit(&self, name: &str) -> Result<String, String> {
        let payload = self.request(
            "POST",
            "/habit",
            None,
            Some(&json!({
                "name": name,
                "iconRes": DEFAULT_HABIT_ICON_RES,
                "color": DEFAULT_HABIT_COLOR,
                "type": "Boolean",
                "goal": 1.0,
                "step": 1.0,
                "unit": "Count",
                "repeatRule": "RRULE:FREQ=DAILY;INTERVAL=1",
                "recordEnable": false,
            })),
        )?;
        let id = json_text(payload.get("id"));
        if id.is_empty() {
            return Err("TickTick create habit returned unexpected payload".into());
        }
        Ok(id)
    }

    fn ensure_habit_icon(&self, habit_id: &str) -> Result<(), String> {
        self.request(
            "POST",
            &format!("/habit/{habit_id}"),
            None,
            Some(&json!({
                "iconRes": DEFAULT_HABIT_ICON_RES,
                "color": DEFAULT_HABIT_COLOR,
            })),
        )?;
        Ok(())
    }
}

/// Convert `YYYY-MM-DD` to TickTick `YYYYMMDD` integer.
pub fn iso_to_ticktick_stamp(day: &str) -> Result<i32, String> {
    let text = day.trim().replace('-', "");
    if text.len() != STAMP_LENGTH || !text.chars().all(|ch| ch.is_ascii_digit()) {
        return Err(format!("Invalid ISO date for TickTick stamp: {day}"));
    }
    text.parse()
        .map_err(|_| format!("Invalid ISO date for TickTick stamp: {day}"))
}

/// Return TickTick API token from env, config, or `api-keys` files.
pub fn resolve_ticktick_api_token(project_root: &Path) -> String {
    for env_name in ["TICKTICK_API_TOKEN", "TICKTICK_API_KEY"] {
        if let Ok(value) = std::env::var(env_name) {
            let token = normalize_token(&value);
            if !token.is_empty() {
                return token;
            }
        }
    }
    if let Some(config) = crate::config::load_app_config(project_root) {
        let token = normalize_token(
            config
                .get("ticktick_api_key")
                .and_then(Value::as_str)
                .unwrap_or(""),
        );
        if !token.is_empty() {
            return token;
        }
    }
    for filename in TOKEN_FILENAMES {
        let token = read_token_file(&project_root.join("api-keys").join(filename));
        if !token.is_empty() {
            return token;
        }
    }
    String::new()
}

/// Return whether TickTick would try to load `assets/habits/.png`.
pub fn ticktick_habit_icon_is_missing(icon_res: Option<&str>) -> bool {
    icon_res.unwrap_or("").trim().is_empty()
}

fn checkin_is_done(checkin: &serde_json::Map<String, Value>) -> bool {
    match checkin.get("status") {
        None | Some(Value::Null) => json_f64(checkin.get("value")) >= 1.0,
        Some(status) => status.as_i64() == Some(TICKTICK_DONE_STATUS),
    }
}

fn json_text(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Number(number)) => number.to_string(),
        Some(other) if !other.is_null() => other.to_string().trim_matches('"').to_string(),
        _ => String::new(),
    }
}

fn json_f64(value: Option<&Value>) -> f64 {
    match value {
        Some(Value::Number(number)) => number.as_f64().unwrap_or(0.0),
        Some(Value::String(text)) => text.parse().unwrap_or(0.0),
        _ => 0.0,
    }
}

fn normalize_token(raw: &str) -> String {
    let token = raw.trim();
    if token.is_empty() || token.starts_with("paste-your-") {
        String::new()
    } else {
        token.to_string()
    }
}

fn read_token_file(path: &Path) -> String {
    let Ok(text) = std::fs::read_to_string(path) else {
        return String::new();
    };
    let first = text.lines().next().unwrap_or("");
    normalize_token(first)
}

fn encode_query(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b',' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_stamp_roundtrip() {
        assert_eq!(iso_to_ticktick_stamp("2026-08-21").unwrap(), 20260821);
        assert!(iso_to_ticktick_stamp("bad").is_err());
    }

    #[test]
    fn token_from_primary_and_legacy_files() {
        let root = std::env::temp_dir().join(format!(
            "hsk-tt-token-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|item| item.as_nanos())
                .unwrap_or(0)
        ));
        let keys = root.join("api-keys");
        std::fs::create_dir_all(&keys).unwrap();
        std::fs::write(
            keys.join("ticktick-api-key.txt"),
            "tp_test_token_value_here_xx\n",
        )
        .unwrap();
        assert_eq!(
            resolve_ticktick_api_token(&root),
            "tp_test_token_value_here_xx"
        );
        std::fs::remove_file(keys.join("ticktick-api-key.txt")).unwrap();
        std::fs::write(
            keys.join("ticktick-apy-key.txt"),
            "tp_legacy_name_token_xxxxx\n",
        )
        .unwrap();
        assert_eq!(
            resolve_ticktick_api_token(&root),
            "tp_legacy_name_token_xxxxx"
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn missing_icon_detects_blank_values() {
        assert!(ticktick_habit_icon_is_missing(Some("")));
        assert!(ticktick_habit_icon_is_missing(Some("  ")));
        assert!(ticktick_habit_icon_is_missing(None));
        assert!(!ticktick_habit_icon_is_missing(Some("habit_reading")));
    }
}
