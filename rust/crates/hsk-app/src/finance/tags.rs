//! Tag picker and transactions-by-tag windows.

use std::path::PathBuf;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::db::{FinanceDb, TransactionRow};
use crate::identity_menu::{div, h_flex, v_flex};

struct TagPickView {
    tags: Vec<String>,
    checked: Vec<bool>,
    tx: std::sync::mpsc::Sender<Option<String>>,
}

impl Render for TagPickView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl TagPickView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut list = v_flex()
            .id("fin-tag-pick-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .gap_1();
        for (index, tag) in self.tags.iter().enumerate() {
            let checked = self.checked.get(index).copied().unwrap_or(false);
            list = list.child(
                Checkbox::new(("fin-tag-pick", index))
                    .label(tag.clone())
                    .checked(checked)
                    .on_click(cx.listener(move |this, value, _, cx| {
                        if let Some(flag) = this.checked.get_mut(index) {
                            *flag = *value;
                        }
                        cx.notify();
                    })),
            );
        }
        let tx_ok = self.tx.clone();
        let tx_cancel = self.tx.clone();
        let chosen = self
            .tags
            .iter()
            .zip(self.checked.iter())
            .filter(|(_, checked)| **checked)
            .map(|(tag, _)| tag.clone())
            .collect::<Vec<_>>()
            .join(", ");
        let content = v_flex()
            .child(crate::dialog_chrome::title_bar("Choose tags", window, cx))
            .child(
                v_flex().flex_1().min_h_0().p_3().gap_2().child(list).child(
                    h_flex()
                        .gap_2()
                        .justify_end()
                        .child(
                            Button::new("fin-tag-cancel")
                                .icon(LucideIcon::X)
                                .label("Cancel")
                                .on_click(move |_, window, _| {
                                    let _ = tx_cancel.send(None);
                                    window.remove_window();
                                }),
                        )
                        .child(
                            Button::new("fin-tag-ok")
                                .primary()
                                .icon(LucideIcon::CircleCheck)
                                .label("OK")
                                .on_click(move |_, window, _| {
                                    let _ = tx_ok.send(Some(chosen.clone()));
                                    window.remove_window();
                                }),
                        ),
                ),
            );
        crate::dialog_chrome::fit_height(content, 520., window, cx).into_any_element()
    }
}

struct TagTxView {
    db_path: PathBuf,
    project_root: PathBuf,
    tags: Vec<String>,
    tag_index: usize,
    rows: Vec<TransactionRow>,
    dark: bool,
}

