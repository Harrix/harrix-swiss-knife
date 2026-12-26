//! Balance check: the journal against the accounts, and revisions that level them.

use std::path::PathBuf;

use anyhow::{Context as _, Result};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::theme::Theme;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::db::FinanceDb;
use super::format::{format_comma_amount, minor_to_major, with_currency};
use super::forms::dialog_view;
use super::grid::{self, Col};
use super::series::plan_net_revisions;
use super::Palette;
use crate::dialog_parts::{open_dialog_with, open_message, open_question, YES_NO};
use crate::identity_menu::{div, h_flex, v_flex};
use crate::soft_calendar::CivilDate;

const TITLE: &str = "Balance check";
const REVISION_INCOME: &str = "Revision Income";
const REVISION_EXPENSE: &str = "Revision Expense";
const COLS: [Col; 5] = [
    grid::fixed("Currency", 100.),
    grid::amount("Journal", 150.),
    grid::amount("Accounts", 150.),
    grid::amount("Diff (accounts - journal)", 170.),
    grid::grow("Action"),
];

struct CheckRow {
    currency_id: i64,
    code: String,
    symbol: String,
    subdivision: i64,
    journal: i64,
    accounts: i64,
    /// Old revision expenses to delete, and what stays of the last one.
    net: Option<(Vec<i64>, i64)>,
}

impl CheckRow {
    fn diff(&self) -> i64 {
        self.accounts - self.journal
    }

    fn money(&self, minor: i64) -> String {
        format_comma_amount(minor_to_major(minor, self.subdivision))
    }
}

pub struct Report {
    lines: Vec<(&'static str, String)>,
    rows: Vec<CheckRow>,
}

/// Read the database and compare the totals. Slow enough for a background thread.
pub fn build(path: PathBuf, root: &std::path::Path) -> Result<Report> {
    compare(&FinanceDb::open(path, root)?)
}

fn compare(db: &FinanceDb) -> Result<Report> {
    let (_, default_id, symbol) = db.default_currency()?;
    let ledger = db.ledger(default_id)?;
    let today = CivilDate::today().format();
    let (exchange_historical, exchange_latest) = ledger.exchange_totals(&today);
    let accounting = |by_date: bool, exchanges: f64| -> Result<f64> {
        let (income, expense) = db.income_vs_expenses_at(default_id, None, None, by_date)?;
        Ok(income - expense + exchanges)
    };
    let historical = accounting(true, exchange_historical)?;
    let latest = accounting(false, exchange_latest)?;
    let accounts = db.total_accounts_balance(default_id)?;
    let money = |value: f64| with_currency(&format_comma_amount(value), &symbol);
    let lines = vec![
        ("Total of all accounts", money(accounts)),
        ("Accounting total (latest rates)", money(latest)),
        (
            "Difference (accounts - accounting, latest rates)",
            money(accounts - latest),
        ),
        (
            "Accounting total (historical rates by operation date)",
            money(historical),
        ),
        (
            "Difference (accounts - accounting, historical)",
            money(accounts - historical),
        ),
        (
            "FX revaluation effect (historical - latest)",
            money(latest - historical),
        ),
    ];
    let balances: Vec<(i64, i64)> = db
        .accounts()?
        .iter()
        .map(|account| (account.currency_id, account.balance_minor))
        .collect();
    let mut rows = Vec::new();
    for check in ledger.reconcile(&balances) {
        let Some(currency) = db.currency_by_id(check.currency_id)? else {
            continue;
        };
        let expenses = db.revision_expenses(check.currency_id)?;
        rows.push(CheckRow {
            currency_id: check.currency_id,
            code: currency.code,
            symbol: currency.symbol,
            subdivision: currency.subdivision,
            journal: check.journal_minor,
            accounts: check.accounts_minor,
            net: plan_net_revisions(&expenses, check.diff_minor()),
        });
    }
    rows.sort_by(|a, b| a.code.cmp(&b.code));
    Ok(Report { lines, rows })
}

/// Level the journal with one revision for today; the earlier ones of today are replaced.
fn add_revision(db: &FinanceDb, currency_id: i64) -> Result<()> {
    let today = CivilDate::today().format();
    for id in db.revision_ids_on_date(currency_id, &today)? {
        db.delete_transaction(id)?;
    }
    let report = compare(db)?;
    let row = report
        .rows
        .iter()
        .find(|row| row.currency_id == currency_id);
    match row {
        Some(row) if row.diff() != 0 => insert_revision(db, row, row.diff()),
        _ => Ok(()),
    }
}

fn insert_revision(db: &FinanceDb, row: &CheckRow, diff: i64) -> Result<()> {
    let (name, kind) = if diff > 0 {
        (REVISION_INCOME, 1)
    } else {
        (REVISION_EXPENSE, 0)
    };
    let category = db
        .category_id_by_name_and_type(name, kind)?
        .with_context(|| format!("Category '{name}' not found"))?;
    db.add_transaction(
        minor_to_major(diff.abs(), row.subdivision),
        &format!("Revision for {}", row.code),
        category,
        row.currency_id,
        &CivilDate::today().format(),
        "revision",
    )
}

fn net_revisions(db: &FinanceDb, row: &CheckRow) -> Result<()> {
    let Some((ids, rest)) = &row.net else {
        return Ok(());
    };
    for id in ids {
        db.delete_transaction(*id)?;
    }
    if *rest > 0 {
        insert_revision(db, row, -rest)?;
    }
    Ok(())
}

struct CheckView {
    path: PathBuf,
    root: PathBuf,
    report: Report,
    /// Called after a revision, so the tracker shows it.
    changed: Box<dyn Fn(&mut App)>,
    scroll: ScrollHandle,
    focus: FocusHandle,
}
dialog_view!(CheckView);

impl CheckView {
    fn apply(
        &mut self,
        change: impl FnOnce(&FinanceDb, &CheckView) -> Result<()>,
        cx: &mut Context<Self>,
    ) {
        let dark = Theme::global(cx).is_dark();
        let result = FinanceDb::open(self.path.clone(), &self.root).and_then(|db| {
            db.in_transaction(|| change(&db, self))?;
            compare(&db)
        });
        match result {
            Ok(report) => self.report = report,
            Err(err) => open_message(cx, dark, TITLE, &format!("{err:#}")),
        }
        (self.changed)(cx);
        cx.notify();
    }

