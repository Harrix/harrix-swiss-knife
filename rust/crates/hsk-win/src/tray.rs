//! System tray icon (Win32 `Shell_NotifyIcon`), inspired by rustyfiles `rf-win/tray.rs`.

use std::cell::Cell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use parking_lot::Mutex;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION,
    NIN_SELECT, NOTIFYICON_VERSION_4, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DispatchMessageW,
    GetCursorPos, GetMessageW, GetSystemMetrics, HICON, IMAGE_ICON, LR_DEFAULTCOLOR, LR_LOADFROMFILE,
    LoadImageW, MF_SEPARATOR, MF_STRING, MSG, PostMessageW, RegisterClassW, RegisterWindowMessageW,
    SM_CXSMICON, SM_CYSMICON, SetForegroundWindow, TPM_BOTTOMALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    TrackPopupMenu, TranslateMessage, WM_APP, WM_CONTEXTMENU, WM_DESTROY, WM_LBUTTONDBLCLK,
    WM_LBUTTONUP, WM_QUIT, WM_RBUTTONUP, WNDCLASSW, WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::{PCWSTR, w};

/// Events posted from the tray thread to the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    Open,
    Quit,
}

/// Menu / tooltip labels.
#[derive(Clone)]
pub struct Labels {
    pub tooltip: String,
    pub open: String,
    pub quit: String,
}

enum Cmd {
    Show(Labels),
    Hide,
    IconPath(Option<PathBuf>),
}

struct Tray {
    hwnd: isize,
    queue: Mutex<VecDeque<Cmd>>,
    on_event: Mutex<Option<Box<dyn Fn(TrayEvent) + Send>>>,
}

static TRAY: OnceLock<Tray> = OnceLock::new();
static ICON_FILE: Mutex<Option<PathBuf>> = Mutex::new(None);

const WM_CMD: u32 = WM_APP + 21;
const WM_TRAY: u32 = WM_APP + 22;
const ICON_ID: u32 = 1;
const ID_OPEN: usize = 1;
const ID_QUIT: usize = 2;
const GESTURE_SLACK_MS: u64 = 250;

thread_local! {
    static STATE: std::cell::RefCell<(Option<Labels>, bool)> =
        const { std::cell::RefCell::new((None, false)) };
    static LAST_OPEN: Cell<Option<std::time::Instant>> = const { Cell::new(None) };
}

fn tray() -> &'static Tray {
    TRAY.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<isize>();
        std::thread::Builder::new()
            .name("hsk-tray".into())
            .spawn(move || unsafe {
                let hinst = GetModuleHandleW(None).unwrap_or_default();
                let class = w!("harrix.swissknife.Tray");
                let wc = WNDCLASSW {
                    lpfnWndProc: Some(wndproc),
                    hInstance: hinst.into(),
                    lpszClassName: class,
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);
                let hwnd = CreateWindowExW(
                    WS_EX_TOOLWINDOW,
                    class,
                    w!(""),
                    WS_POPUP,
                    0,
                    0,
                    0,
                    0,
                    None,
                    None,
                    Some(hinst.into()),
                    None,
                )
                .unwrap_or_default();
                let _ = tx.send(hwnd.0 as isize);
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            })
            .expect("spawn tray thread");
        let hwnd = rx.recv().unwrap_or(0);
        Tray {
            hwnd,
            queue: Mutex::new(VecDeque::new()),
            on_event: Mutex::new(None),
        }
    })
}

fn post(cmd: Cmd) {
    let t = tray();
    t.queue.lock().push_back(cmd);
    unsafe {
        let _ = PostMessageW(Some(HWND(t.hwnd as *mut _)), WM_CMD, WPARAM(0), LPARAM(0));
    }
}

/// Where tray clicks / menu choices go (set once; later calls replace it).
pub fn set_handler(f: impl Fn(TrayEvent) + Send + 'static) {
    *tray().on_event.lock() = Some(Box::new(f));
}

/// Shows (or updates) the icon.
pub fn show(labels: Labels) {
    post(Cmd::Show(labels));
}

/// Removes the icon.
pub fn hide() {
    post(Cmd::Hide);
}

/// Prefer this `.ico` file for the tray icon.
pub fn set_icon_file(path: Option<&Path>) {
    let next = path.map(Path::to_path_buf);
    *ICON_FILE.lock() = next.clone();
    post(Cmd::IconPath(next));
}

/// Ask the tray message loop to exit (process teardown).
pub fn request_quit() {
    let t = tray();
    unsafe {
        let _ = PostMessageW(Some(HWND(t.hwnd as *mut _)), WM_QUIT, WPARAM(0), LPARAM(0));
    }
}

fn copy_into(dst: &mut [u16], s: &str) {
    let v: Vec<u16> = s.encode_utf16().take(dst.len().saturating_sub(1)).collect();
    dst[..v.len()].copy_from_slice(&v);
    if let Some(slot) = dst.get_mut(v.len()) {
        *slot = 0;
    }
}

fn load_icon_from_file(path: &Path) -> Option<HICON> {
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let (cx, cy) = unsafe { (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON)) };
    unsafe {
        LoadImageW(
            None,
            PCWSTR(wide.as_ptr()),
            IMAGE_ICON,
            cx,
            cy,
            LR_LOADFROMFILE | LR_DEFAULTCOLOR,
        )
        .ok()
        .map(|h| HICON(h.0))
    }
}

