//! Load global action hotkey bindings from `config.json` (Python `action_hotkeys.py`).

use std::path::Path;

use serde_json::Value;

const HOTKEYS_KEY: &str = "hotkeys";

/// Retired keep-Windows screenshot variants; hotkeys remap to the unified actions.
fn canonical_hotkey_action(action: &str) -> &str {
    match action {
        "OnScreenshotRegionClipboardKeepWindows" => "OnScreenshotRegionClipboard",
        "OnScreenshotRegionKeepWindows" => "OnScreenshotRegion",
        other => other,
    }
}

/// One global hotkey bound to an action class name (e.g. `OnQuickLauncher`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionHotkeyBinding {
    pub action: String,
    pub hotkey: String,
}

/// Return hotkey bindings from `config.json`.
///
/// Expected shape::
///
/// ```json
/// "hotkeys": [
///   {"action": "OnQuickLauncher", "hotkeys": ["Ctrl+Shift+F1"]},
///   {"action": "OnScreenshotRegion", "hotkeys": ["Ctrl+Shift+F2"]}
/// ]
/// ```
///
/// Each entry may use `"hotkeys"` (list of strings) or a single `"hotkey"` string.
pub fn load_action_hotkeys(project_root: &Path) -> Vec<ActionHotkeyBinding> {
    let Some(data) = crate::config::load_app_config(project_root) else {
        return Vec::new();
    };
    load_action_hotkeys_from_value(&data)
}

/// Same as [`load_action_hotkeys`], but from an already-loaded config value.
pub fn load_action_hotkeys_from_value(config: &Value) -> Vec<ActionHotkeyBinding> {
    let Some(raw) = config.get(HOTKEYS_KEY).and_then(Value::as_array) else {
        return Vec::new();
    };

    let mut bindings = Vec::new();
    for item in raw {
        let Some(obj) = item.as_object() else {
            continue;
        };
        let action_raw = obj
            .get("action")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        let action = canonical_hotkey_action(action_raw);
        if action.is_empty() {
            continue;
        }
        for hotkey in hotkeys_from_entry(obj) {
            bindings.push(ActionHotkeyBinding {
                action: action.to_string(),
                hotkey,
            });
        }
    }
    bindings
}

/// Hotkey strings bound to `action_name`, in config order.
pub fn load_hotkeys_for_action(project_root: &Path, action_name: &str) -> Vec<String> {
    let name = action_name.trim();
    load_action_hotkeys(project_root)
        .into_iter()
        .filter(|b| b.action == name)
        .map(|b| b.hotkey)
        .collect()
}

fn hotkeys_from_entry(item: &serde_json::Map<String, Value>) -> Vec<String> {
    if let Some(list) = item.get("hotkeys").and_then(Value::as_array) {
        return list
            .iter()
            .filter_map(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
    }
    item.get("hotkey")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| vec![s.to_string()])
        .unwrap_or_default()
}
