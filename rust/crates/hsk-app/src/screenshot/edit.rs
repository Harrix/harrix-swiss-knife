//! Hit-testing, resize handles, and magnetic snapping of annotations.
//!
//! Port of Python `annotation_edit.py` and `annotation_snap.py`.

use super::annotate::{constrain_end, step_square, Annotation, FRect, Pt, Tool};
use super::geometry::Handle;

pub const SNAP_THRESHOLD: f32 = 8.;
const HIT_PADDING: f32 = 6.;
const MIN_BOX: f32 = 2.;

/// Part of a mark that the pointer grabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grip {
    Start,
    End,
    Frame(Handle),
}

pub const MOVE: Grip = Grip::Frame(Handle::Move);

/// Vertical and horizontal guides that attract points.
#[derive(Clone, Debug, Default)]
pub struct Guides {
    pub xs: Vec<f32>,
    pub ys: Vec<f32>,
}

/// Snapped points with the guides that caught them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapped {
    pub points: Vec<Pt>,
    pub x: Option<f32>,
    pub y: Option<f32>,
}

/// Handles of a mark in image pixels.
pub fn handle_points(item: &Annotation) -> Vec<(Grip, Pt)> {
    if item.tool.is_line() {
        return vec![(Grip::Start, item.start()), (Grip::End, item.end())];
    }
    let rect = item.bounds();
    let (cx, cy) = rect.center();
    [
        (Handle::NW, (rect.left, rect.top)),
        (Handle::N, (cx, rect.top)),
        (Handle::NE, (rect.right, rect.top)),
        (Handle::E, (rect.right, cy)),
        (Handle::SE, (rect.right, rect.bottom)),
        (Handle::S, (cx, rect.bottom)),
        (Handle::SW, (rect.left, rect.bottom)),
        (Handle::W, (rect.left, cy)),
    ]
    .map(|(handle, point)| (Grip::Frame(handle), point))
    .to_vec()
}

/// Grip under `pos`. Handles win over the body of the mark.
pub fn hit_test(item: &Annotation, pos: Pt, handle: f32) -> Option<Grip> {
    let half = handle.max(6.) / 2.;
    for (grip, point) in handle_points(item) {
        if (pos.0 - point.0).abs() <= half && (pos.1 - point.1).abs() <= half {
            return Some(grip);
        }
    }
    let mut pad = handle.max(item.width).max(HIT_PADDING);
    let bounds = item.bounds();
    let hit = match item.tool {
        Tool::Arrow | Tool::Line => {
            if item.tool == Tool::Arrow {
                pad = pad.max(item.width.max(1.) * 2.);
            }
            segment_distance(pos, item.start(), item.end()) <= pad
        }
        Tool::Step => in_ellipse(bounds.inflated(pad), pos),
        Tool::Ellipse => {
            let inner = bounds.inflated(-pad);
            in_ellipse(bounds.inflated(pad), pos) && !(is_open(inner) && in_ellipse(inner, pos))
        }
        Tool::Rectangle => {
            let inner = bounds.inflated(-pad);
            bounds.inflated(pad).contains(pos) && !(is_open(inner) && inner.contains(pos))
        }
        _ => bounds.inflated(pad).contains(pos),
    };
    hit.then_some(MOVE)
}

fn is_open(rect: FRect) -> bool {
    rect.width() > MIN_BOX && rect.height() > MIN_BOX
}

/// Topmost mark under `pos`: the selected one first, then the active tool's kind.
pub fn hit_test_topmost(
    items: &[Annotation],
    pos: Pt,
    handle: f32,
    prefer: Tool,
    selected: Option<usize>,
) -> Option<(usize, Grip)> {
    let selected = selected.filter(|index| *index < items.len());
    let preferred = |index: &usize| prefer.draws() && items[*index].tool == prefer;
    let others = || (0..items.len()).rev().filter(|i| Some(*i) != selected);
    selected
        .into_iter()
        .chain(others().filter(preferred))
        .chain(others().filter(|index| !preferred(index)))
        .find_map(|index| hit_test(&items[index], pos, handle).map(|grip| (index, grip)))
}

