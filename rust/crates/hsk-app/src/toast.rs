//! GPUI toast notifications — Python `toast_notification*.py` parity.
//!
//! Simple auto-close, countdown, progress, and cancellable job toasts. They
//! stack, collapse to the bottom-right, and can start collapsed.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::identity_menu::{div, h_flex, v_flex};
use crate::job_cancel::Token;

const STACK_GAP: f32 = 8.0;
const SCREEN_MARGIN: f32 = 20.0;
const EXPANDED_W: f32 = 460.0;
const COMPACT_W: f32 = 360.0;
const TOAST_RADIUS: f32 = 8.0;
const BUTTON_SIDE: f32 = 20.0;
const COMPACT_BUTTON_SIDE: f32 = 14.0;
const BUTTON_ICON: f32 = 16.0;
const COMPACT_BUTTON_ICON: f32 = 10.0;
const BUTTON_GAP: f32 = 4.0;
const COMPACT_BUTTON_MARGIN: f32 = 4.0;
const BUTTON_MARGIN: f32 = 8.0;
const MESSAGE_SIZE: f32 = 18.0;
const COMPACT_MESSAGE_SIZE: f32 = 12.0;
/// Height of a message line: the default line height of gpui is 1.618 of the font size.
const MESSAGE_LINE: f32 = 29.2;
const COMPACT_MESSAGE_LINE: f32 = 19.5;
const HINT_LINE: f32 = 18.0;
const DETAIL_LINE: f32 = 18.0;
const DETAIL_SIZE: f32 = 11.0;
const STACK_LINE_GAP: f32 = 4.0;
const PROGRESS_H: f32 = 18.0;
const COMPACT_PROGRESS_H: f32 = 14.0;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Handle for an open toast.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToastId(u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ToastKind {
    Simple,
    Countdown,
    Progress,
    Http,
}

struct ToastEntry {
    id: ToastId,
    title: String,
    view: Entity<ToastView>,
    handle: Option<AnyWindowHandle>,
    pinned: bool,
    user_moved: bool,
    width: f32,
    height: f32,
    modal_owner: Option<isize>,
}

struct ToastHub {
    toasts: Vec<ToastEntry>,
}

impl Global for ToastHub {}

struct ToastView {
    id: ToastId,
    title: String,
    message: String,
    kind: ToastKind,
    pinned: bool,
    elapsed: u64,
    started: Instant,
    done: u32,
    total: u32,
    detail: String,
    cancellable: bool,
    cancel: Option<Token>,
    /// Without a focused element gpui drops key events, so Esc would never arrive.
    focus: FocusHandle,
    drag: Option<(f32, f32)>,
}

/// Show a short auto-closing toast. `collapsed` starts it in the compact corner.
pub fn show(cx: &mut App, message: &str, duration_ms: u64, collapsed: bool) -> ToastId {
    if message == "Cancelled" {
        crate::console::print_cancelled();
    }
    open_toast(
        cx,
        message,
        ToastKind::Simple,
        collapsed,
        false,
        None,
        0,
        duration_ms,
    )
}

/// Show a countdown toast for a long job. Cancel interrupts the job.
pub fn countdown(cx: &mut App, message: &str, cancel: Token) -> ToastId {
    open_toast(
        cx,
        message,
        ToastKind::Countdown,
        false,
        true,
        Some(cancel),
        0,
        0,
    )
}

/// Show a cancellable HTTP/AI toast with elapsed time.
pub fn http(cx: &mut App, message: &str, cancel: Token) -> ToastId {
    open_toast(
        cx,
        message,
        ToastKind::Http,
        false,
        true,
        Some(cancel),
        0,
        0,
    )
}

/// Show a progress toast. `total == 0` is indeterminate.
pub fn progress(cx: &mut App, message: &str, total: u32, cancel: Option<Token>) -> ToastId {
    let cancellable = cancel.is_some();
    open_toast(
        cx,
        message,
        ToastKind::Progress,
        false,
        cancellable,
        cancel,
        total,
        0,
    )
}

/// Update progress values and optional detail line.
pub fn set_progress(cx: &mut App, id: ToastId, done: u32, total: u32, detail: &str) {
    let Some(view) = view_for(cx, id) else {
        return;
    };
    let _ = view.update(cx, |view, cx| {
        view.done = done;
        if total > 0 {
            view.total = total;
        }
        view.detail = detail.to_string();
        cx.notify();
    });
    fit_toast(cx, id);
}

/// Replace the text of an open toast. The window grows when the text needs more lines.
pub fn set_message(cx: &mut App, id: ToastId, message: &str) {
    let Some(view) = view_for(cx, id) else {
        return;
    };
    let _ = view.update(cx, |view, cx| {
        view.message = message.to_string();
        cx.notify();
    });
    fit_toast(cx, id);
}

/// Confirm that the app put something on the clipboard.
pub fn copied(cx: &mut App) {
    show(cx, "Copied to Clipboard", 1600, true);
}

/// Copy `text` and show the standard clipboard toast.
pub fn copy_text(cx: &mut App, text: impl Into<String>) {
    cx.write_to_clipboard(ClipboardItem::new_string(text.into()));
    copied(cx);
}

/// Copy `text` and show `message` as the confirmation toast.
pub fn copy_text_with(cx: &mut App, text: impl Into<String>, message: impl Into<String>) {
    cx.write_to_clipboard(ClipboardItem::new_string(text.into()));
    show(cx, &message.into(), 1600, true);
}

/// Start a cancellable countdown toast and return its cancel token.
pub fn begin_countdown(cx: &mut App, message: &str) -> (Token, ToastId) {
    let cancel = Token::new();
    let id = countdown(cx, message, cancel.clone());
    (cancel, id)
}

/// Start a cancellable progress toast and return its cancel token.
pub fn begin_progress(cx: &mut App, message: &str, total: u32) -> (Token, ToastId) {
    let cancel = Token::new();
    let id = progress(cx, message, total, Some(cancel.clone()));
    (cancel, id)
}

/// Start a cancellable HTTP/AI toast and return its cancel token.
pub fn begin_http(cx: &mut App, message: &str) -> (Token, ToastId) {
    let cancel = Token::new();
    let id = http(cx, message, cancel.clone());
    (cancel, id)
}

/// Close an HTTP toast. Returns `true` when the user cancelled the request.
pub fn finish_http(cx: &mut App, id: ToastId, cancel: &Token) -> bool {
    close(cx, id);
    if cancel.is_cancelled() {
        show(cx, "Cancelled", 1800, true);
        true
    } else {
        false
    }
}

/// Close a toast without treating it as a user cancel.
pub fn close(cx: &mut App, id: ToastId) {
    dismiss(cx, id, None);
}

/// Hide a toast window without closing it, so the same toast can return later.
pub fn hide(cx: &mut App, id: ToastId) {
    if view_for(cx, id).is_none() {
        return;
    }
    let _ = hsk_win::hide_gpui_window(&toast_title(id));
}

/// Show a toast that was hidden with [`hide`].
pub fn reveal(cx: &mut App, id: ToastId) {
    if view_for(cx, id).is_none() {
        return;
    }
    let title = toast_title(id);
    let _ = hsk_win::show_gpui_window(&title);
    restack(cx);
}

fn open_toast(
    cx: &mut App,
    message: &str,
    kind: ToastKind,
    pinned: bool,
    cancellable: bool,
    cancel: Option<Token>,
    total: u32,
    duration_ms: u64,
) -> ToastId {
    ensure_hub(cx);
    let id = ToastId(NEXT_ID.fetch_add(1, Ordering::SeqCst));
    let title = toast_title(id);
    let width = if pinned { COMPACT_W } else { EXPANDED_W };
    let height = toast_height(
        kind,
        pinned,
        cancellable,
        total,
        measured_lines(cx, message, kind, pinned, cancellable, true),
        0,
    );
    let view = cx.new(|cx| ToastView {
        id,
        title: title.clone(),
        message: message.to_string(),
        kind,
        pinned,
        elapsed: 0,
        started: Instant::now(),
        done: 0,
        total,
        detail: String::new(),
        cancellable,
        cancel,
        focus: cx.focus_handle(),
        drag: None,
    });
    hub_mut(cx).toasts.push(ToastEntry {
        id,
        title: title.clone(),
        view: view.clone(),
        handle: None,
        pinned,
        user_moved: false,
        width,
        height,
        modal_owner: None,
    });

    let (x, y) = home_point(cx, width, height, pinned);
    let bounds = Bounds::new(point(px(x), px(y)), size(px(width), px(height)));
    let build_title = title.clone();
    let build_view = view.clone();
    let open = gpui_kit::open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(title.clone().into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            focus: false,
            show: false,
            kind: WindowKind::PopUp,
            is_movable: true,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            ..Default::default()
        },
        cx,
        move |window, cx| {
            crate::fonts::apply_ui_font(cx);
            window.set_background_appearance(WindowBackgroundAppearance::Transparent);
            window.set_window_title(&build_title);
            if cancellable {
                let focus = build_view.read(cx).focus.clone();
                window.focus(&focus, cx);
            }
            build_view
        },
    );
    cx.spawn(async move |cx| {
        if let Ok((handle, _)) = open.await {
            let _ = cx.update(|cx| {
                let still_open = hub(cx).toasts.iter().any(|toast| toast.id == id);
                if !still_open {
                    destroy_toast_window(cx, Some(handle), &title);
                    return;
                }
                if let Some(entry) = hub_mut(cx).toasts.iter_mut().find(|toast| toast.id == id) {
                    entry.handle = Some(handle);
                }
                let _ = hsk_win::prepare_gpui_popup(&title);
                // `set_progress` / pin can change the size before the HWND exists.
                // Place the measured size, not the bounds captured at open.
                place_open_toast(cx, id, &title, x, y, width, height);
                let _ = hsk_win::show_gpui_window(&title);
                if kind == ToastKind::Http {
                    let owner = hsk_win::window_vis::block_dialog_owner();
                    if let Some(entry) = hub_mut(cx).toasts.iter_mut().find(|toast| toast.id == id)
                    {
                        entry.modal_owner = owner;
                    }
                }
                // After the owner: looking for it can activate the owner, and Esc must
                // arrive here.
                let pinned_now = hub(cx)
                    .toasts
                    .iter()
                    .find(|toast| toast.id == id)
                    .is_some_and(|toast| toast.pinned);
                if cancellable && !pinned_now {
                    let _ = hsk_win::activate_gpui_window(&title);
                }
                schedule_toast_clip(cx, handle, title.clone());
            });
        }
    })
    .detach();

    if matches!(
        kind,
        ToastKind::Countdown | ToastKind::Progress | ToastKind::Http
    ) {
        let tick_view = view.clone();
        cx.spawn(async move |cx| loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let alive = cx.update(|cx| {
                if view_for(cx, id).is_none() {
                    return false;
                }
                let _ = tick_view.update(cx, |view, cx| {
                    view.elapsed = view.started.elapsed().as_secs();
                    cx.notify();
                });
                fit_toast(cx, id);
                true
            });
            if !alive {
                break;
            }
        })
        .detach();
    }

    if kind == ToastKind::Simple && duration_ms > 0 {
        cx.spawn(async move |cx| {
            cx.background_executor()
                .timer(Duration::from_millis(duration_ms))
                .await;
            let _ = cx.update(|cx| close(cx, id));
        })
        .detach();
    }

    id
}

