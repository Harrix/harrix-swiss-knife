//! Windows shell helpers for the Harrix Swiss Knife Rust tray experiment.

pub mod app_icon;
pub mod menu_icon;
pub mod screen_capture;
pub mod single_instance;
pub mod svg_raster;
pub mod system_menu;
pub mod tray;
pub mod window_placement;
pub mod window_vis;

pub use app_icon::apply_to_windows as apply_window_icons;
pub use screen_capture::{CapturedScreen, ScreenInfo, capture_screen, list_screens};
pub use single_instance::{claim_instance, InstanceRole};
pub use svg_raster::{svg_bytes_to_rgba, svg_file_to_rgba};
pub use system_menu::{
    install_caption_system_menu, popup_system_menu, popup_system_menu_for_title,
};
pub use tray::{hide as hide_tray, set_handler, show as show_tray, Labels, MenuItem, TrayEvent};
pub use window_placement::{
    compute_app_window_placement, compute_default_app_window_placement, AppWindowPlacement,
    WorkArea, STANDARD_ASPECT_RATIO, STANDARD_WIDTH,
};
pub use window_vis::{hide_gpui_window, hide_gpui_windows, show_gpui_window, show_gpui_windows};
