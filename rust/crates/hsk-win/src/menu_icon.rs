//! Rasterize tray menu icons (SVG / emoji) to `HBITMAP` for Win32 menus.

use std::ffi::c_void;
use std::path::Path;

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateCompatibleDC,
    CreateDIBSection, CreateFontW, DEFAULT_CHARSET, DEFAULT_PITCH, DIB_RGB_COLORS, DT_CENTER,
    DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW, FW_NORMAL, GetDC, HBITMAP,
    OUT_DEFAULT_PRECIS, ReleaseDC, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSMICON, SM_CYSMICON};
use windows::core::PCWSTR;

/// Logical menu icon size (clamped SM metrics; matches Python ~20px tray icons).
pub fn menu_icon_px() -> i32 {
    unsafe {
        let cx = GetSystemMetrics(SM_CXSMICON);
        let cy = GetSystemMetrics(SM_CYSMICON);
        cx.max(cy).max(16).min(24)
    }
}

/// Build an `HBITMAP` for a tray row: prefer SVG path, else emoji glyph.
pub fn bitmap_for(icon_path: &str, icon_emoji: &str) -> Option<HBITMAP> {
    let size = menu_icon_px();
    if !icon_path.is_empty() {
        if let Some(bmp) = svg_file_to_hbitmap(Path::new(icon_path), size as u32) {
            return Some(bmp);
        }
    }
    let emoji = icon_emoji.trim();
    if !emoji.is_empty() && !emoji.eq_ignore_ascii_case("•") {
        return emoji_to_hbitmap(emoji, size);
    }
    None
}

fn svg_file_to_hbitmap(path: &Path, size: u32) -> Option<HBITMAP> {
    let data = std::fs::read(path).ok()?;
    rasterize_svg(&data, size)
}

fn rasterize_svg(data: &[u8], size: u32) -> Option<HBITMAP> {
    // Lucide / stroke SVGs use `currentColor`; resolve it so strokes are visible.
    let mut opts = resvg::usvg::Options::default();
    opts.style_sheet = Some("svg { color: #111111; }".into());
    let tree = resvg::usvg::Tree::from_data(data, &opts).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size)?;
    let svg = tree.size();
    let scale = (size as f32 / svg.width()).min(size as f32 / svg.height());
    let tx = (size as f32 - svg.width() * scale) / 2.0;
    let ty = (size as f32 - svg.height() * scale) / 2.0;
    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale).post_translate(tx, ty);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    // tiny-skia: premultiplied RGBA → DIB wants BGRA (swap R/B).
    let mut pixels = pixmap.take();
    let mut any_visible = false;
    for px in pixels.chunks_exact_mut(4) {
        if px[3] > 8 {
            any_visible = true;
        }
        px.swap(0, 2);
    }
    if !any_visible {
        return None;
    }
    create_dib(&pixels, size, size)
}

fn emoji_to_hbitmap(emoji: &str, size: i32) -> Option<HBITMAP> {
    // Color emoji via GDI onto a zero-alpha DIB is invisible in Win32 menus
    // (`MIIM_BITMAP` honors alpha). Paint onto an opaque 32-bpp DIB instead.
    unsafe {
        use windows::Win32::Foundation::COLORREF;
        use windows::Win32::Graphics::Gdi::{
            CreateSolidBrush, FillRect, GetStockObject, WHITE_BRUSH,
        };

        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size,
                biHeight: -size,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let bmp = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
        if bits.is_null() {
            let _ = DeleteObject(bmp.into());
            return None;
        }

        let screen = GetDC(Some(HWND::default()));
        let mem = CreateCompatibleDC(Some(screen));
        let _ = ReleaseDC(Some(HWND::default()), screen);
        if mem.is_invalid() {
            let _ = DeleteObject(bmp.into());
            return None;
        }
        let old_bmp = SelectObject(mem, bmp.into());

        let mut rc = RECT {
            left: 0,
            top: 0,
            right: size,
            bottom: size,
        };
        let brush = CreateSolidBrush(COLORREF(0x00_FF_FF_FF));
        if !brush.is_invalid() {
            let _ = FillRect(mem, &rc, brush);
            let _ = DeleteObject(brush.into());
        } else {
            let stock = GetStockObject(WHITE_BRUSH);
            if !stock.is_invalid() {
                let _ = FillRect(mem, &rc, windows::Win32::Graphics::Gdi::HBRUSH(stock.0));
            }
        }

        let font = CreateFontW(
            size - 2,
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            DEFAULT_PITCH.0 as u32,
            PCWSTR(wide("Segoe UI Emoji").as_ptr()),
        );
        let old_font = SelectObject(mem, font.into());
        let _ = SetBkMode(mem, TRANSPARENT);
        let _ = SetTextColor(mem, COLORREF(0));
        let mut text = wide(emoji);
        let _ = DrawTextW(
            mem,
            &mut text,
            &mut rc,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        SelectObject(mem, old_font);
        SelectObject(mem, old_bmp);
        let _ = DeleteObject(font.into());
        let _ = DeleteDC(mem);

        // Force opaque alpha — GDI text often leaves A=0 on DIBs.
        let px = std::slice::from_raw_parts_mut(bits.cast::<u8>(), (size * size * 4) as usize);
        for pixel in px.chunks_exact_mut(4) {
            pixel[3] = 255;
        }
        Some(bmp)
    }
}

fn create_dib(pixels: &[u8], width: u32, height: u32) -> Option<HBITMAP> {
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
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits.cast::<u8>(), pixels.len());
        Some(bmp)
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Destroy bitmaps created for a menu after `TrackPopupMenu` returns.
pub fn destroy_bitmaps(bitmaps: &[HBITMAP]) {
    for bmp in bitmaps {
        if !bmp.is_invalid() {
            unsafe {
                let _ = DeleteObject((*bmp).into());
            }
        }
    }
}
