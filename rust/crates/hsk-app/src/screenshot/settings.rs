//! Editor settings shared with Python through `config-temp.json`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use hsk_win::text_tile::TextAlignment;
use serde_json::{json, Value};

use super::annotate::{parse_hex, to_hex, TextStyle, Tool};
use crate::quick_paste::db::{SnippetsDb, ZONE_COLOR};

const TEXT_KEY: &str = "screenshot_text";
const COLORS_KEY: &str = "screenshot_tool_colors";
const SNAP_KEY: &str = "screenshot_annotation_snap";
const SAVE_DIR_KEY: &str = "screenshot_last_save_dir";
const PREVIEW_TEXT_KEY: &str = "screenshot_font_preview_text";
const DEFAULT_PREVIEW_TEXT: &str = "Example Пример Йё35";
const DEFAULT_COLOR: [u8; 4] = [0xDE, 0x2B, 0x26, 255];
const HIGHLIGHT_COLOR: [u8; 4] = [0xFF, 0xE1, 0x4A, 255];
pub const MIN_FONT_SIZE: f32 = 6.;
pub const MAX_FONT_SIZE: f32 = 200.;
const COLOR_TOOLS: [Tool; 8] = [
    Tool::Arrow,
    Tool::Rectangle,
    Tool::Ellipse,
    Tool::Line,
    Tool::Pen,
    Tool::Text,
    Tool::Highlight,
    Tool::Step,
];
/// Used when the Quick paste database is not available.
const FALLBACK_COLORS: [&str; 10] = [
    "#ffffff", "#999999", "#444444", "#000000", "#3a78bc", "#038387", "#3aaf9d", "#de2b26",
    "#eec646", "#ffa000",
];

/// Colors, text style, and snapping remembered between screenshots.
pub struct EditorSettings {
    config: PathBuf,
    colors: HashMap<&'static str, [u8; 4]>,
    pub text: TextStyle,
    pub cyrillic_only: bool,
    pub snap: bool,
}

impl EditorSettings {
    pub fn load(project_root: &Path) -> Self {
        let config = project_root.join("config").join("config.json");
        let saved = harrix_rslib::dev::config_load(&config, true, false).unwrap_or(Value::Null);
        let entry = saved.get(TEXT_KEY).cloned().unwrap_or(Value::Null);
        let mut colors: HashMap<_, _> = COLOR_TOOLS
            .iter()
            .map(|tool| (tool.key(), DEFAULT_COLOR))
            .collect();
        colors.insert(Tool::Highlight.key(), HIGHLIGHT_COLOR);
        if let Some(color) = color_of(entry.get("color")) {
            colors.insert(Tool::Text.key(), color);
        }
        for tool in COLOR_TOOLS {
            let raw = saved
                .get(COLORS_KEY)
                .and_then(|value| value.get(tool.key()));
            if let Some(color) = color_of(raw) {
                colors.insert(tool.key(), color);
            }
        }
        Self {
            config,
            colors,
            text: text_style(&entry),
            cyrillic_only: flag(&entry, "cyrillic_fonts_only"),
            snap: snap_flag(saved.get(SNAP_KEY)),
        }
    }

    fn store(&self, key: &str, value: Value) {
        let _ = harrix_rslib::dev::config_update_value(key, value, &self.config, true);
    }

    pub fn color(&self, tool: Tool) -> [u8; 4] {
        self.colors
            .get(tool.key())
            .copied()
            .unwrap_or(DEFAULT_COLOR)
    }

    /// Remember the last color of `tool`.
    pub fn set_color(&mut self, tool: Tool, color: [u8; 4]) {
        self.colors.insert(tool.key(), color);
        let colors: serde_json::Map<String, Value> = self
            .colors
            .iter()
            .map(|(key, color)| ((*key).to_string(), json!(to_hex(*color))))
            .collect();
        self.store(COLORS_KEY, Value::Object(colors));
        if tool == Tool::Text {
            self.save_text();
        }
    }

