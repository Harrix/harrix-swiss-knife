//! Native Commands prefs, theme, and action usage — no Python worker.

use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use crate::ipc::Prefs;

fn config_path(root: &Path) -> PathBuf {
    root.join("config").join("config.json")
}

fn temp_config_path(root: &Path) -> PathBuf {
    root.join("config").join("config-temp.json")
}

fn usage_path(root: &Path) -> PathBuf {
    root.join("config").join("action_usage.json")
}

fn load_json(path: &Path) -> Value {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or(Value::Object(Map::new()))
}

fn save_json(path: &Path, value: &Value) {
    if let Ok(text) = serde_json::to_string_pretty(value) {
        let _ = std::fs::write(path, format!("{text}\n"));
    }
}

/// Load Commands window prefs from `config.json` / `config-temp.json`.
pub fn load(root: &Path) -> Prefs {
    let config = crate::config::load_app_config(root).unwrap_or(Value::Null);
    let temp =
        harrix_rslib::dev::config_load(config_path(root), true, false).unwrap_or(Value::Null);
    let show = config
        .get("show_main_window_on_startup")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let theme = config
        .get("ui_theme")
        .and_then(Value::as_str)
        .unwrap_or("light")
        .to_ascii_lowercase();
    let sort = temp
        .get("main_window_sort_mode")
        .and_then(Value::as_str)
        .unwrap_or("menu")
        .to_string();
    Prefs {
        show_on_startup: show,
        ui_theme: if theme == "dark" {
            "dark".into()
        } else {
            "light".into()
        },
        sort_mode: if sort == "newest" {
            "newest".into()
        } else {
            "menu".into()
        },
    }
}

/// Persist `ui_theme` in `config.json`.
pub fn set_theme(root: &Path, theme: &str) -> Prefs {
    let theme = if theme.eq_ignore_ascii_case("dark") {
        "dark"
    } else {
        "light"
    };
    let _ =
        harrix_rslib::dev::config_update_value("ui_theme", json!(theme), config_path(root), false);
    load(root)
}

/// Persist Commands sort mode in `config-temp.json`.
pub fn set_sort_mode(root: &Path, mode: &str) -> Prefs {
    let mode = if mode.eq_ignore_ascii_case("newest") {
        "newest"
    } else {
        "menu"
    };
    let path = temp_config_path(root);
    if !path.is_file() {
        save_json(&path, &json!({}));
    }
    let _ = harrix_rslib::dev::config_update_value(
        "main_window_sort_mode",
        json!(mode),
        config_path(root),
        true,
    );
    load(root)
}

/// Persist startup checkbox in `config.json`.
pub fn set_show_on_startup(root: &Path, enabled: bool) -> Prefs {
    let _ = harrix_rslib::dev::config_update_value(
        "show_main_window_on_startup",
        json!(enabled),
        config_path(root),
        false,
    );
    load(root)
}

/// Recent GUI action class names, newest first.
pub fn recent_ids(root: &Path, limit: usize) -> Vec<String> {
    let usage = load_json(&usage_path(root));
    let Some(map) = usage.as_object() else {
        return Vec::new();
    };
    let mut ranked: Vec<(i64, String)> = map
        .iter()
        .filter(|(name, _)| name.as_str() != "OnExit")
        .filter_map(|(name, entry)| {
            let stamp = last_used_gui(entry)?;
            Some((stamp_seconds(stamp).unwrap_or(i64::MIN), name.clone()))
        })
        .collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    ranked
        .into_iter()
        .take(limit.max(1))
        .map(|(_, id)| id)
        .collect()
}

/// GUI recency stamp. Old records without one count only when every run was a GUI run.
fn last_used_gui(entry: &Value) -> Option<&str> {
    let text = |key: &str| {
        let value = entry.get(key).and_then(Value::as_str);
        value.filter(|stamp| !stamp.is_empty())
    };
    let runs = |key: &str| entry.get(key).and_then(Value::as_i64).unwrap_or(0);
    text("last_used_gui").or_else(|| {
        if runs("gui") > 0 && runs("cli") == 0 {
            text("last_used")
        } else {
            None
        }
    })
}

/// Unix seconds of an ISO date or date-time; a stamp without an offset is UTC.
pub fn stamp_seconds(text: &str) -> Option<i64> {
    let number = |from: usize, to: usize| text.get(from..to)?.parse::<i64>().ok();
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let days =
        crate::vscode_actions::editors::days_from_civil(year as u16, month as u16, day as u16);
    if text.len() == 10 {
        return Some(days * 86_400);
    }
    let clock = number(11, 13)? * 3_600 + number(14, 16)? * 60 + number(17, 19).unwrap_or(0);
    let tail = text.get(16..).unwrap_or("");
    let offset = match tail.rfind(['+', '-']) {
        Some(at) => {
            let sign = if tail[at..].starts_with('-') { -1 } else { 1 };
            let mut parts = tail[at + 1..].split(':');
            let mut part = || parts.next().unwrap_or("0").parse::<i64>().ok();
            sign * (part()? * 3_600 + part()? * 60)
        }
        None => 0,
    };
    Some(days * 86_400 + clock - offset)
}

