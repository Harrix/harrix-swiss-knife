//! Themed owner-draw for tray popup rows: UxTheme chrome + Roboto + AlphaBlend icons.

use windows::Win32::Foundation::{COLORREF, HWND, RECT, SIZE};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, AlphaBlend, BITMAP, BLENDFUNCTION, COLOR_HIGHLIGHT,
    COLOR_HIGHLIGHTTEXT, COLOR_MENU, COLOR_MENUTEXT, CreateCompatibleDC, DFC_MENU, DFCS_MENUARROW,
    DT_LEFT, DT_SINGLELINE, DT_VCENTER, DeleteDC, DrawFrameControl, DrawTextW, FillRect, GetObjectW,
    GetSysColor, GetSysColorBrush, GetTextExtentPoint32W, HBITMAP, HDC, HGDIOBJ, SelectObject,
    SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::UI::Controls::{
    CloseThemeData, DRAWITEMSTRUCT, DrawThemeBackground, HTHEME, MEASUREITEMSTRUCT,
    MENU_POPUPITEM, MPI_HOT, MPI_NORMAL, ODS_SELECTED, ODT_MENU, OpenThemeData,
};
use windows::core::w;

use crate::menu_icon;
use crate::ui_font;

/// Owner-draw payload for one tray row.
pub struct OdItem {
    pub title: String,
    pub bitmap: Option<HBITMAP>,
    pub has_submenu: bool,
}

struct MenuTheme(HTHEME);

impl Drop for MenuTheme {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = CloseThemeData(self.0);
            }
        }
    }
}

fn open_menu_theme(hwnd: Option<HWND>) -> Option<MenuTheme> {
    unsafe {
        let theme = OpenThemeData(hwnd, w!("MENU"));
        if theme.is_invalid() {
            None
        } else {
            Some(MenuTheme(theme))
        }
    }
}

/// Measure one owner-drawn row for `WM_MEASUREITEM`.
pub unsafe fn measure_item(mis: &mut MEASUREITEMSTRUCT) {
    if mis.CtlType != ODT_MENU || mis.itemData == 0 {
        return;
    }
    let od = &*(mis.itemData as *const OdItem);
    let font = ui_font::menu_font();
    let hdc = CreateCompatibleDC(None);
    let old = SelectObject(hdc, HGDIOBJ(font.0));
    let text: Vec<u16> = od.title.encode_utf16().collect();
    let mut size = SIZE::default();
    if !text.is_empty() {
        let _ = GetTextExtentPoint32W(hdc, &text, &mut size);
    }
    let _ = SelectObject(hdc, old);
    let _ = DeleteDC(hdc);

    let icon = menu_icon::menu_icon_px();
    let pad_x = 14;
    let gap = 10;
    let arrow = if od.has_submenu { 18 } else { 8 };
    mis.itemWidth = (pad_x + icon + gap + size.cx.max(8) + arrow + pad_x) as u32;
    // Slightly taller than stock system menu so 10pt Roboto breathes like Python.
    mis.itemHeight = (icon + 14).max(size.cy + 14).max(30) as u32;
}

/// Paint one owner-drawn row for `WM_DRAWITEM`.
pub unsafe fn draw_item(hwnd: HWND, dis: &DRAWITEMSTRUCT) {
    if dis.CtlType != ODT_MENU || dis.itemData == 0 {
        return;
    }
    let od = &*(dis.itemData as *const OdItem);
    let selected = (dis.itemState.0 & ODS_SELECTED.0) != 0;
    let hdc = dis.hDC;
    let rc = dis.rcItem;

    // Base fill (theme item part is often transparent over this).
    let _ = FillRect(hdc, &rc, GetSysColorBrush(COLOR_MENU));

    let theme = open_menu_theme(Some(hwnd));
    let themed = theme.is_some();
    let state = if selected {
        MPI_HOT.0
    } else {
        MPI_NORMAL.0
    };
    // Inset selection so Win11 theme can draw a rounded backplate.
    let sel = RECT {
        left: rc.left + 4,
        top: rc.top + 1,
        right: rc.right - 4,
        bottom: rc.bottom - 1,
    };
    if let Some(ref theme) = theme {
        let _ = DrawThemeBackground(theme.0, hdc, MENU_POPUPITEM.0, state, &sel, None);
    } else if selected {
        let _ = FillRect(hdc, &sel, GetSysColorBrush(COLOR_HIGHLIGHT));
    }

    let icon = menu_icon::menu_icon_px();
    let pad_x = 10;
    if let Some(bmp) = od.bitmap {
        blit_icon_alpha(hdc, bmp, rc.left + pad_x, rc, icon);
    }

    let font = ui_font::menu_font();
    let old_font = SelectObject(hdc, HGDIOBJ(font.0));
    let _ = SetBkMode(hdc, TRANSPARENT);
    // Themed hot item keeps dark text; classic highlight needs white.
    let text_color = if selected && !themed {
        GetSysColor(COLOR_HIGHLIGHTTEXT)
    } else {
        GetSysColor(COLOR_MENUTEXT)
    };
    let _ = SetTextColor(hdc, COLORREF(text_color));

    let mut text: Vec<u16> = od.title.encode_utf16().collect();
    let mut text_rc = RECT {
        left: rc.left + pad_x + icon + 10,
        top: rc.top,
        right: rc.right - if od.has_submenu { 20 } else { 10 },
        bottom: rc.bottom,
    };
    if !text.is_empty() {
        let _ = DrawTextW(
            hdc,
            &mut text,
            &mut text_rc,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
    }

    if od.has_submenu {
        let mut arrow_rc = RECT {
            left: rc.right - 18,
            top: rc.top,
            right: rc.right - 6,
            bottom: rc.bottom,
        };
        let _ = DrawFrameControl(hdc, &mut arrow_rc, DFC_MENU, DFCS_MENUARROW);
    }

    let _ = SelectObject(hdc, old_font);
}

unsafe fn blit_icon_alpha(hdc: HDC, bmp: HBITMAP, x: i32, row: RECT, icon_px: i32) {
    let mut bm = BITMAP::default();
    if GetObjectW(
        HGDIOBJ(bmp.0),
        std::mem::size_of::<BITMAP>() as i32,
        Some(std::ptr::addr_of_mut!(bm).cast()),
    ) == 0
    {
        return;
    }
    let mem = CreateCompatibleDC(Some(hdc));
    let old = SelectObject(mem, HGDIOBJ(bmp.0));
    let w = bm.bmWidth.min(icon_px);
    let h = bm.bmHeight.min(icon_px);
    let y = row.top + (row.bottom - row.top - h).max(0) / 2;
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };
    let _ = AlphaBlend(hdc, x, y, w, h, mem, 0, 0, w, h, blend);
    let _ = SelectObject(mem, old);
    let _ = DeleteDC(mem);
}
