---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: ru
---

# Промпт: убрать мигание меню трея при открытии подменю

Ты правишь код в репозитории `harrix-swiss-knife`, ветка `experiment/rust-gpui-tray`. Нужно исправить кастомное меню трея на Rust/GPUI. Меню должно остаться визуально и по поведению близким к Python Qt Fluent-меню того же приложения.

Отвечай и коммить по правилам репозитория, если они тебе доступны. Код ниже — текущее состояние на коммите `8d112ff64` (`🐞 Fix tray menu shrink region, pixel snap and identity labels`).

У тебя может не быть доступа к репозиторию, Git, Cargo и Windows GUI. В этом случае разбери код, найди причину и предложи конкретный патч. Если репозиторий доступен, внеси правку, собери и проверь.

## Жалоба пользователя

Работает и выглядит теперь почти хорошо. Но когда навожу на подменю, то всё меню мигает, дёргается, но потом всё показывается правильно.

Нужно, чтобы при наведении на пункт с подменю основное меню оставалось на месте и не мигало. Подменю должно появляться рядом с нужной строкой уже в правильной позиции. После открытия подменю итоговое расположение сейчас верное: основное меню, подменю и пункты стоят там, где надо. Ломается именно промежуточный кадр или несколько кадров в момент открытия.

Та же смена геометрии происходит при закрытии подменю, при появлении CLI-подсказки и при открытии identity-меню по средней кнопке. Исправление должно убрать мигание и рывок на всех этих переходах, если они вызваны той же причиной.

## Что уже должно сохраниться

Не откатывай меню к нативному Win32 popup и не возвращай полноэкранное прозрачное окно на всю рабочую область: из‑за него темнела панель задач.

Сохрани уже сделанное сходство с Python-меню:

- шрифт Roboto, размер около 13 px;
- фон меню `#f9f9f9`, рамка `#e5e5e5`, скругление 8 px;
- иконки 20 px, цветные SVG и цветные эмодзи;
- подпись `Python` и остальные пункты выровнены по одной колонке;
- разделитель после группы `VS Code` и перед `Exit`;
- компактные строки;
- подменю открывается после короткой задержки наведения, слегка перекрывает основное меню и не пропадает, пока курсор переходит на него;
- средняя кнопка на пункте действия открывает меню копирования: Copy menu title, Copy action name, Copy action class, Copy action path;
- наведение на пункт с CLI показывает подсказку с CLI-командой;
- Escape и потеря фокуса закрывают меню;
- клик по пункту запускает действие, `Exit` завершает приложение.

Сохрани уже исправленное поведение открытия:

- окно создаётся скрытым и показывается уже на нужном месте и в размере основной панели;
- вокруг меню нет серого прямоугольника;
- пункты не появляются отдельно от панели;
- основное меню остаётся на экране, когда подменю открывается слева;
- при сжатии окна регион сначала подрезается под новые панели, затем окно уменьшается.

## Где лежит код

| Файл | Роль |
| --- | --- |
| `rust/crates/hsk-app/src/tray_menu.rs` | Всё окно меню, раскладка, отрисовка, hover, подменю, tooltip, middle-click |
| `rust/crates/hsk-app/src/tray_menu_geom.rs` | Логическая и физическая геометрия popup, тесты |
| `rust/crates/hsk-win/src/window_vis.rs` | Поиск HWND, показ, позиция, регион окна |
| `rust/crates/hsk-win/src/tray.rs` | Структура `MenuItem` |
| `rust/crates/hsk-app/src/main.rs` | `TrayEvent::ShowMenu { x, y }` вызывает `tray_menu::show(cx, x, y)` |
| `rust/crates/hsk-win/src/screen_capture.rs` | `work_area_at` возвращает физическую рабочую область монитора |

Координаты `x, y` из трея — физические пиксели экрана. `work_area_at` тоже возвращает физические пиксели. GPUI внутри окна работает в логических пикселях. Масштаб берётся из DPI монитора: `physical / scale`.

Стек: `gpui-kit` 1.0.0, внутри `gpui` 0.3.0 и `gpui_platform_windows` 0.3.0. Окно меню — `WindowKind::PopUp` с прозрачным фоном. На Windows GPUI создаёт его как `WS_EX_TOOLWINDOW | WS_EX_TOPMOST` и стиль `0`.

## Как сейчас открывается подменю

1. Пользователь наводит курсор на группу вроде `Android`. Через `SUBMENU_DELAY_MS = 350` вызывается `schedule_submenu_open`.
2. `open_submenu` ставится в этот индекс, затем `sync_layout` пересчитывает раскладку.
3. Основная панель всегда лежит в логических координатах `(0, 0)`. Если справа не хватает места, подменю ставится слева, и общий `layout.bounds` уходит в отрицательный `x`.
4. `MenuPlacement::window_bounds` переводит эти bounds в физический прямоугольник HWND. Для левого подменю окно одновременно расширяется и сдвигается влево, чтобы основная панель осталась на том же месте экрана.
5. Панели рисуются в локальных координатах `layout.local(...)`. Когда окно уезжает влево, локальный `x` основной панели становится положительным: содержимое должно сдвинуться вправо внутри окна ровно на ту же величину, на которую HWND уехал влево.
6. `position_gpui_popup` сразу вызывает Win32 `SetWindowPos`. После этого `set_gpui_popup_regions` вызывает `SetWindowRgn` со скруглёнными прямоугольниками панелей. `SetWindowRgn(..., true)` перерисовывает окно.
7. GPUI не обновляет `Window.viewport_size` в тот же момент, когда HWND меняет размер через `SetWindowPos` изнутри обновления view. Поэтому после resize стоит `defer_viewport_refresh`: на следующем проходе `window.bounds_changed`. При первом показе `bounds_changed` вызывается отдельно до `ShowWindow`.
8. Пока геометрия меняется, `suppress_hover_leave` на 400 мс игнорирует ложный уход курсора. Подменю остаётся открытым, если курсор всё ещё над строкой группы или над самой панелью подменю.

Имей в виду этот порядок, когда будешь искать мигание. `SetWindowPos`, `SetWindowRgn`, смена локальных координат панелей и отложенный `bounds_changed` сейчас происходят не одним кадром. Пользователь видит короткий рывок или вспышку, после чего меню уже стоит правильно.

Ранее уже ловились такие промежуточные состояния:

- HWND вырос под левое подменю, а GPUI ещё рисовал viewport размера основной панели: основное меню пропадало, была видна только левая часть подменю;
- окно уезжало влево раньше, чем содержимое сдвигалось вправо: основное меню на кадр оказывалось не на своём месте, и hover успевал закрыть подменю;
- сразу после средней кнопки identity-панель на кадр была обрезана слева, а на следующем кадре уже стояла целиком.

Сейчас итог после этих кадров правильный. Нужно убрать сам промежуточный кадр.

## Что сделать

Исправь мигание и рывок всего меню в момент открытия подменю.

После правки:

- наведение на группу открывает подменю без мигания основного меню;
- основное меню не прыгает по экрану ни на кадр;
- подменю сразу появляется целиком рядом со своей строкой;
- закрытие подменю, CLI-подсказка и identity-меню не дают такого же рывка;
- сохранены сходство с Python-меню, скрытое открытие, точные границы окна и уже сделанные взаимодействия из раздела выше.

Проверь открытие у правого края экрана, где подменю выходит влево, переход курсора с группы на подменю, закрытие подменю наведением на другой пункт и повторное открытие меню.

## Код

### `rust/crates/hsk-win/src/tray.rs` — `MenuItem`

```rust
/// Nested tray menu entry (mirrors Python tray groups / actions).
#[derive(Clone, Debug, Default)]
pub struct MenuItem {
    pub id: String,
    pub title: String,
    /// Absolute path to a colored SVG (preferred), from the Python catalog.
    pub icon_path: String,
    /// Emoji / glyph fallback when `icon_path` is missing.
    pub icon_emoji: String,
    pub children: Vec<MenuItem>,
    /// Python `bold_title`: star prefix and bold Roboto.
    pub bold: bool,
    /// Python `cli_available`: superscript CLI suffix.
    pub cli: bool,
    /// Group separator inside a submenu.
    pub separator: bool,
}
```

### `rust/crates/hsk-win/src/window_vis.rs`

