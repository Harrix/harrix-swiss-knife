//! Charts tab: exercises, sets, and calories by periods and by days of the months.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::ElementExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::radio::Radio;
use gpui_kit::component::select::Select;

use super::chart_model::{
    by_period, compare_plot, cumulative, last_months, period_plot, same_months, LineText,
    MonthSpan, Period, BLUE, GREEN, ORANGE,
};
use super::goals::{Goal, GoalWords};
use super::media::{preview_slot_size, store_preview_slot};
use super::*;
use crate::field_chrome::field_fill;
use crate::finance::plot::{line_plot, message, LabelMode, LinePlot};
use crate::finance::{spin_field, Spin};

pub(super) const LABEL_MODES: [(LabelMode, &str); 3] = [
    (LabelMode::Auto, "Auto"),
    (LabelMode::All, "All"),
    (LabelMode::Off, "Off"),
];
const PREVIEW_H: f32 = 150.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ChartKind {
    Standard,
    Sets,
    Kcal,
    CompareLast,
    CompareSame,
}

impl ChartKind {
    const ALL: [(Self, &'static str); 5] = [
        (Self::Standard, "Standard"),
        (Self::Sets, "Sets"),
        (Self::Kcal, "Kcal"),
        (Self::CompareLast, "Compare last months"),
        (Self::CompareSame, "Compare same months"),
    ];

    pub fn uses_exercise(self) -> bool {
        !matches!(self, Self::Sets | Self::Kcal)
    }

    fn compares(self) -> bool {
        matches!(self, Self::CompareLast | Self::CompareSame)
    }
}

/// What is drawn on the page.
pub(super) enum ChartView {
    Message(String),
    Lines(Box<LinePlot>),
}

pub(super) struct ChartState {
    pub names: Vec<String>,
    pub exercise: Option<String>,
    /// Empty for all types.
    pub type_name: String,
    pub kind: ChartKind,
    labels: LabelMode,
    best: bool,
    view: ChartView,
    /// Goals under the chart: the bold line and the rest.
    note: (String, String),
    pub from: Entity<InputState>,
    pub to: Entity<InputState>,
    pub count: Entity<InputState>,
    period: TextSelect,
    month: TextSelect,
    list: ListState,
    types_scroll: ScrollHandle,
    slot: Cell<(f32, f32)>,
}

impl ChartState {
    pub fn new(window: &mut Window, cx: &mut Context<FitnessView>) -> Self {
        let today = CivilDate::today();
        Self {
            names: Vec::new(),
            exercise: None,
            type_name: String::new(),
            kind: ChartKind::CompareLast,
            labels: LabelMode::Auto,
            best: false,
            view: ChartView::Message(String::new()),
            note: Default::default(),
            // Empty until the first use: then it is the date of the first set.
            from: text_field("", "", window, cx),
            to: text_field(today.format(), "", window, cx),
            count: text_field("12", "", window, cx),
            period: text_select(&Period::NAMES, 1, window, cx),
            month: text_select(&MONTHS_FULL, today.month as usize - 1, window, cx),
            list: ListState::new(0, ListAlignment::Top, px(480.)).with_uniform_item_height(px(30.)),
            types_scroll: ScrollHandle::new(),
            slot: Cell::default(),
        }
    }
}

/// Dates of a range with the whole last day.
pub(super) fn range_with_time(from: CivilDate, to: CivilDate) -> (String, String) {
    (from.format(), format!("{}T23:59:59", to.format()))
}

impl FitnessView {
    pub(super) fn watch_charts(&self, window: &mut Window, cx: &mut Context<Self>) {
        for input in [&self.charts.from, &self.charts.to, &self.charts.count] {
            Self::on_input(input, cx, |this, cx| this.reload_chart(cx));
        }
        for select in [&self.charts.period, &self.charts.month] {
            Self::on_select(select, window, cx, |this, _, cx| this.reload_chart(cx));
        }
    }

