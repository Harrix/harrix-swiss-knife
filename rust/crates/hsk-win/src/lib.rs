//! Windows shell helpers for the Harrix Swiss Knife Rust tray experiment.

pub mod app_icon;
pub mod drag_move;
pub mod hotkey;
pub mod menu_icon;
pub mod screen_capture;
pub mod single_instance;
pub mod svg_raster;
pub mod system_menu;
pub mod text_draw;
pub mod tray;
pub mod window_placement;
pub mod window_vis;

pub use app_icon::apply_to_windows as apply_window_icons;
pub use drag_move::install_smooth_window_drag;
pub use hotkey::spawn_action_hotkey;
pub use menu_icon::emoji_to_bgra;
pub use screen_capture::{
    capture_all_screens, capture_screen, list_screens, monitor_rect_at, virtual_screen_bounds,
    work_area_at, CapturedScreen, ScreenInfo,
};
pub use single_instance::{claim_instance, InstanceRole};
pub use svg_raster::{svg_bytes_to_rgba, svg_bytes_to_rgba_scaled, svg_file_to_rgba};
pub use system_menu::{
    install_caption_system_menu, popup_system_menu, popup_system_menu_for_title,
};
pub use text_draw::draw_text_rgba;
pub use tray::{hide as hide_tray, set_handler, show as show_tray, Labels, MenuItem, TrayEvent};
pub use window_placement::{
    compute_app_window_placement, compute_default_app_window_placement, AppWindowPlacement,
    WorkArea, STANDARD_ASPECT_RATIO, STANDARD_WIDTH,
};
pub use window_vis::{
    activate_gpui_window, cursor_pos, gpui_popup_scale, gpui_window_minimized, gpui_window_rect,
    gpui_window_visible, hide_gpui_window, hide_gpui_windows, hide_visible_gpui_windows,
    monitor_id_at, place_gpui_window, position_gpui_popup, prepare_gpui_fab_window,
    prepare_gpui_popup, print_file, restore_gpui_windows, scale_factor_at, set_gpui_popup_regions,
    set_gpui_window_hit_rects, show_gpui_window, show_gpui_windows,
};
