//! Dialogs of the Finance tracker: accounts, exchanges, dates, amounts, and purchases.

use std::sync::mpsc::Sender;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::radio::Radio;
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectState};
use gpui_kit::component::theme::Theme;
use gpui_kit::component::{Disableable as _, IndexPath};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::format::{format_comma_amount, parse_amount, with_currency};
use super::grid::{self, Col};
use super::series::YearStart;
use super::{Palette, MONTHS_FULL};
use crate::dialog_parts::{
    dialog_shell, finish, main_text, muted_text, open_dialog_with, open_message, open_question,
    primary_ok_with, wait_result, DialogKey, YES_NO,
};
use crate::field_chrome::field_fill;
use crate::identity_menu::{div, h_flex, v_flex, IdentityDiv};
use crate::markdown::date_field::DateField;
use crate::soft_calendar::{days_in_month, CivilDate};

pub(crate) type Choice = Entity<SelectState<SearchableVec<String>>>;

const GREEN: u32 = 0x2E_7D_32;
const RED: u32 = 0xC6_28_28;

/// `Render` through the shared window identity menu.
macro_rules! dialog_view {
    ($view:ty) => {
        impl Render for $view {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let content = self.content(window, cx);
                crate::identity_menu::attach(window, cx, content)
            }
        }
    };
}
pub(crate) use dialog_view;

pub(crate) fn choice<V: 'static>(
    items: Vec<String>,
    selected: usize,
    window: &mut Window,
    cx: &mut Context<V>,
) -> Choice {
    cx.new(|cx| {
        SelectState::new(
            SearchableVec::new(items),
            Some(IndexPath::new(selected)),
            window,
            cx,
        )
    })
}

pub(crate) fn chosen(select: &Choice, cx: &App) -> usize {
    select
        .read(cx)
        .selected_index(cx)
        .map_or(0, |index| index.row)
}

pub(crate) fn line_input<V: 'static>(
    value: &str,
    hint: &'static str,
    window: &mut Window,
    cx: &mut Context<V>,
) -> Entity<InputState> {
    let value = value.to_string();
    cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder(hint)
            .default_value(value)
    })
}

pub(crate) fn row(label: &'static str, field: impl IntoElement) -> IdentityDiv {
    h_flex()
        .w_full()
        .flex_shrink_0()
        .gap_2()
        .items_center()
        .child(div().w(px(110.)).flex_shrink_0().text_sm().child(label))
        .child(div().flex_1().min_w_0().child(field))
}

pub(crate) fn body(dark: bool) -> IdentityDiv {
    v_flex()
        .w_full()
        .min_h_0()
        .p_3()
        .gap_3()
        .text_color(main_text(dark))
}

pub(crate) fn cancel_button() -> Button {
    Button::new("fin-form-cancel")
        .icon(LucideIcon::X)
        .label("Cancel")
        .on_click(|_, window, _| window.remove_window())
}

pub(crate) fn buttons() -> IdentityDiv {
    h_flex().w_full().flex_shrink_0().justify_end().gap_2()
}

/// Enter and Escape for a form; the arrows do nothing.
pub(crate) fn form_key<V: 'static>(
    accept: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
    cx: &mut Context<V>,
) -> impl Fn(&DialogKey, &mut Window, &mut App) + 'static {
    let view = cx.entity();
    move |key, window, cx| match key {
        DialogKey::Accept => view.update(cx, |this, cx| accept(this, window, cx)),
        DialogKey::Cancel => window.remove_window(),
        DialogKey::Move(_) => {}
    }
}

pub(crate) fn accept_on_enter<V: 'static>(
    inputs: &[&Entity<InputState>],
    accept: fn(&mut V, &mut Window, &mut Context<V>),
    window: &mut Window,
    cx: &mut Context<V>,
) {
    for input in inputs {
        cx.subscribe_in(*input, window, move |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                accept(this, window, cx);
            }
        })
        .detach();
    }
}

pub fn capitalize_first(text: &str) -> String {
    let mut chars = text.trim().chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

// Year start

struct YearStartView {
    month: Choice,
    day: Choice,
    focus: FocusHandle,
    tx: Sender<YearStart>,
}
dialog_view!(YearStartView);

impl YearStartView {
    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let month = chosen(&self.month, cx) as u32 + 1;
        // A leap year, so 29 February can be chosen; other years clamp it.
        let day = (chosen(&self.day, cx) as u32 + 1).min(days_in_month(2024, month));
        finish(&self.tx, YearStart { month, day }, window);
    }

    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let fill = field_fill(cx);
        let content = body(dark)
            .child(div().text_sm().child(
                "Choose the day and month when each comparison year begins.\nFor example, 1 September for a school year.",
            ))
            .child(row("Day:", Select::new(&self.day).bg(fill)))
            .child(row("Month:", Select::new(&self.month).bg(fill)))
            .child(buttons().child(cancel_button()).child(primary_ok_with(
                "OK",
                cx.listener(|this, _, window, cx| this.accept(window, cx)),
            )));
        let on_key = form_key(Self::accept, cx);
        let focus = self.focus.clone();
        dialog_shell("Year start date", content, 400., &focus, on_key, window, cx)
    }
}

