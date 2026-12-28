//! Keep GPUI windows from redrawing on every step of a caption drag.
//!
//! GPUI treats `WM_MOVE` like a resize and marks the whole window dirty. The
//! Windows move loop runs on the UI thread, so those redraws stall the drag.
//! A pure move does not change layout: swallow `WM_MOVE` until the loop ends,
//! then deliver the last position once.
//!
//! A size change drops the D3D swap chain. Paint in the same turn so the new
//! layout is on screen with the new window size.
//!
//! The windows are subclassed while they are being created, on their own thread.
//! Programs such as Stardock Groupy put their procedure on a new window for a
//! moment and remove it later. If ours is installed on top of theirs at that
//! moment, it keeps calling a procedure that no longer passes messages on, and
//! the window stays blank. At creation time ours is always below.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

use parking_lot::Mutex;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{RedrawWindow, RDW_ALLCHILDREN, RDW_INVALIDATE, RDW_UPDATENOW};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CallWindowProcW, DefWindowProcW, GetClassNameW, GetWindowLongPtrW,
    SetWindowLongPtrW, SetWindowsHookExW, UnhookWindowsHookEx, GWLP_WNDPROC, HCBT_CREATEWND, HHOOK,
    SIZE_MINIMIZED, WH_CBT, WM_ENTERSIZEMOVE, WM_EXITSIZEMOVE, WM_MOVE, WM_NCDESTROY, WM_SIZE,
    WNDPROC,
};

#[derive(Clone, Copy)]
struct Hook {
    prev: isize,
    moving: bool,
    size_changed: bool,
    last_move: Option<isize>,
}

static HOOKS: Mutex<Option<HashMap<isize, Hook>>> = Mutex::new(None);
static STARTED: AtomicBool = AtomicBool::new(false);
/// `WH_CBT` hook of the UI thread, 0 when it is not installed.
static CREATE_HOOK: AtomicIsize = AtomicIsize::new(0);

fn hooks() -> parking_lot::MutexGuard<'static, Option<HashMap<isize, Hook>>> {
    HOOKS.lock()
}

fn with_hook<R>(hwnd: HWND, f: impl FnOnce(&mut Hook) -> R) -> Option<R> {
    let mut guard = hooks();
    let map = guard.get_or_insert_with(HashMap::new);
    map.get_mut(&(hwnd.0 as isize)).map(f)
}

fn prev_proc(hwnd: HWND) -> Option<isize> {
    let guard = hooks();
    guard
        .as_ref()
        .and_then(|map| map.get(&(hwnd.0 as isize)).map(|hook| hook.prev))
}

fn call_prev(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if let Some(prev) = prev_proc(hwnd) {
        let proc: WNDPROC = unsafe { std::mem::transmute(prev) };
        unsafe { CallWindowProcW(proc, hwnd, msg, wparam, lparam) }
    } else {
        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }
}

unsafe extern "system" fn drag_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(result) = crate::system_menu::caption_message(hwnd, msg, wparam, lparam) {
        return result;
    }
    match msg {
        WM_ENTERSIZEMOVE => {
            with_hook(hwnd, |hook| {
                hook.moving = true;
                hook.size_changed = false;
                hook.last_move = None;
            });
            call_prev(hwnd, msg, wparam, lparam)
        }
        WM_SIZE => {
            with_hook(hwnd, |hook| {
                if hook.moving {
                    hook.size_changed = true;
                }
            });
            let result = call_prev(hwnd, msg, wparam, lparam);
            if wparam.0 != SIZE_MINIMIZED as usize {
                paint_resized_window(hwnd);
            }
            result
        }
        WM_MOVE => {
            let swallow = with_hook(hwnd, |hook| {
                if hook.moving && !hook.size_changed {
                    hook.last_move = Some(lparam.0);
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false);
            if swallow {
                LRESULT(0)
            } else {
                call_prev(hwnd, msg, wparam, lparam)
            }
        }
        WM_EXITSIZEMOVE => {
            let replay = with_hook(hwnd, |hook| {
                let replay = if hook.moving && !hook.size_changed {
                    hook.last_move
                } else {
                    None
                };
                hook.moving = false;
                hook.size_changed = false;
                hook.last_move = None;
                replay
            })
            .flatten();
            let result = call_prev(hwnd, msg, wparam, lparam);
            if let Some(moved) = replay {
                let _ = call_prev(hwnd, WM_MOVE, WPARAM(0), LPARAM(moved));
            }
            result
        }
        WM_NCDESTROY => {
            // Restore the previous proc before the HWND dies so process shutdown
            // cannot dispatch into this subclass.
            let prev = take_hook(hwnd);
            restore_proc(hwnd, prev);
            call_saved_prev(hwnd, prev, msg, wparam, lparam)
        }
        _ => call_prev(hwnd, msg, wparam, lparam),
    }
}

/// Draw the resized client area before the size message returns.
fn paint_resized_window(hwnd: HWND) {
    unsafe {
        let _ = RedrawWindow(
            Some(hwnd),
            None,
            None,
            RDW_INVALIDATE | RDW_UPDATENOW | RDW_ALLCHILDREN,
        );
    }
}

fn ours_proc() -> isize {
    drag_wndproc as *const () as usize as isize
}

fn take_hook(hwnd: HWND) -> Option<isize> {
    let mut guard = hooks();
    guard
        .as_mut()
        .and_then(|map| map.remove(&(hwnd.0 as isize)).map(|hook| hook.prev))
}

fn restore_proc(hwnd: HWND, prev: Option<isize>) {
    let Some(prev) = prev else {
        return;
    };
    unsafe {
        if is_top_proc(hwnd) {
            let _ = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, prev);
        }
    }
}

