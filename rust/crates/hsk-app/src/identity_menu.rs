//! App-wide middle-click identity menu.
//!
//! Python installs one event filter for every widget: middle-click copies the
//! object name, class name, and visible text. GPUI has no retained widget tree,
//! so `div` / `h_flex` / `v_flex` record bounds and text while the window paints.
//! A root host opens the same three copy commands. Command cards and the tray
//! menu stop middle-click propagation, so their own menus stay in charge.

use std::collections::HashMap;

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::component::theme::Theme;
use gpui_kit::*;

const COPY_TEXT_PREVIEW_MAX_LEN: usize = 40;
const NUMERIC_NOISE_MAX_LETTERS: usize = 4;
const HOST_ID: &str = "hsk-identity-host";
const RESIZE_MIN_W: f32 = 240.;
const RESIZE_MIN_H: f32 = 80.;

/// Corner-drag state for a resizable window. GPUI's Windows backend leaves
/// `start_window_resize` empty, so the grip has to change the size itself.
#[derive(Clone, Copy)]
struct DialogResizeDrag {
    start: Point<Pixels>,
    size: Size<Pixels>,
}

/// Recorded element under the cursor.
#[derive(Clone)]
struct IdentityNode {
    bounds: Bounds<Pixels>,
    object_name: String,
    class_name: &'static str,
    text: Option<String>,
}

#[derive(Clone)]
enum ChildIdentity {
    Text(String),
    Button,
    Nested,
    Other,
}

struct WindowIdentity {
    nodes: Vec<IdentityNode>,
    name_counts: HashMap<String, u32>,
    overlay: Entity<IdentityOverlay>,
}

#[derive(Default)]
struct IdentityGlobal {
    windows: HashMap<u64, WindowIdentity>,
}

impl Global for IdentityGlobal {}

struct IdentityPopup {
    menu: Entity<PopupMenu>,
    position: Point<Pixels>,
    _subscription: Subscription,
}

struct IdentityOverlay {
    popup: Option<IdentityPopup>,
}

/// A `Div` that records identity for the middle-click menu.
pub struct IdentityDiv {
    inner: Div,
    class_name: &'static str,
    children: Vec<ChildIdentity>,
    direct_text: Vec<String>,
}

/// Construct a recorded [`Div`].
#[track_caller]
pub fn div() -> IdentityDiv {
    IdentityDiv::new(gpui_kit::div(), "Div")
}

/// Construct a recorded horizontal flex [`Div`].
#[track_caller]
pub fn h_flex() -> IdentityDiv {
    IdentityDiv::new(gpui_kit::component::h_flex(), "HFlex")
}

/// Construct a recorded vertical flex [`Div`].
#[track_caller]
pub fn v_flex() -> IdentityDiv {
    IdentityDiv::new(gpui_kit::component::v_flex(), "VFlex")
}

impl IdentityDiv {
    fn new(inner: Div, class_name: &'static str) -> Self {
        Self {
            inner,
            class_name,
            children: Vec::new(),
            direct_text: Vec::new(),
        }
    }

    fn visible_text(&self) -> Option<String> {
        let text = self.direct_text.join(" ");
        let text = text.trim();
        if text.is_empty() {
            None
        } else {
            Some(text.to_string())
        }
    }
}

/// Wrap a window root so middle-click opens the identity menu.
pub fn attach(window: &mut Window, cx: &mut App, content: impl IntoElement) -> impl IntoElement {
    begin_frame(window, cx);
    let overlay = overlay_entity(window, cx);
    let show_grip = window.is_resizable() && !window.is_maximized() && !window.is_fullscreen();
    let fit = crate::dialog_chrome::fit_state(window, cx);
    let drag = window.use_keyed_state("dialog-resize-drag", cx, |_, _| None::<DialogResizeDrag>);
    let host = gpui_kit::div()
        .id(HOST_ID)
        .size_full()
        .relative()
        .on_mouse_down(MouseButton::Middle, {
            move |event: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                open_identity_menu(event.position, window, cx);
            }
        })
        .child(content);
    let host = if show_grip {
        host.child(resize_drag_layer(drag.clone()))
            .child(resize_grip(cx, drag, fit))
    } else {
        host
    };
    host.child(overlay)
}

