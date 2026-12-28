//! Fast raster decode through Windows Imaging Component.
//!
//! WIC uses the system JPEG codec and, when the AVIF extension is installed,
//! the system AVIF codec. Both are the same path Qt uses, so a thumbnail does
//! not wait for a full software decode.

use std::cell::RefCell;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows::core::{Interface, PCWSTR};
use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppRGBA, IWICBitmapSource, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeCustom,
    WICDecodeMetadataCacheOnLoad,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};

thread_local! {
    static FACTORY: RefCell<Option<IWICImagingFactory>> = const { RefCell::new(None) };
}

/// Decode `path` and shrink it so the longest side is at most `side`.
///
/// Returns straight RGBA pixels. `None` means WIC could not read the file.
pub fn thumbnail_rgba(path: &Path, side: u32) -> Option<(u32, u32, Vec<u8>)> {
    FACTORY.with(|slot| {
        if slot.borrow().is_none() {
            *slot.borrow_mut() = create_factory();
        }
        let factory = slot.borrow();
        let factory = factory.as_ref()?;
        unsafe { decode_thumbnail(factory, path, side) }
    })
}

fn create_factory() -> Option<IWICImagingFactory> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()
    }
}

unsafe fn decode_thumbnail(
    factory: &IWICImagingFactory,
    path: &Path,
    side: u32,
) -> Option<(u32, u32, Vec<u8>)> {
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let decoder = factory
        .CreateDecoderFromFilename(
            PCWSTR(wide.as_ptr()),
            None,
            GENERIC_READ,
            WICDecodeMetadataCacheOnLoad,
        )
        .ok()?;
    let frame = decoder.GetFrame(0).ok()?;
    let mut source: IWICBitmapSource = frame.cast().ok()?;
    let mut width = 0u32;
    let mut height = 0u32;
    source.GetSize(&mut width, &mut height).ok()?;
    if width == 0 || height == 0 {
        return None;
    }
    if side > 0 && width.max(height) > side {
        let scale = side as f32 / width.max(height) as f32;
        let next_w = ((width as f32 * scale).round() as u32).max(1);
        let next_h = ((height as f32 * scale).round() as u32).max(1);
        let scaler = factory.CreateBitmapScaler().ok()?;
        scaler
            .Initialize(&source, next_w, next_h, WICBitmapInterpolationModeFant)
            .ok()?;
        source = scaler.cast().ok()?;
        width = next_w;
        height = next_h;
    }
    let converter = factory.CreateFormatConverter().ok()?;
    converter
        .Initialize(
            &source,
            &GUID_WICPixelFormat32bppRGBA,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeCustom,
        )
        .ok()?;
    let rgba: IWICBitmapSource = converter.cast().ok()?;
    let stride = width.checked_mul(4)?;
    let mut pixels = vec![0u8; stride.checked_mul(height)? as usize];
    rgba.CopyPixels(std::ptr::null(), stride, &mut pixels)
        .ok()?;
    Some((width, height, pixels))
}

#[cfg(test)]
mod tests {
    use super::thumbnail_rgba;
    use std::path::PathBuf;

    /// 1×1 JPEG, enough to prove the system decoder returns pixels.
    const TINY_JPEG: &[u8] = &[
        0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, 0x4A, 0x46, 0x49, 0x46, 0x00, 0x01, 0x01, 0x00, 0x00,
        0x01, 0x00, 0x01, 0x00, 0x00, 0xFF, 0xDB, 0x00, 0x43, 0x00, 0x08, 0x06, 0x06, 0x07, 0x06,
        0x05, 0x08, 0x07, 0x07, 0x07, 0x09, 0x09, 0x08, 0x0A, 0x0C, 0x14, 0x0D, 0x0C, 0x0B, 0x0B,
        0x0C, 0x19, 0x12, 0x13, 0x0F, 0x14, 0x1D, 0x1A, 0x1F, 0x1E, 0x1D, 0x1A, 0x1C, 0x1C, 0x20,
        0x24, 0x2E, 0x27, 0x20, 0x22, 0x2C, 0x23, 0x1C, 0x1C, 0x28, 0x37, 0x29, 0x2C, 0x30, 0x31,
        0x34, 0x34, 0x34, 0x1F, 0x27, 0x39, 0x3D, 0x38, 0x32, 0x3C, 0x2E, 0x33, 0x34, 0x32, 0xFF,
        0xC0, 0x00, 0x0B, 0x08, 0x00, 0x01, 0x00, 0x01, 0x01, 0x01, 0x11, 0x00, 0xFF, 0xC4, 0x00,
        0x14, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x08, 0xFF, 0xC4, 0x00, 0x14, 0x10, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xDA, 0x00, 0x08,
        0x01, 0x01, 0x00, 0x00, 0x3F, 0x00, 0x7F, 0xFF, 0xD9,
    ];

    #[test]
    fn jpeg_thumbnail_has_pixels() {
        let path = std::env::temp_dir().join(format!("hsk_wic_{}.jpg", std::process::id()));
        std::fs::write(&path, TINY_JPEG).unwrap();
        let decoded = thumbnail_rgba(&path, 16);
        let _ = std::fs::remove_file(&path);
        let (width, height, pixels) = decoded.expect("WIC should decode a JPEG");
        assert_eq!((width, height), (1, 1));
        assert_eq!(pixels.len(), 4);
        let _: PathBuf = path;
    }
}
