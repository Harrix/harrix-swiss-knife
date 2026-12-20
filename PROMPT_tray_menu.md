# Промпт: исправить меню трея Harrix Swiss Knife (Rust / GPUI)

Ты правишь код в репозитории `harrix-swiss-knife`, ветка `experiment/rust-gpui-tray`. Нужно исправить кастомное меню трея на Rust/GPUI. Меню должно остаться визуально и по поведению близким к Python Qt Fluent-меню того же приложения.

Отвечай и коммить по правилам репозитория, если они тебе доступны. Код ниже — текущее состояние на коммите `e89d7d7db` (`🐞 Fix tray menu Fluent parity`).

## Жалобы пользователя

Пользователь открыл меню трея после последней правки и описал три проблемы.

1. **Меню стало долго загружаться.** Открытие занимает заметно больше времени, чем раньше.

2. **Вокруг меню появилась серая прямоугольная рамка, которой быть не должно.** Она сильно выступает за края меню. Выглядит так, будто меню нарисовано на полупрозрачной прямоугольной области, у которой углы не скруглены. Всю эту лишнюю область нужно убрать. Видимым должен остаться только сам скруглённый блок меню.

3. **Алгоритм показа меню сломан.** Когда пользователь открывает меню:
   - сначала в одном месте появляется прозрачная рамка с белыми краями;
   - потом в другом месте появляется само меню с тем неправильным прямоугольником;
   - пункты меню появляются в случайном месте, далеко от самого меню.

Нужно, чтобы меню сразу открывалось целиком у курсора / иконки трея, без промежуточной рамки, без скачка позиции и без пунктов, оторванных от панели меню.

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

## Где лежит код

| Файл | Роль |
| --- | --- |
| `rust/crates/hsk-app/src/tray_menu.rs` | Всё окно меню, раскладка, отрисовка, hover, подменю, tooltip, middle-click |
| `rust/crates/hsk-app/src/native_catalog.rs` | Сборка дерева меню `tray_menu()` |
| `rust/crates/hsk-app/src/main.rs` | `TrayEvent::ShowMenu { x, y }` вызывает `tray_menu::show(cx, x, y)` |
| `rust/crates/hsk-win/src/tray.rs` | Структура `MenuItem` |
| `rust/crates/hsk-win/src/window_vis.rs` | `place_gpui_window`, `set_gpui_window_hit_rects` |
| `rust/crates/hsk-win/src/menu_icon.rs` | `emoji_to_bgra` для цветных эмодзи |
| `rust/crates/hsk-win/src/screen_capture.rs` | `work_area_at` возвращает физическую рабочую область монитора |
| `rust/crates/hsk-app/src/fonts.rs` | `MENU_FONT_FAMILY = "Roboto"` |

Координаты `x, y` из трея — физические пиксели экрана. `work_area_at` тоже возвращает физические пиксели. GPUI внутри окна работает в логических пикселях и масштабе `window.scale_factor()`.

## Как устроен текущий показ

1. `show()` сразу открывает GPUI-окно `Tray menu` с `WindowKind::PopUp` и прозрачным фоном. Начальные bounds считаются из физических координат курсора, записанных как логические `px(...)`.
2. В `TrayMenuView::new` синхронно растеризуются все SVG и эмодзи всего дерева меню.
3. Первый `render` вызывает `place()`: окно двигается и увеличивается Win32-вызовом `place_gpui_window`.
4. Размер окна считается как основное меню **плюс заранее зарезервированное место под самое широкое и самое высокое подменю**, плюс поля `SHADOW`. Само подменю при открытии ещё не показано, но окно уже такого размера.
5. Чтобы клики проходили сквозь пустую часть этого большого окна, вызывается `SetWindowRgn` через `set_gpui_window_hit_rects`. Регион режется прямоугольниками без скругления и с запасом 8 px вокруг панели.
6. Если регион не успел примениться, не совпал с DPI или был сброшен, пользователь видит всё большое окно: полупрозрачный или серый прямоугольник с белыми краями системной рамки.
7. Пункты рисуются внутри GPUI-окна в логических координатах, а само HWND двигается в физических. Если начальная позиция, масштаб и последующий `SetWindowPos` расходятся, панель меню и содержимое оказываются в разных местах.

Имей в виду эти места, когда будешь чинить загрузку, лишнюю рамку и скачок позиции. Исправление должно убрать лишнюю видимую область целиком, а не только спрятать её регионом.

