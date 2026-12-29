//! Show / hide individual GPUI (`Zed::Window`) HWNDs without destroying them.
//!
//! Each app window must be toggled by title — never all at once — so Commands
//! and Vector Icons stay independent.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::LazyLock;
use std::thread;
use std::time::Duration;

use parking_lot::Mutex;
use windows::core::BOOL;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, CombineRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject, MonitorFromPoint,
    RedrawWindow, SetWindowRgn, HMONITOR, MONITOR_DEFAULTTONEAREST, RDW_ALLCHILDREN,
    RDW_INVALIDATE, RDW_UPDATENOW, RGN_OR,
};
use windows::Win32::System::Threading::{
    AttachThreadInput, GetCurrentProcessId, GetCurrentThreadId,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, GetActiveWindow, IsWindowEnabled, SetActiveWindow, SetFocus,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, BringWindowToTop, DestroyWindow, EnumWindows, GetClassNameW,
    GetClientRect, GetCursorPos, GetForegroundWindow, GetWindow, GetWindowLongW, GetWindowRect,
    GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, IsZoomed,
    SetForegroundWindow, SetWindowLongPtrW, SetWindowLongW, SetWindowPos, ShowWindow,
    GWLP_HWNDPARENT, GWL_EXSTYLE, GWL_STYLE, GW_OWNER, HWND_NOTOPMOST, HWND_TOPMOST,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOREDRAW, SWP_NOSIZE, SWP_NOZORDER,
    SWP_SHOWWINDOW, SW_HIDE, SW_RESTORE, SW_SHOW, WS_BORDER, WS_CAPTION, WS_DLGFRAME,
    WS_EX_CLIENTEDGE, WS_EX_DLGMODALFRAME, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_WINDOWEDGE, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_POPUP, WS_THICKFRAME,
};

/// Main window that was blocked last by a dialog or a request toast.
static LAST_OWNER: AtomicIsize = AtomicIsize::new(0);

static DISABLED_OWNERS: LazyLock<Mutex<HashMap<isize, u32>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// App Fluent dark mode. GPUI Windows paints Mica from the OS appearance, so a
/// light Windows theme otherwise leaves dark translucent fills washed gray.
static APP_DARK: AtomicBool = AtomicBool::new(false);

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

fn set_hwnd_dark_mode(hwnd: HWND, dark: bool) {
    let enabled = BOOL(i32::from(dark));
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&enabled as *const BOOL).cast(),
            std::mem::size_of_val(&enabled) as u32,
        );
        // Mica picks up the new frame only after DWM rebuilds the non-client area.
        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

/// Remember the app Fluent theme and paint every GPUI HWND frame for that mode.
///
/// Matches Python `set_window_dark_mode`: Mica, border, and shadow follow
/// `ui_theme` even when Windows itself is in light mode.
pub fn set_app_dark_mode(dark: bool) {
    APP_DARK.store(dark, Ordering::Relaxed);
    apply_app_window_theme();
}

/// Apply the stored Fluent theme to every open GPUI window.
pub fn apply_app_window_theme() {
    let dark = APP_DARK.load(Ordering::Relaxed);
    each_gpui_hwnd(|hwnd| set_hwnd_dark_mode(hwnd, dark));
}

/// Destroy leftover GPUI HWNDs while the process thread pool is still alive.
pub fn destroy_gpui_windows() {
    each_gpui_hwnd(|hwnd| unsafe {
        if IsWindow(Some(hwnd)).as_bool() {
            let _ = DestroyWindow(hwnd);
        }
    });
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

/// Whether the foreground window is this process's tray menu popup.
///
/// The custom tray menu is a `WS_POPUP` tool window. After it is shown, a click
/// on another window or the desktop can move the foreground away without sending
/// `WM_ACTIVATE`, so the menu has to watch the foreground window itself.
pub fn foreground_is_tray_menu() -> bool {
    let foreground = unsafe { GetForegroundWindow() };
    hwnd_is_our_gpui(foreground)
        && unsafe { IsWindowVisible(foreground) }.as_bool()
        && hwnd_title(foreground).starts_with("Tray menu")
}

/// Whether a tray menu popup is currently visible.
pub fn tray_menu_visible() -> bool {
    let mut visible = false;
    each_gpui_hwnd(|hwnd| {
        if !visible
            && unsafe { IsWindowVisible(hwnd) }.as_bool()
            && hwnd_title(hwnd).starts_with("Tray menu")
        {
            visible = true;
        }
    });
    visible
}

/// Whether the GPUI window with `title` is currently visible.
pub fn gpui_window_visible(title: &str) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe { IsWindowVisible(hwnd) }.as_bool()
}