impl Render for TagTxView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl TagTxView {
    fn reload(&mut self) {
        let Some(tag) = self.tags.get(self.tag_index).cloned() else {
            self.rows.clear();
            return;
        };
        self.rows = FinanceDb::open(self.db_path.clone(), &self.project_root)
            .and_then(|db| db.transactions_by_tag(&tag))
            .unwrap_or_default();
    }

    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ink = if self.dark {
            rgb(0xF3_F3_F3)
        } else {
            rgb(0x1A_1A_1A)
        };
        let tag = self.tags.get(self.tag_index).cloned().unwrap_or_default();
        let mut expense_parts: Vec<(String, String, f64)> = Vec::new();
        for row in self.rows.iter().filter(|row| !row.is_income()) {
            if let Some((_, _, total)) = expense_parts
                .iter_mut()
                .find(|(code, _, _)| code == &row.currency_code)
            {
                *total += row.amount_major();
            } else {
                expense_parts.push((
                    row.currency_code.clone(),
                    row.symbol.clone(),
                    row.amount_major(),
                ));
            }
        }
        let expense_text = if expense_parts.is_empty() {
            "Expenses: —".to_string()
        } else {
            format!(
                "Expenses: {}",
                expense_parts
                    .iter()
                    .map(|(code, symbol, total)| {
                        if symbol.trim().is_empty() {
                            format!("{total:.2} ({code})")
                        } else {
                            format!("{total:.2} {symbol} ({code})")
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" · ")
            )
        };
        let mut tag_row = h_flex().gap_1().flex_wrap();
        for (index, name) in self.tags.iter().enumerate() {
            let selected = index == self.tag_index;
            tag_row = tag_row.child(
                Button::new(("fin-tag-choice", index))
                    .label(name.clone())
                    .when(selected, |button| button.primary())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tag_index = index;
                        this.reload();
                        cx.notify();
                    })),
            );
        }
        let mut list = v_flex()
            .id("fin-tag-tx-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .gap_1();
        for row in &self.rows {
            let id = row.id;
            let tag_for_remove = tag.clone();
            list = list.child(
                h_flex()
                    .w_full()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .w(px(92.))
                            .text_sm()
                            .text_color(ink)
                            .child(row.day().to_string()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_sm()
                            .text_color(ink)
                            .child(row.description.clone()),
                    )
                    .child(
                        div()
                            .w(px(88.))
                            .text_sm()
                            .text_color(ink)
                            .child(format!("{:.2}", row.amount_major())),
                    )
                    .child(
                        div()
                            .w(px(52.))
                            .text_sm()
                            .text_color(ink)
                            .child(row.currency_code.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_sm()
                            .text_color(ink)
                            .child(row.category_name.clone()),
                    )
                    .child(
                        Button::new(("fin-tag-remove", id as usize))
                            .icon(LucideIcon::X)
                            .label("Remove tag")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Ok(db) =
                                    FinanceDb::open(this.db_path.clone(), &this.project_root)
                                {
                                    let _ = db.remove_transaction_tag(id, &tag_for_remove);
                                }
                                this.reload();
                                cx.notify();
                            })),
                    ),
            );
        }
        v_flex()
            .size_full()
            .bg(crate::dialog_chrome::fill(cx))
            .child(crate::dialog_chrome::title_bar(
                "Transactions by tag",
                window,
                cx,
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap_2()
                    .child(tag_row)
                    .child(div().text_sm().text_color(ink).child(expense_text))
                    .child(list)
                    .child(
                        h_flex().justify_end().child(
                            Button::new("fin-tag-tx-close")
                                .icon(LucideIcon::X)
                                .label("Close")
                                .on_click(|_, window, _| window.remove_window()),
                        ),
                    ),
            )
            .into_any_element()
    }
}

/// Pick tags and return the comma-separated selection.
pub fn pick_tags(
    cx: &mut App,
    dark: bool,
    tags: Vec<String>,
    selected: Vec<String>,
    then: impl FnOnce(&mut App, String) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let checked = tags
        .iter()
        .map(|tag| selected.iter().any(|item| item.eq_ignore_ascii_case(tag)))
        .collect();
    let bounds = Bounds::centered(None, size(px(420.), px(520.)), cx);
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::window_options(bounds, "Choose tags"),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, "Choose tags");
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
            let _ = dark;
            cx.new(|_| TagPickView { tags, checked, tx })
        },
    );
    cx.spawn(async move |cx| {
        let answer = cx
            .background_executor()
            .spawn(async move { rx.recv().ok().flatten() })
            .await;
        if let Some(text) = answer {
            let _ = cx.update(|cx| then(cx, text));
        }
    })
    .detach();
}

/// Show transactions that carry `initial_tag`, or the first known tag.
pub fn show_transactions_by_tag(
    cx: &mut App,
    dark: bool,
    db_path: PathBuf,
    project_root: PathBuf,
    initial_tag: Option<String>,
) {
    let tags = FinanceDb::open(db_path.clone(), &project_root)
        .and_then(|db| db.tag_names())
        .unwrap_or_default();
    if tags.is_empty() {
        crate::text_result::show_text(cx, dark, "Tags", "No tags found");
        return;
    }
    let tag_index = initial_tag
        .as_ref()
        .and_then(|tag| tags.iter().position(|item| item == tag))
        .unwrap_or(0);
    let bounds = Bounds::centered(None, size(px(860.), px(560.)), cx);
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::window_options(bounds, "Transactions by tag"),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, "Transactions by tag");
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
            let mut view = TagTxView {
                db_path,
                project_root,
                tags,
                tag_index,
                rows: Vec::new(),
                dark,
            };
            view.reload();
            cx.new(|_| view)
        },
    );
}
