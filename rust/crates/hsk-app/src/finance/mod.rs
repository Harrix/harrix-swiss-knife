//! GPUI Finance tracker — Python `apps/finance` parity, using gallery Fluent components.

pub(crate) mod catalog;
mod db;
mod format;
mod fx;
mod icons;
mod suggest;
mod tags;

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::path::PathBuf;

use db::{
    resolve_finance_db_path, AccountRow, Category, Currency, ExchangeRow, FinanceDb, RateRow,
    TransactionRow, TxFilter,
};
use format::{
    display_rate, format_amount, format_amount_with_currency, format_comma_amount, major_to_minor,
    minor_to_major, parse_amount, with_currency,
};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::ElementExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState, NumberInput};
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::component::radio::Radio;
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectState};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{Icon, IndexPath, Sizable as _, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use icons::{category_color, lucide_icon, resolve_category_lucide};

use crate::identity_menu::{div, h_flex, v_flex};
use crate::soft_calendar::{CivilDate, SoftCalendarModel, WEEKDAYS};

pub const WINDOW_TITLE: &str = "Finance Tracker";
const COMPARE_COLORS: [u32; 6] = [
    0x3A_78_BC, 0xCC_58_4C, 0x4C_AF_50, 0xC4_9A_2A, 0x8E_6B_B5, 0x03_83_87,
];
/// Stacked expense bars cycle through these colors, one per category.
const SHARE_COLORS: [u32; 12] = [
    0x3A_78_BC, 0xCC_58_4C, 0x4C_AF_50, 0xC4_9A_2A, 0x8E_6B_B5, 0x03_83_87, 0xD9_7B_29, 0x5C_6B_C0,
    0x8D_6E_63, 0x26_A6_9A, 0xC2_5A_8C, 0x7C_B3_42,
];
/// Python shows a share label on a segment only from this percent up.
const SHARE_LABEL_MIN_PERCENT: f64 = 8.0;
/// Largest categories kept on the expense share chart; the rest fold into `Other`.
const SHARE_MAX_CATEGORIES: usize = 12;
const MONTHS_FULL: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const REPORT_TYPES: [&str; 10] = [
    "Monthly Summary",
    "Yearly Summary",
    "Month Summary",
    "Year Summary",
    "Category Analysis",
    "Currency Analysis",
    "Account Balances",
    "Income vs Expenses",
    "Monthly Income vs Previous Years",
    "Average Salary by Year",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Transactions,
    Accounts,
    Exchange,
    Rates,
    Charts,
    Reports,
}

impl Page {
    fn index(self) -> usize {
        match self {
            Self::Transactions => 0,
            Self::Accounts => 1,
            Self::Exchange => 2,
            Self::Rates => 3,
            Self::Charts => 4,
            Self::Reports => 5,
        }
    }

    fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Accounts,
            2 => Self::Exchange,
            3 => Self::Rates,
            4 => Self::Charts,
            5 => Self::Reports,
            _ => Self::Transactions,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DateTarget {
    Entry,
    FilterFrom,
    FilterTo,
    Exchange,
    RatesFrom,
    RatesTo,
    RateUpdate,
    ChartFrom,
    ChartTo,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ChartKind {
    Balance,
    BalanceYears,
    ExpenseIncome,
    IncomeMinusExpense,
    ExpenseIncomeYears,
    ExpenseShare,
    Category,
    CompareLast,
    CompareSame,
    CompareYears,
    AverageSalary,
    Heatmap,
}

impl ChartKind {
    fn label(self) -> &'static str {
        match self {
            Self::Balance => "Balance",
            Self::BalanceYears => "Balance (compare last years)",
            Self::ExpenseIncome => "Expense and Income",
            Self::IncomeMinusExpense => "Income - Expense",
            Self::ExpenseIncomeYears => "Expense and Income (compare last years)",
            Self::ExpenseShare => "Expense share",
            Self::Category => "Category",
            Self::CompareLast => "Compare last months",
            Self::CompareSame => "Compare same months",
            Self::CompareYears => "Compare last years",
            Self::AverageSalary => "Average Salary by Year",
            Self::Heatmap => "Heatmap",
        }
    }

    fn all() -> [Self; 12] {
        [
            Self::Balance,
            Self::BalanceYears,
            Self::ExpenseIncome,
            Self::IncomeMinusExpense,
            Self::ExpenseIncomeYears,
            Self::ExpenseShare,
            Self::Category,
            Self::CompareLast,
            Self::CompareSame,
            Self::CompareYears,
            Self::AverageSalary,
            Self::Heatmap,
        ]
    }

    fn uses_compare_months(self) -> bool {
        matches!(self, Self::CompareLast | Self::CompareSame)
    }
}

#[derive(Clone, Copy)]
struct Palette {
    window_bg: Hsla,
    titlebar_bg: Hsla,
    tile_bg: Hsla,
    border: Hsla,
    text: Hsla,
    text_secondary: Hsla,
    accent: Hsla,
    selection: Hsla,
    hover: Hsla,
    success: Hsla,
    danger: Hsla,
}

impl Palette {
    fn from_dark(dark: bool) -> Self {
        if dark {
            Self {
                window_bg: hexa(0x20_20_20, 0.40),
                titlebar_bg: hexa(0x1C_1C_1C, 0.0),
                tile_bg: hexa(0x2A_2A_2A, 0.72),
                border: hexa(0xFF_FF_FF, 0.08),
                text: hexa(0xFF_FF_FF, 0.94),
                text_secondary: hexa(0xFF_FF_FF, 0.70),
                accent: hexa(0x8F_BB_E0, 1.0),
                selection: hexa(0x3A_78_BC, 0.28),
                hover: hexa(0xFF_FF_FF, 0.06),
                success: hexa(0x4C_AF_50, 1.0),
                danger: hexa(0xCC_58_4C, 1.0),
            }
        } else {
            Self {
                window_bg: crate::caption_chrome::light_window_bg(),
                titlebar_bg: hexa(0xEB_EB_EB, 0.0),
                tile_bg: hexa(0xFF_FF_FF, 0.78),
                border: hexa(0x00_00_00, 0.07),
                text: hexa(0x1A_1A_1A, 0.94),
                text_secondary: hexa(0x5C_63_70, 1.0),
                accent: hexa(0x3A_78_BC, 1.0),
                selection: hexa(0xEA_F1_F8, 1.0),
                hover: hexa(0xF3_F7_FB, 1.0),
                success: hexa(0x4C_AF_50, 1.0),
                danger: hexa(0xCC_58_4C, 1.0),
            }
        }
    }
}

fn hexa(hex: u32, a: f32) -> Hsla {
    let mut c = rgb(hex);
    c.a = a;
    c.into()
}

fn px_f32(value: Pixels) -> f32 {
    value.into()
}

fn month_banner(month_key: &str, current_month: &str) -> String {
    let mut parts = month_key.split('-');
    let year = parts.next().unwrap_or("");
    let month = parts
        .next()
        .and_then(|m| m.parse::<usize>().ok())
        .unwrap_or(0);
    let label = if (1..=12).contains(&month) {
        format!("{} {year}", MONTHS_FULL[month - 1])
    } else {
        month_key.to_string()
    };
    if month_key == current_month {
        format!("Current month · {label}")
    } else {
        label
    }
}

fn category_label(category: &Category) -> String {
    category_display(&category.name, category.category_type, &category.name_local)
}

fn category_display(name: &str, category_type: i64, name_local: &str) -> String {
    let mut display = name.to_string();
    if category_type == 1 {
        display = format!("{display} (Income)");
    }
    if !name_local.trim().is_empty() {
        display = format!("{display} ({})", name_local.trim());
    }
    display
}

fn category_icon_name(category: &Category) -> &'static str {
    resolve_category_lucide(&category.icon, &category.icon_lucide)
}

#[derive(Clone)]
enum TxItem {
    Month {
        key: String,
        current: bool,
        income: f64,
        expense: f64,
    },
    Day {
        day: String,
        count: usize,
        income: f64,
        expense: f64,
    },
    Row(usize),
}

/// Height of a report line. It is fixed, so off-screen lines need no layout.
const REPORT_ROW_H: f32 = 31.;
const REPORT_GAP: f32 = 8.;
/// Width of a flat report column together with the gap after it.
const REPORT_COL_STEP: f32 = 108.;
/// Width of the Month/Year Summary lines: three columns, gaps, and padding.
const REPORT_GROUP_W: f32 = 280. + 140. + 120. + REPORT_GAP * 4.;

/// One line of the report table.
#[derive(Clone, Copy)]
enum ReportLine {
    Group(usize),
    Item(usize, usize),
    Row(usize),
}

/// One Month/Year Summary category and its expense lines.
#[derive(Clone)]
struct ReportGroup {
    name: String,
    total: String,
    items: Vec<(String, String, String)>,
}

pub(crate) struct FinanceView {
    caption_icon: PathBuf,
    project_root: PathBuf,
    dark: bool,
    presentation_mode: bool,
    presentation_db: Option<PathBuf>,
    pinned_category: Option<String>,
    show_all: bool,
    page: Page,
    db: Option<FinanceDb>,
    status: String,
    currencies: Vec<Currency>,
    categories: Vec<Category>,
    expense_categories: Vec<Category>,
    income_categories: Vec<Category>,
    transactions: Vec<TransactionRow>,
    tx_items: Vec<TxItem>,
    tx_list: ListState,
    tx_loading_more: bool,
    tx_autoload: Cell<bool>,
    accounts: Vec<AccountRow>,
    exchanges: Vec<ExchangeRow>,
    rates: Vec<RateRow>,
    tx_limit: i64,
    initial_count: i64,
    load_more: i64,
    tx_has_more: bool,
    rates_limit: i64,
    rates_has_more: bool,
    rates_loading_more: bool,
    rates_autoload: Cell<bool>,
    selected_category: Option<String>,
    selected_tx: Option<i64>,
    selected_account: Option<i64>,
    selected_exchange: Option<i64>,
    selected_rate: Option<i64>,
    selected_report: usize,
    report_year: i32,
    report_month: u32,
    filter_open: bool,
    use_date_filter: bool,
    today_expense: f64,
    yesterday_expense: f64,
    total_income: f64,
    total_expense: f64,
    account_total: f64,
    account_details: String,
    default_code: String,
    default_id: i64,
    default_symbol: String,
    chart_kind: ChartKind,
    chart_period: usize,
    compare_months: i64,
    chart_series: Vec<(String, Vec<(String, f64)>)>,
    /// Expense share: period labels and, per category, one amount per period.
    chart_share: (Vec<String>, Vec<(String, Vec<f64>)>),
    /// Heatmap: daily expenses keyed by `yyyy-MM-dd`, and the shown date range.
    chart_heat: (HashMap<String, f64>, String, String),
    chart_title: String,
    chart_hover: String,
    chart_plot: Cell<Option<Bounds<Pixels>>>,
    chart_categories: HashSet<String>,
    categories_scroll: ScrollHandle,
    chart_categories_scroll: ScrollHandle,
    accounts_scroll: ScrollHandle,
    exchanges_scroll: ScrollHandle,
    rates_scroll: ScrollHandle,
    report_scroll: ScrollHandle,
    report_headers: Vec<String>,
    report_rows: Vec<Vec<String>>,
    /// Month/Year Summary groups. Empty for flat reports.
    report_groups: Vec<ReportGroup>,
    report_open: HashSet<String>,
    cell_edit_tx: Option<i64>,
    cell_edit_col: usize,
    cell_input: Entity<InputState>,
    category_hints: Vec<String>,
    description_hints: Vec<String>,
    description_pool: Vec<String>,
    category_history: Vec<(String, String, i64)>,
    category_filter_override: Option<String>,
    startup_rates_started: bool,
    description_input: Entity<InputState>,
    amount_input: Entity<InputState>,
    date_input: Entity<InputState>,
    tag_input: Entity<InputState>,
    search_input: Entity<InputState>,
    filter_from: Entity<InputState>,
    filter_to: Entity<InputState>,
    exchange_from_amount: Entity<InputState>,
    exchange_to_amount: Entity<InputState>,
    exchange_rate: Entity<InputState>,
    exchange_fee: Entity<InputState>,
    exchange_desc: Entity<InputState>,
    exchange_date: Entity<InputState>,
    rates_from: Entity<InputState>,
    rates_to: Entity<InputState>,
    rate_days: Entity<InputState>,
    rate_update_date: Entity<InputState>,
    rate_update_value: Entity<InputState>,
    chart_from: Entity<InputState>,
    chart_to: Entity<InputState>,
    compare_input: Entity<InputState>,
    currency_select: Entity<SelectState<SearchableVec<String>>>,
    filter_type: Entity<SelectState<SearchableVec<String>>>,
    filter_category: Entity<SelectState<SearchableVec<String>>>,
    filter_currency: Entity<SelectState<SearchableVec<String>>>,
    exchange_from: Entity<SelectState<SearchableVec<String>>>,
    exchange_to: Entity<SelectState<SearchableVec<String>>>,
    rates_currency: Entity<SelectState<SearchableVec<String>>>,
    chart_period_select: Entity<SelectState<SearchableVec<String>>>,
    date_popup: Option<DateTarget>,
    date_bounds: Bounds<Pixels>,
    cal: SoftCalendarModel,
    tx_form_w: f32,
    tx_cat_w: f32,
    tx_saved: [f32; 3],
    tx_splitter_user_moved: bool,
    accounts_w: f32,
    exchange_w: f32,
    rates_w: f32,
    charts_w: f32,
    reports_w: f32,
    split_drag: Option<crate::splitter::Drag>,
    _f1_help: Subscription,
    _keys: Subscription,
}

impl FinanceView {
    fn new(
        caption_icon: PathBuf,
        project_root: PathBuf,
        dark: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Theme::change(
            if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            Some(window),
            cx,
        );
        window.on_window_should_close(cx, |_window, cx| {
            hsk_win::hide_gpui_window(WINDOW_TITLE);
            crate::ai_screenshot_fab::hide_app(cx, crate::ai_screenshot_fab::FabApp::Finance);
            false
        });
        crate::fonts::apply_ui_font(cx);

        let today = CivilDate::today();
        let month_ago = today.add_months(-1);
        let two_years_ago = today.add_months(-24);
        let description_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("What did you buy?"));
        let cell_input = cx.new(|cx| InputState::new(window, cx));
        let amount_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("100.00")
                .step(1.)
                .min(0.)
        });
        let date_input = cx.new(|cx| InputState::new(window, cx).default_value(today.format()));
        let tag_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Optional, comma-separated"));
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Search by description…"));
        let filter_from =
            cx.new(|cx| InputState::new(window, cx).default_value(month_ago.format()));
        let filter_to = cx.new(|cx| InputState::new(window, cx).default_value(today.format()));
        let exchange_from_amount = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("100.00")
                .step(1.)
                .min(0.)
        });
        let exchange_to_amount = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("0.00")
                .step(1.)
                .min(0.)
        });
        let exchange_rate = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("1.00")
                .step(0.0001)
                .min(0.)
        });
        let exchange_fee = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("0.00")
                .step(0.01)
                .min(0.)
        });
        let exchange_desc =
            cx.new(|cx| InputState::new(window, cx).placeholder("Exchange description (optional)"));
        let exchange_date = cx.new(|cx| InputState::new(window, cx).default_value(today.format()));
        let rates_from = cx.new(|cx| InputState::new(window, cx).default_value("2013-01-01"));
        let rates_to = cx.new(|cx| InputState::new(window, cx).default_value(today.format()));
        let rate_days = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("1")
                .step(1.)
                .min(1.)
        });
        let rate_update_date =
            cx.new(|cx| InputState::new(window, cx).default_value(today.format()));
        let rate_update_value = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("1.00")
                .step(0.0001)
                .min(0.)
        });
        let chart_from =
            cx.new(|cx| InputState::new(window, cx).default_value(two_years_ago.format()));
        let chart_to = cx.new(|cx| InputState::new(window, cx).default_value(today.format()));
        let compare_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("12")
                .step(1.)
                .min(1.)
        });
        let currency_select = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(vec!["RUB".to_string()]),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        let filter_type = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(vec![
                    "All types".to_string(),
                    "Expense".to_string(),
                    "Income".to_string(),
                ]),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        let filter_category = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(vec!["All categories".to_string()]),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        let filter_currency = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(vec!["All currencies".to_string()]),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        let exchange_from = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(vec!["RUB".to_string()]),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        let exchange_to = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(vec!["USD".to_string()]),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        let rates_currency = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(vec!["All currencies".to_string()]),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        let chart_period_select = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(vec![
                    "Days".to_string(),
                    "Months".to_string(),
                    "Years".to_string(),
                ]),
                Some(IndexPath::new(1)),
                window,
                cx,
            )
        });

        cx.subscribe(&search_input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.reload_transactions(cx);
            }
        })
        .detach();
        cx.subscribe_in(&description_input, window, |this, _, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.refresh_entry_hints(cx);
            }
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.add_transaction(cx);
            }
        })
        .detach();
        cx.subscribe_in(&cell_input, window, |this, _, event, _, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.commit_cell_edit(cx);
            }
        })
        .detach();
        cx.subscribe_in(&amount_input, window, |this, _, event, _, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.add_transaction(cx);
            }
        })
        .detach();
        cx.subscribe_in(&date_input, window, |this, _, event, _, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.add_transaction(cx);
            }
        })
        .detach();
        cx.subscribe_in(&tag_input, window, |this, _, event, _, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.add_transaction(cx);
            }
        })
        .detach();
        let db_path = resolve_finance_db_path(&project_root);
        let config = crate::config::load_app_config(&project_root);
        let tx_limit = config
            .as_ref()
            .map(crate::config::initial_count)
            .unwrap_or(1000);
        let load_more = config
            .as_ref()
            .map(crate::config::load_more_count)
            .unwrap_or(500);
        let (db, status) = match FinanceDb::open(db_path, &project_root) {
            Ok(db) => {
                let status = format!("Opened {}", db.path.display());
                (Some(db), status)
            }
            Err(err) => (None, format!("Database: {err:#}")),
        };

        let mut view = Self {
            caption_icon,
            project_root: project_root.clone(),
            dark,
            presentation_mode: false,
            presentation_db: None,
            pinned_category: None,
            show_all: false,
            page: Page::Transactions,
            db,
            status,
            currencies: Vec::new(),
            categories: Vec::new(),
            expense_categories: Vec::new(),
            income_categories: Vec::new(),
            transactions: Vec::new(),
            tx_items: Vec::new(),
            tx_list: crate::table_list::new_state(),
            tx_loading_more: false,
            tx_autoload: Cell::new(false),
            accounts: Vec::new(),
            exchanges: Vec::new(),
            rates: Vec::new(),
            tx_limit,
            initial_count: tx_limit,
            load_more,
            tx_has_more: false,
            rates_limit: tx_limit,
            rates_has_more: false,
            rates_loading_more: false,
            rates_autoload: Cell::new(false),
            selected_category: None,
            selected_tx: None,
            selected_account: None,
            selected_exchange: None,
            selected_rate: None,
            selected_report: 0,
            report_year: CivilDate::today().year,
            report_month: CivilDate::today().month,
            filter_open: false,
            use_date_filter: false,
            today_expense: 0.0,
            yesterday_expense: 0.0,
            total_income: 0.0,
            total_expense: 0.0,
            account_total: 0.0,
            account_details: String::new(),
            default_code: "RUB".into(),
            default_id: 1,
            default_symbol: "₽".into(),
            chart_kind: ChartKind::Balance,
            chart_period: 1,
            compare_months: 12,
            chart_series: Vec::new(),
            chart_share: (Vec::new(), Vec::new()),
            chart_heat: (HashMap::new(), String::new(), String::new()),
            chart_title: "Balance".into(),
            chart_hover: String::new(),
            chart_plot: Cell::new(None),
            chart_categories: HashSet::new(),
            categories_scroll: ScrollHandle::new(),
            chart_categories_scroll: ScrollHandle::new(),
            accounts_scroll: ScrollHandle::new(),
            exchanges_scroll: ScrollHandle::new(),
            rates_scroll: ScrollHandle::new(),
            report_scroll: ScrollHandle::new(),
            report_headers: Vec::new(),
            report_rows: Vec::new(),
            report_groups: Vec::new(),
            report_open: HashSet::new(),
            cell_edit_tx: None,
            cell_edit_col: 0,
            cell_input,
            category_hints: Vec::new(),
            description_hints: Vec::new(),
            description_pool: Vec::new(),
            category_history: Vec::new(),
            category_filter_override: None,
            startup_rates_started: false,
            description_input,
            amount_input,
            date_input,
            tag_input,
            search_input,
            filter_from,
            filter_to,
            exchange_from_amount,
            exchange_to_amount,
            exchange_rate,
            exchange_fee,
            exchange_desc,
            exchange_date,
            rates_from,
            rates_to,
            rate_days,
            rate_update_date,
            rate_update_value,
            chart_from,
            chart_to,
            compare_input,
            currency_select,
            filter_type,
            filter_category,
            filter_currency,
            exchange_from,
            exchange_to,
            rates_currency,
            chart_period_select,
            date_popup: None,
            date_bounds: Bounds::default(),
            cal: SoftCalendarModel::today(),
            tx_form_w: crate::splitter::load_sizes(
                &project_root,
                "finance_transactions_splitter_sizes_v2",
                &[320., 290., 958.],
            )[0],
            tx_cat_w: crate::splitter::load_sizes(
                &project_root,
                "finance_transactions_splitter_sizes_v2",
                &[320., 290., 958.],
            )[1],
            tx_saved: {
                let sizes = crate::splitter::load_sizes(
                    &project_root,
                    "finance_transactions_splitter_sizes_v2",
                    &[320., 290., 958.],
                );
                [sizes[0], sizes[1], sizes[2]]
            },
            tx_splitter_user_moved: false,
            accounts_w: crate::splitter::load_sizes(
                &project_root,
                "finance_accounts_splitter_sizes_v1",
                &[300., 1268.],
            )[0],
            exchange_w: crate::splitter::load_sizes(
                &project_root,
                "finance_exchange_splitter_sizes_v2",
                &[460., 1108.],
            )[0],
            rates_w: crate::splitter::load_sizes(
                &project_root,
                "finance_rates_splitter_sizes_v2",
                &[460., 1108.],
            )[0],
            charts_w: crate::splitter::load_sizes(
                &project_root,
                "finance_charts_splitter_sizes_v3",
                &[460., 1108.],
            )[0],
            reports_w: crate::splitter::load_sizes(
                &project_root,
                "finance_reports_splitter_sizes_v1",
                &[300., 1268.],
            )[0],
            split_drag: None,
            _f1_help: crate::app_menu::bind_f1_shortcuts(
                cx,
                window,
                "Finance tracker",
                crate::app_menu::tracker_shortcuts(&[(
                    "Receipt",
                    "Ctrl+V",
                    "Paste clipboard image into Add with AI when no form field is focused",
                )]),
                |this: &Self| this.dark,
            ),
            _keys: {
                let handle = window.window_handle();
                cx.observe_keystrokes(move |this, event, window, cx| {
                    if window.window_handle() != handle {
                        return;
                    }
                    let key = event.keystroke.key.as_str();
                    let mods = &event.keystroke.modifiers;
                    if this.cell_edit_tx.is_some() && key == "escape" {
                        this.cell_edit_tx = None;
                        cx.notify();
                        return;
                    }
                    if this.cell_edit_tx.is_some() && key == "enter" {
                        this.commit_cell_edit(cx);
                        return;
                    }
                    if key == "c" && mods.control && !mods.alt && !mods.shift {
                        if this.any_form_input_focused(window, cx) {
                            return;
                        }
                        this.copy_selected_tx(cx);
                        return;
                    }
                    if key == "v" && mods.control && !mods.alt && !mods.shift {
                        if this.any_form_input_focused(window, cx) {
                            return;
                        }
                        this.paste_receipt(cx);
                    }
                })
            },
        };
        view.bind_tx_scroll(cx);
        view.reload_all(window, cx);
        view.start_startup_rates(cx);
        view
    }

    fn palette(&self) -> Palette {
        Palette::from_dark(self.dark)
    }

    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        crate::caption_chrome::toggle_cached_theme(&mut self.dark, cx);
        cx.notify();
    }

    fn drag_split(&mut self, event: &MouseMoveEvent, window: &Window, cx: &mut Context<Self>) {
        let Some(drag) = self.split_drag else {
            return;
        };
        let Some(x) = crate::splitter::move_x(event) else {
            self.end_split(window, cx);
            return;
        };
        let viewport = px_f32(window.viewport_size().width);
        let next = drag.start_size + (x - drag.start);
        match (drag.key, drag.handle) {
            (0, 0) => {
                let max = viewport - 16. - self.tx_cat_w - crate::splitter::HANDLE_PX * 2. - 400.;
                self.tx_form_w = crate::splitter::clamp_size(next, 280., max);
                self.tx_splitter_user_moved = true;
            }
            (0, 1) => {
                let max = viewport - 16. - self.tx_form_w - crate::splitter::HANDLE_PX * 2. - 400.;
                self.tx_cat_w = crate::splitter::clamp_size(next, 260., max);
                self.tx_splitter_user_moved = true;
            }
            (1, 0) => self.accounts_w = crate::splitter::clamp_size(next, 220., viewport - 420.),
            (2, 0) => self.exchange_w = crate::splitter::clamp_size(next, 280., viewport - 420.),
            (3, 0) => self.rates_w = crate::splitter::clamp_size(next, 280., viewport - 420.),
            (4, 0) => self.charts_w = crate::splitter::clamp_size(next, 280., viewport - 420.),
            (5, 0) => self.reports_w = crate::splitter::clamp_size(next, 220., viewport - 420.),
            _ => {}
        }
        cx.notify();
    }

    fn end_split(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(drag) = self.split_drag.take() else {
            return;
        };
        let viewport = px_f32(window.viewport_size().width);
        match drag.key {
            0 => {
                let table = (viewport - 16. - self.tx_form_w - self.tx_cat_w - 16.).max(400.);
                self.tx_saved = [self.tx_form_w, self.tx_cat_w, table];
                crate::splitter::save_sizes(
                    &self.project_root,
                    "finance_transactions_splitter_sizes_v2",
                    &self.tx_saved,
                );
            }
            1 => crate::splitter::save_sizes(
                &self.project_root,
                "finance_accounts_splitter_sizes_v1",
                &[
                    self.accounts_w,
                    (viewport - self.accounts_w - 24.).max(400.),
                ],
            ),
            2 => crate::splitter::save_sizes(
                &self.project_root,
                "finance_exchange_splitter_sizes_v2",
                &[
                    self.exchange_w,
                    (viewport - self.exchange_w - 24.).max(400.),
                ],
            ),
            3 => crate::splitter::save_sizes(
                &self.project_root,
                "finance_rates_splitter_sizes_v2",
                &[self.rates_w, (viewport - self.rates_w - 24.).max(400.)],
            ),
            4 => crate::splitter::save_sizes(
                &self.project_root,
                "finance_charts_splitter_sizes_v3",
                &[self.charts_w, (viewport - self.charts_w - 24.).max(400.)],
            ),
            5 => crate::splitter::save_sizes(
                &self.project_root,
                "finance_reports_splitter_sizes_v1",
                &[self.reports_w, (viewport - self.reports_w - 24.).max(400.)],
            ),
            _ => {}
        }
        cx.notify();
    }

    fn selected_text(select: &Entity<SelectState<SearchableVec<String>>>, cx: &App) -> String {
        select
            .read(cx)
            .selected_value()
            .cloned()
            .unwrap_or_default()
    }

    fn current_filter(&self, cx: &App) -> TxFilter {
        let description = self.search_input.read(cx).value().to_string();
        let type_text = Self::selected_text(&self.filter_type, cx);
        let category = Self::selected_text(&self.filter_category, cx);
        let currency = Self::selected_text(&self.filter_currency, cx);
        TxFilter {
            description: if description.trim().is_empty() {
                None
            } else {
                Some(description)
            },
            category_type: match type_text.as_str() {
                "Expense" => Some(0),
                "Income" => Some(1),
                _ => None,
            },
            category_name: if let Some(name) = self.category_filter_override.clone() {
                Some(name)
            } else if category.is_empty() || category == "All categories" {
                None
            } else {
                Some(category)
            },
            currency_code: if currency.is_empty() || currency.starts_with("All") {
                None
            } else {
                Some(
                    currency
                        .split_whitespace()
                        .last()
                        .unwrap_or(&currency)
                        .to_string(),
                )
            },
            date_from: if self.use_date_filter {
                Some(self.filter_from.read(cx).value().to_string())
            } else {
                None
            },
            date_to: if self.use_date_filter {
                Some(self.filter_to.read(cx).value().to_string())
            } else {
                None
            },
        }
    }

    fn filter_active(&self, cx: &App) -> bool {
        let filter = self.current_filter(cx);
        filter.description.is_some()
            || filter.category_type.is_some()
            || filter.category_name.is_some()
            || filter.currency_code.is_some()
            || filter.date_from.is_some()
    }

    fn reload_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (default_currency, currencies, categories, expense_categories, income_categories) = {
            let Some(db) = self.db.as_ref() else {
                return;
            };
            (
                db.default_currency().ok(),
                db.currencies().unwrap_or_default(),
                db.categories().unwrap_or_default(),
                db.categories_by_type(0).unwrap_or_default(),
                db.categories_by_type(1).unwrap_or_default(),
            )
        };
        if let Some((code, id, symbol)) = default_currency {
            self.default_code = code;
            self.default_id = id;
            self.default_symbol = symbol;
        }
        self.currencies = currencies;
        self.categories = categories;
        self.expense_categories = expense_categories;
        self.income_categories = income_categories;
        if let Some(db) = self.db.as_ref() {
            self.description_pool = db.recent_descriptions(400).unwrap_or_default();
            self.category_history = db.category_history(800).unwrap_or_default();
        }
        if self.chart_categories.is_empty() {
            for category in &self.categories {
                self.chart_categories.insert(category.name.clone());
            }
        }
        let codes: Vec<String> = self.currencies.iter().map(|c| c.code.clone()).collect();
        let default_index = codes
            .iter()
            .position(|code| code == &self.default_code)
            .unwrap_or(0);
        self.currency_select = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(codes.clone()),
                Some(IndexPath::new(default_index)),
                window,
                cx,
            )
        });
        let mut filter_categories = vec!["All categories".to_string()];
        filter_categories.extend(self.categories.iter().map(|c| c.name.clone()));
        self.filter_category = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(filter_categories),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        let mut filter_currencies = vec!["All currencies".to_string()];
        filter_currencies.extend(
            self.currencies
                .iter()
                .map(|c| format!("{} {}", c.symbol, c.code)),
        );
        self.filter_currency = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(filter_currencies),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        self.exchange_from = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(codes.clone()),
                Some(IndexPath::new(default_index)),
                window,
                cx,
            )
        });
        let usd_index = codes.iter().position(|code| code == "USD").unwrap_or(0);
        self.exchange_to = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(codes.clone()),
                Some(IndexPath::new(usd_index)),
                window,
                cx,
            )
        });
        let mut rate_codes = vec!["All currencies".to_string()];
        rate_codes.extend(codes.iter().filter(|code| *code != "USD").cloned());
        self.rates_currency = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(rate_codes),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        self.reload_transactions(cx);
        self.reload_summaries();
        let (accounts, account_total, exchanges) = {
            let Some(db) = self.db.as_ref() else {
                return;
            };
            (
                db.accounts().unwrap_or_default(),
                db.total_accounts_balance(self.default_id).unwrap_or(0.0),
                db.exchanges().unwrap_or_default(),
            )
        };
        self.accounts = accounts;
        self.account_total = account_total;
        self.account_details = self.build_account_details();
        self.exchanges = exchanges;
        if let Some(from) = {
            self.db
                .as_ref()
                .and_then(|db| db.earliest_transaction_date().ok().flatten())
        } {
            self.rates_from
                .update(cx, |state, cx| state.set_value(from, window, cx));
        }
        self.reload_rates(cx);
        self.reload_chart(cx);
        self.reload_report();
        self.update_status(cx);
        cx.notify();
    }

    fn bind_tx_scroll(&self, cx: &mut Context<Self>) {
        let entity = cx.entity().downgrade();
        self.tx_list.set_scroll_handler(move |event, _, cx| {
            if !crate::table_list::near_end(event.visible_range.end, event.count, event.is_scrolled)
            {
                return;
            }
            let _ = entity.update(cx, |this, cx| this.load_more_transactions(cx));
        });
    }

    fn request_tx_autoload(&self, window: &Window, cx: &mut Context<Self>) {
        if self.show_all
            || !self.tx_has_more
            || self.tx_loading_more
            || self.tx_autoload.get()
            || !crate::table_list::near_bottom(&self.tx_list)
        {
            return;
        }
        self.tx_autoload.set(true);
        cx.defer_in(window, |this, _, cx| {
            this.tx_autoload.set(false);
            if crate::table_list::near_bottom(&this.tx_list) {
                this.load_more_transactions(cx);
            }
        });
    }

    fn request_rates_autoload(&self, window: &Window, cx: &mut Context<Self>) {
        if !self.rates_has_more
            || self.rates_loading_more
            || self.rates_autoload.get()
            || !crate::table_list::pane_near_bottom(&self.rates_scroll)
        {
            return;
        }
        self.rates_autoload.set(true);
        cx.defer_in(window, |this, _, cx| {
            this.rates_autoload.set(false);
            if crate::table_list::pane_near_bottom(&this.rates_scroll) {
                this.load_more_rates(cx);
            }
        });
    }

    fn load_more_rates(&mut self, cx: &mut Context<Self>) {
        if !self.rates_has_more || self.rates_loading_more {
            return;
        }
        self.rates_loading_more = true;
        self.rates_limit += self.load_more;
        self.reload_rates_with(cx, false);
        self.rates_loading_more = false;
        cx.notify();
    }

    fn load_more_transactions(&mut self, cx: &mut Context<Self>) {
        if self.show_all || !self.tx_has_more || self.tx_loading_more {
            return;
        }
        self.tx_loading_more = true;
        self.tx_limit += self.load_more;
        self.reload_transactions_with(cx, true);
        self.tx_loading_more = false;
    }

    fn reload_transactions(&mut self, cx: &mut Context<Self>) {
        self.reload_transactions_with(cx, false);
    }

    fn reload_transactions_with(&mut self, cx: &mut Context<Self>, append: bool) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let filter = self.current_filter(cx);
        let limit = if self.show_all {
            i64::MAX / 4
        } else {
            self.tx_limit
        };
        let previous_items = self.tx_items.len();
        match db.transactions(&filter, limit, 0) {
            Ok(rows) => {
                self.tx_has_more = !self.show_all && rows.len() as i64 >= self.tx_limit;
                self.transactions = rows;
            }
            Err(err) => {
                self.status = format!("Transactions: {err:#}");
            }
        }
        self.rebuild_tx_items(cx);
        if append {
            crate::table_list::append(&self.tx_list, previous_items, self.tx_items.len());
        } else {
            crate::table_list::reset(&self.tx_list, self.tx_items.len());
        }
        self.update_status(cx);
        cx.notify();
    }

    fn rebuild_tx_items(&mut self, cx: &App) {
        self.tx_items.clear();
        let grouped = !self.filter_active(cx);
        let today = CivilDate::today();
        let current_month = format!("{:04}-{:02}", today.year, today.month);
        let mut month_income: HashMap<String, f64> = HashMap::new();
        let mut month_expense: HashMap<String, f64> = HashMap::new();
        let mut day_income: HashMap<String, f64> = HashMap::new();
        let mut day_expense: HashMap<String, f64> = HashMap::new();
        let mut day_count: HashMap<String, usize> = HashMap::new();
        if let Some(db) = self.db.as_ref() {
            for row in &self.transactions {
                let major = db
                    .convert_amount(
                        row.amount_major(),
                        row.currency_id,
                        self.default_id,
                        Some(row.day()),
                    )
                    .unwrap_or(row.amount_major());
                let month = row.day().get(..7).unwrap_or(row.day()).to_string();
                if row.is_income() {
                    *month_income.entry(month).or_insert(0.0) += major;
                    *day_income.entry(row.day().to_string()).or_insert(0.0) += major;
                } else {
                    *month_expense.entry(month).or_insert(0.0) += major;
                    *day_expense.entry(row.day().to_string()).or_insert(0.0) += major;
                }
                *day_count.entry(row.day().to_string()).or_insert(0) += 1;
            }
        }
        if grouped {
            let current_income = month_income.get(&current_month).copied().unwrap_or(0.0);
            let current_expense = month_expense.get(&current_month).copied().unwrap_or(0.0);
            if current_income > 0.0 || current_expense > 0.0 {
                self.tx_items.push(TxItem::Month {
                    key: current_month.clone(),
                    current: true,
                    income: current_income,
                    expense: current_expense,
                });
            }
        }
        let mut previous_date = String::new();
        let mut previous_month = String::new();
        for (index, row) in self.transactions.iter().enumerate() {
            let day = row.day().to_string();
            let month = day.get(..7).unwrap_or(&day).to_string();
            if grouped && day != previous_date {
                if month != previous_month && month != current_month {
                    self.tx_items.push(TxItem::Month {
                        key: month.clone(),
                        current: false,
                        income: month_income.get(&month).copied().unwrap_or(0.0),
                        expense: month_expense.get(&month).copied().unwrap_or(0.0),
                    });
                    previous_month = month.clone();
                } else if previous_month.is_empty() {
                    previous_month = month.clone();
                }
                self.tx_items.push(TxItem::Day {
                    day: day.clone(),
                    count: day_count.get(&day).copied().unwrap_or(0),
                    income: day_income.get(&day).copied().unwrap_or(0.0),
                    expense: day_expense.get(&day).copied().unwrap_or(0.0),
                });
                previous_date = day;
            }
            self.tx_items.push(TxItem::Row(index));
        }
    }

    fn reload_summaries(&mut self) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let today = CivilDate::today();
        let today_s = today.format();
        let yesterday_s = today.add_days(-1).format();
        if let Ok((_, expenses)) =
            db.income_vs_expenses(self.default_id, Some(&today_s), Some(&today_s))
        {
            self.today_expense = expenses;
        }
        if let Ok((_, expenses)) =
            db.income_vs_expenses(self.default_id, Some(&yesterday_s), Some(&yesterday_s))
        {
            self.yesterday_expense = expenses;
        }
        if let Ok((income, expenses)) = db.income_vs_expenses(self.default_id, None, None) {
            self.total_income = income;
            self.total_expense = expenses;
        }
    }

    /// Fill Update Rate fields from a rates-table row (Python spinbox + date edit).
    fn select_rate_row(&mut self, rate_id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = self.rates.iter().find(|row| row.id == rate_id).cloned() else {
            return;
        };
        self.selected_rate = Some(rate_id);
        let code = row.to_code.clone();
        let date = row.date.clone();
        let stored = row.rate;
        self.select_rates_currency(&code, window, cx);
        self.rate_update_date
            .update(cx, |state, cx| state.set_value(date, window, cx));
        self.rate_update_value.update(cx, |state, cx| {
            state.set_value(format!("{stored:.6}"), window, cx);
        });
        cx.notify();
    }

    fn select_rates_currency(&mut self, code: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut codes = vec!["All currencies".to_string()];
        codes.extend(
            self.currencies
                .iter()
                .filter(|currency| currency.code != "USD")
                .map(|currency| currency.code.clone()),
        );
        let Some(ix) = codes.iter().position(|value| value == code) else {
            return;
        };
        self.rates_currency.update(cx, |state, cx| {
            state.set_selected_index(Some(IndexPath::new(ix)), window, cx);
        });
    }

    /// Load stored rate into Update Rate when the date picker changes (Python `on_exchange_item_update_changed`).
    fn sync_rate_update_value(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let code = Self::selected_text(&self.rates_currency, cx);
        if code.is_empty() || code.starts_with("All") {
            return;
        }
        let date = self.rate_update_date.read(cx).value().to_string();
        if date.trim().is_empty() {
            return;
        }
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let stored = db.rate_exact(&code, &date).ok().flatten().unwrap_or(0.0);
        self.rate_update_value.update(cx, |state, cx| {
            state.set_value(format!("{stored:.6}"), window, cx);
        });
    }

    fn reload_rates(&mut self, cx: &mut Context<Self>) {
        self.reload_rates_with(cx, true);
    }

    fn reload_rates_with(&mut self, cx: &mut Context<Self>, reset: bool) {
        let _ = cx;
        if reset {
            self.rates_limit = self.initial_count;
        }
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let code = Self::selected_text(&self.rates_currency, cx);
        let currency = if code.is_empty() || code.starts_with("All") {
            None
        } else {
            Some(code)
        };
        let from = self.rates_from.read(cx).value().to_string();
        let to = self.rates_to.read(cx).value().to_string();
        match db.rates(
            currency.as_deref(),
            Some(&from),
            Some(&to),
            self.rates_limit,
        ) {
            Ok(rows) => {
                self.rates_has_more = rows.len() as i64 >= self.rates_limit;
                self.rates = rows;
            }
            Err(_) => {
                self.rates.clear();
                self.rates_has_more = false;
            }
        }
    }

    fn reload_chart(&mut self, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        if let Ok(value) = self.compare_input.read(cx).value().parse::<i64>() {
            self.compare_months = value.max(1);
        }
        self.chart_period = match Self::selected_text(&self.chart_period_select, cx).as_str() {
            "Days" => 0,
            "Years" => 2,
            _ => 1,
        };
        let from = self.chart_from.read(cx).value().to_string();
        let to = self.chart_to.read(cx).value().to_string();
        let flow = db
            .daily_flow(self.default_id, Some(&from), Some(&to))
            .unwrap_or_default();
        let history = db
            .daily_flow(self.default_id, None, None)
            .unwrap_or_default();
        let selected: Vec<String> = self.chart_categories.iter().cloned().collect();
        self.chart_series.clear();
        self.chart_share = (Vec::new(), Vec::new());
        self.chart_heat = (HashMap::new(), String::new(), String::new());
        self.chart_title = self.chart_kind.label().to_string();
        match self.chart_kind {
            ChartKind::ExpenseShare => {
                let rows = db
                    .expense_rows_by_category(self.default_id, &from, &to)
                    .unwrap_or_default();
                let rows: Vec<_> = rows
                    .into_iter()
                    .filter(|(name, _, _)| selected.is_empty() || selected.contains(name))
                    .collect();
                self.chart_share = expense_share_stacks(&rows, self.chart_period);
            }
            ChartKind::Heatmap => {
                let mut days = HashMap::new();
                for day in &flow {
                    if day.expense > 0.0 {
                        days.insert(day.date.clone(), day.expense);
                    }
                }
                self.chart_heat = (days, from.clone(), to.clone());
            }
            ChartKind::Balance => {
                let mut running = 0.0;
                let mut points = Vec::new();
                for day in &history {
                    running += day.income - day.expense;
                    if day.date.as_str() >= from.as_str() && day.date.as_str() <= to.as_str() {
                        points.push((day.date.clone(), running));
                    }
                }
                self.chart_series.push((
                    "Balance".into(),
                    group_points_last(points, self.chart_period),
                ));
            }
            ChartKind::ExpenseIncome | ChartKind::ExpenseIncomeYears => {
                let income: Vec<(String, f64)> =
                    flow.iter().map(|d| (d.date.clone(), d.income)).collect();
                let expense: Vec<(String, f64)> =
                    flow.iter().map(|d| (d.date.clone(), d.expense)).collect();
                self.chart_series
                    .push(("Income".into(), group_points(income, self.chart_period)));
                self.chart_series
                    .push(("Expense".into(), group_points(expense, self.chart_period)));
            }
            ChartKind::IncomeMinusExpense => {
                let points: Vec<(String, f64)> = flow
                    .iter()
                    .map(|d| (d.date.clone(), d.income - d.expense))
                    .collect();
                self.chart_series.push((
                    "Income - Expense".into(),
                    group_points(points, self.chart_period),
                ));
            }
            ChartKind::Category => {
                let totals = db
                    .category_expense_totals(self.default_id, Some(&from), Some(&to), &selected)
                    .unwrap_or_default();
                self.chart_series.push(("Expense".into(), totals));
            }
            ChartKind::CompareLast
            | ChartKind::CompareSame
            | ChartKind::CompareYears
            | ChartKind::BalanceYears => {
                let monthly = db
                    .monthly_income_expense(self.default_id)
                    .unwrap_or_default();
                let mut by_year: HashMap<String, Vec<(String, f64)>> = HashMap::new();
                for (month, income, expense) in monthly {
                    let year = month.get(..4).unwrap_or(&month).to_string();
                    let label = month.get(5..).unwrap_or(&month).to_string();
                    by_year
                        .entry(year)
                        .or_default()
                        .push((label, income - expense));
                }
                let mut years: Vec<String> = by_year.keys().cloned().collect();
                years.sort();
                let take = self.compare_months.max(1) as usize;
                for year in years.into_iter().rev().take(take.min(6)).rev() {
                    if let Some(points) = by_year.remove(&year) {
                        self.chart_series.push((year, points));
                    }
                }
            }
            ChartKind::AverageSalary => {
                let yearly = db
                    .yearly_income_expense(self.default_id)
                    .unwrap_or_default();
                let annual: Vec<(String, f64)> = yearly
                    .iter()
                    .map(|(year, income, _)| (year.clone(), *income))
                    .collect();
                let monthly: Vec<(String, f64)> = yearly
                    .iter()
                    .map(|(year, income, _)| (year.clone(), income / 12.0))
                    .collect();
                self.chart_series.push(("Annual Income".into(), annual));
                self.chart_series
                    .push(("Average Monthly Income".into(), monthly));
            }
        }
    }

    fn reload_report(&mut self) {
        let kind = REPORT_TYPES
            .get(self.selected_report)
            .copied()
            .unwrap_or("Monthly Summary");
        self.report_headers.clear();
        self.report_rows.clear();
        self.report_groups.clear();
        if matches!(kind, "Yearly Summary") {
            self.fill_period_expense_report(false);
            return;
        }
        if matches!(kind, "Monthly Summary") {
            self.fill_period_expense_report(true);
            return;
        }
        if matches!(kind, "Month Summary" | "Year Summary") {
            self.fill_period_drilldown(kind == "Month Summary");
            return;
        }
        if matches!(kind, "Monthly Income vs Previous Years") {
            self.fill_monthly_income_year_delta();
            return;
        }
        if matches!(kind, "Income vs Expenses") {
            self.fill_income_vs_expenses();
            return;
        }
        if matches!(kind, "Category Analysis") {
            self.fill_category_analysis();
            return;
        }
        let Some(db) = self.db.as_ref() else {
            return;
        };
        match kind {
            "Account Balances" => {
                self.report_headers = vec![
                    "Name".into(),
                    "Balance".into(),
                    "Currency".into(),
                    "Liquid".into(),
                    "Cash".into(),
                ];
                for account in db.accounts().unwrap_or_default() {
                    self.report_rows.push(vec![
                        account.name.clone(),
                        format_amount(account.balance_major(), true, 2),
                        account.currency_code.clone(),
                        if account.is_liquid { "👍" } else { "⛔" }.into(),
                        if account.is_cash { "💵" } else { "💳" }.into(),
                    ]);
                }
            }
            "Average Salary by Year" => {
                self.report_headers = vec![
                    "Year".into(),
                    "Average Monthly Income".into(),
                    "Annual Income".into(),
                ];
                for (year, income, _) in db
                    .yearly_income_expense(self.default_id)
                    .unwrap_or_default()
                {
                    self.report_rows.push(vec![
                        year,
                        format_amount(income / 12.0, true, 2),
                        format_amount(income, true, 2),
                    ]);
                }
            }
            "Currency Analysis" => {
                self.report_headers = vec![
                    "Currency".into(),
                    "Transaction Count".into(),
                    "Total Amount".into(),
                ];
                for (code, count, total) in db.transaction_totals_by_currency().unwrap_or_default()
                {
                    self.report_rows
                        .push(vec![code, count.to_string(), format!("{total:.2}")]);
                }
            }
            _ => {}
        }
    }

    fn shift_report_period(&mut self, monthly: bool, step: i32) {
        if monthly {
            let index = self.report_year * 12 + self.report_month as i32 - 1 + step;
            self.report_year = index.div_euclid(12);
            self.report_month = index.rem_euclid(12) as u32 + 1;
        } else {
            self.report_year += step;
        }
        self.reload_report();
    }

    /// Income, expenses, and balance for today and the last 7, 30, 90, 365 days.
    fn fill_income_vs_expenses(&mut self) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        self.report_headers = vec![
            "Period".into(),
            "Income".into(),
            "Expenses".into(),
            "Balance".into(),
        ];
        let today = CivilDate::today();
        let money =
            |value: f64| with_currency(&format_amount(value, true, 2), &self.default_symbol);
        for (label, days) in [
            ("Today", 0),
            ("Last 7 days", 7),
            ("Last 30 days", 30),
            ("Last 90 days", 90),
            ("Last 365 days", 365),
        ] {
            let (income, expense) = db
                .income_vs_expenses(
                    self.default_id,
                    Some(&today.add_days(-days).format()),
                    Some(&today.format()),
                )
                .unwrap_or((0.0, 0.0));
            self.report_rows.push(vec![
                label.into(),
                money(income),
                money(expense),
                money(income - expense),
            ]);
        }
    }

    /// Expenses and income by category for the last 30 days.
    fn fill_category_analysis(&mut self) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        self.report_headers = vec!["Category".into(), "Amount".into(), "Type".into()];
        let today = CivilDate::today();
        let (from, to) = (today.add_days(-30).format(), today.format());
        let money =
            |value: f64| with_currency(&format_amount(value, true, 2), &self.default_symbol);
        for (category_type, title, kind) in [(0, "EXPENSES", "Expense"), (1, "INCOME", "Income")] {
            let totals = db
                .category_totals_by_type(self.default_id, &from, &to, category_type)
                .unwrap_or_default();
            if totals.is_empty() {
                continue;
            }
            self.report_rows
                .push(vec![title.into(), String::new(), String::new()]);
            for (name, value) in totals {
                self.report_rows.push(vec![name, money(value), kind.into()]);
            }
        }
    }

    /// Month or Year Summary: expenses of the chosen period by category, each
    /// followed by its transactions. Categories and transactions go largest first.
    fn fill_period_drilldown(&mut self, monthly: bool) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let (from, to) = if monthly {
            let last = crate::soft_calendar::days_in_month(self.report_year, self.report_month);
            (
                format!("{:04}-{:02}-01", self.report_year, self.report_month),
                format!("{:04}-{:02}-{last:02}", self.report_year, self.report_month),
            )
        } else {
            (
                format!("{:04}-01-01", self.report_year),
                format!("{:04}-12-31", self.report_year),
            )
        };
        self.report_headers = vec!["Category / Item".into(), "Amount".into(), "Date".into()];
        let money =
            |value: f64| with_currency(&format_amount(value, true, 2), &self.default_symbol);
        let mut groups: Vec<(String, f64, Vec<(String, String, f64)>)> = Vec::new();
        for (name, date, description, amount) in db
            .expense_transactions(self.default_id, &from, &to)
            .unwrap_or_default()
        {
            match groups.iter_mut().find(|group| group.0 == name) {
                Some(group) => {
                    group.1 += amount;
                    group.2.push((date, description, amount));
                }
                None => groups.push((name, amount, vec![(date, description, amount)])),
            }
        }
        groups.sort_by(|a, b| b.1.total_cmp(&a.1));
        let grand: f64 = groups.iter().map(|group| group.1).sum();
        self.report_groups.clear();
        for (name, total, mut items) in groups {
            items.sort_by(|a, b| b.2.total_cmp(&a.2));
            let lines = items
                .into_iter()
                .map(|(date, description, amount)| {
                    let item = if description.trim().is_empty() {
                        "—".to_string()
                    } else {
                        description
                    };
                    (item, money(amount), date)
                })
                .collect();
            self.report_groups.push(ReportGroup {
                name,
                total: money(total),
                items: lines,
            });
        }
        self.report_rows
            .push(vec!["TOTAL".into(), money(grand), String::new()]);
    }

    fn fill_monthly_income_year_delta(&mut self) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let monthly = db
            .monthly_income_expense(self.default_id)
            .unwrap_or_default();
        let today = CivilDate::today();
        let current_year = today.year;
        let current_month = today.month;
        let previous_year = current_year - 1;
        let show_remainder = current_month < 12;
        let mut years: Vec<i32> = monthly
            .iter()
            .filter_map(|(key, _, _)| key.get(..4)?.parse().ok())
            .filter(|year| *year < current_year)
            .collect();
        years.sort_unstable();
        years.dedup();
        years.reverse();
        let mut headers = vec!["Month".into(), current_year.to_string()];
        if show_remainder {
            headers.push(previous_year.to_string());
        }
        headers.extend(years.iter().map(|year| format!("vs {year}")));
        self.report_headers = headers;
        let income_for = |year: i32, month: u32| {
            let key = format!("{year}-{month:02}");
            monthly
                .iter()
                .find(|(period, _, _)| period == &key)
                .map(|(_, income, _)| *income)
                .unwrap_or(0.0)
        };
        const MONTHS: [&str; 12] = [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ];
        let mut total_current = 0.0;
        let mut total_deltas = vec![0.0; years.len()];
        let mut total_baselines = vec![0.0; years.len()];
        for month in 1..=12 {
            let elapsed = month <= current_month;
            let mut row = vec![MONTHS[(month - 1) as usize].to_string()];
            if elapsed {
                let current_income = income_for(current_year, month);
                total_current += current_income;
                row.push(format_amount(current_income, true, 2));
            } else {
                row.push("—".into());
            }
            if show_remainder {
                if elapsed {
                    row.push("—".into());
                } else {
                    row.push(format_amount(income_for(previous_year, month), true, 2));
                }
            }
            let reference = if elapsed {
                income_for(current_year, month)
            } else {
                income_for(previous_year, month)
            };
            for (index, year) in years.iter().enumerate() {
                if !elapsed && *year == previous_year {
                    row.push("—".into());
                    continue;
                }
                let baseline = income_for(*year, month);
                let delta = reference - baseline;
                let sign = if delta > 0.0 { "+" } else { "" };
                row.push(format!(
                    "{sign}{}\n{}",
                    format_amount(delta, true, 2),
                    format_amount(baseline, true, 2)
                ));
                if elapsed {
                    total_deltas[index] += delta;
                    total_baselines[index] += baseline;
                }
            }
            self.report_rows.push(row);
        }
        let mut total_row = vec!["TOTAL".into(), format_amount(total_current, true, 2)];
        if show_remainder {
            total_row.push("—".into());
        }
        for (delta, baseline) in total_deltas.into_iter().zip(total_baselines) {
            let sign = if delta > 0.0 { "+" } else { "" };
            total_row.push(format!(
                "{sign}{}\n{}",
                format_amount(delta, true, 2),
                format_amount(baseline, true, 2)
            ));
        }
        self.report_rows.push(total_row);
    }

    fn fill_period_expense_report(&mut self, monthly: bool) {
        let default_id = self.default_id;
        let totals = {
            let Some(db) = self.db.as_ref() else {
                return;
            };
            if monthly {
                db.monthly_expense_by_category(default_id)
                    .unwrap_or_default()
            } else {
                db.yearly_expense_by_category(default_id)
                    .unwrap_or_default()
            }
        };
        let categories = self.expense_summary_categories();
        let period_header = if monthly { "Month" } else { "Year" };
        self.report_headers = vec![period_header.into(), "Total".into(), "Cafe + Food".into()];
        self.report_headers.extend(categories.iter().cloned());
        let mut by_period: HashMap<String, HashMap<String, f64>> = HashMap::new();
        for (period, name, amount) in totals {
            by_period.entry(period).or_default().insert(name, amount);
        }
        let mut periods: Vec<String> = by_period.keys().cloned().collect();
        periods.sort();
        periods.reverse();
        for period in periods {
            let amounts = by_period.get(&period).cloned().unwrap_or_default();
            let total: f64 = categories
                .iter()
                .map(|name| amounts.get(name).copied().unwrap_or(0.0))
                .sum();
            let combined: f64 = categories
                .iter()
                .filter(|name| category_has_token(name, "cafe") || category_has_token(name, "food"))
                .map(|name| amounts.get(name).copied().unwrap_or(0.0))
                .sum();
            let mut row = vec![
                period,
                format_amount(total, true, 2),
                format_amount(combined, true, 2),
            ];
            for name in &categories {
                row.push(format_amount(
                    amounts.get(name).copied().unwrap_or(0.0),
                    true,
                    2,
                ));
            }
            self.report_rows.push(row);
        }
    }

    fn expense_summary_categories(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .expense_categories
            .iter()
            .map(|category| category.name.clone())
            .collect();
        names.sort_by(|a, b| {
            expense_summary_sort_key(a)
                .cmp(&expense_summary_sort_key(b))
                .then_with(|| a.cmp(b))
        });
        names
    }

    fn exchange_loss(&self, row: &ExchangeRow, date: Option<&str>) -> f64 {
        let Some(db) = self.db.as_ref() else {
            return 0.0;
        };
        let Some(from) = db.currency_by_code(&row.from_code).ok().flatten() else {
            return 0.0;
        };
        let Some(to) = db.currency_by_code(&row.to_code).ok().flatten() else {
            return 0.0;
        };
        let amount_from = minor_to_major(row.amount_from_minor, row.from_subdivision);
        let amount_to = minor_to_major(row.amount_to_minor, row.to_subdivision);
        let fee = minor_to_major(row.fee_minor, row.from_subdivision);
        let rate = db.convert_amount(1.0, from.id, to.id, date).unwrap_or(0.0);
        if rate == 0.0 {
            return 0.0;
        }
        let expected_from = amount_to / rate;
        let loss_from = -((amount_from + fee) - expected_from);
        if from.id == self.default_id {
            loss_from
        } else {
            db.convert_amount(loss_from, from.id, self.default_id, None)
                .unwrap_or(loss_from)
        }
    }

    fn build_account_details(&self) -> String {
        let Some(db) = self.db.as_ref() else {
            return String::new();
        };
        let totals = db.currency_account_totals().unwrap_or_default();
        let mut lines = Vec::new();
        let mut codes: Vec<String> = totals.keys().cloned().collect();
        codes.sort();
        for code in codes {
            let balance = totals.get(&code).copied().unwrap_or(0.0);
            let symbol = self
                .currencies
                .iter()
                .find(|c| c.code == code)
                .map(|c| c.symbol.clone())
                .unwrap_or_else(|| code.clone());
            if code == self.default_code {
                lines.push(format!(
                    "{code}: {}",
                    with_currency(&format_comma_amount(balance), &self.default_symbol)
                ));
            } else if let Some(from) = self.currencies.iter().find(|c| c.code == code) {
                let converted = db
                    .convert_amount(balance, from.id, self.default_id, None)
                    .unwrap_or(balance);
                lines.push(format!(
                    "{code}: {} → {}",
                    with_currency(&format_comma_amount(balance), &symbol),
                    with_currency(&format_comma_amount(converted), &self.default_symbol)
                ));
            }
        }
        lines.join("\n")
    }

    fn update_status(&mut self, cx: &App) {
        let mut parts = Vec::new();
        if self.filter_active(cx) {
            parts.push("Filtered".to_string());
        }
        if !self.transactions.is_empty() {
            parts.push(format!("{} loaded", self.transactions.len()));
        }
        if self.tx_has_more {
            parts.push("more below".into());
        }
        if parts.is_empty() {
            if let Some(db) = self.db.as_ref() {
                self.status = format!("Opened {}", db.path.display());
            }
        } else {
            self.status = parts.join(" · ");
        }
    }

    fn any_form_input_focused(&self, window: &Window, cx: &App) -> bool {
        [
            &self.description_input,
            &self.amount_input,
            &self.date_input,
            &self.tag_input,
            &self.search_input,
            &self.filter_from,
            &self.filter_to,
            &self.exchange_from_amount,
            &self.exchange_to_amount,
            &self.exchange_rate,
            &self.exchange_fee,
            &self.exchange_desc,
            &self.exchange_date,
            &self.rates_from,
            &self.rates_to,
            &self.rate_days,
            &self.rate_update_date,
            &self.rate_update_value,
            &self.chart_from,
            &self.chart_to,
            &self.compare_input,
        ]
        .into_iter()
        .any(|input| input.read(cx).focus_handle(cx).is_focused(window))
    }

    fn copy_selected_tx(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_tx else {
            return;
        };
        let Some(row) = self.transactions.iter().find(|row| row.id == id) else {
            return;
        };
        let text = format!(
            "{}\t{}\t{}\t{}\t{}\t{}",
            row.day(),
            row.description,
            format_amount(row.amount_major(), true, 2),
            row.category_name,
            row.currency_code,
            row.tag
        );
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.status = "Copied selected transaction".into();
        cx.notify();
    }

    fn export_transactions(&mut self, prefer_xlsx: bool, cx: &mut Context<Self>) {
        let headers = vec![
            "Date".into(),
            "Description".into(),
            "Amount".into(),
            "Category".into(),
            "Currency".into(),
            "Tag".into(),
        ];
        let rows: Vec<Vec<String>> = self
            .transactions
            .iter()
            .map(|row| {
                vec![
                    row.date.clone(),
                    row.description.clone(),
                    format_amount(row.amount_major(), true, 2),
                    row.category_name.clone(),
                    row.currency_code.clone(),
                    row.tag.clone(),
                ]
            })
            .collect();
        let start = self.project_root.join("temp");
        let suggested = crate::table_export::suggested_name("transactions", prefer_xlsx);
        let view = cx.entity();
        crate::table_export::save_with_dialog(
            cx,
            start,
            suggested,
            headers,
            rows,
            "Transactions".into(),
            move |cx, result| {
                let _ = view.update(cx, |this, cx| {
                    this.status = match result {
                        Ok(path) => format!("Exported {}", path.display()),
                        Err(err) => format!("Export failed: {err}"),
                    };
                    cx.notify();
                });
            },
        );
    }

    fn add_transaction(&mut self, cx: &mut Context<Self>) {
        let Some(category_name) = self.selected_category.clone() else {
            self.status = "Category: not selected".into();
            cx.notify();
            return;
        };
        let description = self.description_input.read(cx).value().to_string();
        if description.trim().is_empty() {
            self.status = "Description is required".into();
            cx.notify();
            return;
        }
        let Some(amount) = parse_amount(&self.amount_input.read(cx).value()) else {
            self.status = "Amount is invalid".into();
            cx.notify();
            return;
        };
        let date = self.date_input.read(cx).value().to_string();
        let tag = self.tag_input.read(cx).value().to_string();
        let currency_code = Self::selected_text(&self.currency_select, cx);
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let Some(category_id) = db.category_id_by_name(&category_name).ok().flatten() else {
            self.status = "Unknown category".into();
            cx.notify();
            return;
        };
        let currency_id = db
            .currency_by_code(&currency_code)
            .ok()
            .flatten()
            .map(|c| c.id)
            .unwrap_or(self.default_id);
        if let Err(err) =
            db.add_transaction(amount, &description, category_id, currency_id, &date, &tag)
        {
            self.status = format!("Add failed: {err:#}");
            cx.notify();
            return;
        }
        self.reload_transactions(cx);
        self.reload_summaries();
        self.reload_chart(cx);
        self.reload_report();
    }

    fn add_exchange(&mut self, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let from_code = Self::selected_text(&self.exchange_from, cx);
        let to_code = Self::selected_text(&self.exchange_to, cx);
        let Some(from) = db.currency_by_code(&from_code).ok().flatten() else {
            return;
        };
        let Some(to) = db.currency_by_code(&to_code).ok().flatten() else {
            return;
        };
        let amount_from = parse_amount(&self.exchange_from_amount.read(cx).value()).unwrap_or(0.0);
        let amount_to = parse_amount(&self.exchange_to_amount.read(cx).value()).unwrap_or(0.0);
        let rate = parse_amount(&self.exchange_rate.read(cx).value()).unwrap_or(0.0);
        let fee = parse_amount(&self.exchange_fee.read(cx).value()).unwrap_or(0.0);
        let date = self.exchange_date.read(cx).value().to_string();
        let description = self.exchange_desc.read(cx).value().to_string();
        if let Err(err) = db.add_exchange(
            from.id,
            to.id,
            amount_from,
            amount_to,
            rate,
            fee,
            &date,
            &description,
        ) {
            self.status = format!("Exchange failed: {err:#}");
        } else {
            self.exchanges = db.exchanges().unwrap_or_default();
        }
        cx.notify();
    }

    fn calculate_exchange_to(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let amount_from = parse_amount(&self.exchange_from_amount.read(cx).value()).unwrap_or(0.0);
        let rate = parse_amount(&self.exchange_rate.read(cx).value()).unwrap_or(0.0);
        let fee = parse_amount(&self.exchange_fee.read(cx).value()).unwrap_or(0.0);
        let amount_to = ((amount_from - fee) * rate).max(0.0);
        self.exchange_to_amount.update(cx, |state, cx| {
            state.set_value(format!("{amount_to:.2}"), window, cx);
        });
        cx.notify();
    }

    fn open_date_popup(&mut self, target: DateTarget, cx: &mut Context<Self>) {
        self.date_popup = Some(target);
        cx.notify();
    }

    fn apply_calendar_date(
        &mut self,
        date: CivilDate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let value = date.format();
        if let Some(target) = self.date_popup {
            let state = match target {
                DateTarget::Entry => &self.date_input,
                DateTarget::FilterFrom => &self.filter_from,
                DateTarget::FilterTo => &self.filter_to,
                DateTarget::Exchange => &self.exchange_date,
                DateTarget::RatesFrom => &self.rates_from,
                DateTarget::RatesTo => &self.rates_to,
                DateTarget::RateUpdate => &self.rate_update_date,
                DateTarget::ChartFrom => &self.chart_from,
                DateTarget::ChartTo => &self.chart_to,
            };
            state.update(cx, |input, cx| input.set_value(value, window, cx));
            if matches!(target, DateTarget::RateUpdate) {
                self.sync_rate_update_value(window, cx);
            }
        }
        self.date_popup = None;
        cx.notify();
    }

    fn category_caption_tooltip(&self) -> String {
        let pinned = self.pinned_category.as_deref() == self.selected_category.as_deref()
            && self.selected_category.is_some();
        if pinned {
            return "Category is fixed — it stays selected after Add. Click X to unpin.".into();
        }
        if let Some(name) = self.selected_category.as_ref() {
            if let Some(category) = self.categories.iter().find(|c| c.name == *name) {
                return format!("Category: {}", category_label(category));
            }
        }
        "Choose a category in the adjacent panel".into()
    }

    fn group(title: &'static str, p: &Palette, body: impl IntoElement) -> impl IntoElement {
        // Python Finance `QGroupBox` keeps the title on the group itself.
        // A caption on the top edge reads as the group name, not a loose form label.
        if title.is_empty() {
            return v_flex().w_full().child(body).into_any_element();
        }
        div()
            .relative()
            .w_full()
            .pt(px(9.))
            .child(
                v_flex()
                    .w_full()
                    .px(px(8.))
                    .pt(px(12.))
                    .pb(px(8.))
                    .gap_2()
                    .rounded_md()
                    .border_1()
                    .border_color(p.border)
                    .child(body),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left(px(10.))
                    .px(px(4.))
                    .bg(p.tile_bg)
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(title),
            )
            .into_any_element()
    }

    fn apply_tx_splitter(&mut self, window: &Window) {
        // Match Python `_configure_transactions_splitter`: scale saved sizes to
        // the pane and keep the form from eating the table (`total // 4`).
        if self.tx_splitter_user_moved {
            return;
        }
        let total = (px_f32(window.viewport_size().width) - 16.).max(1.);
        let saved = self.tx_saved;
        let mut sizes = saved;
        let sum = saved[0] + saved[1] + saved[2];
        if (sum - total).abs() > 0.5 {
            let scale = total / sum.max(1.);
            sizes[0] = (saved[0] * scale).round().max(1.);
            sizes[1] = (saved[1] * scale).round().max(1.);
            sizes[2] = (total - sizes[0] - sizes[1]).max(1.);
        }
        sizes[0] = sizes[0].min((total / 4.).max(280.)).max(280.);
        sizes[1] = sizes[1].max(260.);
        sizes[2] = (total - sizes[0] - sizes[1] - crate::splitter::HANDLE_PX * 2.).max(1.);
        self.tx_form_w = sizes[0];
        self.tx_cat_w = sizes[1];
    }

    fn step_amount(&mut self, increment: bool, window: &mut Window, cx: &mut Context<Self>) {
        let current = parse_amount(&self.amount_input.read(cx).value()).unwrap_or(0.0);
        let next = if increment {
            current + 1.0
        } else {
            (current - 1.0).max(0.0)
        };
        self.amount_input.update(cx, |state, cx| {
            state.set_value(format!("{next:.2}"), window, cx);
        });
        cx.notify();
    }

    fn compact_amount_input(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        // Python `CompactDoubleSpinBox`: stacked arrows on the right of the value.
        // Overlay the hit targets so the field stays narrow enough for the currency combo.
        let step_btn = |id: &'static str, up: bool, icon: LucideIcon| {
            div()
                .id(id)
                .w(px(16.))
                .h(px(14.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.step_amount(up, window, cx);
                }))
                .child(
                    Icon::new(icon)
                        .with_size(px(10.))
                        .text_color(p.text_secondary),
                )
        };
        div()
            .id("fin-amount-field")
            .relative()
            .w_full()
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "up" => {
                        this.step_amount(true, window, cx);
                        cx.stop_propagation();
                    }
                    "down" => {
                        this.step_amount(false, window, cx);
                        cx.stop_propagation();
                    }
                    _ => {}
                }
            }))
            .child(
                Input::new(&self.amount_input)
                    .bg(crate::field_chrome::field_fill(cx))
                    .w_full()
                    .pr(px(18.))
                    .text_align(TextAlign::Right),
            )
            .child(
                v_flex()
                    .absolute()
                    .right(px(2.))
                    .top_0()
                    .bottom_0()
                    .w(px(16.))
                    .justify_center()
                    .child(step_btn("fin-amount-up", true, LucideIcon::ChevronUp))
                    .child(step_btn("fin-amount-down", false, LucideIcon::ChevronDown)),
            )
    }

    fn summary_card(
        title: &'static str,
        value: &str,
        today: bool,
        p: &Palette,
    ) -> impl IntoElement {
        // Match Python `DaySummaryCard`: 18px Lucide caption, TITLE_LARGE value.
        let icon = if today {
            LucideIcon::Wallet
        } else {
            LucideIcon::CalendarDays
        };
        v_flex()
            .w_full()
            .min_h(px(96.))
            .p(px(12.))
            .gap(px(4.))
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .items_start()
            .child(
                h_flex()
                    .w_full()
                    .gap(px(8.))
                    .items_center()
                    .child(
                        Icon::new(icon)
                            .with_size(px(18.))
                            .text_color(p.text_secondary),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.text_secondary)
                            .child(title),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .text_size(px(38.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(value.to_string()),
            )
    }

    fn date_field(
        &self,
        id: &'static str,
        target: DateTarget,
        state: &Entity<InputState>,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let entity = cx.entity();
        let calendar_icon = div()
            .id(format!("{id}-cal"))
            .cursor_pointer()
            .tooltip(crate::tooltip::hover("Open calendar"))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, _, cx| this.open_date_popup(target, cx)))
            .child(
                Icon::new(LucideIcon::Calendar)
                    .with_size(px(14.))
                    .text_color(p.accent),
            );
        let chevron = div()
            .id(format!("{id}-chevron"))
            .cursor_pointer()
            .tooltip(crate::tooltip::hover("Open calendar"))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, _, cx| this.open_date_popup(target, cx)))
            .child(
                Icon::new(LucideIcon::ChevronDown)
                    .with_size(px(12.))
                    .text_color(p.text_secondary),
            );
        div()
            .id(id)
            .relative()
            .w_full()
            .on_prepaint(move |bounds, _, cx| {
                entity.update(cx, |this, _| this.date_bounds = bounds);
            })
            .child(crate::field_chrome::wrap_fill_plain(
                state,
                window,
                cx,
                Input::new(state)
                    .w_full()
                    .prefix(calendar_icon)
                    .suffix(chevron),
            ))
    }

    fn render_titlebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let content_w = (px_f32(window.viewport_size().width)
            - crate::caption_chrome::TITLEBAR_CONTROLS_W)
            .max(200.);
        crate::caption_chrome::caption_title_bar()
            .h(px(crate::caption_chrome::CAPTION_ROW_PX))
            .bg(p.titlebar_bg)
            .border_color(gpui_kit::transparent_black())
            .child(
                h_flex()
                    .id("fin-caption")
                    .h_full()
                    .w(px(content_w))
                    .min_w_0()
                    .pr_1()
                    .gap_2()
                    .items_center()
                    .overflow_hidden()
                    .child(crate::caption_chrome::caption_icon_button(
                        self.caption_icon.clone(),
                        p.text,
                        WINDOW_TITLE,
                        window,
                    ))
                    .child(crate::caption_chrome::caption_title(
                        if self.presentation_mode {
                            "Finance Tracker - Harrix Swiss Knife — Presentation mode"
                        } else {
                            "Finance Tracker - Harrix Swiss Knife"
                        },
                        p.text,
                    ))
                    .child(crate::caption_chrome::caption_tabs(
                        "fin-tabs",
                        [
                            "Transactions",
                            "Accounts",
                            "Currency Exchange",
                            "Exchange Rates",
                            "Charts",
                            "Reports",
                        ],
                        self.page.index(),
                        p.text_secondary,
                        p.text,
                        p.accent,
                        cx.listener(|this, index: &usize, _, cx| {
                            this.page = Page::from_index(*index);
                            if this.page == Page::Rates {
                                this.reload_rates(cx);
                            }
                            if this.page == Page::Charts {
                                this.reload_chart(cx);
                            }
                            if this.page == Page::Reports {
                                this.reload_report();
                            }
                            cx.notify();
                        }),
                    ))
                    .child(div().flex_1())
                    .child(self.render_app_menus(cx))
                    .child(crate::caption_chrome::caption_theme_toggle(
                        "fin-theme",
                        "fin-theme-btn",
                        self.dark,
                        p.text,
                        cx.listener(|this, _, _, cx| this.toggle_theme(cx)),
                    )),
            )
    }

    fn render_category_list(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let mut list = v_flex().w_full().gap_1();
        list = list.child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_secondary)
                .child("EXPENSE"),
        );
        for category in &self.expense_categories {
            list = list.child(self.category_row(category, p, cx));
        }
        list = list.child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_secondary)
                .pt_2()
                .child("INCOME"),
        );
        for category in &self.income_categories {
            list = list.child(self.category_row(category, p, cx));
        }
        crate::scroll_pane::vertical("fin-categories", &self.categories_scroll, list)
    }

    fn category_row(
        &self,
        category: &Category,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.selected_category.as_deref() == Some(category.name.as_str());
        let pinned = self.pinned_category.as_deref() == Some(category.name.as_str());
        let name = category.name.clone();
        let menu_name = category.name.clone();
        let label = category_label(category);
        let icon_name = category_icon_name(category);
        let icon = lucide_icon(icon_name);
        let icon_color = hexa(category_color(icon_name), 1.0);
        let view = cx.entity();
        div()
            .id(format!("fin-cat-{}", category.id))
            .w_full()
            .px_2()
            .py_1()
            .rounded_md()
            .cursor_pointer()
            .when(selected, |el| {
                el.bg(p.selection).border_1().border_color(p.accent)
            })
            .when(!selected, |el| el.hover(|s| s.bg(p.hover)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.selected_category = Some(name.clone());
                cx.notify();
            }))
            .context_menu(move |menu, _, cx| {
                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                let pin_name = menu_name.clone();
                if pinned {
                    menu.item(
                        PopupMenuItem::new("Unpin category")
                            .icon(crate::app_menu::menu_icon(LucideIcon::PinOff))
                            .on_click({
                                let view = view.clone();
                                move |_, _, cx| {
                                    let _ = view.update(cx, |this, cx| this.unpin_category(cx));
                                }
                            }),
                    )
                } else {
                    menu.item(
                        PopupMenuItem::new("Fix category")
                            .icon(crate::app_menu::menu_icon(LucideIcon::Pin))
                            .on_click({
                                let view = view.clone();
                                move |_, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.selected_category = Some(pin_name.clone());
                                        this.pin_category(cx);
                                    });
                                }
                            }),
                    )
                }
            })
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .when_some(icon, |el, icon| {
                        el.child(Icon::new(icon).with_size(px(16.)).text_color(icon_color))
                    })
                    .child(div().text_sm().text_color(p.text).child(label)),
            )
    }

    fn render_transactions(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let category_caption = self
            .selected_category
            .as_ref()
            .and_then(|name| {
                self.categories
                    .iter()
                    .find(|c| c.name == *name)
                    .map(category_label)
            })
            .map(|label| {
                if self.pinned_category.as_deref() == self.selected_category.as_deref() {
                    format!("Category: {label} · fixed")
                } else {
                    format!("Category: {label}")
                }
            })
            .unwrap_or_else(|| "Category: not selected".into());
        let today_text = format_amount_with_currency(self.today_expense, &self.default_symbol);
        let yesterday_text =
            format_amount_with_currency(self.yesterday_expense, &self.default_symbol);
        let form_w = self.tx_form_w;
        let cat_w = self.tx_cat_w;
        let accent = p.accent;
        h_flex()
            .id("fin-tx-panes")
            .size_full()
            .p_2()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.end_split(window, cx);
                }),
            )
            .child(
                v_flex()
                    .w(px(form_w))
                    .flex_shrink_0()
                    .h_full()
                    .gap_2()
                    .child(Self::group(
                        "New transaction",
                        p,
                        v_flex()
                            .gap_2()
                            .child(
                                div()
                                    .id("fin-category-now")
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text_secondary)
                                    .tooltip(crate::tooltip::hover(self.category_caption_tooltip()))
                                    .child(category_caption),
                            )
                            .child(Self::labeled(
                                "Description:",
                                crate::field_chrome::wrap_tip(
                                    &self.description_input,
                                    window,
                                    cx,
                                    Input::new(&self.description_input).w_full(),
                                    None,
                                    "Clear description",
                                ),
                                p,
                            ))
                            .children(self.description_hints.iter().enumerate().map(
                                |(ix, hint)| {
                                    let text = hint.clone();
                                    div()
                                        .id(format!("fin-desc-hint-{ix}"))
                                        .px_2()
                                        .py_1()
                                        .rounded_md()
                                        .cursor_pointer()
                                        .hover(|s| s.bg(p.hover))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.description_input.update(cx, |state, cx| {
                                                state.set_value(text.clone(), window, cx);
                                            });
                                            this.description_hints.clear();
                                            this.refresh_entry_hints(cx);
                                        }))
                                        .child(
                                            div().text_xs().text_color(p.text).child(hint.clone()),
                                        )
                                },
                            ))
                            .when(!self.category_hints.is_empty(), |el| {
                                el.child(h_flex().gap_1().children(
                                    self.category_hints.iter().enumerate().map(|(ix, hint)| {
                                        let name = hint.clone();
                                        div()
                                            .id(format!("fin-cat-hint-{ix}"))
                                            .px_2()
                                            .py_1()
                                            .rounded_md()
                                            .cursor_pointer()
                                            .bg(p.selection)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.selected_category = Some(name.clone());
                                                cx.notify();
                                            }))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(p.text)
                                                    .child(format!("Use {hint}")),
                                            )
                                    }),
                                ))
                            })
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        div()
                                            .w(px(90.))
                                            .text_sm()
                                            .text_color(p.text_secondary)
                                            .child("Amount:"),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .child(self.compact_amount_input(p, cx)),
                                    )
                                    .child(
                                        div().w(px(80.)).child(
                                            Select::new(&self.currency_select)
                                                .bg(crate::field_chrome::field_fill(cx)),
                                        ),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        div()
                                            .w(px(90.))
                                            .text_sm()
                                            .text_color(p.text_secondary)
                                            .child("Date:"),
                                    )
                                    .child(div().flex_1().min_w_0().child(self.date_field(
                                        "fin-date",
                                        DateTarget::Entry,
                                        &self.date_input,
                                        window,
                                        p,
                                        cx,
                                    ))),
                            )
                            .child(Self::labeled(
                                "Tags:",
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(div().flex_1().min_w_0().child(
                                        crate::field_chrome::wrap_tip(
                                            &self.tag_input,
                                            window,
                                            cx,
                                            Input::new(&self.tag_input).w_full(),
                                            Some("Choose tags"),
                                            "Clear",
                                        ),
                                    ))
                                    .child(
                                        Button::new("fin-choose-tags")
                                            .icon(LucideIcon::Tags)
                                            .label("Choose")
                                            .tooltip("Choose tags")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.open_tag_picker(window, cx);
                                            })),
                                    ),
                                p,
                            ))
                            .child(
                                Button::new("fin-add")
                                    .primary()
                                    .icon(LucideIcon::Plus)
                                    .label("Add transaction")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.add_transaction(cx);
                                    })),
                            ),
                    ))
                    .child(
                        Button::new("fin-ai")
                            .label("Add with AI")
                            .icon(LucideIcon::Sparkles)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.add_with_ai(cx);
                            })),
                    )
                    .child(
                        div()
                            .w_full()
                            .min_h(px(72.))
                            .rounded_md()
                            .border_1()
                            .border_color(p.border)
                            .bg(p.tile_bg)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(p.text_secondary)
                                    .id("fin-receipt")
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| this.paste_receipt(cx)))
                                    .child("Attach receipt · Ctrl+V"),
                            ),
                    )
                    .child(
                        v_flex()
                            .w_full()
                            .gap(px(8.))
                            .child(Self::summary_card("Today", &today_text, true, p))
                            .child(Self::summary_card("Yesterday", &yesterday_text, false, p)),
                    ),
            )
            .child(crate::splitter::handle(
                "fin-tx-h0",
                accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        0,
                        0,
                        this.tx_form_w,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(
                v_flex()
                    .w(px(cat_w))
                    .flex_shrink_0()
                    .h_full()
                    .gap_2()
                    .child(
                        div()
                            .id("fin-categories-header")
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_secondary)
                            .tooltip(crate::tooltip::hover(
                                "Select the category for the new transaction",
                            ))
                            .child("Transaction category"),
                    )
                    .child(self.render_category_list(p, cx)),
            )
            .child(crate::splitter::handle(
                "fin-tx-h1",
                accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        0,
                        1,
                        this.tx_cat_w,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap_2()
                    .child(self.render_tx_filter(window, p, cx))
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .child(self.render_tx_table(window, p, cx)),
                    ),
            )
    }

    fn labeled(label: &'static str, field: impl IntoElement, p: &Palette) -> impl IntoElement {
        h_flex()
            .gap_2()
            .items_center()
            .child(
                div()
                    .w(px(90.))
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child(label),
            )
            .child(div().flex_1().child(field))
    }

    fn render_tx_filter(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap_2()
            .child(
                h_flex()
                    .w_full()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .id("fin-search")
                            .flex_1()
                            .child(crate::field_chrome::wrap_fill_tip(
                                &self.search_input,
                                window,
                                cx,
                                Input::new(&self.search_input)
                                    .prefix(crate::field_chrome::search_prefix(cx)),
                                Some("Filters the Description column only"),
                                "Clear filter",
                            )),
                    )
                    .child(
                        Button::new("fin-filter")
                            .icon(LucideIcon::ListFilter)
                            .label(if self.filter_open {
                                "Filter ▴"
                            } else {
                                "Filter"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.filter_open = !this.filter_open;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("fin-clear-filter")
                            .icon(LucideIcon::Eraser)
                            .tooltip("Clear filter")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.search_input
                                    .update(cx, |state, cx| state.set_value("", window, cx));
                                this.use_date_filter = false;
                                this.reload_transactions(cx);
                            })),
                    ),
            )
            .when(self.filter_open, |el| {
                el.child(
                    h_flex()
                        .w_full()
                        .gap_2()
                        .flex_wrap()
                        .child(
                            div()
                                .id("fin-filter-type")
                                .w(px(140.))
                                .tooltip(crate::tooltip::hover("Type"))
                                .child(
                                    Select::new(&self.filter_type)
                                        .bg(crate::field_chrome::field_fill(cx)),
                                ),
                        )
                        .child(
                            div()
                                .id("fin-filter-category")
                                .w(px(180.))
                                .tooltip(crate::tooltip::hover("Category"))
                                .child(
                                    Select::new(&self.filter_category)
                                        .bg(crate::field_chrome::field_fill(cx)),
                                ),
                        )
                        .child(
                            div()
                                .id("fin-filter-currency")
                                .w(px(150.))
                                .tooltip(crate::tooltip::hover("Currency"))
                                .child(
                                    Select::new(&self.filter_currency)
                                        .bg(crate::field_chrome::field_fill(cx)),
                                ),
                        )
                        .child(
                            Checkbox::new("fin-use-date")
                                .label("Use date")
                                .tooltip("Filter by date range")
                                .checked(self.use_date_filter)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.use_date_filter = !this.use_date_filter;
                                    this.reload_transactions(cx);
                                })),
                        )
                        .child(
                            div()
                                .id("fin-filter-from-tip")
                                .w(px(148.))
                                .tooltip(crate::tooltip::hover("From date"))
                                .child(self.date_field(
                                    "fin-filter-from",
                                    DateTarget::FilterFrom,
                                    &self.filter_from,
                                    window,
                                    p,
                                    cx,
                                )),
                        )
                        .child(div().text_sm().text_color(p.text_secondary).child("to"))
                        .child(
                            div()
                                .id("fin-filter-to-tip")
                                .w(px(148.))
                                .tooltip(crate::tooltip::hover("To date"))
                                .child(self.date_field(
                                    "fin-filter-to",
                                    DateTarget::FilterTo,
                                    &self.filter_to,
                                    window,
                                    p,
                                    cx,
                                )),
                        ),
                )
            })
    }

    fn render_tx_table(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.request_tx_autoload(window, cx);
        let entity = cx.entity().downgrade();
        let palette = *p;
        let body = list(self.tx_list.clone(), move |ix, _, cx| {
            entity
                .update(cx, |this, cx| this.render_tx_item(ix, &palette, cx))
                .unwrap_or_else(|_| div().into_any_element())
        })
        .size_full();
        v_flex()
            .size_full()
            .child(self.tx_table_header(p))
            .child(crate::table_list::frame(
                "fin-tx-table",
                &self.tx_list,
                body,
            ))
    }

    fn render_tx_item(&self, ix: usize, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        match self.tx_items.get(ix) {
            Some(TxItem::Month {
                key,
                current,
                income,
                expense,
            }) => self
                .month_row(key, *current, *income, *expense, p)
                .into_any_element(),
            Some(TxItem::Day {
                day,
                count,
                income,
                expense,
            }) => self
                .day_row(day, *count, *income, *expense, p)
                .into_any_element(),
            Some(TxItem::Row(index)) => self
                .transactions
                .get(*index)
                .map(|row| self.tx_row(row, p, cx).into_any_element())
                .unwrap_or_else(|| div().into_any_element()),
            None => div().into_any_element(),
        }
    }

    /// Columns of the flat report that are on screen.
    fn report_columns(&self, window: &Window) -> Range<usize> {
        crate::scroll_pane::visible_range(
            -f32::from(self.report_scroll.offset().x),
            f32::from(window.viewport_size().width),
            REPORT_COL_STEP,
            self.report_headers.len(),
            1,
        )
    }

    /// Fixed-width line of a report: a spacer replaces the columns left of the screen.
    fn report_line(first_column: usize) -> crate::identity_menu::IdentityDiv {
        h_flex()
            .h(px(REPORT_ROW_H))
            .flex_shrink_0()
            .px_2()
            .gap_2()
            .when(first_column > 0, |el| {
                el.child(
                    div()
                        .w(px(first_column as f32 * REPORT_COL_STEP - REPORT_GAP))
                        .flex_shrink_0(),
                )
            })
    }

    fn report_cell(text: String) -> crate::identity_menu::IdentityDiv {
        div()
            .w(px(REPORT_COL_STEP - REPORT_GAP))
            .flex_shrink_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .child(text)
    }

    fn report_table_header(&self, columns: Range<usize>, p: &Palette) -> impl IntoElement {
        Self::report_line(columns.start)
            .border_b_1()
            .border_color(p.border)
            .children(self.report_headers[columns].iter().map(|label| {
                Self::report_cell(label.clone())
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_secondary)
            }))
    }

    fn table_header(&self, labels: &[&str], p: &Palette) -> impl IntoElement {
        h_flex()
            .w_full()
            .px_2()
            .py_1()
            .gap_2()
            .border_b_1()
            .border_color(p.border)
            .children(labels.iter().map(|label| {
                div()
                    .flex_1()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_secondary)
                    .child((*label).to_string())
            }))
    }

    fn month_row(
        &self,
        month: &str,
        current: bool,
        income: f64,
        expense: f64,
        p: &Palette,
    ) -> impl IntoElement {
        h_flex()
            .w_full()
            .px_2()
            .py_1()
            .bg(p.selection)
            .justify_between()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(month_banner(month, if current { month } else { "" })),
            )
            .child(
                h_flex()
                    .gap_3()
                    .child(
                        div()
                            .text_xs()
                            .text_color(p.success)
                            .when(income > 0.0, |el| {
                                el.child(format!(
                                    "Income: +{}",
                                    format_amount_with_currency(income, &self.default_symbol)
                                ))
                            }),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(p.danger)
                            .when(expense > 0.0, |el| {
                                el.child(format!(
                                    "Expenses: -{}",
                                    format_amount_with_currency(expense, &self.default_symbol)
                                ))
                            }),
                    ),
            )
    }

    fn day_row(
        &self,
        day: &str,
        _count: usize,
        income: f64,
        expense: f64,
        p: &Palette,
    ) -> impl IntoElement {
        let total_label = if income > 0.0 { "Expenses" } else { "Total" };
        h_flex()
            .w_full()
            .px_2()
            .py_1()
            .bg(p.hover)
            .justify_between()
            .child(
                div()
                    .text_sm()
                    .text_color(p.text)
                    .whitespace_nowrap()
                    .child(day.to_string()),
            )
            .child(
                h_flex()
                    .gap_3()
                    .when(income > 0.0, |el| {
                        el.child(div().text_xs().text_color(p.success).child(format!(
                            "Income: +{}",
                            format_amount_with_currency(income, &self.default_symbol)
                        )))
                    })
                    .child(div().text_xs().text_color(p.text).child(format!(
                        "{total_label}: {}",
                        format_amount_with_currency(-expense, &self.default_symbol)
                    ))),
            )
    }

    fn tx_row(
        &self,
        row: &TransactionRow,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.selected_tx == Some(row.id);
        let id = row.id;
        let amount = format!(
            "{}{}",
            if row.is_income() { "+" } else { "-" },
            format_amount(row.amount_major(), true, 2)
        );
        let icon_name = resolve_category_lucide(&row.category_icon, &row.icon_lucide);
        let icon = lucide_icon(icon_name);
        let icon_color = hexa(category_color(icon_name), 1.0);
        let category = category_display(&row.category_name, row.category_type, &row.category_local);
        let view = cx.entity();
        h_flex()
            .id(format!("fin-tx-{id}"))
            .w_full()
            .px_2()
            .py_1()
            .gap_2()
            .cursor_pointer()
            .when(selected, |el| {
                el.bg(p.selection).border_1().border_color(p.accent)
            })
            .when(!selected, |el| el.hover(|s| s.bg(p.hover)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.selected_tx = Some(id);
                cx.notify();
            }))
            .context_menu({
                let category_name = row.category_name.clone();
                let date = row.date.clone();
                let description = row.description.clone();
                let tag = row.tag.clone();
                move |menu, _, cx| {
                    crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                    let filter_name = category_name.clone();
                    let form_date = date.clone();
                    let item_name = description.clone();
                    menu.item(
                        PopupMenuItem::new("Edit in form")
                            .icon(crate::app_menu::menu_icon(LucideIcon::Pencil))
                            .on_click({
                                let view = view.clone();
                                move |_, window, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.load_tx_into_form(id, window, cx);
                                    });
                                }
                            }),
                    )
                    .item(
                        PopupMenuItem::new("Copy")
                            .icon(crate::app_menu::menu_icon(LucideIcon::ClipboardCopy))
                            .on_click({
                                let view = view.clone();
                                move |_, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.selected_tx = Some(id);
                                        this.copy_selected_tx(cx);
                                    });
                                }
                            }),
                    )
                    .item(
                        PopupMenuItem::new("Set date")
                            .icon(crate::app_menu::menu_icon(LucideIcon::Calendar))
                            .on_click({
                                let view = view.clone();
                                let form_date = form_date.clone();
                                move |_, window, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.set_form_date(&form_date, 0, window, cx);
                                    });
                                }
                            }),
                    )
                    .item(
                        PopupMenuItem::new("Set date − 1 day")
                            .icon(crate::app_menu::menu_icon(LucideIcon::Calendar))
                            .on_click({
                                let view = view.clone();
                                let form_date = form_date.clone();
                                move |_, window, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.set_form_date(&form_date, -1, window, cx);
                                    });
                                }
                            }),
                    )
                    .item(
                        PopupMenuItem::new("Set date + 1 day")
                            .icon(crate::app_menu::menu_icon(LucideIcon::Calendar))
                            .on_click({
                                let view = view.clone();
                                let form_date = form_date.clone();
                                move |_, window, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.set_form_date(&form_date, 1, window, cx);
                                    });
                                }
                            }),
                    )
                    .item(
                        PopupMenuItem::new("Change transaction date…")
                            .icon(crate::app_menu::menu_icon(LucideIcon::CalendarDays))
                            .on_click({
                                let view = view.clone();
                                move |_, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.selected_tx = Some(id);
                                        this.change_selected_tx_date(cx);
                                    });
                                }
                            }),
                    )
                    .item(
                        PopupMenuItem::new("Add to Standard Items")
                            .icon(crate::app_menu::menu_icon(LucideIcon::ListPlus))
                            .on_click({
                                let view = view.clone();
                                let item_name = item_name.clone();
                                let filter_name = filter_name.clone();
                                move |_, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.add_standard_from_tx(&item_name, &filter_name, cx);
                                    });
                                }
                            }),
                    )
                    .item(
                        PopupMenuItem::new("Transactions by tag")
                            .icon(crate::app_menu::menu_icon(LucideIcon::Tags))
                            .on_click({
                                let view = view.clone();
                                let tag = tag.clone();
                                move |_, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.open_transactions_by_tag(
                                            tag.split(',')
                                                .map(str::trim)
                                                .find(|item| !item.is_empty())
                                                .map(ToOwned::to_owned),
                                            cx,
                                        );
                                    });
                                }
                            }),
                    )
                    .when(!tag.trim().is_empty(), |menu| {
                        let view = view.clone();
                        let tag = tag.clone();
                        menu.item(
                            PopupMenuItem::new("Remove this tag")
                                .icon(crate::app_menu::menu_icon(LucideIcon::Tag))
                                .on_click(move |_, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.remove_selected_tx_tag(id, &tag, cx);
                                    });
                                }),
                        )
                    })
                    .item(
                        PopupMenuItem::new("Filter by category")
                            .icon(crate::app_menu::menu_icon(LucideIcon::ListFilter))
                            .on_click({
                                let view = view.clone();
                                let filter_name = category_name.clone();
                                move |_, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.category_filter_override = Some(filter_name.clone());
                                        this.filter_open = true;
                                        this.reload_transactions(cx);
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .item(
                        PopupMenuItem::new("Clear filters")
                            .icon(crate::app_menu::menu_icon(LucideIcon::ListX))
                            .on_click({
                                let view = view.clone();
                                move |_, window, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.clear_tx_filters(window, cx);
                                    });
                                }
                            }),
                    )
                    .separator()
                    .item(
                        PopupMenuItem::new("Save")
                            .icon(crate::app_menu::menu_icon(LucideIcon::Save))
                            .on_click({
                                let view = view.clone();
                                move |_, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.selected_tx = Some(id);
                                        this.save_selected_tx(cx);
                                    });
                                }
                            }),
                    )
                    .item(
                        PopupMenuItem::new("Delete")
                            .icon(crate::app_menu::menu_icon(LucideIcon::Trash))
                            .on_click({
                                let view = view.clone();
                                move |_, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.selected_tx = Some(id);
                                        this.delete_selected_tx(cx);
                                    });
                                }
                            }),
                    )
                    .item(
                        PopupMenuItem::new("Refresh")
                            .icon(crate::app_menu::menu_icon(LucideIcon::RefreshCw))
                            .on_click({
                                let view = view.clone();
                                move |_, window, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.reload_all(window, cx);
                                    });
                                }
                            }),
                    )
                    .separator()
                    .item(
                        PopupMenuItem::new("Export to CSV…")
                            .icon(crate::app_menu::menu_icon(LucideIcon::Download))
                            .on_click({
                                let view = view.clone();
                                move |_, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.export_transactions(false, cx);
                                    });
                                }
                            }),
                    )
                    .item(
                        PopupMenuItem::new("Export to Excel…")
                            .icon(crate::app_menu::menu_icon(LucideIcon::FileSpreadsheet))
                            .on_click({
                                let view = view.clone();
                                move |_, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.export_transactions(true, cx);
                                    });
                                }
                            }),
                    )
                }
            })
            .child(
                div()
                    .w(px(56.))
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child(id.to_string()),
            )
            .child(self.tx_edit_cell(id, 0, row.description.clone(), true, p, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child(row.description_en.clone()),
            )
            .child(self.tx_edit_cell(id, 1, amount, false, p, cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .items_center()
                    .overflow_hidden()
                    .when_some(icon, |el, icon| {
                        el.child(Icon::new(icon).with_size(px(14.)).text_color(icon_color))
                    })
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_sm()
                            .text_color(p.text)
                            .child(category),
                    ),
            )
            .child(
                div()
                    .w(px(56.))
                    .text_sm()
                    .text_color(p.text)
                    .child(row.currency_code.clone()),
            )
            .child(self.tx_edit_cell(id, 2, row.tag.clone(), false, p, cx))
    }

    fn tx_table_header(&self, p: &Palette) -> impl IntoElement {
        h_flex()
            .w_full()
            .px_2()
            .py_1()
            .gap_2()
            .border_b_1()
            .border_color(p.border)
            .child(Self::tx_header_cell("ID", px(56.), false, p))
            .child(Self::tx_header_cell("Description", px(0.), true, p))
            .child(Self::tx_header_cell("English", px(0.), true, p))
            .child(Self::tx_header_cell("Amount", px(110.), false, p))
            .child(Self::tx_header_cell("Category", px(0.), true, p))
            .child(Self::tx_header_cell("Currency", px(56.), false, p))
            .child(Self::tx_header_cell("Tag", px(90.), false, p))
    }

    fn tx_header_cell(
        label: &'static str,
        width: Pixels,
        flex: bool,
        p: &Palette,
    ) -> impl IntoElement {
        div()
            .when(flex, |el| el.flex_1().min_w_0())
            .when(!flex, |el| el.w(width))
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.text_secondary)
            .child(label)
    }

    fn render_accounts(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let left = self.accounts_w;
        let accent = p.accent;
        h_flex()
            .id("fin-acc-panes")
            .size_full()
            .p_2()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.end_split(window, cx);
                }),
            )
            .child(
                v_flex()
                    .w(px(left))
                    .flex_shrink_0()
                    .h_full()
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
                                    .flex()
                                    .justify_center()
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
                            .label("Balance Check")
                            .on_click(cx.listener(|this, _, _, cx| this.balance_check(cx))),
                    )
                    .child(
                        Button::new("fin-add-account")
                            .icon(LucideIcon::Plus)
                            .label("Add Account")
                            .on_click(cx.listener(|this, _, _, cx| this.add_account_now(cx))),
                    )
                    .child(
                        Button::new("fin-del-account")
                            .icon(LucideIcon::Trash)
                            .label("Delete Account")
                            .on_click(
                                cx.listener(|this, _, _, cx| this.delete_selected_account(cx)),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(
                        self.table_header(
                            &["ID", "Name", "Balance", "Currency", "Liquid", "Cash"],
                            p,
                        ),
                    )
                    .child(crate::scroll_pane::vertical(
                        "fin-accounts",
                        &self.accounts_scroll,
                        v_flex()
                            .w_full()
                            .children(self.accounts.iter().map(|account| {
                                let selected = self.selected_account == Some(account.id);
                                let band = if account.is_cash {
                                    p.hover
                                } else if account.is_liquid {
                                    p.selection
                                } else {
                                    p.tile_bg
                                };
                                let account_id = account.id;
                                h_flex()
                                    .id(format!("fin-acc-{}", account.id))
                                    .w_full()
                                    .px_2()
                                    .py_1()
                                    .gap_2()
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.selected_account = Some(account_id);
                                        cx.notify();
                                    }))
                                    .on_mouse_down(MouseButton::Left, {
                                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                            if event.click_count >= 2 {
                                                this.selected_account = Some(account_id);
                                                this.edit_selected_account(cx);
                                            }
                                        })
                                    })
                                    .context_menu({
                                        let view = cx.entity();
                                        move |menu, _, cx| {
                                            crate::app_menu::set_menu_dark(
                                                Theme::global(cx).is_dark(),
                                            );
                                            menu.item(
                                                PopupMenuItem::new("Edit")
                                                    .icon(crate::app_menu::menu_icon(
                                                        LucideIcon::Pencil,
                                                    ))
                                                    .on_click({
                                                        let view = view.clone();
                                                        move |_, _, cx| {
                                                            let _ = view.update(cx, |this, cx| {
                                                                this.selected_account =
                                                                    Some(account_id);
                                                                this.edit_selected_account(cx);
                                                            });
                                                        }
                                                    }),
                                            )
                                            .item(
                                                PopupMenuItem::new("Add Account")
                                                    .icon(crate::app_menu::menu_icon(
                                                        LucideIcon::Plus,
                                                    ))
                                                    .on_click({
                                                        let view = view.clone();
                                                        move |_, _, cx| {
                                                            let _ = view.update(cx, |this, cx| {
                                                                this.add_account_now(cx);
                                                            });
                                                        }
                                                    }),
                                            )
                                            .separator()
                                            .item(
                                                PopupMenuItem::new("Delete")
                                                    .icon(crate::app_menu::menu_icon(
                                                        LucideIcon::Trash,
                                                    ))
                                                    .on_click({
                                                        let view = view.clone();
                                                        move |_, _, cx| {
                                                            let _ = view.update(cx, |this, cx| {
                                                                this.selected_account =
                                                                    Some(account_id);
                                                                this.delete_selected_account(cx);
                                                            });
                                                        }
                                                    }),
                                            )
                                        }
                                    })
                                    .bg(band)
                                    .when(selected, |el| {
                                        el.bg(p.selection).border_1().border_color(p.accent)
                                    })
                                    .child(
                                        div()
                                            .w(px(48.))
                                            .text_xs()
                                            .text_color(p.text_secondary)
                                            .child(account.id.to_string()),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_sm()
                                            .text_color(p.text)
                                            .child(account.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_sm()
                                            .text_color(p.text)
                                            .child(format_comma_amount(account.balance_major())),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_sm()
                                            .text_color(p.text)
                                            .child(account.currency_code.clone()),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_sm()
                                            .text_color(p.text)
                                            .child(if account.is_liquid { "👍" } else { "⛔" }),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_sm()
                                            .text_color(p.text)
                                            .child(if account.is_cash { "💵" } else { "💳" }),
                                    )
                            })),
                    )),
            )
            .child(crate::splitter::handle(
                "fin-acc-h0",
                accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        1,
                        0,
                        this.accounts_w,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
    }

    fn render_exchange(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let left = self.exchange_w;
        let accent = p.accent;
        h_flex()
            .id("fin-ex-panes")
            .size_full()
            .p_2()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.end_split(window, cx);
                }),
            )
            .child(
                v_flex()
                    .w(px(left))
                    .flex_shrink_0()
                    .h_full()
                    .child(Self::group(
                        "Currency Exchange",
                        p,
                        v_flex()
                            .gap_2()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(div().w(px(90.)).text_sm().child("From:"))
                                    .child(
                                        div().flex_1().child(
                                            Select::new(&self.exchange_from)
                                                .bg(crate::field_chrome::field_fill(cx)),
                                        ),
                                    )
                                    .child(
                                        div().w(px(120.)).child(
                                            NumberInput::new(&self.exchange_from_amount)
                                                .bg(crate::field_chrome::field_fill(cx)),
                                        ),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(div().w(px(90.)).text_sm().child("To:"))
                                    .child(
                                        div().flex_1().child(
                                            Select::new(&self.exchange_to)
                                                .bg(crate::field_chrome::field_fill(cx)),
                                        ),
                                    )
                                    .child(
                                        div().w(px(120.)).child(
                                            NumberInput::new(&self.exchange_to_amount)
                                                .bg(crate::field_chrome::field_fill(cx)),
                                        ),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(div().w(px(90.)).text_sm().child("Rate:"))
                                    .child(
                                        div().flex_1().child(
                                            NumberInput::new(&self.exchange_rate)
                                                .bg(crate::field_chrome::field_fill(cx)),
                                        ),
                                    )
                                    .child(
                                        Button::new("fin-calc-to")
                                            .icon(LucideIcon::Calculator)
                                            .label("Calculate to")
                                            .tooltip("Set To = From * Rate")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.calculate_exchange_to(window, cx);
                                            })),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(div().w(px(90.)).text_sm().child("Fee:"))
                                    .child(
                                        div().flex_1().child(
                                            NumberInput::new(&self.exchange_fee)
                                                .bg(crate::field_chrome::field_fill(cx)),
                                        ),
                                    )
                                    .child(
                                        Button::new("fin-calc-fee")
                                            .icon(LucideIcon::Percent)
                                            .label("Calculate Fee")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.calculate_fee(window, cx);
                                            })),
                                    ),
                            )
                            .child(Self::labeled(
                                "Description:",
                                crate::field_chrome::wrap(
                                    &self.exchange_desc,
                                    window,
                                    cx,
                                    Input::new(&self.exchange_desc),
                                ),
                                p,
                            ))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(div().w(px(90.)).text_sm().child("Date:"))
                                    .child(self.date_field(
                                        "fin-ex-date",
                                        DateTarget::Exchange,
                                        &self.exchange_date,
                                        window,
                                        p,
                                        cx,
                                    )),
                            )
                            .child(
                                Button::new("fin-add-ex")
                                    .primary()
                                    .icon(LucideIcon::Plus)
                                    .label("Add Exchange")
                                    .on_click(cx.listener(|this, _, _, cx| this.add_exchange(cx))),
                            )
                            .child(
                                Button::new("fin-del-ex")
                                    .icon(LucideIcon::Trash)
                                    .label("Delete Exchange")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.delete_selected_exchange(cx);
                                    })),
                            ),
                    )),
            )
            .child(crate::splitter::handle(
                "fin-ex-h0",
                accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        2,
                        0,
                        this.exchange_w,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(self.table_header(
                        &[
                            "ID",
                            "From",
                            "To",
                            "Amount From",
                            "Amount To",
                            "Rate",
                            "Fee",
                            "Date",
                            "Description",
                            "Loss",
                            "Today's Loss",
                        ],
                        p,
                    ))
                    .child(crate::scroll_pane::vertical(
                        "fin-exchanges",
                        &self.exchanges_scroll,
                        v_flex().w_full().children(self.exchanges.iter().map(|row| {
                            let loss = self.exchange_loss(row, Some(row.date.as_str()));
                            let today_loss = self.exchange_loss(row, None);
                            let exchange_id = row.id;
                            let selected = self.selected_exchange == Some(exchange_id);
                            h_flex()
                                .id(format!("fin-ex-{}", row.id))
                                .w_full()
                                .px_2()
                                .py_1()
                                .gap_2()
                                .cursor_pointer()
                                .when(selected, |el| {
                                    el.bg(p.selection).border_1().border_color(p.accent)
                                })
                                .when(!selected, |el| el.hover(|s| s.bg(p.hover)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.selected_exchange = Some(exchange_id);
                                    cx.notify();
                                }))
                                .on_mouse_down(MouseButton::Left, {
                                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                        if event.click_count >= 2 {
                                            this.selected_exchange = Some(exchange_id);
                                            this.edit_selected_exchange(cx);
                                        }
                                    })
                                })
                                .context_menu({
                                    let view = cx.entity();
                                    move |menu, _, cx| {
                                        crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                                        menu.item(
                                            PopupMenuItem::new("Edit")
                                                .icon(crate::app_menu::menu_icon(
                                                    LucideIcon::Pencil,
                                                ))
                                                .on_click({
                                                    let view = view.clone();
                                                    move |_, _, cx| {
                                                        let _ = view.update(cx, |this, cx| {
                                                            this.selected_exchange =
                                                                Some(exchange_id);
                                                            this.edit_selected_exchange(cx);
                                                        });
                                                    }
                                                }),
                                        )
                                        .separator()
                                        .item(
                                            PopupMenuItem::new("Delete")
                                                .icon(crate::app_menu::menu_icon(LucideIcon::Trash))
                                                .on_click({
                                                    let view = view.clone();
                                                    move |_, _, cx| {
                                                        let _ = view.update(cx, |this, cx| {
                                                            this.selected_exchange =
                                                                Some(exchange_id);
                                                            this.delete_selected_exchange(cx);
                                                        });
                                                    }
                                                }),
                                        )
                                    }
                                })
                                .child(
                                    div()
                                        .w(px(48.))
                                        .text_xs()
                                        .text_color(p.text_secondary)
                                        .child(row.id.to_string()),
                                )
                                .child(div().flex_1().text_sm().child(row.from_code.clone()))
                                .child(div().flex_1().text_sm().child(row.to_code.clone()))
                                .child(div().flex_1().text_sm().child(format_amount(
                                    minor_to_major(row.amount_from_minor, row.from_subdivision),
                                    true,
                                    2,
                                )))
                                .child(div().flex_1().text_sm().child(format_amount(
                                    minor_to_major(row.amount_to_minor, row.to_subdivision),
                                    true,
                                    2,
                                )))
                                .child(
                                    div()
                                        .flex_1()
                                        .text_sm()
                                        .child(format_amount(row.rate, true, 4)),
                                )
                                .child(div().flex_1().text_sm().child(format_amount(
                                    minor_to_major(row.fee_minor, row.from_subdivision),
                                    true,
                                    2,
                                )))
                                .child(div().flex_1().text_sm().child(row.date.clone()))
                                .child(div().flex_1().text_sm().child(row.description.clone()))
                                .child(div().flex_1().text_sm().child(format_amount(loss, true, 2)))
                                .child(
                                    div()
                                        .flex_1()
                                        .text_sm()
                                        .child(format_amount(today_loss, true, 2)),
                                )
                        })),
                    )),
            )
    }

    fn render_rates(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.request_rates_autoload(window, cx);
        let code = Self::selected_text(&self.rates_currency, cx);
        let series_code = if code.is_empty() || code.starts_with("All") {
            "RUB".to_string()
        } else {
            code
        };
        let from = self.rates_from.read(cx).value().to_string();
        let to = self.rates_to.read(cx).value().to_string();
        let series = self
            .db
            .as_ref()
            .and_then(|db| db.rate_series(&series_code, Some(&from), Some(&to)).ok())
            .unwrap_or_default()
            .into_iter()
            .map(|(date, rate)| (date, display_rate(rate)))
            .collect::<Vec<_>>();
        let series_name = self
            .currencies
            .iter()
            .find(|currency| currency.code == series_code)
            .map(|currency| currency.name.clone())
            .unwrap_or_else(|| series_code.clone());
        let chart_title = format!("Exchange Rate: {series_code} to USD ({series_name})");
        let left = self.rates_w;
        let accent = p.accent;
        h_flex()
            .id("fin-rates-panes")
            .size_full()
            .p_2()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.end_split(window, cx);
                }),
            )
            .child(
                v_flex()
                    .w(px(left))
                    .flex_shrink_0()
                    .h_full()
                    .gap_2()
                    .child(Self::group(
                        "Commands",
                        p,
                        v_flex()
                            .gap_2()
                            .child(
                                Button::new("fin-rates-update")
                                    .primary()
                                    .icon(LucideIcon::RefreshCw)
                                    .label("Update")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.update_rates_now(cx);
                                    })),
                            )
                            .child(
                                Button::new("fin-rates-refresh")
                                    .icon(LucideIcon::Table)
                                    .label("Refresh Table")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.reload_rates(cx);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(div().text_sm().child("Delete the last"))
                                    .child(
                                        div().w(px(110.)).child(
                                            NumberInput::new(&self.rate_days)
                                                .bg(crate::field_chrome::field_fill(cx)),
                                        ),
                                    )
                                    .child(div().text_sm().child("days"))
                                    .child(
                                        Button::new("fin-rates-delete")
                                            .icon(LucideIcon::Trash)
                                            .label("Delete")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                let days = this
                                                    .rate_days
                                                    .read(cx)
                                                    .value()
                                                    .parse::<i64>()
                                                    .unwrap_or(0);
                                                if days <= 0 {
                                                    this.status =
                                                        "Number of days must be greater than 0"
                                                            .into();
                                                    cx.notify();
                                                    return;
                                                }
                                                this.confirm_delete_rates(days, cx);
                                            })),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(div().text_sm().child("For"))
                                    .child(div().w(px(148.)).child(self.date_field(
                                        "fin-rate-upd",
                                        DateTarget::RateUpdate,
                                        &self.rate_update_date,
                                        window,
                                        p,
                                        cx,
                                    )))
                                    .child(
                                        div().w(px(130.)).child(
                                            NumberInput::new(&self.rate_update_value)
                                                .bg(crate::field_chrome::field_fill(cx)),
                                        ),
                                    )
                                    .child(
                                        Button::new("fin-rate-save")
                                            .icon(LucideIcon::Pencil)
                                            .label("Update Rate")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                let code =
                                                    Self::selected_text(&this.rates_currency, cx);
                                                let date = this
                                                    .rate_update_date
                                                    .read(cx)
                                                    .value()
                                                    .to_string();
                                                let rate = parse_amount(
                                                    &this.rate_update_value.read(cx).value(),
                                                )
                                                .unwrap_or(0.0);
                                                if !code.starts_with("All") {
                                                    if let Some(db) = this.db.as_ref() {
                                                        let _ = db.update_rate(&code, &date, rate);
                                                    }
                                                }
                                                this.reload_rates(cx);
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    ))
                    .child(Self::group(
                        "Filter For Table",
                        p,
                        v_flex()
                            .gap_2()
                            .child(
                                Select::new(&self.rates_currency)
                                    .bg(crate::field_chrome::field_fill(cx)),
                            )
                            .child(self.date_field(
                                "fin-rates-from",
                                DateTarget::RatesFrom,
                                &self.rates_from,
                                window,
                                p,
                                cx,
                            ))
                            .child(self.date_field(
                                "fin-rates-to",
                                DateTarget::RatesTo,
                                &self.rates_to,
                                window,
                                p,
                                cx,
                            ))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(
                                        Button::new("fin-rates-clear")
                                            .icon(LucideIcon::X)
                                            .label("Clear Filter")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.rates_currency.update(cx, |state, cx| {
                                                    state.set_selected_index(
                                                        Some(IndexPath::new(0)),
                                                        window,
                                                        cx,
                                                    );
                                                });
                                                this.reload_rates(cx);
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Button::new("fin-rates-apply")
                                            .primary()
                                            .icon(LucideIcon::Check)
                                            .label("Apply Filter")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.reload_rates(cx);
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    )),
            )
            .child(crate::splitter::handle(
                "fin-rates-h0",
                accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        3,
                        0,
                        this.rates_w,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                Button::new("fin-rates-month")
                                    .icon(LucideIcon::Calendar)
                                    .label("Last Month")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let today = CivilDate::today();
                                        this.rates_from.update(cx, |s, cx| {
                                            s.set_value(today.add_months(-1).format(), window, cx)
                                        });
                                        this.rates_to.update(cx, |s, cx| {
                                            s.set_value(today.format(), window, cx)
                                        });
                                        this.reload_rates(cx);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("fin-rates-year")
                                    .icon(LucideIcon::CalendarRange)
                                    .label("Last Year")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let today = CivilDate::today();
                                        this.rates_from.update(cx, |s, cx| {
                                            s.set_value(today.add_months(-12).format(), window, cx)
                                        });
                                        this.rates_to.update(cx, |s, cx| {
                                            s.set_value(today.format(), window, cx)
                                        });
                                        this.reload_rates(cx);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("fin-rates-all")
                                    .icon(LucideIcon::Infinity)
                                    .label("All Time")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let today = CivilDate::today();
                                        let from = this
                                            .db
                                            .as_ref()
                                            .and_then(|db| db.earliest_rate_date().ok().flatten())
                                            .unwrap_or_else(|| today.format());
                                        this.rates_from
                                            .update(cx, |s, cx| s.set_value(from, window, cx));
                                        this.rates_to.update(cx, |s, cx| {
                                            s.set_value(today.format(), window, cx)
                                        });
                                        this.reload_rates(cx);
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(self.render_series_chart(
                        &chart_title,
                        &[("Rate".into(), series)],
                        false,
                        p,
                        cx,
                    ))
                    .child(self.table_header(&["From", "To", "Rate", "Date"], p))
                    .child(crate::scroll_pane::vertical(
                        "fin-rates-table",
                        &self.rates_scroll,
                        crate::scroll_pane::rows(
                            &self.rates_scroll,
                            window,
                            31.,
                            self.rates.len(),
                            |index| {
                                let row = &self.rates[index];
                                let id = row.id;
                                let selected = self.selected_rate == Some(id);
                                h_flex()
                                    .id(format!("fin-rate-{id}"))
                                    .w_full()
                                    .px_2()
                                    .h_full()
                                    .gap_2()
                                    .cursor_pointer()
                                    .when(selected, |el| {
                                        el.bg(p.selection).border_1().border_color(p.accent)
                                    })
                                    .when(!selected, |el| el.hover(|s| s.bg(p.hover)))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.select_rate_row(id, window, cx);
                                    }))
                                    .child(div().w(px(48.)).text_sm().child(row.to_code.clone()))
                                    .child(div().w(px(48.)).text_sm().child(row.from_code.clone()))
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_sm()
                                            .child(format!("{:.6}", display_rate(row.rate))),
                                    )
                                    .child(div().w(px(100.)).text_sm().child(row.date.clone()))
                            },
                        ),
                    )),
            )
    }

    fn render_charts(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let left = self.charts_w;
        let accent = p.accent;
        h_flex()
            .id("fin-charts-panes")
            .size_full()
            .p_2()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.end_split(window, cx);
                }),
            )
            .child(
                v_flex()
                    .w(px(left))
                    .flex_shrink_0()
                    .h_full()
                    .gap_2()
                    .child(Self::group(
                        "Type Of Chart",
                        p,
                        v_flex()
                            .gap_1()
                            .children(ChartKind::all().into_iter().map(|kind| {
                                Radio::new(format!("fin-chart-{}", kind.label()))
                                    .label(kind.label())
                                    .checked(self.chart_kind == kind)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.chart_kind = kind;
                                        this.reload_chart(cx);
                                        cx.notify();
                                    }))
                            })),
                    ))
                    .child(div().text_sm().text_color(p.text).child("Categories:"))
                    .child(
                        h_flex()
                            .gap_1()
                            .flex_wrap()
                            .child(
                                Button::new("fin-cat-all")
                                    .icon(LucideIcon::SquareCheck)
                                    .label("Select All")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.chart_categories = this
                                            .categories
                                            .iter()
                                            .map(|c| c.name.clone())
                                            .collect();
                                        this.reload_chart(cx);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("fin-cat-none")
                                    .icon(LucideIcon::Square)
                                    .label("Deselect All")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.chart_categories.clear();
                                        this.reload_chart(cx);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("fin-cat-exp")
                                    .icon(LucideIcon::BanknoteArrowDown)
                                    .label("Select only Expense")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.chart_categories = this
                                            .expense_categories
                                            .iter()
                                            .map(|c| c.name.clone())
                                            .collect();
                                        this.reload_chart(cx);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("fin-cat-inc")
                                    .icon(LucideIcon::BanknoteArrowUp)
                                    .label("Select only Income")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.chart_categories = this
                                            .income_categories
                                            .iter()
                                            .map(|c| c.name.clone())
                                            .collect();
                                        this.reload_chart(cx);
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(crate::scroll_pane::vertical(
                        "fin-chart-cats",
                        &self.chart_categories_scroll,
                        v_flex()
                            .w_full()
                            .children(self.categories.iter().map(|category| {
                                let name = category.name.clone();
                                let checked = self.chart_categories.contains(&name);
                                Checkbox::new(format!("fin-chart-cat-{}", category.id))
                                    .label(category_label(category))
                                    .checked(checked)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if this.chart_categories.contains(&name) {
                                            this.chart_categories.remove(&name);
                                        } else {
                                            this.chart_categories.insert(name.clone());
                                        }
                                        this.reload_chart(cx);
                                        cx.notify();
                                    }))
                            })),
                    )),
            )
            .child(crate::splitter::handle(
                "fin-charts-h0",
                accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        4,
                        0,
                        this.charts_w,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap_2()
                    .child(self.render_chart_toolbar(window, p, cx))
                    .child(match self.chart_kind {
                        ChartKind::ExpenseShare => self.render_share_chart(p).into_any_element(),
                        ChartKind::Heatmap => self.render_heatmap(p).into_any_element(),
                        _ => self
                            .render_series_chart(
                                &self.chart_title,
                                &self.chart_series,
                                matches!(
                                    self.chart_kind,
                                    ChartKind::CompareLast | ChartKind::CompareSame
                                ),
                                p,
                                cx,
                            )
                            .into_any_element(),
                    }),
            )
    }

    fn render_chart_toolbar(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        if self.chart_kind.uses_compare_months() {
            h_flex()
                .gap_2()
                .items_center()
                .child(div().text_sm().child("Number of months:"))
                .child(div().w(px(80.)).child(
                    NumberInput::new(&self.compare_input).bg(crate::field_chrome::field_fill(cx)),
                ))
                .child(
                    Button::new("fin-chart-refresh")
                        .icon(LucideIcon::RefreshCw)
                        .label("Refresh")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.reload_chart(cx);
                            cx.notify();
                        })),
                )
        } else {
            h_flex()
                .gap_2()
                .items_center()
                .flex_wrap()
                .child(div().text_sm().child("Period:"))
                .child(div().w(px(120.)).child(
                    Select::new(&self.chart_period_select).bg(crate::field_chrome::field_fill(cx)),
                ))
                .child(div().text_sm().child("From:"))
                .child(div().w(px(148.)).child(self.date_field(
                    "fin-chart-from",
                    DateTarget::ChartFrom,
                    &self.chart_from,
                    window,
                    p,
                    cx,
                )))
                .child(div().text_sm().child("To:"))
                .child(div().w(px(148.)).child(self.date_field(
                    "fin-chart-to",
                    DateTarget::ChartTo,
                    &self.chart_to,
                    window,
                    p,
                    cx,
                )))
                .child(
                    Button::new("fin-chart-week")
                        .icon(LucideIcon::CalendarDays)
                        .label("Last week")
                        .on_click(cx.listener(|this, _, window, cx| {
                            let today = CivilDate::today();
                            this.chart_from.update(cx, |s, cx| {
                                s.set_value(today.add_days(-7).format(), window, cx)
                            });
                            this.chart_to
                                .update(cx, |s, cx| s.set_value(today.format(), window, cx));
                            this.reload_chart(cx);
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("fin-chart-month")
                        .icon(LucideIcon::Calendar)
                        .label("Last Month")
                        .on_click(cx.listener(|this, _, window, cx| {
                            let today = CivilDate::today();
                            this.chart_from.update(cx, |s, cx| {
                                s.set_value(today.add_months(-1).format(), window, cx)
                            });
                            this.chart_to
                                .update(cx, |s, cx| s.set_value(today.format(), window, cx));
                            this.reload_chart(cx);
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("fin-chart-year")
                        .icon(LucideIcon::CalendarRange)
                        .label("Last Year")
                        .on_click(cx.listener(|this, _, window, cx| {
                            let today = CivilDate::today();
                            this.chart_from.update(cx, |s, cx| {
                                s.set_value(today.add_months(-12).format(), window, cx)
                            });
                            this.chart_to
                                .update(cx, |s, cx| s.set_value(today.format(), window, cx));
                            this.reload_chart(cx);
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("fin-chart-all")
                        .icon(LucideIcon::Infinity)
                        .label("All Time")
                        .on_click(cx.listener(|this, _, window, cx| {
                            let today = CivilDate::today();
                            let from = this
                                .db
                                .as_ref()
                                .and_then(|db| db.earliest_transaction_date().ok().flatten())
                                .unwrap_or_else(|| today.format());
                            this.chart_from
                                .update(cx, |s, cx| s.set_value(from, window, cx));
                            this.chart_to
                                .update(cx, |s, cx| s.set_value(today.format(), window, cx));
                            this.reload_chart(cx);
                            cx.notify();
                        })),
                )
        }
    }

    fn render_reports(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let left = self.reports_w;
        let accent = p.accent;
        h_flex()
            .id("fin-reports-panes")
            .size_full()
            .p_2()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.end_split(window, cx);
                }),
            )
            .child(
                v_flex()
                    .w(px(left))
                    .flex_shrink_0()
                    .h_full()
                    .gap_2()
                    .child(Self::group(
                        "Generate Report",
                        p,
                        v_flex()
                            .gap_1()
                            .children(REPORT_TYPES.iter().enumerate().map(|(index, label)| {
                                let selected = self.selected_report == index;
                                div()
                                    .id(format!("fin-report-{index}"))
                                    .w_full()
                                    .px_2()
                                    .py_1()
                                    .rounded_md()
                                    .cursor_pointer()
                                    .when(selected, |el| {
                                        el.bg(p.selection).border_1().border_color(p.accent)
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.selected_report = index;
                                        this.reload_report();
                                        cx.notify();
                                    }))
                                    .child(div().text_sm().text_color(p.text).child(*label))
                            })),
                    ))
                    .when(
                        matches!(
                            REPORT_TYPES.get(self.selected_report),
                            Some(&"Month Summary" | &"Year Summary")
                        ),
                        |el| {
                            let monthly =
                                REPORT_TYPES.get(self.selected_report) == Some(&"Month Summary");
                            let label = if monthly {
                                format!(
                                    "{} {}",
                                    MONTHS_FULL[(self.report_month.clamp(1, 12) - 1) as usize],
                                    self.report_year
                                )
                            } else {
                                self.report_year.to_string()
                            };
                            el.child(Self::group(
                                "Period",
                                p,
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        Button::new("fin-report-prev")
                                            .ghost()
                                            .icon(LucideIcon::ChevronLeft)
                                            .tooltip("Previous period")
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.shift_report_period(monthly, -1);
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_sm()
                                            .text_color(p.text)
                                            .flex()
                                            .justify_center()
                                            .child(label),
                                    )
                                    .child(
                                        Button::new("fin-report-next")
                                            .ghost()
                                            .icon(LucideIcon::ChevronRight)
                                            .tooltip("Next period")
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.shift_report_period(monthly, 1);
                                                cx.notify();
                                            })),
                                    ),
                            ))
                        },
                    )
                    .child(Self::group(
                        "Quick Summary",
                        p,
                        v_flex()
                            .gap_2()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(p.success)
                                    .child(format!(
                                        "Total Income:\n{}",
                                        format_amount_with_currency(
                                            self.total_income,
                                            &self.default_symbol
                                        )
                                    )),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(p.danger)
                                    .child(format!(
                                        "Total Expenses:\n{}",
                                        format_amount_with_currency(
                                            self.total_expense,
                                            &self.default_symbol
                                        )
                                    )),
                            ),
                    )),
            )
            .child(crate::splitter::handle(
                "fin-reports-h0",
                accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        5,
                        0,
                        this.reports_w,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(crate::scroll_pane::both(
                        "fin-report-scroll",
                        &self.report_scroll,
                        self.render_report_table(window, p, cx),
                    )),
            )
    }

    fn render_series_chart(
        &self,
        title: &str,
        series: &[(String, Vec<(String, f64)>)],
        by_day: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut y_min = 0.0_f64;
        let mut y_max = 1.0_f64;
        for (_, points) in series {
            for (_, value) in points {
                y_max = y_max.max(*value);
                y_min = y_min.min(*value);
            }
        }
        if (y_max - y_min).abs() < 0.001 {
            y_max = y_min + 1.0;
        }
        let series = series.to_vec();
        let labels = series
            .first()
            .map(|(_, pts)| pts.clone())
            .unwrap_or_default();
        let paint = series.clone();
        let hover_series = series.to_vec();
        let hover = self.chart_hover.clone();
        let entity = cx.entity();
        v_flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .gap_2()
            .child(
                div()
                    .w_full()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .flex()
                    .justify_center()
                    .child(title.to_string()),
            )
            .when(!hover.is_empty(), |el| {
                el.child(
                    div()
                        .w_full()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .flex()
                        .justify_center()
                        .child(hover),
                )
            })
            .child(h_flex().gap_3().children(series.iter().enumerate().map(
                |(i, (name, points))| {
                    let tip = points
                        .get(crate::charts::nearest_index(1.0, points.len()).unwrap_or(0))
                        .map(|(x, y)| crate::charts::point_tip(x, &format!("{y:.2}")))
                        .unwrap_or_else(|| name.clone());
                    div()
                        .id(("fin-series-legend", i))
                        .text_xs()
                        .text_color(hexa(COMPARE_COLORS[i % COMPARE_COLORS.len()], 1.0))
                        .tooltip(crate::tooltip::hover(tip))
                        .child(name.clone())
                },
            )))
            .child(
                div()
                    .id("fin-series-plot")
                    .relative()
                    .flex_1()
                    .min_h(px(120.))
                    .w_full()
                    .on_prepaint(move |bounds, _, cx| {
                        entity.update(cx, |this, _| this.chart_plot.set(Some(bounds)));
                    })
                    .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
                        let Some(bounds) = this.chart_plot.get() else {
                            return;
                        };
                        let (left, _, right, _) = chart_plot_rect(bounds);
                        let width = (right - left).max(1.0);
                        let fraction = ((px_f32(event.position.x) - left) / width).clamp(0.0, 1.0);
                        let Some((_, points)) = hover_series.first() else {
                            return;
                        };
                        let Some(index) = crate::charts::nearest_index(fraction, points.len())
                        else {
                            return;
                        };
                        let mut parts = Vec::new();
                        for (name, rows) in &hover_series {
                            if let Some((label, value)) = rows.get(index) {
                                parts.push(format!(
                                    "{name}: {}",
                                    crate::charts::point_tip(label, &format!("{value:.2}"))
                                ));
                            }
                        }
                        let tip = parts.join(" · ");
                        if this.chart_hover != tip {
                            this.chart_hover = tip;
                            cx.notify();
                        }
                    }))
                    .child({
                        let grid = p.border;
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, window, cx| {
                                paint_axes(window, bounds, y_min, y_max, grid);
                                for (i, (_, points)) in paint.iter().enumerate() {
                                    paint_polyline(
                                        window,
                                        bounds,
                                        points,
                                        y_min,
                                        y_max,
                                        by_day,
                                        hexa(COMPARE_COLORS[i % COMPARE_COLORS.len()], 1.0),
                                    );
                                    let values: Vec<f64> =
                                        points.iter().map(|(_, value)| *value).collect();
                                    let (left, top, right, bottom) = chart_plot_rect(bounds);
                                    for index in crate::charts::labeled_indexes(&values) {
                                        let Some((label, value)) = points.get(index) else {
                                            continue;
                                        };
                                        let x = if points.len() <= 1 {
                                            (left + right) / 2.0
                                        } else {
                                            left + (right - left)
                                                * (index as f32 / (points.len() - 1) as f32)
                                        };
                                        let y = y_to_px(*value, y_min, y_max, top, bottom);
                                        paint_chart_text(
                                            window,
                                            cx,
                                            &format!("{value:.0}"),
                                            x - 18.0,
                                            y - 14.0,
                                            36.0,
                                            hexa(COMPARE_COLORS[i % COMPARE_COLORS.len()], 1.0),
                                        );
                                        let _ = label;
                                    }
                                }
                            },
                        )
                        .absolute()
                        .inset_0()
                    })
                    .child(chart_axis_labels(&labels, y_min, y_max, p.text_secondary)),
            )
            .into_any_element()
    }

    /// Stacked bars of expenses by period; each segment shows its share of the period.
    fn render_share_chart(&self, p: &Palette) -> AnyElement {
        let (labels, stacks) = self.chart_share.clone();
        let symbol = self.default_symbol.clone();
        let totals: Vec<f64> = (0..labels.len())
            .map(|i| stacks.iter().map(|(_, values)| values[i]).sum())
            .collect();
        let y_max = totals.iter().copied().fold(1.0_f64, f64::max);
        let slices: Vec<(String, f64)> = stacks
            .iter()
            .map(|(name, values)| (name.clone(), values.iter().sum()))
            .collect();
        let legend = stacks
            .iter()
            .enumerate()
            .map(|(i, (name, _))| {
                div()
                    .text_xs()
                    .text_color(hexa(SHARE_COLORS[i % SHARE_COLORS.len()], 1.0))
                    .child(name.clone())
            })
            .collect::<Vec<_>>();
        let axis = labels
            .iter()
            .map(|label| (label.clone(), 0.0))
            .collect::<Vec<_>>();
        let muted = p.text_secondary;
        let grid = p.border;
        let ink = p.text;
        v_flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .gap_2()
            .child(
                div()
                    .w_full()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .flex()
                    .justify_center()
                    .child("Expense share"),
            )
            .child(h_flex().gap_3().flex_wrap().children(legend))
            .when(labels.is_empty(), |el| {
                el.child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child("No expenses in this period."),
                )
            })
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h(px(280.))
                    .w_full()
                    .child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, window, cx| {
                                paint_axes(window, bounds, 0.0, y_max, grid);
                                let (left, top, right, bottom) = chart_plot_rect(bounds);
                                let n = labels.len().max(1) as f32;
                                let slot = (right - left) / n;
                                let width = (slot * 0.72).max(2.0);
                                for (i, total) in totals.iter().enumerate() {
                                    let x = left + slot * i as f32 + (slot - width) / 2.0;
                                    let mut base = 0.0_f64;
                                    for (c, (_, values)) in stacks.iter().enumerate() {
                                        let value = values[i];
                                        if value <= 0.0 {
                                            continue;
                                        }
                                        let y_top = y_to_px(base + value, 0.0, y_max, top, bottom);
                                        let y_bottom = y_to_px(base, 0.0, y_max, top, bottom);
                                        let color = hexa(SHARE_COLORS[c % SHARE_COLORS.len()], 1.0);
                                        window.paint_quad(fill(
                                            Bounds::from_corners(
                                                point(px(x), px(y_top)),
                                                point(px(x + width), px(y_bottom)),
                                            ),
                                            color,
                                        ));
                                        let percent = 100.0 * value / total;
                                        if percent >= SHARE_LABEL_MIN_PERCENT
                                            && y_bottom - y_top >= 12.0
                                        {
                                            paint_chart_text(
                                                window,
                                                cx,
                                                &format!("{percent:.1}%"),
                                                x,
                                                (y_top + y_bottom) / 2.0 - 7.0,
                                                width,
                                                ink,
                                            );
                                        }
                                        base += value;
                                    }
                                    if *total > 0.0 {
                                        let y_top = y_to_px(*total, 0.0, y_max, top, bottom);
                                        paint_chart_text(
                                            window,
                                            cx,
                                            &with_currency(&format!("{total:.0}"), &symbol),
                                            x - slot * 0.14,
                                            y_top - 15.0,
                                            slot,
                                            ink,
                                        );
                                    }
                                }
                            },
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .child(chart_axis_labels(&axis, 0.0, y_max, muted)),
            )
            .child(crate::charts::pie_chart(slices, p.text, muted))
            .into_any_element()
    }

    /// Calendar heatmap of daily expenses over the chart date range.
    fn render_heatmap(&self, p: &Palette) -> AnyElement {
        let (days, from, to) = self.chart_heat.clone();
        let symbol = self.default_symbol.clone();
        let total: f64 = days.values().sum();
        let active = days.len();
        let peak = days.values().copied().fold(0.0_f64, f64::max);
        let dark = p.window_bg.l < 0.5;
        let muted = p.text_secondary;
        let stats = format!(
            "Total {} · {} days with expenses · busiest day {}",
            with_currency(&format_amount(total, true, 2), &symbol),
            active,
            with_currency(&format_amount(peak, true, 2), &symbol),
        );
        v_flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .gap_2()
            .child(
                div()
                    .w_full()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .flex()
                    .justify_center()
                    .child("Heatmap"),
            )
            .child(div().text_xs().text_color(muted).child(stats))
            .child(
                div()
                    .id("fin-heatmap-scroll")
                    .flex_1()
                    .min_h(px(200.))
                    .w_full()
                    .overflow_x_scroll()
                    .child(crate::charts::calendar_heatmap(
                        days,
                        from,
                        to,
                        {
                            let symbol = symbol.clone();
                            move |amount| with_currency(&format_amount(amount, true, 2), &symbol)
                        },
                        dark,
                        muted,
                    )),
            )
            .into_any_element()
    }

    fn render_calendar(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let model = self.cal;
        let today = CivilDate::today();
        let weeks = model.weeks();
        let mut grid = v_flex().w(px(294.)).p_2().gap_1().child(
            h_flex()
                .w_full()
                .items_center()
                .child(
                    Button::new("fin-cal-prev")
                        .ghost()
                        .icon(LucideIcon::ChevronLeft)
                        .tooltip("Previous month")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.cal.shift_months(-1);
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .flex_1()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(format!("{} {}", model.title_month(), model.title_year())),
                )
                .child(
                    Button::new("fin-cal-next")
                        .ghost()
                        .icon(LucideIcon::ChevronRight)
                        .tooltip("Next month")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.cal.shift_months(1);
                            cx.notify();
                        })),
                ),
        );
        grid = grid.child(h_flex().w_full().children(WEEKDAYS.iter().map(|label| {
            div()
                .flex_1()
                .text_xs()
                .text_color(p.text_secondary)
                .flex()
                .justify_center()
                .child(*label)
        })));
        for (week_i, week) in weeks.iter().enumerate() {
            let mut row = h_flex().w_full().h(px(32.));
            for (day_i, date) in week.iter().copied().enumerate() {
                let selected = date == model.selected;
                let in_month = date.month == model.view_month;
                row = row.child(
                    div()
                        .id(("fin-cal", week_i * 7 + day_i))
                        .flex_1()
                        .h_full()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.apply_calendar_date(date, window, cx);
                        }))
                        .child(
                            div()
                                .size_full()
                                .rounded(px(4.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_sm()
                                .text_color(if in_month { p.text } else { p.text_secondary })
                                .when(selected, |el| {
                                    el.border_1().border_color(p.accent).bg(p.selection)
                                })
                                .when(!selected && date == today, |el| el.text_color(p.accent))
                                .child(date.day.to_string()),
                        ),
                );
            }
            grid = grid.child(row);
        }
        div()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .shadow_lg()
            .child(grid)
    }

    /// Ask before deleting recent exchange rates, as Python does.
    fn confirm_delete_rates(&mut self, days: i64, cx: &mut Context<Self>) {
        let view = cx.entity();
        crate::dev::dialogs::open_yes_no(
            cx,
            self.dark,
            "Confirm Deletion",
            &format!(
                "Are you sure you want to delete exchange rates for the last {days} days?\n\nThis action cannot be undone."
            ),
            move |cx, result| {
                if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                    return;
                }
                view.update(cx, |this, cx| {
                    let deleted = this
                        .db
                        .as_ref()
                        .and_then(|db| db.delete_rates_last_days(days).ok())
                        .unwrap_or(0);
                    this.status = format!("Deleted {deleted} exchange rates").into();
                    this.reload_rates(cx);
                    cx.notify();
                });
            },
        );
    }

    fn delete_selected_tx(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_tx else {
            self.status = "Select a transaction".into();
            cx.notify();
            return;
        };
        if let Some(db) = self.db.as_ref() {
            let _ = db.delete_transaction(id);
        }
        self.selected_tx = None;
        self.reload_transactions(cx);
        self.reload_summaries();
    }

    fn save_selected_tx(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_tx else {
            self.status = "Select a transaction".into();
            cx.notify();
            return;
        };
        let Some(row) = self.transactions.iter().find(|row| row.id == id).cloned() else {
            return;
        };
        let description = self.description_input.read(cx).value().to_string();
        let amount =
            parse_amount(&self.amount_input.read(cx).value()).unwrap_or(row.amount_major());
        let date = self.date_input.read(cx).value().to_string();
        let tag = self.tag_input.read(cx).value().to_string();
        let category_name = self
            .selected_category
            .clone()
            .unwrap_or(row.category_name.clone());
        let currency_code = Self::selected_text(&self.currency_select, cx);
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let category_id = db
            .category_id_by_name(&category_name)
            .ok()
            .flatten()
            .unwrap_or(0);
        let currency_id = db
            .currency_by_code(&currency_code)
            .ok()
            .flatten()
            .map(|c| c.id)
            .unwrap_or(row.currency_id);
        match db.update_transaction(
            id,
            amount,
            &description,
            category_id,
            currency_id,
            &date,
            &tag,
        ) {
            Ok(()) => self.status = "Transaction updated".into(),
            Err(err) => self.status = format!("Update failed: {err:#}"),
        }
        self.reload_transactions(cx);
        self.reload_summaries();
    }

    fn calculate_fee(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let amount_from = parse_amount(&self.exchange_from_amount.read(cx).value()).unwrap_or(0.0);
        let amount_to = parse_amount(&self.exchange_to_amount.read(cx).value()).unwrap_or(0.0);
        let rate = parse_amount(&self.exchange_rate.read(cx).value()).unwrap_or(0.0);
        let current = parse_amount(&self.exchange_fee.read(cx).value()).unwrap_or(0.0);
        if rate > 0.0 {
            let calculated = amount_from - amount_to / rate;
            let next = if current != 0.0 {
                current + calculated
            } else {
                calculated
            };
            self.exchange_fee.update(cx, |state, cx| {
                state.set_value(format!("{next:.2}"), window, cx);
            });
        }
        cx.notify();
    }

    fn toggle_show_all(&mut self, cx: &mut Context<Self>) {
        self.show_all = !self.show_all;
        self.reload_transactions(cx);
    }

    fn pin_category(&mut self, cx: &mut Context<Self>) {
        self.pinned_category = self.selected_category.clone();
        self.status = match &self.pinned_category {
            Some(name) => format!("Category: {name} · fixed"),
            None => "Category: not selected".into(),
        };
        cx.notify();
    }

    fn unpin_category(&mut self, cx: &mut Context<Self>) {
        self.pinned_category = None;
        self.status = match &self.selected_category {
            Some(name) => format!("Category: {name}"),
            None => "Category: not selected".into(),
        };
        cx.notify();
    }

    fn set_form_date(
        &mut self,
        day: &str,
        delta: i32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(date) =
            CivilDate::parse(day.get(..10).unwrap_or(day)).map(|value| value.add_days(delta))
        else {
            return;
        };
        self.date_input.update(cx, |state, cx| {
            state.set_value(date.format(), window, cx);
        });
        cx.notify();
    }

    fn load_tx_into_form(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = self.transactions.iter().find(|row| row.id == id).cloned() else {
            return;
        };
        self.selected_tx = Some(id);
        self.selected_category = Some(row.category_name.clone());
        self.description_input.update(cx, |state, cx| {
            state.set_value(row.description.clone(), window, cx);
        });
        self.amount_input.update(cx, |state, cx| {
            state.set_value(format_amount(row.amount_major(), true, 2), window, cx);
        });
        self.date_input.update(cx, |state, cx| {
            state.set_value(row.date.clone(), window, cx);
        });
        self.tag_input.update(cx, |state, cx| {
            state.set_value(row.tag.clone(), window, cx);
        });
        self.status = "Transaction loaded into the form".into();
        cx.notify();
    }

    fn add_account_now(&mut self, cx: &mut Context<Self>) {
        let view = cx.entity();
        let dark = self.dark;
        let suggested = format!("Account {}", self.accounts.len() + 1);
        crate::text_result::prompt_text(cx, dark, "Account name", &suggested, move |cx, name| {
            let name = name.trim().to_string();
            if name.is_empty() {
                return;
            }
            let _ = view.update(cx, |this, cx| {
                if let Some(db) = this.db.as_ref() {
                    let _ = db.add_account(&name, 0.0, this.default_id, true, false);
                    this.accounts = db.accounts().unwrap_or_default();
                }
                this.status = format!("Added {name}");
                cx.notify();
            });
        });
    }

    fn delete_selected_account(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_account else {
            self.status = "Select an account".into();
            cx.notify();
            return;
        };
        if let Some(db) = self.db.as_ref() {
            let _ = db.delete_account(id);
            self.accounts = db.accounts().unwrap_or_default();
        }
        self.selected_account = None;
        cx.notify();
    }

    fn delete_selected_exchange(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_exchange else {
            self.status = "Select an exchange".into();
            cx.notify();
            return;
        };
        if let Some(db) = self.db.as_ref() {
            let _ = db.delete_exchange(id);
            self.exchanges = db.exchanges().unwrap_or_default();
        }
        self.selected_exchange = None;
        cx.notify();
    }

    fn balance_check(&mut self, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let today = CivilDate::today().format();
        let mut journal: HashMap<i64, i64> = HashMap::new();
        let mut accounting_hist = 0.0;
        let mut accounting_latest = 0.0;
        for (amount, currency_id, category_type, date, _) in
            db.all_transactions_raw().unwrap_or_default()
        {
            let signed = if category_type == 0 { -amount } else { amount };
            *journal.entry(currency_id).or_insert(0) += signed;
            let currency = db.currency_by_id(currency_id).ok().flatten();
            let subdivision = currency.as_ref().map(|c| c.subdivision).unwrap_or(100);
            let major =
                minor_to_major(amount, subdivision) * if category_type == 0 { -1.0 } else { 1.0 };
            let hist = convert_to_default(db, currency_id, &date, major, self.default_id);
            let latest = convert_to_default(db, currency_id, &today, major, self.default_id);
            accounting_hist += hist;
            accounting_latest += latest;
        }
        for exchange in db.exchanges().unwrap_or_default() {
            if let (Ok(Some(from)), Ok(Some(to))) = (
                db.currency_by_code(&exchange.from_code),
                db.currency_by_code(&exchange.to_code),
            ) {
                *journal.entry(from.id).or_insert(0) -=
                    exchange.amount_from_minor + exchange.fee_minor;
                *journal.entry(to.id).or_insert(0) += exchange.amount_to_minor;
            }
        }
        let mut accounts_balance = 0.0;
        let mut revisions: Vec<(i64, String, i64)> = Vec::new();
        let mut lines = vec![
            format!(
                "Accounting total (latest rates): {}",
                format_amount_with_currency(accounting_latest, &self.default_symbol)
            ),
            format!(
                "Accounting total (historical rates): {}",
                format_amount_with_currency(accounting_hist, &self.default_symbol)
            ),
        ];
        for account in db.accounts().unwrap_or_default() {
            let converted = convert_to_default(
                db,
                account.currency_id,
                &today,
                account.balance_major(),
                self.default_id,
            );
            accounts_balance += converted;
            let journal_minor = journal.get(&account.currency_id).copied().unwrap_or(0);
            let diff = account.balance_minor - journal_minor;
            lines.push(format!(
                "{} journal {} accounts {} diff {}",
                account.currency_code,
                format_amount(minor_to_major(journal_minor, account.subdivision), true, 2),
                format_comma_amount(account.balance_major()),
                format_amount(minor_to_major(diff, account.subdivision), true, 2)
            ));
            if diff != 0
                && !revisions
                    .iter()
                    .any(|(currency_id, _, _)| *currency_id == account.currency_id)
            {
                revisions.push((account.currency_id, account.currency_code.clone(), diff));
                lines.push(format!(
                    "Revision available for {}: {}",
                    account.currency_code,
                    format_amount(minor_to_major(diff, account.subdivision), true, 2)
                ));
            }
        }
        lines.insert(
            0,
            format!(
                "Total of all accounts: {}",
                format_amount_with_currency(accounts_balance, &self.default_symbol)
            ),
        );
        crate::text_result::show_text(cx, self.dark, "Balance check", &lines.join("\n"));
        self.status = "Balance check finished".into();
        cx.notify();
        self.offer_balance_revisions(revisions, cx);
    }

    fn update_rates_now(&mut self, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        self.status = "Updating exchange rates…".into();
        cx.notify();
        match fx::update_missing_rates(db) {
            Ok(message) => self.status = message,
            Err(err) => self.status = format!("Rate update failed: {err:#}"),
        }
        self.reload_rates(cx);
        cx.notify();
    }

    fn translate_descriptions(&mut self, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let names = db.descriptions_missing_en(250).unwrap_or_default();
        if names.is_empty() {
            self.status = "No descriptions to translate".into();
            cx.notify();
            return;
        }
        let root = self.project_root.clone();
        let joined = names.join("\n");
        self.status = "Translating descriptions…".into();
        cx.notify();
        let (cancel, toast) = crate::toast::begin_http(cx, "Translating descriptions…");
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let outcome = {
                        let prompt = crate::ai::build_prompt(
                            &root,
                            "finance_transactions_translate_descriptions",
                            &[("TRANSACTION_DESCRIPTIONS", &joined)],
                        )?;
                        crate::ai::ask(&root, &prompt, &[], None)
                    };
                    crate::job_cancel::clear();
                    outcome
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if crate::toast::finish_http(cx, toast, &cancel) {
                    this.status = "Cancelled".into();
                    cx.notify();
                    return;
                }
                match outcome {
                    Ok(text) => {
                        if let Some(db) = this.db.as_ref() {
                            for row in crate::ai::tsv_rows(&text) {
                                if row.len() == 2 {
                                    let _ = db.set_description_en(&row[0], &row[1]);
                                }
                            }
                        }
                        this.status = "Translations saved".into();
                        this.reload_transactions(cx);
                    }
                    Err(err) => this.status = format!("Translate failed: {err:#}"),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn add_with_ai(&mut self, cx: &mut Context<Self>) {
        let root = self.project_root.clone();
        let date = CivilDate::today().format();
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Receipt images".into()),
        });
        self.status = "Add with AI…".into();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let paths = rx
                .await
                .ok()
                .and_then(Result::ok)
                .flatten()
                .unwrap_or_default();
            if paths.is_empty() {
                let _ = this.update(cx, |this, cx| {
                    this.status = "Add with AI cancelled".into();
                    cx.notify();
                });
                return;
            }
            let Ok((cancel, toast)) =
                this.update(cx, |_, cx| crate::toast::begin_http(cx, "Add with AI…"))
            else {
                return;
            };
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let outcome = {
                        let mut images = Vec::new();
                        for path in paths {
                            if let Ok(bytes) = std::fs::read(&path) {
                                images.push((bytes, "image/png".into()));
                            }
                        }
                        let prompt = crate::ai::build_prompt(
                            &root,
                            "finance_purchases_to_tsv",
                            &[("RAW_DATA", "")],
                        )?;
                        crate::ai::ask(&root, &prompt, &images, None)
                    };
                    crate::job_cancel::clear();
                    outcome
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if crate::toast::finish_http(cx, toast, &cancel) {
                    this.status = "Cancelled".into();
                    cx.notify();
                    return;
                }
                match outcome {
                    Ok(text) => {
                        let mut added = 0usize;
                        if let Some(db) = this.db.as_ref() {
                            for row in crate::ai::tsv_rows(&text) {
                                if row.len() < 3 {
                                    continue;
                                }
                                let amount = parse_purchase_amount(&row[2]).unwrap_or(0.0);
                                if amount <= 0.0 {
                                    continue;
                                }
                                let category_id = db
                                    .category_id_by_name_and_type(&row[1], 0)
                                    .ok()
                                    .flatten()
                                    .or_else(|| db.add_category(&row[1], 0).ok())
                                    .unwrap_or(0);
                                if db
                                    .add_transaction(
                                        amount,
                                        &row[0],
                                        category_id,
                                        this.default_id,
                                        &date,
                                        "",
                                    )
                                    .is_ok()
                                {
                                    added += 1;
                                }
                            }
                        }
                        this.status = format!("Added {added} purchases");
                        this.reload_transactions(cx);
                        this.reload_summaries();
                    }
                    Err(err) => this.status = format!("Add with AI failed: {err:#}"),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn paste_receipt(&mut self, cx: &mut Context<Self>) {
        if let Some((bytes, mime)) = crate::clipboard_image::read_image(cx) {
            self.add_with_ai_images(cx, vec![(bytes, mime)]);
            return;
        }
        self.add_with_ai(cx);
    }

    pub(crate) fn add_with_ai_images(
        &mut self,
        cx: &mut Context<Self>,
        images: Vec<(Vec<u8>, String)>,
    ) {
        let root = self.project_root.clone();
        let date = CivilDate::today().format();
        self.status = "Add with AI…".into();
        cx.notify();
        let (cancel, toast) = crate::toast::begin_http(cx, "Add with AI…");
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let outcome = {
                        let prompt = crate::ai::build_prompt(
                            &root,
                            "finance_purchases_to_tsv",
                            &[("RAW_DATA", "")],
                        )?;
                        crate::ai::ask(&root, &prompt, &images, None)
                    };
                    crate::job_cancel::clear();
                    outcome
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if crate::toast::finish_http(cx, toast, &cancel) {
                    this.status = "Cancelled".into();
                    cx.notify();
                    return;
                }
                match outcome {
                    Ok(text) => {
                        let view = cx.entity();
                        let dark = this.dark;
                        let date = date.clone();
                        crate::text_result::prompt_text(
                            cx,
                            dark,
                            "Review purchases",
                            &text,
                            move |cx, edited| {
                                let _ = view.update(cx, |this, cx| {
                                    this.apply_ai_purchases(Ok(edited), &date, cx);
                                });
                            },
                        );
                    }
                    Err(err) => this.apply_ai_purchases(Err(err), &date, cx),
                }
            });
        })
        .detach();
    }

    fn apply_ai_purchases(
        &mut self,
        outcome: anyhow::Result<String>,
        date: &str,
        cx: &mut Context<Self>,
    ) {
        match outcome {
            Ok(text) => {
                let mut added = 0usize;
                if let Some(db) = self.db.as_ref() {
                    for row in crate::ai::tsv_rows(&text) {
                        if row.len() < 3 {
                            continue;
                        }
                        let amount = parse_purchase_amount(&row[2]).unwrap_or(0.0);
                        if amount <= 0.0 {
                            continue;
                        }
                        let category_id = db
                            .category_id_by_name_and_type(&row[1], 0)
                            .ok()
                            .flatten()
                            .or_else(|| db.add_category(&row[1], 0).ok())
                            .unwrap_or(0);
                        if db
                            .add_transaction(
                                amount,
                                &row[0],
                                category_id,
                                self.default_id,
                                date,
                                "",
                            )
                            .is_ok()
                        {
                            added += 1;
                        }
                    }
                }
                self.status = format!("Added {added} purchases");
                self.reload_transactions(cx);
                self.reload_summaries();
            }
            Err(err) => self.status = format!("Add with AI failed: {err:#}"),
        }
        cx.notify();
    }

    fn open_tag_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let _ = window;
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let tags = db.tag_names().unwrap_or_default();
        if tags.is_empty() {
            self.status = "No tags yet".into();
            cx.notify();
            return;
        }
        let selected = self
            .tag_input
            .read(cx)
            .value()
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(ToOwned::to_owned)
            .collect();
        let view = cx.entity();
        let window_handle = window.window_handle();
        tags::pick_tags(cx, self.dark, tags, selected, move |cx, text| {
            let _ = window_handle.update(cx, |_, window, cx| {
                let _ = view.update(cx, |this, cx| {
                    this.tag_input.update(cx, |state, cx| {
                        state.set_value(text, window, cx);
                    });
                    cx.notify();
                });
            });
        });
    }

    fn remove_selected_tx_tag(&mut self, id: i64, tag: &str, cx: &mut Context<Self>) {
        let Some(first) = tag.split(',').map(str::trim).find(|item| !item.is_empty()) else {
            return;
        };
        let Some(db) = self.db.as_ref() else {
            return;
        };
        match db.remove_transaction_tag(id, first) {
            Ok(()) => {
                self.status = format!("Removed tag {first}");
                self.reload_transactions(cx);
            }
            Err(err) => self.status = format!("Could not remove tag: {err:#}"),
        }
        cx.notify();
    }

    fn open_transactions_by_tag(&mut self, tag: Option<String>, cx: &mut Context<Self>) {
        let Some(path) = self.caption_db_path() else {
            return;
        };
        tags::show_transactions_by_tag(cx, self.dark, path, self.project_root.clone(), tag);
    }
}

