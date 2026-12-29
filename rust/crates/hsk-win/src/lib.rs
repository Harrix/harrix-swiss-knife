//! Windows shell helpers for the Harrix Swiss Knife Rust tray experiment.

pub mod app_icon;
pub mod drag_move;
pub mod hotkey;
pub mod menu_icon;
pub mod open_dialog;
pub mod raster_ops;
pub mod save_dialog;
pub mod screen_capture;
pub mod single_instance;
pub mod snap_rects;
pub mod svg_raster;
pub mod system_menu;
pub mod text_draw;
pub mod text_tile;
pub mod tray;
pub mod wic_image;
pub mod window_placement;
pub mod window_vis;

pub use app_icon::{
    apply_to_windows as apply_window_icons, ensure_app_user_model_id, prepare_window_icons,
};
pub use drag_move::{install_smooth_window_drag, shutdown_smooth_window_drag};
pub use hotkey::{shutdown_action_hotkey, spawn_action_hotkey, spawn_action_hotkeys};
pub use menu_icon::emoji_to_bgra;
pub use screen_capture::{
    capture_all_screens, capture_screen, list_screens, monitor_rect_at, virtual_screen_bounds,
    work_area_at, CapturedScreen, ScreenInfo,
};
pub use single_instance::{claim_instance, InstanceRole};
pub use svg_raster::{
    svg_bytes_to_rgba, svg_bytes_to_rgba_scaled, svg_bytes_to_rgba_scaled_color, svg_file_to_rgba,
};
pub use system_menu::{
    install_caption_system_menu, popup_system_menu, popup_system_menu_for_title,
};
pub use text_draw::draw_text_rgba;
pub use tray::{
    hide as hide_tray, request_quit as quit_tray, set_handler, show as show_tray, Labels, MenuItem,
    TrayEvent,
};
pub use wic_image::thumbnail_rgba;
pub use window_placement::{
    compute_app_window_placement, compute_default_app_window_placement, AppWindowPlacement,
    WorkArea, STANDARD_ASPECT_RATIO, STANDARD_WIDTH,
};
pub use window_vis::{
    activate_gpui_window, clear_gpui_window_topmost, cursor_pos, destroy_gpui_windows,
    foreground_is_tray_menu, gpui_popup_scale, gpui_window_maximized, gpui_window_minimized,
    gpui_window_rect, gpui_window_visible, hide_gpui_window, hide_gpui_windows,
    hide_visible_gpui_windows, keep_dialog_resize_frame, lock_dialog_frame, monitor_id_at,
    place_gpui_client_window, place_gpui_topmost_window, place_gpui_window, position_gpui_popup,
    prepare_gpui_fab_window, prepare_gpui_popup, print_file, redraw_gpui_window,
    restore_gpui_windows, scale_factor_at, set_gpui_popup_regions, set_gpui_window_hit_rects,
    set_gpui_window_topmost, show_gpui_window, show_gpui_windows, tray_menu_visible,
};

/// Drop tray, hotkeys, subclasses, and leftover GPUI HWNDs before process exit.
pub fn shutdown_tray_process() {
    hide_tray();
    shutdown_action_hotkey();
    shutdown_smooth_window_drag();
    destroy_gpui_windows();
    quit_tray();
    // WARP releases a thread-pool timer while DLLs detach. After the tray threads
    // stop, that release raises STATUS_INVALID_PARAMETER, so the process ends here.
    unsafe {
        let _ = windows::Win32::System::Threading::TerminateProcess(
            windows::Win32::System::Threading::GetCurrentProcess(),
            0,
        );
    }
}
