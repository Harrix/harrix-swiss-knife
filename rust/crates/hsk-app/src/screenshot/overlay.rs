//! Frozen-desktop overlay for region selection.
//!
//! One [`Overlay`] entity owns the selection in physical virtual-desktop
//! pixels. Every monitor gets its own frameless window ([`PaneRoot`]) that
//! paints that monitor's grab, so mixed DPI layouts are covered to the edge.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use hsk_win::snap_rects::SnapRect;
use hsk_win::{CapturedScreen, ScreenInfo};

use super::geometry::{
    diagonal_angle, edge_guides, guide_labels, guide_offsets, handle_points, hit_test_handle,
    nudge_rect, resize_to, snap_to_edges, transform_rect, Direction, GuideLabel, Handle, IRect,
    LabelKind, MIN_SELECTION,
};
use super::raster::{rgba_to_render_image, ShotImage};
use crate::identity_menu::div;

#[path = "shutter.rs"]
mod shutter;

pub use shutter::open_arrange_window;

const OVERLAY_TITLE: &str = "Screenshot region";
const SELECT: u32 = 0x0000_AEFF;
const DRAG_THRESHOLD: f32 = 4.;
const EDGE_SNAP: f32 = 8.;
const HANDLE_ZONE: f32 = 8.;
const HANDLE_DRAW: f32 = 6.;
const LABEL_PX: f32 = 17.33;
const LABEL_LINE: f32 = 22.;
const LABEL_GAP: f32 = 6.;
const LABEL_HIT_PAD: f32 = 6.;
const ARC_RADIUS: f32 = 22.;
const ARC_MIN_RADIUS: f32 = 8.;
const SIZE_DIGITS: usize = 5;

/// Result of one overlay pass.
#[derive(Clone, Debug)]
pub enum OverlayResult {
    Cancel,
    Captured(ShotImage),
    /// Selected region in virtual-desktop pixels: `(x, y, width, height)`.
    Region((i32, i32, i32, i32)),
    Arrange,
    Retake,
}

/// Shared capture options remembered across overlay passes.
#[derive(Clone, Debug)]
pub struct OverlayOptions {
    pub clipboard_only: bool,
    pub ocr_translate: bool,
    pub keep_windows: bool,
    pub adjust: bool,
    pub guides: bool,
    pub pick_region: bool,
    pub return_image: bool,
}

pub type OverlayDone = Rc<dyn Fn(OverlayResult, OverlayOptions, &mut App)>;

/// What the pointer drags on an adjustable frame.
#[derive(Clone, Copy)]
struct FrameDrag {
    handle: Handle,
    press: (i32, i32),
    start: IRect,
}

/// Typed width or height. The first digit replaces the old value.
struct SizeEdit {
    kind: LabelKind,
    pane: usize,
    text: String,
    fresh: bool,
}

struct Pane {
    rect: IRect,
    image: Arc<RenderImage>,
}

pub struct Overlay {
    grabs: Vec<(ScreenInfo, CapturedScreen)>,
    panes: Vec<Pane>,
    handles: Vec<AnyWindowHandle>,
    origin: (i32, i32),
    desktop: IRect,
    windows: Vec<IRect>,
    guides_x: Vec<i32>,
    guides_y: Vec<i32>,
    options: OverlayOptions,
    collapsed: bool,
    press: Option<(i32, i32)>,
    current: (i32, i32),
    dragging: bool,
    snap: Option<IRect>,
    edit: Option<IRect>,
    edit_drag: Option<FrameDrag>,
    size_edit: Option<SizeEdit>,
    cursor: CursorStyle,
    /// Top-left of the shutter plate once the user has dragged it.
    panel_at: Option<Point<Pixels>>,
    panel_drag: Option<Point<Pixels>>,
    panel_bounds: Rc<Cell<Bounds<Pixels>>>,
    finished: bool,
    on_done: OverlayDone,
}

/// Window root of one monitor pane.
struct PaneRoot {
    overlay: Entity<Overlay>,
    index: usize,
    focus: FocusHandle,
    _observe: Subscription,
}

