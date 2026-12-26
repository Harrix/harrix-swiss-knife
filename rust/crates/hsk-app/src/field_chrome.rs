//! Fluent field and control chrome.
//!
//! Text fields match Python `line_edit_qss` (accent underline on focus).
//! Ordinary text inputs also get the shared Lucide red clear button from
//! Python `FluentLineEdit` / `install_line_edit_clear_button`.
//! Checked controls match Fluent `palette.accent`: the kit default primary is
//! near-black (`neutral-900`), which paints checkboxes, radios, switches, and
//! primary buttons black. Primary buttons hover to the lighter Fluent accent.

use crate::identity_menu::div;
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::theme::Theme;
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Brand accent (`SELECTION_BORDER` / Fluent light `palette.accent`).
const ACCENT: u32 = 0x3A_78_BC;
/// Brand ink (`BRAND_INK` / checked-control hover).
const ACCENT_HOVER: u32 = 0x2A_56_87;
/// Fluent dark `palette.accent` — lighter so a checked box stays visible.
const ACCENT_DARK: u32 = 0x6B_A3_D9;
/// Fluent dark `accent_text`, used as the hover/active step.
const ACCENT_DARK_HOVER: u32 = 0x8F_BB_E0;
/// Fluent light `accent_hover` (`#e63a78bc`) composited on white.
const ACCENT_BUTTON_HOVER: u32 = 0x4D_85_C3;
/// Fluent light `accent_pressed` (`#cc3a78bc`) composited on white.
const ACCENT_BUTTON_ACTIVE: u32 = 0x61_93_C9;
/// Idle bottom stroke (stronger than side borders in Fluent).
const IDLE_BOTTOM: u32 = 0x8A_8A_8A;
const IDLE_BOTTOM_DARK: u32 = 0xA0_A0_A0;
/// Python `LUCIDE_COLOR_RED` for the line-edit clear glyph.
const CLEAR_RED: u32 = 0xCC_58_4C;
/// Hover of solid danger buttons, `BUTTON_DANGER_HOVER` in Python.
const DANGER_HOVER: u32 = 0xAD_40_3B;
/// Python `_LINE_EDIT_CLEAR_ICON_SIZE`.
const CLEAR_ICON_PX: f32 = 14.;
/// Python Fluent `ICON_SIZE` for the leading search glyph.
const SEARCH_ICON_PX: f32 = 16.;
/// Python light `palette.text_secondary`.
const SEARCH_ICON: u32 = 0x5C_63_70;

/// Outline of white buttons and fields on the gray window.
///
/// The shared `INPUT_BORDER` (`#dbdbdb`) is meant for a white plate. On `#f3f3f3` it
/// nearly disappears, and a white button looks lower than a solid blue one next to it.
/// This tone has the same contrast on gray as `#dbdbdb` has on white.
const CONTROL_BORDER: u32 = 0xCF_CF_CF;

fn hexa(hex: u32, a: f32) -> Hsla {
    let mut c = rgb(hex);
    c.a = a;
    c.into()
}

/// Lighter hover fill for a primary-color button.
pub fn primary_button_hover() -> Hsla {
    hexa(ACCENT_BUTTON_HOVER, 1.0)
}

/// Fill for text fields, which sit directly on the gray window.
///
/// The kit takes the light field color from the theme background, which is clear.
pub fn field_fill(cx: &App) -> Hsla {
    let theme = Theme::global(cx);
    if theme.is_dark() {
        theme.input_background()
    } else {
        hexa(0xFF_FF_FF, 0.70)
    }
}