    fn ask_net(&mut self, index: usize, cx: &mut Context<Self>) {
        let row = &self.report.rows[index];
        let Some((ids, rest)) = &row.net else {
            return;
        };
        let after = if *rest > 0 {
            format!(
                "Add Revision Expense {}.",
                with_currency(&row.money(*rest), &row.symbol)
            )
        } else {
            "No new revision will be added.".into()
        };
        let text = format!(
            "Delete {} revision(s) ({} {}) to net the balance difference?\n{after}",
            ids.len(),
            with_currency(&row.money(row.diff() + rest), &row.symbol),
            row.code
        );
        let view = cx.entity();
        let dark = Theme::global(cx).is_dark();
        open_question(cx, dark, "Net revisions", &text, YES_NO, move |cx, yes| {
            if yes {
                view.update(cx, |this, cx| {
                    this.apply(|db, this| net_revisions(db, &this.report.rows[index]), cx);
                });
            }
        });
    }

    fn text(&self) -> String {
        let mut out = String::new();
        for (label, value) in &self.report.lines {
            out.push_str(&format!("{label}: {value}\n"));
        }
        out.push_str("\nCurrency\tJournal\tAccounts\tDiff (accounts - journal)\n");
        for row in &self.report.rows {
            out.push_str(&format!(
                "{} ({})\t{}\t{}\t{}\n",
                row.code,
                row.symbol,
                row.money(row.journal),
                row.money(row.accounts),
                row.money(row.diff())
            ));
        }
        out
    }

    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let p = Palette::from_dark(dark);
        let lines = self.report.lines.iter().map(|(label, value)| {
            h_flex()
                .w_full()
                .gap_3()
                .text_sm()
                .child(
                    div()
                        .w(px(400.))
                        .flex_shrink_0()
                        .text_color(p.text_secondary)
                        .child(format!("{label}:")),
                )
                .child(
                    div()
                        .w(px(180.))
                        .text_right()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(value.clone()),
                )
        });
        let rows = self.report.rows.iter().enumerate().map(|(index, row)| {
            let diff = row.diff();
            let color = if diff == 0 { p.text } else { p.danger };
            let currency_id = row.currency_id;
            let action = grid::cell(&COLS[4]).child(if diff == 0 {
                div().text_sm().text_color(p.text_secondary).child("-")
            } else {
                h_flex()
                    .gap_2()
                    .child(
                        Button::new(("fin-revision", index))
                            .icon(LucideIcon::Plus)
                            .label("Add revision")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.apply(move |db, _| add_revision(db, currency_id), cx);
                            })),
                    )
                    .when(row.net.is_some(), |el| {
                        el.child(
                            Button::new(("fin-net", index))
                                .icon(LucideIcon::Calculator)
                                .label("Net revisions")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.ask_net(index, cx);
                                })),
                        )
                    })
            });
            grid::line()
                .min_h(px(40.))
                .child(grid::text(
                    &COLS[0],
                    format!("{} ({})", row.code, row.symbol),
                    p.text,
                ))
                .child(grid::text(&COLS[1], row.money(row.journal), p.text))
                .child(grid::text(&COLS[2], row.money(row.accounts), p.text))
                .child(grid::text(&COLS[3], row.money(diff), color))
                .child(action)
        });
        v_flex()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(crate::text_result::close_on_escape)
            .bg(crate::dialog_chrome::fill(cx))
            .child(crate::dialog_chrome::title_bar(
                format!("{TITLE} - Harrix Swiss Knife"),
                window,
                cx,
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap_3()
                    .child(v_flex().flex_shrink_0().gap_1().children(lines))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_h_0()
                            .rounded_md()
                            .border_1()
                            .border_color(p.border)
                            .child(grid::header(&COLS, &p))
                            .child(crate::scroll_pane::vertical(
                                "fin-check-rows",
                                &self.scroll,
                                v_flex().w_full().children(rows),
                            )),
                    )
                    .child(
                        h_flex()
                            .flex_shrink_0()
                            .justify_between()
                            .child(
                                Button::new("fin-check-copy")
                                    .icon(LucideIcon::ClipboardCopy)
                                    .label("Copy")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        crate::text_result::copy_with_toast(cx, this.text());
                                    })),
                            )
                            .child(
                                Button::new("fin-check-close")
                                    .icon(LucideIcon::X)
                                    .label("Close")
                                    .on_click(|_, window, _| window.remove_window()),
                            ),
                    ),
            )
    }
}

pub fn show(
    cx: &mut App,
    dark: bool,
    path: PathBuf,
    root: PathBuf,
    report: Report,
    changed: impl Fn(&mut App) + 'static,
) {
    open_dialog_with(cx, dark, TITLE, 940., 580., move |focus, _, _| CheckView {
        path,
        root,
        report,
        changed: Box::new(changed),
        scroll: ScrollHandle::new(),
        focus,
    });
}