impl Render for ToastView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pinned = self.pinned;
        let cancellable = self.cancellable;
        let kind = self.kind;
        let elapsed = format_elapsed(self.elapsed);
        let body = match kind {
            ToastKind::Simple => self.message.clone(),
            ToastKind::Countdown | ToastKind::Http if pinned => {
                format!("{}\n{elapsed}", self.message)
            }
            ToastKind::Countdown | ToastKind::Http => {
                format!("{}\nTime elapsed: {elapsed}", self.message)
            }
            ToastKind::Progress if pinned => {
                let progress = if self.total > 0 {
                    format!("{}/{}", self.done, self.total)
                } else {
                    self.done.to_string()
                };
                format!("{}\n{elapsed} · {progress}", self.message)
            }
            ToastKind::Progress if self.total > 0 => format!(
                "{}\nTime elapsed: {elapsed}\nProgress: {} / {}",
                self.message, self.done, self.total
            ),
            ToastKind::Progress => format!("{}\nTime elapsed: {elapsed}", self.message),
        };
        let hint = if cancellable && !pinned {
            if kind == ToastKind::Http {
                "Press Esc to stop the request"
            } else {
                "Press Esc to cancel"
            }
        } else {
            ""
        };
        let ratio = if self.total == 0 {
            0.35
        } else {
            (self.done as f32 / self.total as f32).clamp(0.0, 1.0)
        };
        let id = self.id;
        let show_close = cancellable || kind == ToastKind::Simple;
        let button_side = if pinned {
            COMPACT_BUTTON_SIDE
        } else {
            BUTTON_SIDE
        };
        let button_icon = if pinned {
            COMPACT_BUTTON_ICON
        } else {
            BUTTON_ICON
        };
        let button_margin = if pinned {
            COMPACT_BUTTON_MARGIN
        } else {
            BUTTON_MARGIN
        };
        let button_count = if show_close { 2.0 } else { 1.0 };
        let buttons_reserve =
            button_margin + button_count * button_side + (button_count - 1.0) * BUTTON_GAP + 12.0;
        let toast_w = if pinned { COMPACT_W } else { EXPANDED_W };
        let pad_x = if pinned { 12.0 } else { 20.0 };
        let bar_w = toast_w - pad_x * 2.0;
        let bar_h = if pinned {
            COMPACT_PROGRESS_H
        } else {
            PROGRESS_H
        };
        v_flex()
            .id(("toast", id.0))
            .relative()
            .w(px(toast_w))
            .h_full()
            .overflow_hidden()
            .rounded(px(TOAST_RADIUS))
            .bg(gpui_kit::rgba(0x282828E6))
            .px(px(if pinned { 12. } else { 20. }))
            .py(px(if pinned { 10. } else { 16. }))
            .gap_1()
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, _| {
                    this.drag = Some((f32::from(event.position.x), f32::from(event.position.y)));
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.drag = None;
                }),
            )
            .on_mouse_move(
                cx.listener(move |this, event: &MouseMoveEvent, window, cx| {
                    let Some((dx, dy)) = this.drag else {
                        return;
                    };
                    if !event.dragging() {
                        return;
                    }
                    mark_user_moved(cx, id);
                    let bounds = window.bounds();
                    let next_x = f32::from(bounds.origin.x + event.position.x - px(dx));
                    let next_y = f32::from(bounds.origin.y + event.position.y - px(dy));
                    let width = f32::from(bounds.size.width);
                    let height = f32::from(bounds.size.height);
                    place_toast(cx, &this.title, next_x, next_y, width, height);
                }),
            )
            .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                if event.click_count() >= 2 {
                    let id = this.id;
                    window.defer(cx, move |_, cx| toggle_pin(cx, id));
                }
            }))
            .child(
                div()
                    .w_full()
                    .flex_shrink_0()
                    .pr(px(buttons_reserve))
                    .when(pinned, |el| el.whitespace_nowrap())
                    .overflow_hidden()
                    .text_color(gpui_kit::white())
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(if pinned {
                        COMPACT_MESSAGE_SIZE
                    } else {
                        MESSAGE_SIZE
                    }))
                    .child(body),
            )
            .child(
                h_flex()
                    .absolute()
                    .top(px(button_margin))
                    .right(px(button_margin))
                    .gap(px(BUTTON_GAP))
                    .child(icon_button(
                        ("toast-pin", id.0),
                        if pinned {
                            LucideIcon::Maximize
                        } else {
                            LucideIcon::Minimize
                        },
                        button_side,
                        button_icon,
                        cx.listener(|this, _, window, cx| {
                            let id = this.id;
                            window.defer(cx, move |_, cx| toggle_pin(cx, id));
                        }),
                    ))
                    .when(show_close, |row| {
                        row.child(icon_button(
                            ("toast-close", id.0),
                            LucideIcon::X,
                            button_side,
                            button_icon,
                            cx.listener(|this, _, window, cx| {
                                let id = this.id;
                                window.defer(cx, move |window, cx| user_close(window, cx, id));
                            }),
                        ))
                    }),
            )
            .when(!hint.is_empty(), |el| {
                el.child(
                    div()
                        .w_full()
                        .flex_shrink_0()
                        .text_color(gpui_kit::rgba(0xFFFFFFCC))
                        .text_size(px(11.))
                        .child(hint),
                )
            })
            .when(kind == ToastKind::Progress, |el| {
                el.child(
                    div()
                        .w(px(bar_w))
                        .h(px(bar_h))
                        .flex_shrink_0()
                        .rounded(px(6.))
                        .bg(gpui_kit::rgba(0x464646FF))
                        .child(
                            div()
                                .h_full()
                                .w(px((bar_w * ratio).max(if ratio > 0.0 { 6.0 } else { 0.0 })))
                                .rounded(px(6.))
                                .bg(rgb(0x3A78BC)),
                        ),
                )
            })
            .when(
                kind == ToastKind::Progress && !self.detail.is_empty(),
                |el| {
                    el.child(
                        div()
                            .w_full()
                            .flex_shrink_0()
                            .text_color(gpui_kit::rgba(0xDCDCDCFF))
                            .text_size(px(DETAIL_SIZE))
                            .child(self.detail.clone()),
                    )
                },
            )
            .when(cancellable, |el| {
                el.track_focus(&self.focus).on_key_down(cx.listener(
                    |this, event: &KeyDownEvent, window, cx| {
                        if event.keystroke.key.eq_ignore_ascii_case("escape") {
                            let id = this.id;
                            window.defer(cx, move |window, cx| user_close(window, cx, id));
                        }
                    },
                ))
            })
    }
}