fn convert_to_default(
    db: &db::FinanceDb,
    currency_id: i64,
    date: &str,
    major: f64,
    default_id: i64,
) -> f64 {
    let from = db.rate_on_or_before(currency_id, date).unwrap_or(1.0);
    let to = db.rate_on_or_before(default_id, date).unwrap_or(1.0);
    if to == 0.0 {
        major
    } else {
        major * from / to
    }
}

fn parse_purchase_amount(text: &str) -> Option<f64> {
    let mut digits = String::new();
    for ch in text.chars() {
        if ch.is_ascii_digit() || ch == '.' || ch == ',' {
            digits.push(if ch == ',' { '.' } else { ch });
        } else if !digits.is_empty() {
            break;
        }
    }
    digits.parse().ok()
}

impl FinanceView {
    fn caption_db_path(&self) -> Option<PathBuf> {
        self.db
            .as_ref()
            .map(|db| db.path.clone())
            .or_else(|| Some(resolve_finance_db_path(&self.project_root)))
    }

    fn reopen_database(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        match FinanceDb::open(path, &self.project_root) {
            Ok(db) => {
                self.status = format!("Opened {}", db.path.display());
                self.db = Some(db);
                self.reload_all(window, cx);
            }
            Err(err) => {
                self.db = None;
                self.status = format!("Database: {err:#}");
                cx.notify();
            }
        }
    }

