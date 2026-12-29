//! Tag picker and transactions-by-tag windows.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectEvent, SelectState};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::IndexPath;
use gpui_kit::*;

use super::db::{FinanceDb, TransactionRow};
use super::format::{format_comma_amount, with_currency};
use super::forms::dialog_view;
use super::grid::{self, Col};
use super::Palette;
use crate::app_menu::view_item;
use crate::dialog_parts::{open_dialog_with, open_message};
use crate::identity_menu::{div, h_flex, v_flex};

struct TagPickView {
    tags: Vec<String>,
    checked: Vec<bool>,
    tx: std::sync::mpsc::Sender<Option<String>>,
    focus: FocusHandle,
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
            .track_focus(&self.focus)
            .on_key_down(crate::text_result::close_on_escape)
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
        crate::dialog_chrome::resizable_window_options(bounds, "Choose tags"),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, cx, "Choose tags");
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
            cx.new(|_| TagPickView {
                tags,
                checked,
                tx,
                focus,
            })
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

const COLS: [Col; 5] = [
    grid::fixed("Date", 90.),
    grid::share("Description", 3.),
    grid::amount("Amount", 120.),
    grid::fixed("Currency", 72.),
    grid::share("Category", 2.),
];
const TITLE: &str = "Transactions by tag";

struct TagTxView {
    db: FinanceDb,
    tag: Entity<SelectState<SearchableVec<String>>>,
    rows: Vec<TransactionRow>,
    totals: String,
    selected: Option<i64>,
    scroll: ScrollHandle,
    changed: Rc<dyn Fn(&mut App)>,
    focus: FocusHandle,
}
dialog_view!(TagTxView);

/// Expenses by currency, as "Expenses: 1,234.00 ₽ (RUB) · 5.00 $ (USD)".
fn expense_totals(rows: &[TransactionRow]) -> String {
    let mut totals: BTreeMap<&str, (f64, &str)> = BTreeMap::new();
    for row in rows.iter().filter(|row| !row.is_income()) {
        let total = totals
            .entry(&row.currency_code)
            .or_insert((0., &row.symbol));
        total.0 += row.amount_major();
    }
    let parts: Vec<String> = totals
        .iter()
        .map(|(code, (total, symbol))| {
            let amount = with_currency(&format_comma_amount(*total), symbol);
            format!("{amount} ({code})")
        })
        .collect();
    if parts.is_empty() {
        "Expenses: —".into()
    } else {
        format!("Expenses: {}", parts.join(" · "))
    }
}

impl TagTxView {
    fn tag(&self, cx: &App) -> String {
        let value = self.tag.read(cx).selected_value().cloned();
        value.unwrap_or_default()
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        self.rows = self
            .db
            .transactions_by_tag(&self.tag(cx))
            .unwrap_or_default();
        self.totals = expense_totals(&self.rows);
        self.selected = None;
        cx.notify();
    }

    fn remove_tag(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let tag = self.tag(cx);
        if self.db.remove_transaction_tag(id, &tag).is_err() {
            let text = "Could not clear tag for this transaction.";
            let dark = Theme::global(cx).is_dark();
            return open_message(cx, dark, "Tag", text);
        }
        (self.changed)(cx);
        let tags = self.db.tag_names().unwrap_or_default();
        if tags.is_empty() {
            window.remove_window();
            return;
        }
        let index = tags.iter().position(|item| *item == tag).unwrap_or(0);
        self.tag.update(cx, |state, cx| {
            state.set_items(SearchableVec::new(tags), window, cx);
            state.set_selected_index(Some(IndexPath::new(index)), window, cx);
        });
        self.reload(cx);
    }

    fn row(&self, index: usize, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let row = &self.rows[index];
        let id = row.id;
        let selected = self.selected == Some(id);
        let view = cx.entity();
        let cells = [
            row.day().to_string(),
            row.description.clone(),
            format_comma_amount(row.amount_major()),
            row.currency_code.clone(),
            row.category_name.clone(),
        ];
        grid::row(selected, p)
            .id(("fin-tag-tx", id as usize))
            .h_full()
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, _, cx| {
                    this.selected = Some(id);
                    cx.notify();
                }),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.selected = Some(id);
                cx.notify();
            }))
            .context_menu(move |menu, _, cx| {
                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                menu.item(view_item(
                    "Remove this tag from the transaction",
                    LucideIcon::Tag,
                    view.clone(),
                    move |this, window, cx| this.remove_tag(id, window, cx),
                ))
            })
            .children(
                COLS.iter()
                    .zip(cells)
                    .map(|(col, text)| grid::text(col, text, p.text)),
            )
            .into_any_element()
    }

    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::from_dark(Theme::global(cx).is_dark());
        let table = crate::scroll_pane::vertical(
            "fin-tag-table",
            &self.scroll,
            crate::scroll_pane::rows(&self.scroll, window, 30., self.rows.len(), |index| {
                self.row(index, &p, cx)
            }),
        )
        .into_any_element();
        v_flex()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(crate::text_result::close_on_escape)
            .bg(crate::dialog_chrome::fill(cx))
            .child(crate::dialog_chrome::title_bar(TITLE, window, cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap_2()
                    .child(
                        h_flex()
                            .w_full()
                            .gap_2()
                            .items_center()
                            .child(div().text_sm().text_color(p.text).child("Tag:"))
                            .child(div().flex_1().min_w_0().child(
                                Select::new(&self.tag).bg(crate::field_chrome::field_fill(cx)),
                            )),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(p.text)
                            .child(self.totals.clone()),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_h_0()
                            .child(grid::header(&COLS, &p))
                            .child(table),
                    )
                    .child(
                        h_flex().justify_end().child(
                            Button::new("fin-tag-tx-close")
                                .icon(LucideIcon::X)
                                .label("Close")
                                .on_click(|_, window, _| window.remove_window()),
                        ),
                    ),
            )
    }
}

/// Show transactions that carry `initial_tag`, or the first known tag.
/// `changed` runs after a tag was removed from a transaction.
pub fn show_transactions_by_tag(
    cx: &mut App,
    dark: bool,
    db_path: PathBuf,
    project_root: PathBuf,
    initial_tag: Option<String>,
    changed: impl Fn(&mut App) + 'static,
) {
    let db = match FinanceDb::open(db_path, &project_root) {
        Ok(db) => db,
        Err(err) => return open_message(cx, dark, TITLE, &format!("{err:#}")),
    };
    let tags = db.tag_names().unwrap_or_default();
    if tags.is_empty() {
        return open_message(cx, dark, "Tags", "No tags found");
    }
    let index = initial_tag
        .and_then(|tag| tags.iter().position(|item| *item == tag))
        .unwrap_or(0);
    let build = move |focus, window: &mut Window, cx: &mut Context<TagTxView>| {
        let tag = cx.new(|cx| {
            let index = Some(IndexPath::new(index));
            SelectState::new(SearchableVec::new(tags), index, window, cx)
        });
        cx.subscribe(
            &tag,
            |this: &mut TagTxView, _, _: &SelectEvent<SearchableVec<String>>, cx| this.reload(cx),
        )
        .detach();
        let mut view = TagTxView {
            db,
            tag,
            rows: Vec::new(),
            totals: String::new(),
            selected: None,
            scroll: ScrollHandle::new(),
            changed: Rc::new(changed),
            focus,
        };
        view.reload(cx);
        view
    };
    open_dialog_with(cx, dark, TITLE, 920., 560., build);
}