/// Whether the GPUI window with `title` is minimized.
pub fn gpui_window_minimized(title: &str) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe { IsIconic(hwnd) }.as_bool()
}

/// Grow a titled GPUI window until its client area matches `client_w`×`client_h`.
///
/// GPUI currently opens some Windows dialogs shorter than the requested client
/// size, which clips the bottom padding under the footer buttons. The window
/// stays centered on its current midpoint. A client that is already large
/// enough is left unchanged.
pub fn fit_gpui_client_size(title: &str, client_w: i32, client_h: i32) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    let client_w = client_w.max(1);
    let client_h = client_h.max(1);
    unsafe {
        let mut window_rect = RECT::default();
        let mut client_rect = RECT::default();
        if GetWindowRect(hwnd, &mut window_rect).is_err()
            || GetClientRect(hwnd, &mut client_rect).is_err()
        {
            return false;
        }
        let have_w = (client_rect.right - client_rect.left).max(1);
        let have_h = (client_rect.bottom - client_rect.top).max(1);
        if have_w >= client_w && have_h >= client_h {
            return true;
        }
        let chrome_w = (window_rect.right - window_rect.left) - have_w;
        let chrome_h = (window_rect.bottom - window_rect.top) - have_h;
        let new_w = client_w.max(have_w) + chrome_w;
        let new_h = client_h.max(have_h) + chrome_h;
        let old_w = window_rect.right - window_rect.left;
        let old_h = window_rect.bottom - window_rect.top;
        let x = window_rect.left - (new_w - old_w) / 2;
        let y = window_rect.top - (new_h - old_h) / 2;
        SetWindowPos(
            hwnd,
            None,
            x,
            y,
            new_w,
            new_h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        )
        .is_ok()
    }
}

/// Keep a Close-only dialog resizable without a maximize box.
///
/// GPUI adds `WS_MAXIMIZEBOX` together with `WS_THICKFRAME`. Dialog chrome hides
/// caption buttons, but the maximize style still lets a double-click fill the
/// screen. Python `QDialog`s resize and stay unmaximized. App windows that still
/// have a minimize box are left unchanged.
pub fn keep_dialog_resize_frame(title: &str) -> bool {
    apply_close_only_frame(title, true)
}

/// Keep a Close-only dialog at a fixed size: no thick frame and no maximize box.
pub fn lock_dialog_frame(title: &str) -> bool {
    apply_close_only_frame(title, false)
}

fn apply_close_only_frame(title: &str, resizable: bool) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        if style & WS_MINIMIZEBOX.0 != 0 {
            return true;
        }
        let mut new_style = style & !WS_MAXIMIZEBOX.0;
        if resizable {
            new_style |= WS_THICKFRAME.0;
        } else {
            new_style &= !WS_THICKFRAME.0;
        }
        if new_style != style {
            SetWindowLongW(hwnd, GWL_STYLE, new_style as i32);
            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
    true
}

/// Set the client height of `hwnd` in physical pixels, keeping its width.
///
/// With `keep_center` the window shrinks or grows around its middle, otherwise
/// its top edge stays in place.
pub fn set_client_height(hwnd: isize, client_h: i32, keep_center: bool) -> bool {
    let hwnd = HWND(hwnd as *mut _);
    unsafe {
        let mut window_rect = RECT::default();
        let mut client_rect = RECT::default();
        if GetWindowRect(hwnd, &mut window_rect).is_err()
            || GetClientRect(hwnd, &mut client_rect).is_err()
        {
            return false;
        }
        let delta = client_h.max(1) - (client_rect.bottom - client_rect.top);
        if delta == 0 {
            return true;
        }
        let y = if keep_center {
            window_rect.top - delta / 2
        } else {
            window_rect.top
        };
        SetWindowPos(
            hwnd,
            None,
            window_rect.left,
            y,
            window_rect.right - window_rect.left,
            window_rect.bottom - window_rect.top + delta,
            SWP_NOZORDER | SWP_NOACTIVATE,
        )
        .is_ok()
    }
}