fn icon_button(
    id: impl Into<ElementId>,
    icon: LucideIcon,
    side: f32,
    icon_side: f32,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .flex_shrink_0()
        .w(px(side))
        .h(px(side))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .hover(|style| style.bg(gpui_kit::rgba(0xFFFFFF28)))
        .child(
            Icon::new(icon)
                .with_size(px(icon_side))
                .text_color(gpui_kit::white()),
        )
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .on_click(on_click)
}

fn user_close(window: &mut Window, cx: &mut App, id: ToastId) {
    let cancel = view_for(cx, id).and_then(|view| view.read(cx).cancel.clone());
    if let Some(token) = cancel {
        token.cancel();
    }
    dismiss(cx, id, Some(window));
}

fn toast_title(id: ToastId) -> String {
    format!("HSK Toast {}", id.0)
}

fn dismiss(cx: &mut App, id: ToastId, window: Option<&mut Window>) {
    let title = toast_title(id);
    let removed = {
        let hub = hub_mut(cx);
        hub.toasts
            .iter()
            .position(|toast| toast.id == id)
            .map(|index| {
                let entry = hub.toasts.remove(index);
                (entry.handle, entry.modal_owner)
            })
    };
    // Before the window goes, otherwise Windows activates another program.
    if let Some(owner) = removed.as_ref().and_then(|(_, owner)| *owner) {
        hsk_win::window_vis::unblock_dialog_owner(owner, &title);
    }
    if let Some(window) = window {
        // `window.defer` already holds this HWND, so nested handle.update fails.
        window.remove_window();
    } else {
        let handle = removed.as_ref().and_then(|(handle, _)| *handle);
        destroy_toast_window(cx, handle, &title);
    }
    let _ = hsk_win::hide_gpui_window(&title);
    if removed.is_some() {
        restack(cx);
    }
}

