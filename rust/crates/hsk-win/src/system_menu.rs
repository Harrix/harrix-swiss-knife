//! Native window system menu (Restore / Move / Size / Minimize / Maximize / Close).
//!
//! Matches Python `win11_caption._popup_system_menu` for caption-icon clicks.

use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnableMenuItem, GetCursorPos, GetForegroundWindow, GetSystemMenu, IsZoomed, PostMessageW,
    SetForegroundWindow, TrackPopupMenu, HMENU, MF_BYCOMMAND, MF_ENABLED, MF_GRAYED, SC_CLOSE,
    SC_MAXIMIZE, SC_MINIMIZE, SC_MOVE, SC_RESTORE, SC_SIZE, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    WM_NULL, WM_SYSCOMMAND,
};

use crate::window_vis::gpui_hwnd_for_title;

fn set_menu_item(menu: HMENU, command: u32, enabled: bool) {
    let flags = MF_BYCOMMAND | if enabled { MF_ENABLED } else { MF_GRAYED };
    unsafe {
        let _ = EnableMenuItem(menu, command, flags);
    }
}

/// Pop the Win32 system menu under the cursor for the foreground window.
pub fn popup_system_menu() {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return;
        }
        popup_system_menu_for(hwnd);
    }
}

/// Pop the Win32 system menu for the GPUI window whose title equals `title`.
///
/// Prefer this over [`popup_system_menu`]: caption clicks must target the
/// Commands / Icons HWND, not whatever `GetForegroundWindow` happens to return.
pub fn popup_system_menu_for_title(title: &str) {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        popup_system_menu();
        return;
    };
    popup_system_menu_for(hwnd);
}

/// Pop the Win32 system menu under the cursor for `hwnd`.
pub fn popup_system_menu_for(hwnd: HWND) {
    unsafe {
        let menu = GetSystemMenu(hwnd, false);
        if menu.is_invalid() {
            return;
        }
        let zoomed = IsZoomed(hwnd).as_bool();
        set_menu_item(menu, SC_RESTORE, zoomed);
        set_menu_item(menu, SC_MOVE, !zoomed);
        set_menu_item(menu, SC_SIZE, !zoomed);
        set_menu_item(menu, SC_MINIMIZE, true);
        set_menu_item(menu, SC_MAXIMIZE, !zoomed);
        set_menu_item(menu, SC_CLOSE, true);

        let mut point = POINT::default();
        let _ = GetCursorPos(&mut point);
        let _ = SetForegroundWindow(hwnd);
        let command = TrackPopupMenu(
            menu,
            TPM_RIGHTBUTTON | TPM_RETURNCMD,
            point.x,
            point.y,
            Some(0),
            hwnd,
            None,
        );
        // Dismiss workaround used by classic Win32 caption menus.
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        if command.0 != 0 {
            let _ = PostMessageW(
                Some(hwnd),
                WM_SYSCOMMAND,
                WPARAM(command.0 as usize),
                LPARAM(0),
            );
        }
    }
}
