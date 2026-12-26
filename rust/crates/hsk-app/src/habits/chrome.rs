//! Habit tracker chrome matching Python `dashboard_widgets`.

use std::rc::Rc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::identity_menu::{div, h_flex, v_flex};
use crate::soft_calendar::{days_in_month, CivilDate};

/// Short month names used by the Python dashboard calendar title.
pub const MONTHS_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

const WEEKDAY_LETTERS: [&str; 7] = ["M", "T", "W", "T", "F", "S", "S"];

/// Lucide ID for a habit, preferring the stored icon then the emoji map.
pub fn habit_lucide_name(icon_lucide: &str, emoji: &str) -> Option<&'static str> {
    let stored = icon_lucide.trim();
    if !stored.is_empty() {
        if let Some(name) = lucide_from_id(stored) {
            return Some(name);
        }
    }
    emoji_to_lucide(emoji.trim())
}

/// Lucide IDs the habit editor can store.
pub fn habit_lucide_choices() -> &'static [&'static str] {
    &[
        "circle-check",
        "person-standing",
        "footprints",
        "bike",
        "dumbbell",
        "leaf",
        "activity",
        "droplet",
        "salad",
        "apple",
        "coffee",
        "library",
        "pencil",
        "brain",
        "moon",
        "moon-star",
        "sunrise",
        "broom",
        "shopping-basket",
        "pill",
        "syringe",
        "smile",
        "wind",
        "eye",
        "bath",
        "headphones",
        "music",
        "palette",
        "camera",
        "laptop",
        "mail",
        "phone",
        "wallet",
        "shopping-cart",
        "sprout",
        "tree-deciduous",
        "dog",
        "cat",
        "heart",
        "flame",
        "star",
        "target",
        "pin",
        "calendar",
        "clock",
        "notebook-pen",
        "notebook",
        "book-open",
        "book",
        "puzzle",
        "gamepad-2",
        "volleyball",
        "circle",
        "waves",
        "cake",
        "landmark",
        "globe",
        "languages",
        "hammer",
        "wrench",
        "printer",
        "briefcase",
        "building-2",
        "thermometer",
        "hospital",
    ]
}

/// Lucide glyph for a mapped habit icon ID.
pub fn habit_lucide_icon(name: &str) -> LucideIcon {
    match name {
        "circle-check" => LucideIcon::CircleCheck,
        "person-standing" => LucideIcon::PersonStanding,
        "footprints" => LucideIcon::Footprints,
        "bike" => LucideIcon::Bike,
        "dumbbell" => LucideIcon::Dumbbell,
        "leaf" => LucideIcon::Leaf,
        "activity" => LucideIcon::Activity,
        "droplet" => LucideIcon::Droplet,
        "salad" => LucideIcon::Salad,
        "apple" => LucideIcon::Apple,
        "coffee" => LucideIcon::Coffee,
        "library" => LucideIcon::Library,
        "pencil" => LucideIcon::Pencil,
        "brain" => LucideIcon::Brain,
        "moon" => LucideIcon::Moon,
        "moon-star" => LucideIcon::MoonStar,
        "sunrise" => LucideIcon::Sunrise,
        "broom" => LucideIcon::Broom,
        "shopping-basket" => LucideIcon::ShoppingBasket,
        "pill" => LucideIcon::Pill,
        "syringe" => LucideIcon::Syringe,
        "smile" => LucideIcon::Heart,
        "wind" => LucideIcon::Wind,
        "eye" => LucideIcon::Eye,
        "bath" => LucideIcon::Bath,
        "headphones" => LucideIcon::Headphones,
        "music" => LucideIcon::Music,
        "palette" => LucideIcon::Palette,
        "camera" => LucideIcon::Camera,
        "laptop" => LucideIcon::Laptop,
        "mail" => LucideIcon::Mail,
        "phone" => LucideIcon::Phone,
        "wallet" => LucideIcon::Wallet,
        "shopping-cart" => LucideIcon::ShoppingCart,
        "sprout" => LucideIcon::Sprout,
        "tree-deciduous" => LucideIcon::TreeDeciduous,
        "dog" => LucideIcon::Dog,
        "cat" => LucideIcon::Cat,
        "heart" => LucideIcon::Heart,
        "flame" => LucideIcon::Flame,
        "star" => LucideIcon::Star,
        "target" => LucideIcon::Target,
        "pin" => LucideIcon::Pin,
        "calendar" => LucideIcon::Calendar,
        "clock" => LucideIcon::Clock,
        "notebook-pen" => LucideIcon::NotebookPen,
        "notebook" => LucideIcon::Notebook,
        "book-open" => LucideIcon::BookOpen,
        "book" => LucideIcon::Book,
        "puzzle" => LucideIcon::Puzzle,
        "gamepad-2" => LucideIcon::Gamepad2,
        "volleyball" => LucideIcon::Volleyball,
        "circle" => LucideIcon::Circle,
        "waves" => LucideIcon::Activity,
        "cake" => LucideIcon::Cake,
        "landmark" => LucideIcon::Landmark,
        "globe" => LucideIcon::Globe,
        "languages" => LucideIcon::Languages,
        "hammer" => LucideIcon::Hammer,
        "wrench" => LucideIcon::Wrench,
        "printer" => LucideIcon::Printer,
        "briefcase" => LucideIcon::Briefcase,
        "building-2" => LucideIcon::Building2,
        "thermometer" => LucideIcon::Thermometer,
        "hospital" => LucideIcon::Hospital,
        _ => LucideIcon::CircleCheck,
    }
}