/// Whether no other program has put its procedure above ours.
fn is_top_proc(hwnd: HWND) -> bool {
    unsafe { GetWindowLongPtrW(hwnd, GWLP_WNDPROC) == ours_proc() }
}

fn call_saved_prev(
    hwnd: HWND,
    prev: Option<isize>,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(prev) = prev {
        let proc: WNDPROC = unsafe { std::mem::transmute(prev) };
        unsafe { CallWindowProcW(proc, hwnd, msg, wparam, lparam) }
    } else {
        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }
}

fn subclass_hwnd(hwnd: HWND) {
    let ours = ours_proc();
    unsafe {
        let current = GetWindowLongPtrW(hwnd, GWLP_WNDPROC);
        if current == 0 || current == ours {
            return;
        }
        // Windows reuses HWND values, so a new window replaces an old entry.
        hooks().get_or_insert_with(HashMap::new).insert(
            hwnd.0 as isize,
            Hook {
                prev: current,
                moving: false,
                size_changed: false,
                last_move: None,
            },
        );
        let _ = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, ours);
    }
}

fn is_gpui_window(hwnd: HWND) -> bool {
    let mut name = [0u16; 32];
    let n = unsafe { GetClassNameW(hwnd, &mut name) };
    String::from_utf16_lossy(&name[..n.max(0) as usize]) == "Zed::Window"
}

/// Subclass a GPUI window before it gets its first message.
unsafe extern "system" fn on_window_event(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HCBT_CREATEWND as i32 {
        let hwnd = HWND(wparam.0 as *mut _);
        if is_gpui_window(hwnd) {
            subclass_hwnd(hwnd);
            // GPUI shows the HWND after CreateWindow returns. The taskbar reads
            // the icon at show time, so set it here rather than in the open callback.
            crate::app_icon::apply_icons_to_hwnd(hwnd);
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Keep caption drags of GPUI windows from redrawing every step.
///
/// Call on the UI thread before the first window opens: only windows created
/// later on this thread are covered.
pub fn install_smooth_window_drag() {
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let hook =
        unsafe { SetWindowsHookExW(WH_CBT, Some(on_window_event), None, GetCurrentThreadId()) };
    if let Ok(hook) = hook {
        CREATE_HOOK.store(hook.0 as isize, Ordering::SeqCst);
    }
}

/// Stop subclassing and restore GPUI window procs before process teardown.
pub fn shutdown_smooth_window_drag() {
    let hook = CREATE_HOOK.swap(0, Ordering::SeqCst);
    if hook != 0 {
        let _ = unsafe { UnhookWindowsHookEx(HHOOK(hook as *mut _)) };
    }
    let keys: Vec<isize> = hooks()
        .as_ref()
        .map(|map| map.keys().copied().collect())
        .unwrap_or_default();
    for key in keys {
        let hwnd = HWND(key as *mut _);
        // A procedure above ours still calls us, so keep passing its messages on.
        if is_top_proc(hwnd) {
            let prev = take_hook(hwnd);
            restore_proc(hwnd, prev);
        }
    }
    STARTED.store(false, Ordering::SeqCst);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    use windows::core::w;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, RegisterClassW, SendMessageW, WM_APP, WNDCLASSW,
        WS_OVERLAPPED,
    };

    static RECEIVED: AtomicUsize = AtomicUsize::new(0);
    static FOREIGN_PREV: AtomicIsize = AtomicIsize::new(0);

    unsafe extern "system" fn class_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_APP {
            RECEIVED.fetch_add(1, Ordering::SeqCst);
        }
        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }

    /// Like Groupy: passes messages on only while it has the previous procedure.
    unsafe extern "system" fn foreign_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        let prev = FOREIGN_PREV.load(Ordering::SeqCst);
        if prev == 0 {
            return LRESULT(0);
        }
        let proc: WNDPROC = unsafe { std::mem::transmute(prev) };
        unsafe { CallWindowProcW(proc, hwnd, msg, wparam, lparam) }
    }

    #[test]
    fn window_gets_messages_after_foreign_subclass_leaves() {
        install_smooth_window_drag();
        unsafe {
            let class = WNDCLASSW {
                lpfnWndProc: Some(class_proc),
                lpszClassName: w!("Zed::Window"),
                ..Default::default()
            };
            assert_ne!(RegisterClassW(&class), 0);
            let hwnd = CreateWindowExW(
                Default::default(),
                w!("Zed::Window"),
                w!("drag test"),
                WS_OVERLAPPED,
                0,
                0,
                10,
                10,
                None,
                None,
                None,
                None,
            )
            .expect("window");
            assert!(is_top_proc(hwnd), "subclassed during creation");

            let ours = SetWindowLongPtrW(
                hwnd,
                GWLP_WNDPROC,
                foreign_proc as *const () as usize as isize,
            );
            FOREIGN_PREV.store(ours, Ordering::SeqCst);
            SendMessageW(hwnd, WM_APP, None, None);
            SetWindowLongPtrW(hwnd, GWLP_WNDPROC, ours);
            FOREIGN_PREV.store(0, Ordering::SeqCst);
            SendMessageW(hwnd, WM_APP, None, None);
            assert_eq!(RECEIVED.load(Ordering::SeqCst), 2);

            DestroyWindow(hwnd).expect("destroy");
            assert!(prev_proc(hwnd).is_none(), "entry removed with the window");
        }
        shutdown_smooth_window_drag();
    }
}
