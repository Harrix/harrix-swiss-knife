//! App window size / position (matches Python `compute_app_window_geometry`).
//!
//! Standard-aspect work areas maximize. Ultrawide screens get a centered
//! `standard_width` window that fills the work-area height.

/// Preferred floating width on ultrawide screens (logical px), same as Python.
pub const STANDARD_WIDTH: f32 = 1920.0;

/// Work areas with aspect ≤ this open maximized (includes ~16:9 and scaled 1080p).
pub const STANDARD_ASPECT_RATIO: f32 = 2.0;

/// Axis-aligned rectangle in global logical coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkArea {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// How an app window should open on a given work area.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppWindowPlacement {
    /// Maximize; `restore` is the normal size when the user restores.
    Maximize { restore: WorkArea },
    /// Floating window (ultrawide): centered horizontally, full work height.
    Windowed(WorkArea),
}

/// Compute placement for `available` work area (excludes the taskbar).
///
/// Returns `Maximize` when `available.width / available.height ≤ 2`, otherwise a
/// centered window of width `min(standard_width, available.width)` and full height.
pub fn compute_app_window_placement(
    available: WorkArea,
    standard_width: f32,
) -> AppWindowPlacement {
    if available.width <= 0.0 || available.height <= 0.0 {
        return AppWindowPlacement::Maximize {
            restore: available,
        };
    }

    let aspect = available.width / available.height;
    if aspect <= STANDARD_ASPECT_RATIO {
        return AppWindowPlacement::Maximize {
            restore: available,
        };
    }

    let window_width = standard_width.min(available.width).max(1.0);
    let x = available.x + ((available.width - window_width) / 2.0).floor();
    AppWindowPlacement::Windowed(WorkArea {
        x,
        y: available.y,
        width: window_width,
        height: available.height,
    })
}

/// Placement using the default `STANDARD_WIDTH`.
pub fn compute_default_app_window_placement(available: WorkArea) -> AppWindowPlacement {
    compute_app_window_placement(available, STANDARD_WIDTH)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centers_on_ultrawide() {
        let rect = compute_default_app_window_placement(WorkArea {
            x: 0.0,
            y: 0.0,
            width: 3440.0,
            height: 1440.0,
        });
        assert_eq!(
            rect,
            AppWindowPlacement::Windowed(WorkArea {
                x: 760.0,
                y: 0.0,
                width: 1920.0,
                height: 1440.0,
            })
        );
    }

    #[test]
    fn maximizes_scaled_1080p() {
        let rect = compute_default_app_window_placement(WorkArea {
            x: 0.0,
            y: 48.0,
            width: 1536.0,
            height: 816.0,
        });
        assert!(matches!(rect, AppWindowPlacement::Maximize { .. }));
    }

    #[test]
    fn uses_available_origin_on_secondary_ultrawide() {
        let rect = compute_default_app_window_placement(WorkArea {
            x: 1920.0,
            y: 80.0,
            width: 3440.0,
            height: 1360.0,
        });
        assert_eq!(
            rect,
            AppWindowPlacement::Windowed(WorkArea {
                x: 1920.0 + 760.0,
                y: 80.0,
                width: 1920.0,
                height: 1360.0,
            })
        );
    }

    #[test]
    fn maximizes_standard_1080p() {
        let rect = compute_default_app_window_placement(WorkArea {
            x: 0.0,
            y: 0.0,
            width: 1920.0,
            height: 1032.0,
        });
        assert!(matches!(rect, AppWindowPlacement::Maximize { .. }));
    }
}