/// Stroke color for a habit Lucide ID.
pub fn habit_lucide_color(name: &str) -> Hsla {
    let hex =
        match name {
            "circle-check" | "leaf" | "salad" | "sprout" | "wallet" | "volleyball"
            | "shield-plus" => 0x2E_7D_32,
            "person-standing" | "footprints" | "coffee" | "pencil" | "notebook-pen" | "palette"
            | "shopping-cart" | "dog" | "flame" | "activity" | "mouth" => 0xE6_51_00,
            "bike" | "droplet" | "library" | "book-open" | "book" | "eye" | "headphones"
            | "music" | "mail" | "calendar" | "gamepad-2" | "waves" | "landmark" | "globe"
            | "languages" => 0x15_65_C0,
            "dumbbell" | "apple" | "pill" | "syringe" | "heart" | "target" | "pin"
            | "thermometer" | "hospital" => 0xC6_28_28,
            "moon" | "moon-star" | "wind" | "bath" | "puzzle" => 0x00_89_7B,
            "brain" | "broom" | "camera" | "laptop" | "clock" | "hammer" | "wrench" | "printer" => {
                0x3D_8F_AD
            }
            "sunrise" | "smile" | "cat" | "star" | "cake" => 0xC4_9A_2A,
            "tree-deciduous" | "phone" | "briefcase" | "building-2" | "circle" => 0x43_A0_47,
            _ => 0x3A_78_BC,
        };
    rgb(hex).into()
}

/// Circular habit badge with a Lucide glyph or emoji fallback.
pub fn habit_badge(
    habit_id: i64,
    emoji: &str,
    icon_lucide: &str,
    size: f32,
    fallback_text: Hsla,
) -> impl IntoElement {
    let lucide = habit_lucide_name(icon_lucide, emoji);
    let (fill, stroke) = if let Some(name) = lucide {
        let stroke = habit_lucide_color(name);
        let mut fill = stroke;
        fill.a = 0.16;
        (fill, stroke)
    } else {
        let fill = pastel_for_habit(habit_id);
        (fill, fallback_text)
    };
    div()
        .w(px(size))
        .h(px(size))
        .rounded_full()
        .bg(fill)
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(if let Some(name) = lucide {
            Icon::new(habit_lucide_icon(name))
                .text_color(stroke)
                .into_any_element()
        } else {
            div()
                .text_sm()
                .child(if emoji.trim().is_empty() {
                    "★".to_string()
                } else {
                    emoji.to_string()
                })
                .into_any_element()
        })
}

/// Dashboard-style day circle: empty disk, not-done X, done check, or a number.
pub fn day_circle(value: Option<i64>, size: f32, muted: bool, dark: bool) -> impl IntoElement {
    let accent: Hsla = rgb(0x3A_78_BC).into();
    let success: Hsla = rgb(0x2E_7D_32).into();
    let missed: Hsla = if dark {
        hexa(0xCC_58_4C, 0.72)
    } else {
        hexa(0xCC_58_4C, 0.55)
    };
    let absent = if dark {
        hexa(0xFF_FF_FF, if muted { 0.10 } else { 0.16 })
    } else {
        hexa(0x5C_63_70, if muted { 0.10 } else { 0.14 })
    };
    let on_fill: Hsla = rgb(0xFF_FF_FF).into();
    let state = match value {
        None => "absent",
        Some(0) => "zero",
        Some(1) => "one",
        Some(_) => "number",
    };
    div()
        .w(px(size))
        .h(px(size))
        .rounded_full()
        .bg(match state {
            "zero" => missed,
            "one" => accent,
            "number" => success,
            _ => absent,
        })
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(match state {
            "zero" => Icon::new(LucideIcon::X)
                .text_color(on_fill)
                .into_any_element(),
            "one" => Icon::new(LucideIcon::Check)
                .text_color(on_fill)
                .into_any_element(),
            "number" => div()
                .text_xs()
                .text_color(on_fill)
                .child(value.unwrap_or(0).to_string())
                .into_any_element(),
            _ => div().into_any_element(),
        })
}

