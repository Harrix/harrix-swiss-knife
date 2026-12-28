//! Python-parity shutter panel for region capture and the arrange-mode plate.

use std::rc::Rc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::{color, place_popup, popup_options, Overlay, OverlayResult};
use crate::identity_menu::{div, h_flex, v_flex};

const BUTTON: f32 = 40.;
const ICON: f32 = 24.;
const PAD: f32 = 6.;
const ROW_GAP: f32 = 6.;
const CONTROL_GAP: f32 = 8.;
const SWITCH_W: f32 = 44.;
const SWITCH_H: f32 = 26.;
const SWITCH_KNOB: f32 = 22.;
const LABEL_W: f32 = BUTTON + CONTROL_GAP + SWITCH_W;
const LABEL_LINE: f32 = 18.;
const CELL_GAP: f32 = 4.;
const RADIUS: f32 = 16.;
const EDGE: f32 = 12.;

const ARRANGE_TITLE: &str = "Screenshot arrange";
const ARRANGE_W: f32 = LABEL_W + PAD * 2.;
const ARRANGE_H: f32 = (BUTTON + CELL_GAP + LABEL_LINE) * 2. + ROW_GAP + PAD * 2.;

const EDIT_KEYS: [&str; 5] = [
    "←↑↓→ move 1 px",
    "Shift+arrows 10 px",
    "Ctrl+arrows resize",
    "Double-click W/H to type",
    "Enter confirm",
];

fn panel_fill() -> Hsla {
    color(0x28_28_28, 200)
}

fn icon_fill() -> Hsla {
    color(0xFF_FF_FF, 28)
}

fn label_color() -> Hsla {
    rgb(0xF2_F2_F2).into()
}

/// Icon, caption, and tooltip of one panel cell.
struct Cell {
    id: &'static str,
    icon: LucideIcon,
    label: &'static str,
    hint: &'static str,
}

impl Overlay {
    pub(super) fn render_shutter(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = self.render_panel(cx);
        let host = div().absolute().flex().flex_col();
        match self.panel_at {
            Some(at) => host.left(at.x).top(at.y),
            None => host.left(px(EDGE)).top_0().bottom_0().justify_center(),
        }
        .child(panel)
    }

