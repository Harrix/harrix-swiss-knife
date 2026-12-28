//! Shared hover tooltip for `div().id(...).tooltip(...)`.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// A click can open a dialog over the pointer. This window gets no more mouse moves then,
/// so the tooltip would stay on the screen.
struct ActiveOnly(AnyView);

impl Render for ActiveOnly {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().when(window.is_window_active(), |el| el.child(self.0.clone()))
    }
}

/// Build a Fluent hover tooltip from static or owned text.
pub fn hover(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |window, cx| {
        let tip: AnyView = Tooltip::new(text.clone()).build(window, cx).into();
        cx.new(|_| ActiveOnly(tip)).into()
    }
}
