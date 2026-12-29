//! Day and period macros window: intake against the saved AI norms.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::db::{DayMacros, RangeMacros};
use super::FoodView;
use crate::identity_menu::{div, h_flex, v_flex};

enum MacrosKind {
    Day {
        day: String,
        analysis: DayMacros,
    },
    Range {
        from: String,
        to: String,
        analysis: RangeMacros,
    },
}

struct MacrosView {
    title: String,
    kind: MacrosKind,
    status: String,
    dark: bool,
    english: bool,
    food: Entity<FoodView>,
}

impl Render for MacrosView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl MacrosView {
    fn advice(&self) -> (String, String) {
        let (verdict, verdict_en, notes, notes_en) = match &self.kind {
            MacrosKind::Day { analysis, .. } => (
                analysis.verdict.as_str(),
                analysis.verdict_en.as_str(),
                analysis.notes.as_str(),
                analysis.notes_en.as_str(),
            ),
            MacrosKind::Range { analysis, .. } => (
                analysis.verdict.as_str(),
                analysis.verdict_en.as_str(),
                analysis.notes.as_str(),
                analysis.notes_en.as_str(),
            ),
        };
        let verdict = if self.english && !verdict_en.trim().is_empty() {
            verdict_en.to_string()
        } else if !verdict.trim().is_empty() {
            verdict.to_string()
        } else {
            verdict_en.to_string()
        };
        let notes = if self.english && !notes_en.trim().is_empty() {
            notes_en.to_string()
        } else if !notes.trim().is_empty() {
            notes.to_string()
        } else {
            notes_en.to_string()
        };
        (verdict, notes)
    }

    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ink = if self.dark {
            rgb(0xF3_F3_F3)
        } else {
            rgb(0x1A_1A_1A)
        };
        let (verdict, notes) = self.advice();
        let english = self.english;
        let status = format!("Status: {}", self.status);
        let mut body = v_flex()
            .flex_1()
            .min_h_0()
            .p_3()
            .gap_3()
            .child(div().text_sm().text_color(ink).child(status));
        if let MacrosKind::Day { analysis, .. } = &self.kind {
            let mut rows = v_flex().gap_1();
            rows = rows.child(macro_row(
                "Protein",
                Some(analysis.protein_g),
                Some(analysis.norm_protein_g),
                "g",
                false,
                self.dark,
            ));
            rows = rows.child(macro_row(
                "Fat",
                Some(analysis.fat_g),
                Some(analysis.norm_fat_g),
                "g",
                false,
                self.dark,
            ));
            rows = rows.child(macro_row(
                "Carbs",
                Some(analysis.carb_g),
                Some(analysis.norm_carb_g),
                "g",
                false,
                self.dark,
            ));
            rows = rows.child(macro_row(
                "Fiber",
                analysis.fiber_g,
                analysis.norm_fiber_g,
                "g",
                true,
                self.dark,
            ));
            rows = rows.child(macro_row(
                "kcal",
                Some(analysis.kcal),
                Some(analysis.norm_kcal),
                "kcal",
                false,
                self.dark,
            ));
            body = body.child(rows);
        }
        let food = self.food.clone();
        let refresh_kind = match &self.kind {
            MacrosKind::Day { day, .. } => RefreshTarget::Day(day.clone()),
            MacrosKind::Range { from, to, .. } => RefreshTarget::Range {
                from: from.clone(),
                to: to.clone(),
            },
        };
        body = body
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("food-macros-local")
                            .label("Local")
                            .when(!english, |button| button.primary())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.english = false;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("food-macros-en")
                            .label("English")
                            .when(english, |button| button.primary())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.english = true;
                                cx.notify();
                            })),
                    ),
            )
            .when(!verdict.trim().is_empty(), |el| {
                el.child(
                    v_flex()
                        .gap_1()
                        .child(div().text_xs().text_color(ink).child("Verdict"))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(ink)
                                .child(verdict),
                        ),
                )
            })
            .child(div().text_xs().text_color(ink).child("Advice"))
            .child(
                div()
                    .id("food-macros-notes")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .text_sm()
                    .text_color(ink)
                    .child(if notes.trim().is_empty() {
                        "—".to_string()
                    } else {
                        notes
                    }),
            )
            .child(
                h_flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        Button::new("food-macros-refresh")
                            .icon(LucideIcon::RefreshCw)
                            .label("Recalculate")
                            .tooltip("Recalculate macros")
                            .on_click(move |_, window, cx| {
                                window.remove_window();
                                let _ = food.update(cx, |this, cx| match &refresh_kind {
                                    RefreshTarget::Day(day) => {
                                        this.refresh_day_macros(day.clone(), cx);
                                    }
                                    RefreshTarget::Range { from, to } => {
                                        this.refresh_range_macros(from.clone(), to.clone(), cx);
                                    }
                                });
                            }),
                    )
                    .child(
                        Button::new("food-macros-close")
                            .icon(LucideIcon::X)
                            .label("Close")
                            .tooltip("Close")
                            .on_click(|_, window, _| window.remove_window()),
                    ),
            );
        let content = v_flex()
            .child(crate::dialog_chrome::title_bar(
                self.title.clone(),
                window,
                cx,
            ))
            .child(body);
        crate::dialog_chrome::fit_height(content, 720., window, cx).into_any_element()
    }
}

