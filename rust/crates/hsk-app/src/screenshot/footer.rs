//! Footer actions of the screenshot editor.
//!
//! The footer stays one row: actions that do not fit move to the More menu.

use std::rc::Rc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _, DropdownButton};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::theme::Theme;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::export::{Format, FORMATS};
use super::preview::PreviewView;
use crate::identity_menu::{div, h_flex};

pub const FOOTER_PX: f32 = 48.;
const GAP: f32 = 6.;
const PADDING: f32 = 8.;
const STATUS_MAX: f32 = 360.;
const MORE_W: f32 = 36.;
/// Icon, inner gap, side padding, and border of a labeled button.
const BUTTON_EXTRA: f32 = 54.;
const ARROW_W: f32 = 34.;

type Run = Rc<dyn Fn(&mut PreviewView, &mut Window, &mut Context<PreviewView>)>;

struct MenuEntry {
    label: &'static str,
    icon: LucideIcon,
    run: Run,
}

/// One footer button with an optional menu behind its arrow.
struct Action {
    id: &'static str,
    label: &'static str,
    icon: LucideIcon,
    tip: &'static str,
    run: Run,
    menu: Vec<MenuEntry>,
}

fn run(action: impl Fn(&mut PreviewView, &mut Window, &mut Context<PreviewView>) + 'static) -> Run {
    Rc::new(action)
}

fn entry(label: &'static str, icon: LucideIcon, run: Run) -> MenuEntry {
    MenuEntry { label, icon, run }
}

fn format_menu(
    save: fn(&mut PreviewView, Format, &mut Window, &mut Context<PreviewView>),
) -> Vec<MenuEntry> {
    FORMATS
        .map(|format| {
            entry(
                format.title(),
                LucideIcon::FileImage,
                run(move |view, window, cx| save(view, format, window, cx)),
            )
        })
        .into()
}

fn recognize(label: &'static str, icon: LucideIcon, action: &'static str) -> MenuEntry {
    entry(
        label,
        icon,
        run(move |view, window, cx| view.run_ai(action, None, window, cx)),
    )
}

