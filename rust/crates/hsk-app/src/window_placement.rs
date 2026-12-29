//! Shared GPUI window open placement for all HSK app windows.
//!
//! Uses [`hsk_win::window_placement`] (same rules as Python
//! `apply_app_window_size_and_position` / `compute_app_window_geometry`):
//! maximize on standard-aspect work areas; centered `1920`-wide window on ultrawide.

use gpui_kit::{point, px, size, App, Bounds, Pixels, WindowBounds};
use hsk_win::{compute_app_window_placement, AppWindowPlacement, WorkArea, STANDARD_WIDTH};

/// Resolve [`WindowBounds`] for a new app window on the primary display work area.
///
/// Call this from every `open_*_window` (Commands, Vector Icons, future apps)
/// instead of hard-coding maximize / fixed sizes.
pub fn app_window_bounds(cx: &App) -> WindowBounds {
    app_window_bounds_with_width(cx, STANDARD_WIDTH)
}

/// Same as [`app_window_bounds`], with an explicit preferred floating width.
pub fn app_window_bounds_with_width(cx: &App, standard_width: f32) -> WindowBounds {
    let available = work_area(cx).unwrap_or(WorkArea {
        x: 0.0,
        y: 0.0,
        width: standard_width,
        height: 1080.0,
    });
    match compute_app_window_placement(available, standard_width) {
        AppWindowPlacement::Maximize { restore } => {
            WindowBounds::Maximized(bounds_from_work_area(restore))
        }
        AppWindowPlacement::Windowed(rect) => WindowBounds::Windowed(bounds_from_work_area(rect)),
    }
}

fn work_area(cx: &App) -> Option<WorkArea> {
    let display = cx.primary_display()?;
    let area = display.visible_bounds();
    Some(WorkArea {
        x: f32::from(area.origin.x),
        y: f32::from(area.origin.y),
        width: f32::from(area.size.width),
        height: f32::from(area.size.height),
    })
}

fn bounds_from_work_area(area: WorkArea) -> Bounds<Pixels> {
    Bounds::new(
        point(px(area.x), px(area.y)),
        size(px(area.width.max(1.0)), px(area.height.max(1.0))),
    )
}

/// Snap an opened app window so its client area fills the Python work-area rect.
///
/// Call after the HWND exists. Maximized windows already fill the work area.
pub fn place_opened_app_window(title: &str) {
    place_opened_app_window_with_width(title, STANDARD_WIDTH);
}

/// Same as [`place_opened_app_window`], with an explicit preferred floating width.
fn place_opened_app_window_with_width(title: &str, standard_width: f32) {
    if hsk_win::gpui_window_maximized(title) {
        return;
    }
    let Some((x, y, width, height)) = hsk_win::gpui_window_rect(title) else {
        return;
    };
    let center_x = x + width / 2;
    let center_y = y + height / 2;
    let (area_x, area_y, area_w, area_h) = hsk_win::work_area_at(center_x, center_y);
    let scale = hsk_win::scale_factor_at(center_x, center_y).max(0.1);
    let available = WorkArea {
        x: area_x as f32 / scale,
        y: area_y as f32 / scale,
        width: area_w as f32 / scale,
        height: area_h as f32 / scale,
    };
    let AppWindowPlacement::Windowed(rect) =
        compute_app_window_placement(available, standard_width)
    else {
        return;
    };
    let _ = hsk_win::place_gpui_client_window(
        title,
        (rect.x * scale).round() as i32,
        (rect.y * scale).round() as i32,
        (rect.width * scale).round() as i32,
        (rect.height * scale).round() as i32,
    );
}
