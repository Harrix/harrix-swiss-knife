//! Read an image from the GPUI clipboard and put a file path back as CF_HDROP.

use std::path::Path;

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

#[cfg(windows)]
fn write_hdrop(path: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;

    use windows::Win32::Foundation::{HANDLE, HWND};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};

    #[repr(C)]
    struct DropFiles {
        p_files: u32,
        pt_x: i32,
        pt_y: i32,
        f_nc: i32,
        f_wide: i32,
    }

    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);
    wide.push(0);
    let header = DropFiles {
        p_files: std::mem::size_of::<DropFiles>() as u32,
        pt_x: 0,
        pt_y: 0,
        f_nc: 0,
        f_wide: 1,
    };
    let bytes = std::mem::size_of::<DropFiles>() + wide.len() * 2;
    unsafe {
        let hglobal = GlobalAlloc(GMEM_MOVEABLE, bytes).map_err(|err| err.to_string())?;
        let ptr = GlobalLock(hglobal);
        if ptr.is_null() {
            return Err("GlobalLock failed".into());
        }
        std::ptr::copy_nonoverlapping(
            (&header as *const DropFiles).cast::<u8>(),
            ptr.cast::<u8>(),
            std::mem::size_of::<DropFiles>(),
        );
        std::ptr::copy_nonoverlapping(
            wide.as_ptr().cast::<u8>(),
            ptr.cast::<u8>().add(std::mem::size_of::<DropFiles>()),
            wide.len() * 2,
        );
        let _ = GlobalUnlock(hglobal);
        OpenClipboard(Some(HWND::default())).map_err(|err| err.to_string())?;
        let emptied = EmptyClipboard();
        let set = SetClipboardData(15, Some(HANDLE(hglobal.0)));
        let _ = CloseClipboard();
        emptied.map_err(|err| err.to_string())?;
        set.map_err(|err| err.to_string())?;
    }
    Ok(())
}
