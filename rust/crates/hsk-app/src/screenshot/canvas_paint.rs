//! Drawing list of the editor canvas, painted with GPUI primitives.
//!
//! Shapes are vectors, so a drag shows every step without recomposing the
//! screenshot. Blur, pixelate, and text use small cached images.

use std::sync::Arc;

use gpui_kit::*;

use super::annotate::{
    arrow_head, effect_patch, ellipse_points, marks_under, Annotation, Document, FRect, Pt,
    TextStyle, Tool,
};
use super::edit::handle_points;
use super::raster::{rgba_to_render_image, ShotImage};

pub const ACCENT: [u8; 4] = [0x00, 0xAE, 0xFF, 255];
const GUIDE: [u8; 4] = [255, 0, 200, 220];
const BLACK: [u8; 4] = [0, 0, 0, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];
const DIM: [u8; 4] = [0, 0, 0, 120];
const TEXT_FILL: [u8; 4] = [255, 255, 255, 235];
const DASH: [f32; 2] = [4., 3.];
const CROP_BORDER: f32 = 2.;
const CROP_HANDLE: f32 = 6.;
const SWATCH: f32 = 32.;

/// Maps image pixels to window pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub origin: Pt,
    pub scale: f32,
}

impl View {
    pub fn to_window(self, point: Pt) -> Pt {
        (
            self.origin.0 + point.0 * self.scale,
            self.origin.1 + point.1 * self.scale,
        )
    }

    pub fn to_image(self, point: Pt) -> Pt {
        (
            (point.0 - self.origin.0) / self.scale,
            (point.1 - self.origin.1) / self.scale,
        )
    }

    pub fn rect(self, rect: FRect) -> FRect {
        let (left, top) = self.to_window((rect.left, rect.top));
        let (right, bottom) = self.to_window((rect.right, rect.bottom));
        FRect::new(left, top, right, bottom)
    }

    /// Side of a selection handle in image pixels.
    pub fn handle_size(self) -> f32 {
        (8. / self.scale.max(0.01)).max(6.)
    }
}

/// One drawing step. Coordinates are image pixels.
pub enum Op {
    Image {
        image: Arc<RenderImage>,
        rect: FRect,
        clip: FRect,
    },
    Fill(FRect, [u8; 4]),
    /// Fill of the whole canvas.
    Cover([u8; 4]),
    Stroke {
        points: Vec<Pt>,
        closed: bool,
        width: f32,
        color: [u8; 4],
    },
    Polygon(Vec<Pt>, [u8; 4]),
    /// Outline with a width in window pixels.
    Frame {
        rect: FRect,
        width: f32,
        color: [u8; 4],
        dashed: bool,
    },
    Dashes(Pt, Pt, [u8; 4]),
    /// White square with an accent border, sized in window pixels.
    Handle(Pt, f32),
    /// Color sample next to the pointer, in window pixels.
    Swatch(Pt, [u8; 4]),
}

#[derive(PartialEq)]
enum TileKey {
    Base(usize),
    Flat(usize, Vec<Annotation>),
    Crisp(usize, Vec<Annotation>, [i32; 4], u32),
    Effect {
        tool: Tool,
        base: usize,
        rect: [i32; 4],
        under: Vec<Annotation>,
        fast: bool,
    },
    Text {
        text: String,
        style: TextStyle,
        size: (i32, i32),
        color: [u8; 4],
    },
    Step(String, i32, [u8; 4]),
}

struct Tile {
    key: TileKey,
    /// Keeps the address used by the key alive.
    _source: Option<Arc<ShotImage>>,
    image: Arc<RenderImage>,
    size: (u32, u32),
    used: bool,
}

/// Uploaded images kept while their content stays the same.
#[derive(Default)]
pub struct TileCache {
    tiles: Vec<Tile>,
}

impl TileCache {
    pub fn begin(&mut self) {
        for tile in &mut self.tiles {
            tile.used = false;
        }
    }