    fn chart_range(&self, cx: &App) -> (CivilDate, CivilDate) {
        let to = input_date(&self.charts.to, cx).unwrap_or_else(CivilDate::today);
        let from = input_date(&self.charts.from, cx).or_else(|| self.first_set_date());
        (from.unwrap_or(to), to)
    }

    fn first_set_date(&self) -> Option<CivilDate> {
        let date = self.db.as_ref()?.earliest_process_date().ok()??;
        CivilDate::parse(date.get(..10).unwrap_or(&date))
    }

    pub(super) fn reload_chart(&mut self, cx: &mut Context<Self>) {
        self.plot_hover = None;
        self.charts.note = Default::default();
        let view = if self.db.is_none() {
            ChartView::Message("Database is not available".into())
        } else if self.charts.kind.uses_exercise() && self.charts.exercise.is_none() {
            ChartView::Message("Please select an exercise".into())
        } else if self.charts.kind.compares() {
            self.compare_view(cx)
        } else {
            self.period_view(cx)
        };
        self.charts.view = view;
        cx.notify();
    }

    fn chart_rows(&self, from: CivilDate, to: CivilDate) -> Vec<(String, f64)> {
        let Some(db) = self.db.as_ref() else {
            return Vec::new();
        };
        let (from, to) = range_with_time(from, to);
        let rows = match self.charts.kind {
            ChartKind::Sets => db.chart_sets(&from, &to),
            ChartKind::Kcal => db.chart_kcal(&from, &to),
            _ => {
                let name = self.charts.exercise.as_deref().unwrap_or_default();
                let type_name =
                    Some(self.charts.type_name.as_str()).filter(|name| !name.is_empty());
                db.chart_exercise(name, type_name, &from, &to)
            }
        };
        rows.unwrap_or_default()
    }

    fn chart_unit(&self) -> String {
        let name = self.charts.exercise.as_deref().unwrap_or_default();
        self.exercise(name)
            .map(|row| row.unit.trim().to_string())
            .unwrap_or_default()
    }

    /// Exercise with the chosen type.
    fn chart_subject(&self) -> String {
        let name = self.charts.exercise.clone().unwrap_or_default();
        if self.charts.type_name.is_empty() {
            name
        } else {
            format!("{name} - {}", self.charts.type_name)
        }
    }

    fn period_view(&mut self, cx: &App) -> ChartView {
        let period = Period::from_index(selected_index(&self.charts.period, cx));
        let (from, to) = self.chart_range(cx);
        let best = self.charts.best;
        let points = by_period(&self.chart_rows(from, to), period, best);
        let kind = self.charts.kind;
        if kind != ChartKind::Standard {
            self.charts.note = (String::new(), self.recommendations(cx));
        } else {
            self.charts.note = self.exercise_note(cx);
        }
        if points.is_empty() {
            return ChartView::Message("No data for the selected period".into());
        }
        let way = if best { "Max" } else { "Total" };
        let name = period.name();
        let unit = self.chart_unit();
        let suffix = if unit.is_empty() {
            String::new()
        } else {
            format!(" {unit}")
        };
        let text = match kind {
            ChartKind::Sets => LineText {
                title: format!("Training sets ({way}, {name})"),
                y_title: format!("{way} number of sets"),
                color: GREEN,
                unit: "",
                decimals: 0,
                with_total: !best,
            },
            ChartKind::Kcal => LineText {
                title: format!("Calories burned ({way}, {name})"),
                y_title: format!("{way} calories (kcal)"),
                color: ORANGE,
                unit: " kcal",
                decimals: 1,
                with_total: !best,
            },
            _ => LineText {
                title: format!("{} ({way}, {name})", self.chart_subject()),
                y_title: if unit.is_empty() {
                    format!("{way} value")
                } else {
                    format!("{way} value ({unit})")
                },
                color: BLUE,
                unit: &suffix,
                decimals: 0,
                with_total: !best,
            },
        };
        ChartView::Lines(Box::new(period_plot(&points, period, text)))
    }

    fn compare_count(&self, cx: &App) -> i64 {
        count_of(&self.charts.count, cx)
    }

