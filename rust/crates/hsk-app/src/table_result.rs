//! Result window for recognized tables: colored grid, copy for Excel, save workbook.

use std::path::PathBuf;

use crate::identity_menu::{div, h_flex, v_flex};
use crate::image_table::{self, Align, Placed, Table};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::*;

/// Average width of a character of the grid text.
const CHAR_WIDTH: f32 = 7.6;
const LINE_HEIGHT: f32 = 20.;
const CELL_PADDING: f32 = 8.;
const TITLE_HEIGHT: f32 = 30.;

struct TableView {
    title: String,
    tables: Vec<Table>,
    folder: PathBuf,
    save_name: String,
    focus: FocusHandle,
}

impl Render for TableView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl TableView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let grids: Vec<_> = self.tables.iter().map(table_grid).collect();
        let folder = self.folder.clone();
        v_flex()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(crate::text_result::close_on_escape)
            .bg(crate::dialog_chrome::fill(cx))
            .child(crate::dialog_chrome::title_bar(
                self.title.clone(),
                window,
                cx,
            ))
            .child(
                div().flex_1().min_h_0().px_3().pt_3().child(
                    div()
                        .id("table-result-scroll")
                        .size_full()
                        .overflow_scroll()
                        .child(v_flex().items_start().gap_4().children(grids)),
                ),
            )
            .child(
                h_flex()
                    .flex_shrink_0()
                    .gap_2()
                    .justify_end()
                    .p_3()
                    .child(
                        Button::new("table-copy")
                            .icon(LucideIcon::ClipboardCopy)
                            .label("Copy")
                            .tooltip("Copy for Excel")
                            .on_click(cx.listener(|this, _, _, cx| {
                                copy_tables(cx, &this.tables);
                                crate::toast::show(cx, "Copied to Clipboard", 1600, true);
                            })),
                    )
                    .child(
                        Button::new("table-save")
                            .icon(LucideIcon::Save)
                            .label("Save Excel")
                            .tooltip("Save Excel")
                            .on_click(cx.listener(|this, _, _, cx| {
                                save_workbook(
                                    cx,
                                    this.tables.clone(),
                                    this.folder.clone(),
                                    this.save_name.clone(),
                                );
                            })),
                    )
                    .child(
                        Button::new("table-folder")
                            .icon(LucideIcon::FolderOpen)
                            .label("Open folder")
                            .tooltip("Open folder")
                            .on_click(move |_, _, _| {
                                let _ = harrix_rslib::file::open_file_or_folder(&folder);
                            }),
                    )
                    .child(
                        Button::new("table-ok")
                            .primary()
                            .icon(LucideIcon::CircleCheck)
                            .label("OK")
                            .on_click(|_, window, _| window.remove_window()),
                    ),
            )
            .into_any_element()
    }
}

/// Table at its natural size. Merged cells need exact places, so nothing is flexible.
fn table_grid(table: &Table) -> AnyElement {
    let layout = image_table::layout(table);
    let widths: Vec<f32> = layout
        .widths
        .iter()
        .map(|width| (*width as f32 * CHAR_WIDTH).round() + CELL_PADDING * 2.)
        .collect();
    let mut heights = vec![LINE_HEIGHT + CELL_PADDING; layout.rows];
    for item in &layout.cells {
        let width: f32 = widths[item.column..item.column + item.colspan].iter().sum();
        let rows = &mut heights[item.row..item.row + item.rowspan];
        let missing = text_lines(&item.cell.text, width - CELL_PADDING * 2.) as f32 * LINE_HEIGHT
            + CELL_PADDING
            - rows.iter().sum::<f32>();
        if missing > 0. {
            rows[item.rowspan - 1] += missing;
        }
    }
    let top = if table.title.is_empty() {
        0.
    } else {
        TITLE_HEIGHT
    };
    let width: f32 = widths.iter().sum::<f32>() + 1.;
    let height = top + heights.iter().sum::<f32>() + 1.;
    let mut grid = div()
        .relative()
        .flex_shrink_0()
        .w(px(width))
        .h(px(height))
        .text_sm();
    if !table.title.is_empty() {
        grid = grid.child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .whitespace_nowrap()
                .font_weight(FontWeight::BOLD)
                .child(table.title.clone()),
        );
    }
    for item in &layout.cells {
        let left = widths[..item.column].iter().sum::<f32>();
        let y = top + heights[..item.row].iter().sum::<f32>();
        let size = size(
            px(widths[item.column..item.column + item.colspan]
                .iter()
                .sum::<f32>()
                + 1.),
            px(heights[item.row..item.row + item.rowspan]
                .iter()
                .sum::<f32>()
                + 1.),
        );
        grid = grid.child(grid_cell(item, point(px(left), px(y)), size));
    }
    grid.into_any_element()
}