impl PaneRoot {
    fn new(overlay: Entity<Overlay>, index: usize, cx: &mut Context<Self>) -> Self {
        let observe = cx.observe(&overlay, |_, _, cx| cx.notify());
        Self {
            overlay,
            index,
            focus: cx.focus_handle(),
            _observe: observe,
        }
    }
}

impl Render for PaneRoot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (index, focus) = (self.index, self.focus.clone());
        let content = self.overlay.update(cx, |overlay, cx| {
            overlay
                .render_pane(index, &focus, window, cx)
                .into_any_element()
        });
        crate::identity_menu::attach(window, cx, content)
    }
}

/// Cover every monitor with its grab and start the selection.
pub fn open_overlay(
    cx: &mut App,
    grabs: Vec<(ScreenInfo, CapturedScreen)>,
    windows: &[SnapRect],
    options: OverlayOptions,
    done: OverlayDone,
) {
    let screens: Vec<ScreenInfo> = grabs.iter().map(|(screen, _)| screen.clone()).collect();
    let Some(overlay) = Overlay::new(grabs, windows, options.clone(), Rc::clone(&done)) else {
        done(OverlayResult::Cancel, options, cx);
        return;
    };
    let overlay = cx.new(|_| overlay);
    let mut opening = Vec::new();
    for (index, screen) in screens.into_iter().enumerate() {
        let title = pane_title(index);
        let window_options = popup_options(&title, &screen, WindowBackgroundAppearance::Opaque);
        let overlay = overlay.clone();
        let task = gpui_kit::open_window(window_options, cx, move |window, cx| {
            crate::fonts::apply_ui_font(cx);
            let root = cx.new(|cx| PaneRoot::new(overlay, index, cx));
            let focus = root.read(cx).focus.clone();
            window.focus(&focus, cx);
            root
        });
        opening.push((title, screen, task));
    }
    cx.spawn(async move |cx| {
        for (title, screen, task) in opening {
            let Ok((handle, _)) = task.await else {
                continue;
            };
            let _ = cx.update(|cx| {
                if overlay.read(cx).finished {
                    let _ = handle.update(cx, |_, window, _| window.remove_window());
                    return;
                }
                overlay.update(cx, |overlay, _| overlay.handles.push(handle));
                let _ = hsk_win::prepare_gpui_popup(&title);
                place_popup(&title, screen.x, screen.y, screen.width, screen.height);
            });
        }
        let _ = cx.update(|cx| {
            overlay.update(cx, |overlay, cx| {
                if overlay.handles.is_empty() {
                    overlay.finish(OverlayResult::Cancel, cx);
                    return;
                }
                let index = overlay
                    .cursor_point()
                    .and_then(|point| overlay.pane_at(point))
                    .unwrap_or(0);
                let _ = hsk_win::activate_gpui_window(&pane_title(index));
                overlay.refresh_snap(cx);
            });
        });
    })
    .detach();
}

fn pane_title(index: usize) -> String {
    format!("{OVERLAY_TITLE} {}", index + 1)
}

/// Hidden frameless popup on `screen`; the caller strips its frame and shows it.
pub fn popup_options(
    title: &str,
    screen: &ScreenInfo,
    background: WindowBackgroundAppearance,
) -> WindowOptions {
    let center = (screen.x + screen.width / 2, screen.y + screen.height / 2);
    let scale = hsk_win::scale_factor_at(center.0, center.1);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
            point(px(screen.x as f32 / scale), px(screen.y as f32 / scale)),
            size(
                px(screen.width as f32 / scale),
                px(screen.height as f32 / scale),
            ),
        ))),
        display_id: Some(DisplayId::new(hsk_win::monitor_id_at(center.0, center.1))),
        titlebar: Some(TitlebarOptions {
            title: Some(title.to_string().into()),
            appears_transparent: true,
            traffic_light_position: None,
        }),
        kind: WindowKind::PopUp,
        focus: true,
        show: false,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        window_background: background,
        ..Default::default()
    }
}