    fn compared_months(&self, cx: &App) -> Vec<MonthSpan> {
        let today = CivilDate::today();
        let count = self.compare_count(cx);
        if self.charts.kind == ChartKind::CompareSame {
            let month = selected_index(&self.charts.month, cx) as u32 + 1;
            same_months(today, month, count)
        } else {
            last_months(today, count)
        }
    }

    fn compare_view(&mut self, cx: &App) -> ChartView {
        let today = CivilDate::today();
        let count = self.compare_count(cx);
        let spans = self.compared_months(cx);
        let months: Vec<(MonthSpan, Vec<(u32, f64)>)> = spans
            .into_iter()
            .map(|span| {
                let rows = self.chart_rows(span.first, span.last());
                let points = cumulative(&rows, &span, today);
                (span, points)
            })
            .collect();
        let unit = self.chart_unit();
        let subject = self.chart_subject();
        let same = self.charts.kind == ChartKind::CompareSame;
        let title = if same {
            let month = selected_text(&self.charts.month, cx);
            format!("{subject} ({month} comparison - last {count} years)")
        } else {
            format!("{subject} (Last {count} months comparison)")
        };
        let (y_title, suffix) = if unit.is_empty() {
            ("Cumulative Value".to_string(), String::new())
        } else {
            (format!("Cumulative Value ({unit})"), format!(" {unit}"))
        };
        let totals: Vec<f64> = months
            .iter()
            .map(|(_, points)| points.last().map_or(0., |point| point.1))
            .collect();
        self.charts.note = if same {
            (String::new(), self.same_month_note(&totals, &unit, cx))
        } else {
            self.exercise_note(cx)
        };
        match compare_plot(title, y_title, &suffix, &months) {
            Some(plot) => ChartView::Lines(Box::new(plot)),
            None => {
                self.charts.note = (
                    String::new(),
                    format!(
                        "No data for the last {count} {}.",
                        if same { "years" } else { "months" }
                    ),
                );
                ChartView::Message("No data for the selected period".into())
            }
        }
    }

    // Goals

    fn today_total(&self) -> f64 {
        let today = CivilDate::today();
        self.chart_rows(today, today)
            .iter()
            .map(|(_, value)| value)
            .sum()
    }

    fn exercise_note(&self, cx: &App) -> (String, String) {
        let today = CivilDate::today();
        let count = self.compare_count(cx);
        let totals: Vec<f64> = last_months(today, count)
            .iter()
            .map(|span| {
                let rows = self.chart_rows(span.first, span.last());
                rows.iter().map(|(_, value)| value).sum()
            })
            .collect();
        Goal::new(&totals, self.today_total(), today).exercise_text(count, &self.chart_unit())
    }

    /// Goals of sets or calories.
    fn recommendations(&self, cx: &App) -> String {
        let today = CivilDate::today();
        let count = self.compare_count(cx);
        let totals: Vec<f64> = last_months(today, count)
            .iter()
            .map(|span| {
                let rows = self.chart_rows(span.first, span.last());
                rows.iter().map(|(_, value)| value).sum()
            })
            .collect();
        let sets = self.charts.kind == ChartKind::Sets;
        Goal::new(&totals, self.today_total(), today).recommendations(&GoalWords {
            title: if sets { "Sets" } else { "Calories" },
            unit: if sets { "sets" } else { "kcal" },
            decimals: usize::from(!sets),
            current: "this month",
            last: "Last month",
            range: &format!("over last {count} months"),
        })
    }

    fn same_month_note(&self, totals: &[f64], unit: &str, cx: &App) -> String {
        let today = CivilDate::today();
        let month = selected_text(&self.charts.month, cx);
        // Days are left only when the month is going on.
        let now = selected_index(&self.charts.month, cx) as u32 + 1 == today.month;
        let mut goal = Goal::new(totals, self.today_total(), today);
        if !now {
            goal.days_left = 0;
        }
        goal.recommendations(&GoalWords {
            title: &month,
            unit,
            decimals: 0,
            current: "this year",
            last: "Last year",
            range: &format!("over last {} years", totals.len()),
        })
    }

