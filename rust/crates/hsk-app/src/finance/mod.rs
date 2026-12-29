//! GPUI Finance tracker — Python `apps/finance` parity, using gallery Fluent components.

mod accounts;
pub(crate) mod catalog;
mod charts;
mod check;
mod db;
mod entry;
pub(crate) mod format;
pub(crate) mod forms;
mod fx;
pub(crate) mod grid;
mod icons;
pub(crate) mod plot;
mod purchases;
mod rates;
mod reports;
mod series;
mod suggest;
mod table;
mod tags;

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

pub(crate) use crate::caption_chrome::{hexa, px_f32};

use db::{
    resolve_finance_db_path, AccountRow, Category, Currency, ExchangeRow, FinanceDb, RateRow,
    TransactionRow,
};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::ElementExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{SelectEvent, SelectState};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{Icon, IndexPath, Sizable as _, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use icons::resolve_category_lucide;

use crate::identity_menu::{div, h_flex, v_flex, IdentityDiv};
use crate::soft_calendar::{CivilDate, SoftCalendarModel, WEEKDAYS};

pub const WINDOW_TITLE: &str = "Finance Tracker";
pub(crate) const MONTHS_FULL: [&str; 12] = [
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

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum DateTarget {
    Entry,
    FilterFrom,
    FilterTo,
    Exchange,
    RatesFrom,
    RatesTo,
    RateUpdate,
    RateChartFrom,
    RateChartTo,
    ChartFrom,
    ChartTo,
}

#[derive(Clone, Copy)]
pub(crate) struct Palette {
    pub(crate) window_bg: Hsla,
    pub(crate) titlebar_bg: Hsla,
    pub(crate) tile_bg: Hsla,
    pub(crate) border: Hsla,
    pub(crate) text: Hsla,
    pub(crate) text_secondary: Hsla,
    pub(crate) accent: Hsla,
    pub(crate) selection: Hsla,
    pub(crate) hover: Hsla,
    pub(crate) success: Hsla,
    pub(crate) danger: Hsla,
    pub(crate) is_dark: bool,
}

impl Palette {
    pub(crate) fn dark(&self) -> bool {
        self.is_dark
    }

    pub(crate) fn from_dark(dark: bool) -> Self {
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
                is_dark: dark,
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
                success: hexa(0x2E7D32, 1.0),
                danger: hexa(0xCC_58_4C, 1.0),
                is_dark: dark,
            }
        }
    }
}

fn category_label(category: &Category) -> String {
    let mut label = category.name.clone();
    if category.category_type == 1 {
        label.push_str(" (Income)");
    }
    let local = category.name_local.trim();
    if !local.is_empty() {
        label.push_str(&format!(" ({local})"));
    }
    label
}

fn category_icon_name(category: &Category) -> &'static str {
    resolve_category_lucide(&category.icon, &category.icon_lucide)
}

pub(crate) type TextSelect = Entity<SelectState<SearchableVec<String>>>;

pub(crate) struct FinanceView {
    caption_icon: PathBuf,
    project_root: PathBuf,
    dark: bool,
    presentation_mode: bool,
    page: Page,
    db: Option<FinanceDb>,
    /// Journal for charts, reports, and exchange losses; `None` after a change.
    ledger: Option<Rc<series::Ledger>>,
    status: String,
    currencies: Vec<Currency>,
    categories: Vec<Category>,
    expense_categories: Vec<Category>,
    income_categories: Vec<Category>,
    default_code: String,
    default_id: i64,
    default_symbol: String,
    /// The lists of the selects changed; they are filled again on the next frame.
    selects_stale: bool,

    // Transactions
    transactions: Vec<TransactionRow>,
    tx_items: Vec<table::TxItem>,
    tx_list: ListState,
    tx_autoload: Cell<bool>,
    tx_limit: i64,
    tx_has_more: bool,
    tx_filtered: bool,
    tx_hidden: Vec<table::TxCol>,
    show_all: bool,
    initial_count: i64,
    load_more: i64,
    selected_tx: HashSet<i64>,
    tx_anchor: Option<i64>,
    cell_edit: Option<(i64, table::TxCol)>,
    cell_input: Entity<InputState>,
    filter_open: bool,
    use_date_filter: bool,
    search_input: Entity<InputState>,
    filter_from: Entity<InputState>,
    filter_to: Entity<InputState>,
    filter_type: TextSelect,
    filter_category: TextSelect,
    filter_currency: TextSelect,
    today_expense: f64,
    yesterday_expense: f64,
    total_income: f64,
    total_expense: f64,