    /// Release the images that the last scene did not use.
    pub fn finish(&mut self, window: &mut Window) {
        self.tiles.retain(|tile| {
            if !tile.used {
                let _ = window.drop_image(Arc::clone(&tile.image));
            }
            tile.used
        });
    }

    fn get(
        &mut self,
        key: TileKey,
        source: Option<&Arc<ShotImage>>,
        make: impl FnOnce() -> Option<ShotImage>,
    ) -> Option<(Arc<RenderImage>, (u32, u32))> {
        if let Some(tile) = self.tiles.iter_mut().find(|tile| tile.key == key) {
            tile.used = true;
            return Some((Arc::clone(&tile.image), tile.size));
        }
        let pixels = make()?;
        let padded = with_border(&pixels);
        let image = rgba_to_render_image(padded.width, padded.height, &padded.rgba)?;
        let size = (pixels.width, pixels.height);
        self.tiles.push(Tile {
            key,
            _source: source.cloned(),
            image: Arc::clone(&image),
            size,
            used: true,
        });
        Some((image, size))
    }
}

/// What the canvas shows on top of the document.
pub struct SceneState<'a> {
    pub view: View,
    /// Visible part of the canvas in window pixels.
    pub viewport: FRect,
    pub tool: Tool,
    /// Mark that is hidden while its text is edited.
    pub hidden: Option<usize>,
    /// Selected marks; the last one is the primary.
    pub selection: &'a [usize],
    pub guide: (Option<f32>, Option<f32>),
    pub crop: Option<FRect>,
    pub crop_handles: bool,
    pub hover: Option<(Pt, [u8; 4])>,
    /// A drag is running, so large blur patches may be coarse.
    pub fast: bool,
}

fn address(image: &Arc<ShotImage>) -> usize {
    Arc::as_ptr(image) as usize
}

/// Build the drawing list of one frame.
pub fn build_scene(doc: &Document, state: &SceneState<'_>, tiles: &mut TileCache) -> Vec<Op> {
    let mut ops = Vec::new();
    match state.tool {
        Tool::Crop => crop_scene(doc, state, tiles, &mut ops),
        Tool::Eyedropper => eyedropper_scene(doc, state, tiles, &mut ops),
        _ => edit_scene(doc, state, tiles, &mut ops),
    }
    ops
}

fn whole(image: Arc<RenderImage>, rect: FRect) -> Op {
    Op::Image {
        image,
        rect,
        clip: rect,
    }
}

/// Screenshot with the marks baked in.
fn flat_tile(doc: &Document, tiles: &mut TileCache) -> Option<Arc<RenderImage>> {
    let base = doc.base();
    if doc.annotations.is_empty() {
        let key = TileKey::Base(address(base));
        let tile = tiles.get(key, Some(base), || Some(ShotImage::clone(base)));
        return tile.map(|tile| tile.0);
    }
    let key = TileKey::Flat(address(base), doc.annotations.clone());
    let tile = tiles.get(key, Some(base), || Some(doc.render()));
    tile.map(|tile| tile.0)
}

fn edit_scene(doc: &Document, state: &SceneState<'_>, tiles: &mut TileCache, ops: &mut Vec<Op>) {
    let base = doc.base();
    let key = TileKey::Base(address(base));
    if let Some((image, _)) = tiles.get(key, Some(base), || Some(ShotImage::clone(base))) {
        ops.push(whole(image, doc.image_rect()));
    }
    let mut items: Vec<Annotation> = doc
        .annotations
        .iter()
        .enumerate()
        .filter(|(index, _)| Some(*index) != state.hidden)
        .map(|(_, item)| item.clone())
        .collect();
    items.extend(doc.draft.clone());
    for index in 0..items.len() {
        mark_ops(base, &items, index, state.fast, tiles, ops);
    }
    if let Some(draft) = doc.draft.as_ref().filter(|draft| draft.tool.is_effect()) {
        ops.push(Op::Frame {
            rect: draft.bounds(),
            width: 1.,
            color: BLACK,
            dashed: true,
        });
    }
    let handle = state.view.handle_size();
    for (order, index) in state.selection.iter().enumerate() {
        if let Some(item) = doc.annotations.get(*index) {
            let primary = order + 1 == state.selection.len();
            selection_ops(item, handle, primary, state.view.scale, ops);
        }
    }
    let image = doc.image_rect();
    if let Some(x) = state.guide.0 {
        ops.push(Op::Dashes((x, 0.), (x, image.bottom), GUIDE));
    }
    if let Some(y) = state.guide.1 {
        ops.push(Op::Dashes((0., y), (image.right, y), GUIDE));
    }
}

