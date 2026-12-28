//! Interactive screenshot canvas: drawing, editing, cropping, and zooming.
//!
//! Port of Python `preview_canvas.py`. One canvas belongs to one tab.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::input::{InputEvent, Textarea, TextareaState};
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::theme::Theme;
use gpui_kit::component::Sizable as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use hsk_win::text_tile::{self, TextAlignment};

use super::annotate::{
    constrain_end, step_square, Annotation, Document, FRect, Pt, TextStyle, Tool, STEP_RADIUS,
};
use super::canvas_paint::{build_scene, paint_scene, to_hsla, SceneState, TileCache, View};
use super::edit::{
    apply_edit, collect_guides, hit_test_topmost, snap_edit, snap_end, snap_point, Grip, Guides,
    MOVE,
};
use super::geometry::{
    edge_guides, hit_test_handle, snap_to_edges, transform_rect, Handle, IRect, MIN_SELECTION,
};
use super::raster::ShotImage;

const ZOOM_STEP: f32 = 1.15;
const MIN_ZOOM: f32 = 0.25;
const MAX_ZOOM: f32 = 16.;
const DRAG_THRESHOLD: f32 = 4.;
const PASTE_OFFSET: f32 = 10.;
const CROP_SNAP: i32 = 8;
const CROP_ZONE: i32 = 8;
/// Frame and padding around the text being edited.
const EDITOR_PAD: f32 = 3.;
/// Side padding of an extra small `Textarea`.
const FIELD_PAD: f32 = 4.;
/// Space the text input keeps free for the caret at the end of a line, plus one
/// pixel for rounding.
const FIELD_CARET: f32 = 11.;

/// Marks copied with Ctrl+C, shared by every tab.
#[derive(Default)]
struct MarkClipboard(Vec<Annotation>);

impl Global for MarkClipboard {}

pub enum CanvasEvent {
    /// The document changed; the text describes it in the status line.
    Changed(SharedString),
    Status(SharedString),
    /// The color under the eyedropper.
    Hovered(Option<[u8; 4]>),
    Picked([u8; 4]),
    /// A label editor opened or closed.
    TextEditing(bool),
    CopyText,
    SnapToggled(bool),
    /// Crop mode ended.
    CropClosed,
}

/// Commands shared by shortcuts and the context menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Undo,
    Redo,
    Delete,
    DeleteAll,
    Flatten,
    Cut,
    Copy,
    Paste,
    Duplicate,
    CopyText,
    ToggleSnap,
    BringToFront,
    BringForward,
    SendBackward,
    SendToBack,
    OriginalSize,
    Fit,
    Expand,
    ZoomIn,
    ZoomOut,
}

enum Drag {
    None,
    Pan {
        press: Pt,
        offset: Pt,
    },
    Draw {
        start: Pt,
        current: Pt,
        color: [u8; 4],
    },
    Edit {
        grip: Grip,
        press: Pt,
        current: Pt,
        /// The dragged mark first, then the rest of a moved group.
        originals: Vec<(usize, Annotation)>,
        saved: bool,
    },
    CropGrip {
        handle: Handle,
        press: (i32, i32),
        start: IRect,
    },
    CropNew {
        origin: (i32, i32),
        current: (i32, i32),
        moved: bool,
    },
}

struct TextEditor {
    state: Entity<TextareaState>,
    /// Edited label, or `None` for a new one.
    index: Option<usize>,
    rect: FRect,
    _changes: Subscription,
}

pub struct Canvas {
    doc: Document,
    tool: Tool,
    color: [u8; 4],
    style: TextStyle,
    snap: bool,
    zoom: f32,
    offset: Pt,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    /// Selected marks; the last one is the primary.
    selection: Vec<usize>,
    drag: Drag,
    guide: (Option<f32>, Option<f32>),
    crop: Option<IRect>,
    hover: Option<(Pt, [u8; 4])>,
    /// Flattened pixels for the eyedropper.
    sample: Option<ShotImage>,
    editor: Option<TextEditor>,
    tiles: TileCache,
    cursor: CursorStyle,
    /// Keyboard focus of the window, taken back from a text editor.
    root_focus: FocusHandle,
}

impl EventEmitter<CanvasEvent> for Canvas {}

impl Canvas {
    pub fn new(image: ShotImage, root_focus: FocusHandle) -> Self {
        Self {
            doc: Document::new(image),
            tool: Tool::Select,
            color: [0xDE, 0x2B, 0x26, 255],
            style: TextStyle::default(),
            snap: true,
            zoom: 1.,
            offset: (0., 0.),
            bounds: Rc::new(Cell::new(Bounds::default())),
            selection: Vec::new(),
            drag: Drag::None,
            guide: (None, None),
            crop: None,
            hover: None,
            sample: None,
            editor: None,
            tiles: TileCache::default(),
            cursor: CursorStyle::Arrow,
            root_focus,
        }
    }

    pub fn tool(&self) -> Tool {
        self.tool
    }

    pub fn size(&self) -> (u32, u32) {
        self.doc.size()
    }

    pub fn can_undo(&self) -> bool {
        self.doc.can_undo()
    }

    pub fn is_text_editing(&self) -> bool {
        self.editor.is_some()
    }

    /// Whether a crop frame waits for OK.
    pub fn crop_pending(&self) -> bool {
        self.crop.is_some() && !matches!(self.drag, Drag::CropNew { .. })
    }

    pub fn text_style(&self) -> (TextStyle, [u8; 4]) {
        (self.style.clone(), self.color)
    }

    /// Screenshot with every mark painted.
    pub fn render_image(&self) -> ShotImage {
        self.doc.render()
    }

    pub fn set_color(&mut self, color: [u8; 4], cx: &mut Context<Self>) {
        self.color = color;
        cx.notify();
    }

    /// Style of new labels and of the one being edited.
    pub fn set_text_style(&mut self, style: TextStyle, cx: &mut Context<Self>) {
        self.style = style;
        self.grow_editor(cx);
        cx.notify();
    }

    pub fn set_snap(&mut self, on: bool) {
        self.snap = on;
        self.guide = (None, None);
    }

