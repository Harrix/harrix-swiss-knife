//! Selection-frame geometry shared by the region overlay and the crop tool.
//!
//! Port of Python `selection_edit.py` and `selection_guides.py`. All values are
//! whole pixels; `right` and `bottom` are exclusive.

pub const MIN_SELECTION: i32 = 2;

/// Integer rectangle with exclusive right and bottom edges.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl IRect {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub const fn from_size(left: i32, top: i32, width: i32, height: i32) -> Self {
        Self::new(left, top, left + width, top + height)
    }

    /// Rectangle spanned by two corners, in any order.
    pub fn from_points(a: (i32, i32), b: (i32, i32)) -> Self {
        Self::new(a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1))
    }

    pub const fn width(self) -> i32 {
        self.right - self.left
    }

    pub const fn height(self) -> i32 {
        self.bottom - self.top
    }

    pub const fn is_empty(self) -> bool {
        self.right <= self.left || self.bottom <= self.top
    }

    pub const fn center(self) -> (i32, i32) {
        ((self.left + self.right) / 2, (self.top + self.bottom) / 2)
    }

    pub const fn contains(self, point: (i32, i32)) -> bool {
        point.0 >= self.left && point.0 < self.right && point.1 >= self.top && point.1 < self.bottom
    }

    pub const fn contains_rect(self, other: Self) -> bool {
        self.left <= other.left
            && self.top <= other.top
            && self.right >= other.right
            && self.bottom >= other.bottom
    }

    pub fn intersected(self, other: Self) -> Self {
        Self::new(
            self.left.max(other.left),
            self.top.max(other.top),
            self.right.min(other.right),
            self.bottom.min(other.bottom),
        )
    }

    pub const fn translated(self, dx: i32, dy: i32) -> Self {
        Self::new(
            self.left + dx,
            self.top + dy,
            self.right + dx,
            self.bottom + dy,
        )
    }

    pub const fn inflated(self, by: i32) -> Self {
        Self::new(
            self.left - by,
            self.top - by,
            self.right + by,
            self.bottom + by,
        )
    }

    /// Shift the rectangle back inside `bounds` without changing its size.
    fn clamped_into(self, bounds: Self) -> Self {
        let dx = if self.left < bounds.left {
            bounds.left - self.left
        } else {
            (bounds.right - self.right).min(0)
        };
        let dy = if self.top < bounds.top {
            bounds.top - self.top
        } else {
            (bounds.bottom - self.bottom).min(0)
        };
        self.translated(dx, dy)
    }
}

/// Resize handle of a frame, or `Move` for its inside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    Move,
    N,
    S,
    E,
    W,
    NE,
    NW,
    SE,
    SW,
}

impl Handle {
    pub const fn west(self) -> bool {
        matches!(self, Self::W | Self::NW | Self::SW)
    }

    pub const fn east(self) -> bool {
        matches!(self, Self::E | Self::NE | Self::SE)
    }

    pub const fn north(self) -> bool {
        matches!(self, Self::N | Self::NE | Self::NW)
    }

