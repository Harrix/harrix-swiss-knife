//! Action usage stats window — Python `OnShowActionUsageStats` table parity.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::catalog::CatalogItem;
use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::TitleBar;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use image::{Frame, RgbaImage};
use serde_json::Value;
use smallvec::SmallVec;

const WINDOW_TITLE: &str = "Action usage stats - Harrix Swiss Knife";
const ICON_PX: f32 = 18.;
const ICON_RASTER_PX: u32 = 36;
const ICON_COLOR_LIGHT: &str = "#111111";
const ICON_COLOR_DARK: &str = "#e8eaed";
const ROW_H: f32 = 28.;
const COL_COUNT: usize = 0;
const COL_ACTION: usize = 1;
const COL_CATEGORY: usize = 2;
const COL_GUI: usize = 3;
const COL_CLI: usize = 4;
const COL_LAST: usize = 5;
const COLS: usize = 6;
const HEADERS: [&str; COLS] = ["Count", "Action", "Category", "GUI", "CLI", "Last used"];
const COUNT_W: f32 = 72.;
const CATEGORY_W: f32 = 160.;
const GUI_W: f32 = 64.;
const CLI_W: f32 = 64.;
const LAST_W: f32 = 168.;

#[derive(Clone, Copy, PartialEq, Eq)]
enum UsageSort {
    Count,
    Action,
    Category,
    Gui,
    Cli,
    LastUsed,
}

impl UsageSort {
    fn from_column(column: usize) -> Self {
        match column {
            COL_ACTION => Self::Action,
            COL_CATEGORY => Self::Category,
            COL_GUI => Self::Gui,
            COL_CLI => Self::Cli,
            COL_LAST => Self::LastUsed,
            _ => Self::Count,
        }
    }

    fn column(self) -> usize {
        match self {
            Self::Count => COL_COUNT,
            Self::Action => COL_ACTION,
            Self::Category => COL_CATEGORY,
            Self::Gui => COL_GUI,
            Self::Cli => COL_CLI,
            Self::LastUsed => COL_LAST,
        }
    }

    fn numeric(self) -> bool {
        matches!(self, Self::Count | Self::Gui | Self::Cli)
    }
}

#[derive(Clone)]
struct UsageRow {
    id: String,
    class_name: String,
    title: String,
    category: String,
    icon: String,
    icon_svg: String,
    count: i64,
    gui: i64,
    cli: i64,
    last: String,
}

struct UsageView {
    rows: Vec<UsageRow>,
    summary: String,
    dark: bool,
    sort: UsageSort,
    sort_ascending: bool,
    current_row: usize,
    current_col: usize,
    anchor_row: usize,
    anchor_col: usize,
    selected: HashSet<(usize, usize)>,
    icons: HashMap<String, Arc<RenderImage>>,
    list_scroll: ScrollHandle,
    scroll_pending: bool,
    focus: FocusHandle,
    focus_pending: bool,
}

