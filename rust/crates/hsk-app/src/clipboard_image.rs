//! Read an image from the GPUI clipboard.

use gpui_kit::{App, ClipboardEntry};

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