/// Window-level move/up so a corner drag keeps resizing after the pointer
/// leaves the grip. Div `on_mouse_move` only fires while that element is hovered.
fn resize_drag_layer(drag: Entity<Option<DialogResizeDrag>>) -> impl IntoElement {
    gpui_kit::canvas(
        |_, _, _| (),
        move |_, _, window, _| {
            let drag_move = drag.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble {
                    apply_resize_drag(&drag_move, event, window, cx);
                }
            });
            let drag_up = drag.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Bubble && event.button == MouseButton::Left {
                    drag_up.update(cx, |drag, _| *drag = None);
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

fn apply_resize_drag(
    drag: &Entity<Option<DialogResizeDrag>>,
    event: &MouseMoveEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(state) = *drag.read(cx) else {
        return;
    };
    if event.pressed_button != Some(MouseButton::Left) {
        drag.update(cx, |drag, _| *drag = None);
        return;
    }
    let width = (state.size.width + (event.position.x - state.start.x)).max(px(RESIZE_MIN_W));
    let height = (state.size.height + (event.position.y - state.start.y)).max(px(RESIZE_MIN_H));
    window.resize(size(width, height));
}

/// Dots in the bottom-right corner of a resizable window.
fn resize_grip(
    cx: &App,
    drag: Entity<Option<DialogResizeDrag>>,
    fit: Entity<crate::dialog_chrome::FitHeightState>,
) -> impl IntoElement {
    let color = Theme::global(cx).muted_foreground;
    let mut grip = gpui_kit::div()
        .id("dialog-resize-grip")
        .absolute()
        .right(px(2.))
        .bottom(px(2.))
        .w(px(16.))
        .h(px(16.))
        .occlude()
        .cursor(CursorStyle::ResizeUpLeftDownRight)
        .on_mouse_down(
            MouseButton::Left,
            move |event: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                crate::dialog_chrome::mark_user_resized(&fit, window, cx);
                let start = event.position;
                let size = window.viewport_size();
                drag.update(cx, |drag, _| {
                    *drag = Some(DialogResizeDrag { start, size });
                });
            },
        );
    for (x, y) in [
        (12., 4.),
        (8., 8.),
        (12., 8.),
        (4., 12.),
        (8., 12.),
        (12., 12.),
    ] {
        grip = grip.child(
            gpui_kit::div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(2.))
                .h(px(2.))
                .rounded_full()
                .bg(color),
        );
    }
    grip
}

impl Styled for IdentityDiv {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl InteractiveElement for IdentityDiv {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.inner.interactivity()
    }
}

impl ParentElement for IdentityDiv {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        for mut element in elements {
            let child = classify_child(&mut element);
            if let ChildIdentity::Text(text) = &child {
                if !text.trim().is_empty() {
                    self.direct_text.push(text.clone());
                }
            }
            self.children.push(child);
            self.inner.extend(std::iter::once(element));
        }
    }
}

impl Element for IdentityDiv {
    type RequestLayoutState = <Div as Element>::RequestLayoutState;
    type PrepaintState = <Div as Element>::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        Element::id(&self.inner)
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        self.inner.source_location()
    }

    fn a11y_role(&self) -> Option<accesskit::Role> {
        self.inner.a11y_role()
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        self.inner.write_a11y_info(node);
    }

    fn a11y_synthetic_children(
        &mut self,
        prepaint: &mut Self::PrepaintState,
        builder: &mut A11ySubtreeBuilder,
    ) {
        self.inner.a11y_synthetic_children(prepaint, builder);
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.inner.request_layout(id, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let object_name = resolve_object_name(
            window,
            cx,
            Element::id(&self.inner),
            self.class_name,
            self.visible_text().as_deref(),
        );
        record_node(
            window,
            cx,
            IdentityNode {
                bounds,
                object_name: object_name.clone(),
                class_name: self.class_name,
                text: self.visible_text(),
            },
        );

        let children = self.children.clone();
        self.inner = std::mem::replace(&mut self.inner, gpui_kit::div()).on_children_prepainted(
            move |child_bounds, window, cx| {
                record_child_nodes(window, cx, &children, &child_bounds);
            },
        );

        self.inner
            .prepaint(id, inspector_id, bounds, request_layout, window, cx)
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner.paint(
            id,
            inspector_id,
            bounds,
            request_layout,
            prepaint,
            window,
            cx,
        );
    }
}

impl Render for IdentityOverlay {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(popup) = self.popup.as_ref() else {
            return gpui_kit::div().into_any_element();
        };
        deferred(
            anchored()
                .position(popup.position)
                .snap_to_window_with_margin(px(8.))
                .child(popup.menu.clone()),
        )
        .with_priority(gpui_kit::base::POPUP_PRIORITY)
        .into_any_element()
    }
}

fn classify_child(element: &mut AnyElement) -> ChildIdentity {
    if let Some(text) = element.downcast_mut::<SharedString>() {
        return ChildIdentity::Text(text.to_string());
    }
    if element.downcast_mut::<IdentityDiv>().is_some()
        || element.downcast_mut::<Stateful<IdentityDiv>>().is_some()
    {
        return ChildIdentity::Nested;
    }
    if element.downcast_mut::<Button>().is_some() {
        return ChildIdentity::Button;
    }
    ChildIdentity::Other
}

