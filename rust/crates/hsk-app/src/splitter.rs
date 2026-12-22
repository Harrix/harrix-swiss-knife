//! Fluent column splitters matching Python `FluentSplitter`.
//!
//! Idle handles stay quiet. Hover or drag paints a 2px accent hairline.
//! Widths persist in `config-temp.json` with the same keys as Python.

use std::path::Path;

use crate::identity_menu::div;
use gpui_kit::*;
use serde_json::{json, Value};

/// Hit-target width of a splitter handle (`SPACE_S`).
pub const HANDLE_PX: f32 = 8.0;

/// Active splitter drag.
#[derive(Clone, Copy, Debug)]
pub struct Drag {
    /// Page / splitter identity.
    pub key: u8,
    /// Handle index: 0 resizes the first pane, 1 the second, and so on.
    pub handle: usize,
    /// Pointer position at drag start, in window pixels.
    pub start: f32,
    /// Pane size at drag start.
    pub start_size: f32,
}

/// Load persisted splitter sizes, or `default` when the saved value is missing.
pub fn load_sizes(root: &Path, key: &str, default: &[f32]) -> Vec<f32> {
    let path = root.join("config").join("config.json");
    let loaded = harrix_rslib::dev::config_load(&path, true, false).unwrap_or(Value::Null);
    let Some(raw) = loaded.get(key).and_then(Value::as_array) else {
        return default.to_vec();
    };
    if raw.len() != default.len() {
        return default.to_vec();
    }
    let mut out = Vec::with_capacity(default.len());
    for value in raw {
        let Some(number) = value.as_f64() else {
            return default.to_vec();
        };
        if number <= 0.0 {
            return default.to_vec();
        }
        out.push(number as f32);
    }
    out
}

/// Persist splitter sizes into `config-temp.json`.
pub fn save_sizes(root: &Path, key: &str, sizes: &[f32]) {
    if sizes.is_empty() || sizes.iter().any(|size| *size <= 0.0) {
        return;
    }
    let cleaned: Vec<i64> = sizes
        .iter()
        .map(|size| size.round().max(1.0) as i64)
        .collect();
    let path = root.join("config").join("config.json");
    let temp = root.join("config").join("config-temp.json");
    if !temp.is_file() {
        let _ = std::fs::write(&temp, "{}\n");
    }
    let _ = harrix_rslib::dev::config_update_value(key, json!(cleaned), &path, true);
}

/// Clamp a dragged pane so neighbours keep their minimum sizes.
pub fn clamp_size(size: f32, min_size: f32, max_size: f32) -> f32 {
    size.max(min_size).min(max_size.max(min_size))
}

/// Start a splitter drag.
pub fn begin(drag: &mut Option<Drag>, key: u8, handle: usize, start_size: f32, pointer: f32) {
    *drag = Some(Drag {
        key,
        handle,
        start: pointer,
        start_size,
    });
}

/// Horizontal Fluent handle: quiet idle, 2px accent line on hover.
pub fn handle(
    id: impl Into<ElementId>,
    accent: Hsla,
    on_down: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .group("hsk-split")
        .w(px(HANDLE_PX))
        .h_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .cursor(CursorStyle::ResizeColumn)
        .on_mouse_down(MouseButton::Left, on_down)
        .child(
            div()
                .w(px(2.))
                .h_full()
                .rounded_sm()
                .bg(hsla(0., 0., 0., 0.))
                .group_hover("hsk-split", |style| style.bg(accent)),
        )
}

/// Vertical Fluent handle for stacked panes.
pub fn vhandle(
    id: impl Into<ElementId>,
    accent: Hsla,
    on_down: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .group("hsk-vsplit")
        .h(px(HANDLE_PX))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .cursor(CursorStyle::ResizeRow)
        .on_mouse_down(MouseButton::Left, on_down)
        .child(
            div()
                .h(px(2.))
                .w_full()
                .rounded_sm()
                .bg(hsla(0., 0., 0., 0.))
                .group_hover("hsk-vsplit", |style| style.bg(accent)),
        )
}

/// Pointer x from a mouse-down event.
pub fn down_x(event: &MouseDownEvent) -> f32 {
    f32::from(event.position.x)
}

/// Pointer y from a mouse-down event.
pub fn down_y(event: &MouseDownEvent) -> f32 {
    f32::from(event.position.y)
}

/// Pointer x from a mouse-move event, if the left button is still held.
pub fn move_x(event: &MouseMoveEvent) -> Option<f32> {
    if event.pressed_button != Some(MouseButton::Left) {
        return None;
    }
    Some(f32::from(event.position.x))
}

/// Pointer y from a mouse-move event, if the left button is still held.
pub fn move_y(event: &MouseMoveEvent) -> Option<f32> {
    if event.pressed_button != Some(MouseButton::Left) {
        return None;
    }
    Some(f32::from(event.position.y))
}