```rust
//! Show / hide individual GPUI (`Zed::Window`) HWNDs without destroying them.
//!
//! Each app window must be toggled by title — never all at once — so Commands
//! and Vector Icons stay independent.

use windows::core::BOOL;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, POINT};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWMWCP_DONOTROUND,
};
use windows::Win32::Graphics::Gdi::{
    CombineRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject, MonitorFromPoint, SetWindowRgn,
    HMONITOR, MONITOR_DEFAULTTONEAREST, RGN_OR,
};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetCursorPos, GetWindowLongW, GetWindowTextW,
    GetWindowThreadProcessId, IsWindowVisible, SetForegroundWindow, SetWindowLongW, SetWindowPos,
    ShowWindow, GWL_EXSTYLE, GWL_STYLE, HWND_TOPMOST, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE, SW_SHOW, WS_BORDER, WS_CAPTION, WS_DLGFRAME,
    WS_EX_CLIENTEDGE, WS_EX_DLGMODALFRAME, WS_EX_WINDOWEDGE, WS_POPUP, WS_THICKFRAME,
};

struct FindByTitle {
    needle: Vec<u16>,
    found: Option<isize>,
}

unsafe extern "system" fn collect_gpui(h: HWND, l: LPARAM) -> BOOL {
    let out = unsafe { &mut *(l.0 as *mut Vec<isize>) };
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(h, Some(&mut pid));
    }
    let mut name = [0u16; 32];
    let n = unsafe { GetClassNameW(h, &mut name) };
    if pid == unsafe { GetCurrentProcessId() }
        && String::from_utf16_lossy(&name[..n.max(0) as usize]) == "Zed::Window"
    {
        out.push(h.0 as isize);
    }
    BOOL(1)
}

unsafe extern "system" fn find_titled_gpui(h: HWND, l: LPARAM) -> BOOL {
    let state = unsafe { &mut *(l.0 as *mut FindByTitle) };
    if state.found.is_some() {
        return BOOL(0);
    }
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(h, Some(&mut pid));
    }
    if pid != unsafe { GetCurrentProcessId() } {
        return BOOL(1);
    }
    let mut class = [0u16; 32];
    let class_n = unsafe { GetClassNameW(h, &mut class) };
    if String::from_utf16_lossy(&class[..class_n.max(0) as usize]) != "Zed::Window" {
        return BOOL(1);
    }
    let mut text = [0u16; 512];
    let text_n = unsafe { GetWindowTextW(h, &mut text) };
    if text_n <= 0 {
        return BOOL(1);
    }
    let title = &text[..text_n as usize];
    if title == state.needle.as_slice() {
        state.found = Some(h.0 as isize);
        return BOOL(0);
    }
    BOOL(1)
}

fn each_gpui_hwnd(mut f: impl FnMut(HWND)) -> usize {
    let mut windows: Vec<isize> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect_gpui), LPARAM(&mut windows as *mut _ as isize));
    }
    for h in windows.iter().copied() {
        f(HWND(h as *mut _));
    }
    windows.len()
}

/// HWND of this process's GPUI (`Zed::Window`) window whose title equals `title`.
pub fn gpui_hwnd_for_title(title: &str) -> Option<HWND> {
    let mut state = FindByTitle {
        needle: title.encode_utf16().collect(),
        found: None,
    };
    unsafe {
        let _ = EnumWindows(
            Some(find_titled_gpui),
            LPARAM(&mut state as *mut _ as isize),
        );
    }
    state.found.map(|h| HWND(h as *mut _))
}

/// Whether the GPUI window with `title` is currently visible.
pub fn gpui_window_visible(title: &str) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe { IsWindowVisible(hwnd) }.as_bool()
}

/// Hide the GPUI window whose title equals `title` (keeps HWND alive).
pub fn hide_gpui_window(title: &str) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
    true
}

/// Show the GPUI window whose title equals `title`.
pub fn show_gpui_window(title: &str) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
    }
    true
}

/// Hide every GPUI window in this process (keeps HWNDs alive).
///
/// Prefer [`hide_gpui_window`] so app windows stay independent.
pub fn hide_gpui_windows() -> usize {
    each_gpui_hwnd(|h| unsafe {
        let _ = ShowWindow(h, SW_HIDE);
    })
}

/// Show every GPUI window in this process.
///
/// Prefer [`show_gpui_window`] so app windows stay independent.
pub fn show_gpui_windows() -> usize {
    each_gpui_hwnd(|h| unsafe {
        let _ = ShowWindow(h, SW_SHOW);
    })
}

/// Hide GPUI windows that are currently visible and return their handles.
pub fn hide_visible_gpui_windows() -> Vec<isize> {
    let mut visible = Vec::new();
    each_gpui_hwnd(|hwnd| {
        let shown = unsafe { IsWindowVisible(hwnd) }.as_bool();
        if shown {
            visible.push(hwnd.0 as isize);
            unsafe {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
    });
    visible
}

/// Show GPUI windows previously hidden by [`hide_visible_gpui_windows`].
pub fn restore_gpui_windows(hwnds: &[isize]) {
    for raw in hwnds {
        let hwnd = HWND(*raw as *mut _);
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }
    }
}

/// Bring a titled GPUI window to the foreground so it can receive Escape.
pub fn activate_gpui_window(title: &str) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        let _ = SetForegroundWindow(hwnd);
    }
    true
}

/// Print an image file with the Windows shell print verb.
pub fn print_file(path: &std::path::Path) -> bool {
    let verb: Vec<u16> = "print\0".encode_utf16().collect();
    let file: Vec<u16> = path
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let result = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(file.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOW,
        )
    };
    result.0 as isize > 32
}

/// Limit a GPUI window to the given client rectangles (physical pixels).
///
/// Empty `rects` clears the region so the whole window is visible again.
/// Rectangles are `(left, top, right, bottom)` in window coordinates.
pub fn set_gpui_window_hit_rects(title: &str, rects: &[(i32, i32, i32, i32)]) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        if rects.is_empty() {
            return SetWindowRgn(hwnd, None, true) != 0;
        }
        let (left, top, right, bottom) = rects[0];
        let region = CreateRectRgn(left, top, right.max(left + 1), bottom.max(top + 1));
        if region.is_invalid() {
            return false;
        }
        for &(left, top, right, bottom) in &rects[1..] {
            let extra = CreateRectRgn(left, top, right.max(left + 1), bottom.max(top + 1));
            if extra.is_invalid() {
                let _ = DeleteObject(region.into());
                return false;
            }
            let _ = CombineRgn(Some(region), Some(region), Some(extra), RGN_OR);
            let _ = DeleteObject(extra.into());
        }
        // `SetWindowRgn` takes ownership of `region` on success.
        if SetWindowRgn(hwnd, Some(region), true) == 0 {
            let _ = DeleteObject(region.into());
            return false;
        }
        true
    }
}

/// Move and size a GPUI window in physical screen pixels.
pub fn place_gpui_window(title: &str, x: i32, y: i32, width: i32, height: i32) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            x,
            y,
            width.max(1),
            height.max(1),
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        )
        .is_ok()
    }
}

/// Effective DPI scale of the monitor nearest `(x, y)`.
pub fn scale_factor_at(x: i32, y: i32) -> f32 {
    let monitor = unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) };
    monitor_scale(monitor).unwrap_or(1.)
}

/// GPUI [`DisplayId`] value for the monitor nearest `(x, y)`.
pub fn monitor_id_at(x: i32, y: i32) -> u64 {
    let monitor = unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) };
    monitor.0 as u64
}

/// DPI scale of a titled GPUI popup after it has been moved onto a monitor.
pub fn gpui_popup_scale(title: &str) -> Option<f32> {
    let hwnd = gpui_hwnd_for_title(title)?;
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    if dpi == 0 {
        None
    } else {
        Some((dpi as f32 / 96.).max(0.5))
    }
}

fn monitor_scale(monitor: HMONITOR) -> Option<f32> {
    let mut dpi_x = 0u32;
    let mut dpi_y = 0u32;
    unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) }.ok()?;
    if dpi_x == 0 {
        None
    } else {
        Some((dpi_x as f32 / 96.).max(0.5))
    }
}

/// Current cursor position in physical screen pixels.
pub fn cursor_pos() -> Option<(i32, i32)> {
    let mut point = POINT::default();
    unsafe { GetCursorPos(&mut point) }.ok()?;
    Some((point.x, point.y))
}

/// Position a GPUI popup without changing its visibility.
pub fn position_gpui_popup(title: &str, x: i32, y: i32, width: i32, height: i32) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            x,
            y,
            width.max(1),
            height.max(1),
            SWP_NOACTIVATE,
        )
        .is_ok()
    }
}

/// Remove native decorations from a dedicated GPUI tray popup.
///
/// Call before the window becomes visible.
pub fn prepare_gpui_popup(title: &str) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let remove_style = WS_CAPTION.0 | WS_THICKFRAME.0 | WS_BORDER.0 | WS_DLGFRAME.0;
        let new_style = (style & !remove_style) | WS_POPUP.0;
        if new_style != style {
            SetWindowLongW(hwnd, GWL_STYLE, new_style as i32);
        }

        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let remove_ex_style = WS_EX_CLIENTEDGE.0 | WS_EX_WINDOWEDGE.0 | WS_EX_DLGMODALFRAME.0;
        let new_ex_style = ex_style & !remove_ex_style;
        if new_ex_style != ex_style {
            SetWindowLongW(hwnd, GWL_EXSTYLE, new_ex_style as i32);
        }

        let border = DWMWA_COLOR_NONE;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            (&border as *const u32).cast(),
            std::mem::size_of_val(&border) as u32,
        );
        let corner = DWMWCP_DONOTROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&corner as *const windows::Win32::Graphics::Dwm::DWM_WINDOW_CORNER_PREFERENCE).cast(),
            std::mem::size_of_val(&corner) as u32,
        );

        SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        )
        .is_ok()
    }
}

/// Restrict a popup to its actually visible rounded panels.
///
/// Each tuple contains physical window coordinates:
/// `(left, top, right, bottom, radius)`.
pub fn set_gpui_popup_regions(title: &str, rects: &[(i32, i32, i32, i32, i32)]) -> bool {
    let Some(hwnd) = gpui_hwnd_for_title(title) else {
        return false;
    };
    unsafe {
        let Some(&(left, top, right, bottom, radius)) = rects.first() else {
            return SetWindowRgn(hwnd, None, true) != 0;
        };
        let diameter = (radius * 2).max(1);
        let region = CreateRoundRectRgn(
            left,
            top,
            right.max(left + 1),
            bottom.max(top + 1),
            diameter,
            diameter,
        );
        if region.is_invalid() {
            return false;
        }
        for &(left, top, right, bottom, radius) in &rects[1..] {
            let diameter = (radius * 2).max(1);
            let extra = CreateRoundRectRgn(
                left,
                top,
                right.max(left + 1),
                bottom.max(top + 1),
                diameter,
                diameter,
            );
            if extra.is_invalid() {
                let _ = DeleteObject(region.into());
                return false;
            }
            let result = CombineRgn(Some(region), Some(region), Some(extra), RGN_OR);
            let _ = DeleteObject(extra.into());
            if result.0 == 0 {
                let _ = DeleteObject(region.into());
                return false;
            }
        }
        if SetWindowRgn(hwnd, Some(region), true) == 0 {
            let _ = DeleteObject(region.into());
            return false;
        }
        true
    }
}
```