    fn set_presentation_mode(
        &mut self,
        enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if enabled == self.presentation_mode {
            return;
        }
        if enabled {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Presentation mode",
                "Presentation mode uses fake sample data in a temporary database.\nChanges will not be saved to your real database.",
            );
            match crate::presentation_mode::create_presentation_database(
                crate::presentation_mode::PresentationApp::Finance,
                &self.project_root,
            ) {
                Ok(path) => {
                    self.presentation_mode = true;
                    self.presentation_db = Some(path.clone());
                    self.reopen_database(path, window, cx);
                }
                Err(err) => {
                    self.status = format!("Presentation mode: {err:#}");
                    cx.notify();
                }
            }
            return;
        }
        self.presentation_mode = false;
        self.presentation_db = None;
        self.reopen_database(resolve_finance_db_path(&self.project_root), window, cx);
    }

    fn show_categories_catalog(&mut self, cx: &mut Context<Self>) {
        self.open_catalog_window(catalog::CatalogKind::Categories, cx);
    }

    fn show_currencies_catalog(&mut self, cx: &mut Context<Self>) {
        self.open_catalog_window(catalog::CatalogKind::Currencies, cx);
    }

    fn show_standard_items(&mut self, cx: &mut Context<Self>) {
        self.open_catalog_window(catalog::CatalogKind::StandardItems, cx);
    }

    fn open_catalog_window(&mut self, kind: catalog::CatalogKind, cx: &mut Context<Self>) {
        let Some(path) = self.caption_db_path() else {
            return;
        };
        let view = cx.entity().downgrade();
        let dark = self.dark;
        let root = self.project_root.clone();
        catalog::open_catalog(cx, dark, kind, path, root, move |cx| {
            let _ = view.update(cx, |this, cx| {
                if let Some(db) = this.db.as_ref() {
                    this.categories = db.categories().unwrap_or_default();
                    this.expense_categories = db.categories_by_type(0).unwrap_or_default();
                    this.income_categories = db.categories_by_type(1).unwrap_or_default();
                    this.currencies = db.currencies().unwrap_or_default();
                }
                this.reload_transactions(cx);
                cx.notify();
            });
        });
    }

    fn refresh_accounts(&mut self, cx: &mut Context<Self>) {
        if let Some(db) = self.db.as_ref() {
            self.accounts = db.accounts().unwrap_or_default();
            self.account_total = db.total_accounts_balance(self.default_id).unwrap_or(0.0);
            self.account_details = self.build_account_details();
        }
        self.page = Page::Accounts;
        cx.notify();
    }

    fn refresh_exchanges(&mut self, cx: &mut Context<Self>) {
        if let Some(db) = self.db.as_ref() {
            self.exchanges = db.exchanges().unwrap_or_default();
        }
        self.page = Page::Exchange;
        cx.notify();
    }

    fn render_app_menus(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let dark = self.dark;
        let root = self.project_root.clone();
        let db_path = self.caption_db_path();
        let show_all = self.show_all;
        let initial = self.initial_count;
        let presentation = self.presentation_mode;
        crate::app_menu::menu_bar(
            crate::app_menu::menu_button("fin-menu-file", "File", {
                let root = root.clone();
                move |menu, _, _| {
                    crate::app_menu::file_menu(
                        menu,
                        Vec::new(),
                        db_path.clone(),
                        "finance",
                        "Finance tracker settings",
                        root.clone(),
                        dark,
                        |cx| {
                            hsk_win::hide_gpui_window(WINDOW_TITLE);
                            crate::ai_screenshot_fab::hide_app(
                                cx,
                                crate::ai_screenshot_fab::FabApp::Finance,
                            );
                        },
                    )
                }
            }),
            crate::app_menu::menu_button("fin-menu-commands", "Commands", {
                let view = view.clone();
                move |menu, _, _| {
                    let show_label = if show_all {
                        format!("Show Last {initial} Transactions")
                    } else {
                        "Show All Transactions".to_string()
                    };
                    menu.item(crate::app_menu::view_item(
                        show_label,
                        LucideIcon::ChartColumn,
                        view.clone(),
                        |this, _, cx| this.toggle_show_all(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Refresh Transactions Table",
                        LucideIcon::RefreshCw,
                        view.clone(),
                        |this, window, cx| this.reload_all(window, cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Translate Transactions with AI",
                        LucideIcon::Sparkles,
                        view.clone(),
                        |this, _, cx| this.translate_descriptions(cx),
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Categories",
                        LucideIcon::Tag,
                        view.clone(),
                        |this, _, cx| this.show_categories_catalog(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Currencies",
                        LucideIcon::ArrowLeftRight,
                        view.clone(),
                        |this, _, cx| this.show_currencies_catalog(cx),
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Add Account",
                        LucideIcon::Plus,
                        view.clone(),
                        |this, _, cx| {
                            this.page = Page::Accounts;
                            this.add_account_now(cx);
                        },
                    ))
                    .item(crate::app_menu::view_item(
                        "Refresh Accounts",
                        LucideIcon::RefreshCw,
                        view.clone(),
                        |this, _, cx| this.refresh_accounts(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Delete Account",
                        LucideIcon::Trash,
                        view.clone(),
                        |this, _, cx| {
                            this.page = Page::Accounts;
                            this.delete_selected_account(cx);
                        },
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Refresh Exchanges",
                        LucideIcon::RefreshCw,
                        view.clone(),
                        |this, _, cx| this.refresh_exchanges(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Delete Exchange",
                        LucideIcon::Trash,
                        view.clone(),
                        |this, _, cx| {
                            this.page = Page::Exchange;
                            this.delete_selected_exchange(cx);
                        },
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Standard Items",
                        LucideIcon::ClipboardList,
                        view.clone(),
                        |this, _, cx| this.show_standard_items(cx),
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Export to CSV…",
                        LucideIcon::Download,
                        view.clone(),
                        |this, _, cx| this.export_transactions(false, cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Export to Excel…",
                        LucideIcon::FileSpreadsheet,
                        view.clone(),
                        |this, _, cx| this.export_transactions(true, cx),
                    ))
                    .separator()
                    .item(
                        PopupMenuItem::new("Presentation mode")
                            .icon(crate::app_menu::menu_icon(LucideIcon::Presentation))
                            .checked(presentation)
                            .on_click({
                                let view = view.clone();
                                move |_, window, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.set_presentation_mode(
                                            !this.presentation_mode,
                                            window,
                                            cx,
                                        );
                                    });
                                }
                            }),
                    )
                }
            }),
            crate::app_menu::menu_button("fin-menu-help", "Help", {
                let root = root.clone();
                move |menu, _, _| {
                    crate::app_menu::help_menu(
                        menu,
                        "Finance tracker",
                        "Track accounts, transactions, and exchange rates.",
                        crate::app_menu::tracker_shortcuts(&[]),
                        root.clone(),
                        dark,
                    )
                }
            }),
        )
    }
}

impl Render for FinanceView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl FinanceView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        crate::caption_chrome::sync_cached_theme(&mut self.dark, cx);
        if !self.presentation_mode && crate::take_presentation_launch(cx, "OnFinance") {
            let view = cx.entity();
            window.defer(cx, move |window, cx| {
                let _ = view.update(cx, |this, cx| {
                    this.set_presentation_mode(true, window, cx);
                });
            });
        }
        crate::ai_screenshot_fab::set_finance_page(cx, self.page == Page::Transactions);
        if self.page == Page::Transactions {
            self.apply_tx_splitter(window);
        }
        let p = self.palette();
        let page = match self.page {
            Page::Transactions => self.render_transactions(window, &p, cx).into_any_element(),
            Page::Accounts => self.render_accounts(&p, cx).into_any_element(),
            Page::Exchange => self.render_exchange(window, &p, cx).into_any_element(),
            Page::Rates => self.render_rates(window, &p, cx).into_any_element(),
            Page::Charts => self.render_charts(window, &p, cx).into_any_element(),
            Page::Reports => self.render_reports(window, &p, cx).into_any_element(),
        };
        v_flex()
            .size_full()
            .bg(crate::caption_chrome::window_fill(self.dark, p.window_bg))
            .child(self.render_titlebar(window, cx))
            .child(div().flex_1().min_h_0().child(page))
            .child(
                div()
                    .w_full()
                    .px_3()
                    .py_1()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child(self.status.clone()),
            )
            .when(self.date_popup.is_some(), |el| {
                let position = point(
                    self.date_bounds.origin.x,
                    self.date_bounds.bottom() + px(4.),
                );
                el.child(
                    deferred(
                        anchored()
                            .position(position)
                            .snap_to_window_with_margin(px(8.))
                            .child(
                                div()
                                    .id("fin-date-popup")
                                    .occlude()
                                    .on_mouse_down_out(cx.listener(
                                        |this, ev: &MouseDownEvent, _, cx| {
                                            if !this.date_bounds.contains(&ev.position) {
                                                this.date_popup = None;
                                                cx.notify();
                                            }
                                        },
                                    ))
                                    .child(self.render_calendar(&p, cx)),
                            ),
                    )
                    .with_priority(gpui_kit::base::POPUP_PRIORITY),
                )
            })
    }

    fn tx_edit_cell(
        &self,
        id: i64,
        col: usize,
        text: String,
        flex: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let editing = self.cell_edit_tx == Some(id) && self.cell_edit_col == col;
        div()
            .when(flex, |el| el.flex_1().min_w_0())
            .when(!flex && col == 1, |el| el.w(px(110.)))
            .when(!flex && col == 2, |el| el.w(px(90.)))
            .on_mouse_down(MouseButton::Left, {
                let text = text.clone();
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    if event.click_count >= 2 {
                        this.begin_cell_edit(id, col, text.clone(), window, cx);
                        cx.stop_propagation();
                    }
                })
            })
            .child(if editing {
                Input::new(&self.cell_input)
                    .bg(crate::field_chrome::field_fill(cx))
                    .w_full()
                    .into_any_element()
            } else {
                div()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_sm()
                    .text_color(p.text)
                    .child(text)
                    .into_any_element()
            })
    }

    fn begin_cell_edit(
        &mut self,
        id: i64,
        col: usize,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_tx = Some(id);
        self.cell_edit_tx = Some(id);
        self.cell_edit_col = col;
        let draft = if col == 1 {
            text.trim_start_matches(['+', '-']).to_string()
        } else {
            text
        };
        self.cell_input.update(cx, |state, cx| {
            state.set_value(draft, window, cx);
            state.focus(window, cx);
        });
        cx.notify();
    }

    fn commit_cell_edit(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.cell_edit_tx else {
            return;
        };
        let draft = self.cell_input.read(cx).value().to_string();
        let Some(row) = self.transactions.iter().find(|row| row.id == id).cloned() else {
            self.cell_edit_tx = None;
            return;
        };
        let mut description = row.description.clone();
        let mut amount = row.amount_major();
        let mut tag = row.tag.clone();
        match self.cell_edit_col {
            0 => description = draft,
            1 => {
                let Some(parsed) = parse_amount(&draft) else {
                    self.status = "Amount is invalid".into();
                    cx.notify();
                    return;
                };
                amount = parsed;
            }
            _ => tag = draft,
        }
        let category_id = self
            .db
            .as_ref()
            .and_then(|db| db.category_id_by_name(&row.category_name).ok().flatten())
            .unwrap_or(0);
        if let Some(db) = self.db.as_ref() {
            match db.update_transaction(
                id,
                amount,
                &description,
                category_id,
                row.currency_id,
                &row.date,
                &tag,
            ) {
                Ok(()) => self.status = "Transaction updated".into(),
                Err(err) => self.status = format!("Update failed: {err:#}"),
            }
        }
        self.cell_edit_tx = None;
        self.reload_transactions(cx);
        self.reload_summaries();
        cx.notify();
    }

    fn refresh_entry_hints(&mut self, cx: &mut Context<Self>) {
        let description = self.description_input.read(cx).value().to_string();
        self.description_hints =
            suggest::suggest_descriptions(&description, &self.description_pool);
        let names: Vec<String> = self
            .categories
            .iter()
            .map(|category| category.name.clone())
            .collect();
        self.category_hints =
            suggest::suggest_categories(&description, &self.category_history, &names);
        cx.notify();
    }

    fn clear_tx_filters(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.category_filter_override = None;
        self.search_input.update(cx, |state, cx| {
            state.set_value("", window, cx);
        });
        self.use_date_filter = false;
        self.reload_transactions(cx);
        cx.notify();
    }

    fn change_selected_tx_date(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_tx else {
            return;
        };
        let current = self
            .transactions
            .iter()
            .find(|row| row.id == id)
            .map(|row| row.date.clone())
            .unwrap_or_else(|| CivilDate::today().format());
        let view = cx.entity();
        crate::text_result::prompt_text(cx, self.dark, "Change date", &current, move |cx, date| {
            let date = date.trim().to_string();
            if CivilDate::parse(&date).is_none() {
                return;
            }
            let _ = view.update(cx, |this, cx| {
                if let Some(db) = this.db.as_ref() {
                    let _ = db.set_transaction_date(id, &date);
                }
                this.reload_transactions(cx);
                this.reload_summaries();
                cx.notify();
            });
        });
    }

    fn add_standard_from_tx(&mut self, name: &str, category: &str, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let Some(category_id) = db.category_id_by_name(category).ok().flatten() else {
            self.status = "Unknown category".into();
            cx.notify();
            return;
        };
        match db.add_standard_item(name, category_id) {
            Ok(()) => self.status = format!("Added standard item {name}"),
            Err(err) => self.status = format!("Standard item failed: {err:#}"),
        }
        cx.notify();
    }

    fn edit_selected_account(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_account else {
            self.status = "Select an account".into();
            cx.notify();
            return;
        };
        let Some(account) = self.accounts.iter().find(|row| row.id == id).cloned() else {
            return;
        };
        let view = cx.entity();
        catalog::prompt_fields(
            cx,
            self.dark,
            "Edit account",
            vec![
                ("Name", account.name.clone()),
                ("Balance", format_comma_amount(account.balance_major())),
                ("Currency", account.currency_code.clone()),
                (
                    "Liquid (yes/no)",
                    if account.is_liquid { "yes" } else { "no" }.into(),
                ),
                (
                    "Cash (yes/no)",
                    if account.is_cash { "yes" } else { "no" }.into(),
                ),
            ],
            move |cx, values| {
                let _ = view.update(cx, |this, cx| {
                    this.save_account_fields(id, &values, cx);
                });
            },
        );
    }

    fn save_account_fields(&mut self, id: i64, values: &[String], cx: &mut Context<Self>) {
        if values.len() < 5 {
            return;
        }
        let Some(balance) = parse_amount(&values[1]) else {
            self.status = "Balance is invalid".into();
            cx.notify();
            return;
        };
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let currency_id = db
            .currency_by_code(values[2].trim())
            .ok()
            .flatten()
            .map(|currency| currency.id)
            .unwrap_or(self.default_id);
        let liquid = values[3].trim().eq_ignore_ascii_case("yes");
        let cash = values[4].trim().eq_ignore_ascii_case("yes");
        match db.update_account(id, &values[0], balance, currency_id, liquid, cash) {
            Ok(()) => {
                self.accounts = db.accounts().unwrap_or_default();
                self.account_total = db.total_accounts_balance(self.default_id).unwrap_or(0.0);
                self.status = "Account updated".into();
            }
            Err(err) => self.status = format!("Account update failed: {err:#}"),
        }
        cx.notify();
    }

    fn edit_selected_exchange(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected_exchange else {
            self.status = "Select an exchange".into();
            cx.notify();
            return;
        };
        let Some(row) = self.exchanges.iter().find(|row| row.id == id).cloned() else {
            return;
        };
        let view = cx.entity();
        catalog::prompt_fields(
            cx,
            self.dark,
            "Edit exchange",
            vec![
                ("From", row.from_code.clone()),
                ("To", row.to_code.clone()),
                (
                    "Amount from",
                    format_amount(
                        minor_to_major(row.amount_from_minor, row.from_subdivision),
                        true,
                        2,
                    ),
                ),
                (
                    "Amount to",
                    format_amount(
                        minor_to_major(row.amount_to_minor, row.to_subdivision),
                        true,
                        2,
                    ),
                ),
                ("Rate", format!("{}", row.rate)),
                (
                    "Fee",
                    format_amount(minor_to_major(row.fee_minor, row.from_subdivision), true, 2),
                ),
                ("Date", row.date.clone()),
                ("Description", row.description.clone()),
            ],
            move |cx, values| {
                let _ = view.update(cx, |this, cx| {
                    this.save_exchange_fields(id, &values, cx);
                });
            },
        );
    }

    fn save_exchange_fields(&mut self, id: i64, values: &[String], cx: &mut Context<Self>) {
        if values.len() < 8 {
            return;
        }
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let Some(from) = db.currency_by_code(values[0].trim()).ok().flatten() else {
            self.status = "Unknown from currency".into();
            cx.notify();
            return;
        };
        let Some(to) = db.currency_by_code(values[1].trim()).ok().flatten() else {
            self.status = "Unknown to currency".into();
            cx.notify();
            return;
        };
        let amount_from = parse_amount(&values[2]).unwrap_or(0.0);
        let amount_to = parse_amount(&values[3]).unwrap_or(0.0);
        let rate = parse_amount(&values[4]).unwrap_or(0.0);
        let fee = parse_amount(&values[5]).unwrap_or(0.0);
        match db.update_exchange(
            id,
            from.id,
            to.id,
            amount_from,
            amount_to,
            rate,
            fee,
            values[6].trim(),
            &values[7],
        ) {
            Ok(()) => {
                self.exchanges = db.exchanges().unwrap_or_default();
                self.status = "Exchange updated".into();
            }
            Err(err) => self.status = format!("Exchange update failed: {err:#}"),
        }
        cx.notify();
    }

    /// Report table. Only the rows and columns on screen are built: a report can have
    /// thousands of cells, and laying all of them out makes every scroll step slow.
    fn render_report_table(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut lines = Vec::new();
        for (index, group) in self.report_groups.iter().enumerate() {
            lines.push(ReportLine::Group(index));
            if self.report_open.contains(&group.name) {
                lines.extend((0..group.items.len()).map(|item| ReportLine::Item(index, item)));
            }
        }
        lines.extend((0..self.report_rows.len()).map(ReportLine::Row));

        let columns = self.report_columns(window);
        let rows = crate::scroll_pane::visible_range(
            -f32::from(self.report_scroll.offset().y),
            f32::from(window.viewport_size().height),
            REPORT_ROW_H,
            lines.len(),
            3,
        );
        let above = rows.start as f32 * REPORT_ROW_H;
        let below = (lines.len() - rows.end) as f32 * REPORT_ROW_H;
        let mut width = self.report_headers.len().max(1) as f32 * REPORT_COL_STEP + REPORT_GAP;
        if !self.report_groups.is_empty() {
            width = width.max(REPORT_GROUP_W);
        }
        v_flex()
            .w(px(width))
            .flex_shrink_0()
            .child(self.report_table_header(columns.clone(), p))
            .child(div().h(px(above)).flex_shrink_0())
            .children(lines[rows].iter().map(|line| match *line {
                ReportLine::Group(index) => self.report_group_row(index, p, cx),
                ReportLine::Item(index, item) => self.report_item_row(index, item, p),
                ReportLine::Row(index) => {
                    let row = &self.report_rows[index];
                    let end = columns.end.min(row.len());
                    let cells = &row[columns.start.min(end)..end];
                    Self::report_line(columns.start)
                        .id(format!("fin-report-row-{index}"))
                        .children(cells.iter().map(|cell| {
                            Self::report_cell(cell.clone()).text_sm().text_color(p.text)
                        }))
                        .into_any_element()
                }
            }))
            .child(div().h(px(below)).flex_shrink_0())
    }

    fn report_group_row(&self, index: usize, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let group = &self.report_groups[index];
        let name = group.name.clone();
        let marker = if self.report_open.contains(&name) {
            "▾"
        } else {
            "▸"
        };
        Self::report_line(0)
            .id(format!("fin-report-group-{index}"))
            .cursor_pointer()
            .child(
                div()
                    .w(px(280.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(format!("{marker} {name}")),
            )
            .child(
                div()
                    .w(px(140.))
                    .text_sm()
                    .text_color(p.text)
                    .child(group.total.clone()),
            )
            .child(div().w(px(120.)))
            .on_click(cx.listener(move |this, _, _, cx| {
                if !this.report_open.insert(name.clone()) {
                    this.report_open.remove(&name);
                }
                cx.notify();
            }))
            .into_any_element()
    }

    fn report_item_row(&self, index: usize, item_ix: usize, p: &Palette) -> AnyElement {
        let (item, amount, date) = &self.report_groups[index].items[item_ix];
        Self::report_line(0)
            .id(format!("fin-report-item-{index}-{item_ix}"))
            .child(
                div()
                    .w(px(280.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child(format!("    {item}")),
            )
            .child(div().w(px(140.)).text_sm().child(amount.clone()))
            .child(div().w(px(120.)).text_sm().child(date.clone()))
            .into_any_element()
    }

    fn offer_balance_revisions(
        &mut self,
        revisions: Vec<(i64, String, i64)>,
        cx: &mut Context<Self>,
    ) {
        let Some((currency_id, code, diff)) = revisions.first().cloned() else {
            return;
        };
        let rest = revisions.into_iter().skip(1).collect::<Vec<_>>();
        let view = cx.entity();
        let message = format!(
            "Add a revision for {code} so the journal matches the accounts?\nDifference: {diff} minor units."
        );
        crate::dev::dialogs::open_yes_no(
            cx,
            self.dark,
            "Balance revision",
            &message,
            move |cx, result| {
                let _ = view.update(cx, |this, cx| {
                    if matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                        this.apply_balance_revision(currency_id, &code, diff, cx);
                    }
                    this.offer_balance_revisions(rest.clone(), cx);
                });
            },
        );
    }

    fn apply_balance_revision(
        &mut self,
        currency_id: i64,
        code: &str,
        diff: i64,
        cx: &mut Context<Self>,
    ) {
        let today = CivilDate::today().format();
        let Some(db) = self.db.as_ref() else {
            return;
        };
        for id in db
            .revision_ids_on_date(currency_id, &today)
            .unwrap_or_default()
        {
            let _ = db.delete_transaction(id);
        }
        if diff == 0 {
            return;
        }
        let income = diff > 0;
        let category = if income {
            "Revision Income"
        } else {
            "Revision Expense"
        };
        let category_type = if income { 1 } else { 0 };
        let Some(category_id) = db
            .category_id_by_name_and_type(category, category_type)
            .ok()
            .flatten()
        else {
            self.status = format!("Category '{category}' not found");
            cx.notify();
            return;
        };
        let subdivision = db
            .currency_by_id(currency_id)
            .ok()
            .flatten()
            .map(|currency| currency.subdivision)
            .unwrap_or(100);
        let amount = minor_to_major(diff.abs(), subdivision);
        match db.add_transaction(
            amount,
            &format!("Revision for {code}"),
            category_id,
            currency_id,
            &today,
            "revision",
        ) {
            Ok(()) => self.status = format!("Revision added for {code}"),
            Err(err) => self.status = format!("Revision failed: {err:#}"),
        }
        self.reload_transactions(cx);
        self.reload_summaries();
        cx.notify();
    }

    fn start_startup_rates(&mut self, cx: &mut Context<Self>) {
        if self.startup_rates_started || std::env::var_os("HSK_SKIP_STARTUP_RATES").is_some() {
            return;
        }
        let Some(db) = self.db.as_ref() else {
            return;
        };
        match fx::rates_need_update(db) {
            Ok(false) => return,
            Ok(true) => {}
            Err(err) => {
                self.status = format!("Rate check failed: {err:#}");
                return;
            }
        }
        self.startup_rates_started = true;
        let path = db.path.clone();
        let root = self.project_root.clone();
        self.status = "Updating exchange rates…".into();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    let db = FinanceDb::open(path, &root)?;
                    fx::update_missing_rates(&db)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.status = match outcome {
                    Ok(message) => message,
                    Err(err) => format!("Rate update failed: {err:#}"),
                };
                this.reload_rates(cx);
                cx.notify();
            });
        })
        .detach();
    }
}