fn actions(several: bool) -> Vec<Action> {
    let mut actions = vec![
        Action {
            id: "shot-copy",
            label: "Copy to Clipboard",
            icon: LucideIcon::ClipboardCopy,
            tip: "Copy the screenshot with its annotations",
            run: run(|view, _, cx| view.copy_to_clipboard(cx)),
            menu: Vec::new(),
        },
        Action {
            id: "shot-save-desktop",
            label: "Save to desktop",
            icon: LucideIcon::Monitor,
            tip: "Save as YYYY-MM-DD_NN in Desktop/Screenshots. Choose PNG, JPEG, or AVIF.",
            run: run(|view, window, cx| view.save_to_desktop(Format::Png, window, cx)),
            menu: format_menu(PreviewView::save_to_desktop),
        },
    ];
    if several {
        actions.push(Action {
            id: "shot-save-all",
            label: "Save all to desktop",
            icon: LucideIcon::Images,
            tip: "Save every open screenshot to Desktop/Screenshots.",
            run: run(|view, window, cx| view.save_all_to_desktop(Format::Png, window, cx)),
            menu: format_menu(PreviewView::save_all_to_desktop),
        });
    }
    actions.extend([
        Action {
            id: "shot-save-as",
            label: "Save as…",
            icon: LucideIcon::Save,
            tip: "Choose a format, then pick where to save the screenshot.",
            run: run(|view, window, cx| view.save_as(Format::Png, window, cx)),
            menu: format_menu(PreviewView::save_as),
        },
        Action {
            id: "shot-ask",
            label: "Ask AI",
            icon: LucideIcon::MessageCircleQuestionMark,
            tip:
                "Send the screenshot to AI for an answer. Main: send now. Arrow: add a note first.",
            run: run(|view, window, cx| view.run_ai("OnAskScreenshotWithAI", None, window, cx)),
            menu: vec![
                recognize(
                    "Ask AI",
                    LucideIcon::MessageCircleQuestionMark,
                    "OnAskScreenshotWithAI",
                ),
                entry(
                    "Ask with note…",
                    LucideIcon::MessageSquarePlus,
                    run(|view, _, cx| view.ask_with_note(cx)),
                ),
            ],
        },
        Action {
            id: "shot-recognize",
            label: "Recognize",
            icon: LucideIcon::ScanText,
            tip: "Recognize text or a table. Main: AI text. Arrow: AI, OCR, or translate.",
            run: run(|view, window, cx| view.run_ai("OnRecognizeTextWithAI", None, window, cx)),
            menu: vec![
                recognize(
                    "Recognize text (AI)",
                    LucideIcon::Sparkles,
                    "OnRecognizeTextWithAI",
                ),
                recognize(
                    "Recognize table (AI)",
                    LucideIcon::Table,
                    "OnRecognizeTableWithAI",
                ),
                recognize(
                    "Recognize text (OCR)",
                    LucideIcon::ScanText,
                    "OnRecognizeTextWithOcr",
                ),
                recognize(
                    "OCR + translate",
                    LucideIcon::Languages,
                    "OnScreenshotRegionTranslate",
                ),
            ],
        },
        Action {
            id: "shot-reduce",
            label: "Reduce size",
            icon: LucideIcon::Shrink,
            tip: "Reduce the screenshot pixel size. Main: half. Arrow: 1024 px or custom.",
            run: run(|view, _, cx| view.reduce_half(cx)),
            menu: vec![
                entry(
                    "Half size",
                    LucideIcon::Shrink,
                    run(|view, _, cx| view.reduce_half(cx)),
                ),
                entry(
                    "Max 1024 px",
                    LucideIcon::Scaling,
                    run(|view, _, cx| view.reduce_max_side(cx)),
                ),
                entry(
                    "Custom size…",
                    LucideIcon::Proportions,
                    run(|view, _, cx| view.reduce_custom(cx)),
                ),
            ],
        },
        Action {
            id: "shot-print",
            label: "Print",
            icon: LucideIcon::Printer,
            tip: "Print the screenshot (Ctrl+P)",
            run: run(|view, _, cx| view.print(cx)),
            menu: Vec::new(),
        },
    ]);
    actions
}

/// How many leading buttons fit next to OK, and to More when some do not.
fn visible_count(widths: &[f32], ok: f32, room: f32) -> usize {
    let total = |count: usize| {
        let more = if count < widths.len() {
            MORE_W + GAP
        } else {
            0.
        };
        widths[..count].iter().map(|width| width + GAP).sum::<f32>() + more + ok
    };
    (0..=widths.len())
        .rev()
        .find(|count| total(*count) <= room)
        .unwrap_or(0)
}

