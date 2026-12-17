//! System tray icon (Win32 `Shell_NotifyIcon`), inspired by rustyfiles `rf-win/tray.rs`.

use std::cell::Cell;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use parking_lot::Mutex;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BITMAP, BitBlt, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_MENU, COLOR_MENUTEXT,
    CreateCompatibleDC, DFC_MENU, DFCS_MENUARROW, DT_LEFT, DT_SINGLELINE, DT_VCENTER, DeleteDC,
    DrawFrameControl, DrawTextW, FillRect, GetObjectW, GetSysColor, GetSysColorBrush,
    GetTextExtentPoint32W, HBITMAP, HGDIOBJ, SRCCOPY, SelectObject, SetBkMode, SetTextColor,
    TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{
    DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_SELECTED, ODT_MENU,
};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION,
    NIN_SELECT, NOTIFYICON_VERSION_4, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DispatchMessageW,
    GetCursorPos, GetMenuItemCount, GetMessageW, GetSystemMetrics, HICON, HMENU, IMAGE_ICON,
    InsertMenuItemW, LR_DEFAULTCOLOR, LR_LOADFROMFILE, LoadImageW, MENUITEMINFOW, MF_SEPARATOR,
    MFT_OWNERDRAW, MIIM_DATA, MIIM_FTYPE, MIIM_ID, MIIM_SUBMENU, MSG, PostMessageW, RegisterClassW,
    RegisterWindowMessageW, SM_CXSMICON, SM_CYSMICON, SetForegroundWindow, TPM_BOTTOMALIGN,
    TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, TranslateMessage, WM_APP, WM_CONTEXTMENU,
    WM_DESTROY, WM_DRAWITEM, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_MEASUREITEM, WM_QUIT, WNDCLASSW,
    WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::{PCWSTR, w};

use crate::menu_icon;
use crate::ui_font;

/// Events posted from the tray thread to the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrayEvent {
    Open,
    Quit,
    RunAction(String),
}

/// Nested tray menu entry (mirrors Python tray groups / actions).
#[derive(Clone, Debug, Default)]
pub struct MenuItem {
    pub id: String,
    pub title: String,
    /// Absolute path to a colored SVG (preferred), from the Python catalog.
    pub icon_path: String,
    /// Emoji / glyph fallback when `icon_path` is missing.
    pub icon_emoji: String,
    pub children: Vec<MenuItem>,
}

