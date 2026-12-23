//! Screenshot annotation model: marks, undo history, and rasterization.
//!
//! Port of Python `annotations.py`. Points are image pixels.

use std::sync::Arc;

use hsk_win::raster_ops::{self, Area, Coverage, Raster};
use hsk_win::text_tile::{self, TextAlignment, TextFont, TextMask};

use super::geometry::IRect;
use super::raster::{resize_image, ShotImage};

pub type Pt = (f32, f32);

pub const DEFAULT_FONT: &str = "JetBrains Mono";
pub const DEFAULT_FONT_SIZE: f32 = 26.;
const MAX_UNDO: usize = 40;
const STROKE: f32 = 3.;
const HIGHLIGHT_ALPHA: u8 = 96;
/// Three box passes of this radius match Qt's gaussian of radius 40.
const BLUR_BOX_RADIUS: usize = 20;
const PIXELATE_BLOCK: usize = 20;
/// Larger draft patches are blurred at quarter size to keep the drag smooth.
const FAST_BLUR_PIXELS: u32 = 250_000;
pub const STEP_RADIUS: f32 = 18.;
pub const STEP_MIN_RADIUS: f32 = 10.;
const STEP_FONT_RATIO: f32 = 0.58;
const MIN_DRAG: f32 = 3.;

/// Annotation tools shown on the preview toolbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Select,
    Arrow,
    Rectangle,
    Ellipse,
    Step,
    Line,
    Pen,
    Highlight,
    Blur,
    Pixelate,
    Eraser,
    Text,
    Eyedropper,
    Crop,
}

impl Tool {
    pub fn tip(self) -> &'static str {
        match self {
            Self::Select => "Select / view (Shift+click: several)",
            Self::Arrow => "Arrow (Shift: 0° / 45°)",
            Self::Rectangle => "Rectangle (Shift: square)",
            Self::Ellipse => "Ellipse (Shift: circle)",
            Self::Step => "Step — numbered circles",
            Self::Line => "Line (Shift: 0° / 45°)",
            Self::Pen => "Pen",
            Self::Highlight => "Highlight (Shift: square)",
            Self::Blur => "Blur (Shift: square)",
            Self::Pixelate => "Pixelate (Shift: square)",
            Self::Eraser => "Smart eraser (Shift: square)",
            Self::Text => "Text",
            Self::Eyedropper => "Eyedropper — click a pixel to copy HEX and open color formats",
            Self::Crop => "Crop",
        }
    }

    /// Key in the `screenshot_tool_colors` config object.
    pub fn key(self) -> &'static str {
        match self {
            Self::Select => "none",
            Self::Arrow => "arrow",
            Self::Rectangle => "rectangle",
            Self::Ellipse => "ellipse",
            Self::Step => "step",
            Self::Line => "line",
            Self::Pen => "pen",
            Self::Highlight => "highlight",
            Self::Blur => "blur",
            Self::Pixelate => "pixelate",
            Self::Eraser => "smart_eraser",
            Self::Text => "text",
            Self::Eyedropper => "eyedropper",
            Self::Crop => "crop",
        }
    }

    /// Whether a drag with this tool makes a new mark.
    pub fn draws(self) -> bool {
        !matches!(self, Self::Select | Self::Eyedropper | Self::Crop)
    }

    pub fn is_line(self) -> bool {
        matches!(self, Self::Arrow | Self::Line)
    }

    pub fn is_effect(self) -> bool {
        matches!(self, Self::Blur | Self::Pixelate)
    }

    /// Marks stored as two opposite corners that Shift turns into a square.
    pub fn is_box(self) -> bool {
        matches!(
            self,
            Self::Rectangle
                | Self::Ellipse
                | Self::Highlight
                | Self::Blur
                | Self::Pixelate
                | Self::Eraser
        )
    }

    /// Whether the user picks a color for this tool.
    pub fn has_color(self) -> bool {
        self.draws() && !matches!(self, Self::Blur | Self::Pixelate | Self::Eraser)
    }
}

