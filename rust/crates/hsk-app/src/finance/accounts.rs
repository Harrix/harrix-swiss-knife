//! Accounts and Currency Exchange tabs.

use std::collections::HashMap;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectState};
use gpui_kit::component::theme::Theme;
use gpui_kit::*;

use super::db::{AccountRow, ExchangeRow};
use super::format::{
    format_amount, format_amount_with_currency, format_comma_amount, minor_to_major, parse_amount,
    with_currency,
};
use super::forms::{self, AccountAnswer, AccountValues, ExchangeValues};
use super::grid::{self, Col};
use super::series::LedgerExchange;
use super::{hexa, DateTarget, FinanceView, Page, Palette};
use super::{spin_field, Spin};
use crate::app_menu::view_item;
use crate::dialog_parts::{open_message, open_question, YES_NO};
use crate::field_chrome::field_fill;
use crate::identity_menu::{div, h_flex, v_flex, IdentityDiv};
use crate::soft_calendar::CivilDate;

const ACCOUNT_COLS: [Col; 6] = [
    grid::fixed("ID", 44.),
    grid::grow("Name"),
    grid::amount("Balance", 170.),
    grid::fixed("Currency", 90.),
    grid::fixed("Liquid", 60.),
    grid::fixed("Cash", 60.),
];
const EXCHANGE_COLS: [Col; 11] = [
    grid::fixed("ID", 36.),
    grid::fixed("From", 44.),
    grid::fixed("To", 44.),
    grid::amount("Amount From", 112.),
    grid::amount("Amount To", 112.),
    grid::amount("Rate", 76.),
    grid::amount("Fee", 80.),
    grid::fixed("Date", 84.),
    grid::grow("Description"),
    grid::amount("Loss", 96.),
    grid::amount("Today's Loss", 100.),
];
const DEFAULT_FROM: &str = "100.00";
const DEFAULT_TO: &str = "73.50";
const DEFAULT_RATE: &str = "73.5000";

/// Row color by liquidity and cash, as in Python.
fn account_tint(account: &AccountRow, dark: bool) -> Hsla {
    let color = match (account.is_liquid, account.is_cash) {
        (true, false) => 0x4C_AF_50,
        (true, true) => 0xE0_C0_20,
        (false, false) => 0xE0_50_50,
        (false, true) => 0xC0_50_D0,
    };
    hexa(color, if dark { 0.16 } else { 0.14 })
}

fn form_row(label: &'static str, p: &Palette) -> IdentityDiv {
    h_flex().w_full().gap_2().items_center().child(
        div()
            .w(px(90.))
            .flex_shrink_0()
            .text_sm()
            .text_color(p.text_secondary)
            .child(label),
    )
}

fn grow(field: impl IntoElement) -> IdentityDiv {
    div().flex_1().min_w_0().child(field)
}

impl FinanceView {
    fn codes(&self) -> Vec<String> {
        self.currencies.iter().map(|row| row.code.clone()).collect()
    }

    fn currency_index(&self, code: &str) -> usize {
        self.currencies
            .iter()
            .position(|row| row.code == code)
            .unwrap_or(0)
    }

    fn currency_symbol<'a>(&'a self, code: &'a str) -> &'a str {
        self.currencies
            .iter()
            .find(|row| row.code == code)
            .map_or(code, |row| row.symbol.as_str())
    }

    // Accounts

