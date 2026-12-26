//! Virtualized scrolling lists for tracker tables.

use crate::identity_menu::div;
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::*;

const OVERDRAW_PX: f32 = 480.;
const ROW_HINT_PX: f32 = 30.;
const LOAD_MORE_SLACK: usize = 12;
const LOAD_MORE_SLACK_PX: f32 = 48.;

/// Empty top-aligned list. Row heights are hinted until measured.
pub fn new_state() -> ListState {
    ListState::new(0, ListAlignment::Top, px(OVERDRAW_PX)).with_uniform_item_height(px(ROW_HINT_PX))
}

/// Rebuild the list from the top, keeping the scrollbar sized from the row hint.
pub fn reset(state: &ListState, count: usize) {
    state.reset_with_uniform_height(count, px(ROW_HINT_PX));
}

/// Keep the scroll position and add rows that were appended at the end.
pub fn append(state: &ListState, old_count: usize, new_count: usize) {
    if new_count > old_count {
        state.splice(old_count..old_count, new_count - old_count);
    } else if new_count != old_count {
        reset(state, new_count);
    }
}

/// Reset only when the visible item count changed.
pub fn sync_len(state: &ListState, count: usize) {
    if state.item_count() != count {
        reset(state, count);
    }
}

/// True when a user scroll brought the viewport near the last loaded row.
pub fn near_end(visible_end: usize, count: usize, scrolled: bool) -> bool {
    scrolled && count > 0 && visible_end.saturating_add(LOAD_MORE_SLACK) >= count
}

/// True when a virtualized list is scrolled near the last loaded row.
///
/// Wheel scrolls and scrollbar drags both update the list offset. Scrollbar
/// drags do not run `set_scroll_handler`, so callers also check this after layout.
pub fn near_bottom(state: &ListState) -> bool {
    if state.item_count() == 0 {
        return false;
    }
    if matches!(state.is_scrolled_to_end(), Some(true)) {
        return true;
    }
    let max = px_f32(state.max_offset_for_scrollbar().y);
    if max <= 1.0 {
        return false;
    }
    let scrolled = -px_f32(state.scroll_px_offset_for_scrollbar().y);
    scrolled > 1.0 && scrolled + LOAD_MORE_SLACK_PX >= max
}

/// True when a regular overflow pane is scrolled near the bottom.
pub fn pane_near_bottom(scroll: &ScrollHandle) -> bool {
    let max = px_f32(scroll.max_offset().y);
    if max <= 1.0 {
        return false;
    }
    let scrolled = -px_f32(scroll.offset().y);
    scrolled > 1.0 && scrolled + LOAD_MORE_SLACK_PX >= max
}

fn px_f32(value: Pixels) -> f32 {
    f32::from(value)
}

/// Give rows a height again after the list was laid out with a new width.
///
/// GPUI forgets all heights then, also the hints, so the scrollbar would count only
/// the rows that were on screen: a long list would have a thumb of a short one.
fn keep_height_hint(state: ListState) -> impl IntoElement {
    canvas(
        move |_, window, cx| {
            let width = state.viewport_bounds().size.width;
            let seen = window.use_keyed_state("list-width", cx, |_, _| px(-1.));
            if *seen.read(cx) != width {
                seen.update(cx, |seen, _| *seen = width);
                let first = state.logical_scroll_top().item_ix;
                let height = state
                    .bounds_for_item(first)
                    .map_or(px(ROW_HINT_PX), |bounds| bounds.size.height);
                let _ = state.clone().with_uniform_item_height(height);
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_0()
}

/// List body plus the same overlay scrollbar used by the other windows.
pub fn frame(id: &'static str, state: &ListState, body: impl IntoElement) -> impl IntoElement {
    div()
        .id(id)
        .relative()
        .flex_1()
        .h_full()
        .min_h_0()
        .w_full()
        .overflow_hidden()
        .child(body)
        .child(keep_height_hint(state.clone()))
        .child(
            div()
                .absolute()
                .inset_0()
                .child(crate::scroll_pane::styled(Scrollbar::vertical(state))),
        )
}