/// Open the usage table, optionally selecting `select_class`.
pub fn open(cx: &mut App, root: &Path, dark: bool, select_class: Option<&str>) {
    let catalog = cx
        .try_global::<crate::AppGlobals>()
        .map(crate::AppGlobals::catalog)
        .unwrap_or_default();
    let usage = load_usage(root);
    let mut rows = Vec::new();
    let mut seen = HashSet::new();
    let mut used = 0usize;
    let mut total = 0i64;
    for item in catalog.items {
        let class_name = if item.identity_class.is_empty() {
            item.id.clone()
        } else {
            item.identity_class.clone()
        };
        if !seen.insert(class_name.clone()) {
            continue;
        }
        let row = row_from_item(&item, &class_name, &usage);
        total += row.count;
        if row.count > 0 {
            used += 1;
        }
        rows.push(row);
    }
    if seen.insert("OnExit".into()) {
        let row = exit_row(root, &usage);
        total += row.count;
        if row.count > 0 {
            used += 1;
        }
        rows.push(row);
    }
    rows.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    let unused = rows.len().saturating_sub(used);
    let summary = format!(
        "Actions: {} · Unused: {unused} · Used: {used} · Total calls: {total}",
        rows.len()
    );
    let icons = raster_icons(&rows, dark);
    let selected_row = select_class
        .and_then(|class_name| rows.iter().position(|row| row.class_name == class_name))
        .unwrap_or(0);
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(crate::window_placement::app_window_bounds(cx));
    options.window_min_size = Some(size(px(900.), px(520.)));
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(WINDOW_TITLE.into());
    }
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::make_modal(crate::dialog_chrome::with_title(options, WINDOW_TITLE)),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, WINDOW_TITLE);
            Theme::change(
                if dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                },
                None,
                cx,
            );
            crate::fonts::apply_ui_font(cx);
            cx.new(|cx| {
                let mut selected = HashSet::new();
                for col in 0..COLS {
                    selected.insert((selected_row, col));
                }
                let mut view = UsageView {
                    rows,
                    summary,
                    dark,
                    sort: UsageSort::Count,
                    sort_ascending: false,
                    current_row: selected_row,
                    current_col: COL_ACTION,
                    anchor_row: selected_row,
                    anchor_col: COL_COUNT,
                    selected,
                    icons,
                    list_scroll: ScrollHandle::new(),
                    scroll_pending: true,
                    focus: cx.focus_handle(),
                    focus_pending: true,
                };
                view.apply_sort();
                view
            })
        },
    );
}

