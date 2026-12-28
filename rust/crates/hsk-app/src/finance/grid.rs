//! Table parts with shared column widths, so headers stay above their cells.

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::{hexa, Palette};
use crate::identity_menu::{div, h_flex, IdentityDiv};

/// Space between columns, `gap_2` of `line`.
const GAP: f32 = 8.;

#[derive(Clone, Copy)]
pub struct Col {
    title: &'static str,
    /// Fixed width; without it the column takes the free space.
    width: Option<f32>,
    /// Part of the free space.
    weight: f32,
    /// The least width of a growing column.
    min: f32,
    right: bool,
}

pub const fn fixed(title: &'static str, width: f32) -> Col {
    Col {
        title,
        width: Some(width),
        weight: 0.,
        min: 0.,
        right: false,
    }
}

pub const fn grow(title: &'static str) -> Col {
    share(title, 1.)
}

/// Growing column that takes `weight` parts of the free space.
pub const fn share(title: &'static str, weight: f32) -> Col {
    Col {
        title,
        width: None,
        weight,
        min: 0.,
        right: false,
    }
}

/// Growing column that does not get narrower than `min`.
pub const fn share_from(title: &'static str, weight: f32, min: f32) -> Col {
    Col {
        title,
        width: None,
        weight,
        min,
        right: false,
    }
}

/// Fixed column with its text at the right edge, for amounts.
pub const fn amount(title: &'static str, width: f32) -> Col {
    Col {
        title,
        width: Some(width),
        weight: 0.,
        min: 0.,
        right: true,
    }
}

impl Col {
    pub fn title(&self) -> &'static str {
        self.title
    }
}

/// Width that keeps every column at its fixed size or its least growing width.
pub fn content_width(cols: &[Col]) -> f32 {
    let gaps = cols.len().saturating_sub(1) as f32 * GAP;
    let widths: f32 = cols.iter().map(|col| col.width.unwrap_or(col.min)).sum();
    widths + gaps + 16. + 20.
}

/// Empty cell with the width of its column.
pub fn cell(col: &Col) -> IdentityDiv {
    match col.width {
        Some(width) => div().w(px(width)).flex_shrink_0(),
        None => {
            let mut cell = div().flex_1().min_w(px(col.min));
            cell.style().flex_grow = Some(col.weight);
            cell
        }
    }
    .when(col.right, |el| el.text_right())
}

/// Empty cell in place of several columns, as wide as all of them.
pub fn span(cols: &[Col]) -> IdentityDiv {
    let gaps = cols.len().saturating_sub(1) as f32 * GAP;
    let fixed: f32 = cols.iter().filter_map(|col| col.width).sum();
    let mut cell = div().flex_shrink_0().min_w_0().flex_basis(px(fixed + gaps));
    cell.style().flex_grow = Some(cols.iter().map(|col| col.weight).sum());
    cell
}

/// One-line text; what does not fit ends with an ellipsis.
pub fn text(col: &Col, value: impl Into<SharedString>, color: Hsla) -> IdentityDiv {
    cell(col)
        .text_sm()
        .text_color(color)
        .truncate()
        .child(value.into())
}

pub fn line() -> IdentityDiv {
    h_flex()
        .w_full()
        .px_2()
        .py_1()
        .gap_2()
        .items_center()
        .rounded_md()
}

/// Row of a list; the selected one has the soft fill and a border.
pub fn row(selected: bool, p: &Palette) -> IdentityDiv {
    let hover = p.hover;
    line()
        // The border takes the place of a part of the padding.
        .py(px(3.))
        .px(px(7.))
        .cursor_pointer()
        .border_1()
        .border_color(if selected {
            p.accent
        } else {
            transparent_black()
        })
        .when(selected, |el| el.bg(p.selection))
        .when(!selected, |el| el.hover(|style| style.bg(hover)))
}

/// Titles above rows in `scroll_pane::vertical`, which leaves room for its scrollbar.
pub fn header(cols: &[Col], p: &Palette) -> IdentityDiv {
    line()
        .pr(px(20.))
        .flex_shrink_0()
        .rounded_none()
        .border_b_1()
        .border_color(p.border)
        .children(cols.iter().map(|col| {
            text(col, col.title, p.text_secondary)
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
        }))
}

/// Background of every other day in a table grouped by date.
pub fn band(odd: bool, dark: bool) -> Hsla {
    match (odd, dark) {
        (false, _) => transparent_black(),
        (true, false) => hexa(0x3A_78_BC, 0.05),
        (true, true) => hexa(0xFF_FF_FF, 0.035),
    }
}
