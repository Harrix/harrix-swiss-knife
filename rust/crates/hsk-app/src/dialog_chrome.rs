//! Dialog windows matching Python `QDialog` chrome.
//!
//! About and compact prompts keep a Close-only caption and a fixed size.
//! Lists, editors, and other tall windows can still be resized from the
//! frame. GPUI adds `WS_MAXIMIZEBOX` with `WS_THICKFRAME` when
//! `is_resizable` is true, so the maximize box is cleared after show.

use std::cell::RefCell;

use crate::identity_menu::{div, h_flex};
use gpui_kit::base::ElementExt as _;
use gpui_kit::component::theme::Theme;
use gpui_kit::component::Icon;
use gpui_kit::component::IconName;
use gpui_kit::component::Sizable as _;
use gpui_kit::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// Lowest dialog: the caption and one row of buttons.
const MIN_HEIGHT: f32 = 80.;
/// Screen space left free above and below the tallest dialog.
const SCREEN_MARGIN: f32 = 96.;
/// Lists, editors, and other tall dialogs resize. Compact prompts stay fixed.
pub const RESIZE_MIN_HEIGHT: f32 = 260.;

thread_local! {
    static PENDING_CLIENT: RefCell<Option<(String, Size<Pixels>)>> = const { RefCell::new(None) };
}

/// Window options for a fixed Python-style modal dialog.
pub fn window_options(bounds: Bounds<Pixels>, title: impl Into<SharedString>) -> WindowOptions {
    make_modal(dialog_window_options(bounds, title, false))
}

/// Same as [`window_options`], but the frame can be dragged larger.
pub fn resizable_window_options(
    bounds: Bounds<Pixels>,
    title: impl Into<SharedString>,
) -> WindowOptions {
    make_modal(dialog_window_options(bounds, title, true))
}

/// Modal dialog that resizes when the opening height is at least [`RESIZE_MIN_HEIGHT`].
pub fn window_options_for_height(
    bounds: Bounds<Pixels>,
    title: impl Into<SharedString>,
) -> WindowOptions {
    if f32::from(bounds.size.height) >= RESIZE_MIN_HEIGHT {
        resizable_window_options(bounds, title)
    } else {
        window_options(bounds, title)
    }
}

/// Same chrome as [`window_options`], without modality.
///
/// Python keyboard-shortcuts help stays non-modal so the app can be used beside it.
pub fn nonmodal_window_options(
    bounds: Bounds<Pixels>,
    title: impl Into<SharedString>,
) -> WindowOptions {
    dialog_window_options(bounds, title, false)
}

/// Same as [`nonmodal_window_options`], but the frame can be dragged larger.
pub fn resizable_nonmodal_window_options(
    bounds: Bounds<Pixels>,
    title: impl Into<SharedString>,
) -> WindowOptions {
    dialog_window_options(bounds, title, true)
}

fn dialog_window_options(
    bounds: Bounds<Pixels>,
    title: impl Into<SharedString>,
    resizable: bool,
) -> WindowOptions {
    let title = title.into();
    PENDING_CLIENT.with(|pending| {
        *pending.borrow_mut() = Some((title.to_string(), bounds.size));
    });
    let mut options = gpui_kit::component::TitleBar::window_options();
    options.window_bounds = Some(WindowBounds::Windowed(bounds));
    options.is_resizable = resizable;
    options.is_minimizable = false;
    options.window_background = WindowBackgroundAppearance::MicaBackdrop;
    // `fit_height` may make the window lower than its first size.
    options.window_min_size = Some(size(bounds.size.width, px(MIN_HEIGHT)));
    with_title(options, title)
}

/// Parent the next window to the active owner and block that owner until close.
pub fn make_modal(mut options: WindowOptions) -> WindowOptions {
    hsk_win::window_vis::ensure_dialog_owner();
    options.kind = WindowKind::Dialog;
    options
}

/// Put `title` on the HWND so the Windows taskbar shows the window name.
pub fn with_title(mut options: WindowOptions, title: impl Into<SharedString>) -> WindowOptions {
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(title.into());
    }
    options
}

