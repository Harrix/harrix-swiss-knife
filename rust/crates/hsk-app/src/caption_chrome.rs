//! Shared Win11-style caption icon + title (Commands, Vector Icons, future apps).
//!
//! Matches Python `win11_caption`: 32×32 hit target, 16×16 icon, bold title,
//! vertically centered as a pair. The caption row is taller than the compact
//! search so that field keeps its height and sits with a few pixels of space
//! above and below. Caption tabs fill the row: labels share the title baseline,
//! and the selected tab draws a primary underline under the label.

use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::TitleBar;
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
/// Selected caption-tab underline (Python `TAB_INDICATOR_HEIGHT`).
pub const TAB_INDICATOR_PX: f32 = 3.;
/// Space between caption tabs (Python `_CAPTION_TAB_GAP`).
const CAPTION_TAB_GAP_PX: f32 = 8.;
/// Left inset of the first caption tab (Python `_CAPTION_TAB_HPAD`).
const CAPTION_TAB_HPAD_PX: f32 = 12.;
/// Caption-tab accent (Python `_TAB_ACTIVE_COLOR`).
const TAB_ACCENT: u32 = 0x3A_78_BC;
/// Dark caption-tab accent, matching Finance dark `accent`.
const TAB_ACCENT_DARK: u32 = 0x8F_BB_E0;

fn hexa(hex: u32, a: f32) -> Hsla {
    let mut color = rgb(hex);
    color.a = a;
    color.into()
}

/// Primary underline color for the selected caption tab.
pub fn tab_accent(dark: bool) -> Hsla {
    hexa(if dark { TAB_ACCENT_DARK } else { TAB_ACCENT }, 1.0)
}

/// Caption `TitleBar` with the app icon flush to the start edge.
///
/// GPUI `TitleBar` adds 12px start padding on Windows. Python caption layout
/// uses margin 0, so the 32×32 icon button sits on the window edge.
pub fn caption_title_bar() -> TitleBar {
    TitleBar::new().pl(px(0.))
}

/// Prefer `logo.svg` next to `app.ico` so the caption stays sharp (ICO at 16px looks jaggy).
pub fn caption_icon_path(app_ico: &PathBuf) -> PathBuf {
    let logo = app_ico.with_file_name("logo.svg");
    if logo.is_file() {
        logo
    } else {
        app_ico.clone()
    }
}

/// Caption tooltip matching Python `_caption_icon_tooltip`.
pub fn caption_window_tooltip(window_title: &str) -> String {
    let title = window_title.trim();
    if title.is_empty() || title == "Harrix Swiss Knife" {
        return "Harrix Swiss Knife".into();
    }
    let suffix = "- Harrix Swiss Knife";
    if title.ends_with(suffix) {
        title.to_string()
    } else {
        format!("{title} - Harrix Swiss Knife")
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
    let tip = caption_window_tooltip(window_title);
    div()
        .id("caption-icon")
        .flex()
        .flex_shrink_0()
        .size(px(CAPTION_HIT_PX))
        .items_center()
        .justify_center()
        .occlude()
        .cursor_default()
        .tooltip(crate::tooltip::hover(tip))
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
    let title = title.into();
    let tip = caption_window_tooltip(title.as_ref());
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
        .tooltip(crate::tooltip::hover(tip))
        .child(title)
}

/// Section tabs on the caption row. The strip shrinks before the toolbar buttons do.
/// Clicks stay on the tabs and do not drag the window.
///
/// Labels sit on the same vertical center as the caption title. The selected
/// tab draws a 3px primary underline under the label; idle tabs have no
/// baseline. `on_click` receives the tab index.
pub fn caption_tabs<L, C>(
    id: impl Into<ElementId>,
    labels: L,
    selected: usize,
    idle: Hsla,
    active: Hsla,
    accent: Hsla,
    on_click: C,
) -> impl IntoElement
where
    L: IntoIterator,
    L::Item: Into<SharedString>,
    C: Fn(&usize, &mut Window, &mut App) + 'static,
{
    let id = id.into();
    let on_click = Rc::new(on_click);
    let mut row = div()
        .id(id.clone())
        .h(px(CAPTION_ROW_PX))
        .min_w(px(72.))
        .flex()
        .flex_row()
        .items_stretch()
        .flex_shrink_1()
        .overflow_hidden()
        .occlude()
        .pl(px(CAPTION_TAB_HPAD_PX))
        .gap(px(CAPTION_TAB_GAP_PX))
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            // TitleBar starts a window move unless the press prevents the default.
            cx.stop_propagation();
            window.prevent_default();
        });
    for (ix, label) in labels.into_iter().enumerate() {
        let is_selected = ix == selected;
        let on_click = on_click.clone();
        row = row.child(
            div()
                .id(("caption-tab", ix))
                .h_full()
                .px(px(4.))
                .relative()
                .flex()
                .items_center()
                .flex_shrink_0()
                .cursor_pointer()
                .text_sm()
                .whitespace_nowrap()
                .text_color(if is_selected { active } else { idle })
                .when(is_selected, |el| el.font_weight(FontWeight::SEMIBOLD))
                .when(!is_selected, |el| {
                    el.hover(|style| style.text_color(active))
                })
                .child(label.into())
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(px(TAB_INDICATOR_PX))
                        .bg(if is_selected {
                            accent
                        } else {
                            transparent_black()
                        }),
                )
                .on_click(move |_, window, cx| on_click(&ix, window, cx)),
        );
    }
    row
}

/// Apply kit theme widgets and keep Mica by leaving the root background clear.
pub fn apply_kit_theme(dark: bool, cx: &mut App) {
    Theme::change(
        if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        None,
        cx,
    );
    Theme::update(cx, |theme| theme.background = transparent_black());
    crate::field_chrome::apply_to_theme(cx);
    crate::fonts::apply_ui_font(cx);
}

/// Copy the persisted process theme onto a cached window flag.
pub fn sync_cached_theme(dark: &mut bool, cx: &mut App) {
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return;
    };
    let next = globals.dark();
    if *dark != next {
        *dark = next;
        apply_kit_theme(next, cx);
    }
}

/// Flip light/dark, persist `ui_theme`, and redraw every open window.
pub fn toggle_cached_theme(dark: &mut bool, cx: &mut App) {
    *dark = !*dark;
    if let Some(globals) = cx.try_global::<crate::AppGlobals>() {
        let theme = if *dark { "dark" } else { "light" };
        let prefs = crate::native_prefs::set_theme(&globals.project_root(), theme);
        *dark = prefs.dark();
        *globals.prefs.lock() = prefs;
    }
    apply_kit_theme(*dark, cx);
    cx.refresh_windows();
}

/// Caption sun/moon button. Light theme shows a moon (switch to dark), matching Python.
pub fn caption_theme_toggle(
    id: &'static str,
    button_id: &'static str,
    dark: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .flex_shrink_0()
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            Button::new(button_id)
                .ghost()
                .icon(if dark { LucideIcon::Sun } else { LucideIcon::Moon })
                .tooltip(if dark {
                    "Switch to light theme"
                } else {
                    "Switch to dark theme"
                })
                .cursor_pointer()
                .on_click(on_click),
        )
}
