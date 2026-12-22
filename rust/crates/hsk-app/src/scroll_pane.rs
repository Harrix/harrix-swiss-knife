//! Bounded vertical scroll pane with an always-visible scrollbar.

use crate::identity_menu::div;
use gpui_kit::component::scroll::{Scrollbar, ScrollbarMode};
use gpui_kit::*;

/// Scroll `body` inside a flex child that keeps a fixed viewport.
///
/// Flex items default to their content height, so a bare `overflow_y_scroll`
/// list grows past the window and cannot be scrolled. The outer pane takes the
/// remaining height, and the inner view is the actual scrollport.
pub fn vertical(
    id: &'static str,
    scroll: &ScrollHandle,
    body: impl IntoElement,
) -> impl IntoElement {
    div()
        .relative()
        .flex_1()
        .h_full()
        .w_full()
        .min_h_0()
        .min_w_0()
        .overflow_hidden()
        .child(
            div()
                .id(id)
                .size_full()
                .pr(px(12.))
                .overflow_y_scroll()
                .track_scroll(scroll)
                .child(body),
        )
        .child(
            div()
                .absolute()
                .inset_0()
                .child(Scrollbar::vertical(scroll).mode(ScrollbarMode::Always)),
        )
}

/// Same viewport lock as [`vertical`], with horizontal scrolling as well.
pub fn both(id: &'static str, scroll: &ScrollHandle, body: impl IntoElement) -> impl IntoElement {
    div()
        .relative()
        .flex_1()
        .h_full()
        .w_full()
        .min_h_0()
        .min_w_0()
        .overflow_hidden()
        .child(
            div()
                .id(id)
                .size_full()
                .pr(px(12.))
                .overflow_scroll()
                .track_scroll(scroll)
                .child(body),
        )
        .child(
            div()
                .absolute()
                .inset_0()
                .child(Scrollbar::new(scroll).mode(ScrollbarMode::Always)),
        )
}

/// Always-visible vertical scrollbar overlay. Parent must be `relative`.
pub fn bar(scroll: &ScrollHandle) -> impl IntoElement {
    div()
        .absolute()
        .inset_0()
        .child(Scrollbar::vertical(scroll).mode(ScrollbarMode::Always))
}

/// Always-visible scrollbar overlay for both axes. Parent must be `relative`.
pub fn bar_both(scroll: &ScrollHandle) -> impl IntoElement {
    div()
        .absolute()
        .inset_0()
        .child(Scrollbar::new(scroll).mode(ScrollbarMode::Always))
}
