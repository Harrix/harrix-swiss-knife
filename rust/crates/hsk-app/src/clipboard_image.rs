//! Read an image from the clipboard, put an image, a file or an HTML table on it.

use std::path::Path;

use gpui_kit::{App, ClipboardEntry};

use crate::screenshot::raster::{encode_png, ShotImage};

/// Clipboard image bytes and MIME type, if the clipboard holds an image.
pub fn read_image(cx: &App) -> Option<(Vec<u8>, String)> {
    let item = cx.read_from_clipboard()?;
    for entry in item.entries() {
        if let ClipboardEntry::Image(image) = entry {
            let mime = match image.format {
                gpui_kit::ImageFormat::Png => "image/png",
                gpui_kit::ImageFormat::Jpeg => "image/jpeg",
                gpui_kit::ImageFormat::Webp => "image/webp",
                gpui_kit::ImageFormat::Gif => "image/gif",
                gpui_kit::ImageFormat::Svg => "image/svg+xml",
                gpui_kit::ImageFormat::Bmp => "image/bmp",
                gpui_kit::ImageFormat::Tiff => "image/tiff",
                gpui_kit::ImageFormat::Ico => "image/x-icon",
                _ => "image/png",
            };
            return Some((image.bytes.clone(), mime.into()));
        }
    }
    None
}

/// Put a picture on the clipboard as PNG and as a bitmap.
///
/// gpui writes only PNG, and a program that reads bitmaps finds nothing to paste.
pub fn write_image(cx: &App, image: &ShotImage) -> bool {
    let Some(png) = encode_png(image) else {
        return false;
    };
    #[cfg(windows)]
    {
        let format = unsafe {
            windows::Win32::System::DataExchange::RegisterClipboardFormatW(windows::core::w!("PNG"))
        };
        if write_formats(&[(format, &png), (CF_DIB, &dib(image))]).is_ok() {
            return true;
        }
    }
    let image = gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Png, png);
    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_image(&image));
    true
}

/// `CF_DIB` data: header and 24-bit rows from bottom to top, transparent parts on white.
fn dib(image: &ShotImage) -> Vec<u8> {
    let (width, height) = (image.width as usize, image.height as usize);
    let stride = (width * 3).next_multiple_of(4);
    let mut out = Vec::with_capacity(40 + stride * height);
    for value in [40, image.width, image.height, 1 | 24 << 16, 0] {
        out.extend(value.to_le_bytes());
    }
    out.extend(((stride * height) as u32).to_le_bytes());
    out.extend([0; 16]);
    for row in image.rgba.chunks_exact((width * 4).max(1)).rev() {
        for pixel in row.chunks_exact(4) {
            let alpha = u32::from(pixel[3]);
            let on_white =
                |value: u8| ((u32::from(value) * alpha + 255 * (255 - alpha)) / 255) as u8;
            out.extend([on_white(pixel[2]), on_white(pixel[1]), on_white(pixel[0])]);
        }
        out.resize(out.len() + stride - width * 3, 0);
    }
    out
}

/// Put a local file on the clipboard as a file drop list (Explorer paste).
pub fn write_file(cx: &App, path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        if write_hdrop(path).is_ok() {
            return Ok(());
        }
    }
    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
        path.to_string_lossy().into_owned(),
    ));
    Ok(())
}

/// Put an HTML fragment on the clipboard with plain text for programs without HTML.
pub fn write_html(cx: &App, fragment: &str, text: &str) {
    #[cfg(windows)]
    {
        let wide: Vec<u8> = text
            .replace('\n', "\r\n")
            .encode_utf16()
            .chain([0])
            .flat_map(u16::to_le_bytes)
            .collect();
        let mut html = cf_html(fragment);
        html.push(0);
        let format = unsafe {
            windows::Win32::System::DataExchange::RegisterClipboardFormatW(windows::core::w!(
                "HTML Format"
            ))
        };
        if write_formats(&[(CF_UNICODETEXT, &wide), (format, &html)]).is_ok() {
            return;
        }
    }
    let _ = fragment;
    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(text.to_string()));
}

/// `HTML Format` clipboard data: byte offsets of the page and of the fragment, then the page.
fn cf_html(fragment: &str) -> Vec<u8> {
    let head = "<html>\r\n<body>\r\n<!--StartFragment-->";
    let tail = "<!--EndFragment-->\r\n</body>\r\n</html>";
    let header = |page: usize, end: usize, from: usize, to: usize| {
        format!("Version:0.9\r\nStartHTML:{page:010}\r\nEndHTML:{end:010}\r\nStartFragment:{from:010}\r\nEndFragment:{to:010}\r\n")
    };
    let page = header(0, 0, 0, 0).len();
    let from = page + head.len();
    let to = from + fragment.len();
    let header = header(page, to + tail.len(), from, to);
    [&header, head, fragment, tail].concat().into_bytes()
}

#[cfg(windows)]
const CF_DIB: u32 = 8;
#[cfg(windows)]
const CF_UNICODETEXT: u32 = 13;
#[cfg(windows)]
const CF_HDROP: u32 = 15;

#[cfg(windows)]
fn write_hdrop(path: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;

    // DROPFILES: offset of the list, point x and y, client flag, wide flag.
    let mut bytes: Vec<u8> = [20u32, 0, 0, 0, 1]
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect();
    let list = path.as_os_str().encode_wide().chain([0, 0]);
    bytes.extend(list.flat_map(u16::to_le_bytes));
    write_formats(&[(CF_HDROP, &bytes)])
}

/// Replace the clipboard with the same content in several formats.
#[cfg(windows)]
fn write_formats(formats: &[(u32, &[u8])]) -> Result<(), String> {
    use windows::Win32::Foundation::{HANDLE, HWND};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};

    unsafe {
        OpenClipboard(Some(HWND::default())).map_err(|err| err.to_string())?;
        let mut result = EmptyClipboard().map_err(|err| err.to_string());
        for (format, bytes) in formats {
            result = result.and_then(|()| {
                let memory =
                    GlobalAlloc(GMEM_MOVEABLE, bytes.len()).map_err(|err| err.to_string())?;
                let target = GlobalLock(memory);
                if target.is_null() {
                    return Err("GlobalLock failed".into());
                }
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), target.cast::<u8>(), bytes.len());
                let _ = GlobalUnlock(memory);
                SetClipboardData(*format, Some(HANDLE(memory.0)))
                    .map(|_| ())
                    .map_err(|err| err.to_string())
            });
        }
        let _ = CloseClipboard();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::{cf_html, dib};
    use crate::screenshot::raster::ShotImage;

    #[test]
    fn bitmap_rows_are_bgr_from_the_bottom() {
        let image = ShotImage {
            width: 1,
            height: 2,
            rgba: vec![1, 2, 3, 255, 9, 9, 9, 0],
        };
        let data = dib(&image);
        assert_eq!(data.len(), 40 + 8);
        assert_eq!(data[14..16], [24, 0]);
        assert_eq!(data[40..], [255, 255, 255, 0, 3, 2, 1, 0]);
    }

    #[test]
    fn html_offsets_point_at_the_fragment() {
        let data = String::from_utf8(cf_html("<b>я</b>")).unwrap();
        let offset = |name: &str| -> usize {
            let start = data.find(name).unwrap() + name.len() + 1;
            data[start..start + 10].parse().unwrap()
        };
        assert_eq!(
            &data[offset("StartFragment")..offset("EndFragment")],
            "<b>я</b>"
        );
        assert!(data[offset("StartHTML")..].starts_with("<html>"));
        assert_eq!(offset("EndHTML"), data.len());
    }
}