fn destroy_toast_window(cx: &mut App, handle: Option<AnyWindowHandle>, title: &str) {
    if let Some(handle) = handle {
        let _ = handle.update(cx, |_, window, _| window.remove_window());
    }
    let _ = hsk_win::hide_gpui_window(title);
}

fn toggle_pin(cx: &mut App, id: ToastId) {
    let Some(view) = view_for(cx, id) else {
        return;
    };
    let pinned = !view.read(cx).pinned;
    let _ = view.update(cx, |view, cx| {
        view.pinned = pinned;
        cx.notify();
    });
    if let Some(entry) = hub_mut(cx).toasts.iter_mut().find(|toast| toast.id == id) {
        entry.pinned = pinned;
        entry.user_moved = false;
    }
    fit_toast(cx, id);
}

fn mark_user_moved(cx: &mut App, id: ToastId) {
    if let Some(entry) = hub_mut(cx).toasts.iter_mut().find(|toast| toast.id == id) {
        entry.user_moved = true;
    }
}

fn restack(cx: &mut App) {
    restack_group(cx, false);
    restack_group(cx, true);
}

fn restack_group(cx: &mut App, pinned: bool) {
    let mut members: Vec<(ToastId, String, f32, f32)> = hub(cx)
        .toasts
        .iter()
        .filter(|toast| toast.pinned == pinned && !toast.user_moved)
        .map(|toast| (toast.id, toast.title.clone(), toast.width, toast.height))
        .collect();
    members.sort_by_key(|item| item.0 .0);
    if members.is_empty() {
        return;
    }
    let area = work_area(cx);
    let newest = members.len() - 1;
    let mut points = vec![(0.0, 0.0); members.len()];
    let (home_x, home_y) = home_in_area(area, members[newest].2, members[newest].3, pinned);
    points[newest] = (home_x, home_y);
    let mut stack_top = home_y;
    for index in (0..newest).rev() {
        let (_, _, width, height) = members[index];
        let (hx, _) = home_in_area(area, width, height, pinned);
        let proposed = stack_top - STACK_GAP - height;
        if proposed >= area.1 + SCREEN_MARGIN {
            points[index] = (hx, proposed);
            stack_top = proposed;
        } else {
            points[index] = home_in_area(area, width, height, pinned);
        }
    }
    for (index, (_id, title, width, height)) in members.into_iter().enumerate() {
        let (x, y) = points[index];
        place_toast(cx, &title, x, y, width, height);
    }
}