    pub fn set_tool(&mut self, tool: Tool, cx: &mut Context<Self>) {
        if tool != Tool::Text {
            self.commit_text(cx);
        }
        let was_crop = self.tool == Tool::Crop;
        self.tool = tool;
        self.stop_drag();
        self.hover = None;
        if matches!(tool, Tool::Crop | Tool::Eyedropper) {
            self.selection.clear();
        }
        if tool == Tool::Crop {
            if !was_crop {
                let (width, height) = self.doc.size();
                self.crop = Some(IRect::from_size(0, 0, width as i32, height as i32));
            }
        } else {
            self.crop = None;
            if was_crop {
                cx.emit(CanvasEvent::CropClosed);
            }
        }
        self.cursor = self.tool_cursor();
        cx.notify();
    }

    fn tool_cursor(&self) -> CursorStyle {
        match self.tool {
            Tool::Select => CursorStyle::Arrow,
            Tool::Text => CursorStyle::IBeam,
            Tool::Crop if self.crop.is_some() => CursorStyle::Arrow,
            _ => CursorStyle::Crosshair,
        }
    }

    /// Drop the running drag together with its draft.
    fn stop_drag(&mut self) {
        self.drag = Drag::None;
        self.doc.draft = None;
        self.guide = (None, None);
    }

    fn changed(&mut self, status: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.sample = None;
        cx.emit(CanvasEvent::Changed(status.into()));
        cx.notify();
    }

    fn drawn(&mut self, cx: &mut Context<Self>) {
        let count = self.doc.annotations.len();
        self.changed(
            format!("Annotations: {count} · Delete removes · Ctrl+Z undo"),
            cx,
        );
    }

    // View

    fn canvas_size(&self) -> (f32, f32) {
        let size = self.bounds.get().size;
        (
            f32::from(size.width).max(1.),
            f32::from(size.height).max(1.),
        )
    }

    /// Largest scale that shows the whole image.
    fn full_scale(&self) -> f32 {
        let (canvas_w, canvas_h) = self.canvas_size();
        let (width, height) = self.doc.size();
        (canvas_w / width.max(1) as f32).min(canvas_h / height.max(1) as f32)
    }

    fn view(&self) -> View {
        view_in(self.bounds.get(), self.doc.size(), self.zoom, self.offset)
    }

    fn image_frame(&self) -> FRect {
        self.view().rect(self.doc.image_rect())
    }

    fn viewport(&self) -> FRect {
        let bounds = self.bounds.get();
        let (left, top) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
        let (width, height) = self.canvas_size();
        FRect::new(left, top, left + width, top + height)
    }

    fn size_changed(&self) -> bool {
        (self.zoom - 1.).abs() > 1e-4
    }

    fn fit_zoom(&self) -> f32 {
        self.full_scale().max(1.).clamp(MIN_ZOOM, MAX_ZOOM)
    }

    /// Return to the opening view.
    pub fn reset_view(&mut self, cx: &mut Context<Self>) {
        self.zoom = 1.;
        self.offset = (0., 0.);
        cx.notify();
    }

    fn fit(&mut self, cx: &mut Context<Self>) {
        self.zoom = self.fit_zoom();
        self.offset = (0., 0.);
        cx.notify();
    }

    fn zoom_by(&mut self, factor: f32, anchor: Option<Pt>, cx: &mut Context<Self>) {
        let zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        let ratio = zoom / self.zoom;
        let center = self.viewport().center();
        let anchor = anchor.unwrap_or(center);
        let from_center = (anchor.0 - center.0, anchor.1 - center.1);
        self.offset = (
            from_center.0 - (from_center.0 - self.offset.0) * ratio,
            from_center.1 - (from_center.1 - self.offset.1) * ratio,
        );
        self.zoom = zoom;
        cx.notify();
    }

    fn toggle_opening_view(&mut self, cx: &mut Context<Self>) {
        if self.size_changed() {
            self.reset_view(cx);
        } else if self.fit_zoom() > 1.0001 {
            self.fit(cx);
        }
    }

    /// Move the image into the nine-cell slot of an empty-margin click.
    fn align_to_margin(&mut self, pointer: Pt, cx: &mut Context<Self>) -> bool {
        let (frame, port) = (self.image_frame(), self.viewport());
        let shift = |at: f32, low: f32, size: f32, start: f32, length: f32| {
            let target = if at - low < size / 3. {
                low
            } else if at - low >= size * 2. / 3. {
                low + size - length
            } else {
                low + (size - length) / 2.
            };
            target - start
        };
        let dx = shift(
            pointer.0,
            port.left,
            port.width(),
            frame.left,
            frame.width(),
        );
        let dy = shift(
            pointer.1,
            port.top,
            port.height(),
            frame.top,
            frame.height(),
        );
        if dx.abs() < 0.5 && dy.abs() < 0.5 {
            return false;
        }
        self.offset = (self.offset.0 + dx, self.offset.1 + dy);
        cx.notify();
        true
    }

    /// Image point under the pointer, kept inside the image.
    fn image_point(&self, position: Pt) -> Pt {
        let (width, height) = self.doc.size();
        let point = self.view().to_image(position);
        (
            point.0.clamp(0., width as f32),
            point.1.clamp(0., height as f32),
        )
    }

    fn crop_point(&self, position: Pt) -> (i32, i32) {
        let point = self.view().to_image(position);
        (point.0.round() as i32, point.1.round() as i32)
    }

    // Commands

