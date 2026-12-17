//! Bundled Roboto for Win32 UI (tray owner-draw menu), matching Python `qt_app_font`.

use std::sync::OnceLock;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Graphics::Gdi::{
    AddFontMemResourceEx, CreateFontIndirectW, DEFAULT_CHARSET, HFONT, LOGFONTW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    NONCLIENTMETRICSW, SPI_GETNONCLIENTMETRICS, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    SystemParametersInfoW,
};
use windows::core::w;

/// Same family name as Python `APP_FONT_FAMILY` / GPUI `UI_FONT_FAMILY`.
pub const UI_FONT_FAMILY: &str = "Roboto";

const ROBOTO_REGULAR: &[u8] =
    include_bytes!("../../../../src/harrix_swiss_knife/assets/fonts/Roboto-Regular.ttf");

/// GDI handles are process-wide; safe to share after one-time init on the tray thread.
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

/// HFONT for popup menus: system menu metrics, Roboto face.
///
/// Native `HMENU` always paints with the system menu font; owner-draw must
/// select this handle explicitly. Shared for the process lifetime.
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
    if lf.lfHeight == 0 {
        lf.lfHeight = -12;
    }
    if lf.lfCharSet.0 == 0 {
        lf.lfCharSet = DEFAULT_CHARSET;
    }
    write_face_name(&mut lf, UI_FONT_FAMILY);

    let font = CreateFontIndirectW(&lf);
    if font.is_invalid() {
        // Fall back to the system menu face if Roboto failed to resolve.
        CreateFontIndirectW(&ncm.lfMenuFont)
    } else {
        font
    }
}

fn write_face_name(lf: &mut LOGFONTW, face: &str) {
    lf.lfFaceName = [0; 32];
    for (dst, src) in lf.lfFaceName.iter_mut().zip(face.encode_utf16().take(31)) {
        *dst = src;
    }
}

/// Wide face name for APIs that take `PCWSTR` (e.g. diagnostics).
#[allow(dead_code)]
pub fn ui_font_family_wide() -> windows::core::PCWSTR {
    w!("Roboto")
}