    fn set_chart_range(&mut self, from: CivilDate, window: &mut Window, cx: &mut Context<Self>) {
        set_input(&self.charts.from, &from.format(), window, cx);
        set_input(&self.charts.to, &CivilDate::today().format(), window, cx);
        self.reload_chart(cx);
    }

    // Rendering

    pub(super) fn render_charts(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        if self.page == Page::Charts && input_text(&self.charts.from, cx).is_empty() {
            cx.defer_in(window, |this, window, cx| {
                let first = this.first_set_date().unwrap_or_else(CivilDate::today);
                this.set_chart_range(first, window, cx);
            });
        }
        let side = self.render_chart_side(window, p, cx).into_any_element();
        let toolbar = self.render_chart_toolbar(window, p, cx).into_any_element();
        let body = match &self.charts.view {
            ChartView::Message(text) => message(text, p),
            ChartView::Lines(plot) => {
                line_plot(self.plot_hover, 0, plot, self.charts.labels, p, cx)
            }
        };
        let note = self.render_note(p, cx);
        let main = v_flex()
            .size_full()
            .gap_2()
            .child(toolbar)
            .child(v_flex().flex_1().min_h_0().w_full().child(body))
            .children(note);
        self.panes("fit-charts-panes", Page::Charts, side, main, p, cx)
    }