    /// Run a command. Returns whether anything happened.
    pub fn run(&mut self, command: Command, cx: &mut Context<Self>) -> bool {
        let status = |text: &'static str| CanvasEvent::Status(text.into());
        match command {
            Command::Undo | Command::Redo => {
                self.commit_text(cx);
                self.stop_drag();
                let undo = command == Command::Undo;
                let done = if undo {
                    self.doc.undo()
                } else {
                    self.doc.redo()
                };
                if !done {
                    let text = if undo {
                        "Nothing to undo"
                    } else {
                        "Nothing to redo"
                    };
                    cx.emit(status(text));
                    return false;
                }
                self.selection.clear();
                if self.tool == Tool::Crop {
                    self.crop = Some(self.doc.image_rect().aligned());
                }
                self.changed(if undo { "Undone" } else { "Redone" }, cx);
            }
            Command::Delete => {
                self.stop_drag();
                if !self.doc.delete(&self.selection) {
                    return false;
                }
                self.selection.clear();
                self.changed("Annotation deleted · Ctrl+Z undo", cx);
            }
            Command::DeleteAll => {
                self.stop_drag();
                if !self.doc.delete_all() {
                    return false;
                }
                self.selection.clear();
                self.changed("All annotations deleted · Ctrl+Z undo", cx);
            }
            Command::Flatten => {
                self.commit_text(cx);
                self.stop_drag();
                if !self.doc.flatten() {
                    return false;
                }
                self.selection.clear();
                self.changed("Flattened · Ctrl+Z undo", cx);
            }
            Command::Copy => {
                if !self.copy_marks(cx) {
                    return false;
                }
                cx.emit(status("Copied · Ctrl+V paste"));
            }
            Command::Cut => {
                if !self.copy_marks(cx) || !self.doc.delete(&self.selection) {
                    return false;
                }
                self.selection.clear();
                self.changed("Cut · Ctrl+V paste", cx);
            }
            Command::Paste => {
                let clipboard = cx.default_global::<MarkClipboard>();
                for item in &mut clipboard.0 {
                    item.translate((PASTE_OFFSET, PASTE_OFFSET));
                }
                let items = clipboard.0.clone();
                return self.insert(items, "Pasted", cx);
            }
            Command::Duplicate => {
                let mut items = self.selected_marks();
                for item in &mut items {
                    item.translate((PASTE_OFFSET, PASTE_OFFSET));
                }
                return self.insert(items, "Duplicated", cx);
            }
            Command::BringToFront => {
                let moved = self.doc.move_block(&self.selection, true);
                return self.reordered(moved, "Brought to front", cx);
            }
            Command::BringForward => {
                let moved = self.doc.reorder_step(&self.selection, true);
                return self.reordered(moved, "Brought forward", cx);
            }
            Command::SendBackward => {
                let moved = self.doc.reorder_step(&self.selection, false);
                return self.reordered(moved, "Sent backward", cx);
            }
            Command::SendToBack => {
                let moved = self.doc.move_block(&self.selection, false);
                return self.reordered(moved, "Sent to back", cx);
            }
            Command::CopyText => cx.emit(CanvasEvent::CopyText),
            Command::ToggleSnap => {
                self.set_snap(!self.snap);
                cx.emit(CanvasEvent::SnapToggled(self.snap));
                cx.notify();
            }
            Command::OriginalSize => self.reset_view(cx),
            Command::Fit => self.fit(cx),
            Command::ZoomIn => self.zoom_by(ZOOM_STEP, None, cx),
            Command::ZoomOut => self.zoom_by(1. / ZOOM_STEP, None, cx),
            Command::Expand => {
                self.commit_text(cx);
                self.stop_drag();
                let image = self.doc.image_rect().aligned();
                let shown = self.shown_area();
                let target = IRect::new(
                    shown.left.min(image.left),
                    shown.top.min(image.top),
                    shown.right.max(image.right),
                    shown.bottom.max(image.bottom),
                );
                if target == image || !self.doc.crop(target) {
                    return false;
                }
                self.selection.clear();
                self.fit(cx);
                self.drawn(cx);
            }
        }
        true
    }

    /// Visible part of the canvas in image pixels.
    fn shown_area(&self) -> IRect {
        let (view, port) = (self.view(), self.viewport());
        FRect::from_points(
            view.to_image((port.left, port.top)),
            view.to_image((port.right, port.bottom)),
        )
        .aligned()
    }

    fn selected_marks(&self) -> Vec<Annotation> {
        let mut indices = self.selection.clone();
        indices.sort_unstable();
        indices
            .into_iter()
            .filter_map(|index| self.doc.annotations.get(index).cloned())
            .collect()
    }

    fn copy_marks(&mut self, cx: &mut Context<Self>) -> bool {
        let items = self.selected_marks();
        if items.is_empty() {
            return false;
        }
        cx.default_global::<MarkClipboard>().0 = items;
        true
    }

    fn insert(
        &mut self,
        items: Vec<Annotation>,
        status: &'static str,
        cx: &mut Context<Self>,
    ) -> bool {
        if items.is_empty() {
            return false;
        }
        self.stop_drag();
        self.selection = self.doc.insert(items);
        self.changed(status, cx);
        true
    }