fn place_toast(cx: &App, title: &str, x: f32, y: f32, width: f32, height: f32) {
    let scale = scale_for(cx, x, y);
    let phys_w = (width * scale).round().max(1.0) as i32;
    let phys_h = (height * scale).round().max(1.0) as i32;
    let _ = hsk_win::place_gpui_topmost_window(
        title,
        (x * scale).round() as i32,
        (y * scale).round() as i32,
        phys_w,
        phys_h,
    );
    clip_toast_window(title);
}

fn clip_toast_window(title: &str) {
    let Some((_, _, width, height)) = hsk_win::gpui_window_rect(title) else {
        return;
    };
    let scale = hsk_win::gpui_popup_scale(title).unwrap_or(1.0);
    let radius = (TOAST_RADIUS * scale).round().max(1.0) as i32;
    let _ = hsk_win::set_gpui_popup_regions(title, &[(0, 0, width, height, radius)]);
}

fn schedule_toast_clip(cx: &mut App, handle: AnyWindowHandle, title: String) {
    let clip_title = title.clone();
    let _ = handle.update(cx, |_, window, cx| {
        window.bounds_changed(cx);
        window.on_next_frame(move |_, _| {
            clip_toast_window(&clip_title);
        });
    });
    clip_toast_window(&title);
}