/// Menu / tooltip labels.
#[derive(Clone, Debug)]
pub struct Labels {
    pub tooltip: String,
    pub open: String,
    pub quit: String,
    /// Absolute SVG path for the Exit row (Python `symbol__not.svg`).
    pub quit_icon_path: String,
    /// Nested catalog shown under the tray context menu.
    pub items: Vec<MenuItem>,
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
const ID_QUIT: usize = 2;
const ID_ACTION_BASE: usize = 100;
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
                STATE.with(|s| s.borrow_mut().0.replace(l.clone()));
                if !ensure_icon(hwnd, &tip) {
                    let mut nid = base(hwnd);
                    nid.uFlags = NIF_TIP | NIF_SHOWTIP;
                    copy_into(&mut nid.szTip, &tip);
                    unsafe {
                        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
                    }
                }
                // After the icon is up: Roboto + icon bitmaps (Python builds QIcons once).
                ui_font::ensure_ui_font_loaded();
                let _ = ui_font::menu_font();
                warm_menu_icons(&l);
            }
            Cmd::Hide => {
                STATE.with(|s| s.borrow_mut().0 = None);
                menu_icon::clear_cache();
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

fn warm_menu_icons(labels: &Labels) {
    fn walk(items: &[MenuItem]) {
        for item in items {
            menu_icon::warm(&item.icon_path, &item.icon_emoji);
            if !item.children.is_empty() {
                walk(&item.children);
            }
        }
    }
    walk(&labels.items);
    if !labels.quit_icon_path.is_empty() {
        menu_icon::warm(&labels.quit_icon_path, "");
    } else {
        menu_icon::warm("", "×");
    }
}

/// Owner-draw payload for one tray row (native HMENU always uses the system
/// menu font unless we paint with Roboto ourselves).
struct OdItem {
    title: String,
    bitmap: Option<HBITMAP>,
    has_submenu: bool,
}

unsafe fn append_od_item(
    menu: HMENU,
    item: &MenuItem,
    command_id: u32,
    submenu: Option<HMENU>,
    owned: &mut Vec<*mut OdItem>,
) {
    let od = Box::new(OdItem {
        title: item.title.clone(),
        bitmap: menu_icon::bitmap_for(&item.icon_path, &item.icon_emoji),
        has_submenu: submenu.is_some(),
    });
    let ptr = Box::into_raw(od);
    owned.push(ptr);

    let mut mask = MIIM_FTYPE | MIIM_DATA;
    if submenu.is_some() {
        mask |= MIIM_SUBMENU;
    } else {
        mask |= MIIM_ID;
    }
    let info = MENUITEMINFOW {
        cbSize: std::mem::size_of::<MENUITEMINFOW>() as u32,
        fMask: mask,
        fType: MFT_OWNERDRAW,
        wID: command_id,
        hSubMenu: submenu.unwrap_or_default(),
        dwItemData: ptr as usize,
        ..Default::default()
    };
    let pos = GetMenuItemCount(Some(menu)).max(0) as u32;
    let _ = InsertMenuItemW(menu, pos, true, &info);
}

unsafe fn append_catalog(
    menu: HMENU,
    items: &[MenuItem],
    next_id: &mut usize,
    id_map: &mut HashMap<usize, String>,
    owned: &mut Vec<*mut OdItem>,
) {
    for item in items {
        if !item.children.is_empty() {
            let Ok(sub) = CreatePopupMenu() else {
                continue;
            };
            append_catalog(sub, &item.children, next_id, id_map, owned);
            append_od_item(menu, item, 0, Some(sub), owned);
        } else if item.id.is_empty() {
            continue;
        } else {
            let id = *next_id;
            *next_id += 1;
            id_map.insert(id, item.id.clone());
            append_od_item(menu, item, id as u32, None, owned);
        }
    }
}

unsafe fn measure_od_item(mis: &mut MEASUREITEMSTRUCT) {
    if mis.CtlType != ODT_MENU || mis.itemData == 0 {
        return;
    }
    let od = &*(mis.itemData as *const OdItem);
    let font = ui_font::menu_font();
    let hdc = CreateCompatibleDC(None);
    let old = SelectObject(hdc, HGDIOBJ(font.0));
    let text: Vec<u16> = od.title.encode_utf16().collect();
    let mut size = SIZE::default();
    if !text.is_empty() {
        let _ = GetTextExtentPoint32W(hdc, &text, &mut size);
    }
    let _ = SelectObject(hdc, old);
    let _ = DeleteDC(hdc);

    let icon = menu_icon::menu_icon_px();
    let pad_x = 12;
    let gap = 8;
    let arrow = if od.has_submenu { 16 } else { 0 };
    let text_w = size.cx.max(8);
    mis.itemWidth = (pad_x + icon + gap + text_w + arrow + pad_x) as u32;
    mis.itemHeight = (icon + 10).max(size.cy + 10).max(24) as u32;
}

unsafe fn draw_od_item(dis: &DRAWITEMSTRUCT) {
    if dis.CtlType != ODT_MENU || dis.itemData == 0 {
        return;
    }
    let od = &*(dis.itemData as *const OdItem);
    let selected = (dis.itemState.0 & ODS_SELECTED.0) != 0;
    let hdc = dis.hDC;
    let rc = dis.rcItem;

    let bg = if selected {
        GetSysColorBrush(COLOR_HIGHLIGHT)
    } else {
        GetSysColorBrush(COLOR_MENU)
    };
    let _ = FillRect(hdc, &rc, bg);

    let icon = menu_icon::menu_icon_px();
    let pad_x = 8;
    if let Some(bmp) = od.bitmap {
        let mut bm = BITMAP::default();
        if GetObjectW(
            HGDIOBJ(bmp.0),
            std::mem::size_of::<BITMAP>() as i32,
            Some(std::ptr::addr_of_mut!(bm).cast()),
        ) != 0
        {
            let mem = CreateCompatibleDC(Some(hdc));
            let old = SelectObject(mem, HGDIOBJ(bmp.0));
            let x = rc.left + pad_x;
            let y = rc.top + (rc.bottom - rc.top - bm.bmHeight).max(0) / 2;
            let _ = BitBlt(
                hdc,
                x,
                y,
                bm.bmWidth.min(icon),
                bm.bmHeight.min(icon),
                Some(mem),
                0,
                0,
                SRCCOPY,
            );
            let _ = SelectObject(mem, old);
            let _ = DeleteDC(mem);
        }
    }

    let font = ui_font::menu_font();
    let old_font = SelectObject(hdc, HGDIOBJ(font.0));
    let _ = SetBkMode(hdc, TRANSPARENT);
    let text_color = if selected {
        GetSysColor(COLOR_HIGHLIGHTTEXT)
    } else {
        GetSysColor(COLOR_MENUTEXT)
    };
    let _ = SetTextColor(hdc, COLORREF(text_color));

    let mut text: Vec<u16> = od.title.encode_utf16().collect();
    let mut text_rc = RECT {
        left: rc.left + pad_x + icon + 8,
        top: rc.top,
        right: rc.right - if od.has_submenu { 18 } else { 8 },
        bottom: rc.bottom,
    };
    if !text.is_empty() {
        let _ = DrawTextW(
            hdc,
            &mut text,
            &mut text_rc,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
    }

    if od.has_submenu {
        let mut arrow_rc = RECT {
            left: rc.right - 16,
            top: rc.top,
            right: rc.right - 4,
            bottom: rc.bottom,
        };
        let _ = DrawFrameControl(hdc, &mut arrow_rc, DFC_MENU, DFCS_MENUARROW);
    }

    let _ = SelectObject(hdc, old_font);
}

fn show_menu(hwnd: HWND) {
    let labels = STATE.with(|s| s.borrow().0.clone());
    let Some(labels) = labels else {
        return;
    };
    unsafe {
        ui_font::ensure_ui_font_loaded();
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };
        // Match Python tray: no synthetic "Open Commands" — left-click opens the window;
        // catalog is submenus + root Main actions, then Exit.
        let mut next_id = ID_ACTION_BASE;
        let mut id_map = HashMap::new();
        let mut owned: Vec<*mut OdItem> = Vec::new();

        // Split submenus vs root leaves so a separator can sit between them (Python style).
        let (submenus, roots): (Vec<&MenuItem>, Vec<&MenuItem>) = labels
            .items
            .iter()
            .partition(|item| !item.children.is_empty());
        let submenus: Vec<MenuItem> = submenus.into_iter().cloned().collect();
        let roots: Vec<MenuItem> = roots.into_iter().cloned().collect();
        append_catalog(menu, &submenus, &mut next_id, &mut id_map, &mut owned);
        if !submenus.is_empty() && !roots.is_empty() {
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        }
        append_catalog(menu, &roots, &mut next_id, &mut id_map, &mut owned);

        if !labels.items.is_empty() {
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        }
        // Exit uses the same red "not" glyph as Python `OnExit`.
        let exit_item = MenuItem {
            id: String::new(),
            title: labels.quit.clone(),
            icon_path: labels.quit_icon_path.clone(),
            icon_emoji: if labels.quit_icon_path.is_empty() {
                "×".into()
            } else {
                String::new()
            },
            children: Vec::new(),
        };
        append_od_item(menu, &exit_item, ID_QUIT as u32, None, &mut owned);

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
        for ptr in owned {
            drop(Box::from_raw(ptr));
        }
        let id = cmd.0 as usize;
        match id {
            ID_QUIT => emit(TrayEvent::Quit),
            _ => {
                if let Some(action) = id_map.get(&id) {
                    // OnCommands → show GPUI window instead of Python MainWindow.
                    if action == "OnCommands" {
                        emit(TrayEvent::Open);
                    } else {
                        emit(TrayEvent::RunAction(action.clone()));
                    }
                }
            }
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_CMD => {
            run_commands(hwnd);
            LRESULT(0)
        }
        WM_MEASUREITEM => {
            if lparam.0 != 0 {
                measure_od_item(&mut *(lparam.0 as *mut MEASUREITEMSTRUCT));
            }
            LRESULT(1)
        }
        WM_DRAWITEM => {
            if lparam.0 != 0 {
                draw_od_item(&*(lparam.0 as *const DRAWITEMSTRUCT));
            }
            LRESULT(1)
        }
        WM_TRAY => {
            // NOTIFYICON_VERSION_4: the event is in LOWORD(lParam).
            match (lparam.0 as u32) & 0xFFFF {
                x if x == WM_LBUTTONUP || x == NIN_SELECT || x == WM_LBUTTONDBLCLK => {
                    if STATE.with(|s| s.borrow().0.is_some()) && first_of_gesture() {
                        emit(TrayEvent::Open);
                    }
                }
                x if x == WM_CONTEXTMENU => show_menu(hwnd),
                _ => {}
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            remove_icon(hwnd);
            LRESULT(0)
        }
        _ => {
            static TASKBAR_CREATED: OnceLock<u32> = OnceLock::new();
            let taskbar = *TASKBAR_CREATED
                .get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) });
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