## Что сделать

Исправь три жалобы пользователя. После правки:

- меню открывается быстро;
- видно только скруглённое меню, без серого прямоугольника вокруг;
- при открытии нет отдельной прозрачной рамки с белыми краями;
- меню и его пункты сразу стоят вместе у точки клика по трею;
- сохранены сходство с Python-меню и уже сделанные взаимодействия из раздела выше.

Проверь открытие меню у трея, наведение на подменю, среднюю кнопку и CLI-подсказку.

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

### `rust/crates/hsk-app/src/native_catalog.rs` — `tray_menu`

```rust
/// Tray menu matching Python `MainMenuBase`: alphabetical submenus, separators
/// inside groups, then root actions sorted by title.
pub fn tray_menu(catalog: &Catalog) -> Vec<hsk_win::MenuItem> {
    let mut menus = Vec::new();
    for group in GROUPS {
        let sample = group.ids.iter().find_map(|id| catalog.by_id(id)).cloned();
        let (icon_path, icon_emoji) = sample
            .as_ref()
            .map(|item| (item.group_icon_path.clone(), item.group_icon.clone()))
            .unwrap_or_else(|| (String::new(), group.icon.to_string()));
        menus.push(hsk_win::MenuItem {
            id: String::new(),
            title: group.title.to_string(),
            icon_path,
            icon_emoji,
            children: group_children(catalog, group.ids),
            bold: false,
            cli: false,
            separator: false,
        });
    }
    menus.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));

    let mut roots: Vec<&CatalogItem> = ROOT.iter().filter_map(|id| catalog.by_id(id)).collect();
    roots.sort_by(|a, b| {
        a.plain_title()
            .to_lowercase()
            .cmp(&b.plain_title().to_lowercase())
    });
    if !menus.is_empty() && !roots.is_empty() {
        menus.push(hsk_win::MenuItem {
            separator: true,
            ..hsk_win::MenuItem::default()
        });
    }
    menus.extend(roots.into_iter().map(CatalogItem::to_leaf_menu_item));
    menus
}
```

### `rust/crates/hsk-app/src/main.rs` — открытие

```rust
TrayEvent::ShowMenu { x, y } => menu_at = Some((x, y)),
// ...
if let Some((x, y)) = menu_at {
    let _ = cx.update(|cx| tray_menu::show(cx, x, y));
}
```

### `rust/crates/hsk-win/src/window_vis.rs` — позиция и регион окна

```rust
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
```

`gpui_hwnd_for_title` ищет HWND класса `Zed::Window` текущего процесса с заголовком `Tray menu`.

### `rust/crates/hsk-win/src/menu_icon.rs` — цветные эмодзи

```rust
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
```

### `rust/crates/hsk-app/src/tray_menu.rs` — полный текущий файл

