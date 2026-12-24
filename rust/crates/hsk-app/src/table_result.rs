//! Result window for recognized tables: grid, copy for Excel, save workbook.

use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// One extracted table. The first row is the header when there are at least two rows.
#[derive(Clone, Debug)]
pub struct ResultTable {
    pub rows: Vec<Vec<String>>,
}

struct TableView {
    title: String,
    tables: Vec<ResultTable>,
    status: String,
    dark: bool,
    folder: Option<std::path::PathBuf>,
    save_name: String,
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
        let tsv = tables_tsv(&self.tables);
        let dark = self.dark;
        let ink = if dark {
            rgb(0xF3_F3_F3)
        } else {
            rgb(0x1A_1A_1A)
        };
        let mut body = v_flex().gap_3().p_3();
        for (table_index, table) in self.tables.iter().enumerate() {
            let (headers, rows) = split_header(table);
            let mut grid = v_flex()
                .border_1()
                .border_color(if dark {
                    rgb(0x3A_3A_3A)
                } else {
                    rgb(0xDB_DB_DB)
                })
                .rounded_md()
                .overflow_hidden();
            grid = grid.child(header_row(&headers, dark));
            for (row_index, row) in rows.iter().enumerate() {
                let mut cells: Vec<AnyElement> = Vec::new();
                for cell in row {
                    cells.push(
                        div()
                            .flex_1()
                            .px_2()
                            .py_1()
                            .text_sm()
                            .text_color(ink)
                            .child(cell.clone())
                            .into_any_element(),
                    );
                }
                grid = grid.child(
                    h_flex()
                        .id(("table-row", table_index * 1000 + row_index))
                        .w_full()
                        .bg(if row_index % 2 == 0 {
                            if dark {
                                rgb(0x24_24_24)
                            } else {
                                rgb(0xFF_FF_FF)
                            }
                        } else if dark {
                            rgb(0x2A_2A_2A)
                        } else {
                            rgb(0xF3_F7_FB)
                        })
                        .children(cells),
                );
            }
            body = body.child(grid);
        }
        v_flex()
            .size_full()
            .bg(crate::dialog_chrome::fill(cx))
            .child(crate::dialog_chrome::title_bar(
                self.title.clone(),
                window,
                cx,
            ))
            .child(
                div()
                    .id("table-result-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(body),
            )
            .child(
                h_flex()
                    .gap_2()
                    .justify_end()
                    .p_3()
                    .when(!self.status.is_empty(), |el| {
                        el.child(div().text_sm().child(self.status.clone()))
                    })
                    .child(
                        Button::new("table-copy")
                            .icon(LucideIcon::ClipboardCopy)
                            .label("Copy")
                            .tooltip("Copy for Excel")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(tsv.clone()));
                                this.status = "Copied".into();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("table-save")
                            .icon(LucideIcon::Save)
                            .label("Save")
                            .tooltip("Save Excel")
                            .on_click(cx.listener(|this, _, _, cx| {
                                let (headers, rows) = this
                                    .tables
                                    .first()
                                    .map(split_header)
                                    .unwrap_or_else(|| (Vec::new(), Vec::new()));
                                let start = this.folder.clone().unwrap_or_else(std::env::temp_dir);
                                let suggested = if this.save_name.trim().is_empty() {
                                    crate::table_export::suggested_name("table", true)
                                } else {
                                    this.save_name.clone()
                                };
                                crate::table_export::save_with_dialog(
                                    cx,
                                    start,
                                    suggested,
                                    headers,
                                    rows,
                                    "Table".into(),
                                    |cx, result| match result {
                                        Ok(path) => {
                                            crate::toast::show(
                                                cx,
                                                &format!("Saved: {}", path.display()),
                                                1800,
                                                true,
                                            );
                                        }
                                        Err(err) => {
                                            crate::toast::show(cx, &err, 2400, true);
                                        }
                                    },
                                );
                                let _ = this;
                            })),
                    )
                    .when_some(self.folder.clone(), |row, folder| {
                        row.child(
                            Button::new("table-folder")
                                .icon(LucideIcon::FolderOpen)
                                .label("Open folder")
                                .tooltip("Open folder")
                                .on_click(move |_, _, _| {
                                    let _ =
                                        std::process::Command::new("explorer").arg(&folder).spawn();
                                }),
                        )
                    })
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

fn header_row(headers: &[String], dark: bool) -> impl IntoElement {
    let ink = if dark {
        rgb(0xF3_F3_F3)
    } else {
        rgb(0x1A_1A_1A)
    };
    let mut cells: Vec<AnyElement> = Vec::new();
    for cell in headers {
        cells.push(
            div()
                .flex_1()
                .px_2()
                .py_1()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(ink)
                .child(cell.clone())
                .into_any_element(),
        );
    }
    h_flex()
        .w_full()
        .bg(if dark {
            rgb(0x2A_2A_2A)
        } else {
            rgb(0xF5_F5_F5)
        })
        .children(cells)
}

fn split_header(table: &ResultTable) -> (Vec<String>, Vec<Vec<String>>) {
    if table.rows.len() >= 2 {
        (table.rows[0].clone(), table.rows[1..].to_vec())
    } else {
        let width = table.rows.first().map(Vec::len).unwrap_or(0);
        let headers = (1..=width).map(|index| format!("Column {index}")).collect();
        (headers, table.rows.clone())
    }
}

/// Tab-separated text Excel pastes as cells.
pub fn tables_tsv(tables: &[ResultTable]) -> String {
    let mut out = String::new();
    for (index, table) in tables.iter().enumerate() {
        if index > 0 {
            out.push_str("\n\n");
        }
        for row in &table.rows {
            out.push_str(&row.join("\t"));
            out.push('\n');
        }
    }
    out
}

/// Show recognized tables in a grid window and copy them for Excel.
pub fn show_tables(
    cx: &mut App,
    dark: bool,
    title: &str,
    tables: Vec<ResultTable>,
    folder: Option<std::path::PathBuf>,
    save_name: String,
) {
    let tsv = tables_tsv(&tables);
    crate::console::print_result(&tsv);
    crate::action_log::finish_with(&tsv);
    cx.write_to_clipboard(ClipboardItem::new_string(tsv));
    crate::toast::show(cx, "Copied to Clipboard", 1600, true);
    let title = title.to_string();
    let bounds = Bounds::centered(None, size(px(860.), px(560.)), cx);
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
            cx.new(|_| TableView {
                title,
                tables,
                status: "Copied to clipboard".into(),
                dark,
                folder,
                save_name,
            })
        },
    );
}