pub fn ask_year_start(
    cx: &mut App,
    dark: bool,
    current: YearStart,
    then: impl FnOnce(&mut App, YearStart) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let build = move |focus, window: &mut Window, cx: &mut Context<YearStartView>| {
        let days = (1..=31).map(|day: u32| day.to_string()).collect();
        let months = MONTHS_FULL.map(str::to_string).to_vec();
        YearStartView {
            day: choice(days, current.day as usize - 1, window, cx),
            month: choice(months, current.month as usize - 1, window, cx),
            focus,
            tx,
        }
    };
    open_dialog_with(cx, dark, "Year start date", 440., 240., build);
    wait_result(cx, rx, |cx, answer| {
        if let Some(answer) = answer {
            then(cx, answer);
        }
    });
}

// Date

struct DateView {
    title: String,
    prompt: String,
    date: Entity<DateField>,
    focus: FocusHandle,
    tx: Sender<String>,
}
dialog_view!(DateView);

impl DateView {
    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.date.read(cx).text(cx);
        match CivilDate::parse(&text) {
            Some(date) => finish(&self.tx, date.format(), window),
            None => bad_date(cx),
        }
    }

    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let content = body(dark)
            .child(div().text_sm().child(self.prompt.clone()))
            .child(self.date.clone())
            .child(buttons().child(cancel_button()).child(primary_ok_with(
                "OK",
                cx.listener(|this, _, window, cx| this.accept(window, cx)),
            )));
        let on_key = form_key(Self::accept, cx);
        let focus = self.focus.clone();
        dialog_shell(&self.title, content, 400., &focus, on_key, window, cx)
    }
}

pub(crate) fn bad_date(cx: &mut App) {
    let dark = Theme::global(cx).is_dark();
    open_message(cx, dark, "Error", "The date must look like 2026-01-31.");
}

pub fn ask_date(
    cx: &mut App,
    dark: bool,
    noun: &str,
    count: usize,
    current: String,
    then: impl FnOnce(&mut App, String) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let (title, prompt) = if count == 1 {
        (
            "Change date".to_string(),
            format!("New date for this {noun}:"),
        )
    } else {
        (
            format!("Change date for selected {noun}s"),
            format!("New date for {count} {noun}s:"),
        )
    };
    let window_title = title.clone();
    open_dialog_with(
        cx,
        dark,
        &window_title,
        480.,
        180.,
        move |focus, window, cx| {
            let date = date_field(&current, window, cx);
            DateView {
                title,
                prompt,
                date,
                focus,
                tx,
            }
        },
    );
    wait_result(cx, rx, |cx, answer| {
        if let Some(answer) = answer {
            then(cx, answer);
        }
    });
}

pub(crate) fn date_field<V: 'static>(
    value: &str,
    window: &mut Window,
    cx: &mut Context<V>,
) -> Entity<DateField> {
    cx.new(|cx| {
        let mut field = DateField::new(window, cx);
        field.set_text(value, window, cx);
        field
    })
}

// Amount expression

struct ExpressionView {
    input: Entity<InputState>,
    focus: FocusHandle,
    tx: Sender<f64>,
}
dialog_view!(ExpressionView);

/// Largest amount the expression may give, as in Python.
const MAX_AMOUNT: f64 = 999_999.99;

fn evaluate(text: &str) -> Result<f64, String> {
    if text.trim().is_empty() {
        return Err("Enter an expression".into());
    }
    let value = parse_amount(text).filter(|value| value.is_finite());
    match value {
        None => Err("Error: Invalid expression".into()),
        Some(value) if value < 0. => Err(format!("Error: Result {value} is below minimum 0")),
        Some(value) if value > MAX_AMOUNT => Err(format!(
            "Error: Result {value} is above maximum {MAX_AMOUNT}"
        )),
        Some(value) => Ok(value),
    }
}

