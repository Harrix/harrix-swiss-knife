//! Logical and physical geometry for the tray menu popup.

/// A rectangle in logical menu coordinates.
///
/// The main panel always starts at `(0, 0)`, independently of the current
/// native window position.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct MenuRect {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) width: f32,
    pub(crate) height: f32,
}

impl MenuRect {
    pub(crate) fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub(crate) fn right(self) -> f32 {
        self.x + self.width
    }

    pub(crate) fn bottom(self) -> f32 {
        self.y + self.height
    }

    pub(crate) fn union(self, other: Self) -> Self {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        Self {
            x,
            y,
            width: self.right().max(other.right()) - x,
            height: self.bottom().max(other.bottom()) - y,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MenuLayout {
    pub(crate) main: MenuRect,
    pub(crate) submenu: Option<MenuRect>,
    pub(crate) identity: Option<MenuRect>,
    pub(crate) tooltip: Option<MenuRect>,
    pub(crate) bounds: MenuRect,
}

impl MenuLayout {
    pub(crate) fn new(main: MenuRect) -> Self {
        Self {
            main,
            bounds: main,
            ..Self::default()
        }
    }

    pub(crate) fn include_submenu(&mut self, rect: MenuRect) {
        self.submenu = Some(rect);
        self.bounds = self.bounds.union(rect);
    }

    pub(crate) fn include_identity(&mut self, rect: MenuRect) {
        self.identity = Some(rect);
        self.bounds = self.bounds.union(rect);
    }

    pub(crate) fn include_tooltip(&mut self, rect: MenuRect) {
        self.tooltip = Some(rect);
        self.bounds = self.bounds.union(rect);
    }
}

/// Convert a logical menu rectangle into coordinates relative to `origin`.
pub(crate) fn local_to(rect: MenuRect, origin: MenuRect) -> MenuRect {
    MenuRect {
        x: rect.x - origin.x,
        y: rect.y - origin.y,
        ..rect
    }
}

/// Physical screen coordinates captured when the menu opens.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MenuPlacement {
    pub(crate) cursor_x: i32,
    pub(crate) cursor_y: i32,
    pub(crate) main_x: i32,
    pub(crate) main_y: i32,
    pub(crate) area_x: i32,
    pub(crate) area_y: i32,
    pub(crate) area_w: i32,
    pub(crate) area_h: i32,
    pub(crate) scale: f32,
}

impl MenuPlacement {
    pub(crate) fn new(
        cursor_x: i32,
        cursor_y: i32,
        main_w: f32,
        main_h: f32,
        scale: f32,
        area: (i32, i32, i32, i32),
    ) -> Self {
        let scale = scale.max(0.5);
        let (area_x, area_y, area_w, area_h) = area;
        let width = ((main_w * scale).ceil() as i32).clamp(1, area_w.max(1));
        let height = ((main_h * scale).ceil() as i32).clamp(1, area_h.max(1));
        let max_x = (area_x + area_w - width).max(area_x);
        let max_y = (area_y + area_h - height).max(area_y);
        let preferred_x = if cursor_x + width <= area_x + area_w {
            cursor_x
        } else {
            cursor_x - width
        };
        // Keep the menu bottom on the click point, including over the taskbar.
        let preferred_y = if cursor_y - height >= area_y {
            cursor_y - height
        } else {
            cursor_y
        };
        Self {
            cursor_x,
            cursor_y,
            main_x: preferred_x.clamp(area_x, max_x),
            main_y: preferred_y.clamp(area_y, max_y),
            area_x,
            area_y,
            area_w,
            area_h,
            scale,
        }
    }

    pub(crate) fn with_scale(self, scale: f32, main_w: f32, main_h: f32) -> Self {
        Self::new(
            self.cursor_x,
            self.cursor_y,
            main_w,
            main_h,
            scale,
            (self.area_x, self.area_y, self.area_w, self.area_h),
        )
    }

    pub(crate) fn logical_area(self) -> MenuRect {
        MenuRect::new(
            (self.area_x - self.main_x) as f32 / self.scale,
            (self.area_y - self.main_y) as f32 / self.scale,
            self.area_w as f32 / self.scale,
            self.area_h as f32 / self.scale,
        )
    }

    pub(crate) fn window_bounds(self, bounds: MenuRect) -> (i32, i32, i32, i32) {
        let left = self.main_x + (bounds.x * self.scale).floor() as i32;
        let top = self.main_y + (bounds.y * self.scale).floor() as i32;
        let right = self.main_x + (bounds.right() * self.scale).ceil() as i32;
        let bottom = self.main_y + (bounds.bottom() * self.scale).ceil() as i32;
        (left, top, (right - left).max(1), (bottom - top).max(1))
    }
}

/// Snap a logical coordinate to the nearest physical pixel.
pub(crate) fn snap_logical(value: f32, scale: f32) -> f32 {
    let scale = scale.max(0.5);
    (value * scale).round() / scale
}

pub(crate) fn panel_rect(rect: MenuRect, bounds: MenuRect, scale: f32) -> (i32, i32, i32, i32) {
    let origin_x = (bounds.x * scale).floor() as i32;
    let origin_y = (bounds.y * scale).floor() as i32;
    let left = (rect.x * scale).floor() as i32 - origin_x;
    let top = (rect.y * scale).floor() as i32 - origin_y;
    let right = (rect.right() * scale).ceil() as i32 - origin_x;
    let bottom = (rect.bottom() * scale).ceil() as i32 - origin_y;
    (left, top, right.max(left + 1), bottom.max(top + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_window_contains_only_main_panel() {
        let main = MenuRect::new(0., 0., 220., 480.);
        let layout = MenuLayout::new(main);
        assert_eq!(layout.bounds, main);
        assert!(layout.submenu.is_none());
        assert!(layout.identity.is_none());
        assert!(layout.tooltip.is_none());
    }

    #[test]
    fn right_submenu_does_not_move_main_panel() {
        let main = MenuRect::new(0., 0., 220., 480.);
        let mut layout = MenuLayout::new(main);
        layout.include_submenu(MenuRect::new(214., 120., 240., 180.));
        let local = local_to(main, layout.bounds);
        assert_eq!(local.x, 0.);
        assert_eq!(local.y, 0.);
        assert_eq!(layout.bounds.width, 454.);
        assert_eq!(layout.bounds.height, 480.);
    }

    #[test]
    fn left_submenu_preserves_main_screen_position() {
        let placement = MenuPlacement::new(1900, 1040, 220., 480., 1., (0, 0, 1920, 1040));
        let main = MenuRect::new(0., 0., 220., 480.);
        let mut layout = MenuLayout::new(main);
        layout.include_submenu(MenuRect::new(-234., 100., 240., 180.));
        let local = local_to(main, layout.bounds);
        let (window_x, window_y, _, _) = placement.window_bounds(layout.bounds);
        assert_eq!(
            window_x + (local.x * placement.scale).round() as i32,
            placement.main_x
        );
        assert_eq!(
            window_y + (local.y * placement.scale).round() as i32,
            placement.main_y
        );
    }

    #[test]
    fn left_submenu_preserves_main_screen_position_at_150_percent() {
        let placement = MenuPlacement::new(1900, 1040, 220., 480., 1.5, (0, 0, 1920, 1040));
        let main = MenuRect::new(0., 0., 220., 480.);
        let mut layout = MenuLayout::new(main);
        layout.include_submenu(MenuRect::new(-234., 100., 240., 180.));
        let local = local_to(main, layout.bounds);
        let (window_x, window_y, _, _) = placement.window_bounds(layout.bounds);
        assert_eq!(
            window_x + (local.x * placement.scale).round() as i32,
            placement.main_x
        );
        assert_eq!(
            window_y + (local.y * placement.scale).round() as i32,
            placement.main_y
        );
    }

    #[test]
    fn snap_logical_aligns_to_physical_pixel() {
        assert_eq!(snap_logical(-234.2, 1.5), -234.0);
        assert_eq!(snap_logical(10.4, 1.25), 10.4);
    }

    #[test]
    fn placement_supports_negative_monitor_coordinates() {
        let placement = MenuPlacement::new(-20, 1040, 220., 480., 1., (-1920, 0, 1920, 1040));
        assert!(placement.main_x < 0);
        assert!(placement.main_x >= -1920);
        assert!(placement.main_x + 220 <= 0);
        assert_eq!(placement.main_y, 560);
    }

    #[test]
    fn placement_converts_logical_dimensions_at_150_percent() {
        let placement = MenuPlacement::new(1900, 1040, 220., 480., 1.5, (0, 0, 1920, 1040));
        let main = MenuRect::new(0., 0., 220., 480.);
        let (_, _, width, height) = placement.window_bounds(main);
        assert_eq!(width, 330);
        assert_eq!(height, 720);
        assert_eq!(placement.main_x, 1570);
        assert_eq!(placement.main_y, 320);
    }

    #[test]
    fn tooltip_expansion_preserves_main_screen_position() {
        let placement = MenuPlacement::new(1800, 1040, 220., 480., 1., (0, 0, 1920, 1040));
        let main = MenuRect::new(0., 0., 220., 480.);
        let mut layout = MenuLayout::new(main);
        layout.include_tooltip(MenuRect::new(-308., 200., 300., 24.));
        let local = local_to(main, layout.bounds);
        let (window_x, _, _, _) = placement.window_bounds(layout.bounds);
        assert_eq!(
            window_x + (local.x * placement.scale).round() as i32,
            placement.main_x
        );
    }

    #[test]
    fn panel_region_has_no_external_padding() {
        let main = MenuRect::new(0., 0., 220., 480.);
        assert_eq!(panel_rect(main, main, 1.), (0, 0, 220, 480));
        assert_eq!(panel_rect(main, main, 1.5), (0, 0, 330, 720));
    }

    #[test]
    fn tray_menu_bottom_follows_cursor_over_taskbar() {
        // Cursor is inside a 40px bottom taskbar on a 1920x1080 monitor.
        let placement = MenuPlacement::new(1880, 1060, 220., 480., 1., (0, 0, 1920, 1080));
        assert_eq!(placement.main_x, 1660);
        assert_eq!(placement.main_y, 580);
        assert_eq!(placement.main_y + 480, placement.cursor_y);
    }

    #[test]
    fn tray_menu_moves_with_click_height_on_taskbar() {
        let higher = MenuPlacement::new(1880, 1048, 220., 480., 1., (0, 0, 1920, 1080));
        let lower = MenuPlacement::new(1880, 1072, 220., 480., 1., (0, 0, 1920, 1080));
        assert_eq!(higher.main_y + 480, higher.cursor_y);
        assert_eq!(lower.main_y + 480, lower.cursor_y);
        assert_eq!(lower.main_y - higher.main_y, 24);
    }

    #[test]
    fn host_origin_keeps_main_panel_on_screen() {
        let placement = MenuPlacement::new(1900, 1040, 220., 480., 1., (0, 0, 1920, 1040));
        let main = MenuRect::new(0., 0., 220., 480.);
        let host = MenuRect::new(-234., 0., 454., 480.);
        let local = local_to(main, host);
        let (window_x, window_y, width, height) = placement.window_bounds(host);
        assert_eq!(width, 454);
        assert_eq!(height, 480);
        assert_eq!(
            window_x + (local.x * placement.scale).round() as i32,
            placement.main_x
        );
        assert_eq!(
            window_y + (local.y * placement.scale).round() as i32,
            placement.main_y
        );
    }
}