/// Rectangle in image pixels with fractional edges.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FRect {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl FRect {
    pub const fn new(left: f32, top: f32, right: f32, bottom: f32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub fn from_points(a: Pt, b: Pt) -> Self {
        Self::new(a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1))
    }

    pub fn width(self) -> f32 {
        self.right - self.left
    }

    pub fn height(self) -> f32 {
        self.bottom - self.top
    }

    pub fn center(self) -> Pt {
        ((self.left + self.right) / 2., (self.top + self.bottom) / 2.)
    }

    pub fn is_empty(self) -> bool {
        self.width() <= 0. || self.height() <= 0.
    }

    pub fn contains(self, point: Pt) -> bool {
        point.0 >= self.left
            && point.0 <= self.right
            && point.1 >= self.top
            && point.1 <= self.bottom
    }

    pub fn inflated(self, by: f32) -> Self {
        Self::new(
            self.left - by,
            self.top - by,
            self.right + by,
            self.bottom + by,
        )
    }

    pub fn corners(self) -> Vec<Pt> {
        vec![(self.left, self.top), (self.right, self.bottom)]
    }

    /// Smallest whole-pixel rectangle that covers this one.
    pub fn aligned(self) -> IRect {
        IRect::new(
            self.left.floor() as i32,
            self.top.floor() as i32,
            self.right.ceil() as i32,
            self.bottom.ceil() as i32,
        )
    }
}

/// Font and box style of a text label. `size` is in points, as in Python.
#[derive(Clone, Debug, PartialEq)]
pub struct TextStyle {
    pub family: String,
    pub size: f32,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikeout: bool,
    pub align: TextAlignment,
    pub background: bool,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            family: DEFAULT_FONT.into(),
            size: DEFAULT_FONT_SIZE,
            bold: false,
            italic: false,
            underline: false,
            strikeout: false,
            align: TextAlignment::Left,
            background: false,
        }
    }
}

impl TextStyle {
    pub fn font_px(&self) -> f32 {
        self.size * 96. / 72.
    }

    pub fn font(&self) -> TextFont {
        TextFont {
            family: self.family.clone(),
            px: self.font_px(),
            bold: self.bold,
            italic: self.italic,
            underline: self.underline,
            strikeout: self.strikeout,
        }
    }
}

/// One drawable mark.
#[derive(Clone, Debug, PartialEq)]
pub struct Annotation {
    pub tool: Tool,
    pub points: Vec<Pt>,
    pub color: [u8; 4],
    pub width: f32,
    /// Label text, or the number of a step.
    pub text: String,
    pub style: TextStyle,
}

impl Annotation {
    pub fn new(tool: Tool, points: Vec<Pt>, color: [u8; 4]) -> Self {
        Self {
            tool,
            points,
            color,
            width: STROKE,
            text: String::new(),
            style: TextStyle::default(),
        }
    }

    pub fn start(&self) -> Pt {
        self.points.first().copied().unwrap_or_default()
    }

    pub fn end(&self) -> Pt {
        self.points.last().copied().unwrap_or_default()
    }

    /// Bounds of the mark's points.
    pub fn bounds(&self) -> FRect {
        if !matches!(self.tool, Tool::Pen | Tool::Arrow | Tool::Line) {
            return FRect::from_points(self.start(), self.end());
        }
        let first = self.start();
        let mut rect = FRect::from_points(first, first);
        for &(x, y) in &self.points {
            rect.left = rect.left.min(x);
            rect.top = rect.top.min(y);
            rect.right = rect.right.max(x);
            rect.bottom = rect.bottom.max(y);
        }
        rect.right = rect.right.max(rect.left + 1.);
        rect.bottom = rect.bottom.max(rect.top + 1.);
        rect
    }

    /// Bounds of everything the mark paints.
    fn painted_bounds(&self) -> IRect {
        let reach = if self.tool == Tool::Arrow {
            self.width * 3.
        } else {
            self.width
        };
        self.bounds().inflated(reach + 1.).aligned()
    }

    pub fn translate(&mut self, delta: Pt) {
        for point in &mut self.points {
            point.0 += delta.0;
            point.1 += delta.1;
        }
    }

    /// Whether the mark is large enough to keep.
    pub fn is_meaningful(&self) -> bool {
        match self.tool {
            Tool::Text => !self.text.trim().is_empty() && self.points.len() > 1,
            Tool::Pen => !self.points.is_empty(),
            _ => {
                let (start, end) = (self.start(), self.end());
                self.points.len() > 1
                    && (end.0 - start.0).abs() + (end.1 - start.1).abs() >= MIN_DRAG
            }
        }
    }

