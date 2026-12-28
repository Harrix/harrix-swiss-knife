//! Weight tab: the form, the table, and the charts.

use std::collections::HashSet;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::radio::Radio;
use gpui_kit::component::select::Select;

use super::chart_model::{
    compare_plot, daily, last_months, same_months, weight_plot, MonthSpan, Period,
};
use super::charts::{
    count_of, label_buttons, range_buttons, range_with_time, toolbar_label, ChartView,
};
use super::db::WeightRow;
use super::plan::number;
use super::*;
use crate::app_menu::view_item;
use crate::field_chrome::field_fill;
use crate::finance::grid::{self, Col};
use crate::finance::plot::{line_plot, message, LabelMode};
use crate::finance::{spin_field, Spin};

const COLS: [Col; 2] = [grid::grow("Weight"), grid::fixed("Date", 90.)];
/// Weight in the form when there are no records.
const DEFAULT_WEIGHT: f64 = 89.;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Weight,
    CompareLast,
    CompareSame,
}

impl Kind {
    const ALL: [(Self, &'static str); 3] = [
        (Self::Weight, "Weight"),
        (Self::CompareLast, "Compare last months"),
        (Self::CompareSame, "Compare same months"),
    ];
}

pub(super) struct WeightState {
    rows: Vec<WeightRow>,
    selected: HashSet<i64>,
    anchor: Option<i64>,
    kind: Kind,
    labels: LabelMode,
    view: ChartView,
    pub value: Entity<InputState>,
    pub date: Entity<InputState>,
    pub from: Entity<InputState>,
    pub to: Entity<InputState>,
    pub count: Entity<InputState>,
    period: TextSelect,
    month: TextSelect,
    scroll: ScrollHandle,
}

impl WeightState {
    pub fn new(window: &mut Window, cx: &mut Context<FitnessView>) -> Self {
        let today = CivilDate::today();
        Self {
            rows: Vec::new(),
            selected: HashSet::new(),
            anchor: None,
            kind: Kind::Weight,
            labels: LabelMode::Auto,
            view: ChartView::Message(String::new()),
            value: text_field(format!("{DEFAULT_WEIGHT:.1}"), "", window, cx),
            date: text_field(today.format(), "", window, cx),
            from: text_field("", "", window, cx),
            to: text_field(today.format(), "", window, cx),
            count: text_field("12", "", window, cx),
            period: text_select(&Period::NAMES, 0, window, cx),
            month: text_select(&MONTHS_FULL, today.month as usize - 1, window, cx),
            scroll: ScrollHandle::new(),
        }
    }
}

impl FitnessView {
    pub(super) fn watch_weight(&self, window: &mut Window, cx: &mut Context<Self>) {
        for input in [&self.weight.from, &self.weight.to, &self.weight.count] {
            Self::on_input(input, cx, |this, cx| this.reload_weight_chart(cx));
        }
        for select in [&self.weight.period, &self.weight.month] {
            Self::on_select(select, window, cx, |this, _, cx| {
                this.reload_weight_chart(cx);
            });
        }
        for input in [&self.weight.value, &self.weight.date] {
            cx.subscribe_in(input, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.add_weight(window, cx);
                }
            })
            .detach();
        }
    }

    pub(super) fn reload_weight(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        match db.weights() {
            Ok(rows) => self.weight.rows = rows,
            Err(err) => self.status = format!("Weight: {err:#}"),
        }
        let known: HashSet<i64> = self.weight.rows.iter().map(|row| row.id).collect();
        self.weight.selected.retain(|id| known.contains(id));
        let last = self.current_weight().unwrap_or(DEFAULT_WEIGHT);
        set_input(&self.weight.value, &format!("{last:.1}"), window, cx);
        self.reload_weight_chart(cx);
    }

    /// The tab opens with all records on the chart.
    pub(super) fn open_weight_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_weight_range(None, window, cx);
    }

    fn current_weight(&self) -> Option<f64> {
        let last = self
            .weight
            .rows
            .iter()
            .max_by(|a, b| (&a.date, a.id).cmp(&(&b.date, b.id)));
        last.map(|row| row.value)
    }

    fn first_weight_date(&self) -> Option<CivilDate> {
        let first = self.weight.rows.iter().map(|row| row.date.as_str()).min()?;
        CivilDate::parse(first.get(..10).unwrap_or(first))
    }

    fn set_weight_range(
        &mut self,
        start: Option<CivilDate>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let today = CivilDate::today();
        let start = start.or_else(|| self.first_weight_date()).unwrap_or(today);
        set_input(&self.weight.from, &start.format(), window, cx);
        set_input(&self.weight.to, &today.format(), window, cx);
        self.reload_weight_chart(cx);
    }

    fn weight_rows(&self, from: CivilDate, to: CivilDate) -> Vec<(String, f64)> {
        let (from, to) = range_with_time(from, to);
        self.db
            .as_ref()
            .and_then(|db| db.weight_chart(&from, &to).ok())
            .unwrap_or_default()
    }

    pub(super) fn reload_weight_chart(&mut self, cx: &mut Context<Self>) {
        self.plot_hover = None;
        self.weight.view = self.weight_view(cx).unwrap_or_else(|| {
            ChartView::Message("No weight data found for the selected period".into())
        });
        cx.notify();
    }

    fn weight_view(&self, cx: &App) -> Option<ChartView> {
        let today = CivilDate::today();
        let state = &self.weight;
        if state.kind == Kind::Weight {
            let to = input_date(&state.to, cx).unwrap_or(today);
            let from = input_date(&state.from, cx)
                .or_else(|| self.first_weight_date())
                .unwrap_or(to);
            let rows = self.weight_rows(from, to);
            let period = Period::from_index(selected_index(&state.period, cx));
            return (!rows.is_empty()).then(|| {
                ChartView::Lines(Box::new(weight_plot(&rows, period, self.current_weight())))
            });
        }
        let count = count_of(&state.count, cx);
        let (spans, title) = if state.kind == Kind::CompareLast {
            let title = format!("Weight (Last {count} months comparison)");
            (last_months(today, count), title)
        } else {
            let month = selected_index(&state.month, cx);
            let name = MONTHS_FULL[month.min(11)];
            let title = format!("Weight ({name} comparison — last {count} years)");
            (same_months(today, month as u32 + 1, count), title)
        };
        let months: Vec<(MonthSpan, Vec<(u32, f64)>)> = spans
            .into_iter()
            .map(|span| {
                let points = daily(&self.weight_rows(span.first, span.last()));
                (span, points)
            })
            .collect();
        compare_plot(title, "Weight (kg)".into(), " kg", &months)
            .map(|plot| ChartView::Lines(Box::new(plot)))
    }

    fn add_weight(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let value = plan::clean_value(&input_text(&self.weight.value, cx))
            .and_then(|value| value.parse::<f64>().ok())
            .filter(|value| *value > 0.);
        let Some(value) = value else {
            return self.message("Error", "Enter a number", cx);
        };
        let Some(date) = input_date(&self.weight.date, cx) else {
            return self.message("Error", "The date must look like 2026-01-31.", cx);
        };
        let Some(db) = self.db.as_ref() else {
            return;
        };
        if let Err(err) = db.add_weight(value, &date.format()) {
            return self.database_error("Failed to add weight record", &err, cx);
        }
        if date.day_number() < CivilDate::today().day_number() {
            let next = date.add_days(1).format();
            set_input(&self.weight.date, &next, window, cx);
        }
        self.reload_weight(window, cx);
    }

    fn click_weight(
        &mut self,
        id: i64,
        modifiers: Modifiers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.blur(cx);
        let ids: Vec<i64> = self.weight.rows.iter().map(|row| row.id).collect();
        let state = &mut self.weight;
        let single =
            history::select_row(&ids, id, modifiers, &mut state.selected, &mut state.anchor);
        if let Some(row) = state.rows.iter().find(|row| single && row.id == id) {
            let (value, date) = (format!("{:.1}", row.value), row.date.clone());
            set_input(&state.value, &value, window, cx);
            let day = date.get(..10).unwrap_or(&date);
            set_input(&state.date, day, window, cx);
        }
        cx.notify();
    }

    fn delete_selected_weight(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ids: Vec<i64> = self.weight.selected.iter().copied().collect();
        match ids.len() {
            0 => self.message("Error", "Select a record to delete", cx),
            1 => self.delete_weights(&ids, window, cx),
            count => {
                let view = cx.entity();
                let handle = window.window_handle();
                let text = format!("Are you sure you want to delete {count} selected row(s)?");
                crate::dialog_parts::open_question(
                    cx,
                    self.dark,
                    "Confirm Deletion",
                    &text,
                    crate::dialog_parts::YES_NO,
                    move |cx, yes| {
                        if yes {
                            let _ = handle.update(cx, |_, window, cx| {
                                view.update(cx, |this, cx| this.delete_weights(&ids, window, cx));
                            });
                        }
                    },
                );
            }
        }
    }

    fn delete_weights(&mut self, ids: &[i64], window: &mut Window, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let deleted = db.in_transaction(|| ids.iter().try_for_each(|id| db.delete_weight(*id)));
        if let Err(err) = deleted {
            self.database_error("Failed to delete record", &err, cx);
        }
        self.weight.selected.clear();
        self.reload_weight(window, cx);
    }

    fn edit_selected_weight(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let row = self
            .weight
            .rows
            .iter()
            .find(|row| self.weight.selected.contains(&row.id))
            .cloned();
        let Some(row) = row else {
            return;
        };
        let (view, handle) = (cx.entity(), window.window_handle());
        forms::edit_weight(cx, self.dark, &row, move |cx, value, date| {
            let _ = handle.update(cx, |_, window, cx| {
                view.update(cx, |this, cx| {
                    let Some(db) = this.db.as_ref() else {
                        return;
                    };
                    if let Err(err) = db.update_weight(row.id, value, &date) {
                        this.database_error("Failed to save weight record", &err, cx);
                    }
                    this.reload_weight(window, cx);
                });
            });
        });
    }

    fn weight_table(&self, all: bool) -> Vec<Vec<String>> {
        self.weight
            .rows
            .iter()
            .filter(|row| all || self.weight.selected.contains(&row.id))
            .map(|row| vec![number(row.value), row.date.clone()])
            .collect()
    }

    pub(super) fn selected_weight_text(&self) -> String {
        let rows = self.weight_table(false);
        rows.iter()
            .map(|row| row.join("\t"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    // Rendering

    pub(super) fn render_weight(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let form = self.render_weight_form(window, p, cx).into_any_element();
        let kinds = v_flex().gap_1().children(Kind::ALL.map(|(kind, label)| {
            Radio::new(label)
                .label(label)
                .checked(self.weight.kind == kind)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.weight.kind = kind;
                    this.reload_weight_chart(cx);
                }))
        }));
        let kinds = Self::group("Chart", p, kinds).into_any_element();
        let table = self.render_weight_table(p, cx).into_any_element();
        let side = v_flex()
            .size_full()
            .gap_3()
            .child(form)
            .child(kinds)
            .child(table);
        let toolbar = self.render_weight_toolbar(window, p, cx).into_any_element();
        let body = match &self.weight.view {
            ChartView::Message(text) => message(text, p),
            ChartView::Lines(plot) => {
                line_plot(self.plot_hover, 1, plot, self.weight.labels, p, cx)
            }
        };
        let main = v_flex()
            .size_full()
            .gap_2()
            .child(toolbar)
            .child(v_flex().flex_1().min_h_0().w_full().child(body));
        self.panes("fit-weight-panes", Page::Weight, side, main, p, cx)
    }

    fn render_weight_form(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let value = spin_field("fit-weight", &self.weight.value, Spin::new(0.1, 1), p, cx);
        let date = self
            .date_field(
                "fit-weight-date",
                DateTarget::WeightDate,
                &self.weight.date,
                window,
                p,
                cx,
            )
            .into_any_element();
        let row = |label: &'static str| {
            h_flex()
                .w_full()
                .gap_2()
                .items_center()
                .child(toolbar_label(label, p).w(px(64.)).flex_shrink_0())
        };
        let body = v_flex()
            .w_full()
            .gap_2()
            .child(
                row("Weight:")
                    .child(div().flex_1().min_w_0().child(value))
                    .child(div().text_sm().text_color(p.text_secondary).child("kg")),
            )
            .child(row("Date:").child(div().flex_1().min_w_0().child(date)))
            .child(
                Button::new("fit-weight-add")
                    .primary()
                    .icon(LucideIcon::Plus)
                    .label("Add weight")
                    .on_click(cx.listener(|this, _, window, cx| this.add_weight(window, cx))),
            );
        Self::group("New weight", p, body)
    }

    fn render_weight_table(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let rows = self.weight.rows.iter().enumerate().map(|(index, row)| {
            let id = row.id;
            let selected = self.weight.selected.contains(&id);
            let view = view.clone();
            grid::row(selected, p)
                .id(("fit-weight-row", id as usize))
                .rounded_none()
                .when(!selected, |el| el.bg(grid::band(index % 2 == 1, self.dark)))
                .child(grid::text(&COLS[0], number(row.value), p.text))
                .child(grid::text(&COLS[1], row.date.clone(), p.text))
                .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                    if event.click_count() == 2 {
                        this.edit_selected_weight(window, cx);
                    } else {
                        this.click_weight(id, event.modifiers(), window, cx);
                    }
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, _, _, cx| {
                        if !this.weight.selected.contains(&id) {
                            this.weight.selected = [id].into();
                            cx.notify();
                        }
                    }),
                )
                .context_menu(move |menu, _, cx| {
                    crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                    let export = |label: &'static str, icon, xlsx: bool| {
                        view_item(label, icon, view.clone(), move |this: &mut Self, _, cx| {
                            let rows = this.weight_table(true);
                            this.export_rows("weight", &["Weight", "Date"], rows, xlsx, cx);
                        })
                    };
                    menu.item(view_item(
                        "Edit",
                        LucideIcon::Pencil,
                        view.clone(),
                        |this: &mut Self, window, cx| this.edit_selected_weight(window, cx),
                    ))
                    .item(view_item(
                        "Refresh",
                        LucideIcon::RefreshCw,
                        view.clone(),
                        |this: &mut Self, window, cx| this.reload_weight(window, cx),
                    ))
                    .item(export("Export to CSV", LucideIcon::Download, false))
                    .item(export("Export to Excel", LucideIcon::FileSpreadsheet, true))
                    .separator()
                    .item(view_item(
                        "Delete",
                        LucideIcon::Trash,
                        view.clone(),
                        |this: &mut Self, window, cx| this.delete_selected_weight(window, cx),
                    ))
                })
        });
        let list = v_flex().w_full().children(rows).into_any_element();
        v_flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(grid::header(&COLS, p))
            .child(crate::scroll_pane::vertical(
                "fit-weight-list",
                &self.weight.scroll,
                list,
            ))
    }

    fn render_weight_toolbar(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let fill = field_fill(cx);
        let label = |text: &'static str| toolbar_label(text, p);
        let mut bar = h_flex()
            .w_full()
            .flex_shrink_0()
            .gap_2()
            .items_center()
            .flex_wrap();
        if self.weight.kind == Kind::Weight {
            let mut field = |id, target, input| {
                let field = self.date_field(id, target, input, window, p, cx);
                div().w(px(148.)).child(field)
            };
            let from = field("fit-weight-from", DateTarget::WeightFrom, &self.weight.from);
            let to = field("fit-weight-to", DateTarget::WeightTo, &self.weight.to);
            bar = bar
                .child(label("Period:"))
                .child(
                    div()
                        .w(px(110.))
                        .child(Select::new(&self.weight.period).bg(fill)),
                )
                .child(label("From:"))
                .child(from)
                .child(label("To:"))
                .child(to)
                .children(range_buttons("fit-weight", cx, Self::set_weight_range));
        } else {
            let same = self.weight.kind == Kind::CompareSame;
            if same {
                bar = bar.child(label("Month:")).child(
                    div()
                        .w(px(140.))
                        .child(Select::new(&self.weight.month).bg(fill)),
                );
            }
            let count = spin_field(
                "fit-weight-count",
                &self.weight.count,
                Spin::new(1., 0).min(1.),
                p,
                cx,
            );
            bar = bar
                .child(label(if same {
                    "Years to compare:"
                } else {
                    "Months to compare:"
                }))
                .child(div().w(px(90.)).child(count));
        }
        bar.child(label("Labels:"))
            .child(label_buttons(
                "fit-weight-labels",
                self.weight.labels,
                cx,
                |this, mode| this.weight.labels = mode,
            ))
            .child(
                Button::new("fit-weight-refresh")
                    .icon(LucideIcon::RefreshCw)
                    .tooltip("Refresh")
                    .on_click(cx.listener(|this, _, window, cx| this.reload_weight(window, cx))),
            )
    }
}