    fn render_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let bounds_cell = Rc::clone(&self.panel_bounds);
        let collapsed = self.collapsed;
        let capture = !self.options.pick_region;
        let options = &self.options;
        v_flex()
            .id("shot-shutter")
            .relative()
            .gap(px(ROW_GAP))
            .p(px(PAD))
            .rounded(px(RADIUS))
            .bg(panel_fill())
            .occlude()
            .cursor(CursorStyle::OpenHand)
            .font_family(crate::fonts::UI_FONT_FAMILY)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    let origin = this.panel_bounds.get().origin;
                    this.panel_at = Some(origin);
                    this.panel_drag = Some(event.position - origin);
                    cx.notify();
                }),
            )
            .child(
                canvas(
                    move |bounds, _, _| bounds_cell.set(bounds),
                    |_, (), _, _| {},
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child(self.action_cell(
                if collapsed {
                    Cell {
                        id: "shot-collapse",
                        icon: LucideIcon::PanelLeftOpen,
                        label: "Expand",
                        hint: "Expand tools panel",
                    }
                } else {
                    Cell {
                        id: "shot-collapse",
                        icon: LucideIcon::PanelLeftClose,
                        label: "Collapse",
                        hint: "Collapse tools panel",
                    }
                },
                collapsed,
                cx,
                |this, _| this.collapsed = !this.collapsed,
            ))
            .when(!collapsed, |panel| {
                panel
                    .child(self.action_cell(
                        Cell {
                            id: "shot-desktop",
                            icon: LucideIcon::AppWindow,
                            label: "Desktop",
                            hint: "Desktop — interact with other windows (OpenBoard-style)",
                        },
                        false,
                        cx,
                        |this, cx| this.finish(OverlayResult::Arrange, cx),
                    ))
                    .when(capture, |panel| {
                        panel.child(self.toggle_cell(
                            Cell {
                                id: "shot-adjust",
                                icon: LucideIcon::Move,
                                label: "Adjust",
                                hint: "Adjust region after select (Enter confirms)",
                            },
                            options.adjust,
                            cx,
                            |this, _| this.options.adjust = !this.options.adjust,
                        ))
                    })
                    .child(self.toggle_cell(
                        Cell {
                            id: "shot-guides",
                            icon: LucideIcon::Ruler,
                            label: "Guides",
                            hint: "Composition guides: thirds, diagonal, size, and angle",
                        },
                        options.guides,
                        cx,
                        |this, _| {
                            this.options.guides = !this.options.guides;
                            this.size_edit = None;
                        },
                    ))
                    .when(capture, |panel| {
                        panel.child(self.toggle_cell(
                            Cell {
                                id: "shot-keep",
                                icon: LucideIcon::Eye,
                                label: "Show Harrix app",
                                hint: "Keep Harrix Swiss Knife windows visible in the screenshot",
                            },
                            options.keep_windows,
                            cx,
                            |this, cx| {
                                this.options.keep_windows = !this.options.keep_windows;
                                this.finish(OverlayResult::Retake, cx);
                            },
                        ))
                    })
                    .when(capture && !options.return_image, |panel| {
                        panel
                            .child(self.toggle_cell(
                                Cell {
                                    id: "shot-clip",
                                    icon: LucideIcon::ClipboardCopy,
                                    label: "Clipboard only",
                                    hint: "Clipboard only (skip preview)",
                                },
                                options.clipboard_only,
                                cx,
                                |this, _| {
                                    this.options.clipboard_only = !this.options.clipboard_only;
                                    this.options.ocr_translate = false;
                                },
                            ))
                            .child(self.toggle_cell(
                                Cell {
                                    id: "shot-ocr",
                                    icon: LucideIcon::Languages,
                                    label: "OCR + translate",
                                    hint: "OCR + translate (skip preview)",
                                },
                                options.ocr_translate,
                                cx,
                                |this, _| {
                                    this.options.ocr_translate = !this.options.ocr_translate;
                                    this.options.clipboard_only = false;
                                },
                            ))
                    })
                    .child(self.action_cell(
                        Cell {
                            id: "shot-cancel",
                            icon: LucideIcon::X,
                            label: "Cancel",
                            hint: if capture {
                                "Cancel screenshot"
                            } else {
                                "Cancel"
                            },
                        },
                        false,
                        cx,
                        |this, cx| this.finish(OverlayResult::Cancel, cx),
                    ))
                    .when(self.edit.is_some(), |panel| {
                        panel.child(
                            div()
                                .w(px(LABEL_W))
                                .px(px(8.))
                                .py(px(6.))
                                .rounded(px(8.))
                                .bg(icon_fill())
                                .text_color(label_color())
                                .text_size(px(12.))
                                .children(EDIT_KEYS.map(|line| div().child(line))),
                        )
                    })
            })
    }

    fn action_cell(
        &self,
        cell: Cell,
        centered: bool,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        let label = cell.label;
        v_flex()
            .when(centered, |cell| cell.items_center())
            .gap(px(CELL_GAP))
            .child(
                icon_plate(&cell, false).on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    on_click(this, cx);
                    cx.notify();
                })),
            )
            .child(cell_label(label, centered))
    }

    fn toggle_cell(
        &self,
        cell: Cell,
        checked: bool,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        let label = cell.label;
        v_flex()
            .gap(px(CELL_GAP))
            .child(
                h_flex()
                    .id(SharedString::from(format!("{}-row", cell.id)))
                    .gap(px(CONTROL_GAP))
                    .items_center()
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        on_click(this, cx);
                        cx.notify();
                    }))
                    .child(icon_plate(&cell, checked))
                    .child(switch_track(checked)),
            )
            .child(cell_label(label, false))
    }
}

/// Square icon button. A press on it never starts dragging the plate.
fn icon_plate(cell: &Cell, checked: bool) -> Stateful<Div> {
    gpui_kit::div()
        .id(cell.id)
        .w(px(BUTTON))
        .h(px(BUTTON))
        .rounded(px(10.))
        .border_1()
        .border_color(if checked {
            color(0x00_72_CA, 240)
        } else {
            color(0xFF_FF_FF, 45)
        })
        .bg(if checked {
            color(0x00_72_CA, 220)
        } else {
            icon_fill()
        })
        .hover(move |style| {
            style.bg(if checked {
                color(0x00_60_AB, 240)
            } else {
                color(0xFF_FF_FF, 55)
            })
        })
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .tooltip(crate::tooltip::hover(cell.hint))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            Icon::new(cell.icon.clone())
                .with_size(px(ICON))
                .text_color(rgb(if checked { 0xFF_FF_FF } else { 0xE8_E8_EA })),
        )
}

fn switch_track(checked: bool) -> impl IntoElement {
    let knob_x = if checked {
        SWITCH_W - SWITCH_KNOB - 2.
    } else {
        2.
    };
    div()
        .w(px(SWITCH_W))
        .h(px(SWITCH_H))
        .rounded(px(SWITCH_H / 2.))
        .bg(if checked {
            color(0x00_72_CA, 255)
        } else {
            color(0x5A_5A_5F, 230)
        })
        .relative()
        .child(
            div()
                .absolute()
                .left(px(knob_x))
                .top(px((SWITCH_H - SWITCH_KNOB) * 0.5))
                .w(px(SWITCH_KNOB))
                .h(px(SWITCH_KNOB))
                .rounded_full()
                .bg(rgb(if checked { 0xFF_FF_FF } else { 0x96_96_9B })),
        )
}

