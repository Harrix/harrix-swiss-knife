//! Python-parity shutter panel for region capture.

use std::rc::Rc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::OverlayView;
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
const RADIUS: f32 = 16.;
const EDGE: f32 = 12.;

fn panel_fill() -> Hsla {
    let mut color = rgb(0x282828);
    color.a = 200. / 255.;
    color.into()
}

fn icon_fill() -> Hsla {
    let mut color = rgb(0xffffff);
    color.a = 28. / 255.;
    color.into()
}

fn icon_fill_hover() -> Hsla {
    let mut color = rgb(0xffffff);
    color.a = 55. / 255.;
    color.into()
}

fn icon_border() -> Hsla {
    let mut color = rgb(0xffffff);
    color.a = 45. / 255.;
    color.into()
}

fn checked_fill() -> Hsla {
    let mut color = rgb(0x0072ca);
    color.a = 220. / 255.;
    color.into()
}

fn switch_off() -> Hsla {
    let mut color = rgb(0x5a5a5f);
    color.a = 230. / 255.;
    color.into()
}

fn label_color() -> Hsla {
    rgb(0xf2f2f2).into()
}

fn icon_idle() -> Hsla {
    rgb(0xe8e8ea).into()
}

impl OverlayView {
    pub(super) fn render_shutter(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let viewport = window.viewport_size();
        let measured = self.panel_size.get();
        if !self.panel_moved {
            self.panel_x = EDGE;
            let height = if measured.1 > 1. {
                measured.1
            } else if self.collapsed {
                BUTTON + PAD * 2. + 22.
            } else {
                560.
            };
            self.panel_y = ((f32::from(viewport.height) - height) * 0.5).max(EDGE);
        }
        let size_cell = Rc::clone(&self.panel_size);
        let collapsed = self.collapsed;
        v_flex()
            .id("shot-shutter")
            .absolute()
            .left(px(self.panel_x))
            .top(px(self.panel_y))
            .gap(px(ROW_GAP))
            .p(px(PAD))
            .rounded(px(RADIUS))
            .bg(panel_fill())
            .occlude()
            .font_family(crate::fonts::UI_FONT_FAMILY)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.panel_drag = Some((
                        f32::from(event.position.x) - this.panel_x,
                        f32::from(event.position.y) - this.panel_y,
                    ));
                    this.panel_moved = true;
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                let Some((dx, dy)) = this.panel_drag else {
                    return;
                };
                if event.pressed_button != Some(MouseButton::Left) {
                    return;
                }
                this.panel_x = (f32::from(event.position.x) - dx).max(0.);
                this.panel_y = (f32::from(event.position.y) - dy).max(0.);
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.panel_drag = None;
                    cx.stop_propagation();
                }),
            )
            .child(
                canvas(
                    move |bounds, _, _| {
                        size_cell
                            .set((f32::from(bounds.size.width), f32::from(bounds.size.height)));
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .child(self.action_cell(
                "shot-collapse",
                if collapsed {
                    LucideIcon::PanelLeftOpen
                } else {
                    LucideIcon::PanelLeftClose
                },
                if collapsed { "Expand" } else { "Collapse" },
                collapsed,
                cx,
                |this, _, _| this.collapsed = !this.collapsed,
            ))
            .when(!collapsed, |panel| {
                panel
                    .child(self.action_cell(
                        "shot-desktop",
                        LucideIcon::AppWindow,
                        "Desktop",
                        false,
                        cx,
                        |this, window, cx| {
                            this.finish(super::OverlayResult::Arrange, window, cx);
                        },
                    ))
                    .child(self.toggle_cell(
                        "shot-adjust",
                        LucideIcon::Move,
                        "Adjust",
                        self.options.adjust,
                        cx,
                        |this, _, _| this.options.adjust = !this.options.adjust,
                    ))
                    .child(self.toggle_cell(
                        "shot-guides",
                        LucideIcon::Ruler,
                        "Guides",
                        self.options.guides,
                        cx,
                        |this, _, _| this.options.guides = !this.options.guides,
                    ))
                    .when(!self.options.pick_region, |panel| {
                        panel
                            .child(self.toggle_cell(
                                "shot-keep",
                                LucideIcon::Eye,
                                "Show Harrix app",
                                self.options.keep_windows,
                                cx,
                                |this, window, cx| {
                                    let keep = !this.options.keep_windows;
                                    this.finish(
                                        super::OverlayResult::Retake { keep_windows: keep },
                                        window,
                                        cx,
                                    );
                                },
                            ))
                            .child(self.toggle_cell(
                                "shot-clip",
                                LucideIcon::ClipboardCopy,
                                "Clipboard only",
                                self.options.clipboard_only,
                                cx,
                                |this, _, _| {
                                    this.options.clipboard_only = !this.options.clipboard_only;
                                    if this.options.clipboard_only {
                                        this.options.ocr_translate = false;
                                    }
                                },
                            ))
                            .child(self.toggle_cell(
                                "shot-ocr",
                                LucideIcon::Languages,
                                "OCR + translate",
                                self.options.ocr_translate,
                                cx,
                                |this, _, _| {
                                    this.options.ocr_translate = !this.options.ocr_translate;
                                    if this.options.ocr_translate {
                                        this.options.clipboard_only = false;
                                    }
                                },
                            ))
                    })
                    .child(self.action_cell(
                        "shot-cancel",
                        LucideIcon::X,
                        "Cancel",
                        false,
                        cx,
                        |this, window, cx| {
                            this.finish(super::OverlayResult::Cancel, window, cx);
                        },
                    ))
                    .when(self.options.adjust, |panel| {
                        panel.child(
                            div()
                                .w(px(LABEL_W))
                                .px(px(8.))
                                .py(px(6.))
                                .rounded(px(8.))
                                .bg(icon_fill())
                                .text_color(label_color())
                                .text_size(px(12.))
                                .child("←↑↓→ move 1 px")
                                .child("Shift+arrows 10 px")
                                .child("Ctrl+arrows resize")
                                .child("Double-click W/H to type")
                                .child("Enter confirm"),
                        )
                    })
            })
    }

    fn action_cell(
        &self,
        id: &'static str,
        icon: LucideIcon,
        label: &'static str,
        centered: bool,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        v_flex()
            .when(centered, |cell| cell.items_center())
            .gap(px(4.))
            .child(self.icon_button(id, icon, false, cx, on_click))
            .child(cell_label(label, centered))
    }

    fn toggle_cell(
        &self,
        id: &'static str,
        icon: LucideIcon,
        label: &'static str,
        checked: bool,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        let switch_id = match id {
            "shot-adjust" => "shot-adjust-switch",
            "shot-guides" => "shot-guides-switch",
            "shot-keep" => "shot-keep-switch",
            "shot-clip" => "shot-clip-switch",
            _ => "shot-ocr-switch",
        };
        let on_click = Rc::new(on_click);
        let icon_click = Rc::clone(&on_click);
        let switch_click = Rc::clone(&on_click);
        v_flex()
            .gap(px(4.))
            .child(
                h_flex()
                    .gap(px(CONTROL_GAP))
                    .items_center()
                    .child(
                        self.icon_button(id, icon, checked, cx, move |this, window, cx| {
                            icon_click(this, window, cx);
                        }),
                    )
                    .child(
                        self.switch_control(switch_id, checked, cx, move |this, window, cx| {
                            switch_click(this, window, cx);
                        }),
                    ),
            )
            .child(cell_label(label, false))
    }

    fn icon_button(
        &self,
        id: &'static str,
        icon: LucideIcon,
        checked: bool,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .w(px(BUTTON))
            .h(px(BUTTON))
            .rounded(px(10.))
            .border_1()
            .border_color(if checked {
                rgb(0x0072ca).into()
            } else {
                icon_border()
            })
            .bg(if checked { checked_fill() } else { icon_fill() })
            .when(!checked, |button| {
                button.hover(|style| style.bg(icon_fill_hover()))
            })
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(Icon::new(icon).with_size(px(ICON)).text_color(if checked {
                rgb(0xffffff).into()
            } else {
                icon_idle()
            }))
    }

    fn switch_control(
        &self,
        id: &'static str,
        checked: bool,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        let knob_x = if checked {
            SWITCH_W - SWITCH_KNOB - 2.
        } else {
            2.
        };
        div()
            .id(id)
            .w(px(SWITCH_W))
            .h(px(SWITCH_H))
            .rounded(px(SWITCH_H / 2.))
            .bg(if checked {
                rgb(0x0072ca).into()
            } else {
                switch_off()
            })
            .relative()
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(
                div()
                    .absolute()
                    .left(px(knob_x))
                    .top(px((SWITCH_H - SWITCH_KNOB) * 0.5))
                    .w(px(SWITCH_KNOB))
                    .h(px(SWITCH_KNOB))
                    .rounded_full()
                    .bg(if checked {
                        Hsla::from(rgb(0xffffff))
                    } else {
                        Hsla::from(rgb(0x96969b))
                    }),
            )
    }
}

fn cell_label(label: &'static str, centered: bool) -> impl IntoElement {
    div()
        .w(px(LABEL_W))
        .text_size(px(12.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(label_color())
        .when(centered, |text| text.text_center())
        .child(label)
}

/// Compact arrange-mode plate: Capture and Cancel, matching the Python shutter.
pub(super) fn arrange_panel(
    cx: &mut Context<super::ArrangeView>,
    on_capture: impl Fn(&mut Window, &mut App) + 'static,
    on_cancel: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    v_flex()
        .id("shot-arrange-panel")
        .gap(px(ROW_GAP))
        .p(px(PAD))
        .rounded(px(RADIUS))
        .bg(panel_fill())
        .font_family(crate::fonts::UI_FONT_FAMILY)
        .child(arrange_action(
            "arrange-camera",
            LucideIcon::Camera,
            "Capture",
            cx,
            on_capture,
        ))
        .child(arrange_action(
            "arrange-cancel",
            LucideIcon::X,
            "Cancel",
            cx,
            on_cancel,
        ))
}

fn arrange_action(
    id: &'static str,
    icon: LucideIcon,
    label: &'static str,
    cx: &mut Context<super::ArrangeView>,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    v_flex()
        .gap(px(4.))
        .child(
            div()
                .id(id)
                .w(px(BUTTON))
                .h(px(BUTTON))
                .rounded(px(10.))
                .border_1()
                .border_color(icon_border())
                .bg(icon_fill())
                .hover(|style| style.bg(icon_fill_hover()))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(cx.listener(move |_, _, window, cx| {
                    on_click(window, cx);
                }))
                .child(Icon::new(icon).with_size(px(ICON)).text_color(icon_idle())),
        )
        .child(cell_label(label, false))
}