impl ExpressionView {
    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Ok(value) = evaluate(&self.input.read(cx).value()) {
            finish(&self.tx, value, window);
        }
    }

    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let text = self.input.read(cx).value().to_string();
        let result = evaluate(&text);
        let ready = result.is_ok();
        let (color, note) = match result {
            Ok(value) => (
                rgb(if dark { 0x81_C7_84 } else { GREEN }),
                format!("= {}", super::plot::trimmed(value)),
            ),
            Err(error) if text.trim().is_empty() => (muted_text(dark), error),
            Err(error) => (rgb(if dark { 0xE5_73_73 } else { RED }), error),
        };
        let content = body(dark)
            .child(div().text_sm().child("Expression:"))
            .child(Input::new(&self.input).w_full().bg(field_fill(cx)))
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(color)
                    .child(note),
            )
            .child(
                buttons().child(cancel_button()).child(
                    Button::new("fin-expression-ok")
                        .primary()
                        .icon(LucideIcon::CircleCheck)
                        .label("OK")
                        .disabled(!ready)
                        .on_click(cx.listener(|this, _, window, cx| this.accept(window, cx))),
                ),
            );
        let on_key = form_key(Self::accept, cx);
        let focus = self.focus.clone();
        dialog_shell(
            "Calculate Amount",
            content,
            400.,
            &focus,
            on_key,
            window,
            cx,
        )
    }
}

pub fn ask_expression(
    cx: &mut App,
    dark: bool,
    current: String,
    then: impl FnOnce(&mut App, f64) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let build = move |focus, window: &mut Window, cx: &mut Context<ExpressionView>| {
        let input = line_input(&current, "e.g. 6522/2-600", window, cx);
        input.update(cx, |state, cx| state.focus(window, cx));
        cx.observe(&input, |_, _, cx| cx.notify()).detach();
        accept_on_enter(&[&input], ExpressionView::accept, window, cx);
        ExpressionView { input, focus, tx }
    };
    open_dialog_with(cx, dark, "Calculate Amount", 440., 200., build);
    wait_result(cx, rx, |cx, answer| {
        if let Some(answer) = answer {
            then(cx, answer);
        }
    });
}

// Account

#[derive(Clone)]
pub struct AccountValues {
    pub name: String,
    pub balance: f64,
    /// Index in the list of currencies.
    pub currency: usize,
    pub liquid: bool,
    pub cash: bool,
}

pub enum AccountAnswer {
    Save(AccountValues),
    Delete,
}

struct AccountView {
    existing: Option<String>,
    initial: f64,
    name: Entity<InputState>,
    balance: Entity<InputState>,
    expression: Entity<InputState>,
    currency: Choice,
    liquid: bool,
    cash: bool,
    focus: FocusHandle,
    tx: Sender<AccountAnswer>,
}
dialog_view!(AccountView);

impl AccountView {
    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dark = Theme::global(cx).is_dark();
        let name = capitalize_first(&self.name.read(cx).value());
        if name.is_empty() {
            return open_message(cx, dark, "Error", "Account name cannot be empty");
        }
        let Some(balance) = parse_amount(&self.balance.read(cx).value()) else {
            return open_message(cx, dark, "Error", "Balance must be a number");
        };
        let values = AccountValues {
            name,
            balance,
            currency: chosen(&self.currency, cx),
            liquid: self.liquid,
            cash: self.cash,
        };
        finish(&self.tx, AccountAnswer::Save(values), window);
    }

    fn calculate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dark = Theme::global(cx).is_dark();
        let text = self.expression.read(cx).value().to_string();
        if text.trim().is_empty() {
            return open_message(cx, dark, "Error", "Expression is empty");
        }
        match parse_amount(&text) {
            Some(value) => self.balance.update(cx, |state, cx| {
                state.set_value(format!("{value:.2}"), window, cx);
            }),
            None => open_message(cx, dark, "Error", &format!("Invalid expression: {text}")),
        }
        cx.notify();
    }

    fn delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dark = Theme::global(cx).is_dark();
        let name = self.existing.clone().unwrap_or_default();
        let tx = self.tx.clone();
        let handle = window.window_handle();
        open_question(
            cx,
            dark,
            "Confirm Delete",
            &format!("Are you sure you want to delete account '{name}'?"),
            YES_NO,
            move |cx, yes| {
                if yes {
                    let _ = handle.update(cx, |_, window, _| {
                        finish(&tx, AccountAnswer::Delete, window);
                    });
                }
            },
        );
    }

    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let fill = field_fill(cx);
        let delta = parse_amount(&self.balance.read(cx).value()).unwrap_or(0.) - self.initial;
        let (delta, color) = if delta.abs() < 0.005 {
            ("0.00".to_string(), muted_text(dark))
        } else if delta > 0. {
            let green = if dark { 0x81_C7_84 } else { GREEN };
            (format!("+{}", format_comma_amount(delta)), rgb(green))
        } else {
            let red = if dark { 0xE5_73_73 } else { RED };
            (format_comma_amount(delta), rgb(red))
        };
        let content = body(dark)
            .child(row("Name:", Input::new(&self.name).w_full().bg(fill)))
            .child(row("Balance:", Input::new(&self.balance).w_full().bg(fill)))
            .child(div().text_sm().text_right().text_color(color).child(delta))
            .child(row(
                "Expression:",
                h_flex()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Input::new(&self.expression).w_full().bg(fill)),
                    )
                    .child(
                        Button::new("fin-account-equals")
                            .label("=")
                            .tooltip("Calculate expression and set balance")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.calculate(window, cx);
                            })),
                    ),
            ))
            .child(row("Currency:", Select::new(&self.currency).bg(fill)))
            .child(
                Checkbox::new("fin-account-liquid")
                    .label("Liquid")
                    .checked(self.liquid)
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.liquid = *checked;
                        cx.notify();
                    })),
            )
            .child(
                Checkbox::new("fin-account-cash")
                    .label("Cash")
                    .checked(self.cash)
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.cash = *checked;
                        cx.notify();
                    })),
            )
            .child(
                buttons()
                    .child(cancel_button())
                    .when(self.existing.is_some(), |el| {
                        el.child(
                            Button::new("fin-account-delete")
                                .danger()
                                .icon(LucideIcon::Trash)
                                .label("Delete")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.delete(window, cx);
                                })),
                        )
                    })
                    .child(
                        Button::new("fin-account-save")
                            .primary()
                            .icon(LucideIcon::Save)
                            .label("Save")
                            .on_click(cx.listener(|this, _, window, cx| this.accept(window, cx))),
                    ),
            );
        let on_key = form_key(Self::accept, cx);
        let focus = self.focus.clone();
        let title = account_title(self.existing.is_some());
        dialog_shell(title, content, 560., &focus, on_key, window, cx)
    }
}