    fn render_note(&self, p: &Palette, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (bold, rest) = &self.charts.note;
        if bold.is_empty() && rest.is_empty() {
            return None;
        }
        let copy = format!("{bold}\n{rest}").trim().to_string();
        let note = v_flex()
            .id("fit-chart-note")
            .w_full()
            .flex_shrink_0()
            .px_3()
            .py_2()
            .gap_1()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .text_sm()
            .tooltip(crate::tooltip::hover("Double-click to copy"))
            .when(!bold.is_empty(), |el| {
                el.child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.text)
                        .child(bold.clone()),
                )
            })
            .when(!rest.is_empty(), |el| {
                el.child(
                    div()
                        .text_color(if bold.is_empty() {
                            p.text
                        } else {
                            p.text_secondary
                        })
                        .child(rest.clone()),
                )
            })
            .on_click(cx.listener(move |_, event: &ClickEvent, _, cx| {
                if event.click_count() == 2 {
                    cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()));
                    crate::toast::show(cx, "Copied", 1500, false);
                }
            }));
        Some(note.into_any_element())
    }

    fn render_chart_side(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let kinds = v_flex()
            .gap_1()
            .children(ChartKind::ALL.map(|(kind, label)| {
                Radio::new(label)
                    .label(label)
                    .checked(self.charts.kind == kind)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.charts.kind = kind;
                        this.reload_chart(cx);
                    }))
            }));
        let kinds = Self::group("Chart", p, kinds).into_any_element();
        let active = self.charts.kind.uses_exercise();
        let name = self.charts.exercise.clone().filter(|_| active);
        let preview = name.map(|name| self.chart_preview(name, p, cx));
        let types: Vec<String> = self
            .charts
            .exercise
            .as_deref()
            .filter(|_| active)
            .map(|name| self.type_names(name))
            .unwrap_or_default();
        let exercises = active.then(|| self.chart_exercises(window, p, cx));
        let types = (!types.is_empty()).then(|| {
            let mut items = vec![String::new()];
            items.extend(types);
            let rows = items.into_iter().enumerate().map(|(index, name)| {
                let selected = self.charts.type_name == name;
                let label = if name.is_empty() {
                    "All types".to_string()
                } else {
                    name.clone()
                };
                crate::finance::grid::row(selected, p)
                    .id(("fit-chart-type", index))
                    .text_sm()
                    .text_color(p.text)
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.charts.type_name = name.clone();
                        this.reload_chart(cx);
                    }))
            });
            let list = v_flex().w_full().children(rows).into_any_element();
            v_flex()
                .h(px(170.))
                .flex_shrink_0()
                .child(crate::scroll_pane::vertical(
                    "fit-chart-types",
                    &self.charts.types_scroll,
                    list,
                ))
        });
        v_flex()
            .size_full()
            .gap_3()
            .child(kinds)
            .children(preview)
            .children(exercises)
            .children(types)
    }

    fn chart_preview(&self, name: String, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let width = self.pane_width(Page::Charts.index() - 1);
        let slot = preview_slot_size(&self.charts.slot, (width - 2., PREVIEW_H - 2.));
        let picture = self.exercise_preview_fitted(&name, false, slot, "fit-avif-chart", cx);
        let (entity, view, menu_name) = (cx.entity(), cx.entity(), name.clone());
        div()
            .id("fit-chart-preview")
            .w_full()
            .h(px(PREVIEW_H))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .overflow_hidden()
            .on_prepaint(move |bounds, _, cx| {
                entity.update(cx, |this, cx| {
                    if store_preview_slot(&this.charts.slot, bounds) {
                        cx.notify();
                    }
                });
            })
            .tooltip(crate::tooltip::hover("Double-click to open in lightbox"))
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if event.click_count() == 2 {
                    this.open_lightbox(&name, window, cx);
                }
            }))
            .child(picture)
            .context_menu(move |menu, _, cx| sets::exercise_menu(menu, &menu_name, true, &view, cx))
            .into_any_element()
    }

    fn chart_exercises(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let names = self.filtered_names(&self.charts.names, cx);
        crate::table_list::sync_len(&self.charts.list, names.len());
        let filter = crate::field_chrome::wrap_fill_tip(
            &self.exercise_filter,
            window,
            cx,
            Input::new(&self.exercise_filter).prefix(crate::field_chrome::search_prefix(cx)),
            None,
            "Clear filter",
        )
        .into_any_element();
        let (entity, palette) = (cx.entity().downgrade(), *p);
        let body = list(self.charts.list.clone(), move |index, _, cx| {
            let Some(name) = names.get(index).cloned() else {
                return div().into_any_element();
            };
            entity
                .update(cx, |this, cx| {
                    this.chart_exercise_row(index, name, &palette, cx)
                })
                .unwrap_or_else(|_| div().into_any_element())
        })
        .size_full();
        v_flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .gap_2()
            .child(h_flex().w_full().flex_shrink_0().child(filter))
            .child(crate::table_list::frame(
                "fit-chart-exercises",
                &self.charts.list,
                body,
            ))
    }

    fn chart_exercise_row(
        &self,
        index: usize,
        name: String,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let selected = self.charts.exercise.as_deref() == Some(name.as_str());
        let mut label = self.marked_name(&name, true);
        if let Some(goal) = self.goal_labels.get(&name) {
            label = format!("{label} {goal}");
        }
        let (view, menu_name) = (cx.entity(), name.clone());
        let row = crate::finance::grid::row(selected, p)
            .id(("fit-chart-exercise", index))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_sm()
                    .text_color(p.text)
                    .child(label),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                if this.charts.exercise.as_deref() != Some(name.as_str()) {
                    this.charts.exercise = Some(name.clone());
                    this.charts.type_name.clear();
                }
                this.reload_chart(cx);
            }))
            .context_menu(move |menu, _, cx| {
                sets::exercise_menu(menu, &menu_name, true, &view, cx)
            });
        div().w_full().pr(px(12.)).child(row).into_any_element()
    }

    fn render_chart_toolbar(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let fill = field_fill(cx);
        let kind = self.charts.kind;
        let label = |text: &'static str| toolbar_label(text, p);
        let mut bar = h_flex()
            .w_full()
            .flex_shrink_0()
            .gap_2()
            .items_center()
            .flex_wrap();
        if kind.compares() {
            if kind == ChartKind::CompareSame {
                bar = bar.child(label("Month:")).child(
                    div()
                        .w(px(140.))
                        .child(Select::new(&self.charts.month).bg(fill)),
                );
            }
            let text = if kind == ChartKind::CompareSame {
                "Years to compare:"
            } else {
                "Months to compare:"
            };
            let count = spin_field(
                "fit-chart-count",
                &self.charts.count,
                Spin::new(1., 0).min(1.),
                p,
                cx,
            );
            bar = bar.child(label(text)).child(div().w(px(90.)).child(count));
        } else {
            let from = self
                .date_field(
                    "fit-chart-from",
                    DateTarget::ChartFrom,
                    &self.charts.from,
                    window,
                    p,
                    cx,
                )
                .into_any_element();
            let to = self
                .date_field(
                    "fit-chart-to",
                    DateTarget::ChartTo,
                    &self.charts.to,
                    window,
                    p,
                    cx,
                )
                .into_any_element();
            bar = bar
                .child(label("Period:"))
                .child(
                    div()
                        .w(px(110.))
                        .child(Select::new(&self.charts.period).bg(fill)),
                )
                .child(label("From:"))
                .child(div().w(px(148.)).child(from))
                .child(label("To:"))
                .child(div().w(px(148.)).child(to))
                .children(range_buttons("fit-chart", cx, |this, start, window, cx| {
                    let first = start.or_else(|| this.first_set_date());
                    this.set_chart_range(first.unwrap_or_else(CivilDate::today), window, cx);
                }))
                .child(
                    Checkbox::new("fit-chart-max")
                        .label("Max value")
                        .checked(self.charts.best)
                        .on_click(cx.listener(|this, checked: &bool, _, cx| {
                            this.charts.best = *checked;
                            this.reload_chart(cx);
                        })),
                );
        }
        bar.child(label("Labels:"))
            .child(label_buttons(
                "fit-labels",
                self.charts.labels,
                cx,
                |this, mode| {
                    this.charts.labels = mode;
                },
            ))
            .child(
                Button::new("fit-chart-refresh")
                    .icon(LucideIcon::RefreshCw)
                    .tooltip("Refresh")
                    .on_click(cx.listener(|this, _, _, cx| this.reload_chart(cx))),
            )
    }
}