/// Screen rectangle of a titled GPUI window as `(x, y, width, height)`.
pub fn gpui_window_rect(title: &str) -> Option<(i32, i32, i32, i32)> {
    let hwnd = gpui_hwnd_for_title(title)?;
    let mut rect = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut rect) }.ok()?;
    Some((
        rect.left,
        rect.top,
        (rect.right - rect.left).max(1),
        (rect.bottom - rect.top).max(1),
    ))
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

/// Hide GPUI windows that are currently visible and return their handles.
pub fn hide_visible_gpui_windows() -> Vec<isize> {
    let mut visible = Vec::new();
    each_gpui_hwnd(|hwnd| {
        let shown = unsafe { IsWindowVisible(hwnd) }.as_bool();
        if shown {
            visible.push(hwnd.0 as isize);
            unsafe {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
    });
    visible
}

/// Show GPUI windows previously hidden by [`hide_visible_gpui_windows`].
pub fn restore_gpui_windows(hwnds: &[isize]) {
    for raw in hwnds {
        let hwnd = HWND(*raw as *mut _);
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }
    }
}

/// Bring a titled GPUI window to the foreground so keyboard input reaches it.
///
/// A tray click opens Commands from a background process. Windows then ignores a
/// plain `SetForegroundWindow`, so attach to the current foreground thread first.
pub fn activate_gpui_window(title: &str) -> bool {
    for attempt in 0..8 {
        if activate_gpui_window_once(title) {
            return true;
        }
        if attempt + 1 < 8 {
            thread::sleep(Duration::from_millis(20));
        }
    }
    false
}

fn activate_gpui_window_once(title: &str) -> bool {
    gpui_hwnd_for_title(title).is_some_and(activate_hwnd)
}

/// Bring the owner of a system picker back to the foreground.
///
/// The picker runs on another thread. When it closes, Windows may activate
/// a window of another program, and the next dialog would open behind it.
pub fn activate_picker_owner(owner_bits: isize) -> bool {
    let hwnd = HWND(owner_bits as *mut _);
    hwnd_is_our_gpui(hwnd) && activate_hwnd(hwnd)
}

/// HWND of the window a system picker belongs to, and whether it takes input now.
///
/// A picker started from an open dialog belongs to that dialog. After a question the
/// dialog is still closing for a moment: then its owner is the right window, although
/// it is disabled until the dialog is gone.
pub fn picker_owner_hwnd(from_dialog: bool) -> Option<(isize, bool)> {
    let hwnd = match latest_modal_dialog() {
        Some(dialog) if from_dialog => dialog,
        Some(dialog) => unsafe { GetWindow(dialog, GW_OWNER) }
            .ok()
            .filter(|owner| hwnd_is_our_gpui(*owner))?,
        None => HWND(dialog_owner_hwnd()? as *mut _),
    };
    let enabled = unsafe { IsWindowEnabled(hwnd) }.as_bool();
    Some((hwnd.0 as isize, enabled))
}

fn activate_hwnd(hwnd: HWND) -> bool {
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        } else {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }
        let _ = AllowSetForegroundWindow(GetCurrentProcessId());
        let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW;
        // A toast or a capture overlay must stay on top after it is activated.
        let stays_on_top = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0;
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, flags);
        if !stays_on_top {
            let _ = SetWindowPos(hwnd, Some(HWND_NOTOPMOST), 0, 0, 0, 0, flags);
        }
        let foreground = GetForegroundWindow();
        let current_thread = GetCurrentThreadId();
        let mut pid = 0u32;
        let other_thread = if foreground.is_invalid() {
            0
        } else {
            GetWindowThreadProcessId(foreground, Some(&mut pid))
        };
        let attached = other_thread != 0
            && other_thread != current_thread
            && AttachThreadInput(current_thread, other_thread, true).as_bool();
        let _ = BringWindowToTop(hwnd);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetActiveWindow(hwnd);
        let _ = SetFocus(Some(hwnd));
        if attached {
            let _ = AttachThreadInput(current_thread, other_thread, false);
        }
        GetForegroundWindow() == hwnd
    }
}

