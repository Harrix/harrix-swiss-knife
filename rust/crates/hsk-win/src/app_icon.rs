//! Apply the app icon to GPUI windows (taskbar / Alt-Tab / class icons).
//!
//! Prefer `logo.svg` rasterized large, with straight (not premultiplied) alpha.
//! A 16×32 premul bitmap is what the taskbar stretches into a gray, blurry mark.
//! Icons are cached so a new HWND can take them during `HCBT_CREATEWND`, before
//! the window is shown on the taskbar.

use std::ffi::c_void;
use std::path::{Path, PathBuf};

use parking_lot::Mutex;
use windows::core::{w, BOOL, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, TRUE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateBitmap, CreateDIBSection, DeleteObject, GetDC, GetDeviceCaps, ReleaseDC, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, LOGPIXELSX,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, EnumWindows, GetClassNameW, GetWindowThreadProcessId, LoadImageW,
    SendMessageTimeoutW, SendMessageW, SetClassLongPtrW, GCLP_HICON, GCLP_HICONSM, HICON, ICONINFO,
    ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_DEFAULTCOLOR, LR_LOADFROMFILE, SMTO_ABORTIFHUNG,
    WM_SETICON,
};

use crate::svg_raster::svg_bytes_to_rgba_scaled;

/// Same ID as Python `ensure_windows_app_user_model_id`.
const APP_USER_MODEL_ID: PCWSTR = w!("Harrix.SwissKnife");
/// Logo artwork already has margin in the viewBox; extra pad made the mark tiny.
const SHELL_CONTENT_SCALE: f32 = 1.0;
/// Physical sizes handed to `WM_SETICON`. Larger than the taskbar slot so Windows
/// scales down (sharp) instead of stretching a 16×16 frame.
const ICON_SMALL_PX: i32 = 64;
const ICON_BIG_PX: i32 = 256;

struct CachedIcons {
    path: Option<PathBuf>,
    big: isize,
    small: isize,
}

static ICONS: Mutex<Option<CachedIcons>> = Mutex::new(None);

