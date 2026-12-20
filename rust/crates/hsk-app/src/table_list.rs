//! Virtualized scrolling lists for tracker tables.

use gpui_kit::component::scroll::{Scrollbar, ScrollbarMode};
use gpui_kit::*;

const OVERDRAW_PX: f32 = 480.;
const ROW_HINT_PX: f32 = 30.;
const LOAD_MORE_SLACK: usize = 12;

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
        .child(
            div()
                .absolute()
                .inset_0()
                .child(Scrollbar::vertical(state).mode(ScrollbarMode::Always)),
        )
}