/// Place a popup in physical pixels and show it.
pub fn place_popup(title: &str, x: i32, y: i32, width: i32, height: i32) {
    // Crossing to a monitor with another DPI makes Windows suggest a rescaled
    // size, so the exact rectangle has to be set once more.
    for _ in 0..2 {
        let _ = hsk_win::place_gpui_topmost_window(title, x, y, width, height);
    }
}

impl Overlay {
    fn new(
        grabs: Vec<(ScreenInfo, CapturedScreen)>,
        windows: &[SnapRect],
        options: OverlayOptions,
        on_done: OverlayDone,
    ) -> Option<Self> {
        let screens: Vec<_> = grabs.iter().map(|(screen, _)| screen.clone()).collect();
        let (x, y, width, height) = hsk_win::virtual_screen_bounds(&screens)?;
        let desktop = IRect::from_size(0, 0, width, height);
        let mut panes = Vec::new();
        for (screen, grab) in &grabs {
            panes.push(Pane {
                rect: IRect::from_size(
                    screen.x - x,
                    screen.y - y,
                    grab.width as i32,
                    grab.height as i32,
                ),
                image: rgba_to_render_image(grab.width, grab.height, &grab.rgba)?,
            });
        }
        let windows: Vec<IRect> = windows
            .iter()
            .map(|rect| {
                IRect::new(rect.left, rect.top, rect.right, rect.bottom)
                    .translated(-x, -y)
                    .intersected(desktop)
            })
            .filter(|rect| !rect.is_empty())
            .collect();
        let (guides_x, guides_y) = edge_guides(&windows, desktop);
        let primary = panes.first()?.rect;
        Some(Self {
            grabs,
            panes,
            handles: Vec::new(),
            origin: (x, y),
            desktop,
            windows,
            guides_x,
            guides_y,
            options,
            // Same threshold as Python: only ultrawide screens start expanded.
            collapsed: primary.width() <= primary.height() * 2,
            press: None,
            current: (0, 0),
            dragging: false,
            snap: None,
            edit: None,
            edit_drag: None,
            size_edit: None,
            cursor: CursorStyle::Crosshair,
            panel_at: None,
            panel_drag: None,
            panel_bounds: Rc::default(),
            finished: false,
            on_done,
        })
    }

    fn cursor_point(&self) -> Option<(i32, i32)> {
        let (x, y) = hsk_win::cursor_pos()?;
        Some((x - self.origin.0, y - self.origin.1))
    }

    fn pane_at(&self, point: (i32, i32)) -> Option<usize> {
        self.panes.iter().position(|pane| pane.rect.contains(point))
    }

    fn desktop_point(&self, index: usize, position: Point<Pixels>, scale: f32) -> (i32, i32) {
        let rect = self.panes[index].rect;
        (
            rect.left + (f32::from(position.x) * scale).floor() as i32,
            rect.top + (f32::from(position.y) * scale).floor() as i32,
        )
    }

    /// Close every pane, then report the result with the current options.
    fn finish(&mut self, result: OverlayResult, cx: &mut Context<Self>) {
        if self.finished {
            return;
        }
        self.finished = true;
        let handles = std::mem::take(&mut self.handles);
        let options = self.options.clone();
        let done = Rc::clone(&self.on_done);
        cx.defer(move |cx| {
            for handle in handles {
                let _ = handle.update(cx, |_, window, _| window.remove_window());
            }
            done(result, options, cx);
        });
    }

    fn finish_with_rect(&mut self, rect: IRect, cx: &mut Context<Self>) {
        let rect = rect.intersected(self.desktop);
        let result = if rect.width() < MIN_SELECTION || rect.height() < MIN_SELECTION {
            OverlayResult::Cancel
        } else if self.options.pick_region {
            OverlayResult::Region((
                rect.left + self.origin.0,
                rect.top + self.origin.1,
                rect.width(),
                rect.height(),
            ))
        } else {
            OverlayResult::Captured(self.crop(rect))
        };
        self.finish(result, cx);
    }