    pub fn highlight_color(&self) -> [u8; 4] {
        [self.color[0], self.color[1], self.color[2], HIGHLIGHT_ALPHA]
    }

    /// Black on light circles, white on dark ones.
    pub fn step_ink(&self) -> [u8; 4] {
        let luminance = 0.299 * f32::from(self.color[0])
            + 0.587 * f32::from(self.color[1])
            + 0.114 * f32::from(self.color[2]);
        if luminance >= 160. {
            [0, 0, 0, 255]
        } else {
            [255, 255, 255, 255]
        }
    }

    /// Number mask of a step circle.
    pub fn step_mask(&self) -> Option<TextMask> {
        let bounds = self.bounds();
        let side = bounds.width().min(bounds.height());
        let digits = self.text.chars().count().max(1) as f32;
        let font = TextFont {
            family: crate::fonts::UI_FONT_FAMILY.into(),
            px: (side * STEP_FONT_RATIO / digits).floor().max(8.),
            bold: true,
            italic: false,
            underline: false,
            strikeout: false,
        };
        text_tile::render_text_line(&self.text, &font)
    }

    /// Glyph mask of a text label, wrapped to its box.
    pub fn text_mask(&self) -> Option<TextMask> {
        let bounds = self.bounds();
        text_tile::render_text_box(
            &self.text,
            &self.style.font(),
            self.style.align,
            bounds.width().round().max(1.) as u32,
            bounds.height().round().max(1.) as u32,
        )
    }
}

/// Head of an arrow: the shaft ends at `notch`, the head fills `outline`.
pub struct ArrowHead {
    pub notch: Pt,
    pub outline: Vec<Pt>,
}

/// `ShareX` Classic proportions: half-width 2x stroke, length 3x half-width.
pub fn arrow_head(start: Pt, end: Pt, stroke: f32) -> Option<ArrowHead> {
    let (dx, dy) = (end.0 - start.0, end.1 - start.1);
    let length = dx.hypot(dy);
    if length < 1. {
        return None;
    }
    let half = stroke.max(1.) * 2.;
    let head = (half * 3.).min(length * 0.45);
    let back = (half * 2.).min(head * 0.85);
    let (ux, uy) = (dx / length, dy / length);
    let base = (end.0 - ux * head, end.1 - uy * head);
    let left = (base.0 - uy * half, base.1 + ux * half);
    let right = (base.0 + uy * half, base.1 - ux * half);
    let notch = (end.0 - ux * back, end.1 - uy * back);
    let mut outline = vec![end];
    for step in 0..=8 {
        let t = step as f32 / 8.;
        let (a, b, c) = ((1. - t) * (1. - t), 2. * t * (1. - t), t * t);
        outline.push((
            a * left.0 + b * notch.0 + c * right.0,
            a * left.1 + b * notch.1 + c * right.1,
        ));
    }
    Some(ArrowHead { notch, outline })
}

/// Points of an ellipse, enough for a smooth outline at its size.
pub fn ellipse_points(rect: FRect) -> Vec<Pt> {
    let (cx, cy) = rect.center();
    let (rx, ry) = (rect.width() / 2., rect.height() / 2.);
    let steps = ((rx + ry) / 2.).clamp(24., 240.) as usize;
    (0..steps)
        .map(|step| {
            let turn = step as f32 / steps as f32 * std::f32::consts::TAU;
            (cx + rx * turn.cos(), cy + ry * turn.sin())
        })
        .collect()
}

/// Free or Shift-constrained end of a drag. Steps are always square.
pub fn constrain_end(tool: Tool, start: Pt, end: Pt, shift: bool) -> Pt {
    let (dx, dy) = (end.0 - start.0, end.1 - start.1);
    if tool == Tool::Step || (shift && tool.is_box()) {
        let side = dx.abs().min(dy.abs());
        if side < 1. {
            return end;
        }
        return (start.0 + side.copysign(dx), start.1 + side.copysign(dy));
    }
    if shift && tool.is_line() {
        let length = dx.hypot(dy);
        if length < 1. {
            return end;
        }
        let step = std::f32::consts::FRAC_PI_4;
        let turn = (dy.atan2(dx) / step).round();
        // Exact axes: tiny sine rounding would hide them from axis snapping.
        return match turn as i32 {
            0 => (start.0 + length, start.1),
            4 | -4 => (start.0 - length, start.1),
            2 => (start.0, start.1 + length),
            -2 => (start.0, start.1 - length),
            _ => {
                let angle = turn * step;
                (
                    start.0 + angle.cos() * length,
                    start.1 + angle.sin() * length,
                )
            }
        };
    }
    end
}