    // New transaction
    selected_category: Option<String>,
    pinned_category: Option<String>,
    category_hints: Vec<String>,
    category_history: Vec<(String, String, i64)>,
    description_hints: Vec<String>,
    description_pool: Vec<String>,
    /// Description that was chosen or copied, so it needs no hints.
    picked_description: String,
    tag_hints: Vec<String>,
    tag_pool: Vec<String>,
    /// Date for the form that arrived without a window.
    pending_date: Option<String>,
    translate_timer: Option<Task<()>>,
    description_input: Entity<InputState>,
    amount_input: Entity<InputState>,
    date_input: Entity<InputState>,
    tag_input: Entity<InputState>,
    currency_select: TextSelect,
    entry_scroll: ScrollHandle,
    categories_scroll: ScrollHandle,

    // Accounts and exchanges
    accounts: Vec<AccountRow>,
    account_total: f64,
    account_details: String,
    selected_account: Option<i64>,
    accounts_scroll: ScrollHandle,
    exchanges: Vec<ExchangeRow>,
    /// Loss on the date of the exchange and at the rate of today, by exchange id.
    exchange_losses: HashMap<i64, (f64, f64)>,
    selected_exchange: Option<i64>,
    exchanges_scroll: ScrollHandle,
    exchange_from: TextSelect,
    exchange_to: TextSelect,
    exchange_from_amount: Entity<InputState>,
    exchange_to_amount: Entity<InputState>,
    exchange_rate: Entity<InputState>,
    exchange_fee: Entity<InputState>,
    exchange_desc: Entity<InputState>,
    exchange_date: Entity<InputState>,

    // Exchange rates
    rate_view: rates::RateState,
    rates: Vec<RateRow>,
    rates_note: String,
    rates_limit: i64,
    rates_has_more: bool,
    rates_autoload: Cell<bool>,
    rates_scroll: ScrollHandle,
    selected_rate: Option<i64>,
    rates_currency: TextSelect,
    rates_from: Entity<InputState>,
    rates_to: Entity<InputState>,
    rate_days: Entity<InputState>,
    rate_update_date: Entity<InputState>,
    rate_update_value: Entity<InputState>,
    rate_chart_from: Entity<InputState>,
    rate_chart_to: Entity<InputState>,

    // Charts and reports
    charts: charts::ChartState,
    chart_categories: HashSet<String>,
    chart_categories_ready: bool,
    chart_categories_scroll: ScrollHandle,
    chart_from: Entity<InputState>,
    chart_to: Entity<InputState>,
    compare_input: Entity<InputState>,
    chart_period_select: TextSelect,
    /// Point under the pointer: plot, line, and point.
    plot_hover: Option<(usize, usize, usize)>,
    reports: reports::ReportState,

    // Layout
    date_popup: Option<DateTarget>,
    date_bounds: HashMap<DateTarget, Bounds<Pixels>>,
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

fn text_field(
    value: impl Into<SharedString>,
    hint: &'static str,
    window: &mut Window,
    cx: &mut Context<FinanceView>,
) -> Entity<InputState> {
    let value = value.into();
    cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder(hint)
            .default_value(value)
    })
}

/// Step, limit, and decimals of a number field.
#[derive(Clone, Copy)]
pub(crate) struct Spin {
    step: f64,
    min: f64,
    decimals: usize,
}

impl Spin {
    pub(crate) fn new(step: f64, decimals: usize) -> Self {
        Self {
            step,
            min: 0.,
            decimals,
        }
    }

    pub(crate) fn min(self, min: f64) -> Self {
        Self { min, ..self }
    }

    fn apply(self, input: &Entity<InputState>, up: bool, window: &mut Window, cx: &mut App) {
        let current = format::parse_amount(&input.read(cx).value()).unwrap_or(0.);
        let step = if up { self.step } else { -self.step };
        let next = (current + step).max(self.min);
        input.update(cx, |state, cx| {
            state.set_value(format!("{next:.*}", self.decimals), window, cx);
            cx.emit(InputEvent::Change);
        });
    }
}