fn selection_ops(item: &Annotation, handle: f32, primary: bool, scale: f32, ops: &mut Vec<Op>) {
    ops.push(Op::Frame {
        rect: item.bounds().inflated((handle / 2.).max(2.)),
        width: 1.,
        color: ACCENT,
        dashed: true,
    });
    if primary {
        let half = (handle / 2.).max(3.) * scale;
        for (_, point) in handle_points(item) {
            ops.push(Op::Handle(point, half));
        }
    }
}

fn mark_ops(
    base: &Arc<ShotImage>,
    items: &[Annotation],
    index: usize,
    fast: bool,
    tiles: &mut TileCache,
    ops: &mut Vec<Op>,
) {
    let item = &items[index];
    let bounds = item.bounds();
    let (start, end) = (item.start(), item.end());
    let stroke = |points: Vec<Pt>, closed: bool| Op::Stroke {
        points,
        closed,
        width: item.width,
        color: item.color,
    };
    match item.tool {
        Tool::Line => ops.push(stroke(vec![start, end], false)),
        Tool::Pen => ops.push(stroke(item.points.clone(), false)),
        Tool::Arrow => {
            if let Some(head) = arrow_head(start, end, item.width) {
                ops.push(stroke(vec![start, head.notch], false));
                ops.push(Op::Polygon(head.outline.clone(), item.color));
                ops.push(stroke(head.outline, true));
            }
        }
        Tool::Rectangle => {
            let FRect {
                left,
                top,
                right,
                bottom,
            } = bounds;
            let corners = vec![(left, top), (right, top), (right, bottom), (left, bottom)];
            ops.push(stroke(corners, true));
        }
        Tool::Ellipse => ops.push(stroke(ellipse_points(bounds), true)),
        Tool::Highlight => ops.push(Op::Fill(bounds, item.highlight_color())),
        Tool::Eraser => {
            let rect = bounds.aligned();
            let rect = FRect::new(
                rect.left as f32,
                rect.top as f32,
                rect.right as f32,
                rect.bottom as f32,
            );
            ops.push(Op::Fill(rect, item.color));
        }
        Tool::Step => {
            ops.push(Op::Polygon(ellipse_points(bounds), item.color));
            let side = bounds.width().round() as i32;
            let ink = item.step_ink();
            let key = TileKey::Step(item.text.clone(), side, ink);
            let tile = tiles.get(key, None, || {
                let mask = item.step_mask()?;
                Some(tinted(mask.width, mask.height, &mask.coverage, ink))
            });
            if let Some((image, (width, height))) = tile {
                let (cx, cy) = bounds.center();
                let (width, height) = (width as f32, height as f32);
                let (left, top) = ((cx - width / 2.).round(), (cy - height / 2.).round());
                let rect = FRect::new(left, top, left + width, top + height);
                ops.push(whole(image, rect));
            }
        }
        Tool::Text => {
            if item.style.background {
                ops.push(Op::Fill(bounds, TEXT_FILL));
            }
            let key = TileKey::Text {
                text: item.text.clone(),
                style: item.style.clone(),
                size: (
                    bounds.width().round() as i32,
                    bounds.height().round() as i32,
                ),
                color: item.color,
            };
            let tile = tiles.get(key, None, || {
                let mask = item.text_mask()?;
                Some(tinted(mask.width, mask.height, &mask.coverage, item.color))
            });
            if let Some((image, (width, height))) = tile {
                let (left, top) = (bounds.left.round(), bounds.top.round());
                let rect = FRect::new(left, top, left + width as f32, top + height as f32);
                ops.push(whole(image, rect));
            }
        }
        Tool::Blur | Tool::Pixelate => effect_op(base, items, index, fast, tiles, ops),
        Tool::Select | Tool::Eyedropper | Tool::Crop => {}
    }
}