    pub const fn south(self) -> bool {
        matches!(self, Self::S | Self::SE | Self::SW)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

/// Handle under `point`. Corners win over edges; `zone` is the hot-zone reach.
pub fn hit_test_handle(rect: IRect, point: (i32, i32), zone: i32) -> Option<Handle> {
    if rect.is_empty() || !rect.inflated(zone + 1).contains(point) {
        return None;
    }
    let west = (point.0 - rect.left).abs() <= zone;
    let east = (point.0 - rect.right).abs() <= zone;
    let north = (point.1 - rect.top).abs() <= zone;
    let south = (point.1 - rect.bottom).abs() <= zone;
    Some(match (north, south, west, east) {
        (true, _, true, _) => Handle::NW,
        (true, _, _, true) => Handle::NE,
        (_, true, true, _) => Handle::SW,
        (_, true, _, true) => Handle::SE,
        (true, ..) => Handle::N,
        (_, true, ..) => Handle::S,
        (_, _, true, _) => Handle::W,
        (_, _, _, true) => Handle::E,
        _ if rect.contains(point) => Handle::Move,
        _ => return None,
    })
}

/// Centers of the eight resize handles.
pub fn handle_points(rect: IRect) -> [(i32, i32); 8] {
    let (cx, cy) = rect.center();
    [
        (rect.left, rect.top),
        (cx, rect.top),
        (rect.right, rect.top),
        (rect.left, cy),
        (rect.right, cy),
        (rect.left, rect.bottom),
        (cx, rect.bottom),
        (rect.right, rect.bottom),
    ]
}

/// Move or resize `start` by a drag of `delta`.
pub fn transform_rect(start: IRect, handle: Handle, delta: (i32, i32), bounds: IRect) -> IRect {
    if handle == Handle::Move {
        return start.translated(delta.0, delta.1).clamped_into(bounds);
    }
    let mut rect = start;
    if handle.west() {
        rect.left += delta.0;
    }
    if handle.east() {
        rect.right += delta.0;
    }
    if handle.north() {
        rect.top += delta.1;
    }
    if handle.south() {
        rect.bottom += delta.1;
    }
    normalized(rect, handle).intersected(bounds)
}

fn normalized(rect: IRect, handle: Handle) -> IRect {
    let mut rect = IRect::from_points((rect.left, rect.top), (rect.right, rect.bottom));
    if rect.width() < MIN_SELECTION {
        if handle.west() {
            rect.left = rect.right - MIN_SELECTION;
        } else {
            rect.right = rect.left + MIN_SELECTION;
        }
    }
    if rect.height() < MIN_SELECTION {
        if handle.north() {
            rect.top = rect.bottom - MIN_SELECTION;
        } else {
            rect.bottom = rect.top + MIN_SELECTION;
        }
    }
    rect
}

/// Move (or resize from the bottom-right) with the arrow keys.
pub fn nudge_rect(
    rect: IRect,
    direction: Direction,
    step: i32,
    resize: bool,
    bounds: IRect,
) -> IRect {
    let (dx, dy) = match direction {
        Direction::Left => (-step, 0),
        Direction::Right => (step, 0),
        Direction::Up => (0, -step),
        Direction::Down => (0, step),
    };
    if !resize {
        return rect.translated(dx, dy).clamped_into(bounds);
    }
    IRect::from_size(
        rect.left,
        rect.top,
        (rect.width() + dx).max(MIN_SELECTION),
        (rect.height() + dy).max(MIN_SELECTION),
    )
    .intersected(bounds)
}

/// Set the width and/or height, shifting the frame if it would leave `bounds`.
pub fn resize_to(rect: IRect, width: Option<i32>, height: Option<i32>, bounds: IRect) -> IRect {
    let width = width
        .unwrap_or(rect.width())
        .clamp(MIN_SELECTION, bounds.width().max(MIN_SELECTION));
    let height = height
        .unwrap_or(rect.height())
        .clamp(MIN_SELECTION, bounds.height().max(MIN_SELECTION));
    IRect::from_size(rect.left, rect.top, width, height).clamped_into(bounds)
}

/// Unique edges of `rects` and `bounds` that attract a dragged frame.
pub fn edge_guides(rects: &[IRect], bounds: IRect) -> (Vec<i32>, Vec<i32>) {
    let mut xs = vec![bounds.left, bounds.right];
    let mut ys = vec![bounds.top, bounds.bottom];
    for rect in rects.iter().filter(|rect| !rect.is_empty()) {
        xs.extend([rect.left, rect.right]);
        ys.extend([rect.top, rect.bottom]);
    }
    for edges in [&mut xs, &mut ys] {
        edges.sort_unstable();
        edges.dedup();
    }
    (xs, ys)
}

/// Pull the edges that `handle` moves onto nearby guides.
pub fn snap_to_edges(
    rect: IRect,
    handle: Handle,
    xs: &[i32],
    ys: &[i32],
    threshold: i32,
    bounds: IRect,
) -> IRect {
    if handle == Handle::Move {
        return rect
            .translated(
                best_delta(&[rect.left, rect.right], xs, threshold),
                best_delta(&[rect.top, rect.bottom], ys, threshold),
            )
            .clamped_into(bounds);
    }
    let mut snapped = rect;
    if handle.west() {
        snapped.left += best_delta(&[rect.left], xs, threshold);
    }
    if handle.east() {
        snapped.right += best_delta(&[rect.right], xs, threshold);
    }
    if handle.north() {
        snapped.top += best_delta(&[rect.top], ys, threshold);
    }
    if handle.south() {
        snapped.bottom += best_delta(&[rect.bottom], ys, threshold);
    }
    normalized(snapped, handle).intersected(bounds)
}

fn best_delta(values: &[i32], targets: &[i32], threshold: i32) -> i32 {
    values
        .iter()
        .flat_map(|value| targets.iter().map(move |target| target - value))
        .min_by_key(|delta| delta.abs())
        .filter(|delta| delta.abs() <= threshold)
        .unwrap_or(0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelKind {
    Width,
    Height,
    Diagonal,
    Angle,
}

/// Measurement text placed around a selection.
#[derive(Clone, Debug)]
pub struct GuideLabel {
    pub kind: LabelKind,
    pub text: String,
    pub rect: IRect,
}

/// Angle in degrees between the bottom edge and the falling diagonal.
pub fn diagonal_angle(width: i32, height: i32) -> f64 {
    if width <= 0 {
        90.
    } else {
        f64::from(height.max(0))
            .atan2(f64::from(width))
            .to_degrees()
    }
}

/// Offsets of the third, half, and two-third lines.
pub const fn guide_offsets(length: i32) -> [i32; 3] {
    [length / 3, length / 2, 2 * length / 3]
}

/// Width, height, diagonal, and angle labels. `measure` returns the text width.
pub fn guide_labels(
    rect: IRect,
    bounds: IRect,
    text_height: i32,
    gap: i32,
    measure: impl Fn(&str) -> i32,
) -> [GuideLabel; 4] {
    let (width, height) = (rect.width(), rect.height());
    let (cx, cy) = rect.center();
    let outside_or = |outer: IRect, inner: IRect| {
        if bounds.contains_rect(outer) {
            outer
        } else {
            clamp_inside(inner, rect, gap)
        }
    };

    let text = width.to_string();
    let w = measure(&text);
    let width_label = GuideLabel {
        kind: LabelKind::Width,
        rect: outside_or(
            IRect::from_size(cx - w / 2, rect.top - gap - text_height, w, text_height),
            IRect::from_size(cx - w / 2, rect.top + gap, w, text_height),
        ),
        text,
    };

    let text = height.to_string();
    let w = measure(&text);
    let y = cy - text_height / 2;
    let height_label = GuideLabel {
        kind: LabelKind::Height,
        rect: outside_or(
            IRect::from_size(rect.left - gap - w, y, w, text_height),
            IRect::from_size(rect.left + gap, y, w, text_height),
        ),
        text,
    };

    let length = f64::from(width).hypot(f64::from(height));
    let text = (length.round() as i64).to_string();
    let w = measure(&text);
    let offset = f64::from(3 * gap + text_height / 2);
    let normal = (f64::from(height) / length, -f64::from(width) / length);
    let diagonal_label = GuideLabel {
        kind: LabelKind::Diagonal,
        rect: clamp_inside(
            IRect::from_size(
                cx + (normal.0 * offset).round() as i32 - w / 2,
                cy + (normal.1 * offset).round() as i32 - text_height / 2,
                w,
                text_height,
            ),
            rect,
            gap,
        ),
        text,
    };

    let text = format!("{:.4} °", diagonal_angle(width, height));
    let w = measure(&text);
    let angle_label = GuideLabel {
        kind: LabelKind::Angle,
        rect: outside_or(
            IRect::from_size(rect.right - w, rect.bottom + gap, w, text_height),
            IRect::from_size(
                rect.right - gap - w,
                rect.bottom - gap - text_height,
                w,
                text_height,
            ),
        ),
        text,
    };
    [width_label, height_label, diagonal_label, angle_label]
}

fn clamp_inside(label: IRect, rect: IRect, gap: i32) -> IRect {
    let (w, h) = (label.width(), label.height());
    let min_x = rect.left + gap;
    let min_y = rect.top + gap;
    IRect::from_size(
        label.left.clamp(min_x, min_x.max(rect.right - gap - w)),
        label.top.clamp(min_y, min_y.max(rect.bottom - gap - h)),
        w,
        h,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOUNDS: IRect = IRect::new(0, 0, 1000, 800);

    #[test]
    fn corners_win_over_edges_and_inside_moves() {
        let rect = IRect::new(100, 100, 300, 200);
        assert_eq!(hit_test_handle(rect, (102, 98), 8), Some(Handle::NW));
        assert_eq!(hit_test_handle(rect, (200, 104), 8), Some(Handle::N));
        assert_eq!(hit_test_handle(rect, (308, 150), 8), Some(Handle::E));
        assert_eq!(hit_test_handle(rect, (200, 150), 8), Some(Handle::Move));
        assert_eq!(hit_test_handle(rect, (320, 150), 8), None);
    }

    #[test]
    fn move_stays_inside_bounds() {
        let rect = IRect::new(100, 100, 300, 200);
        let moved = transform_rect(rect, Handle::Move, (-500, 900), BOUNDS);
        assert_eq!(moved, IRect::new(0, 700, 200, 800));
    }

    #[test]
    fn resize_can_cross_the_opposite_edge() {
        let rect = IRect::new(100, 100, 300, 200);
        let crossed = transform_rect(rect, Handle::W, (250, 0), BOUNDS);
        assert_eq!(crossed, IRect::new(300, 100, 350, 200));
    }

    #[test]
    fn moved_edges_snap_within_threshold() {
        let (xs, ys) = edge_guides(&[IRect::new(400, 50, 600, 90)], BOUNDS);
        let rect = IRect::new(100, 100, 394, 200);
        let snapped = snap_to_edges(rect, Handle::E, &xs, &ys, 8, BOUNDS);
        assert_eq!(snapped.right, 400);
        let moved = snap_to_edges(rect, Handle::Move, &xs, &ys, 8, BOUNDS);
        assert_eq!(moved, IRect::new(106, 100, 400, 200));
        let far = snap_to_edges(rect, Handle::E, &xs, &ys, 5, BOUNDS);
        assert_eq!(far.right, 394);
    }

    #[test]
    fn arrows_move_and_resize() {
        let rect = IRect::new(10, 10, 20, 20);
        let moved = nudge_rect(rect, Direction::Left, 10, false, BOUNDS);
        assert_eq!(moved, IRect::new(0, 10, 10, 20));
        let small = nudge_rect(rect, Direction::Up, 10, true, BOUNDS);
        assert_eq!(small.height(), MIN_SELECTION);
    }

    #[test]
    fn typed_size_shifts_the_frame_to_fit() {
        let rect = IRect::new(900, 100, 950, 200);
        let resized = resize_to(rect, Some(300), None, BOUNDS);
        assert_eq!(resized, IRect::new(700, 100, 1000, 200));
        assert_eq!(resize_to(rect, Some(9000), None, BOUNDS).width(), 1000);
    }

    #[test]
    fn labels_go_inside_when_there_is_no_room() {
        let measure = |text: &str| text.len() as i32 * 8;
        let free = guide_labels(IRect::new(200, 200, 500, 400), BOUNDS, 20, 6, measure);
        assert_eq!(free[0].rect.bottom, 194);
        assert_eq!(free[1].rect.right, 194);
        let full = guide_labels(BOUNDS, BOUNDS, 20, 6, measure);
        assert!(full.iter().all(|label| BOUNDS.contains_rect(label.rect)));
        assert_eq!(full[0].text, "1000");
    }
}