    /// Compose `rect` from the monitor grabs; gaps between monitors stay black.
    fn crop(&self, rect: IRect) -> ShotImage {
        let (width, height) = (rect.width() as usize, rect.height() as usize);
        let mut rgba = [0, 0, 0, 255].repeat(width * height);
        for (pane, (_, grab)) in self.panes.iter().zip(&self.grabs) {
            let part = rect.intersected(pane.rect);
            if part.is_empty() {
                continue;
            }
            let bytes = part.width() as usize * 4;
            for y in part.top..part.bottom {
                let from = ((y - pane.rect.top) as usize * grab.width as usize
                    + (part.left - pane.rect.left) as usize)
                    * 4;
                let to = ((y - rect.top) as usize * width + (part.left - rect.left) as usize) * 4;
                rgba[to..to + bytes].copy_from_slice(&grab.rgba[from..from + bytes]);
            }
        }
        ShotImage {
            width: width as u32,
            height: height as u32,
            rgba,
        }
    }

    /// Free-drag rectangle, including the pixel under the pointer.
    fn drag_rect(&self) -> Option<IRect> {
        let press = self.press?;
        let rect = IRect::from_points(press, self.current);
        Some(IRect::new(
            rect.left,
            rect.top,
            rect.right + 1,
            rect.bottom + 1,
        ))
        .map(|rect| rect.intersected(self.desktop))
    }

    fn highlight(&self) -> Option<IRect> {
        if self.edit.is_some() {
            return self.edit;
        }
        if self.dragging {
            return self.drag_rect();
        }
        self.snap.or_else(|| self.drag_rect())
    }

    fn update_snap(&mut self, point: (i32, i32), cx: &mut Context<Self>) {
        if self.edit.is_some() {
            return;
        }
        let snap = self
            .windows
            .iter()
            .copied()
            .find(|rect| rect.contains(point));
        if snap != self.snap {
            self.snap = snap;
            cx.notify();
        }
    }

    fn refresh_snap(&mut self, cx: &mut Context<Self>) {
        if let Some(point) = self.cursor_point() {
            self.update_snap(point, cx);
        }
    }

    fn set_cursor(&mut self, cursor: CursorStyle, cx: &mut Context<Self>) {
        if self.cursor != cursor {
            self.cursor = cursor;
            cx.notify();
        }
    }

    fn labels(&self, rect: IRect, pane: IRect, scale: f32, window: &Window) -> [GuideLabel; 4] {
        guide_labels(
            rect,
            pane,
            scaled(LABEL_LINE, scale),
            scaled(LABEL_GAP, scale),
            |text| {
                let line = shape_label(text, white(), window);
                (f32::from(line.width) * scale).ceil() as i32
            },
        )
    }

    /// Width or height label under `point` while the frame can be edited.
    fn size_label_at(
        &self,
        index: usize,
        point: (i32, i32),
        scale: f32,
        window: &Window,
    ) -> Option<LabelKind> {
        let rect = self.edit.filter(|_| self.options.guides)?;
        let pad = scaled(LABEL_HIT_PAD, scale);
        self.labels(rect, self.panes[index].rect, scale, window)
            .into_iter()
            .take(2)
            .find(|label| label.rect.inflated(pad).contains(point))
            .map(|label| label.kind)
    }

    fn mouse_down(
        &mut self,
        index: usize,
        event: &MouseDownEvent,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let scale = window.scale_factor();
        let point = self.desktop_point(index, event.position, scale);
        cx.notify();
        self.commit_size_edit();
        let Some(rect) = self.edit else {
            self.press = Some(point);
            self.current = point;
            self.dragging = false;
            self.update_snap(point, cx);
            return;
        };
        let label = self.size_label_at(index, point, scale, window);
        if event.click_count == 2 {
            if let Some(kind) = label {
                let value = if kind == LabelKind::Width {
                    rect.width()
                } else {
                    rect.height()
                };
                self.size_edit = Some(SizeEdit {
                    kind,
                    pane: index,
                    text: value.to_string(),
                    fresh: true,
                });
                return;
            }
            if rect.contains(point) {
                self.finish_with_rect(rect, cx);
                return;
            }
        }
        if label.is_some() {
            return;
        }
        if let Some(handle) = hit_test_handle(rect, point, scaled(HANDLE_ZONE, scale)) {
            self.edit_drag = Some(FrameDrag {
                handle,
                press: point,
                start: rect,
            });
            self.set_cursor(handle_cursor(Some(handle)), cx);
        }
    }

