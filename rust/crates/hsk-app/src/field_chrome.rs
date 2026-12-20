//! Fluent field and control chrome.
//!
//! Text fields match Python `line_edit_qss` (accent underline on focus).
//! Checked controls match Fluent `palette.accent`: the kit default primary is
//! near-black (`neutral-900`), which paints checkboxes, radios, switches, and
//! primary buttons black.

use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::theme::Theme;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Brand accent (`SELECTION_BORDER` / Fluent light `palette.accent`).
const ACCENT: u32 = 0x3A_78_BC;
/// Brand ink (`BRAND_INK` / primary hover).
const ACCENT_HOVER: u32 = 0x2A_56_87;
/// Fluent dark `palette.accent` — lighter so a checked box stays visible.
const ACCENT_DARK: u32 = 0x6B_A3_D9;
/// Fluent dark `accent_text`, used as the hover/active step.
const ACCENT_DARK_HOVER: u32 = 0x8F_BB_E0;
/// Idle bottom stroke (stronger than side borders in Fluent).
const IDLE_BOTTOM: u32 = 0x8A_8A_8A;
const IDLE_BOTTOM_DARK: u32 = 0xA0_A0_A0;

fn hexa(hex: u32, a: f32) -> Hsla {
    let mut c = rgb(hex);
    c.a = a;
    c.into()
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
        theme.primary = fill;
        theme.primary_hover = hover;
        theme.primary_active = hover;
        theme.primary_foreground = on_fill;
        theme.button_primary = fill;
        theme.button_primary_hover = hover;
        theme.button_primary_active = hover;
        theme.button_primary_foreground = on_fill;
    });
}

/// Wrap a configured [`Input`] with Fluent focus underline (all text fields).
///
/// The underline matches the input width and stops short of the rounded
/// corners, so it stays inside the field outline.
pub fn wrap(
    state: &Entity<InputState>,
    window: &Window,
    cx: &App,
    field: Input,
) -> impl IntoElement {
    wrap_sized(state, window, cx, field, false)
}

/// Same as [`wrap`], stretched to the parent width (caption search, full-width forms).
pub fn wrap_fill(
    state: &Entity<InputState>,
    window: &Window,
    cx: &App,
    field: Input,
) -> impl IntoElement {
    wrap_sized(state, window, cx, field, true)
}

fn wrap_sized(
    state: &Entity<InputState>,
    window: &Window,
    cx: &App,
    field: Input,
    fill: bool,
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
    let field = if fill { field.w_full() } else { field };

    div()
        .id(("fluent-field", state.entity_id()))
        .relative()
        .overflow_hidden()
        .rounded(radius)
        .when(fill, |el| el.w_full().h_full().min_w_0())
        .when(!fill, |el| el.flex_shrink_0())
        .child(field.focus_bordered(false))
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