/// Print an image file with the Windows shell print verb.
pub fn print_file(path: &std::path::Path) -> bool {
    let verb: Vec<u16> = "print\0".encode_utf16().collect();
    let file: Vec<u16> = path
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let result = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(file.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOW,
        )
    };
    result.0 as isize > 32
}

/// Limit a GPUI window to the given client rectangles (physical pixels).
///
/// Empty `rects` clears the region so the whole window is visible again.
/// Rectangles are `(left, top, right, bottom)` in window coordinates.
pub fn set_gpui_window_hit_rects(title: &str, rects: &[(i32, i32, i32, i32)]) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        if rects.is_empty() {
            return SetWindowRgn(hwnd, None, true) != 0;
        }
        let (left, top, right, bottom) = rects[0];
        let region = CreateRectRgn(left, top, right.max(left + 1), bottom.max(top + 1));
        if region.is_invalid() {
            return false;
        }
        for &(left, top, right, bottom) in &rects[1..] {
            let extra = CreateRectRgn(left, top, right.max(left + 1), bottom.max(top + 1));
            if extra.is_invalid() {
                let _ = DeleteObject(region.into());
                return false;
            }
            let _ = CombineRgn(Some(region), Some(region), Some(extra), RGN_OR);
            let _ = DeleteObject(extra.into());
        }
        // `SetWindowRgn` takes ownership of `region` on success.
        if SetWindowRgn(hwnd, Some(region), true) == 0 {
            let _ = DeleteObject(region.into());
            return false;
        }
        true
    }
}

/// Move and size a normal GPUI app window (not stay-on-top).
///
/// `x`, `y`, `width`, and `height` are the outer HWND rectangle.
/// Use [`place_gpui_topmost_window`] for FABs, tray popups, and capture overlays.
pub fn place_gpui_window(title: &str, x: i32, y: i32, width: i32, height: i32) -> bool {
    place_gpui_window_z(title, x, y, width, height, false)
}

/// Place a GPUI window so its client area matches `x`, `y`, `width`, `height`.
///
/// GPUI treats open bounds as the client rect, then shifts the HWND by half of
/// the measured non-client size. Custom caption windows keep the top chrome in
/// the client area, so that shift leaves the window a few pixels too high and
/// a gap above the taskbar. Maximized windows are left unchanged.
pub fn place_gpui_client_window(title: &str, x: i32, y: i32, width: i32, height: i32) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        if IsZoomed(hwnd).as_bool() {
            return true;
        }
        let mut window_rect = RECT::default();
        let mut client_rect = RECT::default();
        if GetWindowRect(hwnd, &mut window_rect).is_err()
            || GetClientRect(hwnd, &mut client_rect).is_err()
        {
            return false;
        }
        let mut client_origin = POINT { x: 0, y: 0 };
        if !ClientToScreen(hwnd, &mut client_origin).as_bool() {
            return false;
        }
        let chrome_left = client_origin.x - window_rect.left;
        let chrome_top = client_origin.y - window_rect.top;
        let chrome_right = window_rect.right - (client_origin.x + client_rect.right);
        let chrome_bottom = window_rect.bottom - (client_origin.y + client_rect.bottom);
        SetWindowPos(
            hwnd,
            None,
            x - chrome_left,
            y - chrome_top,
            (width + chrome_left + chrome_right).max(1),
            (height + chrome_top + chrome_bottom).max(1),
            SWP_NOZORDER | SWP_NOACTIVATE,
        )
        .is_ok()
    }
}

/// Whether the GPUI window with `title` is maximized.
pub fn gpui_window_maximized(title: &str) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe { IsZoomed(hwnd) }.as_bool()
}

/// Move and size a stay-on-top GPUI window (FAB / tray / screenshot overlay).
pub fn place_gpui_topmost_window(title: &str, x: i32, y: i32, width: i32, height: i32) -> bool {
    place_gpui_window_z(title, x, y, width, height, true)
}

