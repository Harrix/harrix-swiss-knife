//! Exchange Rates tab: commands, the table with its filter, and the chart.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectState};
use gpui_kit::component::{Disableable as _, IndexPath};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::db::{FinanceDb, RateRow};
use super::format::{display_rate, parse_amount};
use super::grid::{self, Col};
use super::plot::{sparse_indexes, LabelMode, LabelPoints, LinePlot, PlotLine, PlotPoint};
use super::{fx, DateTarget, FinanceView, Palette};
use super::{spin_field, Spin};
use crate::dialog_parts::{open_message, open_question, YES_NO};
use crate::field_chrome::field_fill;
use crate::identity_menu::{div, h_flex, v_flex, IdentityDiv};
use crate::soft_calendar::CivilDate;

const ALL: &str = "All currencies";
const ROW_H: f32 = 30.;
const COLS: [Col; 5] = [
    grid::fixed("ID", 60.),
    grid::fixed("From", 50.),
    grid::fixed("To", 50.),
    grid::amount("Rate", 100.),
    grid::grow("Date"),
];
const CHART_COLOR: u32 = 0x3A_78_BC;

/// Controls of the chart and of the Update Rate row; the table has its own filter.
pub(super) struct RateState {
    pub update_currency: Entity<SelectState<SearchableVec<String>>>,
    pub chart_currency: Entity<SelectState<SearchableVec<String>>>,
    plot: Option<LinePlot>,
    note: String,
    /// Rates are being downloaded.
    pub updating: bool,
}

impl RateState {
    pub fn new(window: &mut Window, cx: &mut Context<FinanceView>) -> Self {
        let mut select =
            || cx.new(|cx| SelectState::new(SearchableVec::new(Vec::new()), None, window, cx));
        let (update_currency, chart_currency) = (select(), select());
        FinanceView::on_select(&update_currency, window, cx, |this, window, cx| {
            this.sync_rate_value(window, cx);
        });
        FinanceView::on_select(&chart_currency, window, cx, |this, _, cx| {
            this.reload_rate_chart(cx);
        });
        Self {
            update_currency,
            chart_currency,
            plot: None,
            note: String::new(),
            updating: false,
        }
    }
}

fn text(label: &'static str, p: &Palette) -> IdentityDiv {
    div()
        .flex_shrink_0()
        .text_sm()
        .whitespace_nowrap()
        .text_color(p.text)
        .child(label)
}

fn sized(width: f32, field: impl IntoElement) -> IdentityDiv {
    div().w(px(width)).flex_shrink_0().child(field)
}

fn grow(field: impl IntoElement) -> IdentityDiv {
    div().flex_1().min_w_0().child(field)
}

impl FinanceView {
    /// Fill the currency lists again and keep what was chosen in them.
    pub(super) fn reload_rate_currencies(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let codes: Vec<String> = self
            .currencies
            .iter()
            .map(|currency| currency.code.clone())
            .filter(|code| code != "USD")
            .collect();
        let mut with_all = vec![ALL.to_string()];
        with_all.extend(codes.iter().cloned());
        // Rates are to USD, so the default currency is shown first when it is another one.
        for (select, items) in [
            (&self.rates_currency, &with_all),
            (&self.rate_view.update_currency, &codes),
            (&self.rate_view.chart_currency, &codes),
        ] {
            let current = Self::selected_text(select, cx);
            let index = items
                .iter()
                .position(|code| *code == current)
                .or_else(|| items.iter().position(|code| *code == self.default_code))
                .unwrap_or(0);
            let index = if current.is_empty() && items[0] == ALL {
                0
            } else {
                index
            };
            select.update(cx, |state, cx| {
                state.set_items(SearchableVec::new(items.clone()), window, cx);
                state.set_selected_index(Some(IndexPath::new(index)), window, cx);
            });
        }
    }

    pub(super) fn reload_rates(&mut self, cx: &mut Context<Self>) {
        self.reload_rates_with(cx, true);
        self.reload_rate_chart(cx);
    }