    fn mouse_move(
        &mut self,
        index: usize,
        event: &MouseMoveEvent,
        hovered: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let left_held = event.pressed_button == Some(MouseButton::Left);
        if let Some(grip) = self.panel_drag.filter(|_| left_held) {
            self.panel_at = Some(point(
                (event.position.x - grip.x).max(px(0.)),
                (event.position.y - grip.y).max(px(0.)),
            ));
            cx.notify();
            return;
        }
        let scale = window.scale_factor();
        let point = self.desktop_point(index, event.position, scale);
        if let Some(drag) = self.edit_drag {
            let delta = (point.0 - drag.press.0, point.1 - drag.press.1);
            let rect = transform_rect(drag.start, drag.handle, delta, self.desktop);
            self.edit = Some(snap_to_edges(
                rect,
                drag.handle,
                &self.guides_x,
                &self.guides_y,
                scaled(EDGE_SNAP, scale),
                self.desktop,
            ));
            cx.notify();
            return;
        }
        if let Some(press) = self.press {
            self.current = point;
            let reach = scaled(DRAG_THRESHOLD, scale);
            if (point.0 - press.0).abs() >= reach || (point.1 - press.1).abs() >= reach {
                self.dragging = true;
                self.snap = None;
            }
            cx.notify();
            return;
        }
        if !hovered {
            return;
        }
        let Some(rect) = self.edit else {
            self.update_snap(point, cx);
            return;
        };
        let cursor = if self.size_label_at(index, point, scale, window).is_some() {
            CursorStyle::IBeam
        } else {
            handle_cursor(hit_test_handle(rect, point, scaled(HANDLE_ZONE, scale)))
        };
        self.set_cursor(cursor, cx);
    }

    fn mouse_up(
        &mut self,
        index: usize,
        event: &MouseUpEvent,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.panel_drag.take().is_some() || self.edit_drag.take().is_some() {
            cx.notify();
            return;
        }
        if self.press.is_none() {
            return;
        }
        let point = self.desktop_point(index, event.position, window.scale_factor());
        self.current = point;
        let dragged = self.dragging;
        let rect = if dragged { self.drag_rect() } else { self.snap };
        self.press = None;
        self.dragging = false;
        cx.notify();
        let Some(rect) = rect else {
            self.update_snap(point, cx);
            return;
        };
        if rect.width() < MIN_SELECTION || rect.height() < MIN_SELECTION {
            if dragged {
                self.finish(OverlayResult::Cancel, cx);
            }
            return;
        }
        if self.options.adjust {
            self.snap = None;
            self.edit = Some(rect);
            let zone = scaled(HANDLE_ZONE, window.scale_factor());
            self.set_cursor(handle_cursor(hit_test_handle(rect, point, zone)), cx);
        } else {
            self.finish_with_rect(rect, cx);
        }
    }