/// Apply the HWND title and the HSK taskbar / Alt-Tab icon to a newly opened window.
pub fn apply_taskbar_chrome(window: &mut Window, cx: &mut App, title: &str) {
    window.set_window_title(title);
    window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
    apply_taskbar_icon();
    hsk_win::window_vis::bind_modal_dialog(title);
    if window.is_resizable() {
        let _ = hsk_win::keep_dialog_resize_frame(title);
    } else {
        let _ = hsk_win::lock_dialog_frame(title);
    }
    fit_pending_client_size(window, title);
    raise_dialog_window(window, cx, title);
}

/// Bring a newly opened action or dialog window to the foreground.
///
/// App windows already do this on first show. Action windows such as Settings
/// Editor used to stay behind until a taskbar click.
fn raise_dialog_window(window: &mut Window, cx: &mut App, title: &str) {
    crate::caption_chrome::raise_app_window(window, title);
    let deferred = title.to_string();
    window.defer(cx, move |window, _| {
        crate::caption_chrome::raise_app_window(window, &deferred);
    });
}

/// Restore the client size requested by [`window_options`] after GPUI opens the HWND.
fn fit_pending_client_size(window: &Window, title: &str) {
    let Some((pending_title, size)) = PENDING_CLIENT.with(|pending| pending.borrow_mut().take())
    else {
        return;
    };
    if pending_title != title {
        return;
    }
    let scale = window.scale_factor();
    let client_w = (f32::from(size.width) * scale).round() as i32;
    let client_h = (f32::from(size.height) * scale).round() as i32;
    let _ = hsk_win::window_vis::fit_gpui_client_size(title, client_w, client_h);
}

/// Window fill of a dialog: the same Python wallpaper as the main apps.
pub fn fill(cx: &App) -> Background {
    crate::caption_chrome::window_fill(
        Theme::global(cx).is_dark(),
        crate::caption_chrome::light_window_bg(),
    )
}

/// State for [`fit_height`]: auto-fit until the user drags the frame.
#[derive(Clone, Default)]
pub(crate) struct FitHeightState {
    content_h: Option<i32>,
    fitted_h: Option<i32>,
    applied: bool,
    pub(crate) user_resized: bool,
}

/// Fit-height state for this window. Call only while rendering.
pub(crate) fn fit_state(window: &mut Window, cx: &mut App) -> Entity<FitHeightState> {
    window.use_keyed_state("dialog-fit-height", cx, |_, _| FitHeightState::default())
}

/// Make the window exactly as tall as `content`, up to `max_height`, on the dialog fill.
///
/// `content` is the root column with the title bar, the body, and the buttons. It must
/// not set its own height: lists inside it (`flex_1` + `min_h_0` + scrolling) take the
/// height of their rows and start to scroll at the limit. The window follows later
/// changes too, for example when a status line appears.
///
/// After the user drags the frame, auto-fit stops and the column fills the window.
///
/// Dialogs built around a text editor that fills the window do not need this.
pub fn user_resized(window: &mut Window, cx: &mut App) -> bool {
    fit_state(window, cx).read(cx).user_resized
}

/// Stop auto-fit so a corner drag can keep the new size.
pub(crate) fn mark_user_resized(
    fitted: &Entity<FitHeightState>,
    window: &mut Window,
    cx: &mut App,
) {
    if !fitted.read(cx).user_resized {
        fitted.update(cx, |fitted, _| fitted.user_resized = true);
        window.refresh();
    }
}

