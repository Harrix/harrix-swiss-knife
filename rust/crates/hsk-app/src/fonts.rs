//! UI fonts for GPUI windows.
//!
//! App windows and the tray menu use bundled Roboto, matching the Python Qt UI.

use std::borrow::Cow;

use gpui_kit::component::theme::Theme;
use gpui_kit::*;

/// Bundled family used by app windows and the tray menu (Python `APP_FONT_FAMILY`).
pub const UI_FONT_FAMILY: &str = "Roboto";

/// Bundled family used by the custom tray menu (Python `APP_FONT_FAMILY`).
pub const MENU_FONT_FAMILY: &str = UI_FONT_FAMILY;

const ROBOTO_FONTS: &[&[u8]] = &[
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-Regular.ttf"),
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-Medium.ttf"),
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-Bold.ttf"),
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-Italic.ttf"),
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-MediumItalic.ttf"),
];

/// Register Roboto and apply it as the UI font.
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

/// Re-apply Roboto and the brand primary color after `Theme::change`.
pub fn apply_ui_font(cx: &mut App) {
    Theme::update(cx, |theme| {
        theme.font_family = UI_FONT_FAMILY.into();
    });
    crate::field_chrome::apply_to_theme(cx);
}
