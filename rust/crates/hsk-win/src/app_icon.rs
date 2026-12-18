//! Apply the app icon to GPUI windows (taskbar / Alt-Tab / class icons).
//!
//! Prefer `logo.svg` with the same padding as Python `write_padded_ico`
//! (`pad_ratio` 0.14). Edge-to-edge marks look oversized and get clipped in the
//! Win11 taskbar button; padded bitmaps match the Python shell icon.

use std::ffi::c_void;
use std::path::Path;

use windows::core::{BOOL, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, TRUE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateBitmap, CreateDIBSection, DeleteObject, GetDC, GetDeviceCaps, ReleaseDC, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, LOGPIXELSX,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, EnumWindows, GetClassNameW, GetWindowThreadProcessId, LoadImageW,
    SendMessageTimeoutW, SetClassLongPtrW, GCLP_HICON, GCLP_HICONSM, HICON, ICONINFO, ICON_BIG,
    ICON_SMALL, IMAGE_ICON, LR_DEFAULTCOLOR, LR_LOADFROMFILE, SMTO_ABORTIFHUNG, WM_SETICON,
};

use crate::svg_raster::svg_bytes_to_rgba_scaled;

/// Python `icon_assets._PAD_RATIO` — transparent margin on each side.
const PAD_RATIO: f32 = 0.14;
/// Content scale = 1 − 2 × pad (mark fits inside the shell icon slot).
const SHELL_CONTENT_SCALE: f32 = 1.0 - 2.0 * PAD_RATIO;
/// Logical sizes Windows expects for `ICON_SMALL` / `ICON_BIG` (before DPI).
const LOGICAL_SMALL: i32 = 16;
const LOGICAL_BIG: i32 = 32;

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

fn icon_px(logical: i32) -> i32 {
    let scale = system_dpi() / 96.0;
    ((logical as f32) * scale).round().max(logical as f32) as i32
}

fn logo_svg_beside(ico: &Path) -> Option<std::path::PathBuf> {
    let svg = ico.with_file_name("logo.svg");
    svg.is_file().then_some(svg)
}

/// Padded SVG → `HICON` (Python shell / installer padding).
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
    // tiny-skia premultiplied RGBA → DIB BGRA (swap R/B, keep premul alpha).
    let mut bgra = Vec::with_capacity(expected);
    for px in rgba[..expected].chunks_exact(4) {
        bgra.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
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

/// Set the process window-class icon and every open `Zed::Window` (GPUI) to `ico_path`.
///
/// Shell icons use DPI × 16/32 with Python's 14% pad so the mark stays inside the
/// taskbar button (edge-to-edge SVG was clipped and looked oversized).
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

    let big_px = icon_px(LOGICAL_BIG);
    let small_px = icon_px(LOGICAL_SMALL);
    let (Some(big), Some(small)) = (load_icon(ico_path, big_px), load_icon(ico_path, small_px))
    else {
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