fn text_width(text: &str, window: &Window) -> f32 {
    let run = TextRun {
        len: text.len(),
        font: font(crate::fonts::UI_FONT_FAMILY),
        color: black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window
        .text_system()
        .shape_line(text.to_string().into(), px(16.), &[run], None);
    f32::from(line.width)
}

fn menu_item(
    label: &'static str,
    icon: LucideIcon,
    run: Run,
    view: Entity<PreviewView>,
) -> PopupMenuItem {
    crate::app_menu::view_item(label, icon, view, move |this, window, cx| {
        run(this, window, cx);
    })
}

/// Footer with the status text and every action that fits into `width`.
pub fn render(
    status: SharedString,
    several: bool,
    width: f32,
    view: &Entity<PreviewView>,
    window: &Window,
) -> impl IntoElement {
    let actions = actions(several);
    let widths: Vec<f32> = actions
        .iter()
        .map(|action| {
            let arrow = if action.menu.is_empty() { 0. } else { ARROW_W };
            text_width(action.label, window) + BUTTON_EXTRA + arrow
        })
        .collect();
    let ok_width = text_width("OK", window) + BUTTON_EXTRA;
    let status_width = if status.is_empty() {
        0.
    } else {
        text_width(&status, window).min(STATUS_MAX) + GAP
    };
    let room = width - PADDING * 2. - status_width;
    let shown = visible_count(&widths, ok_width, room);
    let mut row = h_flex()
        .w_full()
        .h(px(FOOTER_PX))
        .px(px(PADDING))
        .gap(px(GAP))
        .items_center()
        .overflow_hidden()
        .child(
            div().flex_1().min_w_0().child(
                div()
                    .max_w(px(STATUS_MAX))
                    .text_sm()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .child(status),
            ),
        );
    let mut hidden = actions;
    let visible: Vec<Action> = hidden.drain(..shown).collect();
    for action in visible {
        row = row.child(action_button(action, view));
    }
    row.when(!hidden.is_empty(), |row| {
        row.child(more_button(Rc::new(hidden), view))
    })
    .child(
        Button::new("shot-ok")
            .primary()
            .icon(LucideIcon::CircleCheck)
            .label("OK")
            .tooltip("Close this screenshot")
            .on_click({
                let view = view.clone();
                move |_, window, cx| {
                    view.update(cx, |view, cx| view.close_current_tab(window, cx));
                }
            }),
    )
}

fn action_button(action: Action, view: &Entity<PreviewView>) -> AnyElement {
    let main = {
        let (view, run) = (view.clone(), action.run);
        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            view.update(cx, |view, cx| run(view, window, cx));
        }
    };
    let button = Button::new(action.id)
        .icon(action.icon)
        .label(action.label)
        .tooltip(action.tip)
        .on_click(main);
    if action.menu.is_empty() {
        return button.into_any_element();
    }
    let (view, entries) = (view.clone(), action.menu);
    DropdownButton::new(SharedString::from(format!("{}-split", action.id)))
        .button(button)
        .dropdown_menu_with_anchor(Anchor::BottomRight, move |menu, _, cx| {
            crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
            fill_menu(menu, &entries, &view)
        })
        .into_any_element()
}

fn fill_menu(menu: PopupMenu, entries: &[MenuEntry], view: &Entity<PreviewView>) -> PopupMenu {
    entries.iter().fold(menu, |menu, entry| {
        menu.item(menu_item(
            entry.label,
            entry.icon,
            Rc::clone(&entry.run),
            view.clone(),
        ))
    })
}

fn more_button(actions: Rc<Vec<Action>>, view: &Entity<PreviewView>) -> impl IntoElement {
    let view = view.clone();
    Button::new("shot-more")
        .icon(LucideIcon::Ellipsis)
        .tooltip("More")
        .dropdown_menu_with_anchor(Anchor::BottomRight, move |menu, window, cx| {
            crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
            let mut menu = menu;
            for (index, action) in actions.iter().enumerate() {
                let main = menu_item(
                    action.label,
                    action.icon,
                    Rc::clone(&action.run),
                    view.clone(),
                );
                if action.menu.is_empty() {
                    menu = menu.item(main);
                    continue;
                }
                let (actions, view) = (Rc::clone(&actions), view.clone());
                menu = menu.submenu_with_icon(
                    Some(crate::app_menu::menu_icon(action.icon)),
                    action.label,
                    window,
                    cx,
                    move |menu, _, _| {
                        let action = &actions[index];
                        let main = menu_item(
                            action.label,
                            action.icon,
                            Rc::clone(&action.run),
                            view.clone(),
                        );
                        fill_menu(menu.item(main).separator(), &action.menu, &view)
                    },
                );
            }
            menu
        })
}

#[cfg(test)]
mod tests {
    // `gpui_kit::*` brings its own `test` macro.
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn buttons_overflow_from_the_end() {
        let widths = [100., 100., 100.];
        assert_eq!(visible_count(&widths, 60., 1000.), 3);
        assert_eq!(visible_count(&widths, 60., 340.), 2);
        assert_eq!(visible_count(&widths, 60., 50.), 0);
    }

    #[test]
    fn save_all_needs_several_tabs() {
        let has = |several| {
            actions(several)
                .iter()
                .any(|item| item.id == "shot-save-all")
        };
        assert!(has(true));
        assert!(!has(false));
    }
}
