//! Keep GPUI windows from redrawing on every step of a caption drag.
//!
//! GPUI treats `WM_MOVE` like a resize and marks the whole window dirty. The
//! Windows move loop runs on the UI thread, so those redraws stall the drag.
//! A pure move does not change layout: swallow `WM_MOVE` until the loop ends,
//! then deliver the last position once.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use parking_lot::Mutex;
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, DefWindowProcW, EnumWindows, GetClassNameW, GetWindowLongPtrW,
    GetWindowThreadProcessId, SetWindowLongPtrW, GWLP_WNDPROC, WM_ENTERSIZEMOVE, WM_EXITSIZEMOVE,
    WM_MOVE, WM_NCDESTROY, WM_SIZE, WNDPROC,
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
            call_prev(hwnd, msg, wparam, lparam)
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
            let result = call_prev(hwnd, msg, wparam, lparam);
            let mut guard = hooks();
            if let Some(map) = guard.as_mut() {
                map.remove(&(hwnd.0 as isize));
            }
            result
        }
        _ => call_prev(hwnd, msg, wparam, lparam),
    }
}

fn subclass_hwnd(hwnd: HWND) {
    let key = hwnd.0 as isize;
    let ours = drag_wndproc as *const () as usize as isize;
    let mut guard = hooks();
    let map = guard.get_or_insert_with(HashMap::new);
    // Caption menus subclass the same HWND later and chain to us. Wrapping again
    // would point the two procs at each other and overflow the stack.
    if map.contains_key(&key) {
        return;
    }
    unsafe {
        let current = GetWindowLongPtrW(hwnd, GWLP_WNDPROC);
        if current == 0 || current == ours {
            return;
        }
        map.insert(
            key,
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

unsafe extern "system" fn subclass_gpui(hwnd: HWND, _lparam: LPARAM) -> BOOL {
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    if pid != unsafe { GetCurrentProcessId() } {
        return BOOL(1);
    }
    let mut name = [0u16; 32];
    let n = unsafe { GetClassNameW(hwnd, &mut name) };
    if String::from_utf16_lossy(&name[..n.max(0) as usize]) == "Zed::Window" {
        subclass_hwnd(hwnd);
    }
    BOOL(1)
}

fn subclass_open_windows() {
    unsafe {
        let _ = EnumWindows(Some(subclass_gpui), LPARAM(0));
    }
}

/// Watch this process's GPUI windows and keep caption drags from redrawing every step.
pub fn install_smooth_window_drag() {
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    subclass_open_windows();
    thread::Builder::new()
        .name("hsk-smooth-drag".into())
        .spawn(|| loop {
            subclass_open_windows();
            thread::sleep(Duration::from_millis(50));
        })
        .ok();
}
