//! UI font for GPUI windows.
//!
//! Uses the platform system UI font (`.SystemUIFont` → Segoe UI on Windows),
//! same default as gpui-kit / rustyfiles. Python Qt still uses bundled Roboto
//! with `PreferNoHinting`; forcing Roboto in GPUI looked harsher than the
//! system face on Windows captions.

use gpui_kit::component::theme::Theme;
use gpui_kit::*;

/// Virtual family GPUI maps to Segoe UI / SF Pro / system UI sans.
pub const UI_FONT_FAMILY: &str = ".SystemUIFont";

/// Keep the theme on the system UI font (call after theme mode switches).
pub fn install_app_fonts(cx: &mut App) {
    apply_ui_font(cx);
}

/// Re-apply the system UI font after `Theme::change`.
pub fn apply_ui_font(cx: &mut App) {
    Theme::update(cx, |theme| {
        theme.font_family = UI_FONT_FAMILY.into();
    });
}
