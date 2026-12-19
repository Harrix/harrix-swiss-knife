//! App config via `harrix-rslib` (`h.dev.config_load` parity).

use std::path::Path;

use serde_json::Value;

/// Load `config/config.json` the same way Python apps call `h.dev.config_load`.
pub fn load_app_config(project_root: &Path) -> Option<Value> {
    let path = project_root.join("config").join("config.json");
    harrix_rslib::dev::config_load(&path, false, true).ok()
}

/// Integer `apps.initial_count`, default 1000.
pub fn initial_count(config: &Value) -> i64 {
    config
        .get("apps")
        .and_then(|apps| apps.get("initial_count"))
        .and_then(Value::as_i64)
        .filter(|n| *n > 0)
        .unwrap_or(1000)
}

/// Integer `apps.load_more_count`, default 500.
pub fn load_more_count(config: &Value) -> i64 {
    config
        .get("apps")
        .and_then(|apps| apps.get("load_more_count"))
        .and_then(Value::as_i64)
        .filter(|n| *n > 0)
        .unwrap_or(500)
}