fn account_title(existing: bool) -> &'static str {
    if existing {
        "Edit Account"
    } else {
        "Add Account"
    }
}

/// Add an account, or edit one: then the dialog can delete it too.
pub fn edit_account(
    cx: &mut App,
    dark: bool,
    existing: bool,
    values: AccountValues,
    currencies: Vec<String>,
    then: impl FnOnce(&mut App, AccountAnswer) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let title = account_title(existing);
    let build = move |focus, window: &mut Window, cx: &mut Context<AccountView>| {
        let balance_text = format!("{:.2}", values.balance);
        let name = line_input(&values.name, "", window, cx);
        let balance = line_input(&balance_text, "0.00", window, cx);
        let expression = line_input(&balance_text, "e.g., 3*200+100*3", window, cx);
        cx.observe(&balance, |_, _, cx| cx.notify()).detach();
        accept_on_enter(&[&name, &balance], AccountView::accept, window, cx);
        cx.subscribe_in(&expression, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.calculate(window, cx);
            }
        })
        .detach();
        let first = if existing { &balance } else { &name };
        first.update(cx, |state, cx| state.focus(window, cx));
        AccountView {
            existing: existing.then_some(values.name),
            initial: values.balance,
            name,
            balance,
            expression,
            currency: choice(currencies, values.currency, window, cx),
            liquid: values.liquid,
            cash: values.cash,
            focus,
            tx,
        }
    };
    open_dialog_with(cx, dark, title, 460., 420., build);
    wait_result(cx, rx, |cx, answer| {
        if let Some(answer) = answer {
            then(cx, answer);
        }
    });
}

// Exchange

#[derive(Clone)]
pub struct ExchangeValues {
    /// Indexes in the list of currencies.
    pub from: usize,
    pub to: usize,
    pub amount_from: f64,
    pub amount_to: f64,
    pub rate: f64,
    pub fee: f64,
    pub date: String,
    pub description: String,
}

/// The first problem with an exchange, worded as in Python.
pub fn exchange_error(values: &ExchangeValues) -> Option<&'static str> {
    if values.from == values.to {
        Some("From and To currencies must be different")
    } else if values.amount_from < 0. {
        Some("Amount From cannot be negative")
    } else if values.amount_to < 0. {
        Some("Amount To cannot be negative")
    } else if values.rate <= 0. {
        Some("Exchange rate must be positive")
    } else if values.fee < 0. {
        Some("Fee cannot be negative")
    } else if CivilDate::parse(&values.date).is_none() {
        Some("The date must look like 2026-01-31.")
    } else {
        None
    }
}

