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

/// Bundled family used for color codes and other monospace text (Python `MONO_FONT_FAMILY`).
pub const MONO_FONT_FAMILY: &str = "JetBrains Mono";

const ROBOTO_FONTS: &[&[u8]] = &[
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-Regular.ttf"),
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-Medium.ttf"),
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-Bold.ttf"),
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-Italic.ttf"),
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-MediumItalic.ttf"),
];

const JETBRAINS_MONO_FONTS: &[&[u8]] = &[
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/JetBrainsMono-Medium.ttf"),
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/JetBrainsMono-Bold.ttf"),
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/JetBrainsMono-Italic.ttf"),
    include_bytes!(
        "../../../../src/harrix_swiss_knife/assets/fonts/JetBrainsMono-MediumItalic.ttf"
    ),
];

/// Register Roboto and JetBrains Mono, then apply Roboto as the UI font.
pub fn install_app_fonts(cx: &mut App) {
    let fonts = ROBOTO_FONTS
        .iter()
        .chain(JETBRAINS_MONO_FONTS.iter())
        .map(|bytes| Cow::Borrowed(*bytes))
        .collect();
    if let Err(err) = cx.text_system().add_fonts(fonts) {
        eprintln!("failed to load UI fonts: {err:#}");
    }
    apply_ui_font(cx);
}

/// Let GDI text rendering (screenshot labels) use the bundled families too.
pub fn register_gdi_fonts() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        hsk_win::text_tile::register_memory_fonts(ROBOTO_FONTS);
        hsk_win::text_tile::register_memory_fonts(JETBRAINS_MONO_FONTS);
    });
}

/// Re-apply Roboto, the clear root background, and the brand primary color after
/// `Theme::change`.
///
/// The kit theme is shared by all windows and its root paints the background under
/// each of them. A solid color there would hide Mica in every open window as soon as
/// one dialog opens, so each window paints its own fill instead.
pub fn apply_ui_font(cx: &mut App) {
    Theme::update(cx, |theme| {
        theme.font_family = UI_FONT_FAMILY.into();
        theme.background = transparent_black();
    });
    crate::field_chrome::apply_to_theme(cx);
    apply_scrollbars(cx);
    crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
}

/// Keep Fluent scrollbars visible. Windows auto-hide maps GPUI to hover-only
/// bars, while the Python apps keep a thin thumb whenever content overflows.
fn apply_scrollbars(cx: &mut App) {
    use gpui_kit::component::scroll::ScrollbarMode;
    Theme::set_scrollbar_mode(ScrollbarMode::Always, cx);
    let dark = Theme::global(cx).is_dark();
    let (thumb, hover) = if dark {
        (rgba(0xFFFF_FF87), rgba(0xFFFF_FFC5))
    } else {
        (rgba(0x0000_0072), rgba(0x0000_009E))
    };
    Theme::update(cx, |theme| {
        theme.scrollbar_thumb = thumb.into();
        theme.scrollbar_thumb_hover = hover.into();
    });
}