pub fn fit_height<E>(content: E, max_height: f32, window: &mut Window, cx: &mut App) -> E
where
    E: Styled + ParentElement,
{
    let limit = window.display(cx).map_or(max_height, |display| {
        max_height.min(f32::from(display.bounds().size.height) - SCREEN_MARGIN)
    });
    let fitted = fit_state(window, cx);
    let user_resized = fitted.read(cx).user_resized;
    let mut content = content.relative().w_full().bg(fill(cx));
    if user_resized {
        content = content.h_full();
    } else {
        content = content.max_h(px(limit));
    }
    content.on_prepaint(move |bounds, window, cx| {
        let scale = window.scale_factor();
        let want = (f32::from(bounds.size.height) * scale).ceil() as i32;
        let client_h = (f32::from(window.viewport_size().height) * scale).round() as i32;
        let state = fitted.read(cx).clone();
        if state.user_resized {
            return;
        }
        if let Some(fitted_h) = state.fitted_h {
            if (client_h - fitted_h).abs() <= 4 {
                if !state.applied {
                    fitted.update(cx, |fitted, _| fitted.applied = true);
                }
            } else if state.applied && client_h > fitted_h + 4 {
                fitted.update(cx, |fitted, _| fitted.user_resized = true);
                window.refresh();
                return;
            }
        }
        // React to the content only: if another program resizes the window, leave it.
        if state.content_h == Some(want) {
            return;
        }
        let Ok(handle) = HasWindowHandle::window_handle(window) else {
            return;
        };
        let RawWindowHandle::Win32(handle) = handle.as_raw() else {
            return;
        };
        let hwnd = handle.hwnd.get();
        // Only the first fit keeps the dialog centered; later the caption stays put.
        let first = state.content_h.is_none();
        fitted.update(cx, |fitted, _| {
            fitted.content_h = Some(want);
            fitted.fitted_h = Some(want);
        });
        // Windows reports the new size back to GPUI at once, so leave this frame first.
        cx.foreground_executor()
            .spawn(async move {
                hsk_win::window_vis::set_client_height(hwnd, want, first);
            })
            .detach();
    })
}

/// Close the window with Esc, as Qt dialogs do. Keep the subscription on the view.
pub fn close_on_escape<T: 'static>(window: &Window, cx: &mut Context<T>) -> Subscription {
    let handle = Window::window_handle(window);
    cx.observe_keystrokes(move |_, event, window, _| {
        let key = &event.keystroke;
        if Window::window_handle(window) == handle
            && key.key == "escape"
            && !key.modifiers.modified()
        {
            window.remove_window();
        }
    })
}

/// Set the process HSK icon on every open GPUI window.
pub fn apply_taskbar_icon() {
    let Ok(root) = crate::worker::find_project_root() else {
        return;
    };
    let icon = crate::worker::app_icon_path(&root);
    if icon.is_file() {
        let _ = hsk_win::apply_window_icons(Some(icon.as_path()));
    }
}

/// Title bar with the app icon, a caption label, and a Close button.
pub fn title_bar(title: impl Into<SharedString>, window: &Window, cx: &App) -> impl IntoElement {
    let title = title.into();
    let icon = crate::caption_chrome::app_caption_icon_path(cx);
    let dark = Theme::global(cx).is_dark();
    let text: Hsla = if dark {
        rgb(0xF3_F3_F3)
    } else {
        rgb(0x12_2A_3A)
    }
    .into();
    crate::caption_chrome::caption_title_bar()
        .window_controls(false)
        .bg(transparent_black())
        .border_color(transparent_black())
        .child(
            h_flex()
                .w_full()
                .h_full()
                .items_center()
                .child(crate::caption_chrome::caption_icon_button(
                    icon,
                    text,
                    title.clone(),
                    window,
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .text_color(text)
                        .child(title),
                )
                .child(close_button()),
        )
}

/// Caption Close control. Windows handles the hit through `WindowControlArea`.
pub fn close_button() -> impl IntoElement {
    div()
        .id("dialog-close")
        .flex()
        .w(px(46.))
        .h_full()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .occlude()
        .cursor_default()
        .tooltip(crate::tooltip::hover("Close"))
        .hover(|style| style.bg(rgb(0xC4_2B_1C)).text_color(rgb(0xFF_FF_FF)))
        .window_control_area(WindowControlArea::Close)
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            cx.stop_propagation();
            window.prevent_default();
        })
        .on_click(|_, window, _| window.remove_window())
        .child(Icon::new(IconName::WindowClose).small())
}