/// Repaint a titled GPUI window immediately after a layered move.
pub fn redraw_gpui_window(title: &str) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        RedrawWindow(
            Some(hwnd),
            None,
            None,
            RDW_INVALIDATE | RDW_UPDATENOW | RDW_ALLCHILDREN,
        )
        .as_bool()
    }
}

fn place_gpui_window_z(
    title: &str,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    topmost: bool,
) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        let insert_after = if topmost {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        };
        SetWindowPos(
            hwnd,
            Some(insert_after),
            x,
            y,
            width.max(1),
            height.max(1),
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        )
        .is_ok()
    }
}

/// Keep a titled GPUI overlay above other windows, matching Python stay-on-top.
pub fn set_gpui_window_topmost(title: &str) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let topped = ex_style | WS_EX_TOPMOST.0;
        if topped != ex_style {
            SetWindowLongW(hwnd, GWL_EXSTYLE, topped as i32);
        }
        SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        )
        .is_ok()
    }
}

/// Drop stay-on-top from a titled GPUI window (app chrome must not cover the desktop).
pub fn clear_gpui_window_topmost(title: &str) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let cleared = ex_style & !WS_EX_TOPMOST.0;
        if cleared != ex_style {
            SetWindowLongW(hwnd, GWL_EXSTYLE, cleared as i32);
        }
        SetWindowPos(
            hwnd,
            Some(HWND_NOTOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        )
        .is_ok()
    }
}

/// Effective DPI scale of the monitor nearest `(x, y)`.
pub fn scale_factor_at(x: i32, y: i32) -> f32 {
    let monitor = unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) };
    monitor_scale(monitor).unwrap_or(1.)
}

/// GPUI [`DisplayId`] value for the monitor nearest `(x, y)`.
pub fn monitor_id_at(x: i32, y: i32) -> u64 {
    let monitor = unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) };
    monitor.0 as u64
}

/// DPI scale of a titled GPUI popup after it has been moved onto a monitor.
pub fn gpui_popup_scale(title: &str) -> Option<f32> {
    let hwnd = gpui_hwnd_for_title(title)?;
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    if dpi == 0 {
        None
    } else {
        Some((dpi as f32 / 96.).max(0.5))
    }
}

fn monitor_scale(monitor: HMONITOR) -> Option<f32> {
    let mut dpi_x = 0u32;
    let mut dpi_y = 0u32;
    unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) }.ok()?;
    if dpi_x == 0 {
        None
    } else {
        Some((dpi_x as f32 / 96.).max(0.5))
    }
}

/// Current cursor position in physical screen pixels.
pub fn cursor_pos() -> Option<(i32, i32)> {
    let mut point = POINT::default();
    unsafe { GetCursorPos(&mut point) }.ok()?;
    Some((point.x, point.y))
}

/// Position a GPUI popup without changing its visibility or forcing a stale redraw.
pub fn position_gpui_popup(title: &str, x: i32, y: i32, width: i32, height: i32) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            x,
            y,
            width.max(1),
            height.max(1),
            SWP_NOACTIVATE | SWP_NOREDRAW,
        )
        .is_ok()
    }
}

/// Remove native decorations from a dedicated GPUI tray popup.
///
/// Call before the window becomes visible.
pub fn prepare_gpui_popup(title: &str) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let remove_style = WS_CAPTION.0 | WS_THICKFRAME.0 | WS_BORDER.0 | WS_DLGFRAME.0;
        let new_style = (style & !remove_style) | WS_POPUP.0;
        if new_style != style {
            SetWindowLongW(hwnd, GWL_STYLE, new_style as i32);
        }

        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let remove_ex_style = WS_EX_CLIENTEDGE.0 | WS_EX_WINDOWEDGE.0 | WS_EX_DLGMODALFRAME.0;
        let new_ex_style = ex_style & !remove_ex_style;
        if new_ex_style != ex_style {
            SetWindowLongW(hwnd, GWL_EXSTYLE, new_ex_style as i32);
        }

        let border = DWMWA_COLOR_NONE;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            (&border as *const u32).cast(),
            std::mem::size_of_val(&border) as u32,
        );
        let corner = DWMWCP_DONOTROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&corner as *const windows::Win32::Graphics::Dwm::DWM_WINDOW_CORNER_PREFERENCE).cast(),
            std::mem::size_of_val(&corner) as u32,
        );

        SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        )
        .is_ok()
    }
}