fn app_icon() -> HICON {
    if let Some(path) = ICON_FILE.lock().clone() {
        if let Some(icon) = load_icon_from_file(&path) {
            return icon;
        }
    }
    unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        let (cx, cy) = (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON));
        LoadImageW(
            Some(hinst.into()),
            PCWSTR(1usize as *const u16),
            IMAGE_ICON,
            cx,
            cy,
            LR_DEFAULTCOLOR,
        )
        .map(|h| HICON(h.0))
        .unwrap_or_default()
    }
}

fn base(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: ICON_ID,
        ..Default::default()
    }
}

fn ensure_icon(hwnd: HWND, tooltip: &str) -> bool {
    if STATE.with(|s| s.borrow().1) {
        return false;
    }
    let mut nid = base(hwnd);
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP;
    nid.uCallbackMessage = WM_TRAY;
    nid.hIcon = app_icon();
    copy_into(&mut nid.szTip, tooltip);
    unsafe {
        if Shell_NotifyIconW(NIM_ADD, &nid).as_bool() {
            nid.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            let _ = Shell_NotifyIconW(NIM_SETVERSION, &nid);
            STATE.with(|s| s.borrow_mut().1 = true);
            return true;
        }
    }
    false
}

fn remove_icon(hwnd: HWND) {
    let nid = base(hwnd);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }
    STATE.with(|s| s.borrow_mut().1 = false);
}

fn run_commands(hwnd: HWND) {
    let Some(t) = TRAY.get() else {
        return;
    };
    loop {
        let cmd = t.queue.lock().pop_front();
        let Some(cmd) = cmd else {
            break;
        };
        match cmd {
            Cmd::Show(l) => {
                let tip = l.tooltip.clone();
                STATE.with(|s| s.borrow_mut().0.replace(l));
                if !ensure_icon(hwnd, &tip) {
                    let mut nid = base(hwnd);
                    nid.uFlags = NIF_TIP | NIF_SHOWTIP;
                    copy_into(&mut nid.szTip, &tip);
                    unsafe {
                        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
                    }
                }
            }
            Cmd::Hide => {
                STATE.with(|s| s.borrow_mut().0 = None);
                remove_icon(hwnd);
            }
            Cmd::IconPath(path) => {
                *ICON_FILE.lock() = path;
                if STATE.with(|s| s.borrow().1) {
                    let mut nid = base(hwnd);
                    nid.uFlags = NIF_ICON;
                    nid.hIcon = app_icon();
                    unsafe {
                        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
                    }
                }
            }
        }
    }
}

fn starts_gesture(since_last_ms: Option<u64>, double_click_ms: u64) -> bool {
    since_last_ms.is_none_or(|ms| ms > double_click_ms + GESTURE_SLACK_MS)
}

fn first_of_gesture() -> bool {
    let double_click =
        u64::from(unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime() });
    let now = std::time::Instant::now();
    let since = LAST_OPEN.with(|cell| {
        let prev = cell.get();
        cell.set(Some(now));
        prev.map(|t| now.saturating_duration_since(t).as_millis() as u64)
    });
    starts_gesture(since, double_click)
}

fn emit(event: TrayEvent) {
    if let Some(t) = TRAY.get() {
        if let Some(ref f) = *t.on_event.lock() {
            f(event);
        }
    }
}

fn show_menu(hwnd: HWND) {
    let labels = STATE.with(|s| s.borrow().0.clone());
    let Some(labels) = labels else {
        return;
    };
    unsafe {
        let menu = CreatePopupMenu().unwrap_or_default();
        let open: Vec<u16> = labels.open.encode_utf16().chain(std::iter::once(0)).collect();
        let quit: Vec<u16> = labels.quit.encode_utf16().chain(std::iter::once(0)).collect();
        let _ = AppendMenuW(menu, MF_STRING, ID_OPEN, PCWSTR(open.as_ptr()));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, ID_QUIT, PCWSTR(quit.as_ptr()));
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RIGHTBUTTON | TPM_BOTTOMALIGN | TPM_RETURNCMD,
            pt.x,
            pt.y,
            Some(0),
            hwnd,
            None,
        );
        let _ = DestroyMenu(menu);
        match cmd.0 as usize {
            ID_OPEN => emit(TrayEvent::Open),
            ID_QUIT => emit(TrayEvent::Quit),
            _ => {}
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_CMD => {
            run_commands(hwnd);
            LRESULT(0)
        }
        WM_TRAY => {
            let event = lparam.0 as u32;
            match event {
                WM_LBUTTONUP | WM_LBUTTONDBLCLK | NIN_SELECT => {
                    if first_of_gesture() {
                        emit(TrayEvent::Open);
                    }
                }
                WM_RBUTTONUP | WM_CONTEXTMENU => show_menu(hwnd),
                _ => {}
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            remove_icon(hwnd);
            LRESULT(0)
        }
        _ => {
            // Re-add icon after Explorer restart.
            static TASKBAR_CREATED: OnceLock<u32> = OnceLock::new();
            let taskbar = *TASKBAR_CREATED.get_or_init(|| unsafe {
                RegisterWindowMessageW(w!("TaskbarCreated"))
            });
            if msg == taskbar {
                STATE.with(|s| {
                    if let Some(labels) = s.borrow().0.clone() {
                        s.borrow_mut().1 = false;
                        ensure_icon(hwnd, &labels.tooltip);
                    }
                });
                return LRESULT(0);
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
    }
}

trait OsStrEncodeWide {
    fn encode_wide(&self) -> impl Iterator<Item = u16>;
}

impl OsStrEncodeWide for std::ffi::OsStr {
    fn encode_wide(&self) -> impl Iterator<Item = u16> {
        std::os::windows::ffi::OsStrExt::encode_wide(self)
    }
}