/// Week progress ring used above the habit list.
pub fn progress_ring(ratio: f32, size: f32, accent: Hsla, track: Hsla) -> impl IntoElement {
    let ratio = ratio.clamp(0.0, 1.0);
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let cx = f32::from(bounds.origin.x) + width / 2.0;
            let cy = f32::from(bounds.origin.y) + height / 2.0;
            let radius = width.min(height) / 2.0 - 3.0;
            paint_arc(window, cx, cy, radius, 0.0, 1.0, track, 3.0);
            if ratio > 0.0 {
                paint_arc(window, cx, cy, radius, -0.25, ratio, accent, 3.2);
            }
        },
    )
    .w(px(size))
    .h(px(size))
}

/// Metric card used on the dashboard detail pane.
pub fn stat_card(
    icon: &str,
    title: &str,
    value: &str,
    hint: &str,
    accent: Hsla,
    tile: Hsla,
    border: Hsla,
    text: Hsla,
    muted: Hsla,
) -> impl IntoElement {
    v_flex()
        .id(SharedString::from(format!("hab-stat-{title}")))
        .flex_1()
        .min_w(px(140.))
        .p_2()
        .gap_1()
        .rounded_md()
        .bg(tile)
        .border_1()
        .border_color(border)
        .tooltip(crate::tooltip::hover(hint.to_string()))
        .child(
            h_flex()
                .gap_1()
                .items_start()
                .child(div().text_xs().text_color(accent).child(icon.to_string()))
                .child(div().text_xs().text_color(muted).child(title.to_string())),
        )
        .child(div().text_lg().text_color(text).child(value.to_string()))
}

/// Calendar weekday letters `M T W T F S S`.
pub fn weekday_letters(muted: Hsla) -> impl IntoElement {
    h_flex()
        .w_full()
        .children(WEEKDAY_LETTERS.iter().map(|name| {
            div()
                .flex_1()
                .text_xs()
                .text_color(muted)
                .flex()
                .justify_center()
                .child(*name)
        }))
}

