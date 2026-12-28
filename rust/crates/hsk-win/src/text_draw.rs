//! GDI text blit into an RGBA buffer for screenshot annotations.

use windows::core::PCWSTR;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC, DeleteObject, DrawTextW, GetDC,
    ReleaseDC, SelectObject, SetBkMode, SetTextColor, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DIB_RGB_COLORS,
    DT_LEFT, DT_NOPREFIX, DT_WORDBREAK, FF_DONTCARE, FW_NORMAL, OUT_DEFAULT_PRECIS, TRANSPARENT,
};

/// Draw `text` into a top-down RGBA buffer. Returns the painted height in pixels.
pub fn draw_text_rgba(
    rgba: &mut [u8],
    width: u32,
    height: u32,
    x: i32,
    y: i32,
    text: &str,
    color: [u8; 4],
    font_px: i32,
) -> i32 {
    if text.is_empty() || width == 0 || height == 0 {
        return 0;
    }
    let mut wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let screen = GetDC(None);
        if screen.is_invalid() {
            return 0;
        }
        let memory = CreateCompatibleDC(Some(screen));
        if memory.is_invalid() {
            let _ = ReleaseDC(None, screen);
            return 0;
        }
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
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
        let bitmap = match CreateDIBSection(Some(screen), &info, DIB_RGB_COLORS, &mut bits, None, 0)
        {
            Ok(bitmap) if !bits.is_null() => bitmap,
            Ok(bitmap) => {
                let _ = DeleteObject(bitmap.into());
                let _ = DeleteDC(memory);
                let _ = ReleaseDC(None, screen);
                return 0;
            }
            Err(_) => {
                let _ = DeleteDC(memory);
                let _ = ReleaseDC(None, screen);
                return 0;
            }
        };
        let previous_bitmap = SelectObject(memory, bitmap.into());
        let pixels =
            std::slice::from_raw_parts_mut(bits.cast::<u8>(), (width * height * 4) as usize);
        for (dst, src) in pixels.chunks_exact_mut(4).zip(rgba.chunks_exact(4)) {
            dst[0] = src[2];
            dst[1] = src[1];
            dst[2] = src[0];
            dst[3] = src[3];
        }
        let face: Vec<u16> = "Segoe UI\0".encode_utf16().collect();
        let font = CreateFontW(
            -font_px.max(8),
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
            (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
            PCWSTR(face.as_ptr()),
        );
        let previous_font = SelectObject(memory, font.into());
        let _ = SetBkMode(memory, TRANSPARENT);
        let _ = SetTextColor(
            memory,
            windows::Win32::Foundation::COLORREF(
                u32::from(color[0]) | (u32::from(color[1]) << 8) | (u32::from(color[2]) << 16),
            ),
        );
        let mut rect = RECT {
            left: x,
            top: y,
            right: width as i32 - 4,
            bottom: height as i32 - 4,
        };
        let drawn = DrawTextW(
            memory,
            &mut wide,
            &mut rect,
            DT_LEFT | DT_WORDBREAK | DT_NOPREFIX,
        );
        for (dst, src) in rgba.chunks_exact_mut(4).zip(pixels.chunks_exact(4)) {
            dst[0] = src[2];
            dst[1] = src[1];
            dst[2] = src[0];
            dst[3] = 255;
        }
        if !previous_font.is_invalid() {
            let _ = SelectObject(memory, previous_font);
        }
        if !font.is_invalid() {
            let _ = DeleteObject(font.into());
        }
        if !previous_bitmap.is_invalid() {
            let _ = SelectObject(memory, previous_bitmap);
        }
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(memory);
        let _ = ReleaseDC(None, screen);
        drawn
    }
}
