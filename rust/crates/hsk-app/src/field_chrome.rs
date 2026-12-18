//! Fluent text-field chrome: soft perimeter + brand accent underline on focus.
//!
//! Matches Python `line_edit_qss` (`border-bottom: 2px solid accent` when focused).
//! GPUI `Input` draws a full focus ring; we disable that and paint the underline.

use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::theme::Theme;
use gpui_kit::*;

/// Brand accent (`SELECTION_BORDER` / Fluent `palette.accent`).
const ACCENT: u32 = 0x3A_78_BC;
/// Idle bottom stroke (stronger than side borders in Fluent).
const IDLE_BOTTOM: u32 = 0x8A_8A_8A;
const IDLE_BOTTOM_DARK: u32 = 0xA0_A0_A0;

fn hexa(hex: u32, a: f32) -> Hsla {
    let mut c = rgb(hex);
    c.a = a;
    c.into()
}

/// Tune kit theme so inputs do not use a full-perimeter focus ring.
pub fn apply_to_theme(cx: &mut App) {
    Theme::update(cx, |theme| {
        theme.focus_ring = false;
        theme.ring = hexa(ACCENT, 1.0);
    });
}

/// Wrap a configured [`Input`] with Fluent focus underline (all text fields).
pub fn wrap(
    state: &Entity<InputState>,
    window: &Window,
    cx: &App,
    field: Input,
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

    div()
        .id(("fluent-field", state.entity_id()))
        .relative()
        .w_full()
        .min_w_0()
        .child(field.focus_bordered(false))
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(if focused { px(2.) } else { px(1.) })
                .bg(if focused { accent } else { idle_bottom })
                .rounded_b(radius),
        )
}