pub fn open_finance_window(
    dark: bool,
    icon_path: PathBuf,
    project_root: PathBuf,
    cx: &mut App,
) -> Task<anyhow::Result<AnyWindowHandle>> {
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(crate::window_placement::app_window_bounds(cx));
    options.window_background = WindowBackgroundAppearance::MicaBackdrop;
    options.window_min_size = Some(size(px(1200.), px(760.)));
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(WINDOW_TITLE.into());
    }
    let open = gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
        if icon_path.is_file() {
            let _ = hsk_win::apply_window_icons(Some(icon_path.as_path()));
        }
        let caption_icon = crate::caption_chrome::caption_icon_path(&icon_path);
        let view = cx.new(|cx| FinanceView::new(caption_icon, project_root, dark, window, cx));
        crate::ai_screenshot_fab::attach_finance(view.clone(), cx);
        view
    });
    cx.spawn(async move |cx| {
        let (handle, _view) = open.await.map_err(|err| anyhow::anyhow!("{err:#}"))?;
        let _ = cx.update(|_cx| {
            let _ = hsk_win::clear_gpui_window_topmost(WINDOW_TITLE);
        });
        Ok(handle)
    })
}

fn group_points(daily: Vec<(String, f64)>, period: usize) -> Vec<(String, f64)> {
    group_points_with(daily, period, true)
}

