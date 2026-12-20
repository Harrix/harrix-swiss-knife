//! Global hotkey registration for tray actions such as Quick launcher.

use std::sync::atomic::{AtomicU32, Ordering};
use std::thread::JoinHandle;

use parking_lot::Mutex;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    MOD_SHIFT, MOD_WIN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetMessageW, PostThreadMessageW, MSG, WM_HOTKEY, WM_QUIT,
};

use crate::tray::{dispatch, TrayEvent};

const HOTKEY_ID: i32 = 0x4853;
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

/// Register `spec` on a background thread and emit `RunAction(action_id)` on press.
pub fn spawn_action_hotkey(spec: String, action_id: String) {
    let handle = std::thread::Builder::new()
        .name("hsk-hotkey".into())
        .spawn(move || {
            HOTKEY_THREAD.store(unsafe { GetCurrentThreadId() }, Ordering::SeqCst);
            let Some((mods, vk)) = parse_hotkey(&spec) else {
                eprintln!("unsupported hotkey: {spec}");
                return;
            };
            let registered = unsafe { RegisterHotKey(Some(HWND::default()), HOTKEY_ID, mods, vk) };
            if registered.is_err() {
                eprintln!("RegisterHotKey failed for {spec}");
                return;
            }
            let mut msg = MSG::default();
            loop {
                let status = unsafe { GetMessageW(&mut msg, Some(HWND::default()), 0, 0) };
                if status.0 <= 0 {
                    break;
                }
                if msg.message == WM_HOTKEY {
                    dispatch(TrayEvent::RunAction(action_id.clone()));
                }
            }
            let _ = unsafe { UnregisterHotKey(Some(HWND::default()), HOTKEY_ID) };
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
            let _ = PostThreadMessageW(tid, WM_QUIT, Default::default(), Default::default());
        }
    }
    if let Some(handle) = HOTKEY_JOIN.lock().take() {
        let _ = handle.join();
    }
}