fn grid_cell(item: &Placed, at: Point<Pixels>, size: Size<Pixels>) -> impl IntoElement {
    let cell = &item.cell;
    let fill = cell.fill.as_deref().and_then(hex).unwrap_or(0xFF_FF_FF);
    // Black or white, whichever is readable on the fill, also in the dark theme.
    let ink = cell.color.as_deref().and_then(hex).unwrap_or({
        let (r, g, b) = (fill >> 16, fill >> 8 & 0xFF, fill & 0xFF);
        if r * 3 + g * 6 + b > 1280 {
            0x1A_1A_1A
        } else {
            0xFF_FF_FF
        }
    });
    let text = div().w_full().min_w_0().child(cell.text.clone());
    div()
        .absolute()
        .left(at.x)
        .top(at.y)
        .w(size.width)
        .h(size.height)
        .overflow_hidden()
        .flex()
        .items_center()
        .px(px(CELL_PADDING))
        .border_1()
        .border_color(rgb(0xB0_B0_B0))
        .bg(rgb(fill))
        .text_color(rgb(ink))
        .line_height(px(LINE_HEIGHT))
        .font_weight(if cell.bold {
            FontWeight::BOLD
        } else {
            FontWeight::NORMAL
        })
        .child(match cell.align {
            Align::Left => text,
            Align::Center => text.text_center(),
            Align::Right => text.text_right(),
        })
}

/// Lines of `text` after wrapping by words in `width` pixels.
fn text_lines(text: &str, width: f32) -> usize {
    let limit = (width / CHAR_WIDTH).max(1.) as usize;
    let mut count = 0;
    for line in text.split('\n') {
        let mut used = 0;
        count += 1;
        for word in line.split_whitespace() {
            let length = word.chars().count();
            if used > 0 && used + 1 + length > limit {
                count += 1;
                used = 0;
            }
            used += length + usize::from(used > 0);
            count += used.saturating_sub(1) / limit;
            used = if used > limit { used % limit } else { used };
        }
    }
    count
}

fn hex(color: &str) -> Option<u32> {
    u32::from_str_radix(color.trim_start_matches('#'), 16).ok()
}

/// Put the tables on the clipboard as HTML for Excel and as plain text.
pub fn copy_tables(cx: &mut App, tables: &[Table]) {
    crate::clipboard_image::write_html(
        cx,
        &image_table::tables_html(tables),
        &image_table::tables_tsv(tables),
    );
}

fn save_workbook(cx: &mut App, tables: Vec<Table>, folder: PathBuf, name: String) {
    let owner =
        hsk_win::window_vis::dialog_owner_hwnd().or_else(hsk_win::window_vis::modal_dialog_hwnd);
    cx.spawn(async move |cx| {
        let outcome = cx
            .background_executor()
            .spawn(async move {
                let request = hsk_win::save_dialog::SaveRequest {
                    owner,
                    title: "Save Excel",
                    folder: Some(&folder),
                    name: &name,
                    filters: &[("Excel (*.xlsx)", "*.xlsx")],
                    selected: 0,
                };
                let (mut path, _) = hsk_win::save_dialog::ask_save_path(&request)?;
                if path.extension().is_none() {
                    path.set_extension("xlsx");
                }
                Some(image_table::write_workbook(&path, &tables).map(|()| path))
            })
            .await;
        let _ = cx.update(|cx| match outcome {
            None => {}
            Some(Ok(path)) => {
                crate::console::print_note(&format!("💾 Saved Excel: {}", path.display()));
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                crate::toast::show(cx, &format!("Saved: {name}"), 1800, true);
            }
            Some(Err(err)) => {
                crate::toast::show(cx, &format!("Failed to save Excel: {err:#}"), 4000, false);
            }
        });
    })
    .detach();
}

/// Show recognized tables in a grid window.
pub fn show_tables(
    cx: &mut App,
    dark: bool,
    title: &str,
    tables: Vec<Table>,
    folder: PathBuf,
    save_name: String,
) {
    let title = title.to_string();
    let bounds = Bounds::centered(None, size(px(1024.), px(768.)), cx);
    let window_title = title.clone();
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::window_options(bounds, window_title.clone()),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, &window_title);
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
            let focus = cx.focus_handle();
            focus.focus(window, cx);
            cx.new(|_| TableView {
                title,
                tables,
                folder,
                save_name,
                focus,
            })
        },
    );
}

#[cfg(test)]
mod tests {
    use super::{text_lines, CHAR_WIDTH};
    use core::prelude::v1::test;

    #[test]
    fn long_text_takes_more_lines() {
        let width = CHAR_WIDTH * 10.;
        assert_eq!(text_lines("", width), 1);
        assert_eq!(text_lines("one two", width), 1);
        assert_eq!(text_lines("one two three", width), 2);
        assert_eq!(text_lines("a\nb", width), 2);
        assert_eq!(text_lines("aaaaaaaaaaaaaaaaaaaaaaaaa", width), 3);
    }
}
