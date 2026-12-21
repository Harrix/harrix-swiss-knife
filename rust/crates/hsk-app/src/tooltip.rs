//! Shared hover tooltip for `div().id(...).tooltip(...)`.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::*;

/// Build a Fluent hover tooltip from static or owned text.
pub fn hover(
    text: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |window, cx| Tooltip::new(text.clone()).build(window, cx).into()
}