fn button_count(kind: ToastKind, cancellable: bool) -> f32 {
    if cancellable || kind == ToastKind::Simple {
        2.0
    } else {
        1.0
    }
}

fn text_width(pinned: bool, buttons: f32) -> f32 {
    let toast_w = if pinned { COMPACT_W } else { EXPANDED_W };
    let pad = if pinned { 12.0 } else { 20.0 };
    let margin = if pinned {
        COMPACT_BUTTON_MARGIN
    } else {
        BUTTON_MARGIN
    };
    let side = if pinned {
        COMPACT_BUTTON_SIDE
    } else {
        BUTTON_SIDE
    };
    let reserve = margin + buttons * side + (buttons - 1.0) * BUTTON_GAP + 12.0;
    (toast_w - pad * 2.0 - reserve).max(40.0)
}

/// Wrapped line count. Compact toasts keep each source line on one row.
fn measured_lines(
    cx: &App,
    text: &str,
    kind: ToastKind,
    pinned: bool,
    cancellable: bool,
    message: bool,
) -> usize {
    if text.is_empty() {
        return 0;
    }
    if pinned && message {
        return text.lines().count().max(1);
    }
    let width = if message {
        text_width(pinned, button_count(kind, cancellable))
    } else {
        let toast_w = if pinned { COMPACT_W } else { EXPANDED_W };
        let pad = if pinned { 12.0 } else { 20.0 };
        toast_w - pad * 2.0
    };
    let size = if message {
        if pinned {
            COMPACT_MESSAGE_SIZE
        } else {
            MESSAGE_SIZE
        }
    } else {
        DETAIL_SIZE
    };
    wrapped_lines(cx, text, width, size, message)
}

fn wrapped_lines(cx: &App, text: &str, width: f32, size: f32, bold: bool) -> usize {
    let mut font = gpui_kit::font(crate::fonts::UI_FONT_FAMILY);
    if bold {
        font.weight = FontWeight::BOLD;
    }
    let mut wrapper = cx.text_system().line_wrapper(font, px(size));
    text.split('\n')
        .map(|line| {
            wrapper
                .wrap_line(
                    &[LineFragment::text(line)],
                    px(width),
                    IndentAdjustment::NoIndent,
                )
                .count()
                + 1
        })
        .sum::<usize>()
        .max(1)
}