/// Frameless stay-on-top tool window that does not activate on click.
pub fn prepare_gpui_fab_window(title: &str) -> bool {
    if !prepare_gpui_popup(title) {
        return false;
    }
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let new_ex_style = ex_style | WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0 | WS_EX_TOPMOST.0;
        if new_ex_style != ex_style {
            SetWindowLongW(hwnd, GWL_EXSTYLE, new_ex_style as i32);
        }
        SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        )
        .is_ok()
    }
}

/// Restrict a popup to its actually visible rounded panels.
///
/// Each tuple contains physical window coordinates:
/// `(left, top, right, bottom, radius)`.
pub fn set_gpui_popup_regions(title: &str, rects: &[(i32, i32, i32, i32, i32)]) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        let Some(&(left, top, right, bottom, radius)) = rects.first() else {
            return SetWindowRgn(hwnd, None, false) != 0;
        };
        let diameter = (radius * 2).max(1);
        let region = CreateRoundRectRgn(
            left,
            top,
            right.max(left + 1),
            bottom.max(top + 1),
            diameter,
            diameter,
        );
        if region.is_invalid() {
            return false;
        }
        for &(left, top, right, bottom, radius) in &rects[1..] {
            let diameter = (radius * 2).max(1);
            let extra = CreateRoundRectRgn(
                left,
                top,
                right.max(left + 1),
                bottom.max(top + 1),
                diameter,
                diameter,
            );
            if extra.is_invalid() {
                let _ = DeleteObject(region.into());
                return false;
            }
            let result = CombineRgn(Some(region), Some(region), Some(extra), RGN_OR);
            let _ = DeleteObject(extra.into());
            if result.0 == 0 {
                let _ = DeleteObject(region.into());
                return false;
            }
        }
        // GPUI presents the new frame after the region and HWND bounds match.
        if SetWindowRgn(hwnd, Some(region), false) == 0 {
            let _ = DeleteObject(region.into());
            return false;
        }
        true
    }
}

fn hwnd_title(hwnd: HWND) -> String {
    let mut text = [0u16; 512];
    let n = unsafe { GetWindowTextW(hwnd, &mut text) };
    if n <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&text[..n as usize])
    }
}

fn hwnd_is_our_gpui(hwnd: HWND) -> bool {
    if hwnd.is_invalid() {
        return false;
    }
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    if pid != unsafe { GetCurrentProcessId() } {
        return false;
    }
    let mut class = [0u16; 32];
    let n = unsafe { GetClassNameW(hwnd, &mut class) };
    String::from_utf16_lossy(&class[..n.max(0) as usize]) == "Zed::Window"
}

fn is_transient_owner_title(title: &str) -> bool {
    title.starts_with("HSK Toast ")
        || title.starts_with("Tray menu")
        || title.ends_with(" AI screenshot")
}

fn hwnd_ex_style(hwnd: HWND) -> u32 {
    unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 }
}

fn hwnd_is_modal_dialog(hwnd: HWND) -> bool {
    hwnd_ex_style(hwnd) & WS_EX_DLGMODALFRAME.0 != 0
}

fn hwnd_is_tool_popup(hwnd: HWND) -> bool {
    hwnd_ex_style(hwnd) & WS_EX_TOOLWINDOW.0 != 0
}

fn visible_app_owner(hwnd: HWND) -> bool {
    hwnd_is_our_gpui(hwnd)
        && unsafe { IsWindowVisible(hwnd) }.as_bool()
        && !unsafe { IsIconic(hwnd) }.as_bool()
        && !hwnd_is_modal_dialog(hwnd)
        && !hwnd_is_tool_popup(hwnd)
        && !is_transient_owner_title(&hwnd_title(hwnd))
}