    fn reordered(
        &mut self,
        moved: Option<Vec<usize>>,
        status: &'static str,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(selection) = moved else {
            return false;
        };
        self.stop_drag();
        self.selection = selection;
        self.changed(status, cx);
        true
    }

    /// Scale the screenshot down and return to the opening view.
    pub fn resize(&mut self, width: u32, height: u32, cx: &mut Context<Self>) -> bool {
        self.commit_text(cx);
        self.stop_drag();
        if !self.doc.resize(width, height) {
            cx.emit(CanvasEvent::Status("Size unchanged".into()));
            return false;
        }
        self.selection.clear();
        self.reset_view(cx);
        self.changed(format!("Reduced to {width} x {height}"), cx);
        true
    }

    pub fn clear_selection(&mut self, cx: &mut Context<Self>) -> bool {
        if self.selection.is_empty() {
            return false;
        }
        self.stop_drag();
        self.selection.clear();
        cx.notify();
        true
    }

    // Crop

    pub fn cancel_crop(&mut self, cx: &mut Context<Self>) {
        self.set_tool(Tool::Select, cx);
        cx.emit(CanvasEvent::Status("Crop cancelled".into()));
    }

    pub fn confirm_crop(&mut self, cx: &mut Context<Self>) {
        if !self.crop_pending() {
            return;
        }
        let Some(rect) = self.crop else {
            return;
        };
        let unchanged = rect == self.doc.image_rect().aligned();
        let applied = !unchanged && self.doc.crop(rect);
        self.set_tool(Tool::Select, cx);
        if applied {
            self.changed("Crop applied", cx);
        } else {
            cx.emit(CanvasEvent::Status("Crop applied".into()));
        }
    }

    /// The frame may leave the image, but not without limit.
    fn crop_bounds(&self) -> IRect {
        let (width, height) = self.doc.size();
        let (width, height) = (width as i32, height as i32);
        IRect::from_size(0, 0, width, height).inflated(width.max(height).max(256) * 8)
    }

    fn snap_crop(&self, rect: IRect, handle: Option<Handle>, alt: bool) -> IRect {
        let bounds = self.crop_bounds();
        if !self.snap || alt {
            return rect.intersected(bounds);
        }
        let (xs, ys) = edge_guides(&[], self.doc.image_rect().aligned());
        if let Some(handle) = handle {
            return snap_to_edges(rect, handle, &xs, &ys, CROP_SNAP, bounds);
        }
        let first = snap_to_edges(rect, Handle::NW, &xs, &ys, CROP_SNAP, bounds);
        snap_to_edges(first, Handle::SE, &xs, &ys, CROP_SNAP, bounds)
    }

    fn crop_press(&mut self, position: Pt) {
        let point = self.crop_point(position);
        if let Some(rect) = self.crop {
            if let Some(handle) = hit_test_handle(rect, point, self.crop_zone()) {
                self.drag = Drag::CropGrip {
                    handle,
                    press: point,
                    start: rect,
                };
                return;
            }
        }
        self.crop = None;
        self.drag = Drag::CropNew {
            origin: point,
            current: point,
            moved: false,
        };
    }

    /// Reach of a crop handle in image pixels.
    fn crop_zone(&self) -> i32 {
        ((CROP_ZONE as f32 / self.view().scale).round() as i32).max(CROP_ZONE)
    }

    fn crop_move(&mut self, position: Pt, alt: bool) {
        let point = self.crop_point(position);
        match &mut self.drag {
            Drag::CropGrip {
                handle,
                press,
                start,
            } => {
                let (handle, start) = (*handle, *start);
                let delta = (point.0 - press.0, point.1 - press.1);
                let rect = transform_rect(start, handle, delta, self.crop_bounds());
                self.crop = Some(self.snap_crop(rect, Some(handle), alt));
            }
            Drag::CropNew {
                origin,
                current,
                moved,
            } => {
                *current = point;
                let far = |a: i32, b: i32| (a - b).abs() as f32 >= DRAG_THRESHOLD;
                *moved |= far(point.0, origin.0) || far(point.1, origin.1);
                if *moved {
                    let rect = IRect::from_points(*origin, point);
                    self.crop = Some(self.snap_crop(rect, None, alt));
                }
            }
            _ => {
                let zone = self.crop_zone();
                let handle = self
                    .crop
                    .and_then(|rect| hit_test_handle(rect, point, zone));
                self.cursor = handle.map_or(CursorStyle::Crosshair, handle_cursor);
            }
        }
    }

    fn crop_release(&mut self) {
        let valid = |rect: &IRect| rect.width() >= MIN_SELECTION && rect.height() >= MIN_SELECTION;
        self.crop = self.crop.filter(valid);
        self.drag = Drag::None;
    }

    // Text

    /// Open the editor for a new label at `at`.
    fn new_text(&mut self, at: Pt, window: &mut Window, cx: &mut Context<Self>) {
        let (char_w, line_h) = text_tile::font_metrics(&self.style.font());
        let width = (char_w * 14.).max(140.);
        let height = (line_h * 2.8).max(48.);
        let rect = FRect::new(at.0, at.1, at.0 + width, at.1 + height);
        self.open_editor(None, "", rect, window, cx);
    }

    fn edit_text(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.commit_text(cx);
        let Some(item) = self.doc.annotations.get(index).cloned() else {
            return;
        };
        self.stop_drag();
        self.selection = vec![index];
        self.style = item.style.clone();
        self.color = item.color;
        self.open_editor(Some(index), &item.text, item.bounds(), window, cx);
    }

    fn open_editor(
        &mut self,
        index: Option<usize>,
        text: &str,
        rect: FRect,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = text.to_string();
        let state = cx.new(|cx| TextareaState::new(window, cx).default_value(text));
        let changes = cx.subscribe(&state, |this, _, event: &InputEvent, cx| match event {
            InputEvent::Change => this.grow_editor(cx),
            InputEvent::PressEnter {
                secondary: true, ..
            } => {
                this.commit_text(cx);
            }
            _ => {}
        });
        state.update(cx, |state, cx| state.focus(window, cx));
        self.editor = Some(TextEditor {
            state,
            index,
            rect,
            _changes: changes,
        });
        cx.emit(CanvasEvent::TextEditing(true));
        cx.notify();
    }

    /// Make the text box as tall as its text.
    fn grow_editor(&mut self, cx: &mut Context<Self>) {
        let font = self.style.font();
        let Some(editor) = self.editor.as_mut() else {
            return;
        };
        let text = editor.state.read(cx).value();
        let width = editor.rect.width().round().max(1.) as u32;
        let height = text_tile::wrapped_text_height(&text, &font, width) as f32;
        // One spare line keeps a freshly typed Enter visible.
        let spare = if text.ends_with('\n') {
            text_tile::font_metrics(&font).1
        } else {
            0.
        };
        let needed = editor.rect.top + height + spare;
        editor.rect.bottom = editor.rect.bottom.max(needed);
        cx.notify();
    }

    /// Finish the open label. Empty text removes it.
    pub fn commit_text(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(editor) = self.editor.take() else {
            return false;
        };
        cx.emit(CanvasEvent::TextEditing(false));
        cx.notify();
        let text = editor.state.read(cx).value().to_string();
        let empty = text.trim().is_empty();
        let mut item = Annotation::new(Tool::Text, editor.rect.corners(), self.color);
        item.text = text;
        item.style = self.style.clone();
        match editor.index {
            Some(index) if empty => {
                self.selection.clear();
                if self.doc.delete(&[index]) {
                    self.changed("Annotation deleted · Ctrl+Z undo", cx);
                }
                false
            }
            Some(index) => {
                self.selection = vec![index];
                if self.doc.annotations.get(index) != Some(&item) {
                    self.doc.checkpoint();
                    if let Some(slot) = self.doc.annotations.get_mut(index) {
                        *slot = item;
                    }
                    self.drawn(cx);
                }
                true
            }
            None if empty => false,
            None => {
                self.selection = self.doc.insert(vec![item]);
                self.drawn(cx);
                true
            }
        }
    }

    pub fn cancel_text(&mut self, cx: &mut Context<Self>) -> bool {
        if self.editor.take().is_none() {
            return false;
        }
        cx.emit(CanvasEvent::TextEditing(false));
        cx.notify();
        true
    }

    // Pointer

    fn hit(&self, point: Pt, prefer: Tool) -> Option<(usize, Grip)> {
        hit_test_topmost(
            &self.doc.annotations,
            point,
            self.view().handle_size(),
            prefer,
            self.selection.last().copied(),
        )
    }

    fn guides(&self, exclude: &[usize]) -> Guides {
        collect_guides(&self.doc.annotations, exclude, self.doc.image_rect())
    }

    fn press(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let position = pt(event.position);
        let modifiers = event.modifiers;
        let pan = event.button == MouseButton::Middle || modifiers.control;
        if !matches!(self.drag, Drag::None) {
            return;
        }
        window.focus(&self.root_focus, cx);
        // The window root would take the focus back from a text editor opened below.
        window.prevent_default();
        cx.notify();
        if pan {
            self.commit_text(cx);
            self.stop_drag();
            self.drag = Drag::Pan {
                press: position,
                offset: self.offset,
            };
            self.cursor = CursorStyle::ClosedHand;
            return;
        }
        if event.click_count == 2 && self.double_click(position, window, cx) {
            return;
        }
        match self.tool {
            Tool::Crop => return self.crop_press(position),
            Tool::Eyedropper => {
                if let Some(color) = self.color_under(position) {
                    cx.emit(CanvasEvent::Picked(color));
                }
                return;
            }
            _ => {}
        }
        self.commit_text(cx);
        let point = self.image_point(position);
        if matches!(self.tool, Tool::Select | Tool::Text) && self.begin_edit(point, modifiers.shift)
        {
            return;
        }
        if self.tool == Tool::Select {
            if !modifiers.shift {
                self.selection.clear();
            }
            return;
        }
        self.selection.clear();
        let start = if self.snap && !modifiers.alt {
            let (point, x, y) = snap_point(point, &self.guides(&[]), true, true);
            self.guide = (x, y);
            point
        } else {
            point
        };
        if self.tool == Tool::Text {
            self.guide = (None, None);
            self.new_text(start, window, cx);
            return;
        }
        let color = if self.tool == Tool::Eraser {
            self.doc.color_at(point)
        } else {
            self.color
        };
        self.drag = Drag::Draw {
            start,
            current: start,
            color,
        };
        if self.tool == Tool::Pen {
            self.begin_draft(start, vec![start], color);
        }
    }

    fn double_click(&mut self, position: Pt, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if matches!(self.tool, Tool::Crop | Tool::Eyedropper) {
            return false;
        }
        let outside = !self.image_frame().contains(position);
        if !outside {
            let point = self.image_point(position);
            if let Some((index, _)) = self.hit(point, Tool::Text) {
                if self.doc.annotations[index].tool == Tool::Text {
                    self.edit_text(index, window, cx);
                    return true;
                }
            }
        }
        if self.tool != Tool::Select || self.editor.is_some() {
            return false;
        }
        if !(outside && self.align_to_margin(position, cx)) {
            self.toggle_opening_view(cx);
        }
        true
    }

    /// Grab the mark under `point`. Shift only toggles its selection.
    fn begin_edit(&mut self, point: Pt, shift: bool) -> bool {
        let Some((index, grip)) = self.hit(point, self.tool) else {
            return false;
        };
        let was_selected = self.selection.contains(&index);
        if shift {
            self.selection.retain(|item| *item != index);
            if !was_selected {
                self.selection.push(index);
            }
            return true;
        }
        if grip == MOVE && was_selected {
            self.selection.retain(|item| *item != index);
            self.selection.push(index);
        } else {
            self.selection = vec![index];
        }
        let originals = self
            .selection
            .iter()
            .rev()
            .map(|index| (*index, self.doc.annotations[*index].clone()))
            .collect();
        self.drag = Drag::Edit {
            grip,
            press: point,
            current: point,
            originals,
            saved: false,
        };
        true
    }

    fn begin_draft(&mut self, start: Pt, points: Vec<Pt>, color: [u8; 4]) {
        let mut draft = Annotation::new(self.tool, points, color);
        if self.tool == Tool::Step {
            draft.points = step_square(start, STEP_RADIUS);
            draft.text = self.doc.next_step().to_string();
        }
        self.doc.draft = Some(draft);
    }

    fn pointer_move(&mut self, event: &MouseMoveEvent, hovered: bool, cx: &mut Context<Self>) {
        let position = pt(event.position);
        let modifiers = event.modifiers;
        if !matches!(self.drag, Drag::None) && event.pressed_button.is_none() {
            // The button was released where this window could not see it.
            self.release(position, modifiers, cx);
            return;
        }
        match &mut self.drag {
            Drag::Pan { press, offset } => {
                self.offset = (
                    offset.0 + position.0 - press.0,
                    offset.1 + position.1 - press.1,
                );
            }
            Drag::Draw { .. } | Drag::Edit { .. } => {
                let point = self.image_point(position);
                self.drag_to(point, modifiers);
            }
            Drag::CropGrip { .. } | Drag::CropNew { .. } => self.crop_move(position, modifiers.alt),
            Drag::None if hovered => {
                let before = self.cursor;
                self.hover_at(position, cx);
                if before == self.cursor && self.hover.is_none() {
                    return;
                }
            }
            Drag::None => {
                if self.hover.take().is_none() {
                    return;
                }
                cx.emit(CanvasEvent::Hovered(None));
            }
        }
        cx.notify();
    }

    fn hover_at(&mut self, position: Pt, cx: &mut Context<Self>) {
        match self.tool {
            Tool::Crop => self.crop_move(position, false),
            Tool::Eyedropper => {
                let color = self.color_under(position);
                self.hover = color.map(|color| (position, color));
                cx.emit(CanvasEvent::Hovered(color));
            }
            Tool::Select | Tool::Text => {
                let hit = self.hit(self.image_point(position), self.tool);
                self.cursor = hit.map_or_else(|| self.tool_cursor(), |(_, grip)| grip_cursor(grip));
            }
            _ => {}
        }
    }

    fn color_under(&mut self, position: Pt) -> Option<[u8; 4]> {
        if !self.image_frame().contains(position) {
            return None;
        }
        let point = self.image_point(position);
        let (width, height) = self.doc.size();
        let image = self.sample.get_or_insert_with(|| self.doc.render());
        image.pixel(
            (point.0 as i32).min(width as i32 - 1),
            (point.1 as i32).min(height as i32 - 1),
        )
    }

    /// Shift or Alt changed while the pointer stands still.
    pub fn modifiers_changed(&mut self, modifiers: Modifiers, cx: &mut Context<Self>) {
        let point = match &self.drag {
            Drag::Draw { current, .. } if self.doc.draft.is_some() => *current,
            Drag::Edit {
                current,
                saved: true,
                ..
            } => *current,
            _ => return,
        };
        if self.tool != Tool::Pen || matches!(self.drag, Drag::Edit { .. }) {
            self.drag_to(point, modifiers);
            cx.notify();
        }
    }

    fn drag_to(&mut self, point: Pt, modifiers: Modifiers) {
        let snap = self.snap && !modifiers.alt;
        match &mut self.drag {
            Drag::Draw {
                start,
                current,
                color,
            } => {
                *current = point;
                let (start, color) = (*start, *color);
                self.draw_to(start, point, color, modifiers.shift, snap);
            }
            Drag::Edit { current, .. } => {
                *current = point;
                self.edit_to(modifiers.shift, snap);
            }
            _ => {}
        }
    }

    fn draw_to(&mut self, start: Pt, point: Pt, color: [u8; 4], shift: bool, snap: bool) {
        if self.doc.draft.is_none() {
            let far = |a: f32, b: f32| (a - b).abs() >= DRAG_THRESHOLD;
            if !far(point.0, start.0) && !far(point.1, start.1) {
                return;
            }
            self.begin_draft(start, vec![start, point], color);
        }
        let tool = self.tool;
        let end = if tool == Tool::Pen || tool == Tool::Step {
            self.guide = (None, None);
            point
        } else {
            let end = constrain_end(tool, start, point, shift);
            if snap {
                let (end, x, y) = snap_end(tool, start, end, &self.guides(&[]), shift);
                self.guide = (x, y);
                end
            } else {
                self.guide = (None, None);
                end
            }
        };
        let Some(draft) = self.doc.draft.as_mut() else {
            return;
        };
        match tool {
            Tool::Pen => {
                if draft.end() != end {
                    draft.points.push(end);
                }
            }
            Tool::Step => {
                let radius = (end.0 - start.0).hypot(end.1 - start.1);
                draft.points = step_square(start, radius);
            }
            _ => draft.points = vec![start, end],
        }
    }

    fn edit_to(&mut self, shift: bool, snap: bool) {
        let Drag::Edit {
            grip,
            press,
            current,
            originals,
            saved,
        } = &mut self.drag
        else {
            return;
        };
        let Some((index, original)) = originals.first() else {
            return;
        };
        if *index >= self.doc.annotations.len() {
            return;
        }
        if !*saved {
            if current == press {
                return;
            }
            self.doc.checkpoint();
            *saved = true;
        }
        let mut item = original.clone();
        item.points = apply_edit(original, *grip, *press, *current, shift);
        self.guide = (None, None);
        if snap {
            let exclude: Vec<usize> = if *grip == MOVE {
                originals.iter().map(|(index, _)| *index).collect()
            } else {
                vec![*index]
            };
            let image = self.doc.image_rect();
            let guides = collect_guides(&self.doc.annotations, &exclude, image);
            let snapped = snap_edit(&item, *grip, &guides, shift);
            self.guide = (snapped.x, snapped.y);
            item.points = snapped.points;
        }
        if *grip == MOVE {
            let (from, to) = (original.start(), item.start());
            let delta = (to.0 - from.0, to.1 - from.1);
            for (other, original) in &originals[1..] {
                if let Some(slot) = self.doc.annotations.get_mut(*other) {
                    *slot = original.clone();
                    slot.translate(delta);
                }
            }
        }
        let shares_radius = item.tool == Tool::Step && *grip != MOVE;
        let index = *index;
        self.doc.annotations[index] = item;
        if shares_radius {
            self.doc.share_step_radius(index);
        }
    }

    fn release(&mut self, position: Pt, modifiers: Modifiers, cx: &mut Context<Self>) {
        match &self.drag {
            Drag::None => return,
            Drag::Pan { .. } => {
                self.drag = Drag::None;
                self.cursor = self.tool_cursor();
            }
            Drag::CropGrip { .. } | Drag::CropNew { .. } => {
                self.crop_release();
                self.crop_move(position, false);
            }
            Drag::Edit { saved, .. } => {
                let saved = *saved;
                self.drag = Drag::None;
                self.guide = (None, None);
                if saved {
                    self.drawn(cx);
                }
            }
            Drag::Draw { start, color, .. } => {
                let (start, color) = (*start, *color);
                if self.doc.draft.is_some() {
                    let point = self.image_point(position);
                    self.drag_to(point, modifiers);
                } else if self.tool == Tool::Step {
                    self.begin_draft(start, Vec::new(), color);
                }
                self.drag = Drag::None;
                self.guide = (None, None);
                if self.doc.commit_draft() {
                    self.drawn(cx);
                }
            }
        }
        cx.notify();
    }

    fn wheel(&mut self, event: &ScrollEvent, cx: &mut Context<Self>) {
        if !event.modifiers.control {
            return;
        }
        let up = match event.delta {
            ScrollDelta::Pixels(delta) => f32::from(delta.y),
            ScrollDelta::Lines(delta) => delta.y,
        };
        if up != 0. {
            let factor = if up > 0. { ZOOM_STEP } else { 1. / ZOOM_STEP };
            self.zoom_by(factor, Some(pt(event.position)), cx);
        }
    }

    /// Select the mark under a right click.
    fn menu_press(&mut self, position: Pt, cx: &mut Context<Self>) {
        self.commit_text(cx);
        let hit = self.hit(self.image_point(position), self.tool);
        if let Some((index, _)) = hit {
            if !self.selection.contains(&index) {
                self.selection = vec![index];
            }
        }
        cx.notify();
    }

    fn menu(&self, menu: PopupMenu, view: &Entity<Self>, cx: &App) -> PopupMenu {
        let marks = !self.doc.annotations.is_empty();
        let selected = !self.selection.is_empty();
        let count = self.doc.annotations.len();
        let mut order = self.selection.clone();
        order.sort_unstable();
        let front: Vec<usize> = (count.saturating_sub(order.len())..count).collect();
        let back: Vec<usize> = (0..order.len()).collect();
        let raise = selected && order != front;
        let lower = selected && order != back;
        let clipboard = cx
            .try_global::<MarkClipboard>()
            .is_some_and(|clipboard| !clipboard.0.is_empty());
        let shown = self.shown_area();
        let expand = !self.doc.image_rect().aligned().contains_rect(shown);
        let item = |label: &'static str, icon: LucideIcon, command: Command, enabled: bool| {
            let view = view.clone();
            PopupMenuItem::new(label)
                .icon(crate::app_menu::menu_icon(icon))
                .disabled(!enabled)
                .on_click(move |_, _, cx| {
                    view.update(cx, |canvas, cx| {
                        canvas.run(command, cx);
                    });
                })
        };
        menu.item(item(
            "Undo",
            LucideIcon::Undo2,
            Command::Undo,
            self.doc.can_undo(),
        ))
        .item(item(
            "Redo",
            LucideIcon::Redo2,
            Command::Redo,
            self.doc.can_redo(),
        ))
        .separator()
        .item(item("Delete", LucideIcon::Trash, Command::Delete, selected))
        .item(item(
            "Delete all",
            LucideIcon::Broom,
            Command::DeleteAll,
            marks,
        ))
        .item(item("Flatten", LucideIcon::Layers, Command::Flatten, marks))
        .separator()
        .item(item("Cut", LucideIcon::Scissors, Command::Cut, selected))
        .item(item(
            "Copy",
            LucideIcon::ClipboardCopy,
            Command::Copy,
            selected,
        ))
        .item(item(
            "Paste",
            LucideIcon::ClipboardPaste,
            Command::Paste,
            clipboard,
        ))
        .item(item(
            "Duplicate",
            LucideIcon::CopyPlus,
            Command::Duplicate,
            selected,
        ))
        .separator()
        .item(item(
            "Copy text from image",
            LucideIcon::Sparkles,
            Command::CopyText,
            true,
        ))
        .item(
            item(
                "Snap to edges",
                LucideIcon::Magnet,
                Command::ToggleSnap,
                true,
            )
            .checked(self.snap),
        )
        .separator()
        .item(item(
            "Bring to front",
            LucideIcon::BringToFront,
            Command::BringToFront,
            raise,
        ))
        .item(item(
            "Bring forward",
            LucideIcon::ArrowUp,
            Command::BringForward,
            raise,
        ))
        .item(item(
            "Send backward",
            LucideIcon::ArrowDown,
            Command::SendBackward,
            lower,
        ))
        .item(item(
            "Send to back",
            LucideIcon::SendToBack,
            Command::SendToBack,
            lower,
        ))
        .separator()
        .when(self.size_changed(), |menu| {
            menu.item(item(
                "Original size",
                LucideIcon::Undo2,
                Command::OriginalSize,
                true,
            ))
        })
        .item(item("Fit to view", LucideIcon::Expand, Command::Fit, true))
        .item(item(
            "Expand canvas to view",
            LucideIcon::Maximize2,
            Command::Expand,
            expand,
        ))
    }

    fn editor_element(&self) -> Option<AnyElement> {
        let editor = self.editor.as_ref()?;
        let view = self.view();
        let bounds = self.bounds.get();
        let rect = view.rect(editor.rect);
        let line = text_tile::font_metrics(&self.style.font()).1 * view.scale;
        let field = Textarea::new(&editor.state)
            .appearance(false)
            .bordered(false)
            .xsmall()
            .p_0()
            .h(px(rect.height()))
            .font_family(self.style.family.clone())
            .text_size(px(self.style.font_px() * view.scale))
            .line_height(px(line))
            .text_color(to_hsla(self.color))
            .when(self.style.bold, |field| field.font_weight(FontWeight::BOLD))
            .when(self.style.italic, |field| field.italic())
            .when(self.style.underline, |field| field.underline())
            .when(self.style.strikeout, |field| field.line_through())
            .map(|field| match self.style.align {
                TextAlignment::Left => field.text_left(),
                TextAlignment::Center => field.text_center(),
                TextAlignment::Right => field.text_right(),
            });
        let alpha = if self.style.background { 230 } else { 120 };
        let element = div()
            .id("shot-text-editor")
            .absolute()
            .left(px(rect.left - f32::from(bounds.origin.x) - EDITOR_PAD))
            .top(px(rect.top - f32::from(bounds.origin.y) - EDITOR_PAD))
            .w(px(rect.width() + EDITOR_PAD * 2.))
            .h(px(rect.height() + EDITOR_PAD * 2.))
            .occlude()
            .bg(to_hsla([255, 255, 255, alpha]))
            .border_1()
            .border_dashed()
            .border_color(rgb(0x3A_78_BC))
            // The text sits and wraps where the finished label will paint it.
            .child(
                div()
                    .absolute()
                    .left(px(EDITOR_PAD - 1. - FIELD_PAD))
                    .top(px(EDITOR_PAD - 1.))
                    .w(px(rect.width() + FIELD_PAD * 2. + FIELD_CARET))
                    .h(px(rect.height()))
                    .child(field),
            );
        Some(element.into_any_element())
    }
}

