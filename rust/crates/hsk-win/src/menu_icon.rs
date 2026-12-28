//! Rasterize tray menu icons (SVG / emoji) to `HBITMAP` for Win32 menus.
//!
//! Bitmaps are cached for the tray thread lifetime so opening the menu does not
//! re-run resvg / DirectWrite for every row (that was multi-second on cold open).

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::path::Path;

use windows::core::w;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Factory, ID2D1RenderTarget, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT, D2D1_RENDER_TARGET_PROPERTIES,
    D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_USAGE_NONE,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    CreateDIBSection, DeleteObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICBitmap, IWICImagingFactory,
    WICBitmapCacheOnLoad, WICBitmapLockRead, WICRect,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSMICON, SM_CYSMICON};

type CacheKey = (String, String, i32);

thread_local! {
    static ICON_CACHE: RefCell<HashMap<CacheKey, HBITMAP>> = RefCell::new(HashMap::new());
    static EMOJI_FX: RefCell<Option<EmojiFactories>> = const { RefCell::new(None) };
}

struct EmojiFactories {
    wic: IWICImagingFactory,
    d2d: ID2D1Factory,
    dwrite: IDWriteFactory,
}

/// Logical menu icon size (clamped SM metrics; matches Python ~20px tray icons).
pub fn menu_icon_px() -> i32 {
    unsafe {
        let cx = GetSystemMetrics(SM_CXSMICON);
        let cy = GetSystemMetrics(SM_CYSMICON);
        cx.max(cy).max(16).min(24)
    }
}

/// Build an `HBITMAP` for a tray row: prefer SVG path, else emoji glyph.
///
/// Results are cached on the tray thread; callers must not `DeleteObject` them.
pub fn bitmap_for(icon_path: &str, icon_emoji: &str) -> Option<HBITMAP> {
    let size = menu_icon_px();
    let path = icon_path.trim();
    let emoji = icon_emoji.trim();
    let key = (path.to_string(), emoji.to_string(), size);
    ICON_CACHE.with(|cache| {
        if let Some(bmp) = cache.borrow().get(&key).copied() {
            if !bmp.is_invalid() {
                return Some(bmp);
            }
        }
        let bmp = rasterize_uncached(path, emoji, size)?;
        cache.borrow_mut().insert(key, bmp);
        Some(bmp)
    })
}

/// Pre-rasterize icons for a menu tree so the first right-click is instant.
pub fn warm(path: &str, emoji: &str) {
    let _ = bitmap_for(path, emoji);
}

fn rasterize_uncached(path: &str, emoji: &str, size: i32) -> Option<HBITMAP> {
    if !path.is_empty() {
        if let Some(bmp) = svg_file_to_hbitmap(Path::new(path), size as u32) {
            return Some(bmp);
        }
    }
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

fn ensure_com() {
    // Tray thread may already be initialized; S_FALSE is fine.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

fn emoji_factories() -> Option<EmojiFactories> {
    ensure_com();
    unsafe {
        let wic: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).ok()?;
        let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).ok()?;
        Some(EmojiFactories { wic, d2d, dwrite })
    }
}

/// Rasterize a color emoji to straight BGRA pixels (`size` × `size`).
pub fn emoji_to_bgra(emoji: &str, size: u32) -> Option<Vec<u8>> {
    if emoji.trim().is_empty() || size == 0 {
        return None;
    }
    EMOJI_FX
        .with(|slot| {
            if slot.borrow().is_none() {
                *slot.borrow_mut() = emoji_factories();
            }
            let fx = slot.borrow();
            let fx = fx.as_ref()?;
            unsafe { render_color_emoji_bgra(fx, emoji, size) }
        })
        .map(|mut pixels| {
            for px in pixels.chunks_exact_mut(4) {
                let alpha = px[3] as u32;
                if alpha > 0 && alpha < 255 {
                    px[0] = ((px[0] as u32 * 255) / alpha).min(255) as u8;
                    px[1] = ((px[1] as u32 * 255) / alpha).min(255) as u8;
                    px[2] = ((px[2] as u32 * 255) / alpha).min(255) as u8;
                }
            }
            pixels
        })
}