fn cell_label(label: &'static str, centered: bool) -> impl IntoElement {
    div()
        .w(px(LABEL_W))
        .min_h(px(LABEL_LINE))
        .line_height(px(LABEL_LINE))
        .text_size(px(12.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(label_color())
        .whitespace_nowrap()
        .when(centered, |text| text.text_center())
        .child(label)
}

type ArrangeDone = Rc<dyn Fn(bool, &mut App)>;

/// Small stay-on-top plate shown while the desktop can be rearranged.
struct ArrangeView {
    focus: FocusHandle,
    /// Pointer offset inside the window while the plate is dragged.
    grip: Option<(i32, i32)>,
    on_done: ArrangeDone,
}

/// Show the plate at the left center of the primary screen.
///
/// `on_done` receives `true` for Capture and `false` for Cancel or Escape.
pub fn open_arrange_window(cx: &mut App, on_done: impl Fn(bool, &mut App) + 'static) {
    let on_done: ArrangeDone = Rc::new(on_done);
    let Some(screen) = hsk_win::list_screens().into_iter().next() else {
        on_done(false, cx);
        return;
    };
    let center = (screen.x + screen.width / 2, screen.y + screen.height / 2);
    let (left, top, _, area_h) = hsk_win::screen_capture::work_area_at(center.0, center.1);
    let scale = hsk_win::scale_factor_at(center.0, center.1);
    let width = (ARRANGE_W * scale).ceil() as i32;
    let height = (ARRANGE_H * scale).ceil() as i32;
    let place = hsk_win::ScreenInfo {
        x: left + (EDGE * scale) as i32,
        y: top + (area_h - height) / 2,
        width,
        height,
        ..screen
    };
    let options = popup_options(
        ARRANGE_TITLE,
        &place,
        WindowBackgroundAppearance::Transparent,
    );
    let open = gpui_kit::open_window(options, cx, move |window, cx| {
        crate::fonts::apply_ui_font(cx);
        window.set_background_appearance(WindowBackgroundAppearance::Transparent);
        let view = cx.new(|cx| ArrangeView {
            focus: cx.focus_handle(),
            grip: None,
            on_done,
        });
        let focus = view.read(cx).focus.clone();
        window.focus(&focus, cx);
        view
    });
    cx.spawn(async move |cx| {
        let _ = open.await;
        let _ = cx.update(|_| {
            let _ = hsk_win::prepare_gpui_popup(ARRANGE_TITLE);
            place_popup(ARRANGE_TITLE, place.x, place.y, width, height);
            let radius = (RADIUS * scale).round() as i32;
            let _ =
                hsk_win::set_gpui_popup_regions(ARRANGE_TITLE, &[(0, 0, width, height, radius)]);
            let _ = hsk_win::activate_gpui_window(ARRANGE_TITLE);
        });
    })
    .detach();
}

impl ArrangeView {
    fn finish(&self, ok: bool, window: &mut Window, cx: &mut Context<Self>) {
        let done = Rc::clone(&self.on_done);
        window.remove_window();
        cx.defer(move |cx| done(ok, cx));
    }

    fn action(&self, cell: Cell, ok: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let label = cell.label;
        v_flex()
            .gap(px(CELL_GAP))
            .child(
                icon_plate(&cell, false).on_click(cx.listener(move |this, _, window, cx| {
                    this.finish(ok, window, cx);
                })),
            )
            .child(cell_label(label, false))
    }
}

impl Render for ArrangeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let capture = Cell {
            id: "arrange-camera",
            icon: LucideIcon::Camera,
            label: "Capture",
            hint: "Capture region",
        };
        let cancel = Cell {
            id: "arrange-cancel",
            icon: LucideIcon::X,
            label: "Cancel",
            hint: "Cancel screenshot",
        };
        let content = v_flex()
            .id("screenshot-arrange")
            .track_focus(&self.focus)
            .size_full()
            .gap(px(ROW_GAP))
            .p(px(PAD))
            .rounded(px(RADIUS))
            .bg(panel_fill())
            .font_family(crate::fonts::UI_FONT_FAMILY)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    this.finish(false, window, cx);
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, _, _| {
                    let window = hsk_win::window_vis::gpui_window_rect(ARRANGE_TITLE);
                    if let (Some(cursor), Some(rect)) = (hsk_win::cursor_pos(), window) {
                        this.grip = Some((cursor.0 - rect.0, cursor.1 - rect.1));
                    }
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, _| {
                let (Some(grip), Some(MouseButton::Left)) = (this.grip, event.pressed_button)
                else {
                    this.grip = None;
                    return;
                };
                let rect = hsk_win::window_vis::gpui_window_rect(ARRANGE_TITLE);
                if let (Some(cursor), Some((_, _, width, height))) = (hsk_win::cursor_pos(), rect) {
                    let (x, y) = (cursor.0 - grip.0, cursor.1 - grip.1);
                    let _ = hsk_win::place_gpui_topmost_window(ARRANGE_TITLE, x, y, width, height);
                }
            }))
            .child(self.action(capture, true, cx))
            .child(self.action(cancel, false, cx));
        crate::identity_menu::attach(window, cx, content)
    }
}