fn effect_op(
    base: &Arc<ShotImage>,
    items: &[Annotation],
    index: usize,
    fast: bool,
    tiles: &mut TileCache,
    ops: &mut Vec<Op>,
) {
    let item = &items[index];
    let full = super::geometry::IRect::from_size(0, 0, base.width as i32, base.height as i32);
    let rect = item.bounds().aligned().intersected(full);
    if rect.width() < 2 || rect.height() < 2 {
        return;
    }
    let under = marks_under(&items[..index], rect);
    let key = TileKey::Effect {
        tool: item.tool,
        base: address(base),
        rect: [rect.left, rect.top, rect.right, rect.bottom],
        under: under.clone(),
        fast: fast && item.tool == Tool::Blur,
    };
    let make = || effect_patch(item.tool, base, &under, rect, fast);
    if let Some((image, _)) = tiles.get(key, Some(base), make) {
        let rect = FRect::new(
            rect.left as f32,
            rect.top as f32,
            rect.right as f32,
            rect.bottom as f32,
        );
        ops.push(whole(image, rect));
    }
}

/// Glyph coverage as an image of one color.
fn tinted(width: u32, height: u32, coverage: &[u8], color: [u8; 4]) -> ShotImage {
    let alpha = u32::from(color[3]);
    let rgba = coverage
        .iter()
        .flat_map(|value| {
            let value = (u32::from(*value) * alpha / 255) as u8;
            [color[0], color[1], color[2], value]
        })
        .collect();
    ShotImage {
        width,
        height,
        rgba,
    }
}

fn crop_scene(doc: &Document, state: &SceneState<'_>, tiles: &mut TileCache, ops: &mut Vec<Op>) {
    let Some(image) = flat_tile(doc, tiles) else {
        return;
    };
    let full = doc.image_rect();
    ops.push(whole(Arc::clone(&image), full));
    let Some(crop) = state.crop.filter(|crop| !crop.is_empty()) else {
        ops.push(Op::Fill(full, DIM));
        return;
    };
    let extends = crop.left < full.left
        || crop.top < full.top
        || crop.right > full.right
        || crop.bottom > full.bottom;
    if extends {
        ops.push(Op::Cover(DIM));
        ops.push(Op::Fill(crop, WHITE));
    } else {
        ops.push(Op::Fill(full, DIM));
    }
    let clip = FRect::new(
        crop.left.max(full.left),
        crop.top.max(full.top),
        crop.right.min(full.right),
        crop.bottom.min(full.bottom),
    );
    if !clip.is_empty() {
        ops.push(Op::Image {
            image,
            rect: full,
            clip,
        });
    }
    ops.push(Op::Frame {
        rect: crop,
        width: CROP_BORDER,
        color: ACCENT,
        dashed: false,
    });
    if state.crop_handles {
        let (cx, cy) = crop.center();
        for point in [
            (crop.left, crop.top),
            (cx, crop.top),
            (crop.right, crop.top),
            (crop.right, cy),
            (crop.right, crop.bottom),
            (cx, crop.bottom),
            (crop.left, crop.bottom),
            (crop.left, cy),
        ] {
            ops.push(Op::Handle(point, CROP_HANDLE / 2.));
        }
    }
}