### `rust/crates/hsk-app/src/tray_menu_geom.rs`

```rust
//! Logical and physical geometry for the tray menu popup.

/// A rectangle in logical menu coordinates.
///
/// The main panel always starts at `(0, 0)`, independently of the current
/// native window position.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct MenuRect {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) width: f32,
    pub(crate) height: f32,
}

impl MenuRect {
    pub(crate) fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub(crate) fn right(self) -> f32 {
        self.x + self.width
    }

    pub(crate) fn bottom(self) -> f32 {
        self.y + self.height
    }

    pub(crate) fn union(self, other: Self) -> Self {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        Self {
            x,
            y,
            width: self.right().max(other.right()) - x,
            height: self.bottom().max(other.bottom()) - y,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MenuLayout {
    pub(crate) main: MenuRect,
    pub(crate) submenu: Option<MenuRect>,
    pub(crate) identity: Option<MenuRect>,
    pub(crate) tooltip: Option<MenuRect>,
    pub(crate) bounds: MenuRect,
}

impl MenuLayout {
    pub(crate) fn new(main: MenuRect) -> Self {
        Self {
            main,
            bounds: main,
            ..Self::default()
        }
    }

    pub(crate) fn include_submenu(&mut self, rect: MenuRect) {
        self.submenu = Some(rect);
        self.bounds = self.bounds.union(rect);
    }

    pub(crate) fn include_identity(&mut self, rect: MenuRect) {
        self.identity = Some(rect);
        self.bounds = self.bounds.union(rect);
    }

    pub(crate) fn include_tooltip(&mut self, rect: MenuRect) {
        self.tooltip = Some(rect);
        self.bounds = self.bounds.union(rect);
    }

    pub(crate) fn local(self, rect: MenuRect) -> MenuRect {
        MenuRect {
            x: rect.x - self.bounds.x,
            y: rect.y - self.bounds.y,
            ..rect
        }
    }
}

/// Physical screen coordinates captured when the menu opens.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MenuPlacement {
    pub(crate) cursor_x: i32,
    pub(crate) cursor_y: i32,
    pub(crate) main_x: i32,
    pub(crate) main_y: i32,
    pub(crate) area_x: i32,
    pub(crate) area_y: i32,
    pub(crate) area_w: i32,
    pub(crate) area_h: i32,
    pub(crate) scale: f32,
}

impl MenuPlacement {
    pub(crate) fn new(
        cursor_x: i32,
        cursor_y: i32,
        main_w: f32,
        main_h: f32,
        scale: f32,
        area: (i32, i32, i32, i32),
    ) -> Self {
        let scale = scale.max(0.5);
        let (area_x, area_y, area_w, area_h) = area;
        let width = ((main_w * scale).ceil() as i32).clamp(1, area_w.max(1));
        let height = ((main_h * scale).ceil() as i32).clamp(1, area_h.max(1));
        let max_x = (area_x + area_w - width).max(area_x);
        let max_y = (area_y + area_h - height).max(area_y);
        let preferred_x = if cursor_x + width <= area_x + area_w {
            cursor_x
        } else {
            cursor_x - width
        };
        let preferred_y = if cursor_y - height >= area_y {
            cursor_y - height
        } else {
            cursor_y
        };
        Self {
            cursor_x,
            cursor_y,
            main_x: preferred_x.clamp(area_x, max_x),
            main_y: preferred_y.clamp(area_y, max_y),
            area_x,
            area_y,
            area_w,
            area_h,
            scale,
        }
    }

    pub(crate) fn with_scale(self, scale: f32, main_w: f32, main_h: f32) -> Self {
        Self::new(
            self.cursor_x,
            self.cursor_y,
            main_w,
            main_h,
            scale,
            (self.area_x, self.area_y, self.area_w, self.area_h),
        )
    }

    pub(crate) fn logical_area(self) -> MenuRect {
        MenuRect::new(
            (self.area_x - self.main_x) as f32 / self.scale,
            (self.area_y - self.main_y) as f32 / self.scale,
            self.area_w as f32 / self.scale,
            self.area_h as f32 / self.scale,
        )
    }

    pub(crate) fn window_bounds(self, bounds: MenuRect) -> (i32, i32, i32, i32) {
        let left = self.main_x + (bounds.x * self.scale).floor() as i32;
        let top = self.main_y + (bounds.y * self.scale).floor() as i32;
        let right = self.main_x + (bounds.right() * self.scale).ceil() as i32;
        let bottom = self.main_y + (bounds.bottom() * self.scale).ceil() as i32;
        (left, top, (right - left).max(1), (bottom - top).max(1))
    }
}

/// Snap a logical coordinate to the nearest physical pixel.
pub(crate) fn snap_logical(value: f32, scale: f32) -> f32 {
    let scale = scale.max(0.5);
    (value * scale).round() / scale
}

pub(crate) fn panel_rect(rect: MenuRect, bounds: MenuRect, scale: f32) -> (i32, i32, i32, i32) {
    let origin_x = (bounds.x * scale).floor() as i32;
    let origin_y = (bounds.y * scale).floor() as i32;
    let left = (rect.x * scale).floor() as i32 - origin_x;
    let top = (rect.y * scale).floor() as i32 - origin_y;
    let right = (rect.right() * scale).ceil() as i32 - origin_x;
    let bottom = (rect.bottom() * scale).ceil() as i32 - origin_y;
    (left, top, right.max(left + 1), bottom.max(top + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_window_contains_only_main_panel() {
        let main = MenuRect::new(0., 0., 220., 480.);
        let layout = MenuLayout::new(main);
        assert_eq!(layout.bounds, main);
        assert!(layout.submenu.is_none());
        assert!(layout.identity.is_none());
        assert!(layout.tooltip.is_none());
    }

    #[test]
    fn right_submenu_does_not_move_main_panel() {
        let main = MenuRect::new(0., 0., 220., 480.);
        let mut layout = MenuLayout::new(main);
        layout.include_submenu(MenuRect::new(214., 120., 240., 180.));
        let local = layout.local(main);
        assert_eq!(local.x, 0.);
        assert_eq!(local.y, 0.);
        assert_eq!(layout.bounds.width, 454.);
        assert_eq!(layout.bounds.height, 480.);
    }

    #[test]
    fn left_submenu_preserves_main_screen_position() {
        let placement = MenuPlacement::new(1900, 1040, 220., 480., 1., (0, 0, 1920, 1040));
        let main = MenuRect::new(0., 0., 220., 480.);
        let mut layout = MenuLayout::new(main);
        layout.include_submenu(MenuRect::new(-234., 100., 240., 180.));
        let local = layout.local(main);
        let (window_x, window_y, _, _) = placement.window_bounds(layout.bounds);
        assert_eq!(
            window_x + (local.x * placement.scale).round() as i32,
            placement.main_x
        );
        assert_eq!(
            window_y + (local.y * placement.scale).round() as i32,
            placement.main_y
        );
    }

    #[test]
    fn left_submenu_preserves_main_screen_position_at_150_percent() {
        let placement = MenuPlacement::new(1900, 1040, 220., 480., 1.5, (0, 0, 1920, 1040));
        let main = MenuRect::new(0., 0., 220., 480.);
        let mut layout = MenuLayout::new(main);
        layout.include_submenu(MenuRect::new(-234., 100., 240., 180.));
        let local = layout.local(main);
        let (window_x, window_y, _, _) = placement.window_bounds(layout.bounds);
        assert_eq!(
            window_x + (local.x * placement.scale).round() as i32,
            placement.main_x
        );
        assert_eq!(
            window_y + (local.y * placement.scale).round() as i32,
            placement.main_y
        );
    }

    #[test]
    fn snap_logical_aligns_to_physical_pixel() {
        assert_eq!(snap_logical(-234.2, 1.5), -234.0);
        assert_eq!(snap_logical(10.4, 1.25), 10.4);
    }

    #[test]
    fn placement_supports_negative_monitor_coordinates() {
        let placement = MenuPlacement::new(-20, 1040, 220., 480., 1., (-1920, 0, 1920, 1040));
        assert!(placement.main_x < 0);
        assert!(placement.main_x >= -1920);
        assert!(placement.main_x + 220 <= 0);
        assert_eq!(placement.main_y, 560);
    }

    #[test]
    fn placement_converts_logical_dimensions_at_150_percent() {
        let placement = MenuPlacement::new(1900, 1040, 220., 480., 1.5, (0, 0, 1920, 1040));
        let main = MenuRect::new(0., 0., 220., 480.);
        let (_, _, width, height) = placement.window_bounds(main);
        assert_eq!(width, 330);
        assert_eq!(height, 720);
        assert_eq!(placement.main_x, 1570);
        assert_eq!(placement.main_y, 320);
    }

    #[test]
    fn tooltip_expansion_preserves_main_screen_position() {
        let placement = MenuPlacement::new(1800, 1040, 220., 480., 1., (0, 0, 1920, 1040));
        let main = MenuRect::new(0., 0., 220., 480.);
        let mut layout = MenuLayout::new(main);
        layout.include_tooltip(MenuRect::new(-308., 200., 300., 24.));
        let local = layout.local(main);
        let (window_x, _, _, _) = placement.window_bounds(layout.bounds);
        assert_eq!(
            window_x + (local.x * placement.scale).round() as i32,
            placement.main_x
        );
    }

    #[test]
    fn panel_region_has_no_external_padding() {
        let main = MenuRect::new(0., 0., 220., 480.);
        assert_eq!(panel_rect(main, main, 1.), (0, 0, 220, 480));
        assert_eq!(panel_rect(main, main, 1.5), (0, 0, 330, 720));
    }
}
```