    fn key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        cx.notify();
        if self.size_edit.is_some() {
            self.size_edit_key(event, cx);
            return;
        }
        let direction = match key {
            "escape" => {
                if self.edit.take().is_some() {
                    self.edit_drag = None;
                } else if self.press.take().is_some() {
                    self.dragging = false;
                } else {
                    self.finish(OverlayResult::Cancel, cx);
                    return;
                }
                self.cursor = CursorStyle::Crosshair;
                self.refresh_snap(cx);
                return;
            }
            "enter" => {
                if let Some(rect) = self.edit {
                    self.finish_with_rect(rect, cx);
                }
                return;
            }
            "left" => Direction::Left,
            "right" => Direction::Right,
            "up" => Direction::Up,
            "down" => Direction::Down,
            _ => return,
        };
        if let Some(rect) = self.edit {
            let step = if modifiers.shift { 10 } else { 1 };
            let moved = nudge_rect(rect, direction, step, modifiers.control, self.desktop);
            self.edit = Some(moved);
        }
    }

    fn size_edit_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let Some(edit) = self.size_edit.as_mut() else {
            return;
        };
        match event.keystroke.key.as_str() {
            "escape" => self.size_edit = None,
            "enter" => self.commit_size_edit(),
            "backspace" | "delete" => {
                if std::mem::take(&mut edit.fresh) {
                    edit.text.clear();
                } else {
                    edit.text.pop();
                }
            }
            "v" if event.keystroke.modifiers.control => {
                let pasted = cx.read_from_clipboard().and_then(|item| item.text());
                let digits: String = pasted
                    .unwrap_or_default()
                    .chars()
                    .filter(char::is_ascii_digit)
                    .take(SIZE_DIGITS)
                    .collect();
                if !digits.is_empty() {
                    edit.text = digits;
                    edit.fresh = false;
                }
            }
            key => {
                let typed = event.keystroke.key_char.as_deref().unwrap_or(key);
                let mut chars = typed.chars();
                if let (Some(digit), None) = (chars.next(), chars.next()) {
                    if digit.is_ascii_digit() {
                        if std::mem::take(&mut edit.fresh) {
                            edit.text.clear();
                        }
                        if edit.text.len() < SIZE_DIGITS {
                            edit.text.push(digit);
                        }
                    }
                }
            }
        }
    }

    fn commit_size_edit(&mut self) {
        let (Some(edit), Some(rect)) = (self.size_edit.take(), self.edit) else {
            return;
        };
        let Some(value) = edit.text.parse::<i32>().ok().filter(|value| *value > 0) else {
            return;
        };
        let (width, height) = if edit.kind == LabelKind::Width {
            (Some(value), None)
        } else {
            (None, Some(value))
        };
        self.edit = Some(resize_to(rect, width, height, self.desktop));
    }

    fn render_pane(
        &mut self,
        index: usize,
        focus: &FocusHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let scale = window.scale_factor();
        let rect = self.panes[index].rect;
        let highlight = self.highlight();
        let labels = highlight
            .filter(|rect| {
                self.options.guides
                    && rect.width() >= MIN_SELECTION
                    && rect.height() >= MIN_SELECTION
            })
            .map(|highlight| self.labels(highlight, rect, scale, window));
        let editor = self
            .size_edit
            .as_ref()
            .filter(|edit| edit.pane == index)
            .and_then(|edit| {
                let label = labels.as_ref()?.iter().find(|l| l.kind == edit.kind)?;
                Some(size_editor(edit, label.rect, rect, scale))
            });
        let scene = PaneScene {
            image: self.panes[index].image.clone(),
            pane: rect,
            scale,
            highlight,
            handles: self.edit.is_some(),
            labels,
            skip_label: self.size_edit.as_ref().map(|edit| edit.kind),
        };
        let view = cx.entity();
        div()
            .id(("shot-pane", index))
            .track_focus(focus)
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(rgb(0x000000))
            .cursor(self.cursor)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                cx.stop_propagation();
                this.key_down(event, cx);
            }))
            .child(
                canvas(
                    |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                    move |bounds, hitbox, window, cx| {
                        scene.paint(bounds, window, cx);
                        listen_pointer(&view, index, hitbox, window);
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .children(editor)
            .when(index == 0, |el| el.child(self.render_shutter(cx)))
    }
}

/// Window-level listeners: a drag has to go on outside the pane it started in.
fn listen_pointer(view: &Entity<Overlay>, index: usize, hitbox: Hitbox, window: &mut Window) {
    let (down_view, down_hitbox) = (view.clone(), hitbox.clone());
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        if phase == DispatchPhase::Bubble
            && event.button == MouseButton::Left
            && down_hitbox.is_hovered(window)
        {
            down_view.update(cx, |view, cx| view.mouse_down(index, event, window, cx));
        }
    });
    let move_view = view.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
        if phase == DispatchPhase::Bubble {
            let hovered = hitbox.is_hovered(window);
            move_view.update(cx, |view, cx| {
                view.mouse_move(index, event, hovered, window, cx);
            });
        }
    });
    let up_view = view.clone();
    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
        if phase == DispatchPhase::Bubble && event.button == MouseButton::Left {
            up_view.update(cx, |view, cx| view.mouse_up(index, event, window, cx));
        }
    });
}