fn group_points_last(daily: Vec<(String, f64)>, period: usize) -> Vec<(String, f64)> {
    group_points_with(daily, period, false)
}

fn group_points_with(daily: Vec<(String, f64)>, period: usize, sum: bool) -> Vec<(String, f64)> {
    if period == 0 {
        return daily;
    }
    let mut out: Vec<(String, f64)> = Vec::new();
    for (date, value) in daily {
        let key = if period == 2 {
            date.get(..4).unwrap_or(&date).to_string()
        } else {
            date.get(..7).unwrap_or(&date).to_string()
        };
        if let Some(last) = out.last_mut() {
            if last.0 == key {
                if sum {
                    last.1 += value;
                } else {
                    last.1 = value;
                }
                continue;
            }
        }
        out.push((key, value));
    }
    out
}

/// Stacked expense amounts per chart period, as Python `compute_period_expense_share_stacks`.
///
/// `rows` are `(category, yyyy-MM-dd, amount)`. Returns period labels and, per
/// category, one amount per period. Categories go largest first; past
/// [`SHARE_MAX_CATEGORIES`] the smallest fold into `Other`.
fn expense_share_stacks(
    rows: &[(String, String, f64)],
    period: usize,
) -> (Vec<String>, Vec<(String, Vec<f64>)>) {
    let key_of = |date: &str| match period {
        0 => date.to_string(),
        2 => date.get(..4).unwrap_or(date).to_string(),
        _ => date.get(..7).unwrap_or(date).to_string(),
    };
    let mut labels: Vec<String> = rows.iter().map(|(_, date, _)| key_of(date)).collect();
    labels.sort();
    labels.dedup();
    if labels.is_empty() {
        return (labels, Vec::new());
    }
    let mut totals: HashMap<&str, f64> = HashMap::new();
    for (name, _, amount) in rows {
        *totals.entry(name.as_str()).or_default() += amount;
    }
    let mut ranked: Vec<&str> = totals
        .iter()
        .filter(|(_, total)| **total > 0.0)
        .map(|(name, _)| *name)
        .collect();
    ranked.sort_by(|a, b| totals[b].total_cmp(&totals[a]).then_with(|| a.cmp(b)));
    let (kept, folded): (Vec<&str>, Vec<&str>) = if ranked.len() > SHARE_MAX_CATEGORIES {
        (
            ranked[..SHARE_MAX_CATEGORIES - 1].to_vec(),
            ranked[SHARE_MAX_CATEGORIES - 1..].to_vec(),
        )
    } else {
        (ranked, Vec::new())
    };
    let mut stacks: Vec<(String, Vec<f64>)> = kept
        .iter()
        .map(|name| (name.to_string(), vec![0.0; labels.len()]))
        .collect();
    if !folded.is_empty() {
        stacks.push(("Other".into(), vec![0.0; labels.len()]));
    }
    for (name, date, amount) in rows {
        let Ok(slot) = labels.binary_search(&key_of(date)) else {
            continue;
        };
        let target = kept
            .iter()
            .position(|kept_name| kept_name == name)
            .or_else(|| folded.contains(&name.as_str()).then_some(kept.len()));
        if let Some(index) = target {
            stacks[index].1[slot] += amount;
        }
    }
    (labels, stacks)
}