fn body_lines(kind: ToastKind, pinned: bool, total: u32, message_lines: usize) -> usize {
    let extra = match kind {
        ToastKind::Simple => 0,
        ToastKind::Countdown | ToastKind::Http => 1,
        ToastKind::Progress if !pinned && total > 0 => 2,
        ToastKind::Progress => 1,
    };
    message_lines.max(1) + extra
}

fn toast_height(
    kind: ToastKind,
    pinned: bool,
    cancellable: bool,
    total: u32,
    message_lines: usize,
    detail_lines: usize,
) -> f32 {
    let pad = if pinned { 20.0 } else { 32.0 };
    let line = if pinned {
        COMPACT_MESSAGE_LINE
    } else {
        MESSAGE_LINE
    };
    let lines = body_lines(kind, pinned, total, message_lines);
    let mut height = pad + lines as f32 * line;
    let mut blocks = 1;
    if cancellable && !pinned {
        height += HINT_LINE;
        blocks += 1;
    }
    if kind == ToastKind::Progress {
        height += if pinned {
            COMPACT_PROGRESS_H
        } else {
            PROGRESS_H
        };
        blocks += 1;
    }
    if detail_lines > 0 {
        height += detail_lines as f32 * DETAIL_LINE;
        blocks += 1;
    }
    height + (blocks - 1) as f32 * STACK_LINE_GAP + 4.0
}

fn fit_toast(cx: &mut App, id: ToastId) {
    let Some(view) = view_for(cx, id) else {
        return;
    };
    let (kind, pinned, cancellable, total, message, detail) = {
        let view = view.read(cx);
        (
            view.kind,
            view.pinned,
            view.cancellable,
            view.total,
            view.message.clone(),
            view.detail.clone(),
        )
    };
    let message_lines = measured_lines(cx, &message, kind, pinned, cancellable, true);
    let detail_lines = if detail.is_empty() {
        0
    } else {
        measured_lines(cx, &detail, kind, pinned, cancellable, false)
    };
    let width = if pinned { COMPACT_W } else { EXPANDED_W };
    let height = toast_height(
        kind,
        pinned,
        cancellable,
        total,
        message_lines,
        detail_lines,
    );
    let Some(entry) = hub_mut(cx).toasts.iter_mut().find(|toast| toast.id == id) else {
        return;
    };
    let changed = (entry.width - width).abs() > 0.5 || (entry.height - height).abs() > 0.5;
    let title = entry.title.clone();
    let handle = entry.handle;
    let user_moved = entry.user_moved;
    if !changed && !window_size_differs(&title, width, height) {
        return;
    }
    entry.width = width;
    entry.height = height;
    if user_moved {
        if let Some(handle) = handle {
            let place_title = title.clone();
            let _ = handle.update(cx, |_, window, cx| {
                let bounds = window.bounds();
                place_toast(
                    cx,
                    &place_title,
                    f32::from(bounds.origin.x),
                    f32::from(bounds.origin.y),
                    width,
                    height,
                );
            });
        }
    } else {
        restack(cx);
    }
    if let Some(handle) = handle {
        schedule_toast_clip(cx, handle, title);
    }
}

/// Put a newly opened toast at the size measured so far.
///
/// The open callback used to reuse the height from `open_toast`. A progress
/// update that arrived first grew `entry`, then this placement shrank the
/// window again and later `fit_toast` calls saw no entry change.
fn place_open_toast(
    cx: &mut App,
    id: ToastId,
    title: &str,
    fallback_x: f32,
    fallback_y: f32,
    fallback_w: f32,
    fallback_h: f32,
) {
    let Some((width, height, pinned, user_moved)) = hub(cx)
        .toasts
        .iter()
        .find(|toast| toast.id == id)
        .map(|toast| (toast.width, toast.height, toast.pinned, toast.user_moved))
    else {
        place_toast(cx, title, fallback_x, fallback_y, fallback_w, fallback_h);
        return;
    };
    if user_moved {
        if let Some((left, top, _, _)) = hsk_win::gpui_window_rect(title) {
            let scale = hsk_win::gpui_popup_scale(title).unwrap_or(1.0).max(0.5);
            place_toast(
                cx,
                title,
                left as f32 / scale,
                top as f32 / scale,
                width,
                height,
            );
        } else {
            place_toast(cx, title, fallback_x, fallback_y, width, height);
        }
        return;
    }
    restack(cx);
    if window_size_differs(title, width, height) {
        let (x, y) = home_point(cx, width, height, pinned);
        place_toast(cx, title, x, y, width, height);
    }
}