/// The image sits in the center and is never enlarged at zoom 1.
fn view_in(bounds: Bounds<Pixels>, size: (u32, u32), zoom: f32, offset: Pt) -> View {
    let (width, height) = (size.0.max(1) as f32, size.1.max(1) as f32);
    let canvas_w = f32::from(bounds.size.width).max(1.);
    let canvas_h = f32::from(bounds.size.height).max(1.);
    let scale = (canvas_w / width).min(canvas_h / height).min(1.) * zoom;
    let mut origin = (
        f32::from(bounds.origin.x) + (canvas_w - width * scale) / 2. + offset.0,
        f32::from(bounds.origin.y) + (canvas_h - height * scale) / 2. + offset.1,
    );
    if (scale - 1.).abs() < 1e-4 {
        // Whole pixels keep an unscaled screenshot sharp.
        origin = (origin.0.round(), origin.1.round());
    }
    View { origin, scale }
}

fn pt(position: Point<Pixels>) -> Pt {
    (f32::from(position.x), f32::from(position.y))
}

fn grip_cursor(grip: Grip) -> CursorStyle {
    match grip {
        Grip::Start | Grip::End => CursorStyle::PointingHand,
        Grip::Frame(handle) => handle_cursor(handle),
    }
}

fn handle_cursor(handle: Handle) -> CursorStyle {
    super::overlay::handle_cursor(Some(handle))
}

