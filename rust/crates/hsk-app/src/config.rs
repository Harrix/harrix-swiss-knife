//! App config via `harrix-rslib` (`h.dev.config_load` parity).

use std::path::{Path, PathBuf};

use serde_json::Value;

/// Path to `config/config.json` under `project_root`.
pub fn config_file_path(project_root: &Path) -> PathBuf {
    project_root.join("config").join("config.json")
}

/// Path to `config/config-temp.json` under `project_root`.
pub fn temp_config_file_path(project_root: &Path) -> PathBuf {
    project_root.join("config").join("config-temp.json")
}

/// Load `config/config.json` the same way Python apps call `h.dev.config_load`.
pub fn load_app_config(project_root: &Path) -> Option<Value> {
    let path = config_file_path(project_root);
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
