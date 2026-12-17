//! Windows shell helpers for the Harrix Swiss Knife Rust tray experiment.

pub mod app_icon;
pub mod single_instance;
pub mod tray;

pub use app_icon::apply_to_windows as apply_window_icons;
pub use single_instance::{InstanceRole, claim_instance};
pub use tray::{
    Labels, MenuItem, TrayEvent, hide as hide_tray, set_handler, show as show_tray,
};
