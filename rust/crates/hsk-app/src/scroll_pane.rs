//! Bounded scroll panes with an always-visible Fluent scrollbar.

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
                .flex()
                .flex_col()
                .pr(px(12.))
                .overflow_y_scroll()
                .track_scroll(scroll)
                .child(body),
        )
        .child(bar(scroll))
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
                .flex()
                .items_start()
                .pr(px(12.))
                .pb(px(12.))
                .overflow_scroll()
                .track_scroll(scroll)
                .child(body),
        )
        .child(bar_both(scroll))
}

/// Always-visible vertical scrollbar overlay. Parent must be `relative`.
pub fn bar(scroll: &ScrollHandle) -> impl IntoElement {
    div()
        .absolute()
        .inset_0()
        .child(styled(Scrollbar::vertical(scroll)))
}

/// Always-visible scrollbar overlay for both axes. Parent must be `relative`.
pub fn bar_both(scroll: &ScrollHandle) -> impl IntoElement {
    div()
        .absolute()
        .inset_0()
        .child(styled(Scrollbar::new(scroll)))
}

/// Always-visible vertical scrollbar for a list or custom scroll handle.
pub fn styled(scrollbar: Scrollbar) -> Scrollbar {
    scrollbar
        .mode(ScrollbarMode::Always)
        .viewport_from_layout()
        .styles(|styles| {
            styles
                .thumb(|thumb| thumb.radius(px(3.)).width(px(6.)))
                .thumb_hover(|thumb| thumb.radius(px(4.)).width(px(8.)))
                .thumb_active(|thumb| thumb.radius(px(4.)).width(px(8.)))
        })
}