#[derive(Clone)]
enum RefreshTarget {
    Day(String),
    Range { from: String, to: String },
}

fn macro_row(
    label: &str,
    value: Option<f64>,
    norm: Option<f64>,
    unit: &str,
    fiber: bool,
    dark: bool,
) -> impl IntoElement {
    let tone = if fiber {
        fiber_tone(value, norm)
    } else {
        macro_tone(value.unwrap_or(0.0), norm.unwrap_or(0.0))
    };
    let text = match (value, norm) {
        (Some(value), Some(norm)) if !(fiber && (value <= 0.0 && norm <= 0.0)) => {
            format_vs_norm(value, norm, unit)
        }
        _ => "—".into(),
    };
    let (icon, icon_color) = match tone {
        "good" => (LucideIcon::CircleCheck, rgb(0x15_80_3D)),
        "warn" => (LucideIcon::TriangleAlert, rgb(0xA1_62_07)),
        "bad" => (LucideIcon::CircleX, rgb(0xB9_1C_1C)),
        _ => (LucideIcon::Minus, rgb(0x6B_72_80)),
    };
    let text_color = match tone {
        "warn" => rgb(0xA1_62_07),
        "bad" => rgb(0xB9_1C_1C),
        _ => {
            if dark {
                rgb(0xF3_F3_F3)
            } else {
                rgb(0x11_11_11)
            }
        }
    };
    h_flex()
        .w_full()
        .gap_2()
        .items_center()
        .child(Icon::new(icon).with_size(px(16.)).text_color(icon_color))
        .child(div().w(px(72.)).text_sm().child(label.to_string()))
        .child(
            div()
                .flex_1()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(text_color)
                .child(text),
        )
}

fn format_vs_norm(value: f64, norm: f64, unit: &str) -> String {
    if norm > 0.0 {
        let pct = value / norm * 100.0;
        format!("{value:.1} {unit} / norm {norm:.1} {unit} ({pct:.0}% of norm)")
    } else {
        format!("{value:.1} {unit} / norm {norm:.1} {unit}")
    }
}

fn macro_tone(value: f64, norm: f64) -> &'static str {
    if norm <= 0.0 {
        return "neutral";
    }
    let pct = value / norm * 100.0;
    if (75.0..=125.0).contains(&pct) {
        "good"
    } else if (60.0..=150.0).contains(&pct) {
        "warn"
    } else {
        "bad"
    }
}

fn fiber_tone(value: Option<f64>, norm: Option<f64>) -> &'static str {
    let (Some(value), Some(norm)) = (value, norm) else {
        return "neutral";
    };
    if norm <= 0.0 {
        return "neutral";
    }
    let pct = value / norm * 100.0;
    if pct >= 75.0 {
        "good"
    } else if pct >= 60.0 {
        "warn"
    } else {
        "bad"
    }
}

fn open_macros_window(cx: &mut App, dark: bool, title: String, view: MacrosView) {
    let bounds = Bounds::centered(None, size(px(640.), px(720.)), cx);
    let window_title = title;
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::resizable_window_options(bounds, window_title.clone()),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, cx, &window_title);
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
            cx.new(|_| view)
        },
    );
}

/// Show saved day macros against the AI norms.
pub fn show_day_macros(
    cx: &mut App,
    food: Entity<FoodView>,
    dark: bool,
    day: &str,
    analysis: DayMacros,
    status: &str,
) {
    let title = format!("Day macros — {day}");
    open_macros_window(
        cx,
        dark,
        title.clone(),
        MacrosView {
            title,
            kind: MacrosKind::Day {
                day: day.to_string(),
                analysis,
            },
            status: status.to_string(),
            dark,
            english: false,
            food,
        },
    );
}

/// Show a saved period macros summary.
pub fn show_range_macros(
    cx: &mut App,
    food: Entity<FoodView>,
    dark: bool,
    from: &str,
    to: &str,
    analysis: RangeMacros,
    status: &str,
) {
    let title = format!("Period macros — {from} … {to}");
    open_macros_window(
        cx,
        dark,
        title.clone(),
        MacrosView {
            title,
            kind: MacrosKind::Range {
                from: from.to_string(),
                to: to.to_string(),
                analysis,
            },
            status: status.to_string(),
            dark,
            english: false,
            food,
        },
    );
}