    pub fn save_text(&self) {
        let align = match self.text.align {
            TextAlignment::Left => "left",
            TextAlignment::Center => "center",
            TextAlignment::Right => "right",
        };
        self.store(
            TEXT_KEY,
            json!({
                "font_family": self.text.family,
                "font_size": self.text.size,
                "bold": self.text.bold,
                "italic": self.text.italic,
                "underline": self.text.underline,
                "strikeout": self.text.strikeout,
                "align": align,
                "background_fill": self.text.background,
                "color": to_hex(self.color(Tool::Text)),
                "cyrillic_fonts_only": self.cyrillic_only,
            }),
        );
    }

    pub fn set_snap(&mut self, on: bool) {
        self.snap = on;
        self.store(SNAP_KEY, json!(on));
    }

    /// Folder of the last "Save as", if it still exists.
    pub fn last_save_dir(&self) -> Option<PathBuf> {
        let saved = harrix_rslib::dev::config_load(&self.config, true, false).ok()?;
        let raw = saved.get(SAVE_DIR_KEY)?.as_str()?.trim().to_string();
        Some(PathBuf::from(raw)).filter(|path| path.is_dir())
    }

    pub fn remember_save_dir(&self, folder: &Path) {
        let text = folder.display().to_string().replace('\\', "/");
        self.store(SAVE_DIR_KEY, json!(text));
    }
}

fn color_of(value: Option<&Value>) -> Option<[u8; 4]> {
    parse_hex(value?.as_str()?)
}

fn flag(entry: &Value, key: &str) -> bool {
    entry.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn snap_flag(value: Option<&Value>) -> bool {
    match value {
        Some(Value::Bool(on)) => *on,
        Some(Value::String(text)) => {
            let text = text.trim().to_lowercase();
            !matches!(text.as_str(), "0" | "false" | "no" | "off")
        }
        _ => true,
    }
}

fn text_style(entry: &Value) -> TextStyle {
    let default = TextStyle::default();
    let family = entry
        .get("font_family")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|family| !family.is_empty());
    let size = entry
        .get("font_size")
        .and_then(Value::as_f64)
        .map_or(default.size, |size| size as f32);
    let align = match entry.get("align").and_then(Value::as_str) {
        Some("center") => TextAlignment::Center,
        Some("right") => TextAlignment::Right,
        _ => TextAlignment::Left,
    };
    TextStyle {
        family: family.map_or(default.family, ToOwned::to_owned),
        size: size.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE),
        bold: flag(entry, "bold"),
        italic: flag(entry, "italic"),
        underline: flag(entry, "underline"),
        strikeout: flag(entry, "strikeout"),
        align,
        background: flag(entry, "background_fill"),
    }
}

/// `(hex, hint)` colors from the Quick paste database.
pub fn palette_colors(project_root: &Path) -> Vec<(String, String)> {
    let path = crate::config::load_app_config(project_root)
        .and_then(|config| {
            Some(PathBuf::from(
                config.get("sqlite_snippets")?.as_str()?.trim(),
            ))
        })
        .filter(|path| path.is_file());
    let colors: Vec<(String, String)> = path
        .map(|path| SnippetsDb::open(path, project_root).list_items(ZONE_COLOR))
        .unwrap_or_default()
        .into_iter()
        .map(|item| (item.value.trim().to_string(), item.hint.trim().to_string()))
        .filter(|(value, _)| parse_hex(value).is_some())
        .collect();
    if colors.is_empty() {
        return FALLBACK_COLORS
            .map(|hex| (hex.to_string(), String::new()))
            .to_vec();
    }
    colors
}

/// Sample phrase of the font list.
pub fn font_preview_text(project_root: &Path) -> String {
    crate::config::load_app_config(project_root)
        .and_then(|config| Some(config.get(PREVIEW_TEXT_KEY)?.as_str()?.trim().to_string()))
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| DEFAULT_PREVIEW_TEXT.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_style_reads_python_payload() {
        let style = text_style(&json!({
            "font_family": "Arial", "font_size": 500.0, "bold": true,
            "align": "right", "background_fill": true,
        }));
        assert_eq!((style.family.as_str(), style.size), ("Arial", 200.));
        assert!(style.bold && style.background && !style.italic);
        assert_eq!(style.align, TextAlignment::Right);
    }

    #[test]
    fn snap_is_on_unless_disabled() {
        assert!(snap_flag(None));
        assert!(!snap_flag(Some(&json!(false))));
        assert!(!snap_flag(Some(&json!("Off"))));
    }
}