/// Points of `item` after dragging `grip` from `press` to `current`.
pub fn apply_edit(item: &Annotation, grip: Grip, press: Pt, current: Pt, shift: bool) -> Vec<Pt> {
    let delta = (current.0 - press.0, current.1 - press.1);
    let origin = item.bounds();
    let handle = match grip {
        Grip::Start => {
            let end = item.end();
            return vec![constrain_end(item.tool, end, current, shift), end];
        }
        Grip::End => {
            let start = item.start();
            return vec![start, constrain_end(item.tool, start, current, shift)];
        }
        Grip::Frame(handle) => handle,
    };
    if handle == Handle::Move || origin.is_empty() {
        return item
            .points
            .iter()
            .map(|point| (point.0 + delta.0, point.1 + delta.1))
            .collect();
    }
    if item.tool == Tool::Step {
        // Resize from the center, so every handle keeps the radius it starts with.
        let center = origin.center();
        let half = (current.0 - center.0)
            .abs()
            .max((current.1 - center.1).abs());
        return step_square(center, half);
    }
    let mut rect = origin;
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
    let mut rect = with_min_size(rect, handle);
    if shift && item.tool.is_box() {
        rect = squared(origin, rect, handle);
    }
    fit_points(item, origin, rect)
}

fn with_min_size(rect: FRect, handle: Handle) -> FRect {
    let mut rect = FRect::from_points((rect.left, rect.top), (rect.right, rect.bottom));
    if rect.width() < MIN_BOX {
        if handle.west() {
            rect.left = rect.right - MIN_BOX;
        } else {
            rect.right = rect.left + MIN_BOX;
        }
    }
    if rect.height() < MIN_BOX {
        if handle.north() {
            rect.top = rect.bottom - MIN_BOX;
        } else {
            rect.bottom = rect.top + MIN_BOX;
        }
    }
    rect
}

/// Square with the shorter side of `current`, anchored opposite to `handle`.
fn squared(origin: FRect, current: FRect, handle: Handle) -> FRect {
    let side = current.width().min(current.height()).max(MIN_BOX);
    let (cx, cy) = origin.center();
    let (left, right) = if handle.west() {
        (origin.right - side, origin.right)
    } else if handle.east() {
        (origin.left, origin.left + side)
    } else {
        (cx - side / 2., cx + side / 2.)
    };
    let (top, bottom) = if handle.north() {
        (origin.bottom - side, origin.bottom)
    } else if handle.south() {
        (origin.top, origin.top + side)
    } else {
        (cy - side / 2., cy + side / 2.)
    };
    FRect::new(left, top, right, bottom)
}

/// Corners for box marks, stretched points for freehand ones.
fn fit_points(item: &Annotation, origin: FRect, target: FRect) -> Vec<Pt> {
    if item.tool != Tool::Pen {
        return target.corners();
    }
    let scale = |new: f32, old: f32| if old >= MIN_BOX { new / old } else { 1. };
    let sx = scale(target.width(), origin.width());
    let sy = scale(target.height(), origin.height());
    item.points
        .iter()
        .map(|point| {
            (
                target.left + (point.0 - origin.left) * sx,
                target.top + (point.1 - origin.top) * sy,
            )
        })
        .collect()
}

/// Guides from the image edges and from every mark that is not excluded.
pub fn collect_guides(items: &[Annotation], exclude: &[usize], image: FRect) -> Guides {
    let mut guides = Guides {
        xs: vec![image.left, image.right],
        ys: vec![image.top, image.bottom],
    };
    for (index, item) in items.iter().enumerate() {
        if exclude.contains(&index) {
            continue;
        }
        let (xs, ys) = own_axes(item);
        guides.xs.extend(xs);
        guides.ys.extend(ys);
    }
    guides
}

/// Coordinates of a mark that snap or attract: points, edges, and centers.
fn own_axes(item: &Annotation) -> (Vec<f32>, Vec<f32>) {
    let mut xs: Vec<f32> = item.points.iter().map(|point| point.0).collect();
    let mut ys: Vec<f32> = item.points.iter().map(|point| point.1).collect();
    let (start, end, frame) = (item.start(), item.end(), item.bounds());
    if item.tool.is_line() {
        xs.push((start.0 + end.0) / 2.);
        ys.push((start.1 + end.1) / 2.);
    } else {
        xs.extend([frame.left, frame.right, frame.center().0]);
        ys.extend([frame.top, frame.bottom, frame.center().1]);
    }
    (xs, ys)
}

