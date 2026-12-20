//! Shared Win11-style caption icon + title (Commands, Vector Icons, future apps).
//!
//! Matches Python `win11_caption`: 32×32 hit target, 16×16 icon, bold title,
//! vertically centered as a pair. The caption row is taller than the compact
//! search and tabs so those controls keep their height and sit with a few
//! pixels of space above and below.

use std::path::PathBuf;

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Caption icon hit target (Python `CAPTION_BUTTON_HEIGHT`).
pub const CAPTION_HIT_PX: f32 = 32.;
/// Caption row height. Taller than the compact field so the field keeps its
/// height and the row gains the Python top and bottom inset.
pub const CAPTION_ROW_PX: f32 = 40.;
/// Compact caption control height (Python `CONTROL_HEIGHT_COMPACT`).
pub const CAPTION_COMPACT_PX: f32 = 24.;
/// Drawn app icon size (Python `CAPTION_ICON_SIZE`).
pub const CAPTION_ICON_PX: f32 = 16.;

/// Prefer `logo.svg` next to `app.ico` so the caption stays sharp (ICO at 16px looks jaggy).
pub fn caption_icon_path(app_ico: &PathBuf) -> PathBuf {
    let logo = app_ico.with_file_name("logo.svg");
    if logo.is_file() {
        logo
    } else {
        app_ico.clone()
    }
}

/// Caption app icon: opens the system menu; centered in a 32×32 hit target.
///
/// `window_title` must match the HWND title (same string as `TitleBar` / `hide_gpui_window`).
pub fn caption_icon_button(
    icon: PathBuf,
    text_color: Hsla,
    window_title: &'static str,
) -> impl IntoElement {
    let has_icon = icon.is_file();
    div()
        .id("caption-icon")
        .flex()
        .flex_shrink_0()
        .size(px(CAPTION_HIT_PX))
        .items_center()
        .justify_center()
        .occlude()
        .cursor_default()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            // Keep TitleBar from starting a window move; open the menu after
            // GPUI finishes this event (TrackPopupMenu blocks and must not
            // re-enter the current dispatch — same pattern as gpui native menus).
            cx.stop_propagation();
            window.prevent_default();
            let title = window_title;
            window.defer(cx, move |_, _| {
                hsk_win::popup_system_menu_for_title(title);
            });
        })
        .on_mouse_down(MouseButton::Right, move |_, window, cx| {
            cx.stop_propagation();
            window.prevent_default();
            let title = window_title;
            window.defer(cx, move |_, _| {
                hsk_win::popup_system_menu_for_title(title);
            });
        })
        .when(has_icon, |el| {
            el.child(
                // SVG / high-res path; contain keeps aspect without cropping.
                img(icon)
                    .size(px(CAPTION_ICON_PX))
                    .object_fit(ObjectFit::Contain)
                    .overflow_hidden()
                    .rounded(px(2.)),
            )
        })
        .when(!has_icon, move |el| {
            el.child(
                div()
                    .size(px(CAPTION_ICON_PX))
                    .rounded(px(2.))
                    .bg(text_color.opacity(0.2)),
            )
        })
}

/// Bold window title next to the caption icon (Python caption title is bold).
pub fn caption_title(title: impl Into<SharedString>, text_color: Hsla) -> impl IntoElement {
    div()
        .id("caption-title")
        .flex_shrink_0()
        .h(px(CAPTION_ROW_PX))
        .flex()
        .items_center()
        .text_sm()
        .font_weight(FontWeight::BOLD)
        .text_color(text_color)
        .whitespace_nowrap()
        .overflow_hidden()
        .text_ellipsis()
        .child(title.into())
}

/// Section tabs on the caption row. The strip shrinks before the toolbar buttons do.
/// Clicks stay on the tabs and do not drag the window.
///
/// The 24px strip sits in the caption row with space above and below.
pub fn caption_tabs(tabs: impl IntoElement) -> impl IntoElement {
    div()
        .id("caption-tabs")
        .h(px(CAPTION_ROW_PX))
        .min_w(px(72.))
        .flex()
        .items_center()
        .flex_shrink_1()
        .overflow_hidden()
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            // TitleBar starts a window move unless the press prevents the default.
            cx.stop_propagation();
            window.prevent_default();
        })
        .child(
            div()
                .h(px(CAPTION_COMPACT_PX))
                .w_full()
                .overflow_hidden()
                .child(tabs),
        )
}