fn paint_arc(
    window: &mut Window,
    cx: f32,
    cy: f32,
    radius: f32,
    start_turns: f32,
    turns: f32,
    color: Hsla,
    width: f32,
) {
    let steps = ((turns.abs() * 48.0).ceil() as i32).max(8);
    let mut builder = PathBuilder::stroke(px(width));
    for index in 0..=steps {
        let t = start_turns + turns * (index as f32) / (steps as f32);
        let angle = t * std::f32::consts::TAU;
        let point = point(px(cx + radius * angle.cos()), px(cy + radius * angle.sin()));
        if index == 0 {
            builder.move_to(point);
        } else {
            builder.line_to(point);
        }
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

fn pastel_for_habit(habit_id: i64) -> Hsla {
    const COLORS: [u32; 8] = [
        0xFC_E7_F3, 0xFF_ED_D5, 0xCC_FB_F1, 0xDB_EA_FE, 0xED_E9_FE, 0xDC_FC_E7, 0xFE_F3_C7,
        0xE0_E7_FF,
    ];
    rgb(COLORS[(habit_id.unsigned_abs() as usize) % COLORS.len()]).into()
}

fn hexa(hex: u32, a: f32) -> Hsla {
    let mut color = rgb(hex);
    color.a = a;
    color.into()
}

/// Sunday-start weekday index: Sunday is 0.
pub fn weekday_sun0(date: CivilDate, weekday_mon0: impl Fn(CivilDate) -> u32) -> u32 {
    (weekday_mon0(date) + 1) % 7
}

const HEAT_CELL: f32 = 14.;
const HEAT_GAP: f32 = 3.;

/// GitHub/LeetCode-style month blocks for a date range.
pub fn contribution_heatmap(
    start: CivilDate,
    end: CivilDate,
    weekday_sun0: impl Fn(CivilDate) -> u32,
    fill: impl Fn(CivilDate) -> (Hsla, bool),
    muted: Hsla,
    empty: Hsla,
) -> impl IntoElement {
    contribution_heatmap_ex(
        start,
        end,
        weekday_sun0,
        fill,
        muted,
        empty,
        None,
        muted,
        Rc::new(|_, _, _| {}),
        false,
    )
}

/// Heatmap that can highlight and select a day, matching Python TickTick.
pub fn contribution_heatmap_ex(
    start: CivilDate,
    end: CivilDate,
    weekday_sun0: impl Fn(CivilDate) -> u32,
    fill: impl Fn(CivilDate) -> (Hsla, bool),
    muted: Hsla,
    empty: Hsla,
    selected: Option<String>,
    accent: Hsla,
    on_day: Rc<dyn Fn(String, &mut Window, &mut App)>,
    interactive: bool,
) -> impl IntoElement {
    let mut months = h_flex().gap(px(10.)).items_start();
    let mut month_cursor = CivilDate::new(start.year, start.month, 1);
    loop {
        let month_start = if month_cursor.year == start.year && month_cursor.month == start.month {
            start
        } else {
            CivilDate::new(month_cursor.year, month_cursor.month, 1)
        };
        let last_day = days_in_month(month_cursor.year, month_cursor.month);
        let month_end = if month_cursor.year == end.year && month_cursor.month == end.month {
            end
        } else {
            CivilDate::new(month_cursor.year, month_cursor.month, last_day)
        };
        if month_start.format() > end.format() {
            break;
        }
        let mut columns = h_flex().gap(px(HEAT_GAP));
        let mut day = month_start;
        let mut first_col = true;
        while day.format() <= month_end.format() {
            let mut col = v_flex().gap(px(HEAT_GAP));
            if first_col {
                for _ in 0..weekday_sun0(day) {
                    col = col.child(div().w(px(HEAT_CELL)).h(px(HEAT_CELL)));
                }
                first_col = false;
            }
            loop {
                let (color, outline) = fill(day);
                let date = day.format();
                let is_selected = selected.as_deref() == Some(date.as_str());
                let click = on_day.clone();
                col = col.child(
                    div()
                        .id(SharedString::from(format!("hab-heat-{date}")))
                        .w(px(HEAT_CELL))
                        .h(px(HEAT_CELL))
                        .rounded_sm()
                        .bg(if outline { empty } else { color })
                        .when(outline, |el| el.border_1().border_color(muted))
                        .when(is_selected, |el| el.border_1().border_color(accent))
                        .when(interactive, |el| {
                            el.cursor_pointer().on_click(move |_, window, cx| {
                                click(date.clone(), window, cx);
                            })
                        }),
                );
                let saturday = weekday_sun0(day) == 6;
                day = day.add_days(1);
                if saturday || day.format() > month_end.format() {
                    break;
                }
            }
            columns = columns.child(col);
        }
        months = months.child(
            v_flex()
                .gap(px(HEAT_GAP))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(MONTHS_SHORT[(month_cursor.month as usize).saturating_sub(1)]),
                )
                .child(columns),
        );
        if month_cursor.year == end.year && month_cursor.month == end.month {
            break;
        }
        month_cursor = month_cursor.add_months(1);
    }
    let mut gutter = v_flex().gap(px(HEAT_GAP)).pt(px(18.));
    for label in ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"] {
        gutter = gutter.child(
            div()
                .h(px(HEAT_CELL))
                .w(px(28.))
                .text_xs()
                .text_color(muted)
                .child(label),
        );
    }
    h_flex().gap_1().items_start().child(gutter).child(months)
}

/// Color swatch and caption used by heatmap and timeline legends.
pub fn legend_swatch(label: &str, fill: Hsla, muted: Hsla) -> impl IntoElement {
    h_flex()
        .gap_1()
        .items_center()
        .child(div().size(px(12.)).rounded_sm().bg(fill))
        .child(div().text_xs().text_color(muted).child(label.to_string()))
}

/// Compact metric used on Charts and TickTick.
pub fn metric_chip(label: &str, value: &str, muted: Hsla, text: Hsla) -> impl IntoElement {
    v_flex()
        .gap_0()
        .child(div().text_xs().text_color(muted).child(label.to_string()))
        .child(
            div()
                .text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(text)
                .child(value.to_string()),
        )
}