fn eyedropper_scene(
    doc: &Document,
    state: &SceneState<'_>,
    tiles: &mut TileCache,
    ops: &mut Vec<Op>,
) {
    if let Some(image) = flat_tile(doc, tiles) {
        ops.push(whole(image, doc.image_rect()));
    }
    if state.view.scale > 1.01 {
        if let Some(op) = crisp_op(doc, state, tiles) {
            ops.push(op);
        }
    }
    if let Some((point, color)) = state.hover {
        let place = |at: f32, max: f32, min: f32| {
            let next = at + 18.;
            let next = if next + SWATCH > max - 1. {
                at - SWATCH - 8.
            } else {
                next
            };
            next.max(min)
        };
        let port = state.viewport;
        let corner = (
            place(point.0, port.right, port.left),
            place(point.1, port.bottom, port.top),
        );
        ops.push(Op::Swatch(corner, color));
    }
}

/// Enlarged source pixels as solid squares, so the exact color is visible.
fn crisp_op(doc: &Document, state: &SceneState<'_>, tiles: &mut TileCache) -> Option<Op> {
    let base = doc.base();
    let full = super::geometry::IRect::from_size(0, 0, base.width as i32, base.height as i32);
    let port = state.viewport;
    let shown = FRect::from_points(
        state.view.to_image((port.left, port.top)),
        state.view.to_image((port.right, port.bottom)),
    );
    let part = shown.aligned().intersected(full);
    if part.is_empty() {
        return None;
    }
    let factor = (state.view.scale.ceil() as u32).clamp(2, 16);
    let key = TileKey::Crisp(
        address(base),
        doc.annotations.clone(),
        [part.left, part.top, part.right, part.bottom],
        factor,
    );
    let (image, _) = tiles.get(key, Some(base), || {
        let source = super::annotate::composite_region(base, &doc.annotations, part)?;
        Some(enlarge(&source, factor))
    })?;
    let rect = FRect::new(
        part.left as f32,
        part.top as f32,
        part.right as f32,
        part.bottom as f32,
    );
    Some(whole(image, rect))
}

fn enlarge(source: &ShotImage, factor: u32) -> ShotImage {
    let (width, height) = (source.width * factor, source.height * factor);
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for row in source.rgba.chunks_exact(source.width as usize * 4) {
        let from = rgba.len();
        for pixel in row.chunks_exact(4) {
            for _ in 0..factor {
                rgba.extend_from_slice(pixel);
            }
        }
        let to = rgba.len();
        for _ in 1..factor {
            rgba.extend_from_within(from..to);
        }
    }
    ShotImage {
        width,
        height,
        rgba,
    }
}

/// Repeat the edge pixels around the image.
///
/// Scaled drawing blends neighbor texels, so without the border the edges pick up
/// whatever lies next to the image in the texture atlas.
fn with_border(source: &ShotImage) -> ShotImage {
    let stride = source.width as usize * 4;
    let rows: Vec<&[u8]> = source.rgba.chunks_exact(stride.max(4)).collect();
    let mut rgba = Vec::with_capacity((stride + 8) * (rows.len() + 2));
    let edges = rows.first().into_iter().chain(&rows).chain(rows.last());
    for row in edges {
        rgba.extend_from_slice(&row[..4]);
        rgba.extend_from_slice(row);
        rgba.extend_from_slice(&row[row.len() - 4..]);
    }
    ShotImage {
        width: source.width + 2,
        height: source.height + 2,
        rgba,
    }
}

/// Place of an image with its border when the image itself fills `rect`.
fn bordered_rect(image: &RenderImage, rect: FRect) -> FRect {
    let size = image.size(0);
    let inner = |side: i32| (side - 2).max(1) as f32;
    let dx = (rect.right - rect.left) / inner(size.width.0);
    let dy = (rect.bottom - rect.top) / inner(size.height.0);
    FRect::new(
        rect.left - dx,
        rect.top - dy,
        rect.right + dx,
        rect.bottom + dy,
    )
}