fn preferred_dialog_owner(exclude: Option<HWND>) -> Option<HWND> {
    let skip = |hwnd: HWND| exclude.is_some_and(|other| other == hwnd);
    let foreground = unsafe { GetForegroundWindow() };
    if !skip(foreground) && visible_enabled_owner(foreground) {
        return Some(foreground);
    }
    let active = unsafe { GetActiveWindow() };
    if !skip(active) && visible_enabled_owner(active) {
        return Some(active);
    }
    // A toast had the focus: go on in the window that waited for it.
    let last = HWND(LAST_OWNER.load(Ordering::Relaxed) as *mut _);
    if !skip(last) && visible_enabled_owner(last) {
        return Some(last);
    }
    first_visible_owner().filter(|hwnd| !skip(*hwnd))
}

fn visible_enabled_owner(hwnd: HWND) -> bool {
    visible_app_owner(hwnd) && unsafe { IsWindowEnabled(hwnd) }.as_bool()
}

fn first_visible_owner() -> Option<HWND> {
    const PREFERRED: [&str; 2] = ["Maintenance checklist", "Commands - Harrix Swiss Knife"];
    for title in PREFERRED {
        if let Some(hwnd) = gpui_hwnd_for_title(title) {
            if visible_enabled_owner(hwnd) {
                return Some(hwnd);
            }
        }
    }
    let mut found = None;
    each_gpui_hwnd(|hwnd| {
        if found.is_none() && visible_enabled_owner(hwnd) {
            found = Some(hwnd);
        }
    });
    found
}