/// One centered line of small chart text inside `width`, clipped by the window.
fn paint_chart_text(
    window: &mut Window,
    cx: &mut App,
    text: &str,
    x: f32,
    y: f32,
    width: f32,
    color: Hsla,
) {
    let run = TextRun {
        len: text.len(),
        font: window.text_style().font(),
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window
        .text_system()
        .shape_line(text.to_string().into(), px(10.), &[run], None);
    let text_width = px_f32(line.width);
    let origin = point(px(x + ((width - text_width) / 2.0).max(0.0)), px(y));
    let _ = line.paint(origin, px(13.), gpui_kit::TextAlign::Left, None, window, cx);
}

fn category_has_token(name: &str, token: &str) -> bool {
    name.chars()
        .map(|ch| if ch.is_alphanumeric() { ch } else { ' ' })
        .collect::<String>()
        .to_lowercase()
        .split_whitespace()
        .any(|part| part == token)
}

fn expense_summary_sort_key(name: &str) -> u8 {
    if category_has_token(name, "cafe") {
        0
    } else if category_has_token(name, "food") {
        1
    } else {
        2
    }
}

fn chart_plot_rect(bounds: Bounds<Pixels>) -> (f32, f32, f32, f32) {
    let left = px_f32(bounds.origin.x) + 48.0;
    let top = px_f32(bounds.origin.y) + 16.0;
    let right = px_f32(bounds.origin.x) + px_f32(bounds.size.width) - 16.0;
    let bottom = px_f32(bounds.origin.y) + px_f32(bounds.size.height) - 28.0;
    (left, top, right, bottom)
}

fn y_to_px(value: f64, y_min: f64, y_max: f64, top: f32, bottom: f32) -> f32 {
    let t = ((value - y_min) / (y_max - y_min)).clamp(0.0, 1.0) as f32;
    bottom - t * (bottom - top)
}

fn paint_axes(window: &mut Window, bounds: Bounds<Pixels>, y_min: f64, y_max: f64, color: Hsla) {
    let (left, top, right, bottom) = chart_plot_rect(bounds);
    let mut builder = PathBuilder::stroke(px(1.));
    builder.move_to(point(px(left), px(top)));
    builder.line_to(point(px(left), px(bottom)));
    builder.line_to(point(px(right), px(bottom)));
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
    for i in 0..=4 {
        let value = y_min + (y_max - y_min) * (i as f64 / 4.0);
        let y = y_to_px(value, y_min, y_max, top, bottom);
        let mut grid = PathBuilder::stroke(px(1.));
        grid.move_to(point(px(left), px(y)));
        grid.line_to(point(px(right), px(y)));
        if let Ok(path) = grid.build() {
            window.paint_path(path, color);
        }
    }
}

fn paint_polyline(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    points: &[(String, f64)],
    y_min: f64,
    y_max: f64,
    by_day: bool,
    color: Hsla,
) {
    if points.is_empty() {
        return;
    }
    let (left, top, right, bottom) = chart_plot_rect(bounds);
    let n = points.len().max(1) as f32;
    let mut builder = PathBuilder::stroke(px(1.8));
    for (i, (label, value)) in points.iter().enumerate() {
        let x = if by_day {
            let day = label
                .parse::<f32>()
                .unwrap_or((i as f32) + 1.0)
                .clamp(1.0, 31.0);
            left + (right - left) * ((day - 1.0) / 30.0)
        } else if points.len() == 1 {
            (left + right) / 2.0
        } else {
            left + (right - left) * (i as f32 / (n - 1.0))
        };
        let y = y_to_px(*value, y_min, y_max, top, bottom);
        if i == 0 {
            builder.move_to(point(px(x), px(y)));
        } else {
            builder.line_to(point(px(x), px(y)));
        }
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

fn chart_axis_labels(
    points: &[(String, f64)],
    y_min: f64,
    y_max: f64,
    muted: Hsla,
) -> impl IntoElement {
    let mut labels = div().absolute().inset_0();
    for i in 0..=4 {
        let value = y_min + (y_max - y_min) * (i as f64 / 4.0);
        let top_pct = 1.0 - (i as f32 / 4.0);
        labels = labels.child(
            div()
                .absolute()
                .left(px(4.))
                .top(relative(top_pct * 0.82 + 0.04))
                .text_xs()
                .text_color(muted)
                .child(format!("{value:.0}")),
        );
    }
    if !points.is_empty() {
        let step = (points.len() / 8).max(1);
        for (i, (date, _)) in points.iter().enumerate() {
            if i % step != 0 && i + 1 != points.len() {
                continue;
            }
            let x_pct = if points.len() == 1 {
                0.5
            } else {
                i as f32 / (points.len() - 1) as f32
            };
            labels = labels.child(
                div()
                    .absolute()
                    .left(relative(0.08 + x_pct * 0.86))
                    .bottom(px(4.))
                    .text_xs()
                    .text_color(muted)
                    .child(date.clone()),
            );
        }
    }
    labels
}

// Keep unused import warnings down if helpers stay for later table edits.
#[allow(dead_code)]
fn _minor_round(amount: f64, subdivision: i64) -> i64 {
    major_to_minor(amount, subdivision)
}
