//! Date field with a calendar and buttons for today and yesterday.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::ElementExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::theme::Theme;
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::combo_field::FieldEvent;
use crate::dialog_parts::{main_text, muted_text};
use crate::identity_menu::{div, h_flex, v_flex};
use crate::soft_calendar::{CivilDate, SoftCalendarModel, WEEKDAYS};

const FIELD_WIDTH: f32 = 180.;

pub struct DateField {
    input: Entity<InputState>,
    calendar: SoftCalendarModel,
    open: bool,
    bounds: Bounds<Pixels>,
}

impl EventEmitter<FieldEvent> for DateField {}

impl DateField {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("yyyy-mm-dd"));
        cx.subscribe(&input, |_, _, event, cx| match event {
            InputEvent::Change => cx.emit(FieldEvent::Changed),
            InputEvent::PressEnter { .. } => cx.emit(FieldEvent::Enter),
            _ => {}
        })
        .detach();
        Self {
            input,
            calendar: SoftCalendarModel::today(),
            open: false,
            bounds: Bounds::default(),
        }
    }

    pub fn text(&self, cx: &App) -> String {
        self.input.read(cx).value().trim().to_string()
    }

    pub fn set_text(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let text = text.to_string();
        self.input
            .update(cx, |input, cx| input.set_value(text, window, cx));
        cx.notify();
    }

    pub fn input_focus(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }

    fn choose(&mut self, date: CivilDate, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        self.set_text(&date.format(), window, cx);
        cx.emit(FieldEvent::Changed);
    }

    fn toggle(&mut self, cx: &mut Context<Self>) {
        self.open = !self.open;
        let date = CivilDate::parse(&self.text(cx)).unwrap_or_else(CivilDate::today);
        self.calendar = SoftCalendarModel::from_date(date);
        cx.notify();
    }

    fn popup(&self, dark: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let position = point(self.bounds.origin.x, self.bounds.bottom() + px(4.));
        deferred(
            anchored()
                .position(position)
                .snap_to_window_with_margin(px(8.))
                .child(
                    div()
                        .id("date-popup")
                        .occlude()
                        .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                            if !this.bounds.contains(&event.position) {
                                this.open = false;
                                cx.notify();
                            }
                        }))
                        .rounded_lg()
                        .border_1()
                        .border_color(if dark {
                            rgb(0x3A_3A_3A)
                        } else {
                            rgb(0xDB_DB_DB)
                        })
                        .bg(crate::caption_chrome::popup_fill(dark))
                        .shadow_lg()
                        .child(self.month(dark, cx)),
                ),
        )
        .with_priority(gpui_kit::base::POPUP_PRIORITY)
    }

    fn month(&self, dark: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let model = self.calendar;
        let today = CivilDate::today();
        let accent = rgb(0x3A_78_BC);
        let arrow = |id: &'static str, icon: LucideIcon, tip: &'static str| {
            Button::new(id).ghost().icon(icon).tooltip(tip)
        };
        let mut grid = v_flex().w(px(294.)).p_2().gap_1().child(
            h_flex()
                .w_full()
                .items_center()
                .child(
                    arrow("date-prev", LucideIcon::ChevronLeft, "Previous month").on_click(
                        cx.listener(|this, _, _, cx| {
                            this.calendar.shift_months(-1);
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    div()
                        .flex_1()
                        .text_sm()
                        .text_center()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(main_text(dark))
                        .child(format!("{} {}", model.title_month(), model.title_year())),
                )
                .child(
                    arrow("date-next", LucideIcon::ChevronRight, "Next month").on_click(
                        cx.listener(|this, _, _, cx| {
                            this.calendar.shift_months(1);
                            cx.notify();
                        }),
                    ),
                ),
        );
        grid = grid.child(h_flex().w_full().children(WEEKDAYS.iter().map(|label| {
            div()
                .flex_1()
                .text_xs()
                .text_center()
                .text_color(muted_text(dark))
                .child(*label)
        })));
        for (week, days) in model.weeks().into_iter().enumerate() {
            let mut row = h_flex().w_full().h(px(32.));
            for (day, date) in days.into_iter().enumerate() {
                let selected = date == model.selected;
                let color = if date == today && !selected {
                    accent
                } else if date.month == model.view_month {
                    main_text(dark)
                } else {
                    muted_text(dark)
                };
                row = row.child(
                    div()
                        .id(("date-day", week * 7 + day))
                        .flex_1()
                        .h_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.))
                        .text_sm()
                        .text_color(color)
                        .cursor_pointer()
                        .border_1()
                        .border_color(gpui_kit::transparent_black())
                        .when(selected, |el| {
                            el.border_color(accent).bg(if dark {
                                rgb(0x2A_3F_55)
                            } else {
                                rgb(0xEA_F1_F8)
                            })
                        })
                        .on_click(
                            cx.listener(move |this, _, window, cx| this.choose(date, window, cx)),
                        )
                        .child(date.day.to_string()),
                );
            }
            grid = grid.child(row);
        }
        grid
    }
}

impl Render for DateField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let entity = cx.entity();
        let icon = div()
            .id("date-calendar")
            .cursor_pointer()
            .tooltip(crate::tooltip::hover("Calendar"))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                    this.toggle(cx);
                }),
            )
            .child(
                Icon::new(LucideIcon::CalendarDays)
                    .small()
                    .text_color(muted_text(dark)),
            );
        let field = Input::new(&self.input).suffix(icon);
        let day_button = |id: &'static str, label: &'static str, shift: i32| {
            Button::new(id)
                .icon(LucideIcon::Calendar)
                .label(label)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.choose(CivilDate::today().add_days(shift), window, cx);
                }))
        };
        let today = day_button("date-today", "Today", 0);
        let yesterday = day_button("date-yesterday", "Yesterday", -1);
        h_flex()
            .w_full()
            .gap_2()
            .child(
                div()
                    .w(px(FIELD_WIDTH))
                    .on_prepaint(move |bounds, _, cx| {
                        entity.update(cx, |this, _| this.bounds = bounds);
                    })
                    .child(crate::field_chrome::wrap_fill_plain(
                        &self.input,
                        window,
                        cx,
                        field,
                    )),
            )
            .child(today)
            .child(yesterday)
            .when(self.open, |el| el.child(self.popup(dark, cx)))
    }
}