fn load_usage(root: &Path) -> Value {
    std::fs::read_to_string(root.join("config").join("action_usage.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .unwrap_or(Value::Null)
}

fn usage_i64(entry: Option<&Value>, key: &str) -> i64 {
    entry
        .and_then(|value| value.get(key))
        .and_then(Value::as_i64)
        .unwrap_or(0)
}

fn usage_stamp(entry: Option<&Value>) -> String {
    entry
        .and_then(|value| value.get("last_used"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn row_from_item(item: &CatalogItem, class_name: &str, usage: &Value) -> UsageRow {
    let entry = usage.get(class_name);
    UsageRow {
        id: item.id.clone(),
        class_name: class_name.to_string(),
        title: item.plain_title().to_string(),
        category: item.group.clone(),
        icon: item.icon.clone(),
        icon_svg: item.icon_svg.clone(),
        count: usage_i64(entry, "count"),
        gui: usage_i64(entry, "gui"),
        cli: usage_i64(entry, "cli"),
        last: usage_stamp(entry),
    }
}

fn exit_row(root: &Path, usage: &Value) -> UsageRow {
    let svg = root
        .join("src")
        .join("harrix_swiss_knife")
        .join("assets")
        .join("actions")
        .join("symbol__not.svg");
    let entry = usage.get("OnExit");
    UsageRow {
        id: "OnExit".into(),
        class_name: "OnExit".into(),
        title: "Exit".into(),
        category: String::new(),
        icon: "×".into(),
        icon_svg: if svg.is_file() {
            svg.display().to_string()
        } else {
            String::new()
        },
        count: usage_i64(entry, "count"),
        gui: usage_i64(entry, "gui"),
        cli: usage_i64(entry, "cli"),
        last: usage_stamp(entry),
    }
}

fn format_last_used(value: &str) -> String {
    if value.is_empty() {
        return "—".into();
    }
    if value.len() >= 19 && value.as_bytes().get(10) == Some(&b'T') {
        format!("{} {}", &value[..10], &value[11..19])
    } else {
        value.replace('T', " ")
    }
}

fn raster_icons(rows: &[UsageRow], dark: bool) -> HashMap<String, Arc<RenderImage>> {
    let mut icons = HashMap::new();
    for row in rows {
        if row.icon_svg.is_empty() || icons.contains_key(&row.icon_svg) {
            continue;
        }
        if let Some(image) = raster_svg_icon(&row.icon_svg, dark) {
            icons.insert(row.icon_svg.clone(), image);
        }
    }
    icons
}

fn raster_svg_icon(path: &str, dark: bool) -> Option<Arc<RenderImage>> {
    let data = std::fs::read(path).ok()?;
    let color = if dark {
        ICON_COLOR_DARK
    } else {
        ICON_COLOR_LIGHT
    };
    let (w, h, rgba) = hsk_win::svg_bytes_to_rgba_scaled_color(&data, ICON_RASTER_PX, 1.0, color)?;
    rgba_to_render_image(w, h, rgba)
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

fn hexa(hex: u32, a: f32) -> Hsla {
    let mut c = rgb(hex);
    c.a = a;
    c.into()
}

impl UsageView {
    fn apply_sort(&mut self) {
        let selected_class = self
            .rows
            .get(self.current_row)
            .map(|row| row.class_name.clone());
        let ascending = self.sort_ascending;
        self.rows.sort_by(|a, b| {
            let primary = match self.sort {
                UsageSort::Count => a.count.cmp(&b.count),
                UsageSort::Action => a.title.to_lowercase().cmp(&b.title.to_lowercase()),
                UsageSort::Category => a.category.to_lowercase().cmp(&b.category.to_lowercase()),
                UsageSort::Gui => a.gui.cmp(&b.gui),
                UsageSort::Cli => a.cli.cmp(&b.cli),
                UsageSort::LastUsed => a.last.cmp(&b.last),
            };
            let ordered = if ascending {
                primary
            } else {
                primary.reverse()
            };
            ordered.then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
        });
        if let Some(class_name) = selected_class {
            if let Some(index) = self
                .rows
                .iter()
                .position(|row| row.class_name == class_name)
            {
                self.current_row = index;
                self.anchor_row = index;
                self.selected = self.selected.iter().map(|(_, col)| (index, *col)).collect();
            }
        }
    }

    fn set_sort(&mut self, column: usize, cx: &mut Context<Self>) {
        let sort = UsageSort::from_column(column);
        if self.sort == sort {
            self.sort_ascending = !self.sort_ascending;
        } else {
            self.sort = sort;
            // Numeric columns start descending; text/date start ascending.
            self.sort_ascending = !sort.numeric();
        }
        self.apply_sort();
        cx.notify();
    }

    fn cell_text(&self, row: &UsageRow, col: usize) -> String {
        match col {
            COL_COUNT => row.count.to_string(),
            COL_ACTION => row.title.clone(),
            COL_CATEGORY => row.category.clone(),
            COL_GUI => row.gui.to_string(),
            COL_CLI => row.cli.to_string(),
            _ => format_last_used(&row.last),
        }
    }

    fn select_cell(&mut self, row: usize, col: usize, modifiers: Modifiers) {
        if row >= self.rows.len() || col >= COLS {
            return;
        }
        self.current_row = row;
        self.current_col = col;
        if modifiers.shift {
            self.selected.clear();
            let r0 = self.anchor_row.min(row);
            let r1 = self.anchor_row.max(row);
            let c0 = self.anchor_col.min(col);
            let c1 = self.anchor_col.max(col);
            for r in r0..=r1 {
                for c in c0..=c1 {
                    self.selected.insert((r, c));
                }
            }
            return;
        }
        if modifiers.control {
            if !self.selected.insert((row, col)) {
                self.selected.remove(&(row, col));
            }
            self.anchor_row = row;
            self.anchor_col = col;
            return;
        }
        self.selected.clear();
        self.selected.insert((row, col));
        self.anchor_row = row;
        self.anchor_col = col;
    }

    fn select_row(&mut self, row: usize) {
        if row >= self.rows.len() {
            return;
        }
        self.current_row = row;
        self.anchor_row = row;
        self.anchor_col = COL_COUNT;
        self.current_col = COL_ACTION;
        self.selected.clear();
        for col in 0..COLS {
            self.selected.insert((row, col));
        }
    }

    fn copy_selection(&self, cx: &mut Context<Self>) {
        if self.selected.is_empty() {
            return;
        }
        let mut indexes: Vec<(usize, usize)> = self.selected.iter().copied().collect();
        indexes.sort_unstable();
        let mut rows_data: HashMap<usize, HashMap<usize, String>> = HashMap::new();
        for (row, col) in indexes {
            let Some(item) = self.rows.get(row) else {
                continue;
            };
            rows_data
                .entry(row)
                .or_default()
                .insert(col, self.cell_text(item, col));
        }
        let mut lines = Vec::new();
        let mut row_ids: Vec<usize> = rows_data.keys().copied().collect();
        row_ids.sort_unstable();
        for row in row_ids {
            let cells = &rows_data[&row];
            let min_col = *cells.keys().min().unwrap_or(&0);
            let max_col = *cells.keys().max().unwrap_or(&0);
            let line = (min_col..=max_col)
                .map(|col| cells.get(&col).cloned().unwrap_or_default())
                .collect::<Vec<_>>()
                .join("\t");
            lines.push(line);
        }
        let text = lines.join("\n");
        if !text.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    fn run_row(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self.rows.get(row) else {
            return;
        };
        let id = item.id.clone();
        window.remove_window();
        cx.spawn(async move |_, cx| {
            let _ = cx.update(|cx| crate::run_action_id(cx, &id));
        })
        .detach();
    }

    fn save_excel(&self, cx: &mut Context<Self>) {
        let headers = HEADERS.iter().map(|label| (*label).to_string()).collect();
        let rows: Vec<Vec<String>> = self
            .rows
            .iter()
            .map(|row| (0..COLS).map(|col| self.cell_text(row, col)).collect())
            .collect();
        let start = cx
            .try_global::<crate::AppGlobals>()
            .map(|globals| globals.project_root().join("temp"))
            .unwrap_or_else(|| PathBuf::from("."));
        crate::table_export::save_with_dialog(
            cx,
            start,
            crate::table_export::suggested_name("action-usage", true),
            headers,
            rows,
            "Action usage".into(),
            |_cx, _result| {},
        );
    }

    fn action_icon(&self, row: &UsageRow) -> AnyElement {
        if let Some(raster) = self.icons.get(&row.icon_svg) {
            return img(raster.clone())
                .size(px(ICON_PX))
                .object_fit(ObjectFit::Contain)
                .into_any_element();
        }
        let fallback = if row.icon.is_empty() {
            "•"
        } else {
            row.icon.as_str()
        };
        div()
            .size(px(ICON_PX))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(14.))
            .child(fallback.to_string())
            .into_any_element()
    }

    fn header_cell(
        &self,
        column: usize,
        width: Option<f32>,
        stretch: bool,
        text: Hsla,
        border: Hsla,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.sort.column() == column;
        let mark = if !active {
            ""
        } else if self.sort_ascending {
            " ↑"
        } else {
            " ↓"
        };
        let label = format!("{}{mark}", HEADERS[column]);
        let mut cell = div()
            .id(SharedString::from(format!("usage-h-{column}")))
            .h(px(ROW_H))
            .px_2()
            .flex()
            .items_center()
            .border_b_1()
            .border_color(border)
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(text)
            .cursor_pointer()
            .when(
                column == COL_COUNT || column == COL_GUI || column == COL_CLI,
                |el| el.justify_end(),
            )
            .on_click(cx.listener(move |this, _, _, cx| this.set_sort(column, cx)))
            .child(label);
        if stretch {
            cell = cell.flex_1().min_w_0();
        } else if let Some(width) = width {
            cell = cell.w(px(width)).flex_shrink_0();
        }
        cell
    }

    fn body_cell(
        &self,
        row_ix: usize,
        col: usize,
        row: &UsageRow,
        width: Option<f32>,
        stretch: bool,
        selected: bool,
        text: Hsla,
        selection: Hsla,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut cell = div()
            .id(SharedString::from(format!("usage-c-{row_ix}-{col}")))
            .h(px(ROW_H))
            .px_2()
            .flex()
            .items_center()
            .gap_2()
            .text_sm()
            .text_color(text)
            .when(selected, |el| el.bg(selection))
            .when(col == COL_COUNT || col == COL_GUI || col == COL_CLI, |el| {
                el.justify_end()
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    this.select_cell(row_ix, col, event.modifiers);
                    cx.notify();
                }),
            );
        if col == COL_ACTION {
            cell = cell.child(self.action_icon(row)).child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(row.title.clone()),
            );
        } else {
            cell = cell.child(self.cell_text(row, col));
        }
        if stretch {
            cell = cell.flex_1().min_w_0();
        } else if let Some(width) = width {
            cell = cell.w(px(width)).flex_shrink_0();
        }
        cell
    }
}

impl Render for UsageView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl UsageView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        if self.focus_pending {
            window.focus(&self.focus, cx);
            self.focus_pending = false;
        }
        if self.scroll_pending {
            self.list_scroll.scroll_to_top_of_item(self.current_row);
            self.scroll_pending = false;
        }
        crate::caption_chrome::sync_cached_theme(&mut self.dark, cx);
        let dark = self.dark;
        let window_bg = if dark {
            hexa(0x20_20_20, 1.0)
        } else {
            hexa(0xF3_F3_F3, 1.0)
        };
        let content_bg = if dark {
            hexa(0x1A_1A_1A, 1.0)
        } else {
            hexa(0xFF_FF_FF, 1.0)
        };
        let text = if dark {
            hexa(0xFF_FF_FF, 0.94)
        } else {
            hexa(0x1A_1A_1A, 0.94)
        };
        let text_secondary = if dark {
            hexa(0xFF_FF_FF, 0.70)
        } else {
            hexa(0x5C_63_70, 1.0)
        };
        let border = if dark {
            hexa(0xFF_FF_FF, 0.08)
        } else {
            hexa(0x00_00_00, 0.07)
        };
        let selection = if dark {
            hexa(0x3A_78_BC, 0.28)
        } else {
            hexa(0xEA_F1_F8, 1.0)
        };
        let hover = if dark {
            hexa(0xFF_FF_FF, 0.06)
        } else {
            hexa(0xF3_F7_FB, 1.0)
        };
        let alt = if dark {
            hexa(0xFF_FF_FF, 0.03)
        } else {
            hexa(0xF7_F9_FB, 1.0)
        };
        let header = h_flex()
            .w_full()
            .child(self.header_cell(COL_COUNT, Some(COUNT_W), false, text_secondary, border, cx))
            .child(self.header_cell(COL_ACTION, None, true, text_secondary, border, cx))
            .child(self.header_cell(
                COL_CATEGORY,
                Some(CATEGORY_W),
                false,
                text_secondary,
                border,
                cx,
            ))
            .child(self.header_cell(COL_GUI, Some(GUI_W), false, text_secondary, border, cx))
            .child(self.header_cell(COL_CLI, Some(CLI_W), false, text_secondary, border, cx))
            .child(self.header_cell(COL_LAST, Some(LAST_W), false, text_secondary, border, cx));
        let mut list = v_flex();
        for (index, row) in self.rows.iter().enumerate() {
            let view = cx.entity();
            let run_view = view.clone();
            let copy_view = view.clone();
            let excel_view = view.clone();
            let alt_row = index % 2 == 1;
            list = list.child(
                h_flex()
                    .id(SharedString::from(format!("usage-r-{index}")))
                    .w_full()
                    .when(alt_row, |el| el.bg(alt))
                    .hover(|style| style.bg(hover))
                    .context_menu(move |menu, _, cx| {
                        crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                        menu.item(
                            PopupMenuItem::new("Run")
                                .icon(crate::app_menu::menu_icon(LucideIcon::Play))
                                .on_click({
                                    let run_view = run_view.clone();
                                    move |_, window, cx| {
                                        let _ = run_view.update(cx, |this, cx| {
                                            this.select_row(index);
                                            this.run_row(index, window, cx);
                                        });
                                    }
                                }),
                        )
                        .separator()
                        .item(
                            PopupMenuItem::new("Copy")
                                .icon(crate::app_menu::menu_icon(LucideIcon::ClipboardCopy))
                                .on_click({
                                    let copy_view = copy_view.clone();
                                    move |_, _, cx| {
                                        let _ = copy_view.update(cx, |this, cx| {
                                            if this.selected.is_empty() {
                                                this.select_row(index);
                                            }
                                            this.copy_selection(cx);
                                        });
                                    }
                                }),
                        )
                        .item(
                            PopupMenuItem::new("Save as Excel…")
                                .icon(crate::app_menu::menu_icon(LucideIcon::ChartColumn))
                                .on_click({
                                    let excel_view = excel_view.clone();
                                    move |_, _, cx| {
                                        let _ = excel_view.update(cx, |this, cx| {
                                            this.save_excel(cx);
                                        });
                                    }
                                }),
                        )
                    })
                    .child(self.body_cell(
                        index,
                        COL_COUNT,
                        row,
                        Some(COUNT_W),
                        false,
                        self.selected.contains(&(index, COL_COUNT)),
                        text,
                        selection,
                        cx,
                    ))
                    .child(self.body_cell(
                        index,
                        COL_ACTION,
                        row,
                        None,
                        true,
                        self.selected.contains(&(index, COL_ACTION)),
                        text,
                        selection,
                        cx,
                    ))
                    .child(self.body_cell(
                        index,
                        COL_CATEGORY,
                        row,
                        Some(CATEGORY_W),
                        false,
                        self.selected.contains(&(index, COL_CATEGORY)),
                        text,
                        selection,
                        cx,
                    ))
                    .child(self.body_cell(
                        index,
                        COL_GUI,
                        row,
                        Some(GUI_W),
                        false,
                        self.selected.contains(&(index, COL_GUI)),
                        text,
                        selection,
                        cx,
                    ))
                    .child(self.body_cell(
                        index,
                        COL_CLI,
                        row,
                        Some(CLI_W),
                        false,
                        self.selected.contains(&(index, COL_CLI)),
                        text,
                        selection,
                        cx,
                    ))
                    .child(self.body_cell(
                        index,
                        COL_LAST,
                        row,
                        Some(LAST_W),
                        false,
                        self.selected.contains(&(index, COL_LAST)),
                        text,
                        selection,
                        cx,
                    )),
            );
        }
        v_flex()
            .size_full()
            .bg(crate::caption_chrome::window_fill(dark, window_bg))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                if key == "c" && event.keystroke.modifiers.control {
                    this.copy_selection(cx);
                    cx.stop_propagation();
                    return;
                }
                if key == "escape" {
                    window.remove_window();
                    return;
                }
                if key == "up" && this.current_row > 0 {
                    this.select_row(this.current_row - 1);
                    this.list_scroll.scroll_to_top_of_item(this.current_row);
                    cx.notify();
                    cx.stop_propagation();
                } else if key == "down" && this.current_row + 1 < this.rows.len() {
                    this.select_row(this.current_row + 1);
                    this.list_scroll.scroll_to_top_of_item(this.current_row);
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            .child({
                let content_w = (f32::from(window.viewport_size().width)
                    - crate::caption_chrome::TITLEBAR_CONTROLS_W)
                    .max(200.);
                crate::caption_chrome::caption_title_bar()
                    .h(px(crate::caption_chrome::CAPTION_ROW_PX))
                    .child(
                        h_flex()
                            .h_full()
                            .w(px(content_w))
                            .items_center()
                            .child(div().flex_1().min_w_0().child(
                                crate::caption_chrome::caption_icon_title(
                                    crate::caption_chrome::app_caption_icon_path(cx),
                                    WINDOW_TITLE,
                                    WINDOW_TITLE,
                                    text,
                                    window,
                                ),
                            ))
                            .child(crate::caption_chrome::caption_theme_toggle(
                                "usage-theme",
                                "usage-theme-btn",
                                dark,
                                text,
                                cx.listener(|this, _, _, cx| {
                                    crate::caption_chrome::toggle_cached_theme(&mut this.dark, cx);
                                    cx.notify();
                                }),
                            )),
                    )
            })
            .child(
                div()
                    .px_3()
                    .py_2()
                    .text_sm()
                    .text_color(text)
                    .child(self.summary.clone()),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .mx_3()
                    .bg(content_bg)
                    .border_1()
                    .border_color(border)
                    .child(header)
                    .child(crate::scroll_pane::vertical(
                        "usage-table-body",
                        &self.list_scroll,
                        list,
                    )),
            )
            .child(
                h_flex()
                    .p_3()
                    .gap_2()
                    .child(
                        Button::new("usage-excel")
                            .icon(LucideIcon::ChartColumn)
                            .label("Save as Excel…")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.save_excel(cx);
                            })),
                    )
                    .child(div().flex_1())
                    .child(
                        Button::new("usage-close")
                            .icon(LucideIcon::X)
                            .label("Close")
                            .on_click(|_, window, _| window.remove_window()),
                    ),
            )
    }
}