/// Parse the JSON answer of the table recognizer.
pub fn parse_tables(answer: &str) -> Option<Vec<ResultTable>> {
    let value: serde_json::Value = serde_json::from_str(answer).ok()?;
    let tables = value
        .get("tables")
        .and_then(serde_json::Value::as_array)
        .cloned()
        .or_else(|| value.as_array().cloned())?;
    let mut out = Vec::new();
    for table in tables {
        let rows = table
            .get("rows")
            .and_then(serde_json::Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut parsed = Vec::new();
        for row in rows {
            let cells = row.as_array().cloned().unwrap_or_default();
            parsed.push(
                cells
                    .iter()
                    .map(|cell| {
                        cell.as_str()
                            .map(ToOwned::to_owned)
                            .or_else(|| {
                                cell.get("text")
                                    .and_then(serde_json::Value::as_str)
                                    .map(ToOwned::to_owned)
                            })
                            .unwrap_or_else(|| cell.to_string())
                    })
                    .collect(),
            );
        }
        if !parsed.is_empty() {
            out.push(ResultTable { rows: parsed });
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn parses_tables_and_builds_tsv() {
        let tables = super::parse_tables(r#"{"tables":[{"rows":[["A","B"],["1","2"]]}]}"#).unwrap();
        assert_eq!(super::tables_tsv(&tables), "A\tB\n1\t2\n");
    }
}