pub fn to_hsla(color: [u8; 4]) -> Hsla {
    let mut value = rgb(u32::from_be_bytes([0, color[0], color[1], color[2]]));
    value.a = f32::from(color[3]) / 255.;
    value.into()
}

fn px_bounds(rect: FRect) -> Bounds<Pixels> {
    Bounds::from_corners(
        point(px(rect.left), px(rect.top)),
        point(px(rect.right), px(rect.bottom)),
    )
}

fn px_point(point_: Pt) -> Point<Pixels> {
    point(px(point_.0), px(point_.1))
}

/// Paint the drawing list inside `bounds`.
pub fn paint_scene(ops: &[Op], view: View, bounds: Bounds<Pixels>, window: &mut Window) {
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        for op in ops {
            paint_op(op, view, bounds, window);
        }
    });
}

fn paint_op(op: &Op, view: View, bounds: Bounds<Pixels>, window: &mut Window) {
    match op {
        Op::Image { image, rect, clip } => {
            let _ = window.paint_image(
                px_bounds(view.rect(*clip)),
                px_bounds(view.rect(bordered_rect(image, *rect))),
                Corners::default(),
                Arc::clone(image),
                0,
                false,
            );
        }
        Op::Fill(rect, color) => {
            window.paint_quad(fill(px_bounds(view.rect(*rect)), to_hsla(*color)));
        }
        Op::Cover(color) => window.paint_quad(fill(bounds, to_hsla(*color))),
        Op::Stroke {
            points,
            closed,
            width,
            color,
        } => {
            let points: Vec<Pt> = points.iter().map(|point| view.to_window(*point)).collect();
            paint_stroke(&points, *closed, width * view.scale, *color, window);
        }
        Op::Polygon(points, color) => {
            let points: Vec<Pt> = points.iter().map(|point| view.to_window(*point)).collect();
            paint_polygon(&points, *color, window);
        }
        Op::Frame {
            rect,
            width,
            color,
            dashed,
        } => {
            let style = if *dashed {
                BorderStyle::Dashed
            } else {
                BorderStyle::Solid
            };
            window.paint_quad(quad(
                px_bounds(view.rect(*rect)),
                px(0.),
                transparent_black(),
                px(*width),
                to_hsla(*color),
                style,
            ));
        }
        Op::Dashes(from, to, color) => {
            let mut path = PathBuilder::stroke(px(1.)).dash_array(&DASH.map(px));
            path.move_to(px_point(view.to_window(*from)));
            path.line_to(px_point(view.to_window(*to)));
            if let Ok(path) = path.build() {
                window.paint_path(path, to_hsla(*color));
            }
        }
        Op::Handle(center, half) => {
            let (x, y) = view.to_window(*center);
            window.paint_quad(quad(
                px_bounds(FRect::new(x - half, y - half, x + half, y + half)),
                px(0.),
                to_hsla(WHITE),
                px(1.),
                to_hsla(ACCENT),
                BorderStyle::Solid,
            ));
        }
        Op::Swatch(corner, color) => {
            let outer = FRect::new(corner.0, corner.1, corner.0 + SWATCH, corner.1 + SWATCH);
            window.paint_quad(fill(px_bounds(outer), to_hsla(BLACK)));
            window.paint_quad(fill(px_bounds(outer.inflated(-1.)), to_hsla(WHITE)));
            window.paint_quad(fill(px_bounds(outer.inflated(-3.)), to_hsla(*color)));
        }
    }
}

fn paint_stroke(points: &[Pt], closed: bool, width: f32, color: [u8; 4], window: &mut Window) {
    let Some(first) = points.first() else {
        return;
    };
    let width = width.max(1.);
    if points.iter().all(|point| point == first) {
        let half = width / 2.;
        let dot = FRect::new(
            first.0 - half,
            first.1 - half,
            first.0 + half,
            first.1 + half,
        );
        window.paint_quad(fill(px_bounds(dot), to_hsla(color)).corner_radii(px(half)));
        return;
    }
    let options = StrokeOptions {
        line_width: width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..StrokeOptions::default()
    };
    let mut path = PathBuilder::stroke(px(width)).with_style(PathStyle::Stroke(options));
    path.move_to(px_point(*first));
    for point in &points[1..] {
        path.line_to(px_point(*point));
    }
    if closed {
        path.close();
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, to_hsla(color));
    }
}