struct ExchangeView {
    from: Choice,
    to: Choice,
    /// Amount from, amount to, rate, fee.
    numbers: [Entity<InputState>; 4],
    date: Entity<DateField>,
    description: Entity<InputState>,
    focus: FocusHandle,
    tx: Sender<ExchangeValues>,
}
dialog_view!(ExchangeView);

impl ExchangeView {
    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dark = Theme::global(cx).is_dark();
        let numbers = self
            .numbers
            .each_ref()
            .map(|input| parse_amount(&input.read(cx).value()));
        let [Some(amount_from), Some(amount_to), Some(rate), Some(fee)] = numbers else {
            let text = "Amounts, rate, and fee must be numbers";
            return open_message(cx, dark, "Validation Error", text);
        };
        let values = ExchangeValues {
            from: chosen(&self.from, cx),
            to: chosen(&self.to, cx),
            amount_from,
            amount_to,
            rate,
            fee,
            date: self.date.read(cx).text(cx),
            description: self.description.read(cx).value().trim().to_string(),
        };
        match exchange_error(&values) {
            Some(error) => open_message(cx, dark, "Validation Error", error),
            None => finish(&self.tx, values, window),
        }
    }

    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let fill = field_fill(cx);
        let labels = ["Amount From:", "Amount To:", "Rate:", "Fee:"];
        let numbers = labels
            .into_iter()
            .zip(&self.numbers)
            .map(|(label, input)| row(label, Input::new(input).w_full().bg(fill)));
        let content = body(dark)
            .child(row("From Currency:", Select::new(&self.from).bg(fill)))
            .child(row("To Currency:", Select::new(&self.to).bg(fill)))
            .children(numbers)
            .child(row("Date:", self.date.clone()))
            .child(row(
                "Description:",
                Input::new(&self.description).w_full().bg(fill),
            ))
            .child(buttons().child(cancel_button()).child(primary_ok_with(
                "OK",
                cx.listener(|this, _, window, cx| this.accept(window, cx)),
            )));
        let on_key = form_key(Self::accept, cx);
        let focus = self.focus.clone();
        dialog_shell(
            "Edit Currency Exchange",
            content,
            600.,
            &focus,
            on_key,
            window,
            cx,
        )
    }
}

pub fn edit_exchange(
    cx: &mut App,
    dark: bool,
    values: ExchangeValues,
    currencies: Vec<String>,
    then: impl FnOnce(&mut App, ExchangeValues) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let build = move |focus, window: &mut Window, cx: &mut Context<ExchangeView>| {
        let numbers = [
            format!("{:.2}", values.amount_from),
            format!("{:.2}", values.amount_to),
            format!("{:.6}", values.rate),
            format!("{:.2}", values.fee),
        ]
        .map(|text| line_input(&text, "0.00", window, cx));
        let description = line_input(&values.description, "Optional description", window, cx);
        let [a, b, c, d] = &numbers;
        accept_on_enter(
            &[a, b, c, d, &description],
            ExchangeView::accept,
            window,
            cx,
        );
        ExchangeView {
            from: choice(currencies.clone(), values.from, window, cx),
            to: choice(currencies, values.to, window, cx),
            numbers,
            date: date_field(&values.date, window, cx),
            description,
            focus,
            tx,
        }
    };
    open_dialog_with(cx, dark, "Edit Currency Exchange", 520., 460., build);
    wait_result(cx, rx, |cx, answer| {
        if let Some(answer) = answer {
            then(cx, answer);
        }
    });
}

// Purchases