pub(super) fn count_of(input: &Entity<InputState>, cx: &App) -> i64 {
    input_text(input, cx)
        .parse::<f64>()
        .map_or(1, |value| value as i64)
        .clamp(1, 240)
}

pub(super) fn toolbar_label(text: &'static str, p: &Palette) -> IdentityDiv {
    div()
        .text_sm()
        .whitespace_nowrap()
        .text_color(p.text)
        .child(text)
}

/// Buttons of the label mode; the chosen one is filled.
pub(super) fn label_buttons(
    id: &'static str,
    current: LabelMode,
    cx: &mut Context<FitnessView>,
    choose: fn(&mut FitnessView, LabelMode),
) -> impl IntoElement {
    h_flex()
        .gap_1()
        .children(LABEL_MODES.iter().map(|(mode, text)| {
            let mode = *mode;
            Button::new(SharedString::from(format!("{id}-{text}")))
                .label(*text)
                .when(current == mode, |button| button.primary())
                .on_click(cx.listener(move |this, _, _, cx| {
                    choose(this, mode);
                    cx.notify();
                }))
        }))
}

/// Buttons that set the first date; `None` stands for all time.
pub(super) fn range_buttons(
    id: &'static str,
    cx: &mut Context<FitnessView>,
    choose: fn(&mut FitnessView, Option<CivilDate>, &mut Window, &mut Context<FitnessView>),
) -> [Button; 4] {
    type Start = fn(CivilDate) -> Option<CivilDate>;
    let items: [(LucideIcon, &'static str, Start); 4] = [
        (LucideIcon::CalendarDays, "Last week", |today| {
            Some(today.add_days(-7))
        }),
        (LucideIcon::Calendar, "Last month", |today| {
            Some(today.add_months(-1))
        }),
        (LucideIcon::CalendarRange, "Last year", |today| {
            Some(today.add_months(-12))
        }),
        (LucideIcon::Infinity, "All time", |_| None),
    ];
    items.map(|(icon, label, start)| {
        Button::new(SharedString::from(format!("{id}-{label}")))
            .icon(icon)
            .label(label)
            .on_click(cx.listener(move |this, _, window, cx| {
                choose(this, start(CivilDate::today()), window, cx);
            }))
    })
}
