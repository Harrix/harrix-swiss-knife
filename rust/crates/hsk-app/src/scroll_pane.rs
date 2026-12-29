//! Bounded scroll panes with an always-visible Fluent scrollbar.

use crate::identity_menu::{div, v_flex};
use gpui_kit::component::scroll::{Scrollbar, ScrollbarMode};
use gpui_kit::*;
use std::ops::Range;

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
        .child(bar(format!("{id}-bar"), scroll))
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
        .child(bar_both(format!("{id}-bar"), scroll))
}

/// Always-visible vertical scrollbar overlay. Parent must be `relative`.
///
/// `id` must be unique among scrollbars on screen. GPUI keys scrollbar drag
/// state by element id, and every bar built here shares one source location.
pub fn bar(id: impl Into<ElementId>, scroll: &ScrollHandle) -> impl IntoElement {
    div()
        .id(id)
        .absolute()
        .inset_0()
        .child(styled(Scrollbar::vertical(scroll)))
}

/// Always-visible scrollbar overlay for both axes. Parent must be `relative`.
///
/// `id` must be unique among scrollbars on screen. See [`bar`].
pub fn bar_both(id: impl Into<ElementId>, scroll: &ScrollHandle) -> impl IntoElement {
    div()
        .id(id)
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

/// Indexes of the rows on screen for a table inside [`vertical`].
///
/// The window height stands in for the pane height, so a table header or other rows
/// above the table do not need to be known here.
pub fn row_range(
    scroll: &ScrollHandle,
    window: &Window,
    row_height: f32,
    count: usize,
) -> Range<usize> {
    visible_range(
        -f32::from(scroll.offset().y),
        f32::from(window.viewport_size().height),
        row_height,
        count,
        4,
    )
}

/// Table body that builds only the rows on screen; spacers stand in for the others.
///
/// Building every row makes each scroll step slow: the whole view is laid out again.
/// Every row takes exactly `row_height`, including the gap below it.
pub fn rows<E: IntoElement>(
    scroll: &ScrollHandle,
    window: &Window,
    row_height: f32,
    count: usize,
    mut row: impl FnMut(usize) -> E,
) -> impl IntoElement {
    let range = row_range(scroll, window, row_height, count);
    let spacer = |rows: usize| {
        div()
            .w_full()
            .h(px(rows as f32 * row_height))
            .flex_shrink_0()
    };
    let (above, below) = (range.start, count - range.end);
    v_flex()
        .w_full()
        .flex_shrink_0()
        .child(spacer(above))
        .children(range.map(|index| {
            div()
                .w_full()
                .h(px(row_height))
                .flex_shrink_0()
                .child(row(index))
        }))
        .child(spacer(below))
}

/// Indexes of equally sized items that are on screen, plus `overscan` on both sides.
///
/// `offset` is the scrolled distance (positive), and `viewport` may be larger than the
/// real pane. An offset past the end still returns the last items: the pane clamps it
/// later in the same frame.
pub fn visible_range(
    offset: f32,
    viewport: f32,
    item: f32,
    count: usize,
    overscan: usize,
) -> Range<usize> {
    let shown = (viewport.max(0.) / item).ceil() as usize + 1;
    let first = ((offset.max(0.) / item) as usize).min(count.saturating_sub(shown));
    let end = (first + shown + overscan).min(count);
    first.saturating_sub(overscan)..end
}

#[cfg(test)]
mod tests {
    use super::visible_range;

    #[test]
    fn visible_range_covers_the_viewport_with_overscan() {
        assert_eq!(visible_range(0., 100., 10., 1000, 2), 0..13);
        assert_eq!(visible_range(505., 100., 10., 1000, 2), 48..63);
    }

    #[test]
    fn visible_range_stays_inside_the_items() {
        assert_eq!(visible_range(0., 100., 10., 3, 2), 0..3);
        assert_eq!(visible_range(0., 100., 10., 0, 2), 0..0);
        assert_eq!(visible_range(99_999., 100., 10., 50, 2), 37..50);
    }
}