/// Tune the kit theme: accent underline on inputs, brand blue on checked controls.
pub fn apply_to_theme(cx: &mut App) {
    Theme::update(cx, |theme| {
        theme.focus_ring = false;
        theme.ring = hexa(ACCENT, 1.0);
        let (fill, hover) = if theme.is_dark() {
            (ACCENT_DARK, ACCENT_DARK_HOVER)
        } else {
            (ACCENT, ACCENT_HOVER)
        };
        let fill = hexa(fill, 1.0);
        let hover = hexa(hover, 1.0);
        let on_fill = hexa(0xFF_FF_FF, 1.0);
        let (button_hover, button_active) = if theme.is_dark() {
            (hexa(ACCENT_DARK_HOVER, 1.0), hexa(ACCENT_DARK_HOVER, 1.0))
        } else {
            (
                hexa(ACCENT_BUTTON_HOVER, 1.0),
                hexa(ACCENT_BUTTON_ACTIVE, 1.0),
            )
        };
        if !theme.is_dark() {
            theme.input = hexa(CONTROL_BORDER, 1.0);
        }
        theme.primary = fill;
        theme.primary_hover = hover;
        theme.primary_active = hover;
        theme.primary_foreground = on_fill;
        theme.button_primary = fill;
        theme.button_primary_hover = button_hover;
        theme.button_primary_active = button_active;
        theme.button_primary_foreground = on_fill;
        let danger_hover = hexa(DANGER_HOVER, 1.0);
        theme.button_danger = hexa(CLEAR_RED, 1.0);
        theme.button_danger_hover = danger_hover;
        theme.button_danger_active = danger_hover;
        theme.button_danger_foreground = on_fill;
    });
    // GPUI resets DWM dark mode from the OS theme when a window opens. Keep
    // Mica on the app Fluent theme, matching Python `set_window_dark_mode`.
    if let Some(globals) = cx.try_global::<crate::AppGlobals>() {
        hsk_win::window_vis::set_app_dark_mode(globals.dark());
    } else {
        hsk_win::window_vis::apply_app_window_theme();
    }
}

/// Space reserved on the right so text does not run under the clear glyph.
const CLEAR_PAD_PX: f32 = 22.;
/// Hit target around the 14px Lucide `x`.
const CLEAR_HIT_PX: f32 = 22.;

/// Leading Lucide search glyph for search and filter fields.
///
/// Matches Python `FluentSearchLineEdit`: muted `search` at the Fluent icon size.
pub fn search_prefix(cx: &App) -> Icon {
    let color = if Theme::global(cx).is_dark() {
        hexa(0xFF_FF_FF, 0.70)
    } else {
        rgb(SEARCH_ICON).into()
    };
    Icon::new(LucideIcon::Search)
        .with_size(px(SEARCH_ICON_PX))
        .text_color(color)
}

/// Attach the shared Lucide red clear button to an ordinary text field.
///
/// The glyph is visible only while the field has text. Date fields keep their
/// calendar suffix and skip this helper; number fields stay on `NumberInput`.
///
/// The button is overlaid on the field rather than passed as an [`Input`]
/// suffix: compact caption fields clip the suffix hit target, so a click on
/// the glyph would land in the text instead of clearing it.
pub fn with_clear(state: &Entity<InputState>, cx: &App, field: Input) -> impl IntoElement {
    with_clear_tip(state, cx, field, "Clear")
}

/// Same as [`with_clear`], with a Python-matching clear tooltip.
pub fn with_clear_tip(
    state: &Entity<InputState>,
    cx: &App,
    field: Input,
    clear_tip: impl Into<SharedString>,
) -> impl IntoElement {
    let show_clear = !state.read(cx).value().is_empty();
    let field = field.cleanable(false).w_full().bg(field_fill(cx));
    let field = if show_clear {
        field.pr(px(CLEAR_PAD_PX))
    } else {
        field
    };
    div()
        .relative()
        .w_full()
        .child(field)
        .when(show_clear, |el| el.child(clear_hit(state, clear_tip)))
}

fn clear_hit(state: &Entity<InputState>, clear_tip: impl Into<SharedString>) -> impl IntoElement {
    let state = state.clone();
    let clear_tip = clear_tip.into();
    div()
        .id(("hsk-line-clear", state.entity_id()))
        .absolute()
        .top_0()
        .bottom_0()
        .right(px(2.))
        .w(px(CLEAR_HIT_PX))
        .flex()
        .items_center()
        .justify_center()
        .occlude()
        .cursor_pointer()
        .tooltip(crate::tooltip::hover(clear_tip))
        .on_mouse_down(MouseButton::Left, {
            let state = state.clone();
            move |_, window, cx| {
                // Caption TitleBar starts a window move on press; Windows then
                // swallows the release, so clearing has to happen on mouse down.
                window.prevent_default();
                cx.stop_propagation();
                state.update(cx, |input, cx| {
                    input.clean(window, cx);
                    input.focus(window, cx);
                });
                window.refresh();
            }
        })
        .child(
            Icon::new(LucideIcon::X)
                .with_size(px(CLEAR_ICON_PX))
                .text_color(rgb(CLEAR_RED)),
        )
}

