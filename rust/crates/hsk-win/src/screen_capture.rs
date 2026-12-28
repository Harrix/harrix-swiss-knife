//! Monitor list and GDI screen grab for the Fluent gallery System helpers page.

use windows::core::BOOL;
use windows::Win32::Foundation::{LPARAM, POINT, RECT, TRUE};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, EnumDisplayMonitors,
    GetDC, GetMonitorInfoW, MonitorFromPoint, ReleaseDC, SelectObject, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, CAPTUREBLT, DIB_RGB_COLORS, HBITMAP, HDC, HMONITOR, MONITORINFO,
    MONITORINFOEXW, MONITOR_DEFAULTTONEAREST, SRCCOPY,
};

/// One connected monitor.
#[derive(Clone, Debug)]
pub struct ScreenInfo {
    /// Index in [`list_screens`].
    pub index: usize,
    /// Device name (`\\.\DISPLAY1`).
    pub name: String,
    /// Left edge in virtual-desktop pixels.
    pub x: i32,
    /// Top edge in virtual-desktop pixels.
    pub y: i32,
    /// Width in pixels.
    pub width: i32,
    /// Height in pixels.
    pub height: i32,
}

/// RGBA8 screenshot of one monitor.
#[derive(Clone, Debug)]
pub struct CapturedScreen {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Packed RGBA rows, top to bottom.
    pub rgba: Vec<u8>,
}

const MONITORINFOF_PRIMARY: u32 = 1;

/// Return the connected monitors, primary first.
pub fn list_screens() -> Vec<ScreenInfo> {
    let mut monitors: Vec<(HMONITOR, bool, RECT, String)> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(enum_monitor),
            LPARAM(&mut monitors as *mut _ as isize),
        );
    }
    monitors.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then(a.2.left.cmp(&b.2.left))
            .then(a.2.top.cmp(&b.2.top))
    });
    monitors
        .into_iter()
        .enumerate()
        .map(|(index, (_handle, _primary, rect, name))| ScreenInfo {
            index,
            name,
            x: rect.left,
            y: rect.top,
            width: (rect.right - rect.left).max(0),
            height: (rect.bottom - rect.top).max(0),
        })
        .collect()
}

/// Grab the whole monitor at `index`.
pub fn capture_screen(index: usize) -> Option<CapturedScreen> {
    let screens = list_screens();
    let screen = screens.get(index)?;
    if screen.width <= 0 || screen.height <= 0 {
        return None;
    }
    grab_rect(screen.x, screen.y, screen.width, screen.height)
}

/// Grab every connected monitor at native resolution.
pub fn capture_all_screens() -> Vec<(ScreenInfo, CapturedScreen)> {
    list_screens()
        .into_iter()
        .filter_map(|screen| {
            let image = capture_screen(screen.index)?;
            Some((screen, image))
        })
        .collect()
}

/// Full monitor rectangle under `(x, y)`, including the taskbar.
///
/// Returns `(x, y, width, height)` in virtual-desktop pixels.
pub fn monitor_rect_at(x: i32, y: i32) -> (i32, i32, i32, i32) {
    monitor_info_at(x, y, |info| info.rcMonitor)
}

/// Work area of the monitor under `(x, y)`, excluding the taskbar.
///
/// Returns `(x, y, width, height)` in virtual-desktop pixels.
pub fn work_area_at(x: i32, y: i32) -> (i32, i32, i32, i32) {
    monitor_info_at(x, y, |info| info.rcWork)
}

fn monitor_info_at(
    x: i32,
    y: i32,
    rect: impl FnOnce(&MONITORINFO) -> RECT,
) -> (i32, i32, i32, i32) {
    unsafe {
        let monitor = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info).as_bool() {
            let area = rect(&info);
            return (
                area.left,
                area.top,
                (area.right - area.left).max(1),
                (area.bottom - area.top).max(1),
            );
        }
    }
    (0, 0, 1920, 1080)
}

/// Union of monitor rectangles in virtual-desktop pixels.
pub fn virtual_screen_bounds(screens: &[ScreenInfo]) -> Option<(i32, i32, i32, i32)> {
    let first = screens.first()?;
    let mut left = first.x;
    let mut top = first.y;
    let mut right = first.x + first.width;
    let mut bottom = first.y + first.height;
    for screen in screens.iter().skip(1) {
        left = left.min(screen.x);
        top = top.min(screen.y);
        right = right.max(screen.x + screen.width);
        bottom = bottom.max(screen.y + screen.height);
    }
    Some((left, top, right - left, bottom - top))
}

unsafe extern "system" fn enum_monitor(
    monitor: HMONITOR,
    _hdc: HDC,
    _rect: *mut RECT,
    data: LPARAM,
) -> BOOL {
    let monitors = unsafe { &mut *(data.0 as *mut Vec<(HMONITOR, bool, RECT, String)>) };
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
    let ok = unsafe {
        GetMonitorInfoW(
            monitor,
            &mut info as *mut MONITORINFOEXW as *mut MONITORINFO,
        )
    };
    if !ok.as_bool() {
        return TRUE;
    }
    let name = utf16_z(&info.szDevice);
    let primary = info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0;
    monitors.push((monitor, primary, info.monitorInfo.rcMonitor, name));
    TRUE
}

fn utf16_z(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

fn grab_rect(x: i32, y: i32, width: i32, height: i32) -> Option<CapturedScreen> {
    unsafe {
        let screen_dc = GetDC(None);
        if screen_dc.is_invalid() {
            return None;
        }
        let memory_dc = CreateCompatibleDC(Some(screen_dc));
        if memory_dc.is_invalid() {
            let _ = ReleaseDC(None, screen_dc);
            return None;
        }
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let bitmap =
            match CreateDIBSection(Some(screen_dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
                Ok(bitmap) if !bits.is_null() => bitmap,
                Ok(bitmap) => {
                    let _ = DeleteObject(bitmap.into());
                    cleanup_dcs(memory_dc, screen_dc, None);
                    return None;
                }
                Err(_) => {
                    cleanup_dcs(memory_dc, screen_dc, None);
                    return None;
                }
            };
        let previous = SelectObject(memory_dc, bitmap.into());
        let blit = BitBlt(
            memory_dc,
            0,
            0,
            width,
            height,
            Some(screen_dc),
            x,
            y,
            SRCCOPY | CAPTUREBLT,
        );
        let captured = if blit.is_ok() {
            let count = (width as usize) * (height as usize) * 4;
            let bgra = std::slice::from_raw_parts(bits.cast::<u8>(), count);
            let mut rgba = Vec::with_capacity(count);
            for px in bgra.chunks_exact(4) {
                rgba.extend_from_slice(&[px[2], px[1], px[0], 255]);
            }
            Some(CapturedScreen {
                width: width as u32,
                height: height as u32,
                rgba,
            })
        } else {
            None
        };
        if !previous.is_invalid() {
            let _ = SelectObject(memory_dc, previous);
        }
        cleanup_dcs(memory_dc, screen_dc, Some(bitmap));
        captured
    }
}

unsafe fn cleanup_dcs(memory_dc: HDC, screen_dc: HDC, bitmap: Option<HBITMAP>) {
    if let Some(bitmap) = bitmap {
        let _ = unsafe { DeleteObject(bitmap.into()) };
    }
    let _ = unsafe { DeleteDC(memory_dc) };
    let _ = unsafe { ReleaseDC(None, screen_dc) };
}
