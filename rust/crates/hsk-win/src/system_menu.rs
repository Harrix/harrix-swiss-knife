//! Native window system menu (Restore / Move / Size / Minimize / Maximize / Close).
//!
//! The caption icon is inside GPUI's client area. `TrackPopupMenu` on that click
//! returns immediately (`ERROR_INVALID_MENU_HANDLE`), so the menu never stays up.
//! Subclass the HWND, swallow the icon press, and on release ask `DefWindowProc`
//! for Alt+Space (`SC_KEYMENU`). That is the real system menu.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetDC, GetDeviceCaps, ReleaseDC, ScreenToClient, LOGPIXELSX};
use windows::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, DefWindowProcW, GetForegroundWindow, GetWindowLongPtrW, PostMessageW,
    SetForegroundWindow, SetWindowLongPtrW, GWLP_WNDPROC, HTCAPTION, SC_KEYMENU, WM_APP,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_NCDESTROY, WM_NCLBUTTONDBLCLK, WM_NCLBUTTONDOWN,
    WM_NCLBUTTONUP, WM_NCRBUTTONDOWN, WM_NCRBUTTONUP, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SYSCOMMAND,
    WNDPROC,
};

use crate::window_vis::gpui_hwnd_for_title;

/// Logical hit box covering the caption icon (title-bar padding + 32px icon).
const ICON_HIT_X: f32 = 64.;
const ICON_HIT_Y: f32 = 40.;

static PREV_PROC: Mutex<Option<HashMap<isize, isize>>> = Mutex::new(None);
static ICON_ARMED: AtomicBool = AtomicBool::new(false);

/// Posted after the caption-icon click finishes, so the menu is not opened
/// from inside the mouse message that would dismiss it.
const WM_HSK_SYSMENU: u32 = WM_APP + 0x4853;

fn dpi_scale() -> f32 {
    unsafe {
        let hdc = GetDC(None);
        if hdc.is_invalid() {
            return 1.0;
        }
        let dpi = GetDeviceCaps(Some(hdc), LOGPIXELSX);
        let _ = ReleaseDC(None, hdc);
        if dpi > 0 {
            (dpi as f32 / 96.0).max(1.0)
        } else {
            1.0
        }
    }
}

fn in_icon_client(pt: POINT) -> bool {
    let scale = dpi_scale();
    pt.x >= 0
        && pt.y >= 0
        && (pt.x as f32) < ICON_HIT_X * scale
        && (pt.y as f32) < ICON_HIT_Y * scale
}

fn nc_client_point(hwnd: HWND, lparam: LPARAM) -> POINT {
    let mut pt = POINT {
        x: (lparam.0 as u32 & 0xFFFF) as i16 as i32,
        y: ((lparam.0 as u32 >> 16) & 0xFFFF) as i16 as i32,
    };
    unsafe {
        let _ = ScreenToClient(hwnd, &mut pt);
    }
    pt
}

fn client_point(lparam: LPARAM) -> POINT {
    POINT {
        x: (lparam.0 as u32 & 0xFFFF) as i16 as i32,
        y: ((lparam.0 as u32 >> 16) & 0xFFFF) as i16 as i32,
    }
}

fn show_system_menu(hwnd: HWND) {
    unsafe {
        let _ = SetForegroundWindow(hwnd);
        let _ = DefWindowProcW(
            hwnd,
            WM_SYSCOMMAND,
            WPARAM(SC_KEYMENU as usize),
            LPARAM(b' ' as isize),
        );
    }
}