fn lucide_from_id(name: &str) -> Option<&'static str> {
    Some(match name {
        "circle-check" => "circle-check",
        "person-standing" => "person-standing",
        "footprints" => "footprints",
        "bike" => "bike",
        "dumbbell" => "dumbbell",
        "leaf" => "leaf",
        "activity" => "activity",
        "droplet" => "droplet",
        "salad" => "salad",
        "apple" => "apple",
        "coffee" => "coffee",
        "library" => "library",
        "pencil" => "pencil",
        "brain" => "brain",
        "moon" => "moon",
        "moon-star" => "moon-star",
        "sunrise" => "sunrise",
        "broom" => "broom",
        "shopping-basket" => "shopping-basket",
        "pill" => "pill",
        "syringe" => "syringe",
        "smile" => "smile",
        "wind" => "wind",
        "eye" => "eye",
        "bath" => "bath",
        "headphones" => "headphones",
        "music" => "music",
        "palette" => "palette",
        "camera" => "camera",
        "laptop" => "laptop",
        "mail" => "mail",
        "phone" => "phone",
        "wallet" => "wallet",
        "shopping-cart" => "shopping-cart",
        "sprout" => "sprout",
        "tree-deciduous" => "tree-deciduous",
        "dog" => "dog",
        "cat" => "cat",
        "heart" => "heart",
        "flame" => "flame",
        "star" => "star",
        "target" => "target",
        "pin" => "pin",
        "calendar" => "calendar",
        "clock" => "clock",
        "notebook-pen" => "notebook-pen",
        "notebook" => "notebook",
        "book-open" => "book-open",
        "book" => "book",
        "puzzle" => "puzzle",
        "gamepad-2" => "gamepad-2",
        "volleyball" => "volleyball",
        "circle" => "circle",
        "waves" => "waves",
        "cake" => "cake",
        "landmark" => "landmark",
        "globe" => "globe",
        "languages" => "languages",
        "hammer" => "hammer",
        "wrench" => "wrench",
        "printer" => "printer",
        "briefcase" => "briefcase",
        "building-2" => "building-2",
        "thermometer" => "thermometer",
        "hospital" => "hospital",
        _ => return None,
    })
}

fn emoji_to_lucide(emoji: &str) -> Option<&'static str> {
    Some(match emoji {
        "✅" => "circle-check",
        "🏃" => "person-standing",
        "🚶" => "footprints",
        "🚴" => "bike",
        "🏋️" | "🏋" | "💪" => "dumbbell",
        "🧘" => "leaf",
        "🤸" => "activity",
        "💧" => "droplet",
        "🥗" => "salad",
        "🍎" => "apple",
        "☕" => "coffee",
        "📚" => "library",
        "✍️" | "✍" => "pencil",
        "🧠" => "brain",
        "💤" => "moon",
        "🌅" => "sunrise",
        "🌙" => "moon-star",
        "🧹" => "broom",
        "🧺" => "shopping-basket",
        "💊" => "pill",
        "💉" => "syringe",
        "🦷" => "smile",
        "👃" => "wind",
        "👁️" | "👁" => "eye",
        "🧴" => "bath",
        "🎧" => "headphones",
        "🎸" => "music",
        "🎨" => "palette",
        "📷" => "camera",
        "💻" => "laptop",
        "📧" => "mail",
        "📞" => "phone",
        "💰" => "wallet",
        "🛒" => "shopping-cart",
        "🌱" => "sprout",
        "🌳" => "tree-deciduous",
        "🐶" => "dog",
        "🐱" => "cat",
        "❤️" | "❤" => "heart",
        "🔥" => "flame",
        "⭐" => "star",
        "🎯" => "target",
        "📌" => "pin",
        "🗓️" | "🗓" => "calendar",
        "⏰" => "clock",
        "📝" => "notebook-pen",
        "📓" => "notebook",
        "📖" => "book-open",
        "📕" => "book",
        "🧩" => "puzzle",
        "🎮" => "gamepad-2",
        "⚽" => "volleyball",
        "🎾" => "circle",
        "🏊" => "waves",
        "🎂" => "cake",
        "🗽" => "landmark",
        "🌐" => "globe",
        "🔤" | "🇬🇧" | "🇺🇸" => "languages",
        "🔨" | "🧰" => "hammer",
        "🔧" | "🛠️" | "🛠" => "wrench",
        "🖨️" | "🖨" => "printer",
        "💼" => "briefcase",
        "🏢" => "building-2",
        "🤒" => "thermometer",
        "🏥" => "hospital",
        _ => return None,
    })
}