fn window_size_differs(title: &str, width: f32, height: f32) -> bool {
    let Some((_, _, phys_w, phys_h)) = hsk_win::gpui_window_rect(title) else {
        return false;
    };
    let scale = hsk_win::gpui_popup_scale(title).unwrap_or(1.0).max(0.5);
    let expect_w = (width * scale).round() as i32;
    let expect_h = (height * scale).round() as i32;
    (phys_w - expect_w).abs() > 1 || (phys_h - expect_h).abs() > 1
}

fn format_elapsed(seconds: u64) -> String {
    if seconds >= 3600 {
        format!(
            "{:02}:{:02}:{:02}",
            seconds / 3600,
            (seconds % 3600) / 60,
            seconds % 60
        )
    } else {
        format!("{:02}:{:02}", seconds / 60, seconds % 60)
    }
}

fn home_point(cx: &App, width: f32, height: f32, pinned: bool) -> (f32, f32) {
    home_in_area(work_area(cx), width, height, pinned)
}

fn home_in_area(area: (f32, f32, f32, f32), width: f32, height: f32, pinned: bool) -> (f32, f32) {
    if pinned {
        (
            area.0 + area.2 - width - SCREEN_MARGIN,
            area.1 + area.3 - height - SCREEN_MARGIN,
        )
    } else {
        (
            area.0 + (area.2 - width) / 2.0,
            area.1 + (area.3 - height) / 2.0,
        )
    }
}

fn work_area(cx: &App) -> (f32, f32, f32, f32) {
    if let Some(display) = cx.primary_display() {
        let area = display.visible_bounds();
        (
            f32::from(area.origin.x),
            f32::from(area.origin.y),
            f32::from(area.size.width),
            f32::from(area.size.height),
        )
    } else {
        (0.0, 0.0, 1920.0, 1080.0)
    }
}

fn scale_for(cx: &App, x: f32, y: f32) -> f32 {
    let _ = cx;
    hsk_win::scale_factor_at(x as i32, y as i32).max(0.5)
}

fn ensure_hub(cx: &mut App) {
    if cx.try_global::<ToastHub>().is_none() {
        cx.set_global(ToastHub { toasts: Vec::new() });
    }
}

fn hub(cx: &App) -> &ToastHub {
    cx.global::<ToastHub>()
}

fn hub_mut(cx: &mut App) -> &mut ToastHub {
    ensure_hub(cx);
    cx.global_mut::<ToastHub>()
}

fn view_for(cx: &App, id: ToastId) -> Option<Entity<ToastView>> {
    cx.try_global::<ToastHub>()?
        .toasts
        .iter()
        .find(|toast| toast.id == id)
        .map(|toast| toast.view.clone())
}

#[cfg(test)]
mod tests {
    use super::{toast_height, ToastKind, DETAIL_LINE, MESSAGE_LINE};

    #[test]
    fn toast_grows_with_the_message() {
        let height = |kind, pinned, lines| toast_height(kind, pinned, true, 1, lines, 0);
        let close = |left: f32, right: f32| (left - right).abs() < 0.01;
        let one = height(ToastKind::Countdown, false, 1);
        assert!(close(
            height(ToastKind::Countdown, false, 2),
            one + MESSAGE_LINE
        ));
        assert!(close(
            height(ToastKind::Simple, false, 2),
            height(ToastKind::Simple, false, 1) + MESSAGE_LINE
        ));
        assert!(close(
            height(ToastKind::Progress, true, 3),
            height(ToastKind::Progress, true, 1) + 2.0 * super::COMPACT_MESSAGE_LINE
        ));
        let progress = height(ToastKind::Progress, false, 1);
        assert!(progress > height(ToastKind::Countdown, false, 1));
        assert!(close(
            toast_height(ToastKind::Progress, false, true, 45, 1, 1),
            progress + DETAIL_LINE + super::STACK_LINE_GAP
        ));
        assert!(
            toast_height(ToastKind::Progress, true, true, 45, 1, 1)
                > toast_height(ToastKind::Progress, true, true, 45, 1, 0)
        );
    }
}