    pub(super) fn reload_rates_with(&mut self, cx: &mut Context<Self>, reset: bool) {
        if reset {
            self.rates_limit = self.initial_count;
            self.rates_scroll.set_offset(point(px(0.), px(0.)));
        }
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let code = Self::selected_text(&self.rates_currency, cx);
        let currency = (!code.is_empty() && code != ALL).then_some(code);
        let from = self.rates_from.read(cx).value().trim().to_string();
        let to = self.rates_to.read(cx).value().trim().to_string();
        let limit = self.rates_limit;
        self.rates = db
            .rates(currency.as_deref(), Some(&from), Some(&to), limit)
            .unwrap_or_default();
        self.rates_has_more = self.rates.len() as i64 >= limit;
        cx.notify();
    }

    /// Everything that depends on rates, after they changed.
    fn after_rates_change(&mut self, cx: &mut Context<Self>) {
        self.ledger = None;
        self.reload_rates(cx);
        self.reload_transactions(cx);
        self.reload_summaries();
        self.reload_accounts();
        self.reload_exchanges();
        self.reload_chart(cx);
        self.reload_report();
        cx.notify();
    }

    pub(super) fn reload_rate_chart(&mut self, cx: &mut Context<Self>) {
        self.plot_hover = None;
        self.rate_view.plot = None;
        self.rate_view.note.clear();
        cx.notify();
        let code = Self::selected_text(&self.rate_view.chart_currency, cx);
        let from = self.rate_chart_from.read(cx).value().trim().to_string();
        let to = self.rate_chart_to.read(cx).value().trim().to_string();
        let Some((first, last)) = CivilDate::parse(&from).zip(CivilDate::parse(&to)) else {
            self.rate_view.note = "The date must look like 2026-01-31.".into();
            return;
        };
        if first.day_number() > last.day_number() {
            self.rate_view.note = "Start date cannot be after end date.".into();
            return;
        }
        let rows: Vec<(String, f64)> = self
            .db
            .as_ref()
            .and_then(|db| db.rate_series(&code, Some(&from), Some(&to)).ok())
            .unwrap_or_default()
            .into_iter()
            .filter(|(_, rate)| *rate > 0.)
            .map(|(date, rate)| (date, display_rate(rate)))
            .collect();
        if rows.is_empty() {
            self.rate_view.note = "No exchange rate data for the selected period".into();
            return;
        }
        let name = self
            .currencies
            .iter()
            .find(|currency| currency.code == code)
            .map_or(code.clone(), |currency| currency.name.clone());
        let x = |date: &str| CivilDate::parse(date).map_or(0., |date| f64::from(date.day_number()));
        let values = || rows.iter().map(|(_, rate)| *rate);
        let caption = format!(
            "Min: {:.4} | Max: {:.4} | Avg: {:.4}",
            values().fold(f64::MAX, f64::min),
            values().fold(f64::MIN, f64::max),
            values().sum::<f64>() / rows.len() as f64
        );
        let find = |better: fn(f64, f64) -> bool| {
            (1..rows.len()).fold(0, |best, index| {
                if better(rows[index].1, rows[best].1) {
                    index
                } else {
                    best
                }
            })
        };
        let (last, min, max) = (rows.len() - 1, find(|a, b| a < b), find(|a, b| a > b));
        // As Python: the ends, the minimum, and the maximum.
        let label = |index: usize| {
            let (date, rate) = &rows[index];
            match index {
                0 => format!("{rate:.6} ({date})"),
                _ if index == last => format!("{rate:.6}"),
                _ if index == min => format!("MIN: {rate:.6} ({date})"),
                _ if index == max => format!("MAX: {rate:.6} ({date})"),
                _ => String::new(),
            }
        };
        self.rate_view.plot = Some(LinePlot {
            title: format!("Exchange Rate: {code} to USD ({name})"),
            x_title: "Date".into(),
            y_title: format!("Exchange Rate ({code} to USD)"),
            divisor: 1.,
            x_ticks: sparse_indexes(rows.len())
                .into_iter()
                .map(|index| (x(&rows[index].0), rows[index].0.clone()))
                .collect(),
            zero_line: false,
            level: None,
            legend: false,
            lines: vec![PlotLine {
                label: code,
                color: CHART_COLOR,
                width: 2.,
                dashed: false,
                negative: None,
                labels: LabelPoints::Marked,
                points: rows
                    .iter()
                    .enumerate()
                    .map(|(index, (date, rate))| PlotPoint {
                        x: x(date),
                        y: *rate,
                        text: label(index),
                        tip: format!("{date}\n{rate:.4}"),
                    })
                    .collect(),
            }],
            caption: vec![caption],
        });
    }

