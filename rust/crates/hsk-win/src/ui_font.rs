//! Bundled Roboto for Win32 owner-draw tray menus (Python `qt_app_font` parity).

use std::sync::OnceLock;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Graphics::Gdi::{
    AddFontMemResourceEx, CreateFontIndirectW, CreateCompatibleDC, DEFAULT_CHARSET, DeleteDC,
    GetDeviceCaps, HFONT, LOGFONTW, LOGPIXELSY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    NONCLIENTMETRICSW, SPI_GETNONCLIENTMETRICS, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    SystemParametersInfoW,
};

/// Same family as Python `APP_FONT_FAMILY` / GPUI `UI_FONT_FAMILY`.
pub const UI_FONT_FAMILY: &str = "Roboto";

/// Match `config.json` `ui_font_size_pt` (Python tray / Fluent chrome).
pub const MENU_FONT_POINT_SIZE: f32 = 10.0;

const ROBOTO_REGULAR: &[u8] =
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-Regular.ttf");

struct SyncHandle(#[allow(dead_code)] HANDLE);
unsafe impl Send for SyncHandle {}
unsafe impl Sync for SyncHandle {}

struct SyncFont(HFONT);
unsafe impl Send for SyncFont {}
unsafe impl Sync for SyncFont {}

static FONT_MEM: OnceLock<SyncHandle> = OnceLock::new();
static MENU_FONT: OnceLock<SyncFont> = OnceLock::new();

/// Register private Roboto in this process (idempotent).
pub fn ensure_ui_font_loaded() {
    let _ = FONT_MEM.get_or_init(|| {
        let mut nfonts = 0u32;
        let handle = unsafe {
            AddFontMemResourceEx(
                ROBOTO_REGULAR.as_ptr().cast(),
                ROBOTO_REGULAR.len() as u32,
                None,
                &mut nfonts,
            )
        };
        SyncHandle(handle)
    });
}

/// Shared menu HFONT: Roboto at [`MENU_FONT_POINT_SIZE`].
pub fn menu_font() -> HFONT {
    MENU_FONT
        .get_or_init(|| {
            ensure_ui_font_loaded();
            SyncFont(unsafe { create_menu_font() })
        })
        .0
}

unsafe fn create_menu_font() -> HFONT {
    let mut ncm = NONCLIENTMETRICSW::default();
    ncm.cbSize = std::mem::size_of::<NONCLIENTMETRICSW>() as u32;
    let _ = SystemParametersInfoW(
        SPI_GETNONCLIENTMETRICS,
        ncm.cbSize,
        Some(std::ptr::addr_of_mut!(ncm).cast()),
        SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
    );

    let mut lf = ncm.lfMenuFont;
    if lf.lfCharSet.0 == 0 {
        lf.lfCharSet = DEFAULT_CHARSET;
    }
    lf.lfHeight = point_size_to_lf_height(MENU_FONT_POINT_SIZE);
    write_face_name(&mut lf, UI_FONT_FAMILY);

    let font = CreateFontIndirectW(&lf);
    if font.is_invalid() {
        CreateFontIndirectW(&ncm.lfMenuFont)
    } else {
        font
    }
}

unsafe fn point_size_to_lf_height(points: f32) -> i32 {
    let hdc = CreateCompatibleDC(None);
    let dpi = GetDeviceCaps(Some(hdc), LOGPIXELSY).max(96);
    let _ = DeleteDC(hdc);
    -((points * dpi as f32 / 72.0).round() as i32).max(1)
}

fn write_face_name(lf: &mut LOGFONTW, face: &str) {
    lf.lfFaceName = [0; 32];
    for (dst, src) in lf.lfFaceName.iter_mut().zip(face.encode_utf16().take(31)) {
        *dst = src;
    }
}
