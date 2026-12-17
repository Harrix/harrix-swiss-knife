//! Show / hide GPUI (`Zed::Window`) HWNDs without destroying them.

use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowThreadProcessId, SW_HIDE, SW_SHOW, ShowWindow,
};
use windows::core::BOOL;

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

/// Hide every GPUI window in this process (keeps HWND alive).
pub fn hide_gpui_windows() -> usize {
    each_gpui_hwnd(|h| unsafe {
        let _ = ShowWindow(h, SW_HIDE);
    })
}

/// Show every GPUI window in this process.
pub fn show_gpui_windows() -> usize {
    each_gpui_hwnd(|h| unsafe {
        let _ = ShowWindow(h, SW_SHOW);
    })
}