    /// Show the stored rate of the chosen currency and date in the Update Rate field.
    pub(super) fn sync_rate_value(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let code = Self::selected_text(&self.rate_view.update_currency, cx);
        let date = self.rate_update_date.read(cx).value().trim().to_string();
        let stored = self
            .db
            .as_ref()
            .and_then(|db| db.rate_exact(&code, &date).ok().flatten())
            .unwrap_or(0.);
        self.rate_update_value.update(cx, |state, cx| {
            state.set_value(format!("{stored:.6}"), window, cx);
        });
        cx.notify();
    }

    fn select_rate(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        self.selected_rate = Some(id);
        let Some(row) = self.rates.iter().find(|row| row.id == id).cloned() else {
            return;
        };
        let mut codes = self.currencies.iter().filter(|row| row.code != "USD");
        if let Some(index) = codes.position(|currency| currency.code == row.to_code) {
            self.rate_view.update_currency.update(cx, |state, cx| {
                state.set_selected_index(Some(IndexPath::new(index)), window, cx);
            });
        }
        self.rate_update_date
            .update(cx, |state, cx| state.set_value(row.date, window, cx));
        self.sync_rate_value(window, cx);
    }

    fn update_rate(&mut self, cx: &mut Context<Self>) {
        let dark = self.dark;
        let code = Self::selected_text(&self.rate_view.update_currency, cx);
        if code.is_empty() {
            return open_message(cx, dark, "Error", "Please select a currency.");
        }
        let date = self.rate_update_date.read(cx).value().trim().to_string();
        if CivilDate::parse(&date).is_none() {
            return open_message(cx, dark, "Error", "The date must look like 2026-01-31.");
        }
        let rate = parse_amount(&self.rate_update_value.read(cx).value()).unwrap_or(0.);
        if rate <= 0. {
            return open_message(cx, dark, "Error", "Exchange rate must be greater than 0.");
        }
        let view = cx.entity();
        let title = "Confirm Exchange Rate Update";
        let question = format!(
            "Update exchange rate for {code} on {date} to {rate:.6}?\n\nThis action will overwrite any existing rate for this currency and date."
        );
        open_question(cx, dark, title, &question, YES_NO, move |cx, yes| {
            if !yes {
                return;
            }
            view.update(cx, |this, cx| {
                let result = this
                    .db
                    .as_ref()
                    .map(|db| db.update_rate(&code, &date, rate));
                match result {
                    Some(Err(err)) => {
                        let text = format!("Failed to update exchange rate: {err:#}");
                        open_message(cx, dark, "Error", &text);
                    }
                    _ => {
                        let text =
                            format!("Exchange rate for {code} on {date} updated to {rate:.6}.");
                        open_message(cx, dark, "Update Successful", &text);
                    }
                }
                this.after_rates_change(cx);
            });
        });
    }

