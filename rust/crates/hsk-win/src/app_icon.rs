//! Apply `app.ico` to GPUI windows (taskbar / caption), like rustyfiles `rf_win::app_icon`.

use std::path::Path;

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GCLP_HICON, GCLP_HICONSM, GetClassNameW, GetWindowThreadProcessId, HICON,
    ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_DEFAULTCOLOR, LR_LOADFROMFILE, LoadImageW,
    SMTO_ABORTIFHUNG, SendMessageTimeoutW, SetClassLongPtrW, WM_SETICON,
};
use windows::core::{BOOL, PCWSTR};

fn wide(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn load_icon(path: Option<&Path>, size: i32) -> Option<HICON> {
    unsafe {
        if let Some(path) = path {
            let w = wide(path);
            return LoadImageW(
                None,
                PCWSTR(w.as_ptr()),
                IMAGE_ICON,
                size,
                size,
                LR_LOADFROMFILE | LR_DEFAULTCOLOR,
            )
            .ok()
            .map(|h| HICON(h.0));
        }
        let module = GetModuleHandleW(None).ok()?;
        LoadImageW(
            Some(module.into()),
            PCWSTR(1usize as *const u16),
            IMAGE_ICON,
            size,
            size,
            LR_DEFAULTCOLOR,
        )
        .ok()
        .map(|h| HICON(h.0))
    }
}

/// Set the process window-class icon and every open `Zed::Window` (GPUI) to `ico_path`.
pub fn apply_to_windows(ico_path: Option<&Path>) -> usize {
    unsafe extern "system" fn cb(h: HWND, l: LPARAM) -> BOOL {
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

    let (Some(big), Some(small)) = (load_icon(ico_path, 32), load_icon(ico_path, 16)) else {
        return 0;
    };
    let mut windows: Vec<isize> = Vec::new();
    for _ in 0..20 {
        windows.clear();
        unsafe {
            let _ = EnumWindows(Some(cb), LPARAM(&mut windows as *mut _ as isize));
        }
        if !windows.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    for (i, &h) in windows.iter().enumerate() {
        let h = HWND(h as *mut _);
        unsafe {
            if i == 0 {
                SetClassLongPtrW(h, GCLP_HICON, big.0 as isize);
                SetClassLongPtrW(h, GCLP_HICONSM, small.0 as isize);
            }
            for (kind, icon) in [(ICON_BIG, big), (ICON_SMALL, small)] {
                let _ = SendMessageTimeoutW(
                    h,
                    WM_SETICON,
                    WPARAM(kind as usize),
                    LPARAM(icon.0 as isize),
                    SMTO_ABORTIFHUNG,
                    500,
                    None,
                );
            }
        }
    }
    windows.len()
}