/// Increment GUI usage counters for `class_name`.
pub fn record_gui(root: &Path, class_name: &str) {
    if class_name.is_empty() {
        return;
    }
    let path = usage_path(root);
    let mut data = load_json(&path);
    if !data.is_object() {
        data = json!({});
    }
    let stamp = now_stamp();
    let obj = data.as_object_mut().expect("object");
    let entry = obj.entry(class_name.to_string()).or_insert_with(
        || json!({"count": 0, "gui": 0, "cli": 0, "last_used": "", "last_used_gui": ""}),
    );
    if let Some(map) = entry.as_object_mut() {
        let count = map.get("count").and_then(Value::as_i64).unwrap_or(0) + 1;
        let gui = map.get("gui").and_then(Value::as_i64).unwrap_or(0) + 1;
        map.insert("count".into(), json!(count));
        map.insert("gui".into(), json!(gui));
        map.insert("last_used".into(), json!(stamp.clone()));
        map.insert("last_used_gui".into(), json!(stamp));
    }
    save_json(&path, &data);
}

fn now_stamp() -> String {
    // Match Python `datetime.now(UTC).astimezone().isoformat(timespec="seconds")`.
    #[cfg(windows)]
    {
        #[repr(C)]
        struct SystemTime {
            year: u16,
            month: u16,
            day_of_week: u16,
            day: u16,
            hour: u16,
            minute: u16,
            second: u16,
            milliseconds: u16,
        }
        #[repr(C)]
        struct TimeZoneInformation {
            bias: i32,
            standard_name: [u16; 32],
            standard_date: SystemTime,
            standard_bias: i32,
            daylight_name: [u16; 32],
            daylight_date: SystemTime,
            daylight_bias: i32,
        }
        extern "system" {
            fn GetLocalTime(time: *mut SystemTime);
            fn GetTimeZoneInformation(info: *mut TimeZoneInformation) -> u32;
        }
        const TIME_ZONE_ID_INVALID: u32 = 0xffff_ffff;
        const TIME_ZONE_ID_DAYLIGHT: u32 = 2; // STANDARD=1, UNKNOWN=0
        let mut local = SystemTime {
            year: 0,
            month: 0,
            day_of_week: 0,
            day: 0,
            hour: 0,
            minute: 0,
            second: 0,
            milliseconds: 0,
        };
        let mut zone = TimeZoneInformation {
            bias: 0,
            standard_name: [0; 32],
            standard_date: SystemTime {
                year: 0,
                month: 0,
                day_of_week: 0,
                day: 0,
                hour: 0,
                minute: 0,
                second: 0,
                milliseconds: 0,
            },
            standard_bias: 0,
            daylight_name: [0; 32],
            daylight_date: SystemTime {
                year: 0,
                month: 0,
                day_of_week: 0,
                day: 0,
                hour: 0,
                minute: 0,
                second: 0,
                milliseconds: 0,
            },
            daylight_bias: 0,
        };
        let zone_id = unsafe {
            GetLocalTime(&mut local);
            GetTimeZoneInformation(&mut zone)
        };
        // UTC = local + total_bias; ISO offset is the inverse.
        let mut total_bias = zone.bias;
        if zone_id != TIME_ZONE_ID_INVALID {
            if zone_id == TIME_ZONE_ID_DAYLIGHT {
                total_bias += zone.daylight_bias;
            } else {
                total_bias += zone.standard_bias;
            }
        }
        let offset_min = -total_bias;
        let sign = if offset_min >= 0 { '+' } else { '-' };
        let abs = offset_min.unsigned_abs();
        return format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{sign}{:02}:{:02}",
            local.year,
            local.month,
            local.day,
            local.hour,
            local.minute,
            local.second,
            abs / 60,
            abs % 60
        );
    }
    #[cfg(not(windows))]
    {
        let date = crate::soft_calendar::CivilDate::today();
        format!(
            "{:04}-{:02}-{:02}T00:00:00+00:00",
            date.year, date.month, date.day
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stamp_seconds_respects_offsets() {
        let utc = stamp_seconds("2026-12-26T12:00:00+00:00").unwrap();
        assert_eq!(stamp_seconds("2026-12-26T15:00:00+03:00"), Some(utc));
        assert_eq!(stamp_seconds("2026-12-26T07:00:00-05:00"), Some(utc));
        assert_eq!(stamp_seconds("2026-12-26T12:00:00"), Some(utc));
        assert_eq!(stamp_seconds("2026-12-26"), Some(utc - 12 * 3_600));
        assert_eq!(stamp_seconds("1970-01-02"), Some(86_400));
        assert_eq!(stamp_seconds("no date"), None);
    }

    #[test]
    fn recent_ids_skip_cli_runs() {
        let root = std::env::temp_dir().join("hsk_recent_ids_test");
        std::fs::create_dir_all(root.join("config")).unwrap();
        let usage = json!({
            "OnCli": {"count": 1, "gui": 0, "cli": 1, "last_used": "2026-12-26T15:00:00+03:00"},
            "OnMixed": {"count": 2, "gui": 1, "cli": 1, "last_used": "2026-12-26T14:00:00+03:00"},
            "OnOld": {"count": 1, "gui": 1, "cli": 0, "last_used": "2026-12-20T00:00:00"},
            "OnExit": {"count": 1, "gui": 1, "cli": 0, "last_used_gui": "2026-12-26T16:00:00+03:00"},
            "OnGui": {"count": 1, "gui": 1, "cli": 0, "last_used_gui": "2026-12-26T13:00:00+03:00"},
        });
        save_json(&usage_path(&root), &usage);
        assert_eq!(recent_ids(&root, 9), vec!["OnGui", "OnOld"]);
        let _ = std::fs::remove_dir_all(&root);
    }
}