    fn ask_delete_rates(&mut self, cx: &mut Context<Self>) {
        let dark = self.dark;
        let days = self.rate_days.read(cx).value().trim().parse::<i64>();
        let days = days.unwrap_or(0);
        if days <= 0 {
            let text = "Number of days must be greater than 0.";
            return open_message(cx, dark, "Invalid Input", text);
        }
        let view = cx.entity();
        let question = format!(
            "Are you sure you want to delete exchange rates for the last {days} days?\n\nThis action cannot be undone."
        );
        open_question(
            cx,
            dark,
            "Confirm Deletion",
            &question,
            YES_NO,
            move |cx, yes| {
                if !yes {
                    return;
                }
                view.update(cx, |this, cx| {
                let Some(db) = this.db.as_ref() else {
                    return;
                };
                let (title, text) = match db.delete_rates_last_days(days) {
                    Ok(0) => (
                        "No Records Found",
                        format!("No exchange rate records were found for the last {days} days."),
                    ),
                    Ok(count) => (
                        "Deletion Successful",
                        format!("Successfully deleted {count} exchange rate records for the last {days} days."),
                    ),
                    Err(err) => (
                        "Deletion Failed",
                        format!("Failed to delete exchange rate records: {err:#}"),
                    ),
                };
                open_message(cx, dark, title, &text);
                this.after_rates_change(cx);
            });
            },
        );
    }

    /// Download missing rates in the background; `shown` tells about it with a toast.
    pub(super) fn update_rates(&mut self, shown: bool, cx: &mut Context<Self>) {
        let Some(path) = self.db.as_ref().map(|db| db.path.clone()) else {
            return;
        };
        if self.rate_view.updating {
            return;
        }
        self.rate_view.updating = true;
        self.rates_note = "Updating exchange rates…".into();
        cx.notify();
        let root = self.project_root.clone();
        let job = move || {
            FinanceDb::open(path, &root)
                .and_then(|db| fx::update_missing_rates(&db))
                .map_err(|err| format!("{err:#}"))
        };
        let view = cx.entity();
        let done = move |cx: &mut App, answer: Option<Result<String, String>>| {
            view.update(cx, |this, cx| {
                this.rate_view.updating = false;
                let dark = this.dark;
                this.rates_note = match answer {
                    None => "Exchange rate update cancelled".into(),
                    Some(Ok(text)) => {
                        if shown {
                            open_message(cx, dark, "Exchange Rates", &text);
                        }
                        text
                    }
                    Some(Err(err)) => {
                        if shown {
                            open_message(cx, dark, "Exchange Rates", &err);
                        }
                        format!("Rate update failed: {err}")
                    }
                };
                this.after_rates_change(cx);
            });
        };
        if shown {
            crate::markdown::template_ai::run(cx, "Updating exchange rates…", job, done);
            return;
        }
        cx.spawn(async move |_, cx| {
            let answer = cx.background_executor().spawn(async move { job() }).await;
            cx.update(|cx| done(cx, Some(answer)));
        })
        .detach();
    }

    /// Rates of yesterday are missing: get them when the window opens.
    pub(super) fn start_startup_rates(&mut self, cx: &mut Context<Self>) {
        if std::env::var_os("HSK_SKIP_STARTUP_RATES").is_some() {
            return;
        }
        match self.db.as_ref().map(fx::rates_need_update) {
            Some(Ok(true)) => self.update_rates(false, cx),
            Some(Err(err)) => self.rates_note = format!("Rate check failed: {err:#}"),
            _ => {}
        }
    }

