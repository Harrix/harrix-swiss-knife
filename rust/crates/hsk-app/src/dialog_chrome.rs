//! Fixed-size dialog windows matching Python `QDialog` chrome.
//!
//! Python action dialogs and About have a caption with Close only: no
//! minimize, no maximize, and no full-screen expand. GPUI drops
//! `WS_THICKFRAME` and `WS_MAXIMIZEBOX` when `is_resizable` is false.

use crate::identity_menu::{div, h_flex};
use gpui_kit::component::theme::Theme;
use gpui_kit::component::Icon;
use gpui_kit::component::IconName;
use gpui_kit::component::Sizable as _;
use gpui_kit::*;

/// Window options for a Python-style fixed dialog.
pub fn window_options(bounds: Bounds<Pixels>, title: impl Into<SharedString>) -> WindowOptions {
    let mut options = gpui_kit::component::TitleBar::window_options();
    options.window_bounds = Some(WindowBounds::Windowed(bounds));
    options.is_resizable = false;
    options.is_minimizable = false;
    options.window_min_size = Some(bounds.size);
    with_title(options, title)
}

/// Put `title` on the HWND so the Windows taskbar shows the window name.
pub fn with_title(mut options: WindowOptions, title: impl Into<SharedString>) -> WindowOptions {
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(title.into());
    }
    options
}

/// Apply the HWND title and the HSK taskbar / Alt-Tab icon to a newly opened window.
pub fn apply_taskbar_chrome(window: &mut Window, title: &str) {
    window.set_window_title(title);
    apply_taskbar_icon();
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