/// Snap an edit of `item`, whose points already follow the pointer.
pub fn snap_edit(item: &Annotation, grip: Grip, guides: &Guides, shift: bool) -> Snapped {
    let unchanged = || Snapped {
        points: item.points.clone(),
        ..Snapped::default()
    };
    let handle = match grip {
        Grip::Start | Grip::End => {
            let (fixed, moving) = if grip == Grip::Start {
                (item.end(), item.start())
            } else {
                (item.start(), item.end())
            };
            let (point, x, y) = snap_end(item.tool, fixed, moving, guides, shift);
            let points = if grip == Grip::Start {
                vec![point, fixed]
            } else {
                vec![fixed, point]
            };
            return Snapped { points, x, y };
        }
        Grip::Frame(handle) => handle,
    };
    if handle == Handle::Move {
        let (mut xs, mut ys) = own_axes(item);
        if item.tool.is_line() {
            // The middle of a line attracts others but does not snap itself.
            xs.pop();
            ys.pop();
        }
        let (dx, x) = best_delta(&xs, &guides.xs);
        let (dy, y) = best_delta(&ys, &guides.ys);
        let mut moved = item.clone();
        moved.translate((dx, dy));
        return Snapped {
            points: moved.points,
            x,
            y,
        };
    }
    if item.tool == Tool::Step || (shift && item.tool.is_box()) {
        return unchanged();
    }
    let origin = item.bounds();
    if origin.is_empty() {
        return unchanged();
    }
    let mut rect = origin;
    let (mut x, mut y) = (None, None);
    let pull = |edge: &mut f32, targets: &[f32], guide: &mut Option<f32>| {
        let (delta, target) = best_delta(&[*edge], targets);
        *edge += delta;
        *guide = target;
    };
    if handle.west() {
        pull(&mut rect.left, &guides.xs, &mut x);
    } else if handle.east() {
        pull(&mut rect.right, &guides.xs, &mut x);
    }
    if handle.north() {
        pull(&mut rect.top, &guides.ys, &mut y);
    } else if handle.south() {
        pull(&mut rect.bottom, &guides.ys, &mut y);
    }
    Snapped {
        points: fit_points(item, origin, with_min_size(rect, handle)),
        x,
        y,
    }
}

/// Snap the free end of a drag that Shift has already constrained.
pub fn snap_end(
    tool: Tool,
    start: Pt,
    end: Pt,
    guides: &Guides,
    shift: bool,
) -> (Pt, Option<f32>, Option<f32>) {
    let (snap_x, snap_y) = if !shift {
        (true, true)
    } else if tool.is_box() {
        (false, false)
    } else {
        let horizontal = (end.1 - start.1).abs() < 1e-3;
        let vertical = (end.0 - start.0).abs() < 1e-3;
        (horizontal, vertical && !horizontal)
    };
    snap_point(end, guides, snap_x, snap_y)
}

/// Snap each allowed axis of `point` on its own.
pub fn snap_point(
    point: Pt,
    guides: &Guides,
    snap_x: bool,
    snap_y: bool,
) -> (Pt, Option<f32>, Option<f32>) {
    let xs: &[f32] = if snap_x { &guides.xs } else { &[] };
    let ys: &[f32] = if snap_y { &guides.ys } else { &[] };
    let (dx, x) = best_delta(&[point.0], xs);
    let (dy, y) = best_delta(&[point.1], ys);
    ((point.0 + dx, point.1 + dy), x, y)
}

fn best_delta(values: &[f32], targets: &[f32]) -> (f32, Option<f32>) {
    values
        .iter()
        .flat_map(|value| targets.iter().map(move |target| (target - value, *target)))
        .min_by(|a, b| a.0.abs().total_cmp(&b.0.abs()))
        .filter(|(delta, _)| delta.abs() <= SNAP_THRESHOLD)
        .map_or((0., None), |(delta, target)| (delta, Some(target)))
}

