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
    let temp = harrix_rslib::dev::config_load(config_path(root), true, false).unwrap_or(Value::Null);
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
        ui_theme: if theme == "dark" { "dark".into() } else { "light".into() },
        sort_mode: if sort == "newest" { "newest".into() } else { "menu".into() },
    }
}

/// Persist `ui_theme` in `config.json`.
pub fn set_theme(root: &Path, theme: &str) -> Prefs {
    let theme = if theme.eq_ignore_ascii_case("dark") {
        "dark"
    } else {
        "light"
    };
    let _ = harrix_rslib::dev::config_update_value("ui_theme", json!(theme), config_path(root), false);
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
    let mut ranked: Vec<(String, String)> = map
        .iter()
        .filter(|(name, _)| name.as_str() != "OnExit")
        .filter_map(|(name, entry)| {
            let stamp = entry
                .get("last_used_gui")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .or_else(|| entry.get("last_used").and_then(Value::as_str))
                .unwrap_or("")
                .to_string();
            if stamp.is_empty() {
                None
            } else {
                Some((stamp, name.clone()))
            }
        })
        .collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    ranked.into_iter().take(limit.max(1)).map(|(_, id)| id).collect()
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
    let entry = obj.entry(class_name.to_string()).or_insert_with(|| {
        json!({"count": 0, "gui": 0, "cli": 0, "last_used": "", "last_used_gui": ""})
    });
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

/// Last-used stamp for one action, or `-`.
pub fn usage_last(root: &Path, class_name: &str) -> String {
    let usage = load_json(&usage_path(root));
    usage
        .get(class_name)
        .and_then(|entry| {
            entry
                .get("last_used_gui")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .or_else(|| entry.get("last_used").and_then(Value::as_str))
        })
        .unwrap_or("-")
        .to_string()
}

/// Human-readable usage table, optionally highlighting one class.
pub fn usage_report(root: &Path, select: Option<&str>) -> String {
    let usage = load_json(&usage_path(root));
    let Some(map) = usage.as_object() else {
        return "No action usage recorded yet.".into();
    };
    let mut rows: Vec<_> = map.iter().collect();
    rows.sort_by(|a, b| {
        let ca = a.1.get("count").and_then(Value::as_i64).unwrap_or(0);
        let cb = b.1.get("count").and_then(Value::as_i64).unwrap_or(0);
        cb.cmp(&ca).then_with(|| a.0.cmp(b.0))
    });
    let mut lines = vec!["Action usage".to_string(), String::new()];
    for (name, entry) in rows {
        let mark = if select == Some(name.as_str()) { "▶ " } else { "  " };
        let count = entry.get("count").and_then(Value::as_i64).unwrap_or(0);
        let gui = entry.get("gui").and_then(Value::as_i64).unwrap_or(0);
        let last = entry
            .get("last_used_gui")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .or_else(|| entry.get("last_used").and_then(Value::as_str))
            .unwrap_or("-");
        lines.push(format!("{mark}{name}: {count} (gui {gui})  last {last}"));
    }
    lines.join("\n")
}

fn now_stamp() -> String {
    let date = crate::soft_calendar::CivilDate::today();
    format!(
        "{:04}-{:02}-{:02}T00:00:00",
        date.year, date.month, date.day
    )
}