```rust
//! Custom tray menu that mirrors the Python Fluent `QMenu`.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::component::{Icon, IconName, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use hsk_win::MenuItem;
use image::{Frame, RgbaImage};
use smallvec::SmallVec;

use crate::catalog::Catalog;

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
const SHADOW: f32 = 10.;
const OVERLAP: f32 = 6.;
const SUBMENU_DELAY_MS: u64 = 350;
const SUBMENU_CLOSE_MS: u64 = 180;
const TOOLTIP_DELAY_MS: u64 = 550;
const CLI_MARK: &str = "ꟲᴸᴵ";
const CLI_TOOLTIP_DEFAULT: &str = "Available via hsk (see --help)";
const NAME_PREVIEW_MAX: usize = 40;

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
    cursor_x: i32,
    cursor_y: i32,
    open_submenu: Option<usize>,
    pending_submenu: Option<usize>,
    submenu_on_left: bool,
    submenu_hovered: bool,
    icons: HashMap<String, Arc<RenderImage>>,
    identity: Option<IdentityMenu>,
    tooltip: Option<Tooltip>,
    submenu_token: u64,
    tooltip_token: u64,
    focus: FocusHandle,
    placed: bool,
    scale: f32,
    seen_active: bool,
    _activation: Subscription,
}

impl TrayMenuView {
    fn new(
        items: Vec<MenuItem>,
        exit: MenuItem,
        catalog: Catalog,
        dark: bool,
        cursor_x: i32,
        cursor_y: i32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut icons = HashMap::new();
        raster_tree(&items, &mut icons);
        raster_item(&exit, &mut icons);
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
            cursor_x,
            cursor_y,
            open_submenu: None,
            pending_submenu: None,
            submenu_on_left: false,
            submenu_hovered: false,
            icons,
            identity: None,
            tooltip: None,
            submenu_token: 0,
            tooltip_token: 0,
            focus: cx.focus_handle(),
            placed: false,
            scale: 1.,
            seen_active: false,
            _activation: activation,
        }
    }

    fn palette(&self) -> Palette {
        Palette::from_dark(self.dark)
    }

    fn reserved_submenu(&self) -> (f32, f32) {
        let mut width: f32 = 0.;
        let mut height: f32 = 0.;
        for item in &self.items {
            if item.children.is_empty() {
                continue;
            }
            let (sub_w, sub_h) = Self::panel_size(&item.children, false);
            width = width.max(sub_w);
            height = height.max(sub_h);
        }
        (width, height)
    }

    fn panel_size(items: &[MenuItem], extra_exit: bool) -> (f32, f32) {
        let mut height = PAD * 2.;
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
        let width = (PAD * 2. + 8. + ICON + 6. + label + 12. + chevron + 8.).clamp(MIN_W, 520.);
        (width, height)
    }

    fn submenu_offset(items: &[MenuItem], index: usize) -> f32 {
        let mut y = PAD;
        for (ix, item) in items.iter().enumerate() {
            if ix == index {
                return y;
            }
            y += if item.separator { SEP_H } else { ROW_H };
        }
        y
    }

    fn window_size(&self) -> (f32, f32, f32, f32) {
        let (main_w, main_h) = Self::panel_size(&self.items, true);
        let (sub_w, sub_h) = self.reserved_submenu();
        let content_w = if sub_w > 0. {
            main_w + sub_w - OVERLAP
        } else {
            main_w
        };
        let content_h = main_h.max(sub_h);
        (
            content_w + SHADOW * 2.,
            content_h + SHADOW * 2.,
            main_w,
            main_h,
        )
    }

    fn main_left(&self) -> f32 {
        if self.submenu_on_left {
            let (sub_w, _) = self.reserved_submenu();
            SHADOW + (sub_w - OVERLAP).max(0.)
        } else {
            SHADOW
        }
    }

    fn submenu_left(&self, main_w: f32) -> f32 {
        if self.submenu_on_left {
            SHADOW
        } else {
            SHADOW + main_w - OVERLAP
        }
    }

    fn place(&mut self, window: &mut Window) {
        let scale = window.scale_factor().max(0.5);
        self.scale = scale;
        let (logical_w, logical_h, main_w, main_h) = self.window_size();
        let (area_x, area_y, area_w, area_h) = hsk_win::work_area_at(self.cursor_x, self.cursor_y);
        let phys_w = (logical_w * scale).round() as i32;
        let phys_h = (logical_h.min((area_h as f32) / scale - 8.) * scale).round() as i32;
        let main_phys = ((main_w + SHADOW) * scale).round() as i32;
        let mut x = self.cursor_x - (SHADOW * scale).round() as i32;
        let mut y = self.cursor_y - phys_h + (SHADOW * scale).round() as i32;
        let (sub_w, _) = self.reserved_submenu();
        self.submenu_on_left = false;
        if sub_w > 0. && x + phys_w > area_x + area_w {
            self.submenu_on_left = true;
            x = self.cursor_x - main_phys;
        }
        if x + phys_w > area_x + area_w {
            x = area_x + area_w - phys_w;
        }
        if x < area_x {
            x = area_x;
        }
        if y < area_y {
            y = area_y;
        }
        if y + phys_h > area_y + area_h {
            y = area_y + area_h - phys_h;
        }
        let _ = hsk_win::place_gpui_window(WINDOW_TITLE, x, y, phys_w.max(1), phys_h.max(1));
        self.placed = true;
        let _ = main_h;
        self.apply_hit_region();
    }

    fn apply_hit_region(&self) {
        let scale = self.scale.max(0.5);
        let (_, _, main_w, main_h) = self.window_size();
        let mut rects = vec![panel_rect(self.main_left(), SHADOW, main_w, main_h, scale)];
        if let Some(index) = self.open_submenu {
            if let Some(item) = self.items.get(index) {
                let (sub_w, sub_h) = Self::panel_size(&item.children, false);
                let top = self.submenu_top(index, sub_h);
                rects.push(panel_rect(
                    self.submenu_left(main_w),
                    top,
                    sub_w,
                    sub_h,
                    scale,
                ));
            }
        }
        if let Some(identity) = &self.identity {
            rects.push(panel_rect(
                identity.x,
                identity.y,
                identity.width,
                identity.height,
                scale,
            ));
        }
        if let Some(tooltip) = &self.tooltip {
            rects.push(panel_rect(
                tooltip.x,
                tooltip.y,
                tooltip.width,
                tooltip.height,
                scale,
            ));
        }
        let _ = hsk_win::set_gpui_window_hit_rects(WINDOW_TITLE, &rects);
    }

    fn submenu_top(&self, index: usize, sub_h: f32) -> f32 {
        let (_, logical_h, _, _) = self.window_size();
        let raw = SHADOW + Self::submenu_offset(&self.items, index);
        let max_top = (logical_h - SHADOW - sub_h).max(SHADOW);
        raw.min(max_top).max(SHADOW)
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
                view.tooltip = None;
                view.apply_hit_region();
                cx.notify();
            });
        })
        .detach();
    }

    fn schedule_submenu_close(&mut self, cx: &mut Context<Self>) {
        if self.identity.is_some() {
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
                if view.submenu_token != token || view.submenu_hovered || view.identity.is_some() {
                    return;
                }
                if view.open_submenu.take().is_some() {
                    view.apply_hit_region();
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn hide_tooltip(&mut self) {
        let _ = self.bump_tooltip();
        if self.tooltip.take().is_some() {
            self.apply_hit_region();
        }
    }

    fn schedule_tooltip(&mut self, text: String, x: f32, y: f32, cx: &mut Context<Self>) {
        let token = self.bump_tooltip();
        self.tooltip = None;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(TOOLTIP_DELAY_MS))
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.tooltip_token != token {
                    return;
                }
                let width = (text.chars().count() as f32 * 6.6 + 16.).clamp(80., 420.);
                let x = if x - width >= 4. { x - width } else { x };
                view.tooltip = Some(Tooltip {
                    x,
                    y,
                    width,
                    height: 24.,
                    text,
                });
                view.apply_hit_region();
                cx.notify();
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

    fn open_identity(&mut self, id: &str, title: &str, bold: bool, x: f32, y: f32) {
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
        let (logical_w, logical_h, _, _) = self.window_size();
        let width = entries
            .iter()
            .map(|entry| entry.label.chars().count() as f32 * 7.6 + 52.)
            .fold(220., f32::max)
            .min((logical_w - 8.).max(220.));
        let height = PAD * 2. + entries.len() as f32 * ROW_H;
        let x = if x + width > logical_w - 4. {
            (logical_w - width - 4.).max(4.)
        } else {
            x.max(4.)
        };
        let y = y.min((logical_h - height - 4.).max(4.)).max(4.);
        self.identity = Some(IdentityMenu {
            x,
            y,
            width,
            height,
            entries,
            icon: raster_emoji("📋"),
        });
        self.tooltip = None;
        self.apply_hit_region();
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

    fn icon_key(item: &MenuItem) -> String {
        if !item.icon_path.is_empty() {
            item.icon_path.clone()
        } else if !item.icon_emoji.is_empty() {
            format!("emoji:{}", item.icon_emoji)
        } else {
            String::new()
        }
    }

    fn icon_el(&self, item: &MenuItem) -> AnyElement {
        let key = Self::icon_key(item);
        if let Some(image) = self.icons.get(&key) {
            return img(image.clone())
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
        let mut col = div()
            .id(SharedString::from(format!("{prefix}-scroll")))
            .w_full()
            .max_h(px(max_h))
            .overflow_y_scroll()
            .p(px(PAD))
            .flex()
            .flex_col();
        for (index, item) in items.iter().enumerate() {
            if item.separator {
                col = col.child(Self::separator(palette));
                continue;
            }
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
            let leaf_title = item.title.clone();
            let leaf_bold = item.bold;
            let leaf_cli = item.cli;
            let row_top = if main {
                SHADOW + Self::submenu_offset(&self.items, index)
            } else {
                let open = self.open_submenu.unwrap_or(0);
                let sub_h = self
                    .open_submenu
                    .and_then(|ix| self.items.get(ix))
                    .map(|parent| Self::panel_size(&parent.children, false).1)
                    .unwrap_or(0.);
                self.submenu_top(open, sub_h) + Self::submenu_offset(items, index)
            };
            let (_, _, main_w, _) = self.window_size();
            let tip_x = if main {
                (self.main_left() - 8.).max(4.)
            } else {
                (self.submenu_left(main_w) - 8.).max(4.)
            };
            col = col.child(self.row(
                SharedString::from(format!("{prefix}-{index}")),
                item,
                is_submenu,
                hovered,
                palette,
                cx,
                move |this, hovered, cx| {
                    if hovered {
                        this.hide_tooltip();
                        if main {
                            this.submenu_hovered = false;
                            if is_submenu {
                                this.schedule_submenu_open(index, cx);
                            } else {
                                this.schedule_submenu_close(cx);
                                if leaf_cli {
                                    if let Some(text) = this.cli_tooltip_text(&hover_id) {
                                        this.schedule_tooltip(text, tip_x, row_top, cx);
                                    }
                                }
                            }
                        } else if leaf_cli {
                            if let Some(text) = this.cli_tooltip_text(&hover_id) {
                                this.schedule_tooltip(text, tip_x, row_top, cx);
                            }
                        }
                        cx.notify();
                    } else {
                        this.hide_tooltip();
                        cx.notify();
                    }
                },
                move |this, window, cx| {
                    this.identity = None;
                    if is_submenu {
                        this.pending_submenu = None;
                        this.open_submenu = Some(index);
                        this.apply_hit_region();
                        cx.notify();
                    } else if !click_id.is_empty() {
                        this.activate_leaf(click_id.clone(), window, cx);
                    }
                },
                move |this, position, cx| {
                    if is_submenu || middle_id.is_empty() || middle_id == "OnExit" {
                        return;
                    }
                    let x: f32 = position.x.into();
                    let y: f32 = position.y.into();
                    this.open_identity(&middle_id, &leaf_title, leaf_bold, x, y);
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
            .bg(palette.bg)
            .border_1()
            .border_color(palette.stroke)
            .rounded(px(8.))
            .overflow_hidden()
            .shadow_lg()
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                if main {
                    if !*hovered && !this.submenu_hovered {
                        this.schedule_submenu_close(cx);
                    }
                    return;
                }
                this.submenu_hovered = *hovered;
                if *hovered {
                    this.pending_submenu = None;
                    let _ = this.bump_submenu();
                } else {
                    this.schedule_submenu_close(cx);
                }
                cx.notify();
            }))
            .child(col)
            .into_any_element()
    }
}

impl Render for TrayMenuView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.placed {
            self.place(window);
        }
        let palette = self.palette();
        let (width, height, main_w, main_h) = self.window_size();
        let main_left = self.main_left();
        let submenu = self.open_submenu.and_then(|index| {
            self.items.get(index).map(|item| {
                let (sub_w, sub_h) = Self::panel_size(&item.children, false);
                (
                    item.children.clone(),
                    sub_w,
                    sub_h,
                    self.submenu_left(main_w),
                    self.submenu_top(index, sub_h),
                )
            })
        });
        let identity = self.identity.as_ref().map(|menu| {
            (
                menu.x,
                menu.y,
                menu.width,
                menu.entries.clone(),
                menu.icon.clone(),
            )
        });
        let tooltip = self
            .tooltip
            .as_ref()
            .map(|tip| (tip.x, tip.y, tip.width, tip.text.clone()));
        div()
            .id("tray-menu-root")
            .track_focus(&self.focus)
            .size_full()
            .bg(transparent_black())
            .font_family(crate::fonts::MENU_FONT_FAMILY)
            .text_color(palette.text)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    if this.identity.take().is_some() {
                        this.apply_hit_region();
                        cx.notify();
                    } else {
                        window.remove_window();
                    }
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.identity.take().is_some() {
                        this.apply_hit_region();
                        cx.notify();
                    }
                }),
            )
            .child(
                div()
                    .w(px(width))
                    .h(px(height))
                    .relative()
                    .child(
                        div()
                            .absolute()
                            .left(px(main_left))
                            .top(px(SHADOW))
                            .child(self.panel(
                                &self.items,
                                main_w,
                                main_h,
                                palette,
                                "main",
                                true,
                                cx,
                            )),
                    )
                    .when_some(submenu, |el, (children, sub_w, sub_h, left, top)| {
                        el.child(
                            div().absolute().left(px(left)).top(px(top)).child(
                                self.panel(&children, sub_w, sub_h, palette, "sub", false, cx),
                            ),
                        )
                    })
                    .when_some(identity, |el, (x, y, menu_w, entries, icon)| {
                        el.child(identity_panel(x, y, menu_w, entries, icon, palette, cx))
                    })
                    .when_some(tooltip, |el, (x, y, tip_w, text)| {
                        el.child(
                            div()
                                .absolute()
                                .left(px(x))
                                .top(px(y))
                                .w(px(tip_w))
                                .h(px(24.))
                                .px(px(8.))
                                .flex()
                                .items_center()
                                .bg(palette.bg)
                                .border_1()
                                .border_color(palette.stroke)
                                .rounded(px(4.))
                                .shadow_md()
                                .text_size(px(12.))
                                .text_color(palette.text)
                                .child(text),
                        )
                    }),
            )
    }
}

fn identity_panel(
    x: f32,
    y: f32,
    width: f32,
    entries: Vec<IdentityEntry>,
    icon: Option<Arc<RenderImage>>,
    palette: Palette,
    cx: &mut Context<TrayMenuView>,
) -> AnyElement {
    let mut col = div().w_full().p(px(PAD)).flex().flex_col();
    for (index, entry) in entries.into_iter().enumerate() {
        let value = entry.value;
        col = col.child(
            div()
                .id(SharedString::from(format!("identity-{index}")))
                .h(px(ROW_H))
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
                        this.apply_hit_region();
                        cx.notify();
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
        .bg(palette.bg)
        .border_1()
        .border_color(palette.stroke)
        .rounded(px(8.))
        .shadow_lg()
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

fn panel_rect(x: f32, y: f32, w: f32, h: f32, scale: f32) -> (i32, i32, i32, i32) {
    let pad = 8.;
    let left = ((x - pad) * scale).floor() as i32;
    let top = ((y - pad) * scale).floor() as i32;
    let right = ((x + w + pad) * scale).ceil() as i32;
    let bottom = ((y + h + pad) * scale).ceil() as i32;
    (left.max(0), top.max(0), right, bottom)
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

fn raster_tree(items: &[MenuItem], icons: &mut HashMap<String, Arc<RenderImage>>) {
    for item in items {
        raster_item(item, icons);
        if !item.children.is_empty() {
            raster_tree(&item.children, icons);
        }
    }
}

fn raster_item(item: &MenuItem, icons: &mut HashMap<String, Arc<RenderImage>>) {
    let key = TrayMenuView::icon_key(item);
    if key.is_empty() || icons.contains_key(&key) {
        return;
    }
    if !item.icon_path.is_empty() {
        if let Some(image) = raster_svg(&item.icon_path) {
            icons.insert(key, image);
        }
        return;
    }
    if let Some(image) = raster_emoji(&item.icon_emoji) {
        icons.insert(key, image);
    }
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
    close_tray_menu(cx);
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return;
    };
    let dark = globals.dark();
    let catalog = globals.catalog();
    let items = crate::native_catalog::tray_menu(&catalog);
    let exit = exit_item(&globals.project_root());
    let (main_w, main_h) = TrayMenuView::panel_size(&items, true);
    let bounds = Bounds::new(
        point(px(cursor_x as f32), px((cursor_y as f32 - main_h).max(0.))),
        size(px(main_w + SHADOW * 2.), px(main_h + SHADOW * 2.)),
    );
    let open = gpui_kit::open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(WINDOW_TITLE.into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            focus: true,
            show: true,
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
                TrayMenuView::new(items, exit, catalog, dark, cursor_x, cursor_y, window, cx)
            });
            let focus = view.read(cx).focus.clone();
            window.focus(&focus, cx);
            view
        },
    );
    cx.spawn(async move |cx| {
        if let Ok((handle, _)) = open.await {
            let _ = cx.update(|cx| {
                if let Some(globals) = cx.try_global::<crate::AppGlobals>() {
                    *globals.tray_menu_window.lock() = Some(handle);
                }
                let _ = hsk_win::activate_gpui_window(WINDOW_TITLE);
            });
        }
    })
    .detach();
}
```

## Сборка

Из каталога `rust/`:

```text
cargo build -p hsk-app --offline --bin hsk_tray
```

Перед пересборкой останови `hsk_tray.exe`: запущенный процесс держит файл. Python Qt-трей этого репозитория может работать рядом; открывай именно Rust-меню.