pub const PURCHASE_HINT: &str = "Enter your purchases here...\nExample:\nSugar-free Cola 'From Store'\tFood\t99 ₽\nMilk Cocktail 'Wonder'\tFood\t65\u{a0}₽";
const PURCHASES_TITLE: &str = "Add Purchases as Text";
const PURCHASES_TEXT: &str = "Review and edit purchases before saving. Each row is one purchase.\nTable mode: columns Name, Category, Amount (for example: 99 ₽).\nText mode: one purchase per line, columns separated by Tab.\nUse Add row / Delete row in table mode. Date can be selected above.";
const PURCHASE_COLS: [Col; 3] = [
    grid::grow("Name"),
    grid::grow("Category"),
    grid::fixed("Amount", 160.),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Purchase {
    pub name: String,
    pub category: String,
    pub amount: f64,
}

/// First number of the text: `99 ₽`, `$15.50`, `65,5`.
fn purchase_amount(text: &str) -> Option<f64> {
    let is_number = |ch: char| ch.is_ascii_digit() || ch == '.' || ch == ',';
    let start = text.find(is_number)?;
    let rest = &text[start..];
    let end = rest.find(|ch| !is_number(ch)).unwrap_or(rest.len());
    rest[..end].replace(',', ".").parse().ok()
}

fn parse_purchase(cells: [&str; 3]) -> Option<Purchase> {
    let [name, category, amount] = cells.map(str::trim);
    if name.is_empty() || category.is_empty() {
        return None;
    }
    Some(Purchase {
        name: name.into(),
        category: category.into(),
        amount: purchase_amount(amount)?,
    })
}

/// Purchases, and the numbers of the rows that are not complete.
fn read_purchases(rows: &[[String; 3]]) -> (Vec<Purchase>, Vec<String>) {
    let (mut items, mut bad) = (Vec::new(), Vec::new());
    for (index, cells) in rows.iter().enumerate() {
        if cells.iter().all(|cell| cell.trim().is_empty()) {
            continue;
        }
        match parse_purchase(cells.each_ref().map(String::as_str)) {
            Some(item) => items.push(item),
            None => bad.push((index + 1).to_string()),
        }
    }
    (items, bad)
}

/// Tab-separated lines as table rows; a line with other columns stays incomplete.
fn text_rows(text: &str) -> Vec<[String; 3]> {
    text.lines()
        .map(|line| {
            let mut parts = line.split('\t').map(|part| part.trim().to_string());
            std::array::from_fn(|_| parts.next().unwrap_or_default())
        })
        .collect()
}

struct PurchaseView {
    symbol: String,
    date: Entity<DateField>,
    text_mode: bool,
    rows: Vec<[Entity<InputState>; 3]>,
    selected: Option<usize>,
    text: Entity<TextareaState>,
    scroll: ScrollHandle,
    focus: FocusHandle,
    tx: Sender<(Vec<Purchase>, String)>,
}
dialog_view!(PurchaseView);

impl PurchaseView {
    fn push_row(&mut self, cells: [String; 3], window: &mut Window, cx: &mut Context<Self>) {
        let inputs = cells.map(|cell| line_input(&cell, "", window, cx));
        for input in &inputs {
            cx.subscribe_in(input, window, |this, input, event, _, cx| match event {
                InputEvent::Focus => {
                    this.selected = this.rows.iter().position(|row| row.contains(input));
                    cx.notify();
                }
                InputEvent::Change => cx.notify(),
                _ => {}
            })
            .detach();
        }
        self.rows.push(inputs);
    }

    fn fill_table(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.rows.clear();
        self.selected = None;
        for cells in text_rows(text) {
            if cells.iter().any(|cell| !cell.is_empty()) {
                self.push_row(cells, window, cx);
            }
        }
        if self.rows.is_empty() {
            self.push_row(Default::default(), window, cx);
        }
    }

    fn table(&self, cx: &App) -> Vec<[String; 3]> {
        self.rows
            .iter()
            .map(|row| {
                row.each_ref()
                    .map(|input| input.read(cx).value().to_string())
            })
            .collect()
    }

    fn cells(&self, cx: &App) -> Vec<[String; 3]> {
        if self.text_mode {
            text_rows(&self.text.read(cx).value())
        } else {
            self.table(cx)
        }
    }

    fn set_mode(&mut self, text_mode: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.text_mode == text_mode {
            return;
        }
        if text_mode {
            let lines: Vec<String> = self
                .table(cx)
                .iter()
                .filter(|cells| cells.iter().any(|cell| !cell.trim().is_empty()))
                .map(|cells| cells.join("\t"))
                .collect();
            self.text.update(cx, |state, cx| {
                state.set_value(lines.join("\n"), window, cx);
            });
        } else {
            let text = self.text.read(cx).value().to_string();
            self.fill_table(&text, window, cx);
        }
        self.text_mode = text_mode;
        cx.notify();
    }

    fn delete_row(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let index = self.selected.take().unwrap_or(self.rows.len() - 1);
        if index < self.rows.len() {
            self.rows.remove(index);
        }
        if self.rows.is_empty() {
            self.push_row(Default::default(), window, cx);
        }
        cx.notify();
    }

    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dark = Theme::global(cx).is_dark();
        let date = self.date.read(cx).text(cx);
        if CivilDate::parse(&date).is_none() {
            return bad_date(cx);
        }
        let (items, bad) = read_purchases(&self.cells(cx));
        // Python drops incomplete rows silently when others are fine; here they are kept
        // for correction, so no purchase gets lost.
        if !bad.is_empty() {
            let (title, text) = if self.text_mode {
                (
                    "Invalid Lines",
                    format!("Some lines have incomplete or invalid data. Each line must be: Name<Tab>Category<Tab>Amount.\n\nInvalid lines: {}", bad.join(", ")),
                )
            } else {
                (
                    "Invalid Rows",
                    format!("Some rows have incomplete or invalid data. Each row must have Name, Category, and Amount.\n\nInvalid rows: {}", bad.join(", ")),
                )
            };
            return open_message(cx, dark, title, &text);
        }
        if items.is_empty() {
            let what = if self.text_mode { "line" } else { "row" };
            let text = format!("Add at least one purchase {what}.");
            return open_message(cx, dark, "No Items", &text);
        }
        finish(&self.tx, (items, date), window);
    }

    fn render_table(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let fill = field_fill(cx);
        let rows =
            self.rows.iter().enumerate().map(|(index, row)| {
                grid::line()
                    .when(self.selected == Some(index), |el| el.bg(p.selection))
                    .children(PURCHASE_COLS.iter().zip(row).map(|(col, input)| {
                        grid::cell(col).child(Input::new(input).w_full().bg(fill))
                    }))
            });
        v_flex()
            .flex_1()
            .min_h_0()
            .gap_2()
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .rounded_md()
                    .border_1()
                    .border_color(p.border)
                    .child(grid::header(&PURCHASE_COLS, p).pr(px(20.)))
                    .child(crate::scroll_pane::vertical(
                        "fin-purchase-rows",
                        &self.scroll,
                        v_flex().w_full().pr(px(12.)).children(rows),
                    )),
            )
            .child(
                h_flex()
                    .flex_shrink_0()
                    .gap_2()
                    .child(
                        Button::new("fin-purchase-add")
                            .icon(LucideIcon::Plus)
                            .label("Add row")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.push_row(Default::default(), window, cx);
                                this.scroll.scroll_to_bottom();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("fin-purchase-delete")
                            .icon(LucideIcon::Trash)
                            .label("Delete row")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.delete_row(window, cx);
                            })),
                    ),
            )
    }

    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let p = Palette::from_dark(dark);
        let (items, _) = read_purchases(&self.cells(cx));
        let total: f64 = items.iter().map(|item| item.amount).sum();
        let total = with_currency(&format_comma_amount(total), &self.symbol);
        let mode = |id, label, text_mode: bool| {
            Radio::new(id)
                .label(label)
                .checked(self.text_mode == text_mode)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.set_mode(text_mode, window, cx);
                }))
        };
        let modes = h_flex()
            .flex_shrink_0()
            .gap_3()
            .child(div().text_sm().child("Input mode:"))
            .child(mode("fin-purchase-table", "Table", false))
            .child(mode("fin-purchase-text", "Text", true));
        let input = if self.text_mode {
            div()
                .flex_1()
                .min_h_0()
                .child(
                    Textarea::new(&self.text)
                        .h_full()
                        .w_full()
                        .bg(field_fill(cx)),
                )
                .into_any_element()
        } else {
            self.render_table(&p, cx).into_any_element()
        };
        v_flex()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(crate::text_result::close_on_escape)
            .bg(crate::dialog_chrome::fill(cx))
            .child(crate::dialog_chrome::title_bar(
                format!("{PURCHASES_TITLE} - Harrix Swiss Knife"),
                window,
                cx,
            ))
            .child(
                body(dark)
                    .flex_1()
                    .child(div().flex_shrink_0().text_sm().child(PURCHASES_TEXT))
                    .child(row("Date:", self.date.clone()))
                    .child(modes)
                    .child(input)
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .child(format!("Total: {total}")),
                    )
                    .child(buttons().child(cancel_button()).child(primary_ok_with(
                        "OK",
                        cx.listener(|this, _, window, cx| this.accept(window, cx)),
                    ))),
            )
    }
}

