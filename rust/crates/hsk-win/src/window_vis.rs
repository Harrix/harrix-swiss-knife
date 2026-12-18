//! Show / hide individual GPUI (`Zed::Window`) HWNDs without destroying them.
//!
//! Each app window must be toggled by title — never all at once — so Commands
//! and Vector Icons stay independent.

use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowTextW, GetWindowThreadProcessId, ShowWindow, SW_HIDE,
    SW_SHOW,
};

struct FindByTitle {
    needle: Vec<u16>,
    found: Option<isize>,
}

unsafe extern "system" fn collect_gpui(h: HWND, l: LPARAM) -> BOOL {
    let out = unsafe { &mut *(l.0 as *mut Vec<isize>) };
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(h, Some(&mut pid));
    }
    let mut name = [0u16; 32];
    let n = unsafe { GetClassNameW(h, &mut name) };
    if pid == unsafe { GetCurrentProcessId() }
        && String::from_utf16_lossy(&name[..n.max(0) as usize]) == "Zed::Window"
    {
        out.push(h.0 as isize);
    }
    BOOL(1)
}

unsafe extern "system" fn find_titled_gpui(h: HWND, l: LPARAM) -> BOOL {
    let state = unsafe { &mut *(l.0 as *mut FindByTitle) };
    if state.found.is_some() {
        return BOOL(0);
    }
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(h, Some(&mut pid));
    }
    if pid != unsafe { GetCurrentProcessId() } {
        return BOOL(1);
    }
    let mut class = [0u16; 32];
    let class_n = unsafe { GetClassNameW(h, &mut class) };
    if String::from_utf16_lossy(&class[..class_n.max(0) as usize]) != "Zed::Window" {
        return BOOL(1);
    }
    let mut text = [0u16; 512];
    let text_n = unsafe { GetWindowTextW(h, &mut text) };
    if text_n <= 0 {
        return BOOL(1);
    }
    let title = &text[..text_n as usize];
    if title == state.needle.as_slice() {
        state.found = Some(h.0 as isize);
        return BOOL(0);
    }
    BOOL(1)
}

fn each_gpui_hwnd(mut f: impl FnMut(HWND)) -> usize {
    let mut windows: Vec<isize> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect_gpui), LPARAM(&mut windows as *mut _ as isize));
    }
    for h in windows.iter().copied() {
        f(HWND(h as *mut _));
    }
    windows.len()
}

/// HWND of this process's GPUI (`Zed::Window`) window whose title equals `title`.
pub fn gpui_hwnd_for_title(title: &str) -> Option<HWND> {
    let mut state = FindByTitle {
        needle: title.encode_utf16().collect(),
        found: None,
    };
    unsafe {
        let _ = EnumWindows(
            Some(find_titled_gpui),
            LPARAM(&mut state as *mut _ as isize),
        );
    }
    state.found.map(|h| HWND(h as *mut _))
}

/// Hide the GPUI window whose title equals `title` (keeps HWND alive).
pub fn hide_gpui_window(title: &str) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
    true
}

/// Show the GPUI window whose title equals `title`.
pub fn show_gpui_window(title: &str) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
    }
    true
}

/// Hide every GPUI window in this process (keeps HWNDs alive).
///
/// Prefer [`hide_gpui_window`] so app windows stay independent.
pub fn hide_gpui_windows() -> usize {
    each_gpui_hwnd(|h| unsafe {
        let _ = ShowWindow(h, SW_HIDE);
    })
}

/// Show every GPUI window in this process.
///
/// Prefer [`show_gpui_window`] so app windows stay independent.
pub fn show_gpui_windows() -> usize {
    each_gpui_hwnd(|h| unsafe {
        let _ = ShowWindow(h, SW_SHOW);
    })
}