impl Render for Canvas {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let crop = self.crop.map(|crop| {
            FRect::new(
                crop.left as f32,
                crop.top as f32,
                crop.right as f32,
                crop.bottom as f32,
            )
        });
        let hidden = self.editor.as_ref().and_then(|editor| editor.index);
        let state = SceneState {
            view: self.view(),
            viewport: self.viewport(),
            tool: self.tool,
            hidden,
            selection: if self.editor.is_some() {
                &[]
            } else {
                &self.selection
            },
            guide: self.guide,
            crop,
            crop_handles: self.crop_pending(),
            hover: self.hover,
            fast: matches!(self.drag, Drag::Draw { .. } | Drag::Edit { .. }),
        };
        self.tiles.begin();
        let ops = build_scene(&self.doc, &state, &mut self.tiles);
        self.tiles.finish(window);

        let view = cx.entity();
        let (size, zoom, offset, cursor) = (self.doc.size(), self.zoom, self.offset, self.cursor);
        let known = Rc::clone(&self.bounds);
        let measured = view.clone();
        let painter = canvas(
            move |bounds, window, cx| {
                if known.replace(bounds) != bounds {
                    // Handles, the text editor, and the crisp pixels depend on the size.
                    cx.defer(move |cx| measured.update(cx, |_, cx| cx.notify()));
                }
                window.insert_hitbox(bounds, HitboxBehavior::Normal)
            },
            {
                let view = view.clone();
                move |bounds, hitbox, window, _| {
                    window.set_cursor_style(cursor, &hitbox);
                    paint_scene(&ops, view_in(bounds, size, zoom, offset), bounds, window);
                    listen(&view, hitbox, window);
                }
            },
        )
        .absolute()
        .size_full();
        let body = div()
            .id("shot-canvas")
            .relative()
            .size_full()
            .overflow_hidden()
            .child(painter)
            .children(self.editor_element());
        if self.tool == Tool::Crop {
            return body.into_any_element();
        }
        body.context_menu(move |menu, window, cx| {
            crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
            let menu = menu.max_h(window.viewport_size().height - px(16.));
            view.read(cx).menu(menu, &view, cx)
        })
        .into_any_element()
    }
}