    fn clear_rates_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.rates_currency.update(cx, |state, cx| {
            state.set_selected_index(Some(IndexPath::new(0)), window, cx);
        });
        self.fill_rate_dates(window, cx);
        self.reload_rates_with(cx, true);
    }

    /// The table shows the rates from the first transaction until today, as the chart.
    pub(super) fn fill_rate_dates(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let today = CivilDate::today().format();
        let first = self.first_date();
        let from = [&self.rates_from, &self.rate_chart_from];
        for (input, value) in from
            .into_iter()
            .map(|input| (input, first.clone()))
            .chain([(&self.rates_to, today)])
        {
            input.update(cx, |state, cx| state.set_value(value, window, cx));
        }
    }

    fn first_date(&self) -> String {
        self.db
            .as_ref()
            .and_then(|db| db.earliest_transaction_date().ok().flatten())
            .unwrap_or_else(|| CivilDate::today().format())
    }

    fn set_rate_range(&mut self, from: String, window: &mut Window, cx: &mut Context<Self>) {
        let today = CivilDate::today().format();
        for (input, value) in [(&self.rate_chart_from, from), (&self.rate_chart_to, today)] {
            input.update(cx, |state, cx| state.set_value(value, window, cx));
        }
        self.reload_rate_chart(cx);
    }

    fn rate_commands(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let fill = field_fill(cx);
        let line = || h_flex().w_full().gap_2().items_center();
        let body = v_flex()
            .gap_2()
            .child(
                line()
                    .child(grow(
                        Button::new("fin-rates-update")
                            .w_full()
                            .primary()
                            .icon(LucideIcon::RefreshCw)
                            .label("Update")
                            .disabled(self.rate_view.updating)
                            .on_click(cx.listener(|this, _, _, cx| this.update_rates(true, cx))),
                    ))
                    .child(grow(
                        Button::new("fin-rates-refresh")
                            .w_full()
                            .icon(LucideIcon::Table)
                            .label("Refresh table")
                            .on_click(cx.listener(|this, _, _, cx| this.reload_rates(cx))),
                    )),
            )
            .child(
                line()
                    .child(text("Delete the last", p))
                    .child(grow(spin_field(
                        "fin-rate-days",
                        &self.rate_days,
                        Spin::new(1., 0).min(1.),
                        p,
                        cx,
                    )))
                    .child(text("days", p))
                    .child(
                        Button::new("fin-rates-delete")
                            .icon(LucideIcon::Trash)
                            .label("Delete")
                            .on_click(cx.listener(|this, _, _, cx| this.ask_delete_rates(cx))),
                    ),
            )
            .child(
                line()
                    .child(text("For", p))
                    .child(sized(
                        96.,
                        Select::new(&self.rate_view.update_currency).bg(fill),
                    ))
                    .child(grow(self.date_field(
                        "fin-rate-upd",
                        DateTarget::RateUpdate,
                        &self.rate_update_date,
                        window,
                        p,
                        cx,
                    ))),
            )
            .child(
                line()
                    .child(text("new rate", p))
                    .child(grow(spin_field(
                        "fin-rate-value",
                        &self.rate_update_value,
                        Spin::new(0.01, 6),
                        p,
                        cx,
                    )))
                    .child(
                        Button::new("fin-rate-save")
                            .icon(LucideIcon::Pencil)
                            .label("Update rate")
                            .on_click(cx.listener(|this, _, _, cx| this.update_rate(cx))),
                    ),
            );
        Self::group("Commands", p, body)
    }

    fn rate_filter(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let line = || h_flex().w_full().gap_2().items_center();
        let body = v_flex()
            .gap_2()
            .child(
                line()
                    .child(sized(64., text("Currency:", p)))
                    .child(grow(Select::new(&self.rates_currency).bg(field_fill(cx)))),
            )
            .child(
                line()
                    .child(sized(64., text("Date:", p)))
                    .child(grow(self.date_field(
                        "fin-rates-from",
                        DateTarget::RatesFrom,
                        &self.rates_from,
                        window,
                        p,
                        cx,
                    )))
                    .child(text("to", p))
                    .child(grow(self.date_field(
                        "fin-rates-to",
                        DateTarget::RatesTo,
                        &self.rates_to,
                        window,
                        p,
                        cx,
                    )))
                    .child(
                        Button::new("fin-rates-clear")
                            .icon(LucideIcon::Eraser)
                            .tooltip("Clear Filter")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.clear_rates_filter(window, cx);
                            })),
                    ),
            );
        Self::group("Table filter", p, body)
    }

    fn rate_row(
        &self,
        row: &RateRow,
        odd_day: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = row.id;
        let selected = self.selected_rate == Some(id);
        let cells = [
            (id.to_string(), p.text_secondary),
            (row.to_code.clone(), p.text),
            (row.from_code.clone(), p.text),
            (
                super::format::format_amount(display_rate(row.rate), true, 6),
                p.text,
            ),
            (row.date.clone(), p.text),
        ];
        grid::row(selected, p)
            .id(("fin-rate", id as usize))
            .h_full()
            .rounded_none()
            .when(!selected, |el| el.bg(grid::band(odd_day, self.dark)))
            .on_click(cx.listener(move |this, _, window, cx| this.select_rate(id, window, cx)))
            .children(
                COLS.iter()
                    .zip(cells)
                    .map(|(col, (text, color))| grid::text(col, text, color)),
            )
            .into_any_element()
    }

    fn rate_toolbar(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        type Start = fn(&FinanceView) -> String;
        let ranges: [(&'static str, LucideIcon, &'static str, Start); 3] = [
            (
                "fin-rates-month",
                LucideIcon::Calendar,
                "Last month",
                |_| CivilDate::today().add_months(-1).format(),
            ),
            (
                "fin-rates-year",
                LucideIcon::CalendarRange,
                "Last year",
                |_| CivilDate::today().add_months(-12).format(),
            ),
            ("fin-rates-all", LucideIcon::Infinity, "All time", |this| {
                this.first_date()
            }),
        ];
        h_flex()
            .w_full()
            .flex_shrink_0()
            .flex_wrap()
            .gap_2()
            .items_center()
            .child(text("Currency", p))
            .child(sized(
                96.,
                Select::new(&self.rate_view.chart_currency).bg(field_fill(cx)),
            ))
            .child(text("From:", p))
            .child(sized(
                148.,
                self.date_field(
                    "fin-rate-chart-from",
                    DateTarget::RateChartFrom,
                    &self.rate_chart_from,
                    window,
                    p,
                    cx,
                ),
            ))
            .child(text("To:", p))
            .child(sized(
                148.,
                self.date_field(
                    "fin-rate-chart-to",
                    DateTarget::RateChartTo,
                    &self.rate_chart_to,
                    window,
                    p,
                    cx,
                ),
            ))
            .children(ranges.map(|(id, icon, label, start)| {
                Button::new(id)
                    .icon(icon)
                    .label(label)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let from = start(this);
                        this.set_rate_range(from, window, cx);
                    }))
            }))
    }

    pub(super) fn render_rates(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.request_rates_autoload(window, cx);
        // Rows of the same day share a background.
        let mut odd = false;
        let bands: Vec<bool> = (0..self.rates.len())
            .map(|index| {
                if index > 0 && self.rates[index].date != self.rates[index - 1].date {
                    odd = !odd;
                }
                odd
            })
            .collect();
        let table = crate::scroll_pane::vertical(
            "fin-rates-table",
            &self.rates_scroll,
            crate::scroll_pane::rows(
                &self.rates_scroll,
                window,
                ROW_H,
                self.rates.len(),
                |index| self.rate_row(&self.rates[index], bands[index], p, cx),
            ),
        )
        .into_any_element();
        let left = v_flex()
            .size_full()
            .gap_2()
            .child(self.rate_commands(window, p, cx).into_any_element())
            .child(self.rate_filter(window, p, cx).into_any_element())
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .child(grid::header(&COLS, p))
                    .child(table),
            );
        let chart = match &self.rate_view.plot {
            Some(plot) => super::plot::line_plot(self.plot_hover, 0, plot, LabelMode::Auto, p, cx),
            None => super::plot::message(&self.rate_view.note, p),
        };
        let right = v_flex()
            .size_full()
            .gap_2()
            .child(self.rate_toolbar(window, p, cx).into_any_element())
            .child(chart);
        self.panes("fin-rates-panes", 3, self.rates_w, left, right, p, cx)
    }
}