### `rust/crates/hsk-app/src/tray_menu.rs`

```rust
//! Custom tray menu that mirrors the Python Fluent `QMenu`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::component::{Icon, IconName, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use hsk_win::MenuItem;
use image::{Frame, RgbaImage};
use smallvec::SmallVec;

use crate::catalog::Catalog;
use crate::tray_menu_geom::{panel_rect, snap_logical, MenuLayout, MenuPlacement, MenuRect};

pub const WINDOW_TITLE: &str = "Tray menu";

const ROW_H: f32 = 28.;
const SEP_H: f32 = 9.;
const PAD: f32 = 4.;
const ICON: f32 = 20.;
const ICON_RASTER: u32 = 40;
const MIN_W: f32 = 196.;
const CHEVRON_W: f32 = 16.;
const FONT_PX: f32 = 13.;
const CLI_PX: f32 = 9.;
const OVERLAP: f32 = 6.;
const SUBMENU_DELAY_MS: u64 = 350;
const SUBMENU_CLOSE_MS: u64 = 180;
const TOOLTIP_DELAY_MS: u64 = 550;
const PANEL_RADIUS: f32 = 8.;
const PANEL_BORDER: f32 = 1.;
const TOOLTIP_GAP: f32 = 8.;
const ICON_CACHE_LIMIT: usize = 512;
const CLI_MARK: &str = "ꟲᴸᴵ";
const CLI_TOOLTIP_DEFAULT: &str = "Available via hsk (see --help)";
const NAME_PREVIEW_MAX: usize = 40;

type CachedIcon = Option<Arc<RenderImage>>;

static TRAY_MENU_GENERATION: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static MENU_ICON_CACHE: RefCell<HashMap<String, CachedIcon>> =
        RefCell::new(HashMap::new());
}

#[derive(Clone, Copy)]
struct Palette {
    bg: Hsla,
    stroke: Hsla,
    text: Hsla,
    hover: Hsla,
    divider: Hsla,
    muted: Hsla,
}

impl Palette {
    fn from_dark(dark: bool) -> Self {
        if dark {
            Self {
                bg: rgb(0x282828).into(),
                stroke: rgba_u32(0x19ffffff).into(),
                text: rgb(0xffffff).into(),
                hover: rgba_u32(0x12ffffff).into(),
                divider: rgba_u32(0x15ffffff).into(),
                muted: rgba_u32(0xc5ffffff).into(),
            }
        } else {
            Self {
                bg: rgb(0xf9f9f9).into(),
                stroke: rgb(0xe5e5e5).into(),
                text: rgba_u32(0xe4000000).into(),
                hover: rgba_u32(0x1c000000).into(),
                divider: rgba_u32(0x14000000).into(),
                muted: rgba_u32(0x9e000000).into(),
            }
        }
    }
}

fn rgba_u32(value: u32) -> Rgba {
    Rgba {
        r: ((value >> 16) & 0xff) as f32 / 255.,
        g: ((value >> 8) & 0xff) as f32 / 255.,
        b: (value & 0xff) as f32 / 255.,
        a: ((value >> 24) & 0xff) as f32 / 255.,
    }
}

#[derive(Clone)]
struct IdentityEntry {
    label: String,
    value: String,
}

struct IdentityMenu {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    entries: Vec<IdentityEntry>,
    icon: Option<Arc<RenderImage>>,
}

struct Tooltip {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    text: String,
}

pub struct TrayMenuView {
    items: Vec<MenuItem>,
    exit: MenuItem,
    catalog: Catalog,
    dark: bool,
    window_title: String,
    window_handle: AnyWindowHandle,
    placement: MenuPlacement,
    layout: MenuLayout,
    last_window_bounds: Option<(i32, i32, i32, i32)>,
    suppress_hover_leave: bool,
    open_submenu: Option<usize>,
    pending_submenu: Option<usize>,
    submenu_hovered: bool,
    identity: Option<IdentityMenu>,
    tooltip: Option<Tooltip>,
    tooltip_owner: Option<String>,
    submenu_token: u64,
    tooltip_token: u64,
    focus: FocusHandle,
    seen_active: bool,
    _activation: Subscription,
}

impl TrayMenuView {
    fn new(
        items: Vec<MenuItem>,
        exit: MenuItem,
        catalog: Catalog,
        dark: bool,
        window_title: String,
        placement: MenuPlacement,
        layout: MenuLayout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let activation = cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                this.seen_active = true;
            } else if this.seen_active {
                window.remove_window();
                cx.notify();
            }
        });
        Self {
            items,
            exit,
            catalog,
            dark,
            window_title,
            window_handle: window.window_handle(),
            placement,
            layout,
            last_window_bounds: None,
            suppress_hover_leave: false,
            open_submenu: None,
            pending_submenu: None,
            submenu_hovered: false,
            identity: None,
            tooltip: None,
            tooltip_owner: None,
            submenu_token: 0,
            tooltip_token: 0,
            focus: cx.focus_handle(),
            seen_active: false,
            _activation: activation,
        }
    }

    fn palette(&self) -> Palette {
        Palette::from_dark(self.dark)
    }

    fn panel_size(items: &[MenuItem], extra_exit: bool) -> (f32, f32) {
        let mut height = (PAD + PANEL_BORDER) * 2.;
        let mut label: f32 = 48.;
        let mut has_chevron = false;
        for item in items {
            if item.separator {
                height += SEP_H;
            } else {
                height += ROW_H;
                label = label.max(label_width(item));
                has_chevron |= !item.children.is_empty();
            }
        }
        if extra_exit {
            height += SEP_H + ROW_H;
        }
        let chevron = if has_chevron { CHEVRON_W + 4. } else { 0. };
        let width = ((PAD + PANEL_BORDER) * 2. + 8. + ICON + 6. + label + 12. + chevron + 8.)
            .clamp(MIN_W, 520.);
        (width.ceil(), height.ceil())
    }

    fn submenu_offset(items: &[MenuItem], index: usize) -> f32 {
        let mut y = PAD + PANEL_BORDER;
        for (ix, item) in items.iter().enumerate() {
            if ix == index {
                return y;
            }
            y += if item.separator { SEP_H } else { ROW_H };
        }
        y
    }

    fn calculate_layout(&self) -> MenuLayout {
        let area = self.placement.logical_area();
        let (main_w, main_h) = Self::panel_size(&self.items, true);
        let main = MenuRect::new(0., 0., main_w.min(area.width), main_h.min(area.height));
        let mut layout = MenuLayout::new(main);

        if let Some(index) = self.open_submenu {
            if let Some(item) = self.items.get(index) {
                if !item.children.is_empty() {
                    let (sub_w, sub_h) = Self::panel_size(&item.children, false);
                    let sub_w = sub_w.min(area.width);
                    let sub_h = sub_h.min(area.height);
                    let right_x = main.right() - OVERLAP;
                    let left_x = main.x - sub_w + OVERLAP;
                    let space_right = area.right() - main.right();
                    let space_left = main.x - area.x;
                    let x = if right_x + sub_w <= area.right() {
                        right_x
                    } else if left_x >= area.x {
                        left_x
                    } else if space_right >= space_left {
                        right_x
                    } else {
                        left_x
                    };
                    let scale = self.placement.scale;
                    let x =
                        snap_logical(x.clamp(area.x, (area.right() - sub_w).max(area.x)), scale);
                    let y = snap_logical(
                        Self::submenu_offset(&self.items, index)
                            .clamp(area.y, (area.bottom() - sub_h).max(area.y)),
                        scale,
                    );
                    layout.include_submenu(MenuRect::new(x, y, sub_w, sub_h));
                }
            }
        }

        if let Some(menu) = &self.identity {
            layout.include_identity(MenuRect::new(menu.x, menu.y, menu.width, menu.height));
        }
        if let Some(tip) = &self.tooltip {
            layout.include_tooltip(MenuRect::new(tip.x, tip.y, tip.width, tip.height));
        }
        layout
    }

    fn defer_viewport_refresh(&self, cx: &mut Context<Self>) {
        let handle = self.window_handle;
        cx.defer(move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                window.bounds_changed(cx);
            });
        });
    }

    fn region_rects(&self, layout: MenuLayout, origin: MenuRect) -> Vec<(i32, i32, i32, i32, i32)> {
        let scale = self.placement.scale;
        let mut rects = Vec::with_capacity(4);
        let mut push_rect = |rect: MenuRect, radius: f32| {
            let (left, top, right, bottom) = panel_rect(rect, origin, scale);
            rects.push((left, top, right, bottom, (radius * scale).round() as i32));
        };
        push_rect(layout.main, PANEL_RADIUS);
        if let Some(rect) = layout.submenu {
            push_rect(rect, PANEL_RADIUS);
        }
        if let Some(rect) = layout.identity {
            push_rect(rect, PANEL_RADIUS);
        }
        if let Some(rect) = layout.tooltip {
            push_rect(rect, 4.);
        }
        rects
    }

    fn sync_layout(&mut self, cx: &mut Context<Self>) -> bool {
        let next = self.calculate_layout();
        let bounds = self.placement.window_bounds(next.bounds);
        let window_resized = self.last_window_bounds != Some(bounds);
        let shrinking = self
            .last_window_bounds
            .is_some_and(|(_, _, width, height)| bounds.2 < width || bounds.3 < height);
        if shrinking {
            let rects = self.region_rects(next, self.layout.bounds);
            let _ = hsk_win::set_gpui_popup_regions(&self.window_title, &rects);
        }
        let positioned = if !window_resized {
            true
        } else {
            let ok = hsk_win::position_gpui_popup(
                &self.window_title,
                bounds.0,
                bounds.1,
                bounds.2,
                bounds.3,
            );
            if ok {
                self.last_window_bounds = Some(bounds);
            }
            ok
        };
        if !positioned {
            return false;
        }

        let rects = self.region_rects(next, next.bounds);
        let region_applied = hsk_win::set_gpui_popup_regions(&self.window_title, &rects);
        let geometry_changed = self.layout.bounds != next.bounds;
        self.layout = next;
        if geometry_changed {
            self.suppress_hover_leave = true;
        }
        if window_resized {
            self.defer_viewport_refresh(cx);
        }
        region_applied
    }

    fn clear_hover_suppression(&mut self) {
        self.suppress_hover_leave = false;
    }

    fn refresh_dpi(&mut self) {
        let Some(scale) = hsk_win::gpui_popup_scale(&self.window_title) else {
            return;
        };
        if (scale - self.placement.scale).abs() < 0.01 {
            return;
        }
        let (main_w, main_h) = Self::panel_size(&self.items, true);
        self.placement = self.placement.with_scale(scale, main_w, main_h);
        self.last_window_bounds = None;
        self.layout = self.calculate_layout();
    }

    fn bump_submenu(&mut self) -> u64 {
        self.submenu_token = self.submenu_token.wrapping_add(1);
        self.submenu_token
    }

    fn bump_tooltip(&mut self) -> u64 {
        self.tooltip_token = self.tooltip_token.wrapping_add(1);
        self.tooltip_token
    }

    fn schedule_submenu_open(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.open_submenu == Some(index) {
            self.pending_submenu = None;
            let _ = self.bump_submenu();
            return;
        }
        self.pending_submenu = Some(index);
        let token = self.bump_submenu();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(SUBMENU_DELAY_MS))
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.submenu_token != token || view.pending_submenu != Some(index) {
                    return;
                }
                view.open_submenu = Some(index);
                view.pending_submenu = None;
                view.bump_tooltip();
                view.tooltip = None;
                view.tooltip_owner = None;
                let _ = view.sync_layout(cx);
                cx.notify();
                view.arm_hover_suppression(cx);
            });
        })
        .detach();
    }

    fn arm_hover_suppression(&mut self, cx: &mut Context<Self>) {
        if !self.suppress_hover_leave {
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(400))
                .await;
            let _ = this.update(cx, |view, cx| {
                view.clear_hover_suppression();
                if view.open_submenu.is_some()
                    && !view.submenu_hovered
                    && !view.cursor_keeps_submenu()
                {
                    view.schedule_submenu_close(cx);
                }
            });
        })
        .detach();
    }

    fn cursor_over_rect(&self, rect: MenuRect) -> bool {
        let Some((cursor_x, cursor_y)) = hsk_win::cursor_pos() else {
            return false;
        };
        let (window_x, window_y, _, _) = self.placement.window_bounds(self.layout.bounds);
        let local = self.layout.local(rect);
        let scale = self.placement.scale;
        let left = window_x + (local.x * scale).floor() as i32;
        let top = window_y + (local.y * scale).floor() as i32;
        let right = window_x + (local.right() * scale).ceil() as i32;
        let bottom = window_y + (local.bottom() * scale).ceil() as i32;
        cursor_x >= left && cursor_y >= top && cursor_x < right && cursor_y < bottom
    }

    fn cursor_keeps_submenu(&self) -> bool {
        if let Some(rect) = self.layout.submenu {
            if self.cursor_over_rect(rect) {
                return true;
            }
        }
        let Some(index) = self.open_submenu else {
            return false;
        };
        let (main_w, _) = Self::panel_size(&self.items, true);
        let row = MenuRect::new(0., Self::submenu_offset(&self.items, index), main_w, ROW_H);
        self.cursor_over_rect(row)
    }

    fn schedule_submenu_close(&mut self, cx: &mut Context<Self>) {
        if self.identity.is_some() || self.suppress_hover_leave || self.cursor_keeps_submenu() {
            return;
        }
        if self.open_submenu.is_none() && self.pending_submenu.is_none() {
            return;
        }
        let token = self.bump_submenu();
        self.pending_submenu = None;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(SUBMENU_CLOSE_MS))
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.submenu_token != token
                    || view.submenu_hovered
                    || view.identity.is_some()
                    || view.cursor_keeps_submenu()
                {
                    return;
                }
                if view.open_submenu.take().is_some() {
                    view.bump_tooltip();
                    view.tooltip = None;
                    view.tooltip_owner = None;
                    let _ = view.sync_layout(cx);
                    cx.notify();
                    view.arm_hover_suppression(cx);
                }
            });
        })
        .detach();
    }

    fn hide_tooltip(&mut self, cx: &mut Context<Self>) {
        self.bump_tooltip();
        self.tooltip_owner = None;
        if self.tooltip.take().is_some() {
            let _ = self.sync_layout(cx);
            self.arm_hover_suppression(cx);
        }
    }

    fn hide_tooltip_for(&mut self, owner: &str, cx: &mut Context<Self>) {
        if self.tooltip_owner.as_deref() != Some(owner) {
            return;
        }
        self.hide_tooltip(cx);
    }

    fn schedule_tooltip(
        &mut self,
        owner: String,
        text: String,
        panel_x: f32,
        row_y: f32,
        cx: &mut Context<Self>,
    ) {
        let token = self.bump_tooltip();
        self.tooltip_owner = Some(owner);
        if self.tooltip.take().is_some() {
            let _ = self.sync_layout(cx);
            self.arm_hover_suppression(cx);
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(TOOLTIP_DELAY_MS))
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.tooltip_token != token || view.identity.is_some() {
                    return;
                }
                let area = view.placement.logical_area();
                let width = (text.chars().count() as f32 * 6.6 + 16.)
                    .clamp(80., 420.)
                    .min(area.width);
                let height = 24.;
                let panel = view
                    .layout
                    .submenu
                    .filter(|rect| (rect.x - panel_x).abs() < 0.5)
                    .unwrap_or(view.layout.main);
                let left = panel.x - TOOLTIP_GAP - width;
                let right = panel.right() + TOOLTIP_GAP;
                let preferred_x = if left >= area.x { left } else { right };
                let scale = view.placement.scale;
                let x = snap_logical(
                    preferred_x.clamp(area.x, (area.right() - width).max(area.x)),
                    scale,
                );
                let y = snap_logical(
                    row_y.clamp(area.y, (area.bottom() - height).max(area.y)),
                    scale,
                );
                view.tooltip = Some(Tooltip {
                    x,
                    y,
                    width,
                    height,
                    text,
                });
                let _ = view.sync_layout(cx);
                cx.notify();
                view.arm_hover_suppression(cx);
            });
        })
        .detach();
    }

    fn cli_tooltip_text(&self, id: &str) -> Option<String> {
        let item = self.catalog.by_id(id)?;
        if !item.cli_available {
            return None;
        }
        if item.cli_copy.is_empty() || item.cli_copy == "hsk" {
            Some(CLI_TOOLTIP_DEFAULT.to_string())
        } else {
            Some(item.cli_copy.clone())
        }
    }

    fn open_identity(
        &mut self,
        id: &str,
        title: &str,
        bold: bool,
        x: f32,
        y: f32,
        cx: &mut Context<Self>,
    ) {
        let Some(item) = self.catalog.by_id(id) else {
            return;
        };
        let menu_title = if bold {
            format!("★ {title}")
        } else {
            title.to_string()
        };
        let mut entries = vec![IdentityEntry {
            label: format!(
                "Copy menu title: {}",
                preview(&menu_title, NAME_PREVIEW_MAX)
            ),
            value: menu_title,
        }];
        if !item.identity_name.is_empty() {
            entries.push(IdentityEntry {
                label: format!(
                    "Copy action name: {}",
                    preview(&item.identity_name, NAME_PREVIEW_MAX)
                ),
                value: item.identity_name.clone(),
            });
        }
        if !item.identity_class.is_empty() {
            entries.push(IdentityEntry {
                label: format!("Copy action class: {}", item.identity_class),
                value: item.identity_class.clone(),
            });
        }
        if !item.identity_path.is_empty() {
            entries.push(IdentityEntry {
                label: format!("Copy action path: {}", item.identity_path),
                value: item.identity_path.clone(),
            });
        }
        let area = self.placement.logical_area();
        let width = entries
            .iter()
            .map(|entry| entry.label.chars().count() as f32 * 7.6 + 52.)
            .fold(220., f32::max)
            .min(area.width);
        let height = ((PAD + PANEL_BORDER) * 2. + entries.len() as f32 * ROW_H).min(area.height);
        let preferred_x = if x + width <= area.right() {
            x
        } else {
            x - width
        };
        let scale = self.placement.scale;
        let x = snap_logical(
            preferred_x.clamp(area.x, (area.right() - width).max(area.x)),
            scale,
        );
        let y = snap_logical(y.clamp(area.y, (area.bottom() - height).max(area.y)), scale);
        self.bump_submenu();
        self.bump_tooltip();
        self.pending_submenu = None;
        self.tooltip = None;
        self.tooltip_owner = None;
        self.identity = Some(IdentityMenu {
            x,
            y,
            width,
            height,
            entries,
            icon: clipboard_icon(),
        });
        let _ = self.sync_layout(cx);
    }

    fn activate_leaf(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        window.remove_window();
        if id == "OnExit" {
            cx.quit();
            return;
        }
        cx.spawn(async move |_, cx| {
            let _ = cx.update(|cx| crate::run_action_id(cx, &id));
        })
        .detach();
    }

    fn icon_el(&self, item: &MenuItem) -> AnyElement {
        if let Some(image) = cached_menu_icon(item) {
            return img(image)
                .w(px(ICON))
                .h(px(ICON))
                .object_fit(ObjectFit::Contain)
                .into_any_element();
        }
        let glyph = if item.icon_emoji.is_empty() {
            "•"
        } else {
            item.icon_emoji.as_str()
        };
        div()
            .w(px(ICON))
            .h(px(ICON))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(14.))
            .child(glyph.to_string())
            .into_any_element()
    }

    fn row(
        &self,
        id: SharedString,
        item: &MenuItem,
        submenu: bool,
        hovered: bool,
        palette: Palette,
        cx: &mut Context<Self>,
        on_hover: impl Fn(&mut Self, bool, &mut Context<Self>) + 'static,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        on_middle: impl Fn(&mut Self, Point<Pixels>, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let title = if item.bold {
            format!("★ {}", item.title)
        } else {
            item.title.clone()
        };
        let bold = item.bold;
        let cli = item.cli;
        div()
            .id(id)
            .h(px(ROW_H))
            .flex_shrink_0()
            .w_full()
            .pl(px(8.))
            .pr(px(8.))
            .rounded(px(4.))
            .flex()
            .items_center()
            .gap(px(6.))
            .cursor_pointer()
            .when(hovered, |el| el.bg(palette.hover))
            .hover(|style| style.bg(palette.hover))
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                on_hover(this, *hovered, cx);
            }))
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
            }))
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    on_middle(this, event.position, cx);
                }),
            )
            .child(
                div()
                    .w(px(ICON))
                    .h(px(ICON))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(self.icon_el(item)),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .overflow_hidden()
                    .child(
                        div()
                            .text_size(px(FONT_PX))
                            .whitespace_nowrap()
                            .when(bold, |el| el.font_weight(FontWeight::BOLD))
                            .child(title),
                    )
                    .when(cli, |el| {
                        el.child(
                            div()
                                .text_size(px(CLI_PX))
                                .text_color(palette.muted)
                                .mb(px(6.))
                                .child(CLI_MARK),
                        )
                    }),
            )
            .when(submenu, |el| {
                el.child(
                    div().w(px(CHEVRON_W)).flex().justify_end().child(
                        Icon::new(IconName::ChevronRight)
                            .with_size(px(12.))
                            .text_color(palette.muted),
                    ),
                )
            })
            .into_any_element()
    }

    fn separator(palette: Palette) -> AnyElement {
        div()
            .h(px(SEP_H))
            .flex_shrink_0()
            .w_full()
            .flex()
            .items_center()
            .px(px(8.))
            .child(div().h(px(1.)).w_full().bg(palette.divider))
            .into_any_element()
    }

    fn panel(
        &self,
        items: &[MenuItem],
        width: f32,
        max_h: f32,
        palette: Palette,
        prefix: &str,
        main: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let panel_rect = if main {
            self.layout.main
        } else {
            self.layout.submenu.unwrap_or(self.layout.main)
        };
        let mut next_row_y = panel_rect.y + PAD + PANEL_BORDER;
        let mut col = div()
            .id(SharedString::from(format!("{prefix}-scroll")))
            .w_full()
            .h_full()
            .overflow_y_scroll()
            .p(px(PAD))
            .flex()
            .flex_col();
        for (index, item) in items.iter().enumerate() {
            if item.separator {
                col = col.child(Self::separator(palette));
                next_row_y += SEP_H;
                continue;
            }
            let row_top = next_row_y;
            next_row_y += ROW_H;
            let tip_x = panel_rect.x;
            let hovered = if main {
                self.open_submenu == Some(index) || self.pending_submenu == Some(index)
            } else {
                false
            };
            let is_submenu = !item.children.is_empty();
            let leaf_id = item.id.clone();
            let hover_id = leaf_id.clone();
            let click_id = leaf_id.clone();
            let middle_id = leaf_id.clone();
            let leave_id = leaf_id.clone();
            let leaf_title = item.title.clone();
            let leaf_bold = item.bold;
            let leaf_cli = item.cli;
            let row_id = format!("{prefix}-{index}");
            let hover_owner = row_id.clone();
            let leave_owner = row_id.clone();
            col = col.child(self.row(
                SharedString::from(row_id),
                item,
                is_submenu,
                hovered,
                palette,
                cx,
                move |this, hovered, cx| {
                    if this.identity.is_some() {
                        return;
                    }
                    if hovered {
                        this.hide_tooltip(cx);
                        if main {
                            this.submenu_hovered = false;
                            if is_submenu {
                                this.schedule_submenu_open(index, cx);
                            } else {
                                this.schedule_submenu_close(cx);
                                if leaf_cli {
                                    if let Some(text) = this.cli_tooltip_text(&hover_id) {
                                        this.schedule_tooltip(
                                            hover_owner.clone(),
                                            text,
                                            tip_x,
                                            row_top,
                                            cx,
                                        );
                                    }
                                }
                            }
                        } else if leaf_cli {
                            if let Some(text) = this.cli_tooltip_text(&hover_id) {
                                this.schedule_tooltip(
                                    hover_owner.clone(),
                                    text,
                                    tip_x,
                                    row_top,
                                    cx,
                                );
                            }
                        }
                        cx.notify();
                    } else {
                        if this.suppress_hover_leave {
                            return;
                        }
                        if main && this.pending_submenu == Some(index) {
                            this.pending_submenu = None;
                            this.bump_submenu();
                        }
                        this.hide_tooltip_for(&leave_owner, cx);
                        let _ = leave_id;
                        cx.notify();
                    }
                },
                move |this, window, cx| {
                    this.identity = None;
                    if is_submenu {
                        this.bump_submenu();
                        this.bump_tooltip();
                        this.pending_submenu = None;
                        this.open_submenu = Some(index);
                        this.tooltip = None;
                        this.tooltip_owner = None;
                        let _ = this.sync_layout(cx);
                        cx.notify();
                        this.arm_hover_suppression(cx);
                    } else if !click_id.is_empty() {
                        this.activate_leaf(click_id.clone(), window, cx);
                    }
                },
                move |this, position, cx| {
                    if is_submenu || middle_id.is_empty() || middle_id == "OnExit" {
                        return;
                    }
                    let local_x: f32 = position.x.into();
                    let local_y: f32 = position.y.into();
                    let x = local_x + this.layout.bounds.x;
                    let y = local_y + this.layout.bounds.y;
                    this.open_identity(&middle_id, &leaf_title, leaf_bold, x, y, cx);
                    this.arm_hover_suppression(cx);
                    cx.notify();
                },
            ));
        }
        if main {
            col = col.child(Self::separator(palette));
            let exit = self.exit.clone();
            col = col.child(self.row(
                SharedString::from("tray-exit"),
                &exit,
                false,
                false,
                palette,
                cx,
                |this, hovered, cx| {
                    if this.identity.is_some() {
                        return;
                    }
                    if hovered {
                        this.pending_submenu = None;
                        this.schedule_submenu_close(cx);
                    }
                },
                |this, window, cx| {
                    this.activate_leaf("OnExit".into(), window, cx);
                },
                |_, _, _| {},
            ));
        }
        div()
            .id(SharedString::from(format!("{prefix}-panel")))
            .w(px(width))
            .h(px(max_h))
            .flex()
            .flex_col()
            .bg(palette.bg)
            .border_1()
            .border_color(palette.stroke)
            .rounded(px(PANEL_RADIUS))
            .overflow_hidden()
            .occlude()
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                if this.identity.is_some() {
                    return;
                }
                if main {
                    if !*hovered && !this.submenu_hovered && !this.suppress_hover_leave {
                        this.schedule_submenu_close(cx);
                    }
                    return;
                }
                this.submenu_hovered = *hovered;
                if *hovered {
                    this.pending_submenu = None;
                    let _ = this.bump_submenu();
                } else if !this.suppress_hover_leave {
                    this.schedule_submenu_close(cx);
                }
                cx.notify();
            }))
            .child(col)
            .into_any_element()
    }
}

impl Render for TrayMenuView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = self.palette();
        let layout = self.layout;
        let main = layout.local(layout.main);
        let submenu = self.open_submenu.and_then(|index| {
            self.items.get(index)?;
            let rect = layout.submenu?;
            Some((index, layout.local(rect)))
        });
        let identity = self.identity.as_ref().and_then(|menu| {
            let rect = layout.identity?;
            Some((
                layout.local(rect),
                menu.entries.clone(),
                menu.icon.clone(),
                menu.height,
            ))
        });
        let tooltip = self.tooltip.as_ref().and_then(|tip| {
            let rect = layout.tooltip?;
            Some((layout.local(rect), tip.text.clone()))
        });
        div()
            .id("tray-menu-root")
            .track_focus(&self.focus)
            .size_full()
            .relative()
            .bg(transparent_black())
            .font_family(crate::fonts::MENU_FONT_FAMILY)
            .text_color(palette.text)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key != "escape" {
                    return;
                }
                if this.identity.take().is_some() {
                    let _ = this.sync_layout(cx);
                    cx.notify();
                    this.arm_hover_suppression(cx);
                } else {
                    window.remove_window();
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.identity.take().is_some() {
                        let _ = this.sync_layout(cx);
                        cx.notify();
                        this.arm_hover_suppression(cx);
                    }
                }),
            )
            .child(
                div()
                    .absolute()
                    .left(px(main.x))
                    .top(px(main.y))
                    .w(px(main.width))
                    .h(px(main.height))
                    .child(self.panel(
                        &self.items,
                        main.width,
                        main.height,
                        palette,
                        "main",
                        true,
                        cx,
                    )),
            )
            .when_some(submenu, |el, (index, rect)| {
                let Some(item) = self.items.get(index) else {
                    return el;
                };
                el.child(
                    div()
                        .absolute()
                        .left(px(rect.x))
                        .top(px(rect.y))
                        .w(px(rect.width))
                        .h(px(rect.height))
                        .child(self.panel(
                            &item.children,
                            rect.width,
                            rect.height,
                            palette,
                            &format!("sub-{index}"),
                            false,
                            cx,
                        )),
                )
            })
            .when_some(identity, |el, (rect, entries, icon, height)| {
                el.child(identity_panel(
                    rect.x, rect.y, rect.width, height, entries, icon, palette, cx,
                ))
            })
            .when_some(tooltip, |el, (rect, text)| {
                el.child(
                    div()
                        .absolute()
                        .left(px(rect.x))
                        .top(px(rect.y))
                        .w(px(rect.width))
                        .h(px(rect.height))
                        .px(px(8.))
                        .flex()
                        .items_center()
                        .bg(palette.bg)
                        .border_1()
                        .border_color(palette.stroke)
                        .rounded(px(4.))
                        .overflow_hidden()
                        .text_size(px(12.))
                        .text_color(palette.text)
                        .whitespace_nowrap()
                        .child(text),
                )
            })
    }
}

fn identity_panel(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    entries: Vec<IdentityEntry>,
    icon: Option<Arc<RenderImage>>,
    palette: Palette,
    cx: &mut Context<TrayMenuView>,
) -> AnyElement {
    let mut col = div()
        .id("identity-scroll")
        .w_full()
        .h_full()
        .overflow_y_scroll()
        .p(px(PAD))
        .flex()
        .flex_col();
    for (index, entry) in entries.into_iter().enumerate() {
        let value = entry.value;
        col = col.child(
            div()
                .id(SharedString::from(format!("identity-{index}")))
                .h(px(ROW_H))
                .flex_shrink_0()
                .px(px(8.))
                .rounded(px(4.))
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .hover(|style| style.bg(palette.hover))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        cx.write_to_clipboard(ClipboardItem::new_string(value.clone()));
                        this.identity = None;
                        let _ = this.sync_layout(cx);
                        cx.notify();
                        this.arm_hover_suppression(cx);
                    }),
                )
                .when_some(icon.clone(), |el, image| {
                    el.child(
                        img(image)
                            .w(px(16.))
                            .h(px(16.))
                            .object_fit(ObjectFit::Contain),
                    )
                })
                .child(
                    div()
                        .text_size(px(FONT_PX))
                        .whitespace_nowrap()
                        .child(entry.label),
                ),
        );
    }
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(width))
        .h(px(height))
        .bg(palette.bg)
        .border_1()
        .border_color(palette.stroke)
        .rounded(px(PANEL_RADIUS))
        .overflow_hidden()
        .occlude()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|_, _, _, cx| {
                cx.stop_propagation();
            }),
        )
        .child(col)
        .into_any_element()
}

fn label_width(item: &MenuItem) -> f32 {
    let mut text = item.title.clone();
    if item.bold {
        text = format!("★ {text}");
    }
    let mut width = text.chars().count() as f32 * 7.1;
    if item.cli {
        width += 20.;
    }
    width
}

fn preview(name: &str, max_len: usize) -> String {
    if name.chars().count() <= max_len {
        return name.to_string();
    }
    let trimmed: String = name.chars().take(max_len).collect();
    format!("{}…", trimmed.trim_end())
}

/// Resolve an icon only when its row is actually rendered.
///
/// The cache survives closing and reopening the tray menu.
fn cached_menu_icon(item: &MenuItem) -> CachedIcon {
    if item.icon_path.is_empty() && item.icon_emoji.is_empty() {
        return None;
    }
    let key = format!("{}\0{}", item.icon_path, item.icon_emoji);
    if let Some(cached) = MENU_ICON_CACHE.with(|cache| cache.borrow().get(&key).cloned()) {
        return cached;
    }
    let image = if item.icon_path.is_empty() {
        None
    } else {
        raster_svg(&item.icon_path)
    }
    .or_else(|| {
        if item.icon_emoji.is_empty() {
            None
        } else {
            raster_emoji(&item.icon_emoji)
        }
    });
    MENU_ICON_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() >= ICON_CACHE_LIMIT {
            if let Some(oldest) = cache.keys().next().cloned() {
                cache.remove(&oldest);
            }
        }
        cache.insert(key, image.clone());
    });
    image
}

fn clipboard_icon() -> CachedIcon {
    cached_menu_icon(&MenuItem {
        icon_emoji: "📋".into(),
        ..MenuItem::default()
    })
}

fn raster_svg(path: &str) -> Option<Arc<RenderImage>> {
    let data = std::fs::read(path).ok()?;
    let (w, h, rgba) = hsk_win::svg_bytes_to_rgba_scaled(&data, ICON_RASTER, 1.0)?;
    rgba_to_render_image(w, h, rgba)
}

fn raster_emoji(emoji: &str) -> Option<Arc<RenderImage>> {
    let bgra = hsk_win::emoji_to_bgra(emoji, ICON_RASTER)?;
    let buffer = RgbaImage::from_raw(ICON_RASTER, ICON_RASTER, bgra)?;
    Some(Arc::new(RenderImage::new(SmallVec::from_const([
        Frame::new(buffer),
    ]))))
}

fn rgba_to_render_image(w: u32, h: u32, mut rgba: Vec<u8>) -> Option<Arc<RenderImage>> {
    for px in rgba.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    let buffer = RgbaImage::from_raw(w, h, rgba)?;
    Some(Arc::new(RenderImage::new(SmallVec::from_const([
        Frame::new(buffer),
    ]))))
}

fn exit_item(project_root: &Path) -> MenuItem {
    let icon = project_root.join("src/harrix_swiss_knife/assets/actions/symbol__not.svg");
    MenuItem {
        id: "OnExit".into(),
        title: "Exit".into(),
        icon_path: if icon.is_file() {
            icon.to_string_lossy().into_owned()
        } else {
            String::new()
        },
        icon_emoji: "×".into(),
        ..MenuItem::default()
    }
}

fn session_title(generation: u64) -> String {
    format!("{WINDOW_TITLE} #{generation}")
}

fn close_tray_menu(cx: &mut App) {
    let handle = cx
        .try_global::<crate::AppGlobals>()
        .and_then(|globals| globals.tray_menu_window.lock().clone());
    if let Some(handle) = handle {
        let _ = handle.update(cx, |_, window, _| window.remove_window());
    }
    if let Some(globals) = cx.try_global::<crate::AppGlobals>() {
        *globals.tray_menu_window.lock() = None;
    }
}

/// Open the tray menu at the click position.
pub fn show(cx: &mut App, cursor_x: i32, cursor_y: i32) {
    let generation = TRAY_MENU_GENERATION.fetch_add(1, Ordering::Relaxed) + 1;
    close_tray_menu(cx);
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return;
    };
    let dark = globals.dark();
    let catalog = globals.catalog();
    let items = crate::native_catalog::tray_menu(&catalog);
    let exit = exit_item(&globals.project_root());
    let area = hsk_win::work_area_at(cursor_x, cursor_y);
    let target_scale = hsk_win::scale_factor_at(cursor_x, cursor_y);
    let (main_w, main_h) = TrayMenuView::panel_size(&items, true);
    let placement = MenuPlacement::new(cursor_x, cursor_y, main_w, main_h, target_scale, area);
    let logical_area = placement.logical_area();
    let main = MenuRect::new(
        0.,
        0.,
        main_w.min(logical_area.width),
        main_h.min(logical_area.height),
    );
    let layout = MenuLayout::new(main);
    let (phys_x, phys_y, phys_w, phys_h) = placement.window_bounds(layout.bounds);
    let bounds = Bounds::new(
        point(
            px(phys_x as f32 / placement.scale),
            px(phys_y as f32 / placement.scale),
        ),
        size(
            px(phys_w as f32 / placement.scale),
            px(phys_h as f32 / placement.scale),
        ),
    );
    let window_title = session_title(generation);
    let build_title = window_title.clone();
    let open = gpui_kit::open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(window_title.clone().into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            display_id: Some(DisplayId::new(hsk_win::monitor_id_at(cursor_x, cursor_y))),
            focus: false,
            show: false,
            kind: WindowKind::PopUp,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            ..Default::default()
        },
        cx,
        move |window, cx| {
            window.set_background_appearance(WindowBackgroundAppearance::Transparent);
            let view = cx.new(|cx| {
                TrayMenuView::new(
                    items,
                    exit,
                    catalog,
                    dark,
                    build_title,
                    placement,
                    layout,
                    window,
                    cx,
                )
            });
            let focus = view.read(cx).focus.clone();
            window.focus(&focus, cx);
            view
        },
    );
    cx.spawn(async move |cx| {
        let Ok((handle, view)) = open.await else {
            eprintln!("tray menu: failed to create the popup window");
            return;
        };
        let _ = cx.update(|cx| {
            if TRAY_MENU_GENERATION.load(Ordering::Relaxed) != generation {
                let _ = handle.update(cx, |_, window, _| window.remove_window());
                return;
            }
            if !hsk_win::prepare_gpui_popup(&window_title) {
                eprintln!("tray menu: failed to prepare the popup window");
                let _ = handle.update(cx, |_, window, _| window.remove_window());
                return;
            }
            let positioned = view.update(cx, |view, cx| {
                let ok = view.sync_layout(cx);
                view.refresh_dpi();
                let placed = ok && view.sync_layout(cx);
                cx.notify();
                placed
            });
            if !positioned {
                eprintln!("tray menu: failed to place the popup window");
                let _ = handle.update(cx, |_, window, _| window.remove_window());
                return;
            }
            let _ = handle.update(cx, |_, window, cx| {
                window.bounds_changed(cx);
            });
            if let Some(globals) = cx.try_global::<crate::AppGlobals>() {
                *globals.tray_menu_window.lock() = Some(handle);
            }
            let _ = hsk_win::show_gpui_window(&window_title);
            let _ = hsk_win::activate_gpui_window(&window_title);
            let _ = view.update(cx, |view, cx| {
                view.refresh_dpi();
                let _ = view.sync_layout(cx);
                cx.notify();
            });
            let focus = view.read(cx).focus.clone();
            let _ = handle.update(cx, |_, window, cx| {
                window.focus(&focus, cx);
            });
        });
    })
    .detach();
}
```