/// Color emoji via Direct2D + DirectWrite (`ENABLE_COLOR_FONT`).
///
/// Plain GDI `DrawTextW` only paints the monochrome fallback of Segoe UI Emoji;
/// Qt uses DirectWrite under the hood, which is why Python tray icons look colored.
fn emoji_to_hbitmap(emoji: &str, size: i32) -> Option<HBITMAP> {
    let size_u = size as u32;
    let pixels = EMOJI_FX.with(|slot| {
        if slot.borrow().is_none() {
            *slot.borrow_mut() = emoji_factories();
        }
        let fx = slot.borrow();
        let fx = fx.as_ref()?;
        unsafe { render_color_emoji_bgra(fx, emoji, size_u) }
    })?;
    create_dib(&pixels, size_u, size_u)
}

unsafe fn render_color_emoji_bgra(fx: &EmojiFactories, emoji: &str, size: u32) -> Option<Vec<u8>> {
    let wic_bitmap: IWICBitmap = fx
        .wic
        .CreateBitmap(
            size,
            size,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapCacheOnLoad,
        )
        .ok()?;

    let props = D2D1_RENDER_TARGET_PROPERTIES {
        r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: 96.0,
        dpiY: 96.0,
        usage: D2D1_RENDER_TARGET_USAGE_NONE,
        minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
    };
    let rt: ID2D1RenderTarget = fx
        .d2d
        .CreateWicBitmapRenderTarget(&wic_bitmap, &props)
        .ok()?;

    // Match Python `paint_centered_emoji` ~0.90 fill of the shorter side.
    let font_size = (size as f32) * 0.90;
    let format: IDWriteTextFormat = fx
        .dwrite
        .CreateTextFormat(
            w!("Segoe UI Emoji"),
            None,
            DWRITE_FONT_WEIGHT_NORMAL,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            font_size,
            w!("en-us"),
        )
        .ok()?;
    let _ = format.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
    let _ = format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

    rt.BeginDraw();
    let clear = D2D1_COLOR_F {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    };
    rt.Clear(Some(&clear));
    let brush_color = D2D1_COLOR_F {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };
    let brush = rt.CreateSolidColorBrush(&brush_color, None).ok()?;
    let layout = D2D_RECT_F {
        left: 0.0,
        top: 0.0,
        right: size as f32,
        bottom: size as f32,
    };
    let text: Vec<u16> = emoji.encode_utf16().collect();
    // Color fonts need this flag; without it Segoe UI Emoji is monochrome.
    rt.DrawText(
        &text,
        &format,
        &layout,
        &brush,
        D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
        DWRITE_MEASURING_MODE_NATURAL,
    );
    rt.EndDraw(None, None).ok()?;

    let rect = WICRect {
        X: 0,
        Y: 0,
        Width: size as i32,
        Height: size as i32,
    };
    let lock = wic_bitmap.Lock(&rect, WICBitmapLockRead.0 as u32).ok()?;
    let mut buf_size = 0u32;
    let mut ptr: *mut u8 = std::ptr::null_mut();
    lock.GetDataPointer(&mut buf_size, &mut ptr).ok()?;
    if ptr.is_null() || buf_size == 0 {
        return None;
    }
    let expected = size * size * 4;
    let src = std::slice::from_raw_parts(ptr, buf_size as usize);
    let mut out = vec![0u8; expected as usize];
    let copy_len = out.len().min(src.len());
    out[..copy_len].copy_from_slice(&src[..copy_len]);

    let mut any_visible = false;
    for px in out.chunks_exact(4) {
        if px[3] > 8 {
            any_visible = true;
            break;
        }
    }
    if !any_visible {
        return None;
    }
    Some(out)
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

/// Drop cached menu bitmaps (call when the tray is hidden / shutting down).
pub fn clear_cache() {
    ICON_CACHE.with(|cache| {
        let mut map = cache.borrow_mut();
        for bmp in map.values() {
            if !bmp.is_invalid() {
                unsafe {
                    let _ = DeleteObject((*bmp).into());
                }
            }
        }
        map.clear();
    });
}