/// Number field as Python `CompactDoubleSpinBox`: arrows over the right edge, so the
/// text keeps its room. The up and down keys step too.
pub(crate) fn spin_field(
    id: &'static str,
    input: &Entity<InputState>,
    spin: Spin,
    p: &Palette,
    cx: &App,
) -> impl IntoElement {
    let arrow = |up: bool, icon: LucideIcon| {
        let input = input.clone();
        div()
            .id(up as usize)
            .w(px(16.))
            .h(px(14.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, window, cx| spin.apply(&input, up, window, cx))
            .child(
                Icon::new(icon)
                    .with_size(px(10.))
                    .text_color(p.text_secondary),
            )
    };
    let target = input.clone();
    div()
        .id(id)
        .relative()
        .w_full()
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let up = match event.keystroke.key.as_str() {
                "up" => true,
                "down" => false,
                _ => return,
            };
            spin.apply(&target, up, window, cx);
            cx.stop_propagation();
        })
        .child(
            Input::new(input)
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
                .child(arrow(true, LucideIcon::ChevronUp))
                .child(arrow(false, LucideIcon::ChevronDown)),
        )
}

fn text_select(
    items: &[&str],
    index: usize,
    window: &mut Window,
    cx: &mut Context<FinanceView>,
) -> TextSelect {
    let items: Vec<String> = items.iter().map(ToString::to_string).collect();
    cx.new(|cx| {
        let index = Some(IndexPath::new(index));
        SelectState::new(SearchableVec::new(items), index, window, cx)
    })
}

/// Narrower captions have the short title, so that all tabs stay visible.
const FULL_TITLE_W: f32 = 1160.;

