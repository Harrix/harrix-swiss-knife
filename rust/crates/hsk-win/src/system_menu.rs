//! Native window system menu (Restore / Move / Size / Minimize / Maximize / Close).
//!
//! The caption icon sits in GPUI's drag region (`HTCAPTION`), so a click never
//! becomes a reliable client mouse-down. Subclass the HWND and let
//! `DefWindowProc` open the real system menu (`SC_KEYMENU`, same as Alt+Space).

use std::collections::HashMap;
use std::sync::Mutex;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetDC, GetDeviceCaps, ReleaseDC, ScreenToClient, LOGPIXELSX,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, DefWindowProcW, GetWindowLongPtrW, PostMessageW, SetWindowLongPtrW,
    GWLP_WNDPROC, HTCAPTION, WNDPROC, WM_NCLBUTTONDBLCLK, WM_NCLBUTTONDOWN, WM_NCRBUTTONDOWN,
    WM_SYSCOMMAND,
};

use crate::window_vis::gpui_hwnd_for_title;

/// `WM_SYSCOMMAND` / Alt+Space — `DefWindowProc` opens the system menu.
const SC_KEYMENU: usize = 0xF100;
const VK_SPACE: isize = 0x20;
/// Logical hit box: title-bar padding (12) + icon (32) + a little slack.
const ICON_HIT_X: f32 = 48.;
const ICON_HIT_Y: f32 = 36.;

static PREV_PROC: Mutex<Option<HashMap<isize, isize>>> = Mutex::new(None);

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

fn screen_point(lparam: LPARAM) -> POINT {
    POINT {
        x: (lparam.0 as u32 & 0xFFFF) as i16 as i32,
        y: ((lparam.0 as u32 >> 16) & 0xFFFF) as i16 as i32,
    }
}

fn click_on_caption_icon(hwnd: HWND, lparam: LPARAM) -> bool {
    let mut pt = screen_point(lparam);
    unsafe {
        let _ = ScreenToClient(hwnd, &mut pt);
    }
    let scale = dpi_scale();
    pt.x >= 0
        && pt.y >= 0
        && (pt.x as f32) < ICON_HIT_X * scale
        && (pt.y as f32) < ICON_HIT_Y * scale
}

fn post_system_menu(hwnd: HWND) {
    unsafe {
        let _ = PostMessageW(
            Some(hwnd),
            WM_SYSCOMMAND,
            WPARAM(SC_KEYMENU),
            LPARAM(VK_SPACE),
        );
    }
}

unsafe extern "system" fn caption_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let prev = PREV_PROC
        .lock()
        .ok()
        .and_then(|map| map.as_ref().and_then(|map| map.get(&(hwnd.0 as isize)).copied()));
    let caption_click = matches!(
        msg,
        x if x == WM_NCLBUTTONDOWN || x == WM_NCRBUTTONDOWN || x == WM_NCLBUTTONDBLCLK
    ) && wparam.0 as u32 == HTCAPTION
        && click_on_caption_icon(hwnd, lparam);
    if caption_click {
        post_system_menu(hwnd);
        return LRESULT(0);
    }
    if let Some(prev) = prev {
        let proc: WNDPROC = unsafe { std::mem::transmute(prev) };
        unsafe { CallWindowProcW(proc, hwnd, msg, wparam, lparam) }
    } else {
        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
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
        SetWindowLongPtrW(hwnd, GWLP_WNDPROC, ours);
        map.insert(key, prev);
    }
}

/// Ask `DefWindowProc` to open the system menu for the foreground window.
pub fn popup_system_menu() {
    unsafe {
        let hwnd = windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow();
        if hwnd.0.is_null() {
            return;
        }
        post_system_menu(hwnd);
    }
}

/// Open the system menu for the GPUI window whose title equals `title`.
pub fn popup_system_menu_for_title(title: &str) {
    if let Some(hwnd) = gpui_hwnd_for_title(title) {
        post_system_menu(hwnd);
    } else {
        popup_system_menu();
    }
}