fn wide(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn system_dpi() -> f32 {
    unsafe {
        let hdc = GetDC(None);
        if hdc.is_invalid() {
            return 96.0;
        }
        let dpi = GetDeviceCaps(Some(hdc), LOGPIXELSX);
        let _ = ReleaseDC(None, hdc);
        if dpi > 0 {
            dpi as f32
        } else {
            96.0
        }
    }
}

fn icon_px(base: i32) -> i32 {
    let scale = (system_dpi() / 96.0).max(1.0);
    ((base as f32) * scale).round() as i32
}

fn logo_svg_beside(ico: &Path) -> Option<std::path::PathBuf> {
    let svg = ico.with_file_name("logo.svg");
    svg.is_file().then_some(svg)
}

/// SVG → `HICON` at `size`×`size` device pixels.
fn hicon_from_logo_svg(svg: &Path, size: i32) -> Option<HICON> {
    let size = size.max(16) as u32;
    let data = std::fs::read(svg).ok()?;
    let (_, _, rgba) = svg_bytes_to_rgba_scaled(&data, size, SHELL_CONTENT_SCALE)?;
    hicon_from_rgba(&rgba, size, size)
}

fn hicon_from_rgba(rgba: &[u8], width: u32, height: u32) -> Option<HICON> {
    let expected = (width * height * 4) as usize;
    if rgba.len() < expected || width == 0 || height == 0 {
        return None;
    }
    // tiny-skia is premultiplied RGBA. Win32 icons want straight BGRA; premul
    // edges composite as a gray halo on the light taskbar.
    let mut bgra = Vec::with_capacity(expected);
    for px in rgba[..expected].chunks_exact(4) {
        let (r, g, b, a) = unpremultiply(px[0], px[1], px[2], px[3]);
        bgra.extend_from_slice(&[b, g, r, a]);
    }
    let color = create_color_dib(&bgra, width, height)?;
    let mask = create_empty_mask(width, height)?;
    let info = ICONINFO {
        fIcon: TRUE,
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: mask,
        hbmColor: color,
    };
    let icon = unsafe { CreateIconIndirect(&info).ok() };
    unsafe {
        let _ = DeleteObject(color.into());
        let _ = DeleteObject(mask.into());
    }
    icon
}

fn unpremultiply(r: u8, g: u8, b: u8, a: u8) -> (u8, u8, u8, u8) {
    if a == 0 {
        return (0, 0, 0, 0);
    }
    if a == 255 {
        return (r, g, b, a);
    }
    let lift = |c: u8| ((c as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8;
    (lift(r), lift(g), lift(b), a)
}

fn create_color_dib(bgra: &[u8], width: u32, height: u32) -> Option<HBITMAP> {
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width as i32,
            biHeight: -(height as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    unsafe {
        let mut bits: *mut c_void = std::ptr::null_mut();
        let bmp = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
        if bits.is_null() {
            let _ = DeleteObject(bmp.into());
            return None;
        }
        std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits.cast::<u8>(), bgra.len());
        Some(bmp)
    }
}

fn create_empty_mask(width: u32, height: u32) -> Option<HBITMAP> {
    let stride = ((width as usize + 31) / 32) * 4;
    let bits = vec![0u8; stride * height as usize];
    unsafe {
        let bmp = CreateBitmap(
            width as i32,
            height as i32,
            1,
            1,
            Some(bits.as_ptr().cast()),
        );
        if bmp.is_invalid() {
            None
        } else {
            Some(bmp)
        }
    }
}

fn load_icon_file(path: Option<&Path>, size: i32) -> Option<HICON> {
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

fn load_icon(path: Option<&Path>, size: i32) -> Option<HICON> {
    if let Some(ico) = path {
        if let Some(svg) = logo_svg_beside(ico) {
            if let Some(icon) = hicon_from_logo_svg(&svg, size) {
                return Some(icon);
            }
        }
    }
    load_icon_file(path, size)
}

fn cached_handles() -> Option<(HICON, HICON)> {
    let guard = ICONS.lock();
    let cached = guard.as_ref()?;
    Some((HICON(cached.big as *mut _), HICON(cached.small as *mut _)))
}

/// Rasterize and keep the shell icons so a new HWND can take them immediately.
pub fn prepare_window_icons(ico_path: Option<&Path>) {
    let path = ico_path.map(Path::to_path_buf);
    {
        let guard = ICONS.lock();
        if guard.as_ref().is_some_and(|cached| cached.path == path) {
            return;
        }
    }
    let big_px = icon_px(ICON_BIG_PX);
    let small_px = icon_px(ICON_SMALL_PX);
    let (Some(big), Some(small)) = (load_icon(ico_path, big_px), load_icon(ico_path, small_px))
    else {
        return;
    };
    *ICONS.lock() = Some(CachedIcons {
        path,
        big: big.0 as isize,
        small: small.0 as isize,
    });
}

fn ensure_cached(ico_path: Option<&Path>) -> Option<(HICON, HICON)> {
    if let Some(handles) = cached_handles() {
        if ico_path.is_none() {
            return Some(handles);
        }
        let same = ICONS
            .lock()
            .as_ref()
            .is_some_and(|cached| cached.path.as_deref() == ico_path);
        if same {
            return Some(handles);
        }
    }
    prepare_window_icons(ico_path);
    cached_handles()
}

fn set_hwnd_icons(hwnd: HWND, big: HICON, small: HICON, timeout_ms: Option<u32>) {
    unsafe {
        SetClassLongPtrW(hwnd, GCLP_HICON, big.0 as isize);
        SetClassLongPtrW(hwnd, GCLP_HICONSM, small.0 as isize);
        for (kind, icon) in [(ICON_BIG, big), (ICON_SMALL, small)] {
            if let Some(timeout_ms) = timeout_ms {
                let _ = SendMessageTimeoutW(
                    hwnd,
                    WM_SETICON,
                    WPARAM(kind as usize),
                    LPARAM(icon.0 as isize),
                    SMTO_ABORTIFHUNG,
                    timeout_ms,
                    None,
                );
            } else {
                let _ = SendMessageW(
                    hwnd,
                    WM_SETICON,
                    Some(WPARAM(kind as usize)),
                    Some(LPARAM(icon.0 as isize)),
                );
            }
        }
    }
}

/// Put the cached HSK icon on one GPUI HWND. No-op until [`prepare_window_icons`].
///
/// Call during window creation, before the HWND is shown, so the taskbar button
/// never appears with the empty class icon.
pub fn apply_icons_to_hwnd(hwnd: HWND) {
    let Some((big, small)) = cached_handles() else {
        return;
    };
    set_hwnd_icons(hwnd, big, small, None);
}

/// Tell the Windows taskbar this process is Harrix Swiss Knife.
///
/// Call before the first window is created.
pub fn ensure_app_user_model_id() {
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(APP_USER_MODEL_ID);
    }
}

/// Set the process window-class icon and every open `Zed::Window` (GPUI) to `ico_path`.
///
/// Shell icons are a 256px (and 64px) straight-alpha raster of `logo.svg`.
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

    let Some((big, small)) = ensure_cached(ico_path) else {
        crate::window_vis::apply_app_window_theme();
        return 0;
    };
    let mut windows: Vec<isize> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(cb), LPARAM(&mut windows as *mut _ as isize));
    }
    for &h in &windows {
        set_hwnd_icons(HWND(h as *mut _), big, small, Some(500));
    }
    crate::window_vis::apply_app_window_theme();
    windows.len()
}