fn scaled(value: f32, scale: f32) -> i32 {
    (value * scale).round() as i32
}

pub fn handle_cursor(handle: Option<Handle>) -> CursorStyle {
    match handle {
        None => CursorStyle::Crosshair,
        Some(Handle::Move) => CursorStyle::Arrow,
        Some(Handle::N | Handle::S) => CursorStyle::ResizeUpDown,
        Some(Handle::E | Handle::W) => CursorStyle::ResizeLeftRight,
        Some(Handle::NE | Handle::SW) => CursorStyle::ResizeUpRightDownLeft,
        Some(Handle::NW | Handle::SE) => CursorStyle::ResizeUpLeftDownRight,
    }
}

fn color(value: u32, alpha: u8) -> Hsla {
    let mut color = rgb(value);
    color.a = f32::from(alpha) / 255.;
    color.into()
}

fn shape_label(text: &str, color: Hsla, window: &Window) -> ShapedLine {
    let run = TextRun {
        len: text.len(),
        font: font(crate::fonts::UI_FONT_FAMILY).bold(),
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(text.to_string().into(), px(LABEL_PX), &[run], None)
}

/// Digit field that replaces a size label while it is typed.
fn size_editor(edit: &SizeEdit, label: IRect, pane: IRect, scale: f32) -> impl IntoElement {
    let height = LABEL_LINE + 4.;
    let width = (label.width() as f32 / scale + 16.).max(LABEL_PX * 0.6 * SIZE_DIGITS as f32 + 16.);
    let (cx, cy) = label.center();
    let x = (cx - pane.left) as f32 / scale - width / 2.;
    let y = (cy - pane.top) as f32 / scale - height / 2.;
    let max_x = pane.width() as f32 / scale - width;
    let max_y = pane.height() as f32 / scale - height;
    div()
        .absolute()
        .left(px(x.min(max_x).max(0.)))
        .top(px(y.min(max_y).max(0.)))
        .w(px(width))
        .h(px(height))
        .flex()
        .items_center()
        .justify_center()
        .bg(color(0x14_14_14, 220))
        .border_1()
        .border_color(rgb(SELECT))
        .font_family(crate::fonts::UI_FONT_FAMILY)
        .font_weight(FontWeight::BOLD)
        .text_size(px(LABEL_PX))
        .text_color(rgb(0xE6_E6_E6))
        .child(
            div()
                .when(edit.fresh, |text| text.bg(rgb(SELECT)))
                .child(edit.text.clone()),
        )
        .when(!edit.fresh, |field| {
            field.child(div().w(px(1.)).h(px(LABEL_PX)).bg(rgb(0xE6_E6_E6)))
        })
}

/// Everything one monitor pane paints under its controls.
struct PaneScene {
    image: Arc<RenderImage>,
    pane: IRect,
    scale: f32,
    highlight: Option<IRect>,
    handles: bool,
    labels: Option<[GuideLabel; 4]>,
    skip_label: Option<LabelKind>,
}

impl PaneScene {
    fn local(&self, origin: Point<Pixels>, x: i32, y: i32) -> Point<Pixels> {
        point(
            origin.x + px((x - self.pane.left) as f32 / self.scale),
            origin.y + px((y - self.pane.top) as f32 / self.scale),
        )
    }

    fn local_rect(&self, origin: Point<Pixels>, rect: IRect) -> Bounds<Pixels> {
        Bounds::from_corners(
            self.local(origin, rect.left, rect.top),
            self.local(origin, rect.right, rect.bottom),
        )
    }

    fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let origin = bounds.origin;
        let image = self.local_rect(origin, self.pane);
        let _ = window.paint_image(
            image,
            image,
            Corners::default(),
            self.image.clone(),
            0,
            false,
        );
        let dim = color(0, 120);
        let hole = self
            .highlight
            .map(|rect| rect.intersected(self.pane))
            .filter(|rect| !rect.is_empty());
        let Some(hole) = hole else {
            window.paint_quad(fill(bounds, dim));
            return;
        };
        let pane = self.pane;
        for side in [
            IRect::new(pane.left, pane.top, pane.right, hole.top),
            IRect::new(pane.left, hole.bottom, pane.right, pane.bottom),
            IRect::new(pane.left, hole.top, hole.left, hole.bottom),
            IRect::new(hole.right, hole.top, pane.right, hole.bottom),
        ] {
            if !side.is_empty() {
                window.paint_quad(fill(self.local_rect(origin, side), dim));
            }
        }
        let border = if self.labels.is_some() { 1. } else { 2. };
        window.paint_quad(quad(
            self.local_rect(origin, hole),
            px(0.),
            transparent_black(),
            px(border),
            rgb(SELECT),
            BorderStyle::Solid,
        ));
        let Some(rect) = self.highlight else {
            return;
        };
        if let Some(labels) = &self.labels {
            self.paint_guides(origin, rect, labels, window, cx);
        }
        if self.handles {
            for (x, y) in handle_points(rect) {
                let center = self.local(origin, x, y);
                let half = px(HANDLE_DRAW / 2.);
                window.paint_quad(fill(
                    Bounds::new(
                        point(center.x - half, center.y - half),
                        size(px(HANDLE_DRAW), px(HANDLE_DRAW)),
                    ),
                    rgb(SELECT),
                ));
            }
        }
    }

    fn paint_guides(
        &self,
        origin: Point<Pixels>,
        rect: IRect,
        labels: &[GuideLabel; 4],
        window: &mut Window,
        cx: &mut App,
    ) {
        let grid = color(0xD2_D2_D2, 200);
        let frame = self.local_rect(origin, rect);
        for offset in guide_offsets(rect.width()) {
            let x = self.local(origin, rect.left + offset, rect.top);
            window.paint_quad(fill(Bounds::new(x, size(px(1.), frame.size.height)), grid));
        }
        for offset in guide_offsets(rect.height()) {
            let y = self.local(origin, rect.left, rect.top + offset);
            window.paint_quad(fill(Bounds::new(y, size(frame.size.width, px(1.))), grid));
        }
        let blue = color(0x78_C8_FF, 230);
        let gray = color(0xC8_C8_C8, 230);
        let corner = frame.bottom_right();
        let mut diagonal = PathBuilder::stroke(px(1.));
        diagonal.move_to(frame.origin);
        diagonal.line_to(corner);
        if let Ok(path) = diagonal.build() {
            window.paint_path(path, blue);
        }
        let quarter = |side: Pixels| (f32::from(side) / 4.).max(ARC_MIN_RADIUS);
        let radius = ARC_RADIUS
            .min(quarter(frame.size.width))
            .min(quarter(frame.size.height));
        let angle = diagonal_angle(rect.width(), rect.height()).to_radians() as f32;
        let mut arc = PathBuilder::stroke(px(1.));
        for step in 0..=12 {
            let turn = angle * step as f32 / 12.;
            let at = point(
                corner.x - px(radius * turn.cos()),
                corner.y - px(radius * turn.sin()),
            );
            if step == 0 {
                arc.move_to(at);
            } else {
                arc.line_to(at);
            }
        }
        if let Ok(path) = arc.build() {
            window.paint_path(path, gray);
        }
        for label in labels {
            if Some(label.kind) == self.skip_label {
                continue;
            }
            let ink = match label.kind {
                LabelKind::Diagonal => blue,
                LabelKind::Angle => gray,
                LabelKind::Width | LabelKind::Height => color(0xE6_E6_E6, 240),
            };
            let at = self.local(origin, label.rect.left, label.rect.top);
            let line = shape_label(&label.text, ink, window);
            let _ = line.paint(at, px(LABEL_LINE), TextAlign::Left, None, window, cx);
        }
    }
}
