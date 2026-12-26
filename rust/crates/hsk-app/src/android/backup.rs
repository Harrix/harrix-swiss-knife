//! Shared backup roots via `harrix-rslib` config load.

use std::path::{Path, PathBuf};

use serde_json::Value;

/// `{path_backups}` using temp config, then `config.json`, then LocalAppData.
pub fn resolve_backup_dir(root: &Path) -> PathBuf {
    let config_path = root.join("config").join("config.json");
    if let Some(path) = path_backups_from_load(&config_path, true) {
        return path;
    }
    if let Some(path) = path_backups_from_load(&config_path, false) {
        return path;
    }
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("HarrixSwissKnife")
        .join("Backups")
}

pub fn beat_saber_backup_root(root: &Path) -> PathBuf {
    let dest = resolve_backup_dir(root).join("BeatSaber");
    let _ = std::fs::create_dir_all(&dest);
    dest
}

pub fn oculus_screenshots_backup_root(root: &Path) -> PathBuf {
    let dest = resolve_backup_dir(root).join("Oculus").join("Screenshots");
    let _ = std::fs::create_dir_all(&dest);
    dest
}

fn path_backups_from_load(config_path: &Path, is_temp: bool) -> Option<PathBuf> {
    // Python `backup_paths` calls `h.dev.config_load(..., resolve_snippets=False)`.
    let loaded = harrix_rslib::dev::config_load(config_path, is_temp, false).ok()?;
    path_backups_from_mapping(&loaded)
}

fn path_backups_from_mapping(data: &Value) -> Option<PathBuf> {
    if let Some(raw) = data
        .get("path_backups")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
    {
        return Some(windows_path(raw));
    }
    data.get("musicbee")
        .and_then(|block| block.get("backup_dir"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(windows_path)
}

/// Config paths have forward slashes. Python `Path` shows them with backslashes.
fn windows_path(raw: &str) -> PathBuf {
    Path::new(raw).components().collect()
}