/// Wrap a configured [`Input`] with Fluent focus underline and the clear button.
///
/// The underline matches the input width and stops short of the rounded
/// corners, so it stays inside the field outline.
pub fn wrap(
    state: &Entity<InputState>,
    window: &Window,
    cx: &App,
    field: Input,
) -> impl IntoElement {
    wrap_sized(state, window, cx, field, false, true, None, "Clear")
}

/// Same as [`wrap`], with optional field and clear tooltips from Python.
pub fn wrap_tip(
    state: &Entity<InputState>,
    window: &Window,
    cx: &App,
    field: Input,
    field_tip: Option<&'static str>,
    clear_tip: &'static str,
) -> impl IntoElement {
    wrap_sized(state, window, cx, field, false, true, field_tip, clear_tip)
}

/// Same as [`wrap`], stretched to the parent width (caption search, full-width forms).
pub fn wrap_fill(
    state: &Entity<InputState>,
    window: &Window,
    cx: &App,
    field: Input,
) -> impl IntoElement {
    wrap_sized(state, window, cx, field, true, true, None, "Clear")
}

/// Same as [`wrap_fill`], with optional field and clear tooltips from Python.
pub fn wrap_fill_tip(
    state: &Entity<InputState>,
    window: &Window,
    cx: &App,
    field: Input,
    field_tip: Option<&'static str>,
    clear_tip: &'static str,
) -> impl IntoElement {
    wrap_sized(state, window, cx, field, true, true, field_tip, clear_tip)
}

/// Fluent underline without the clear button (dates, passwords).
pub fn wrap_plain(
    state: &Entity<InputState>,
    window: &Window,
    cx: &App,
    field: Input,
) -> impl IntoElement {
    wrap_sized(state, window, cx, field, false, false, None, "Clear")
}

/// Same as [`wrap_plain`], stretched to the parent width.
pub fn wrap_fill_plain(
    state: &Entity<InputState>,
    window: &Window,
    cx: &App,
    field: Input,
) -> impl IntoElement {
    wrap_sized(state, window, cx, field, true, false, None, "Clear")
}

fn wrap_sized(
    state: &Entity<InputState>,
    window: &Window,
    cx: &App,
    field: Input,
    fill: bool,
    clearable: bool,
    field_tip: Option<&'static str>,
    clear_tip: &'static str,
) -> impl IntoElement {
    let focused = state.read(cx).focus_handle(cx).is_focused(window);
    let dark = Theme::global(cx).is_dark();
    let accent = hexa(ACCENT, 1.0);
    let idle_bottom = if dark {
        hexa(IDLE_BOTTOM_DARK, 0.90)
    } else {
        hexa(IDLE_BOTTOM, 0.85)
    };
    let radius = Theme::global(cx).radius;
    let show_clear = clearable && !state.read(cx).value().is_empty();
    let field = field
        .cleanable(false)
        .focus_bordered(false)
        .bg(field_fill(cx));
    let field = if fill { field.w_full() } else { field };
    let field = if show_clear {
        field.pr(px(CLEAR_PAD_PX))
    } else {
        field
    };

    div()
        .id(("fluent-field", state.entity_id()))
        .relative()
        .rounded(radius)
        .when(fill, |el| el.w_full().h_full().min_w_0())
        .when(!fill, |el| el.flex_shrink_0())
        .when_some(field_tip, |el, tip| el.tooltip(crate::tooltip::hover(tip)))
        .child(field)
        .when(show_clear, |el| el.child(clear_hit(state, clear_tip)))
        .child(
            div()
                .absolute()
                .left(radius)
                .right(radius)
                .bottom_0()
                .h(if focused { px(2.) } else { px(1.) })
                .bg(if focused { accent } else { idle_bottom }),
        )
}
