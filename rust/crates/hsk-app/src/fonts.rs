//! UI fonts for GPUI windows.
//!
//! App windows keep the platform system UI font (`.SystemUIFont` → Segoe UI on
//! Windows). The tray menu loads bundled Roboto so it matches the Python Qt menu.

use std::borrow::Cow;

use gpui_kit::component::theme::Theme;
use gpui_kit::*;

/// Virtual family GPUI maps to Segoe UI / SF Pro / system UI sans.
pub const UI_FONT_FAMILY: &str = ".SystemUIFont";

/// Bundled family used by the custom tray menu (Python `APP_FONT_FAMILY`).
pub const MENU_FONT_FAMILY: &str = "Roboto";

const ROBOTO_FONTS: &[&[u8]] = &[
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-Regular.ttf"),
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-Medium.ttf"),
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-Bold.ttf"),
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-Italic.ttf"),
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-MediumItalic.ttf"),
];

/// Register Roboto and keep app windows on the system UI font.
pub fn install_app_fonts(cx: &mut App) {
    let fonts = ROBOTO_FONTS
        .iter()
        .map(|bytes| Cow::Borrowed(*bytes))
        .collect();
    if let Err(err) = cx.text_system().add_fonts(fonts) {
        eprintln!("failed to load Roboto: {err:#}");
    }
    apply_ui_font(cx);
}

/// Re-apply the system UI font after `Theme::change`.
pub fn apply_ui_font(cx: &mut App) {
    Theme::update(cx, |theme| {
        theme.font_family = UI_FONT_FAMILY.into();
    });
}