/// Window listeners, so a drag continues outside the canvas.
fn listen(view: &Entity<Canvas>, hitbox: Hitbox, window: &mut Window) {
    let (target, area) = (view.clone(), hitbox.clone());
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        if !area.is_hovered(window) {
            return;
        }
        match (phase, event.button) {
            // Before the context menu reads the selection.
            (DispatchPhase::Capture, MouseButton::Right) => {
                target.update(cx, |canvas, cx| canvas.menu_press(pt(event.position), cx));
            }
            (DispatchPhase::Bubble, MouseButton::Left) => {
                target.update(cx, |canvas, cx| canvas.press(event, window, cx));
            }
            (DispatchPhase::Bubble, MouseButton::Middle) => {
                target.update(cx, |canvas, cx| canvas.press(event, window, cx));
                cx.stop_propagation();
            }
            _ => {}
        }
    });
    let (target, area) = (view.clone(), hitbox.clone());
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
        if phase == DispatchPhase::Bubble {
            let hovered = area.is_hovered(window);
            target.update(cx, |canvas, cx| canvas.pointer_move(event, hovered, cx));
        }
    });
    let target = view.clone();
    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
        if phase == DispatchPhase::Bubble
            && matches!(event.button, MouseButton::Left | MouseButton::Middle)
        {
            target.update(cx, |canvas, cx| {
                canvas.release(pt(event.position), event.modifiers, cx);
            });
        }
    });
    let target = view.clone();
    window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
        if phase == DispatchPhase::Bubble && hitbox.is_hovered(window) {
            target.update(cx, |canvas, cx| canvas.wheel(event, cx));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::view_in;
    use gpui_kit::{point, px, size, Bounds};

    #[test]
    fn small_images_open_unscaled_and_centered() {
        let bounds = Bounds::new(point(px(40.), px(20.)), size(px(400.), px(300.)));
        let view = view_in(bounds, (100, 100), 1., (0., 0.));
        assert_eq!((view.scale, view.origin), (1., (190., 120.)));
        let view = view_in(bounds, (800, 300), 1., (0., 0.));
        assert_eq!((view.scale, view.origin), (0.5, (40., 95.)));
    }
}