impl FinanceView {
    fn new(
        caption_icon: PathBuf,
        project_root: PathBuf,
        dark: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mode = if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        Theme::change(mode, Some(window), cx);
        window.on_window_should_close(cx, |_window, cx| {
            hsk_win::hide_gpui_window(WINDOW_TITLE);
            crate::ai_screenshot_fab::hide_app(cx, crate::ai_screenshot_fab::FabApp::Finance);
            false
        });
        crate::window_placement::place_opened_app_window(WINDOW_TITLE);
        crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        window.defer(cx, |window, _| {
            crate::window_placement::place_opened_app_window(WINDOW_TITLE);
            crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        });
        crate::fonts::apply_ui_font(cx);

        let day = CivilDate::today();
        let today = day.format();
        let month_ago = day.add_months(-1).format();
        let two_years_ago = day.add_months(-24).format();

        let config = crate::config::load_app_config(&project_root);
        let tx_limit = config.as_ref().map_or(1000, crate::config::initial_count);
        let load_more = config.as_ref().map_or(500, crate::config::load_more_count);
        let db_path = resolve_finance_db_path(&project_root);
        let (db, status) = match FinanceDb::open(db_path, &project_root) {
            Ok(db) => {
                let status = format!("Opened {}", db.path.display());
                (Some(db), status)
            }
            Err(err) => (None, format!("Database: {err:#}")),
        };
        let sizes =
            |key: &str, default: &[f32]| crate::splitter::load_sizes(&project_root, key, default);
        let tx_sizes = sizes(
            "finance_transactions_splitter_sizes_v2",
            &[320., 290., 958.],
        );

        let mut view = Self {
            dark,
            presentation_mode: false,
            page: Page::Transactions,
            db,
            ledger: None,
            status,
            currencies: Vec::new(),
            categories: Vec::new(),
            expense_categories: Vec::new(),
            income_categories: Vec::new(),
            default_code: "RUB".into(),
            default_id: 1,
            default_symbol: "₽".into(),
            selects_stale: false,

            transactions: Vec::new(),
            tx_items: Vec::new(),
            tx_list: crate::table_list::new_state(),
            tx_autoload: Cell::new(false),
            tx_limit,
            tx_has_more: false,
            tx_filtered: false,
            tx_hidden: table::load_hidden_columns(&project_root),
            show_all: false,
            initial_count: tx_limit,
            load_more,
            selected_tx: HashSet::new(),
            tx_anchor: None,
            cell_edit: None,
            cell_input: text_field("", "", window, cx),
            filter_open: false,
            use_date_filter: false,
            search_input: text_field("", "Search by description…", window, cx),
            filter_from: text_field(month_ago.clone(), "", window, cx),
            filter_to: text_field(today.clone(), "", window, cx),
            filter_type: text_select(&["All types", "Expense", "Income"], 0, window, cx),
            filter_category: text_select(&["All categories"], 0, window, cx),
            filter_currency: text_select(&["All currencies"], 0, window, cx),
            today_expense: 0.,
            yesterday_expense: 0.,
            total_income: 0.,
            total_expense: 0.,

            selected_category: None,
            pinned_category: None,
            category_hints: Vec::new(),
            category_history: Vec::new(),
            description_hints: Vec::new(),
            description_pool: Vec::new(),
            picked_description: String::new(),
            tag_hints: Vec::new(),
            tag_pool: Vec::new(),
            pending_date: None,
            translate_timer: None,
            description_input: text_field("", "What did you buy?", window, cx),
            amount_input: text_field("100.00", "", window, cx),
            date_input: text_field(today.clone(), "", window, cx),
            tag_input: text_field("", "Optional, comma-separated", window, cx),
            currency_select: text_select(&[], 0, window, cx),
            entry_scroll: ScrollHandle::new(),
            categories_scroll: ScrollHandle::new(),

            accounts: Vec::new(),
            account_total: 0.,
            account_details: String::new(),
            selected_account: None,
            accounts_scroll: ScrollHandle::new(),
            exchanges: Vec::new(),
            exchange_losses: HashMap::new(),
            selected_exchange: None,
            exchanges_scroll: ScrollHandle::new(),
            exchange_from: text_select(&[], 0, window, cx),
            exchange_to: text_select(&[], 0, window, cx),
            exchange_from_amount: text_field("100.00", "", window, cx),
            exchange_to_amount: text_field("73.50", "", window, cx),
            exchange_rate: text_field("73.5000", "", window, cx),
            exchange_fee: text_field("0.00", "", window, cx),
            exchange_desc: text_field("", "Exchange description (optional)", window, cx),
            exchange_date: text_field(today.clone(), "", window, cx),

            rate_view: rates::RateState::new(window, cx),
            rates: Vec::new(),
            rates_note: String::new(),
            rates_limit: tx_limit,
            rates_has_more: false,
            rates_autoload: Cell::new(false),
            rates_scroll: ScrollHandle::new(),
            selected_rate: None,
            rates_currency: text_select(&[], 0, window, cx),
            rates_from: text_field(today.clone(), "", window, cx),
            rates_to: text_field(today.clone(), "", window, cx),
            rate_days: text_field("1", "", window, cx),
            rate_update_date: text_field(today.clone(), "", window, cx),
            rate_update_value: text_field("1.000000", "", window, cx),
            rate_chart_from: text_field(today.clone(), "", window, cx),
            rate_chart_to: text_field(today.clone(), "", window, cx),

            charts: charts::ChartState::new(window, cx),
            chart_categories: HashSet::new(),
            chart_categories_ready: false,
            chart_categories_scroll: ScrollHandle::new(),
            chart_from: text_field(two_years_ago, "", window, cx),
            chart_to: text_field(today, "", window, cx),
            compare_input: text_field("3", "", window, cx),
            chart_period_select: text_select(&["Days", "Months", "Years"], 1, window, cx),
            plot_hover: None,
            reports: reports::ReportState::new(),

            date_popup: None,
            date_bounds: HashMap::new(),
            cal: SoftCalendarModel::today(),
            tx_form_w: tx_sizes[0],
            tx_cat_w: tx_sizes[1],
            tx_saved: [tx_sizes[0], tx_sizes[1], tx_sizes[2]],
            tx_splitter_user_moved: false,
            accounts_w: sizes("finance_accounts_splitter_sizes_v1", &[300., 1268.])[0],
            exchange_w: sizes("finance_exchange_splitter_sizes_v2", &[460., 1108.])[0],
            rates_w: sizes("finance_rates_splitter_sizes_v2", &[460., 1108.])[0],
            charts_w: sizes("finance_charts_splitter_sizes_v3", &[460., 1108.])[0],
            reports_w: sizes("finance_reports_splitter_sizes_v1", &[300., 1268.])[0],
            split_drag: None,
            _f1_help: crate::app_menu::bind_f1_shortcuts(
                cx,
                window,
                "Finance tracker",
                crate::app_menu::tracker_shortcuts(&[
                    (
                        "Receipt",
                        "Ctrl+V",
                        "Paste clipboard image into Add with AI when no form field is focused",
                    ),
                    ("Transactions", "↑ ↓", "Move among transactions"),
                    ("Transactions", "Enter", "Edit the selected transaction"),
                ]),
                |this: &Self| this.dark,
            ),
            _keys: {
                let handle = window.window_handle();
                cx.observe_keystrokes(move |this, event, window, cx| {
                    if window.window_handle() == handle {
                        this.on_key(&event.keystroke, window, cx);
                    }
                })
            },
            caption_icon,
            project_root,
        };
        view.watch_entry_fields(window, cx);
        view.watch_filter(window, cx);
        view.watch_chart_fields(window, cx);
        view.fill_rate_dates(window, cx);
        view.reload_all(window, cx);
        view.start_startup_rates(cx);
        view
    }

