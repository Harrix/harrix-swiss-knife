//! Windows shell helpers for the Harrix Swiss Knife Rust tray experiment.

pub mod app_icon;
pub mod menu_draw;
pub mod menu_icon;
pub mod single_instance;
pub mod svg_raster;
pub mod tray;
pub mod ui_font;
pub mod window_vis;

pub use app_icon::apply_to_windows as apply_window_icons;
pub use svg_raster::{svg_bytes_to_rgba, svg_file_to_rgba};
pub use single_instance::{InstanceRole, claim_instance};
pub use tray::{
    Labels, MenuItem, TrayEvent, hide as hide_tray, set_handler, show as show_tray,
};
pub use window_vis::{hide_gpui_windows, show_gpui_windows};