fn paint_polygon(points: &[Pt], color: [u8; 4], window: &mut Window) {
    let Some(first) = points.first() else {
        return;
    };
    let mut path = PathBuilder::fill();
    path.move_to(px_point(*first));
    for point in &points[1..] {
        path.line_to(px_point(*point));
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, to_hsla(color));
    }
}

#[cfg(test)]
mod tests {
    // `gpui_kit::*` brings its own `test` macro.
    use core::prelude::v1::test;

    use super::*;

    fn document() -> Document {
        Document::new(ShotImage {
            width: 80,
            height: 60,
            rgba: vec![200; 80 * 60 * 4],
        })
    }

    fn state(tool: Tool) -> SceneState<'static> {
        SceneState {
            view: View {
                origin: (10., 10.),
                scale: 2.,
            },
            viewport: FRect::new(0., 0., 200., 160.),
            tool,
            hidden: None,
            selection: &[],
            guide: (None, None),
            crop: None,
            crop_handles: false,
            hover: None,
            fast: true,
        }
    }

    #[test]
    fn view_converts_both_ways() {
        let view = state(Tool::Select).view;
        assert_eq!(view.to_window((5., 6.)), (20., 22.));
        assert_eq!(view.to_image((20., 22.)), (5., 6.));
    }

    #[test]
    fn draft_is_part_of_the_scene_while_it_is_dragged() {
        let mut doc = document();
        let mut tiles = TileCache::default();
        let count = build_scene(&doc, &state(Tool::Rectangle), &mut tiles).len();
        let points = vec![(5., 5.), (40., 30.)];
        doc.draft = Some(Annotation::new(Tool::Rectangle, points, BLACK));
        let ops = build_scene(&doc, &state(Tool::Rectangle), &mut tiles);
        assert_eq!(ops.len(), count + 1);
        assert!(matches!(ops.last(), Some(Op::Stroke { closed: true, .. })));
    }

    #[test]
    fn unchanged_tiles_are_reused() {
        let mut doc = document();
        let points = vec![(5., 5.), (40., 30.)];
        doc.insert(vec![Annotation::new(Tool::Pixelate, points, BLACK)]);
        let mut tiles = TileCache::default();
        build_scene(&doc, &state(Tool::Select), &mut tiles);
        assert_eq!(tiles.tiles.len(), 2);
        tiles.begin();
        build_scene(&doc, &state(Tool::Select), &mut tiles);
        assert_eq!(tiles.tiles.len(), 2);
        assert!(tiles.tiles.iter().all(|tile| tile.used));
    }

    #[test]
    fn border_repeats_edge_pixels() {
        let source = ShotImage {
            width: 2,
            height: 1,
            rgba: vec![1, 1, 1, 255, 2, 2, 2, 255],
        };
        let padded = with_border(&source);
        assert_eq!((padded.width, padded.height), (4, 3));
        assert_eq!(padded.rgba.len(), 4 * 3 * 4);
        assert_eq!(padded.pixel(0, 0), Some([1, 1, 1, 255]));
        assert_eq!(padded.pixel(3, 2), Some([2, 2, 2, 255]));
    }

    #[test]
    fn enlarge_repeats_pixels() {
        let source = ShotImage {
            width: 2,
            height: 1,
            rgba: vec![1, 1, 1, 255, 2, 2, 2, 255],
        };
        let big = enlarge(&source, 2);
        assert_eq!((big.width, big.height), (4, 2));
        assert_eq!(big.pixel(1, 1), Some([1, 1, 1, 255]));
        assert_eq!(big.pixel(2, 1), Some([2, 2, 2, 255]));
    }
}