/// Review purchases before they are saved: `then` gets them with their date.
pub fn review_purchases(
    cx: &mut App,
    dark: bool,
    text: String,
    date: String,
    symbol: String,
    then: impl FnOnce(&mut App, Vec<Purchase>, String) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let build = move |focus, window: &mut Window, cx: &mut Context<PurchaseView>| {
        let area = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder(PURCHASE_HINT)
                .default_value(text.trim().to_string())
        });
        cx.observe(&area, |_, _, cx| cx.notify()).detach();
        let mut view = PurchaseView {
            symbol,
            date: date_field(&date, window, cx),
            text_mode: false,
            rows: Vec::new(),
            selected: None,
            text: area,
            scroll: ScrollHandle::new(),
            focus,
            tx,
        };
        view.fill_table(&text, window, cx);
        view
    };
    open_dialog_with(cx, dark, PURCHASES_TITLE, 860., 660., build);
    wait_result(cx, rx, |cx, answer| {
        if let Some((items, date)) = answer {
            then(cx, items, date);
        }
    });
}

// Translations

const TRANSLATE_TITLE: &str = "Translate with AI — preview";
const TRANSLATE_COLS: [Col; 2] = [grid::grow("Description"), grid::grow("English")];

struct TranslateView {
    summary: String,
    rows: Vec<(String, Entity<InputState>)>,
    scroll: ScrollHandle,
    focus: FocusHandle,
    tx: Sender<Vec<(String, String)>>,
}
dialog_view!(TranslateView);