    fn on_key(&mut self, keystroke: &Keystroke, window: &mut Window, cx: &mut Context<Self>) {
        let mods = &keystroke.modifiers;
        let ctrl = mods.control && !mods.alt && !mods.shift;
        match keystroke.key.as_str() {
            "escape" if self.date_popup.is_some() => {
                self.date_popup = None;
                cx.notify();
            }
            "escape" if self.cell_edit.is_some() => {
                self.cell_edit = None;
                cx.notify();
            }
            "c" if ctrl && !self.any_form_input_focused(window, cx) => self.copy_selected_tx(cx),
            "v" if ctrl && !self.any_form_input_focused(window, cx) => self.paste_receipt(cx),
            "up" | "down" | "enter"
                if self.page == Page::Transactions
                    && self.cell_edit.is_none()
                    && !self.any_form_input_focused(window, cx)
                    && !keystroke.modifiers.modified() =>
            {
                match keystroke.key.as_str() {
                    "up" => self.move_tx_selection(-1, window, cx),
                    "down" => self.move_tx_selection(1, window, cx),
                    "enter" => self.open_selected_tx(window, cx),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// Call `change` when the user picks something in `select`.
    fn on_select(
        select: &TextSelect,
        window: &mut Window,
        cx: &mut Context<Self>,
        change: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        cx.subscribe_in(
            select,
            window,
            move |this, _, _: &SelectEvent<SearchableVec<String>>, window, cx| {
                change(this, window, cx);
            },
        )
        .detach();
    }

    fn watch_chart_fields(&self, window: &mut Window, cx: &mut Context<Self>) {
        for input in [&self.compare_input, &self.chart_from, &self.chart_to] {
            cx.subscribe(input, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.reload_chart(cx);
                }
            })
            .detach();
        }
        Self::on_select(&self.chart_period_select, window, cx, |this, _, cx| {
            this.reload_chart(cx);
        });
        Self::on_select(&self.rates_currency, window, cx, |this, _, cx| {
            this.reload_rates_with(cx, true);
        });
        for input in [&self.rates_from, &self.rates_to] {
            cx.subscribe(input, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.reload_rates_with(cx, true);
                }
            })
            .detach();
        }
        for input in [&self.rate_chart_from, &self.rate_chart_to] {
            cx.subscribe(input, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.reload_rate_chart(cx);
                }
            })
            .detach();
        }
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

    fn select_text(select: &TextSelect, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let text = text.to_string();
        select.update(cx, |state, cx| {
            state.set_selected_value(&text, window, cx);
        });
    }

    /// Replace the items of a select and keep the chosen one when it is still there.
    fn fill_select(
        select: &TextSelect,
        items: Vec<String>,
        fallback: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let current = Self::selected_text(select, cx);
        let index = items.iter().position(|item| *item == current);
        let index = IndexPath::new(index.unwrap_or(fallback));
        select.update(cx, |state, cx| {
            state.set_items(SearchableVec::new(items), window, cx);
            state.set_selected_index(Some(index), window, cx);
        });
    }

    fn set_page(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        self.date_popup = None;
        self.plot_hover = None;
        match page {
            Page::Rates => self.reload_rate_chart(cx),
            Page::Charts => self.reload_chart(cx),
            Page::Reports => self.reload_report(),
            _ => {}
        }
        cx.notify();
    }

    /// Categories and currencies. The selects are filled on the next frame.
    fn reload_catalogs(&mut self) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        if let Ok((code, id, symbol)) = db.default_currency() {
            self.default_code = code;
            self.default_id = id;
            self.default_symbol = symbol;
        }
        self.currencies = db.currencies().unwrap_or_default();
        self.categories = db.categories().unwrap_or_default();
        self.expense_categories = db.categories_by_type(0).unwrap_or_default();
        self.income_categories = db.categories_by_type(1).unwrap_or_default();
        // Expense categories are checked at first; later the choice of the user stays.
        if !self.chart_categories_ready && !self.expense_categories.is_empty() {
            self.chart_categories_ready = true;
            self.chart_categories = self
                .expense_categories
                .iter()
                .map(|category| category.name.clone())
                .collect();
        }
        let known = |name: &String| self.categories.iter().any(|row| row.name == *name);
        self.selected_category = self.selected_category.take().filter(known);
        self.pinned_category = self.pinned_category.take().filter(known);
        self.ledger = None;
        self.reload_hint_pools();
        self.selects_stale = true;
    }

    fn refresh_selects(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.selects_stale = false;
        let codes: Vec<String> = self.currencies.iter().map(|row| row.code.clone()).collect();
        let index = |code: &str| codes.iter().position(|item| item == code).unwrap_or(0);
        let (default, usd) = (index(&self.default_code), index("USD"));
        for (select, fallback) in [
            (&self.currency_select, default),
            (&self.exchange_from, default),
            (&self.exchange_to, usd),
        ] {
            Self::fill_select(select, codes.clone(), fallback, window, cx);
        }
        let mut categories = vec!["All categories".to_string()];
        categories.extend(self.categories.iter().map(|row| row.name.clone()));
        Self::fill_select(&self.filter_category, categories, 0, window, cx);
        let mut currencies = vec!["All currencies".to_string()];
        currencies.extend(
            self.currencies
                .iter()
                .map(|row| format!("{} {}", row.symbol, row.code)),
        );
        Self::fill_select(&self.filter_currency, currencies, 0, window, cx);
        self.reload_rate_currencies(window, cx);
        self.reload_heat_periods(window, cx);
    }

    fn reload_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reload_catalogs();
        self.refresh_selects(window, cx);
        self.reload_transactions(cx);
        self.reload_summaries();
        self.reload_accounts();
        self.reload_exchanges();
        self.reload_rates(cx);
        self.sync_rate_value(window, cx);
        self.reload_chart(cx);
        self.reload_report();
        cx.notify();
    }

    /// Everything that depends on transactions, after they changed.
    fn after_transactions_change(&mut self, cx: &mut Context<Self>) {
        self.ledger = None;
        self.reload_hint_pools();
        self.reload_transactions(cx);
        self.reload_summaries();
        self.reload_chart(cx);
        self.reload_report();
        cx.notify();
    }

    fn reload_summaries(&mut self) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let today = CivilDate::today();
        let flow = |from: Option<&str>| {
            db.income_vs_expenses(self.default_id, from, from)
                .unwrap_or_default()
        };
        let expense = |day: CivilDate| flow(Some(&day.format())).1;
        let (today_expense, yesterday_expense) = (expense(today), expense(today.add_days(-1)));
        let (income, expenses) = flow(None);
        self.today_expense = today_expense;
        self.yesterday_expense = yesterday_expense;
        self.total_income = income;
        self.total_expense = expenses;
    }

    fn request_rates_autoload(&self, window: &Window, cx: &mut Context<Self>) {
        if !self.rates_has_more
            || self.rates_autoload.get()
            || !crate::table_list::pane_near_bottom(&self.rates_scroll)
        {
            return;
        }
        self.rates_autoload.set(true);
        cx.defer_in(window, |this, _, cx| {
            this.rates_autoload.set(false);
            if crate::table_list::pane_near_bottom(&this.rates_scroll) {
                this.rates_limit += this.load_more;
                this.reload_rates_with(cx, false);
            }
        });
    }

    fn any_form_input_focused(&self, window: &Window, cx: &App) -> bool {
        [
            &self.description_input,
            &self.amount_input,
            &self.date_input,
            &self.tag_input,
            &self.cell_input,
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
            &self.rate_chart_from,
            &self.rate_chart_to,
            &self.chart_from,
            &self.chart_to,
            &self.compare_input,
        ]
        .into_iter()
        .any(|input| input.read(cx).focus_handle(cx).is_focused(window))
    }

    fn date_input(&self, target: DateTarget) -> &Entity<InputState> {
        match target {
            DateTarget::Entry => &self.date_input,
            DateTarget::FilterFrom => &self.filter_from,
            DateTarget::FilterTo => &self.filter_to,
            DateTarget::Exchange => &self.exchange_date,
            DateTarget::RatesFrom => &self.rates_from,
            DateTarget::RatesTo => &self.rates_to,
            DateTarget::RateUpdate => &self.rate_update_date,
            DateTarget::RateChartFrom => &self.rate_chart_from,
            DateTarget::RateChartTo => &self.rate_chart_to,
            DateTarget::ChartFrom => &self.chart_from,
            DateTarget::ChartTo => &self.chart_to,
        }
    }

    fn toggle_date_popup(&mut self, target: DateTarget, cx: &mut Context<Self>) {
        if self.date_popup == Some(target) {
            self.date_popup = None;
        } else {
            let date = CivilDate::parse(self.date_input(target).read(cx).value().trim());
            self.cal = SoftCalendarModel::from_date(date.unwrap_or_else(CivilDate::today));
            self.date_popup = Some(target);
        }
        cx.notify();
    }

    fn apply_calendar_date(
        &mut self,
        date: CivilDate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(target) = self.date_popup.take() else {
            return;
        };
        self.date_input(target).clone().update(cx, |input, cx| {
            input.set_value(date.format(), window, cx);
        });
        match target {
            DateTarget::Entry | DateTarget::Exchange => {}
            DateTarget::FilterFrom | DateTarget::FilterTo => self.apply_filter(cx),
            DateTarget::RatesFrom | DateTarget::RatesTo => self.reload_rates_with(cx, true),
            DateTarget::RateUpdate => self.sync_rate_value(window, cx),
            DateTarget::RateChartFrom | DateTarget::RateChartTo => self.reload_rate_chart(cx),
            DateTarget::ChartFrom | DateTarget::ChartTo => self.reload_chart(cx),
        }
        cx.notify();
    }

    fn group(title: &'static str, p: &Palette, body: impl IntoElement) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap_2()
            .when(!title.is_empty(), |el| {
                el.child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(title),
                )
            })
            .child(body)
    }

    /// Row of panes that can be resized with splitter handles.
    fn pane_frame(&self, id: &'static str, cx: &mut Context<Self>) -> Stateful<IdentityDiv> {
        h_flex()
            .id(id)
            .size_full()
            .p_2()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.end_split(window, cx)),
            )
    }

    /// Left pane of a fixed width, a splitter handle, and the rest.
    #[allow(clippy::too_many_arguments)]
    fn panes(
        &self,
        id: &'static str,
        key: u8,
        width: f32,
        left: impl IntoElement,
        right: impl IntoElement,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let handle = crate::splitter::handle(
            id,
            p.accent,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                let x = crate::splitter::down_x(event);
                crate::splitter::begin(&mut this.split_drag, key, 0, width, x);
                cx.notify();
            }),
        );
        self.pane_frame(id, cx)
            .child(div().w(px(width)).flex_shrink_0().h_full().child(left))
            .child(handle)
            .child(div().flex_1().min_w_0().h_full().child(right))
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
        let button = |suffix: &str, icon: LucideIcon, size: f32, color: Hsla| {
            div()
                .id(format!("{id}-{suffix}"))
                .cursor_pointer()
                .tooltip(crate::tooltip::hover("Open calendar"))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_date_popup(target, cx)))
                .child(Icon::new(icon).with_size(px(size)).text_color(color))
        };
        let calendar = button("cal", LucideIcon::Calendar, 14., p.accent);
        let chevron = button("chevron", LucideIcon::ChevronDown, 12., p.text_secondary);
        div()
            .id(id)
            .relative()
            .w_full()
            .on_prepaint(move |bounds, _, cx| {
                entity.update(cx, |this, _| {
                    this.date_bounds.insert(target, bounds);
                });
            })
            .child(crate::field_chrome::wrap_fill_plain(
                state,
                window,
                cx,
                Input::new(state).w_full().prefix(calendar).suffix(chevron),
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
                        } else if content_w < FULL_TITLE_W {
                            "Finance Tracker"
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
                            this.set_page(Page::from_index(*index), cx);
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
            .bg(crate::caption_chrome::popup_fill(self.dark))
            .shadow_lg()
            .child(grid)
    }

    fn toggle_show_all(&mut self, cx: &mut Context<Self>) {
        self.show_all = !self.show_all;
        self.apply_filter(cx);
    }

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
        self.reopen_database(resolve_finance_db_path(&self.project_root), window, cx);
    }

    fn open_catalog_window(&mut self, kind: catalog::CatalogKind, cx: &mut Context<Self>) {
        let Some(path) = self.caption_db_path() else {
            return;
        };
        let view = cx.entity().downgrade();
        let root = self.project_root.clone();
        catalog::open_catalog(cx, self.dark, kind, path, root, move |cx| {
            let _ = view.update(cx, |this, cx| {
                this.reload_catalogs();
                this.after_transactions_change(cx);
            });
        });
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
                        |this, _, cx| {
                            this.open_catalog_window(catalog::CatalogKind::Categories, cx)
                        },
                    ))
                    .item(crate::app_menu::view_item(
                        "Currencies",
                        LucideIcon::ArrowLeftRight,
                        view.clone(),
                        |this, _, cx| {
                            this.open_catalog_window(catalog::CatalogKind::Currencies, cx)
                        },
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Add Account",
                        LucideIcon::Plus,
                        view.clone(),
                        |this, _, cx| {
                            this.set_page(Page::Accounts, cx);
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
                            this.set_page(Page::Accounts, cx);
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
                            this.set_page(Page::Exchange, cx);
                            this.delete_selected_exchange(cx);
                        },
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Standard Items",
                        LucideIcon::ClipboardList,
                        view.clone(),
                        |this, _, cx| {
                            this.open_catalog_window(catalog::CatalogKind::StandardItems, cx)
                        },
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
            cx.defer_in(window, |this, window, cx| {
                this.set_presentation_mode(true, window, cx);
            });
        }
        if self.selects_stale || self.pending_date.is_some() {
            cx.defer_in(window, |this, window, cx| {
                if this.selects_stale {
                    this.refresh_selects(window, cx);
                }
                if let Some(date) = this.pending_date.take() {
                    this.set_form_date(&date, 0, window, cx);
                }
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
        let popup = self
            .date_popup
            .and_then(|target| self.date_bounds.get(&target).copied());
        v_flex()
            .size_full()
            .bg(crate::caption_chrome::window_fill(self.dark, p.window_bg))
            .child(self.render_titlebar(window, cx))
            .child(div().flex_1().min_h_0().child(page))
            .child(self.render_status_bar(&p))
            .when_some(popup, |el, bounds| {
                el.child(self.render_date_popup(bounds, &p, cx))
            })
    }

    fn render_status_bar(&self, p: &Palette) -> impl IntoElement {
        let message = if self.rates_note.is_empty() {
            &self.status
        } else {
            &self.rates_note
        };
        h_flex()
            .w_full()
            .flex_shrink_0()
            .px_3()
            .py_1()
            .gap_4()
            .text_xs()
            .text_color(p.text_secondary)
            .child(div().flex_1().min_w_0().truncate().child(message.clone()))
            .when(self.page == Page::Transactions, |el| {
                el.child(self.list_status()).child(self.selection_status())
            })
    }

    fn render_date_popup(
        &self,
        bounds: Bounds<Pixels>,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let position = point(bounds.origin.x, bounds.bottom() + px(4.));
        let calendar = self.render_calendar(p, cx).into_any_element();
        deferred(
            anchored()
                .position(position)
                .snap_to_window_with_margin(px(8.))
                .child(
                    div()
                        .id("fin-date-popup")
                        .occlude()
                        .on_mouse_down_out(cx.listener(
                            move |this, event: &MouseDownEvent, _, cx| {
                                if !bounds.contains(&event.position) {
                                    this.date_popup = None;
                                    cx.notify();
                                }
                            },
                        ))
                        .child(calendar),
                ),
        )
        .with_priority(gpui_kit::base::POPUP_PRIORITY)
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