fn record_child_nodes(
    window: &mut Window,
    cx: &mut App,
    children: &[ChildIdentity],
    child_bounds: &[Bounds<Pixels>],
) {
    if children.len() != child_bounds.len() {
        return;
    }
    for (child, bounds) in children.iter().zip(child_bounds.iter()) {
        match child {
            ChildIdentity::Text(text) if !text.trim().is_empty() => {
                let object_name = allocate_child_name(window, cx, "Text", Some(text));
                record_node(
                    window,
                    cx,
                    IdentityNode {
                        bounds: *bounds,
                        object_name,
                        class_name: "Text",
                        text: Some(text.clone()),
                    },
                );
            }
            ChildIdentity::Button => {
                let object_name = allocate_child_name(window, cx, "Button", None);
                record_node(
                    window,
                    cx,
                    IdentityNode {
                        bounds: *bounds,
                        object_name,
                        class_name: "Button",
                        text: None,
                    },
                );
            }
            _ => {}
        }
    }
}

fn begin_frame(window: &mut Window, cx: &mut App) {
    let window_id = window.window_handle().window_id().as_u64();
    ensure_global(cx);
    let overlay = {
        let global = cx.global_mut::<IdentityGlobal>();
        if let Some(state) = global.windows.get_mut(&window_id) {
            state.nodes.clear();
            state.name_counts.clear();
            None
        } else {
            Some(())
        }
    };
    if overlay.is_some() {
        let entity = cx.new(|_| IdentityOverlay { popup: None });
        cx.global_mut::<IdentityGlobal>().windows.insert(
            window_id,
            WindowIdentity {
                nodes: Vec::new(),
                name_counts: HashMap::new(),
                overlay: entity,
            },
        );
    }
}

fn overlay_entity(window: &mut Window, cx: &mut App) -> Entity<IdentityOverlay> {
    let window_id = window.window_handle().window_id().as_u64();
    ensure_global(cx);
    if let Some(state) = cx.global::<IdentityGlobal>().windows.get(&window_id) {
        return state.overlay.clone();
    }
    begin_frame(window, cx);
    cx.global::<IdentityGlobal>()
        .windows
        .get(&window_id)
        .expect("identity window state")
        .overlay
        .clone()
}

fn ensure_global(cx: &mut App) {
    if cx.try_global::<IdentityGlobal>().is_none() {
        cx.set_global(IdentityGlobal::default());
    }
}

fn resolve_object_name(
    window: &mut Window,
    cx: &mut App,
    id: Option<ElementId>,
    class_name: &str,
    text: Option<&str>,
) -> String {
    if let Some(id) = id {
        let name = id.to_string();
        if !name.trim().is_empty() {
            return name;
        }
    }
    allocate_name(window, cx, class_name, text)
}

fn allocate_child_name(
    window: &mut Window,
    cx: &mut App,
    class_name: &str,
    text: Option<&str>,
) -> String {
    allocate_name(window, cx, class_name, text)
}

fn allocate_name(
    window: &mut Window,
    cx: &mut App,
    class_name: &str,
    text: Option<&str>,
) -> String {
    let base = compose_object_name_base(class_name, text);
    let window_id = window.window_handle().window_id().as_u64();
    ensure_global(cx);
    let global = cx.global_mut::<IdentityGlobal>();
    let Some(state) = global.windows.get_mut(&window_id) else {
        return base;
    };
    let count = state.name_counts.entry(base.clone()).or_insert(0);
    *count += 1;
    if *count == 1 {
        base
    } else {
        format!("{base}_{count}")
    }
}

fn record_node(window: &mut Window, cx: &mut App, mut node: IdentityNode) {
    // Overflowed rows keep their layout size; clip to the painted mask so a
    // wide sidebar item cannot steal a middle-click in the neighboring pane.
    node.bounds = node.bounds.intersect(&window.content_mask().bounds);
    if node.bounds.size.width <= px(0.) || node.bounds.size.height <= px(0.) {
        return;
    }
    let window_id = window.window_handle().window_id().as_u64();
    ensure_global(cx);
    if let Some(state) = cx
        .global_mut::<IdentityGlobal>()
        .windows
        .get_mut(&window_id)
    {
        state.nodes.push(node);
    }
}

