//! Index steps and scroll helpers for arrow-key lists and grids.

use crate::caption_chrome::px_f32;
use gpui_kit::component::input::InputState;
use gpui_kit::*;

/// Next list index after moving `delta` rows. `None` when the list is empty.
pub fn list_step(current: Option<usize>, delta: i32, len: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let Some(index) = current.filter(|ix| *ix < len) else {
        return Some(0);
    };
    Some((index as i32 + delta).clamp(0, len as i32 - 1) as usize)
}

/// Next grid index after moving `dx` columns and `dy` rows.
pub fn grid_step(
    current: Option<usize>,
    dx: i32,
    dy: i32,
    cols: usize,
    len: usize,
) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let cols = cols.max(1) as i32;
    let Some(index) = current.filter(|ix| *ix < len) else {
        return Some(0);
    };
    Some((index as i32 + dx + dy * cols).clamp(0, len as i32 - 1) as usize)
}

/// Move inside a ragged 2D layout of rows. Used by grouped command cards.
pub fn ragged_step(
    rows: &[Vec<String>],
    current: Option<&str>,
    dx: i32,
    dy: i32,
) -> Option<String> {
    if rows.is_empty() {
        return None;
    }
    let (mut row, mut col) = current
        .and_then(|id| {
            rows.iter().enumerate().find_map(|(row, items)| {
                items
                    .iter()
                    .position(|item| item == id)
                    .map(|col| (row, col))
            })
        })
        .unwrap_or((0, 0));
    if current.is_none() {
        return rows.first().and_then(|items| items.first()).cloned();
    }
    if dy != 0 {
        row = (row as i32 + dy).clamp(0, rows.len() as i32 - 1) as usize;
        col = col.min(rows[row].len().saturating_sub(1));
    }
    if dx != 0 {
        let next_col = col as i32 + dx;
        if next_col >= 0 && (next_col as usize) < rows[row].len() {
            col = next_col as usize;
        } else if dx > 0 && row + 1 < rows.len() {
            row += 1;
            col = 0;
        } else if dx < 0 && row > 0 {
            row -= 1;
            col = rows[row].len().saturating_sub(1);
        }
    }
    rows.get(row).and_then(|items| items.get(col)).cloned()
}

/// Scroll a uniform-height row into view. Offset y is negative when scrolled down.
pub fn reveal_row(scroll: &ScrollHandle, row: usize, row_h: f32) {
    if row_h <= 0. {
        return;
    }
    let top = row as f32 * row_h;
    let bottom = top + row_h;
    let scroll_y = (-px_f32(scroll.offset().y)).max(0.);
    let view_h = px_f32(scroll.bounds().size.height);
    if top < scroll_y {
        scroll.set_offset(point(px(0.), px(-top)));
    } else if view_h > 1. && bottom > scroll_y + view_h {
        scroll.set_offset(point(px(0.), px(-(bottom - view_h).max(0.))));
    }
}

/// True when this input owns the caret.
pub fn input_focused(input: &Entity<InputState>, window: &Window, cx: &App) -> bool {
    input.read(cx).focus_handle(cx).is_focused(window)
}

/// Next tab zone, wrapping at both ends.
pub fn next_zone(current: usize, count: usize, reverse: bool) -> usize {
    if count == 0 {
        return 0;
    }
    if reverse {
        (current + count - 1) % count
    } else {
        (current + 1) % count
    }
}

#[cfg(test)]
mod tests {
    use super::{grid_step, list_step, next_zone, ragged_step};

    #[test]
    fn list_step_starts_at_first_and_clamps() {
        assert_eq!(list_step(None, 1, 3), Some(0));
        assert_eq!(list_step(Some(0), -1, 3), Some(0));
        assert_eq!(list_step(Some(2), 1, 3), Some(2));
        assert_eq!(list_step(Some(1), 1, 3), Some(2));
        assert_eq!(list_step(Some(0), 1, 0), None);
    }

    #[test]
    fn grid_step_moves_by_columns() {
        assert_eq!(grid_step(None, 1, 0, 4, 10), Some(0));
        assert_eq!(grid_step(Some(1), 1, 0, 4, 10), Some(2));
        assert_eq!(grid_step(Some(1), 0, 1, 4, 10), Some(5));
        assert_eq!(grid_step(Some(9), 0, 1, 4, 10), Some(9));
        assert_eq!(grid_step(Some(0), -1, 0, 4, 10), Some(0));
    }

    #[test]
    fn ragged_step_wraps_to_the_next_row() {
        let rows = vec![
            vec!["a".into(), "b".into()],
            vec!["c".into(), "d".into(), "e".into()],
        ];
        assert_eq!(ragged_step(&rows, Some("b"), 1, 0).as_deref(), Some("c"));
        assert_eq!(ragged_step(&rows, Some("c"), -1, 0).as_deref(), Some("b"));
        assert_eq!(ragged_step(&rows, Some("a"), 0, 1).as_deref(), Some("c"));
        assert_eq!(ragged_step(&rows, None, 0, 1).as_deref(), Some("a"));
    }

    #[test]
    fn tab_zones_wrap() {
        assert_eq!(next_zone(0, 3, false), 1);
        assert_eq!(next_zone(2, 3, false), 0);
        assert_eq!(next_zone(0, 3, true), 2);
    }
}
