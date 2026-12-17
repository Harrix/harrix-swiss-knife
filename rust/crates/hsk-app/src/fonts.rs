//! Bundled UI fonts — same Roboto set as Python `qt_app_font`.

use std::borrow::Cow;

use gpui_kit::component::theme::Theme;
use gpui_kit::*;

/// UI sans family used by the Python Fluent chrome (`APP_FONT_FAMILY`).
pub const UI_FONT_FAMILY: &str = "Roboto";

const ROBOTO_REGULAR: &[u8] =
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-Regular.ttf");
const ROBOTO_MEDIUM: &[u8] =
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-Medium.ttf");
const ROBOTO_BOLD: &[u8] =
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-Bold.ttf");
const ROBOTO_ITALIC: &[u8] =
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-Italic.ttf");
const ROBOTO_MEDIUM_ITALIC: &[u8] =
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-MediumItalic.ttf");

/// Load Roboto into the GPUI text system and set it as the theme UI font.
pub fn install_app_fonts(cx: &mut App) {
    let _ = cx.text_system().add_fonts(vec![
        Cow::Borrowed(ROBOTO_REGULAR),
        Cow::Borrowed(ROBOTO_MEDIUM),
        Cow::Borrowed(ROBOTO_BOLD),
        Cow::Borrowed(ROBOTO_ITALIC),
        Cow::Borrowed(ROBOTO_MEDIUM_ITALIC),
    ]);
    apply_ui_font(cx);
}

/// Re-apply Roboto after `Theme::change` (mode switch reloads theme fonts).
pub fn apply_ui_font(cx: &mut App) {
    Theme::update(cx, |theme| {
        theme.font_family = UI_FONT_FAMILY.into();
    });
}