/// Make a GPUI owner window active so the next `WindowKind::Dialog` can parent to it.
///
/// GPUI Windows uses `GetActiveWindow()` as the dialog owner. After a toast or a
/// tray action that window may be missing, so fall back to Maintenance, Commands,
/// or another visible app window. Screenshot FABs stay always-on-top tool windows
/// and must not own dialogs.
pub fn ensure_dialog_owner() {
    let active = unsafe { GetActiveWindow() };
    if visible_enabled_owner(active) {
        return;
    }
    // A form over a dialog belongs to that dialog, not to another main window.
    if hwnd_is_our_gpui(active)
        && unsafe { IsWindowVisible(active).as_bool() && IsWindowEnabled(active).as_bool() }
        && hwnd_is_modal_dialog(active)
        && main_window_behind(active).is_some()
    {
        return;
    }
    if let Some(hwnd) = preferred_dialog_owner(None) {
        unsafe {
            let _ = SetActiveWindow(hwnd);
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

/// HWND of the current modal owner after [`ensure_dialog_owner`].
pub fn dialog_owner_hwnd() -> Option<isize> {
    ensure_dialog_owner();
    preferred_dialog_owner(None).map(|hwnd| hwnd.0 as isize)
}

/// Enable or disable a top-level window by HWND bits.
pub fn set_hwnd_enabled(hwnd_bits: isize, enabled: bool) -> bool {
    let hwnd = HWND(hwnd_bits as *mut _);
    if !hwnd_is_our_gpui(hwnd) {
        return false;
    }
    unsafe { EnableWindow(hwnd, enabled).as_bool() }
}

fn latest_modal_dialog() -> Option<HWND> {
    let mut found = None;
    each_gpui_hwnd(|hwnd| {
        if hwnd_is_modal_dialog(hwnd) && unsafe { IsWindowVisible(hwnd) }.as_bool() {
            found = Some(hwnd);
        }
    });
    found
}

/// Main window that `dialog` was opened from, directly or through other dialogs.
fn main_window_behind(dialog: HWND) -> Option<HWND> {
    let mut current = dialog;
    while let Ok(owner) = unsafe { GetWindow(current, GW_OWNER) } {
        if visible_app_owner(owner) {
            return Some(owner);
        }
        if !hwnd_is_our_gpui(owner) {
            break;
        }
        current = owner;
    }
    None
}

fn resolve_modal_owner(dialog: HWND) -> Option<HWND> {
    // The new dialog is active itself, so the window it came from is known only here.
    // A dialog opened from another dialog belongs to the main window behind both:
    // Windows closes an owned window together with its owner.
    if let Some(owner) = main_window_behind(dialog) {
        return Some(owner);
    }
    preferred_dialog_owner(Some(dialog)).or_else(|| {
        let mut found = None;
        each_gpui_hwnd(|hwnd| {
            if found.is_none() && hwnd != dialog && visible_app_owner(hwnd) {
                found = Some(hwnd);
            }
        });
        found
    })
}

/// Block the window that owns dialogs while a request toast is open.
///
/// Returns the owner for [`unblock_dialog_owner`]. The count is shared with modal
/// dialogs, so a dialog that closes later does not enable the owner too early.
pub fn block_dialog_owner() -> Option<isize> {
    let owner = dialog_owner_hwnd()?;
    retain_disabled_owner(owner);
    Some(owner)
}

/// Enable the owner blocked by [`block_dialog_owner`].
///
/// The owner gets the focus only when the window `title` has it now, so a user
/// who works in another program is not interrupted.
pub fn unblock_dialog_owner(owner_bits: isize, title: &str) {
    let focused =
        gpui_hwnd_for_title(title).is_some_and(|hwnd| unsafe { GetForegroundWindow() } == hwnd);
    if drop_disabled_owner(owner_bits) && focused {
        unsafe {
            let _ = SetForegroundWindow(HWND(owner_bits as *mut _));
        }
    }
}

fn retain_disabled_owner(owner_bits: isize) {
    LAST_OWNER.store(owner_bits, Ordering::Relaxed);
    let mut counts = DISABLED_OWNERS.lock();
    let count = counts.entry(owner_bits).or_insert(0);
    *count += 1;
    if *count == 1 {
        let _ = set_hwnd_enabled(owner_bits, false);
    }
}

/// Enable the owner when nothing blocks it any more. Returns `true` in this case.
fn drop_disabled_owner(owner_bits: isize) -> bool {
    let mut counts = DISABLED_OWNERS.lock();
    if let Some(count) = counts.get_mut(&owner_bits) {
        *count = count.saturating_sub(1);
        if *count > 0 {
            return false;
        }
        counts.remove(&owner_bits);
    }
    drop(counts);
    let _ = set_hwnd_enabled(owner_bits, true);
    true
}

fn release_disabled_owner(owner_bits: isize) {
    if !drop_disabled_owner(owner_bits) {
        return;
    }
    // The next window of the same action may be active already, for example a toast.
    let foreground = unsafe { GetForegroundWindow() };
    let next_is_active = hwnd_is_our_gpui(foreground)
        && unsafe {
            IsWindowVisible(foreground).as_bool() && IsWindowEnabled(foreground).as_bool()
        };
    if !next_is_active {
        unsafe {
            let _ = SetForegroundWindow(HWND(owner_bits as *mut _));
        }
    }
}

/// Parent a GPUI `WindowKind::Dialog` to its owner and block that owner until close.
///
/// GPUI reads `GetActiveWindow()` while the window is created. A toast can become
/// that window first, so re-bind after the dialog HWND exists.
///
/// About and other tray windows hide their HWND instead of destroying it. The owner
/// is released when the dialog is destroyed or hidden, otherwise Commands stays
/// disabled as if the modal dialog were still open.
pub fn bind_modal_dialog(dialog_title: &str) {
    let dialog = gpui_hwnd_for_title(dialog_title).or_else(latest_modal_dialog);
    let Some(dialog) = dialog else {
        return;
    };
    if !hwnd_is_modal_dialog(dialog) {
        return;
    }
    let Some(owner) = resolve_modal_owner(dialog) else {
        return;
    };
    let owner_bits = owner.0 as isize;
    let dialog_bits = dialog.0 as isize;
    unsafe {
        let _ = SetWindowLongPtrW(dialog, GWLP_HWNDPARENT, owner_bits);
        let _ = SetForegroundWindow(dialog);
    }
    retain_disabled_owner(owner_bits);
    thread::Builder::new()
        .name("hsk-modal-owner".into())
        .spawn(move || {
            let dialog = HWND(dialog_bits as *mut _);
            for _ in 0..40 {
                if !unsafe { IsWindow(Some(dialog)) }.as_bool()
                    || unsafe { IsWindowVisible(dialog) }.as_bool()
                {
                    break;
                }
                thread::sleep(Duration::from_millis(50));
            }
            while unsafe { IsWindow(Some(dialog)) }.as_bool()
                && unsafe { IsWindowVisible(dialog) }.as_bool()
            {
                thread::sleep(Duration::from_millis(50));
            }
            release_disabled_owner(owner_bits);
        })
        .ok();
}