impl TranslateView {
    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pairs = self
            .rows
            .iter()
            .map(|(text, input)| (text.clone(), input.read(cx).value().trim().to_string()))
            .filter(|(_, english)| !english.is_empty())
            .collect();
        finish(&self.tx, pairs, window);
    }

    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let p = Palette::from_dark(dark);
        let fill = field_fill(cx);
        let rows = self.rows.iter().map(|(text, input)| {
            grid::line()
                .child(grid::text(&TRANSLATE_COLS[0], text.clone(), p.text))
                .child(grid::cell(&TRANSLATE_COLS[1]).child(Input::new(input).w_full().bg(fill)))
        });
        v_flex()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(crate::text_result::close_on_escape)
            .bg(crate::dialog_chrome::fill(cx))
            .child(crate::dialog_chrome::title_bar(
                format!("{TRANSLATE_TITLE} - Harrix Swiss Knife"),
                window,
                cx,
            ))
            .child(
                body(dark)
                    .flex_1()
                    .child(div().flex_shrink_0().text_sm().child(self.summary.clone()))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_h_0()
                            .rounded_md()
                            .border_1()
                            .border_color(p.border)
                            .child(grid::header(&TRANSLATE_COLS, &p).pr(px(20.)))
                            .child(crate::scroll_pane::vertical(
                                "fin-translate-rows",
                                &self.scroll,
                                v_flex().w_full().pr(px(12.)).children(rows),
                            )),
                    )
                    .child(buttons().child(cancel_button()).child(primary_ok_with(
                        "Apply translations",
                        cx.listener(|this, _, window, cx| this.accept(window, cx)),
                    ))),
            )
    }
}

/// Show translations for correction; `then` gets the accepted pairs.
pub fn review_translations(
    cx: &mut App,
    dark: bool,
    summary: String,
    pairs: Vec<(String, String)>,
    then: impl FnOnce(&mut App, Vec<(String, String)>) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let build = move |focus, window: &mut Window, cx: &mut Context<TranslateView>| {
        let rows = pairs
            .into_iter()
            .map(|(text, english)| (text, line_input(&english, "", window, cx)))
            .collect();
        TranslateView {
            summary,
            rows,
            scroll: ScrollHandle::new(),
            focus,
            tx,
        }
    };
    open_dialog_with(cx, dark, TRANSLATE_TITLE, 760., 520., build);
    wait_result(cx, rx, |cx, answer| {
        if let Some(pairs) = answer {
            then(cx, pairs);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    // The glob above also brings the `test` macro of gpui.
    use core::prelude::v1::test;

    #[test]
    fn purchase_amount_takes_the_first_number() {
        assert_eq!(purchase_amount("99 ₽"), Some(99.));
        assert_eq!(purchase_amount("$15.50"), Some(15.5));
        assert_eq!(purchase_amount("65,5\u{a0}₽"), Some(65.5));
        assert_eq!(purchase_amount("free"), None);
    }

    #[test]
    fn incomplete_rows_are_reported_by_number() {
        let rows = text_rows("Cola\tFood\t99 ₽\n\nMilk\tFood\nTea\tFood\t20");
        let (items, bad) = read_purchases(&rows);
        assert_eq!(items.len(), 2);
        assert_eq!(items[1].name, "Tea");
        assert_eq!(bad, ["3"]);
    }

    #[test]
    fn exchange_needs_two_currencies_and_a_rate() {
        let mut values = ExchangeValues {
            from: 0,
            to: 0,
            amount_from: 100.,
            amount_to: 73.5,
            rate: 0.,
            fee: 0.,
            date: "2026-01-31".into(),
            description: String::new(),
        };
        assert!(exchange_error(&values).unwrap().contains("different"));
        values.to = 1;
        assert!(exchange_error(&values).unwrap().contains("rate"));
        values.rate = 0.735;
        assert!(exchange_error(&values).is_none());
    }

    #[test]
    fn expression_results_are_limited() {
        assert_eq!(evaluate("6522/2-600"), Ok(2661.));
        assert!(evaluate("5-10").unwrap_err().contains("below"));
        assert!(evaluate("").unwrap_err().starts_with("Enter"));
    }
}