fn open_identity_menu(position: Point<Pixels>, window: &mut Window, cx: &mut App) {
    let Some(node) = hit_test(window, cx, position) else {
        return;
    };
    let object_name = node.object_name.clone();
    let class_name = node.class_name.to_string();
    let text = node.text.clone();
    let menu = PopupMenu::build(window, cx, move |menu, _window, menu_cx| {
        crate::app_menu::set_menu_dark(
            gpui_kit::component::theme::Theme::global(menu_cx).is_dark(),
        );
        let mut menu = menu
            .item(
                PopupMenuItem::new(format!("Copy object name ({object_name})"))
                    .icon(crate::app_menu::menu_icon(
                        gpui_kit::assets::IconName::ClipboardCopy,
                    ))
                    .on_click({
                        let object_name = object_name.clone();
                        move |_, _, cx| copy_text(cx, object_name.clone())
                    }),
            )
            .item(
                PopupMenuItem::new(format!("Copy class name ({class_name})"))
                    .icon(crate::app_menu::menu_icon(
                        gpui_kit::assets::IconName::ClipboardCopy,
                    ))
                    .on_click({
                        let class_name = class_name.clone();
                        move |_, _, cx| copy_text(cx, class_name.clone())
                    }),
            );
        if let Some(text) = text.clone() {
            let preview = truncate_text_preview(&text, COPY_TEXT_PREVIEW_MAX_LEN);
            menu = menu.item(
                PopupMenuItem::new(format!("Copy text: {preview}"))
                    .icon(crate::app_menu::menu_icon(
                        gpui_kit::assets::IconName::ClipboardCopy,
                    ))
                    .on_click({
                        let text = text.clone();
                        move |_, _, cx| copy_text(cx, text.clone())
                    }),
            );
        }
        menu
    });
    if menu.read(cx).is_empty() {
        return;
    }
    let overlay = overlay_entity(window, cx);
    let subscription = overlay.update(cx, |_, cx| {
        cx.subscribe(&menu, move |this, _, _: &DismissEvent, cx| {
            this.popup = None;
            cx.notify();
        })
    });
    menu.focus_handle(cx).focus(window, cx);
    overlay.update(cx, |this, cx| {
        this.popup = Some(IdentityPopup {
            menu,
            position,
            _subscription: subscription,
        });
        cx.notify();
    });
    window.refresh();
}

fn hit_test(window: &mut Window, cx: &mut App, position: Point<Pixels>) -> Option<IdentityNode> {
    let window_id = window.window_handle().window_id().as_u64();
    let state = cx.try_global::<IdentityGlobal>()?.windows.get(&window_id)?;
    let mut best: Option<(f32, IdentityNode)> = None;
    for node in &state.nodes {
        if !node.bounds.contains(&position) {
            continue;
        }
        let area = f32::from(node.bounds.size.width) * f32::from(node.bounds.size.height);
        let replace = match &best {
            Some((best_area, _)) => area <= *best_area,
            None => true,
        };
        if replace {
            best = Some((area, node.clone()));
        }
    }
    best.map(|(_, node)| node)
}

fn copy_text(cx: &mut App, text: impl Into<String>) {
    crate::toast::copy_text(cx, text);
}

fn compose_object_name_base(class_name: &str, text: Option<&str>) -> String {
    let class_snake = pascal_to_snake(class_name);
    let slug = text.map(slugify).unwrap_or_default().to_lowercase();
    if !slug.is_empty() && !slug_is_numeric_noise(&slug) {
        format!("{class_snake}_{slug}")
    } else {
        class_snake
    }
}

fn pascal_to_snake(name: &str) -> String {
    let cleaned = name.trim().replace('-', "_");
    if cleaned.is_empty() {
        return "widget".into();
    }
    if cleaned.chars().all(|ch| !ch.is_uppercase()) {
        return cleaned;
    }
    let chars: Vec<char> = cleaned.chars().collect();
    let mut out = String::new();
    for (index, ch) in chars.iter().enumerate() {
        if ch.is_uppercase() && index > 0 {
            let prev = chars[index - 1];
            let next = chars.get(index + 1).copied();
            let boundary = prev.is_lowercase()
                || prev.is_ascii_digit()
                || (prev.is_uppercase() && next.is_some_and(|item| item.is_lowercase()));
            if boundary && !out.ends_with('_') {
                out.push('_');
            }
        }
        out.extend(ch.to_lowercase());
    }
    out
}

fn slugify(text: &str) -> String {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join("_");
    let slug: String = collapsed
        .chars()
        .filter(|ch| ch.is_alphanumeric() || *ch == '_')
        .take(48)
        .collect();
    slug.trim_matches('_').to_string()
}

fn slug_is_numeric_noise(slug: &str) -> bool {
    let letters = slug.chars().filter(|ch| ch.is_alphabetic()).count();
    let digits = slug.chars().filter(|ch| ch.is_ascii_digit()).count();
    digits > 0 && letters <= NUMERIC_NOISE_MAX_LETTERS
}

fn truncate_text_preview(text: &str, max_len: usize) -> String {
    let preview = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if max_len == 0 {
        return "…".into();
    }
    if preview.chars().count() <= max_len {
        return preview;
    }
    let clipped: String = preview.chars().take(max_len).collect();
    format!("{}…", clipped.trim_end())
}