fn icon_hit(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> bool {
    let nc = matches!(
        msg,
        WM_NCLBUTTONDOWN | WM_NCRBUTTONDOWN | WM_NCLBUTTONUP | WM_NCRBUTTONUP | WM_NCLBUTTONDBLCLK
    );
    if nc {
        if wparam.0 as u32 != HTCAPTION {
            return false;
        }
        return in_icon_client(nc_client_point(hwnd, lparam));
    }
    let client = matches!(
        msg,
        WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONUP
    );
    client && in_icon_client(client_point(lparam))
}

fn is_button_down(msg: u32) -> bool {
    matches!(
        msg,
        WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_NCLBUTTONDOWN | WM_NCRBUTTONDOWN | WM_NCLBUTTONDBLCLK
    )
}

fn is_button_up(msg: u32) -> bool {
    matches!(
        msg,
        WM_LBUTTONUP | WM_RBUTTONUP | WM_NCLBUTTONUP | WM_NCRBUTTONUP
    )
}

unsafe extern "system" fn caption_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_HSK_SYSMENU {
        show_system_menu(hwnd);
        return LRESULT(0);
    }
    let prev = PREV_PROC.lock().ok().and_then(|map| {
        map.as_ref()
            .and_then(|map| map.get(&(hwnd.0 as isize)).copied())
    });
    // Open on button-up, after the click that would dismiss a menu is gone.
    // Swallow the matching button-down so GPUI does not drag the caption.
    if is_button_down(msg) && icon_hit(hwnd, msg, wparam, lparam) {
        ICON_ARMED.store(true, Ordering::Relaxed);
        return LRESULT(0);
    }
    if is_button_down(msg) {
        ICON_ARMED.store(false, Ordering::Relaxed);
    }
    if is_button_up(msg) && ICON_ARMED.swap(false, Ordering::Relaxed) {
        if icon_hit(hwnd, msg, wparam, lparam) {
            unsafe {
                let _ = PostMessageW(Some(hwnd), WM_HSK_SYSMENU, WPARAM(0), LPARAM(0));
            }
        }
        return LRESULT(0);
    }
    if msg == WM_NCDESTROY {
        restore_hwnd(hwnd);
    }
    if let Some(prev) = prev {
        let proc: WNDPROC = unsafe { std::mem::transmute(prev) };
        unsafe { CallWindowProcW(proc, hwnd, msg, wparam, lparam) }
    } else {
        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }
}

fn ours_proc() -> isize {
    caption_wndproc as *const () as usize as isize
}

fn restore_hwnd(hwnd: HWND) {
    let key = hwnd.0 as isize;
    let prev = PREV_PROC
        .lock()
        .ok()
        .and_then(|mut guard| guard.as_mut().and_then(|map| map.remove(&key)));
    let Some(prev) = prev else {
        return;
    };
    unsafe {
        if GetWindowLongPtrW(hwnd, GWLP_WNDPROC) == ours_proc() {
            let _ = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, prev);
        }
    }
}

/// Restore caption subclasses so process teardown does not enter this proc.
pub fn shutdown_caption_system_menu() {
    let keys: Vec<isize> = PREV_PROC
        .lock()
        .ok()
        .and_then(|guard| guard.as_ref().map(|map| map.keys().copied().collect()))
        .unwrap_or_default();
    for key in keys {
        restore_hwnd(HWND(key as *mut _));
    }
}

/// Subclass the GPUI window `title` so a caption-icon click opens the system menu.
pub fn install_caption_system_menu(title: &str) {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return;
    };
    let key = hwnd.0 as isize;
    let mut guard = match PREV_PROC.lock() {
        Ok(guard) => guard,
        Err(_) => return,
    };
    let map = guard.get_or_insert_with(HashMap::new);
    if map.contains_key(&key) {
        return;
    }
    unsafe {
        let prev = GetWindowLongPtrW(hwnd, GWLP_WNDPROC);
        let ours = caption_wndproc as *const () as usize as isize;
        if prev == 0 || prev == ours {
            return;
        }
        let _ = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, ours);
        map.insert(key, prev);
    }
}

/// Open the system menu for the foreground window.
pub fn popup_system_menu() {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return;
        }
        show_system_menu(hwnd);
    }
}

/// Open the system menu for the GPUI window whose title equals `title`.
pub fn popup_system_menu_for_title(title: &str) {
    if let Some(hwnd) = gpui_hwnd_for_title(title) {
        show_system_menu(hwnd);
    } else {
        popup_system_menu();
    }
}