/// Bounding square of a step circle.
pub fn step_square(center: Pt, radius: f32) -> Vec<Pt> {
    let radius = radius.max(STEP_MIN_RADIUS);
    vec![
        (center.0 - radius, center.1 - radius),
        (center.0 + radius, center.1 + radius),
    ]
}

#[derive(Clone)]
struct Snapshot {
    base: Arc<ShotImage>,
    annotations: Vec<Annotation>,
}

/// Editable screenshot with its marks and history.
pub struct Document {
    base: Arc<ShotImage>,
    pub annotations: Vec<Annotation>,
    pub draft: Option<Annotation>,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
}

impl Document {
    pub fn new(image: ShotImage) -> Self {
        Self {
            base: Arc::new(image),
            annotations: Vec::new(),
            draft: None,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    pub fn base(&self) -> &Arc<ShotImage> {
        &self.base
    }

    pub fn size(&self) -> (u32, u32) {
        (self.base.width, self.base.height)
    }

    pub fn image_rect(&self) -> FRect {
        FRect::new(0., 0., self.base.width as f32, self.base.height as f32)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            base: Arc::clone(&self.base),
            annotations: self.annotations.clone(),
        }
    }

    /// Record the current state so the next change can be undone.
    pub fn checkpoint(&mut self) {
        self.undo.push(self.snapshot());
        self.redo.clear();
        if self.undo.len() > MAX_UNDO {
            self.undo.remove(0);
        }
    }

    pub fn undo(&mut self) -> bool {
        let Some(entry) = self.undo.pop() else {
            return false;
        };
        self.redo.push(self.snapshot());
        self.restore(entry);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(entry) = self.redo.pop() else {
            return false;
        };
        self.undo.push(self.snapshot());
        self.restore(entry);
        true
    }

    fn restore(&mut self, entry: Snapshot) {
        self.base = entry.base;
        self.annotations = entry.annotations;
        self.draft = None;
    }

    /// Keep the draft if it is drawable. Returns whether a mark was added.
    pub fn commit_draft(&mut self) -> bool {
        let Some(draft) = self.draft.take().filter(Annotation::is_meaningful) else {
            return false;
        };
        self.checkpoint();
        self.annotations.push(draft);
        true
    }

    /// Append `items` in one undo step and return their indices.
    pub fn insert(&mut self, items: Vec<Annotation>) -> Vec<usize> {
        if items.is_empty() {
            return Vec::new();
        }
        self.checkpoint();
        let start = self.annotations.len();
        self.annotations.extend(items);
        (start..self.annotations.len()).collect()
    }

    pub fn delete(&mut self, indices: &[usize]) -> bool {
        let indices = self.valid(indices);
        if indices.is_empty() {
            return false;
        }
        self.checkpoint();
        for index in indices.into_iter().rev() {
            self.annotations.remove(index);
        }
        true
    }

    pub fn delete_all(&mut self) -> bool {
        let all: Vec<usize> = (0..self.annotations.len()).collect();
        self.delete(&all)
    }

    fn valid(&self, indices: &[usize]) -> Vec<usize> {
        let mut indices: Vec<usize> = indices
            .iter()
            .copied()
            .filter(|index| *index < self.annotations.len())
            .collect();
        indices.sort_unstable();
        indices.dedup();
        indices
    }

    /// Move marks one step forward or backward. Returns the new indices.
    pub fn reorder_step(&mut self, indices: &[usize], forward: bool) -> Option<Vec<usize>> {
        let mut selected = self.valid(indices);
        let count = self.annotations.len();
        let mut order: Vec<usize> = (0..selected.len()).collect();
        if forward {
            order.reverse();
        }
        let mut moves = Vec::new();
        for slot in order {
            let index = selected[slot];
            let neighbor = if forward {
                index + 1
            } else {
                index.wrapping_sub(1)
            };
            if neighbor < count && !selected.contains(&neighbor) {
                moves.push((index, neighbor));
                selected[slot] = neighbor;
            }
        }
        if moves.is_empty() {
            return None;
        }
        self.checkpoint();
        for (from, to) in moves {
            self.annotations.swap(from, to);
        }
        Some(selected)
    }

    /// Move marks to the top or bottom of the stack. Returns the new indices.
    pub fn move_block(&mut self, indices: &[usize], to_front: bool) -> Option<Vec<usize>> {
        let selected = self.valid(indices);
        let count = self.annotations.len();
        let target: Vec<usize> = if to_front {
            (count - selected.len()..count).collect()
        } else {
            (0..selected.len()).collect()
        };
        if selected.is_empty() || selected == target {
            return None;
        }
        self.checkpoint();
        let mut items = Vec::new();
        for index in selected.iter().rev() {
            items.insert(0, self.annotations.remove(*index));
        }
        let at = if to_front { self.annotations.len() } else { 0 };
        self.annotations.splice(at..at, items);
        Some(target)
    }

    /// Image with every committed mark painted.
    pub fn render(&self) -> ShotImage {
        composite(&self.base, &self.annotations)
    }

    /// Bake the marks into the base image.
    pub fn flatten(&mut self) -> bool {
        if self.annotations.is_empty() {
            return false;
        }
        self.replace_base(self.render());
        true
    }

    fn replace_base(&mut self, image: ShotImage) {
        self.checkpoint();
        self.base = Arc::new(image);
        self.annotations.clear();
        self.draft = None;
    }

    /// Crop to `rect`; parts outside the image become white.
    pub fn crop(&mut self, rect: IRect) -> bool {
        if rect.width() < 2 || rect.height() < 2 {
            return false;
        }
        let source = self.render();
        let (width, height) = (rect.width() as usize, rect.height() as usize);
        let mut rgba = vec![255u8; width * height * 4];
        let full = IRect::from_size(0, 0, source.width as i32, source.height as i32);
        let part = rect.intersected(full);
        if !part.is_empty() {
            let bytes = part.width() as usize * 4;
            for y in part.top..part.bottom {
                let from = (y as usize * source.width as usize + part.left as usize) * 4;
                let to = ((y - rect.top) as usize * width + (part.left - rect.left) as usize) * 4;
                rgba[to..to + bytes].copy_from_slice(&source.rgba[from..from + bytes]);
            }
        }
        self.replace_base(ShotImage {
            width: width as u32,
            height: height as u32,
            rgba,
        });
        true
    }

    /// Scale down to `width` x `height`. Enlarging is refused.
    pub fn resize(&mut self, width: u32, height: u32) -> bool {
        let (old_w, old_h) = self.size();
        if width < 1
            || height < 1
            || width > old_w
            || height > old_h
            || (width, height) == (old_w, old_h)
        {
            return false;
        }
        let Some(image) = resize_image(&self.render(), width, height) else {
            return false;
        };
        self.replace_base(image);
        true
    }

    /// Next step number after the highest one already placed.
    pub fn next_step(&self) -> u32 {
        self.annotations
            .iter()
            .filter(|item| item.tool == Tool::Step)
            .filter_map(|item| item.text.parse::<u32>().ok())
            .max()
            .unwrap_or(0)
            + 1
    }

    /// Give every step circle except `index` the radius of that one.
    pub fn share_step_radius(&mut self, index: usize) {
        let Some(source) = self.annotations.get(index) else {
            return;
        };
        let radius = source.bounds().width().max(source.bounds().height()) / 2.;
        for (other, item) in self.annotations.iter_mut().enumerate() {
            if other != index && item.tool == Tool::Step {
                item.points = step_square(item.bounds().center(), radius);
            }
        }
    }

    /// Color under `point` with the marks painted.
    pub fn color_at(&self, point: Pt) -> [u8; 4] {
        let (width, height) = self.size();
        let x = (point.0 as i32).clamp(0, width as i32 - 1);
        let y = (point.1 as i32).clamp(0, height as i32 - 1);
        let pixel = IRect::from_size(x, y, 1, 1);
        composite_region(&self.base, &self.annotations, pixel)
            .and_then(|image| image.pixel(0, 0))
            .unwrap_or([255; 4])
    }
}

/// Paint `items` onto a copy of `base`.
pub fn composite(base: &ShotImage, items: &[Annotation]) -> ShotImage {
    let mut image = base.clone();
    for item in items {
        rasterize(&mut image, (0, 0), item);
    }
    image
}

/// Paint `items` over the part of `base` inside `rect`.
///
/// Effects that reach into `rect` need all of their own source pixels, so the
/// working region grows to cover them first.
pub fn composite_region(base: &ShotImage, items: &[Annotation], rect: IRect) -> Option<ShotImage> {
    let full = IRect::from_size(0, 0, base.width as i32, base.height as i32);
    let rect = rect.intersected(full);
    if rect.is_empty() {
        return None;
    }
    let region = effect_region(items, rect).intersected(full);
    let mut image = base.crop(region.left, region.top, region.width(), region.height())?;
    for item in items {
        if !item.painted_bounds().intersected(region).is_empty() {
            rasterize(&mut image, (region.left, region.top), item);
        }
    }
    image.crop(
        rect.left - region.left,
        rect.top - region.top,
        rect.width(),
        rect.height(),
    )
}

/// Region whose marks decide what is painted inside `rect`.
fn effect_region(items: &[Annotation], rect: IRect) -> IRect {
    let mut region = rect;
    for item in items.iter().rev().filter(|item| item.tool.is_effect()) {
        let bounds = item.bounds().aligned();
        if !bounds.intersected(region).is_empty() {
            region = IRect::new(
                region.left.min(bounds.left),
                region.top.min(bounds.top),
                region.right.max(bounds.right),
                region.bottom.max(bounds.bottom),
            );
        }
    }
    region
}

/// Earlier marks that an effect over `rect` picks up.
pub fn marks_under(items: &[Annotation], rect: IRect) -> Vec<Annotation> {
    let region = effect_region(items, rect);
    items
        .iter()
        .filter(|item| !item.painted_bounds().intersected(region).is_empty())
        .cloned()
        .collect()
}

/// Blurred or pixelated pixels of `rect`.
///
/// `fast` may return a smaller image that is meant to be stretched.
pub fn effect_patch(
    tool: Tool,
    base: &ShotImage,
    under: &[Annotation],
    rect: IRect,
    fast: bool,
) -> Option<ShotImage> {
    let mut patch = composite_region(base, under, rect)?;
    let mut radius = BLUR_BOX_RADIUS;
    if fast && tool == Tool::Blur && patch.width * patch.height > FAST_BLUR_PIXELS {
        patch = resize_image(&patch, (patch.width / 4).max(1), (patch.height / 4).max(1))?;
        radius /= 4;
    }
    apply_effect(tool, &mut patch, radius);
    Some(patch)
}

fn apply_effect(tool: Tool, patch: &mut ShotImage, radius: usize) {
    let (width, height) = (patch.width as usize, patch.height as usize);
    if tool == Tool::Blur {
        raster_ops::blur(&mut patch.rgba, width, height, radius);
    } else {
        raster_ops::pixelate(&mut patch.rgba, width, height, PIXELATE_BLOCK);
    }
}

fn area(rect: IRect) -> Area {
    Area {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    }
}

/// Paint one mark. `origin` is the image position inside the full screenshot.
fn rasterize(image: &mut ShotImage, origin: (i32, i32), item: &Annotation) {
    if item.points.is_empty() {
        return;
    }
    let mut item = item.clone();
    item.translate((-origin.0 as f32, -origin.1 as f32));
    let bounds = item.bounds();
    let (width, height) = (image.width, image.height);
    let mut raster = Raster {
        width,
        height,
        rgba: &mut image.rgba,
    };
    match item.tool {
        Tool::Blur | Tool::Pixelate => {
            let rect = area(bounds.aligned());
            let copied = raster_ops::copy_area(raster.rgba, width, height, rect);
            if let Some((clip, rgba)) = copied {
                let mut patch = ShotImage {
                    width: (clip.right - clip.left) as u32,
                    height: (clip.bottom - clip.top) as u32,
                    rgba,
                };
                apply_effect(item.tool, &mut patch, BLUR_BOX_RADIUS);
                raster_ops::paste_area(&mut raster, clip, &patch.rgba);
            }
            return;
        }
        Tool::Eraser => {
            raster_ops::fill_area(&mut raster, area(bounds.aligned()), item.color);
            return;
        }
        Tool::Text => {
            if item.style.background {
                let fill = [255, 255, 255, 235];
                raster_ops::fill_area(&mut raster, area(bounds.aligned()), fill);
            }
            if let Some(mask) = item.text_mask() {
                let (x, y) = (bounds.left.round() as i32, bounds.top.round() as i32);
                raster_ops::blend_mask(&mut raster, x, y, &mask.coverage, mask.width, item.color);
            }
            return;
        }
        _ => {}
    }
    let Some(mut coverage) = Coverage::new(area(item.painted_bounds()), width, height) else {
        return;
    };
    let half = item.width.max(1.) / 2.;
    let (start, end) = (item.start(), item.end());
    let mut color = item.color;
    match item.tool {
        Tool::Line => coverage.add_capsule(start, end, half),
        Tool::Pen => add_polyline(&mut coverage, &item.points, half, false),
        Tool::Arrow => {
            if let Some(head) = arrow_head(start, end, item.width) {
                coverage.add_capsule(start, head.notch, half);
                coverage.add_polygon(&head.outline);
                add_polyline(&mut coverage, &head.outline, half, true);
            }
        }
        Tool::Rectangle => {
            let corners = [
                (bounds.left, bounds.top),
                (bounds.right, bounds.top),
                (bounds.right, bounds.bottom),
                (bounds.left, bounds.bottom),
            ];
            add_polyline(&mut coverage, &corners, half, true);
        }
        Tool::Ellipse => add_polyline(&mut coverage, &ellipse_points(bounds), half, true),
        Tool::Step => {
            let center = bounds.center();
            let radius = bounds.width().max(bounds.height()) / 2.;
            coverage.add_capsule(center, center, radius);
        }
        Tool::Highlight => {
            color = item.highlight_color();
            coverage.add_polygon(&[
                (bounds.left, bounds.top),
                (bounds.right, bounds.top),
                (bounds.right, bounds.bottom),
                (bounds.left, bounds.bottom),
            ]);
        }
        _ => return,
    }
    coverage.blend(&mut raster, color);
    if item.tool == Tool::Step {
        if let Some(mask) = item.step_mask() {
            let center = bounds.center();
            let x = (center.0 - mask.width as f32 / 2.).round() as i32;
            let y = (center.1 - mask.height as f32 / 2.).round() as i32;
            let ink = item.step_ink();
            raster_ops::blend_mask(&mut raster, x, y, &mask.coverage, mask.width, ink);
        }
    }
}

fn add_polyline(coverage: &mut Coverage, points: &[Pt], half: f32, closed: bool) {
    if let [point] = points {
        coverage.add_capsule(*point, *point, half);
    }
    for pair in points.windows(2) {
        coverage.add_capsule(pair[0], pair[1], half);
    }
    if let (true, Some(first), Some(last)) = (closed, points.first(), points.last()) {
        coverage.add_capsule(*last, *first, half);
    }
}

/// Parse `#rrggbb` into opaque RGBA.
pub fn parse_hex(text: &str) -> Option<[u8; 4]> {
    let hex = text.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let value = u32::from_str_radix(hex, 16).ok()?;
    Some([(value >> 16) as u8, (value >> 8) as u8, value as u8, 255])
}

pub fn to_hex(color: [u8; 4]) -> String {
    format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: [u8; 4] = [200, 0, 0, 255];

    fn white(width: u32, height: u32) -> ShotImage {
        ShotImage {
            width,
            height,
            rgba: vec![255; (width * height * 4) as usize],
        }
    }

    fn mark(tool: Tool, a: Pt, b: Pt) -> Annotation {
        Annotation::new(tool, vec![a, b], RED)
    }

    #[test]
    fn rectangle_paints_its_outline_only() {
        let mut doc = Document::new(white(60, 60));
        doc.draft = Some(mark(Tool::Rectangle, (10., 10.), (50., 50.)));
        assert!(doc.commit_draft());
        let image = doc.render();
        assert_eq!(image.pixel(30, 10), Some(RED));
        assert_eq!(image.pixel(30, 30), Some([255; 4]));
    }

    #[test]
    fn tiny_drags_are_dropped() {
        let mut doc = Document::new(white(20, 20));
        doc.draft = Some(mark(Tool::Line, (5., 5.), (6., 6.)));
        assert!(!doc.commit_draft());
        assert!(!doc.can_undo());
    }

    #[test]
    fn undo_and_redo_restore_marks_and_base() {
        let mut doc = Document::new(white(40, 40));
        doc.insert(vec![mark(Tool::Line, (5., 5.), (30., 5.))]);
        assert!(doc.crop(IRect::new(0, 0, 20, 20)));
        assert_eq!(doc.size(), (20, 20));
        assert!(doc.undo());
        assert_eq!((doc.size(), doc.annotations.len()), ((40, 40), 1));
        assert!(doc.redo());
        assert_eq!((doc.size(), doc.annotations.len()), ((20, 20), 0));
    }

    #[test]
    fn crop_outside_the_image_adds_white() {
        let mut image = white(10, 10);
        image.rgba.chunks_exact_mut(4).for_each(|px| px[0] = 0);
        let mut doc = Document::new(image);
        assert!(doc.crop(IRect::new(-5, 0, 10, 10)));
        assert_eq!(doc.base().pixel(0, 0), Some([255; 4]));
        assert_eq!(doc.base().pixel(5, 0), Some([0, 255, 255, 255]));
    }

    #[test]
    fn stack_order_moves_keep_the_selection() {
        let mut doc = Document::new(white(40, 40));
        let tools = [Tool::Line, Tool::Arrow, Tool::Ellipse];
        doc.insert(tools.map(|tool| mark(tool, (1., 1.), (9., 9.))).to_vec());
        assert_eq!(doc.reorder_step(&[0], true), Some(vec![1]));
        assert_eq!(doc.annotations[1].tool, Tool::Line);
        assert_eq!(doc.move_block(&[0], true), Some(vec![2]));
        assert_eq!(doc.annotations[2].tool, Tool::Arrow);
        assert_eq!(doc.move_block(&[2], true), None);
    }

    #[test]
    fn effect_picks_up_marks_below_it() {
        let mut doc = Document::new(white(80, 80));
        doc.insert(vec![
            mark(Tool::Eraser, (20., 20.), (40., 40.)),
            mark(Tool::Pixelate, (10., 10.), (50., 50.)),
        ]);
        let full = doc.render();
        let rect = IRect::new(10, 10, 50, 50);
        let under = marks_under(&doc.annotations[..1], rect);
        let patch = effect_patch(Tool::Pixelate, doc.base(), &under, rect, false).unwrap();
        assert_eq!(patch.pixel(5, 5), full.pixel(15, 15));
        assert_ne!(full.pixel(25, 25), Some(RED));
        assert_eq!(doc.color_at((15., 15.)), full.pixel(15, 15).unwrap());
    }

    #[test]
    fn shift_makes_squares_and_right_angles() {
        let end = constrain_end(Tool::Rectangle, (0., 0.), (30., -12.), true);
        assert_eq!(end, (12., -12.));
        let end = constrain_end(Tool::Arrow, (0., 0.), (40., 3.), true);
        assert_eq!(end.1, 0.);
        assert_eq!(
            constrain_end(Tool::Line, (0., 0.), (40., 3.), false),
            (40., 3.)
        );
    }

    #[test]
    fn steps_count_up_and_share_a_radius() {
        let mut doc = Document::new(white(200, 200));
        assert_eq!(doc.next_step(), 1);
        let mut items = Vec::new();
        for (number, center) in [(1, (40., 40.)), (4, (120., 120.))] {
            let mut step = Annotation::new(Tool::Step, step_square(center, 18.), RED);
            step.text = number.to_string();
            items.push(step);
        }
        doc.insert(items);
        assert_eq!(doc.next_step(), 5);
        doc.annotations[0].points = step_square((40., 40.), 30.);
        doc.share_step_radius(0);
        assert_eq!(doc.annotations[1].bounds().width(), 60.);
    }

    #[test]
    fn resize_only_shrinks() {
        let mut doc = Document::new(white(40, 20));
        assert!(!doc.resize(80, 40));
        assert!(doc.resize(20, 10));
        assert_eq!(doc.size(), (20, 10));
    }

    #[test]
    fn hex_round_trip() {
        assert_eq!(parse_hex("#de2b26"), Some([0xDE, 0x2B, 0x26, 255]));
        assert_eq!(to_hex([0xDE, 0x2B, 0x26, 255]), "#de2b26");
    }
}