    pub(super) fn reload_accounts(&mut self) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        self.accounts = db.accounts().unwrap_or_default();
        self.account_total = db.total_accounts_balance(self.default_id).unwrap_or(0.);
        self.account_details = self.build_account_details();
        if !self
            .accounts
            .iter()
            .any(|row| Some(row.id) == self.selected_account)
        {
            self.selected_account = None;
        }
    }

    fn build_account_details(&self) -> String {
        let Some(db) = self.db.as_ref() else {
            return String::new();
        };
        let mut totals: Vec<(String, f64)> = db
            .currency_account_totals()
            .unwrap_or_default()
            .into_iter()
            .collect();
        // As Python: in the order of the accounts.
        let place = |code: &str| {
            let mut accounts = self.accounts.iter();
            accounts.position(|account| account.currency_code == code)
        };
        totals.sort_by_key(|(code, _)| place(code));
        let line = |(code, balance): (String, f64)| {
            let own = with_currency(&format_comma_amount(balance), self.currency_symbol(&code));
            if code == self.default_code {
                return Some(format!("{code}: {own}"));
            }
            let id = self.currencies.iter().find(|row| row.code == code)?.id;
            let known = code == "USD" || matches!(db.last_rate_before(id, "9999"), Ok(Some(_)));
            let converted = db.convert_amount(balance, id, self.default_id, None).ok();
            Some(match converted.filter(|_| known) {
                Some(value) => format!(
                    "{code}: {own} → {}",
                    with_currency(&format_comma_amount(value), &self.default_symbol)
                ),
                None => format!("{code}: {own} (exchange rate not found)"),
            })
        };
        totals
            .into_iter()
            .filter_map(line)
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn after_accounts_change(&mut self, cx: &mut Context<Self>) {
        self.reload_accounts();
        self.reload_report();
        cx.notify();
    }

    pub(super) fn add_account_now(&mut self, cx: &mut Context<Self>) {
        let values = AccountValues {
            name: String::new(),
            balance: 0.,
            currency: self.currency_index(&self.default_code),
            liquid: true,
            cash: false,
        };
        self.open_account(None, values, cx);
    }

    fn edit_account(&mut self, id: i64, cx: &mut Context<Self>) {
        self.selected_account = Some(id);
        let Some(account) = self.accounts.iter().find(|row| row.id == id) else {
            return;
        };
        let values = AccountValues {
            name: account.name.clone(),
            balance: account.balance_major(),
            currency: self.currency_index(&account.currency_code),
            liquid: account.is_liquid,
            cash: account.is_cash,
        };
        self.open_account(Some(id), values, cx);
    }

    fn open_account(&mut self, id: Option<i64>, values: AccountValues, cx: &mut Context<Self>) {
        let view = cx.entity();
        let codes = self.codes();
        forms::edit_account(
            cx,
            self.dark,
            id.is_some(),
            values,
            codes,
            move |cx, answer| {
                view.update(cx, |this, cx| match (answer, id) {
                    (AccountAnswer::Save(values), _) => this.save_account(id, &values, cx),
                    (AccountAnswer::Delete, Some(id)) => this.drop_account(id, cx),
                    (AccountAnswer::Delete, None) => {}
                });
            },
        );
    }

    fn save_account(&mut self, id: Option<i64>, values: &AccountValues, cx: &mut Context<Self>) {
        let Some((db, currency)) = self.db.as_ref().zip(self.currencies.get(values.currency))
        else {
            return;
        };
        let (name, balance) = (values.name.as_str(), values.balance);
        let (liquid, cash) = (values.liquid, values.cash);
        let result = match id {
            Some(id) => db.update_account(id, name, balance, currency.id, liquid, cash),
            None => db.add_account(name, balance, currency.id, liquid, cash),
        };
        if let Err(err) = result {
            let text = format!("Failed to save account: {err:#}");
            open_message(cx, self.dark, "Database Error", &text);
        }
        self.after_accounts_change(cx);
    }

    fn drop_account(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        match db.delete_account(id) {
            Ok(()) => open_message(cx, self.dark, "Success", "Account deleted successfully"),
            Err(err) => {
                let text = format!("Failed to delete account: {err:#}");
                open_message(cx, self.dark, "Database Error", &text);
            }
        }
        self.after_accounts_change(cx);
    }

    pub(super) fn delete_selected_account(&mut self, cx: &mut Context<Self>) {
        let account = self
            .accounts
            .iter()
            .find(|row| Some(row.id) == self.selected_account);
        let Some((id, name)) = account.map(|row| (row.id, row.name.clone())) else {
            return open_message(cx, self.dark, "Error", "Select a record to delete");
        };
        let view = cx.entity();
        let text = format!("Are you sure you want to delete account '{name}'?");
        open_question(
            cx,
            self.dark,
            "Confirm Delete",
            &text,
            YES_NO,
            move |cx, yes| {
                if yes {
                    view.update(cx, |this, cx| this.drop_account(id, cx));
                }
            },
        );
    }

    fn balance_check(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.db.as_ref().map(|db| db.path.clone()) else {
            return;
        };
        let (root, dark, view) = (self.project_root.clone(), self.dark, cx.entity());
        let job = {
            let (path, root) = (path.clone(), root.clone());
            move || super::check::build(path, &root).map_err(|err| format!("{err:#}"))
        };
        let then = move |cx: &mut App, answer: Option<Result<_, String>>| match answer {
            None => {}
            Some(Ok(report)) => super::check::show(cx, dark, path, root, report, move |cx| {
                view.update(cx, |this, cx| {
                    this.after_transactions_change(cx);
                    this.after_accounts_change(cx);
                });
            }),
            Some(Err(err)) => open_message(cx, dark, "Balance check", &err),
        };
        crate::markdown::template_ai::run(cx, "Checking balance…", job, then);
    }

    pub(super) fn render_accounts(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let left = v_flex()
            .gap_2()
            .child(Self::group(
                "Balance",
                p,
                v_flex()
                    .gap_2()
                    .child(
                        div()
                            .w_full()
                            .text_xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text)
                            .child(with_currency(
                                &format_comma_amount(self.account_total),
                                &self.default_symbol,
                            )),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child(self.account_details.clone()),
                    ),
            ))
            .child(
                Button::new("fin-balance-check")
                    .primary()
                    .icon(LucideIcon::Calculator)
                    .label("Balance check")
                    .on_click(cx.listener(|this, _, _, cx| this.balance_check(cx))),
            )
            .child(
                Button::new("fin-add-account")
                    .icon(LucideIcon::Plus)
                    .label("Add account")
                    .on_click(cx.listener(|this, _, _, cx| this.add_account_now(cx))),
            )
            .child(
                Button::new("fin-del-account")
                    .icon(LucideIcon::Trash)
                    .label("Delete account")
                    .on_click(cx.listener(|this, _, _, cx| this.delete_selected_account(cx))),
            );
        let rows: Vec<_> = self
            .accounts
            .iter()
            .map(|account| self.account_row(account, p, cx))
            .collect();
        let table = v_flex()
            .size_full()
            .child(grid::header(&ACCOUNT_COLS, p))
            .child(crate::scroll_pane::vertical(
                "fin-accounts",
                &self.accounts_scroll,
                v_flex().w_full().gap(px(2.)).pt(px(2.)).children(rows),
            ));
        self.panes("fin-accounts-panes", 1, self.accounts_w, left, table, p, cx)
    }

    fn account_row(
        &self,
        account: &AccountRow,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let id = account.id;
        let selected = self.selected_account == Some(id);
        let view = cx.entity();
        let balance = format_amount_with_currency(account.balance_major(), &account.symbol);
        let [number, name, amount, currency, liquid, cash] = &ACCOUNT_COLS;
        grid::line()
            .id(("fin-account", id as usize))
            .cursor_pointer()
            .border_1()
            .border_color(if selected {
                p.accent
            } else {
                transparent_black()
            })
            .bg(account_tint(account, self.dark))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, _, cx| {
                    this.selected_account = Some(id);
                    cx.notify();
                }),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                this.selected_account = Some(id);
                if event.click_count() >= 2 {
                    this.edit_account(id, cx);
                }
                cx.notify();
            }))
            .context_menu(move |menu, _, cx| {
                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                let item = |label, icon, run: fn(&mut Self, i64, &mut Context<Self>)| {
                    view_item(label, icon, view.clone(), move |this: &mut Self, _, cx| {
                        run(this, id, cx);
                    })
                };
                menu.item(item("Edit", LucideIcon::Pencil, |this, id, cx| {
                    this.edit_account(id, cx);
                }))
                .item(item("Add Account", LucideIcon::Plus, |this, _, cx| {
                    this.add_account_now(cx);
                }))
                .item(item("Refresh", LucideIcon::RefreshCw, |this, _, cx| {
                    this.after_accounts_change(cx);
                }))
                .separator()
                .item(item("Delete", LucideIcon::Trash, |this, _, cx| {
                    this.delete_selected_account(cx);
                }))
            })
            .child(grid::text(number, id.to_string(), p.text_secondary))
            .child(grid::text(name, account.name.clone(), p.text))
            .child(grid::text(amount, balance, p.text))
            .child(grid::text(currency, account.currency_code.clone(), p.text))
            .child(grid::text(
                liquid,
                if account.is_liquid { "👍" } else { "⛔" },
                p.text,
            ))
            .child(grid::text(
                cash,
                if account.is_cash { "💵" } else { "💳" },
                p.text,
            ))
    }

    // Currency exchange

    pub(super) fn reload_exchanges(&mut self) {
        let ledger = self.ledger();
        let Some(db) = self.db.as_ref() else {
            return;
        };
        self.exchanges = db.exchanges().unwrap_or_default();
        self.exchange_losses.clear();
        let Some(ledger) = ledger else {
            return;
        };
        let ids: HashMap<&str, i64> = self
            .currencies
            .iter()
            .map(|row| (row.code.as_str(), row.id))
            .collect();
        let today = CivilDate::today().format();
        for row in &self.exchanges {
            let (Some(from), Some(to)) = (
                ids.get(row.from_code.as_str()),
                ids.get(row.to_code.as_str()),
            ) else {
                continue;
            };
            let entry = LedgerExchange {
                date: row.date.clone(),
                from_id: *from,
                to_id: *to,
                from_minor: row.amount_from_minor,
                to_minor: row.amount_to_minor,
                fee_minor: row.fee_minor,
            };
            let losses = (
                ledger.exchange_loss(&entry, Some(&row.date), &today),
                ledger.exchange_loss(&entry, None, &today),
            );
            self.exchange_losses.insert(row.id, losses);
        }
    }

    fn after_exchanges_change(&mut self, cx: &mut Context<Self>) {
        self.ledger = None;
        self.reload_exchanges();
        self.reload_chart(cx);
        cx.notify();
    }

    fn number(input: &Entity<InputState>, cx: &App) -> f64 {
        parse_amount(&input.read(cx).value()).unwrap_or(0.)
    }

    fn add_exchange(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = |select: &Entity<SelectState<SearchableVec<String>>>| {
            select
                .read(cx)
                .selected_index(cx)
                .map_or(0, |index| index.row)
        };
        let values = ExchangeValues {
            from: chosen(&self.exchange_from),
            to: chosen(&self.exchange_to),
            amount_from: Self::number(&self.exchange_from_amount, cx),
            amount_to: Self::number(&self.exchange_to_amount, cx),
            rate: Self::number(&self.exchange_rate, cx),
            fee: Self::number(&self.exchange_fee, cx),
            date: self.exchange_date.read(cx).value().trim().to_string(),
            description: self.exchange_desc.read(cx).value().trim().to_string(),
        };
        let zero = values.amount_from == 0. || values.amount_to == 0.;
        let error = forms::exchange_error(&values)
            .or_else(|| zero.then_some("Exchange amounts must be positive"));
        if let Some(error) = error {
            return open_message(cx, self.dark, "Error", error);
        }
        if !self.save_exchange(None, &values, cx) {
            return;
        }
        for (input, value) in [
            (&self.exchange_from_amount, DEFAULT_FROM),
            (&self.exchange_to_amount, DEFAULT_TO),
            (&self.exchange_rate, DEFAULT_RATE),
            (&self.exchange_fee, "0.00"),
            (&self.exchange_desc, ""),
        ] {
            input.update(cx, |state, cx| state.set_value(value, window, cx));
        }
    }

    fn save_exchange(
        &mut self,
        id: Option<i64>,
        values: &ExchangeValues,
        cx: &mut Context<Self>,
    ) -> bool {
        let (Some(db), Some(from), Some(to)) = (
            self.db.as_ref(),
            self.currencies.get(values.from),
            self.currencies.get(values.to),
        ) else {
            return false;
        };
        let v = values;
        let result = match id {
            Some(id) => db.update_exchange(
                id,
                from.id,
                to.id,
                v.amount_from,
                v.amount_to,
                v.rate,
                v.fee,
                &v.date,
                &v.description,
            ),
            None => db.add_exchange(
                from.id,
                to.id,
                v.amount_from,
                v.amount_to,
                v.rate,
                v.fee,
                &v.date,
                &v.description,
            ),
        };
        if let Err(err) = &result {
            let text = format!("Failed to save exchange: {err:#}");
            open_message(cx, self.dark, "Database Error", &text);
        }
        self.after_exchanges_change(cx);
        result.is_ok()
    }

    /// To = From × Rate.
    fn calculate_exchange_to(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let to =
            Self::number(&self.exchange_from_amount, cx) * Self::number(&self.exchange_rate, cx);
        self.exchange_to_amount.update(cx, |state, cx| {
            state.set_value(format!("{to:.2}"), window, cx);
        });
        cx.notify();
    }

    /// Fee = From − To / Rate, added to a fee that is already there.
    fn calculate_fee(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rate = Self::number(&self.exchange_rate, cx);
        if rate <= 0. {
            return open_message(cx, self.dark, "Error", "Exchange rate must be positive");
        }
        let fee = Self::number(&self.exchange_fee, cx)
            + Self::number(&self.exchange_from_amount, cx)
            - Self::number(&self.exchange_to_amount, cx) / rate;
        self.exchange_fee.update(cx, |state, cx| {
            state.set_value(format!("{fee:.2}"), window, cx);
        });
        cx.notify();
    }

    fn edit_exchange(&mut self, id: i64, cx: &mut Context<Self>) {
        self.selected_exchange = Some(id);
        let Some(row) = self.exchanges.iter().find(|row| row.id == id) else {
            return;
        };
        let values = ExchangeValues {
            from: self.currency_index(&row.from_code),
            to: self.currency_index(&row.to_code),
            amount_from: minor_to_major(row.amount_from_minor, row.from_subdivision),
            amount_to: minor_to_major(row.amount_to_minor, row.to_subdivision),
            rate: row.rate,
            fee: minor_to_major(row.fee_minor, row.from_subdivision),
            date: row.date.clone(),
            description: row.description.clone(),
        };
        let (view, codes) = (cx.entity(), self.codes());
        forms::edit_exchange(cx, self.dark, values, codes, move |cx, values| {
            view.update(cx, |this, cx| {
                this.save_exchange(Some(id), &values, cx);
            });
        });
    }

    pub(super) fn delete_selected_exchange(&mut self, cx: &mut Context<Self>) {
        let row = self
            .exchanges
            .iter()
            .find(|row| Some(row.id) == self.selected_exchange);
        let Some(row) = row else {
            return open_message(cx, self.dark, "Error", "Select a record to delete");
        };
        let id = row.id;
        let text = format!(
            "Are you sure you want to delete exchange '{} → {} on {}'?",
            row.from_code, row.to_code, row.date
        );
        let view = cx.entity();
        open_question(
            cx,
            self.dark,
            "Confirm Delete",
            &text,
            YES_NO,
            move |cx, yes| {
                if !yes {
                    return;
                }
                view.update(cx, |this, cx| {
                    let result = this.db.as_ref().map(|db| db.delete_exchange(id));
                    if let Some(Err(err)) = result {
                        let text = format!("Failed to delete exchange: {err:#}");
                        open_message(cx, this.dark, "Database Error", &text);
                    }
                    this.selected_exchange = None;
                    this.after_exchanges_change(cx);
                });
            },
        );
    }

    pub(super) fn refresh_accounts(&mut self, cx: &mut Context<Self>) {
        self.set_page(Page::Accounts, cx);
        self.after_accounts_change(cx);
    }

    pub(super) fn refresh_exchanges(&mut self, cx: &mut Context<Self>) {
        self.set_page(Page::Exchange, cx);
        self.after_exchanges_change(cx);
    }

    fn render_exchange_form(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let fill = field_fill(cx);
        let number =
            |id, state: &Entity<InputState>, spin| grow(spin_field(id, state, spin, p, cx));
        let side = |label, select: &Entity<SelectState<SearchableVec<String>>>, id, amount| {
            form_row(label, p)
                .child(
                    div()
                        .w(px(96.))
                        .flex_shrink_0()
                        .child(Select::new(select).bg(fill)),
                )
                .child(number(id, amount, Spin::new(1., 2)))
        };
        let form = v_flex()
            .gap_2()
            .child(side(
                "From:",
                &self.exchange_from,
                "fin-ex-from",
                &self.exchange_from_amount,
            ))
            .child(side(
                "To:",
                &self.exchange_to,
                "fin-ex-to",
                &self.exchange_to_amount,
            ))
            .child(
                form_row("Rate:", p)
                    .child(number(
                        "fin-ex-rate",
                        &self.exchange_rate,
                        Spin::new(0.01, 4),
                    ))
                    .child(
                        Button::new("fin-calc-to")
                            .w(px(140.))
                            .icon(LucideIcon::Calculator)
                            .label("Calculate to")
                            .tooltip("Set To = From * Rate")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.calculate_exchange_to(window, cx);
                            })),
                    ),
            )
            .child(
                form_row("Fee:", p)
                    .child(number(
                        "fin-ex-fee",
                        &self.exchange_fee,
                        Spin::new(1., 2).min(f64::MIN),
                    ))
                    .child(
                        Button::new("fin-calc-fee")
                            .w(px(140.))
                            .icon(LucideIcon::Percent)
                            .label("Calculate fee")
                            .tooltip("Fee = From - To / Rate")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.calculate_fee(window, cx);
                            })),
                    ),
            )
            .child(
                form_row("Description:", p).child(grow(crate::field_chrome::wrap(
                    &self.exchange_desc,
                    window,
                    cx,
                    Input::new(&self.exchange_desc),
                ))),
            )
            .child(form_row("Date:", p).child(grow(self.date_field(
                "fin-ex-date",
                DateTarget::Exchange,
                &self.exchange_date,
                window,
                p,
                cx,
            ))))
            .child(
                Button::new("fin-add-ex")
                    .primary()
                    .icon(LucideIcon::Plus)
                    .label("Add exchange")
                    .on_click(cx.listener(|this, _, window, cx| this.add_exchange(window, cx))),
            )
            .child(
                Button::new("fin-del-ex")
                    .icon(LucideIcon::Trash)
                    .label("Delete exchange")
                    .on_click(cx.listener(|this, _, _, cx| this.delete_selected_exchange(cx))),
            );
        Self::group("Currency exchange", p, form)
    }

    pub(super) fn render_exchange(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let form = self.render_exchange_form(window, p, cx).into_any_element();
        let rows: Vec<_> = self
            .exchanges
            .iter()
            .map(|row| self.exchange_row(row, p, cx))
            .collect();
        let table = v_flex()
            .size_full()
            .child(grid::header(&EXCHANGE_COLS, p))
            .child(crate::scroll_pane::vertical(
                "fin-exchanges",
                &self.exchanges_scroll,
                v_flex().w_full().children(rows),
            ));
        self.panes("fin-exchange-panes", 2, self.exchange_w, form, table, p, cx)
    }

    fn exchange_row(
        &self,
        row: &ExchangeRow,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let id = row.id;
        let selected = self.selected_exchange == Some(id);
        let view = cx.entity();
        let from_symbol = self.currency_symbol(&row.from_code);
        let money = |minor, subdivision, symbol: &str| {
            let value = minor_to_major(minor, subdivision);
            with_currency(&format_amount(value, true, 2), symbol)
        };
        let loss = |value: Option<f64>| match value {
            Some(value) => {
                let color = if value < -0.005 {
                    p.danger
                } else if value > 0.005 {
                    p.success
                } else {
                    p.text
                };
                let text = with_currency(&format_amount(value, true, 2), &self.default_symbol);
                (text, color)
            }
            None => ("—".to_string(), p.text_secondary),
        };
        let losses = self.exchange_losses.get(&id);
        let (then, then_color) = loss(losses.map(|pair| pair.0));
        let (now, now_color) = loss(losses.map(|pair| pair.1));
        let cells = [
            (id.to_string(), p.text_secondary),
            (row.from_code.clone(), p.text),
            (row.to_code.clone(), p.text),
            (
                money(row.amount_from_minor, row.from_subdivision, from_symbol),
                p.text,
            ),
            (
                money(
                    row.amount_to_minor,
                    row.to_subdivision,
                    self.currency_symbol(&row.to_code),
                ),
                p.text,
            ),
            (format!("{:.4}", row.rate), p.text),
            (
                money(row.fee_minor, row.from_subdivision, from_symbol),
                p.text,
            ),
            (row.date.clone(), p.text),
            (row.description.clone(), p.text),
            (then, then_color),
            (now, now_color),
        ];
        grid::row(selected, p)
            .id(("fin-exchange", id as usize))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, _, cx| {
                    this.selected_exchange = Some(id);
                    cx.notify();
                }),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                this.selected_exchange = Some(id);
                if event.click_count() >= 2 {
                    this.edit_exchange(id, cx);
                }
                cx.notify();
            }))
            .context_menu(move |menu, _, cx| {
                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                let item = |label, icon, run: fn(&mut Self, i64, &mut Context<Self>)| {
                    view_item(label, icon, view.clone(), move |this: &mut Self, _, cx| {
                        run(this, id, cx);
                    })
                };
                menu.item(item("Edit", LucideIcon::Pencil, |this, id, cx| {
                    this.edit_exchange(id, cx);
                }))
                .item(item("Refresh", LucideIcon::RefreshCw, |this, _, cx| {
                    this.after_exchanges_change(cx);
                }))
                .separator()
                .item(item("Delete", LucideIcon::Trash, |this, _, cx| {
                    this.delete_selected_exchange(cx);
                }))
            })
            .children(
                EXCHANGE_COLS
                    .iter()
                    .zip(cells)
                    .map(|(col, (text, color))| grid::text(col, text, color)),
            )
    }
}
