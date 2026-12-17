//! Windows shell helpers for the Harrix Swiss Knife Rust tray experiment.

pub mod single_instance;
pub mod tray;

pub use single_instance::{InstanceRole, claim_instance};
pub use tray::{
    Labels, MenuItem, TrayEvent, hide as hide_tray, set_handler, show as show_tray,
};
