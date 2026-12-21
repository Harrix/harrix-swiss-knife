//! Global hotkey registration for tray actions (Quick launcher, screenshots, snippets, …).

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread::JoinHandle;

use parking_lot::Mutex;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    MOD_SHIFT, MOD_WIN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetMessageW, PostThreadMessageW, MSG, WM_HOTKEY, WM_QUIT,
};

use crate::tray::{dispatch, TrayEvent};

/// Base id for `RegisterHotKey` (Python `HOTKEY_ID_BASE`).
const HOTKEY_ID_BASE: i32 = 0x4853;
static HOTKEY_THREAD: AtomicU32 = AtomicU32::new(0);
static HOTKEY_JOIN: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

/// Parse `Ctrl+Shift+1` into RegisterHotKey modifiers and a virtual-key code.
pub fn parse_hotkey(spec: &str) -> Option<(HOT_KEY_MODIFIERS, u32)> {
    let mut mods = MOD_NOREPEAT;
    let mut key = None;
    for part in spec.split('+') {
        let token = part.trim();
        if token.eq_ignore_ascii_case("ctrl") || token.eq_ignore_ascii_case("control") {
            mods |= MOD_CONTROL;
        } else if token.eq_ignore_ascii_case("shift") {
            mods |= MOD_SHIFT;
        } else if token.eq_ignore_ascii_case("alt") {
            mods |= MOD_ALT;
        } else if token.eq_ignore_ascii_case("win") {
            mods |= MOD_WIN;
        } else if token.len() == 1 {
            let ch = token.chars().next()?.to_ascii_uppercase();
            key = Some(ch as u32);
        } else if let Some(rest) = token.strip_prefix('F').or_else(|| token.strip_prefix('f')) {
            let n: u32 = rest.parse().ok()?;
            if (1..=24).contains(&n) {
                key = Some(0x70 + n - 1);
            }
        }
    }
    key.map(|vk| (mods, vk))
}

/// Register one hotkey (replaces any previous multi-binding set).
pub fn spawn_action_hotkey(spec: String, action_id: String) {
    spawn_action_hotkeys(vec![(spec, action_id)]);
}

/// Register all `(hotkey_spec, action_id)` bindings on one background thread.
///
/// Replaces any previously running hotkey thread. Failed registrations are logged
/// and skipped (same as Python `GlobalHotkeyManager.register_all`).
pub fn spawn_action_hotkeys(bindings: Vec<(String, String)>) {
    shutdown_action_hotkey();
    if bindings.is_empty() {
        return;
    }
    let handle = std::thread::Builder::new()
        .name("hsk-hotkey".into())
        .spawn(move || {
            HOTKEY_THREAD.store(unsafe { GetCurrentThreadId() }, Ordering::SeqCst);
            let mut id_to_action: HashMap<i32, String> = HashMap::new();
            let mut registered_ids: Vec<i32> = Vec::new();

            for (index, (spec, action_id)) in bindings.into_iter().enumerate() {
                let hotkey_id = HOTKEY_ID_BASE + index as i32;
                let Some((mods, vk)) = parse_hotkey(&spec) else {
                    eprintln!("unsupported hotkey: {spec}");
                    continue;
                };
                let registered =
                    unsafe { RegisterHotKey(Some(HWND::default()), hotkey_id, mods, vk) };
                if registered.is_err() {
                    eprintln!("RegisterHotKey failed for {spec}");
                    continue;
                }
                id_to_action.insert(hotkey_id, action_id);
                registered_ids.push(hotkey_id);
            }

            if registered_ids.is_empty() {
                HOTKEY_THREAD.store(0, Ordering::SeqCst);
                return;
            }

            let mut msg = MSG::default();
            loop {
                let status = unsafe { GetMessageW(&mut msg, Some(HWND::default()), 0, 0) };
                if status.0 <= 0 {
                    break;
                }
                if msg.message == WM_HOTKEY {
                    let id = msg.wParam.0 as i32;
                    if let Some(action_id) = id_to_action.get(&id) {
                        dispatch(TrayEvent::RunAction(action_id.clone()));
                    }
                }
            }

            for id in registered_ids {
                let _ = unsafe { UnregisterHotKey(Some(HWND::default()), id) };
            }
            HOTKEY_THREAD.store(0, Ordering::SeqCst);
        })
        .ok();
    *HOTKEY_JOIN.lock() = handle;
}

/// Stop the hotkey thread so process teardown does not race RegisterHotKey.
pub fn shutdown_action_hotkey() {
    let tid = HOTKEY_THREAD.load(Ordering::SeqCst);
    if tid != 0 {
        unsafe {
            let _ = PostThreadMessageW(tid, WM_QUIT, WPARAM::default(), LPARAM::default());
        }
    }
    if let Some(handle) = HOTKEY_JOIN.lock().take() {
        let _ = handle.join();
    }
}