fn segment_distance(point: Pt, start: Pt, end: Pt) -> f32 {
    let (dx, dy) = (end.0 - start.0, end.1 - start.1);
    let length2 = dx * dx + dy * dy;
    let t = if length2 < 1e-6 {
        0.
    } else {
        (((point.0 - start.0) * dx + (point.1 - start.1) * dy) / length2).clamp(0., 1.)
    };
    (point.0 - start.0 - t * dx).hypot(point.1 - start.1 - t * dy)
}

fn in_ellipse(bounds: FRect, pos: Pt) -> bool {
    let (rx, ry) = (bounds.width() / 2., bounds.height() / 2.);
    if rx < MIN_BOX || ry < MIN_BOX {
        return bounds.contains(pos);
    }
    let (cx, cy) = bounds.center();
    let (dx, dy) = ((pos.0 - cx) / rx, (pos.1 - cy) / ry);
    dx * dx + dy * dy <= 1.
}

#[cfg(test)]
mod tests {
    use super::*;

    const IMAGE: FRect = FRect::new(0., 0., 400., 300.);

    fn mark(tool: Tool, a: Pt, b: Pt) -> Annotation {
        Annotation::new(tool, vec![a, b], [0, 0, 0, 255])
    }

    #[test]
    fn rectangle_is_grabbed_by_its_stroke_and_corners() {
        let item = mark(Tool::Rectangle, (100., 100.), (200., 180.));
        assert_eq!(hit_test(&item, (150., 140.), 8.), None);
        assert_eq!(hit_test(&item, (120., 101.), 8.), Some(MOVE));
        assert_eq!(
            hit_test(&item, (199., 181.), 8.),
            Some(Grip::Frame(Handle::SE))
        );
    }

    #[test]
    fn active_tool_wins_over_marks_above() {
        let items = vec![
            mark(Tool::Arrow, (10., 10.), (110., 10.)),
            mark(Tool::Highlight, (0., 0.), (120., 40.)),
        ];
        let hit = |tool| hit_test_topmost(&items, (60., 10.), 8., tool, None);
        assert_eq!(hit(Tool::Arrow), Some((0, MOVE)));
        assert_eq!(hit(Tool::Select), Some((1, MOVE)));
    }

    #[test]
    fn resize_keeps_the_opposite_corner() {
        let item = mark(Tool::Rectangle, (100., 100.), (200., 180.));
        let grip = Grip::Frame(Handle::NW);
        let points = apply_edit(&item, grip, (100., 100.), (90., 80.), false);
        assert_eq!(points, vec![(90., 80.), (200., 180.)]);
        let square = apply_edit(&item, grip, (100., 100.), (90., 80.), true);
        assert_eq!(square, vec![(100., 80.), (200., 180.)]);
    }

    #[test]
    fn moved_edge_snaps_to_another_mark() {
        let other = mark(Tool::Rectangle, (50., 50.), (150., 120.));
        let guides = collect_guides(&[other], &[], IMAGE);
        let item = mark(Tool::Rectangle, (155., 200.), (215., 240.));
        let snapped = snap_edit(&item, MOVE, &guides, false);
        assert_eq!(snapped.points[0].0, 150.);
        assert_eq!(snapped.x, Some(150.));
        assert_eq!(snapped.y, None);
    }

    #[test]
    fn shift_line_snaps_along_its_axis_only() {
        let guides = Guides {
            xs: vec![100.],
            ys: vec![52.],
        };
        let (end, x, y) = snap_end(Tool::Line, (10., 50.), (96., 50.), &guides, true);
        assert_eq!((end, x, y), ((100., 50.), Some(100.), None));
    }

    #[test]
    fn freehand_points_stretch_with_the_frame() {
        let item = Annotation::new(
            Tool::Pen,
            vec![(0., 0.), (10., 5.), (20., 10.)],
            [0, 0, 0, 255],
        );
        let grip = Grip::Frame(Handle::SE);
        let points = apply_edit(&item, grip, (20., 10.), (40., 20.), false);
        assert_eq!(points[1], (20., 10.));
    }
}
