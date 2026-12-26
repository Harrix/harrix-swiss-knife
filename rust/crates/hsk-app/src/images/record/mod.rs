//! Screen recording: adjustable frame, sound, countdown, timer, then the editor.
//!
//! The frame window covers the whole desktop. Its window region leaves only the
//! border, labels and toolbar, so clicks inside the frame reach other programs.

mod editor;
mod ffmpeg;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::ElementExt as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::identity_menu::{div, h_flex, v_flex, IdentityDiv};
use crate::screenshot::geometry::{
    edge_guides, handle_points, hit_test_handle, resize_to, snap_to_edges, transform_rect, Handle,
    IRect,
};
use crate::speech::InputDevice;
use ffmpeg::Recorder;

const TITLE: &str = "Screen record";
const FRAME_TITLE: &str = "Record region frame";
const BORDER: f32 = 4.;
const HANDLE: f32 = 8.;
const MOVE_HANDLE: f32 = 12.;
const TOOLBAR_GAP: f32 = 16.;
const INNER_MARGIN: f32 = 8.;
const SNAP: f32 = 8.;
const MIN_REGION: i32 = 32;
const LABEL_GAP: f32 = 6.;
const LABEL: (f32, f32) = (60., 24.);
const LABEL_EDITOR: (f32, f32) = (84., 34.);
const MENU_ROW: f32 = 30.;
const NOTICE_TIME: Duration = Duration::from_secs(6);
const TICK: Duration = Duration::from_millis(50);
const IDLE_TIP: &str = "Ready — drag top-left to move, other handles to resize";

const BLUE: u32 = 0x00_AE_FF_FF;
const RED: u32 = 0xDC_28_28_FF;
const ICON_RED: u32 = 0xE5_39_35_FF;

/// Values of `screen_record_audio` with their labels.
const AUDIO: [(&str, &str); 4] = [
    ("none", "No audio"),
    ("mic", "Microphone"),
    ("system", "System audio"),
    ("mic_and_system", "Mic + system"),
];
const DEFAULT_AUDIO: usize = 2;

/// Whether a recording frame is open.
static OPEN: AtomicBool = AtomicBool::new(false);

enum Phase {
    Ready,
    Countdown(Instant),
    /// ffmpeg is starting or finishing.
    Busy,
    Recording {
        recorder: Recorder,
        started: Instant,
        shown: u64,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Menu {
    Audio,
    Microphone,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Width,
    Height,
}

struct Drag {
    handle: Handle,
    from: (i32, i32),
    region: IRect,
}

struct SizeEdit {
    side: Side,
    input: Entity<InputState>,
    _events: Subscription,
}

struct FrameView {
    root: PathBuf,
    dark: bool,
    /// The whole desktop in physical pixels.
    desktop: IRect,
    region: IRect,
    audio: usize,
    microphones: Vec<InputDevice>,
    microphone: usize,
    countdown: u64,
    phase: Phase,
    status: SharedString,
    focus: FocusHandle,
    hover: Option<Handle>,
    drag: Option<Drag>,
    snap: (Vec<i32>, Vec<i32>),
    edit: Option<SizeEdit>,
    menu: Option<Menu>,
    toolbar: Size<Pixels>,
    hint: Option<SharedString>,
    hint_size: Size<Pixels>,
    notice: Option<(SharedString, Instant)>,
    /// Window region that is set now. Empty means the whole window.
    visible: Option<Vec<(i32, i32, i32, i32)>>,
}

impl Drop for FrameView {
    fn drop(&mut self) {
        OPEN.store(false, Ordering::SeqCst);
    }
}

/// Start region selection, then show the recording frame.
pub fn start(cx: &mut App, root: PathBuf, dark: bool) {
    if OPEN.load(Ordering::SeqCst) {
        let text = "A recording session is already open.";
        crate::dialog_parts::open_message(cx, dark, TITLE, text);
        return;
    }
    if !root.join("ffmpeg.exe").is_file() {
        let text = "ffmpeg.exe was not found in the project root.\n\
                    Use Development → Download optimize dependencies.";
        crate::dialog_parts::open_message(cx, dark, TITLE, text);
        return;
    }
    crate::screenshot::pick_region(cx, move |cx, region| match region {
        Some((x, y, w, h)) => open_frame(cx, root.clone(), dark, IRect::from_size(x, y, w, h)),
        None => crate::console::print_note("Screen recording cancelled or unavailable"),
    });
}

fn open_frame(cx: &mut App, root: PathBuf, dark: bool, region: IRect) {
    let screens = hsk_win::list_screens();
    let Some((x, y, w, h)) = hsk_win::virtual_screen_bounds(&screens) else {
        return;
    };
    if OPEN.swap(true, Ordering::SeqCst) {
        return;
    }
    let desktop = IRect::from_size(x, y, w, h);
    let center = region.center();
    let screen = screens
        .iter()
        .find(|s| IRect::from_size(s.x, s.y, s.width, s.height).contains(center))
        .or_else(|| screens.first())
        .cloned();
    let Some(screen) = screen else {
        OPEN.store(false, Ordering::SeqCst);
        return;
    };
    let background = WindowBackgroundAppearance::Transparent;
    let options = crate::screenshot::popup_options(FRAME_TITLE, &screen, background);
    let task = gpui_kit::open_window(options, cx, move |window, cx| {
        crate::fonts::apply_ui_font(cx);
        window.set_background_appearance(WindowBackgroundAppearance::Transparent);
        cx.new(|cx| {
            let focus = cx.focus_handle();
            focus.focus(window, cx);
            FrameView::new(root, dark, desktop, region, focus)
        })
    });
    cx.spawn(async move |cx| {
        let Ok((handle, view)) = task.await else {
            OPEN.store(false, Ordering::SeqCst);
            return;
        };
        let _ = cx.update(|cx| {
            let _ = hsk_win::prepare_gpui_popup(FRAME_TITLE);
            crate::screenshot::place_popup(FRAME_TITLE, x, y, w, h);
            // Activation ends the stay-on-top state, so it is set again.
            let _ = hsk_win::activate_gpui_window(FRAME_TITLE);
            crate::screenshot::place_popup(FRAME_TITLE, x, y, w, h);
            view.update(cx, |view, cx| view.load_snap(cx));
        });
        loop {
            cx.background_executor().timer(TICK).await;
            let alive = cx.update(|cx| {
                handle.update(cx, |_, window, cx| {
                    view.update(cx, |view, cx| view.tick(window, cx));
                })
            });
            if alive.is_err() {
                return;
            }
        }
    })
    .detach();
}

impl FrameView {
    fn new(root: PathBuf, dark: bool, desktop: IRect, region: IRect, focus: FocusHandle) -> Self {
        let microphones = crate::speech::list_input_devices();
        let saved = crate::speech::load_saved_microphone();
        let microphone = microphones
            .iter()
            .position(|device| Some(device.id) == saved)
            .unwrap_or(0);
        Self {
            audio: saved_audio(&root),
            countdown: countdown_seconds(&root),
            root,
            dark,
            desktop,
            region: fit_region(region, Handle::SE, desktop),
            microphones,
            microphone,
            phase: Phase::Ready,
            status: "Ready".into(),
            focus,
            hover: None,
            drag: None,
            snap: edge_guides(&[], desktop),
            edit: None,
            menu: None,
            toolbar: size(px(360.), px(48.)),
            hint: None,
            hint_size: size(px(240.), px(28.)),
            notice: None,
            visible: None,
        }
    }

    fn ready(&self) -> bool {
        matches!(self.phase, Phase::Ready)
    }

    fn recording(&self) -> bool {
        matches!(self.phase, Phase::Recording { .. })
    }

    fn uses_microphone(&self) -> bool {
        matches!(AUDIO[self.audio].0, "mic" | "mic_and_system")
    }

    /// Find window edges that attract the frame. Slow with many windows open.
    fn load_snap(&self, cx: &mut Context<Self>) {
        let desktop = self.desktop;
        cx.spawn(async move |this, cx| {
            let snap = cx
                .background_executor()
                .spawn(async move {
                    let rects: Vec<IRect> = hsk_win::snap_rects::list_snap_rects()
                        .into_iter()
                        .map(|rect| IRect::new(rect.left, rect.top, rect.right, rect.bottom))
                        .collect();
                    edge_guides(&rects, desktop)
                })
                .await;
            let _ = this.update(cx, |this, _| this.snap = snap);
        })
        .detach();
    }

    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let f9 = f9_pressed();
        if self
            .notice
            .as_ref()
            .is_some_and(|item| item.1.elapsed() > NOTICE_TIME)
        {
            self.notice = None;
            cx.notify();
        }
        match &mut self.phase {
            Phase::Countdown(_) if f9 => self.set_ready("Ready", cx),
            Phase::Countdown(started) => {
                if started.elapsed().as_secs() >= self.countdown {
                    self.record(window, cx);
                } else {
                    cx.notify();
                }
            }
            Phase::Recording {
                recorder,
                started,
                shown,
            } => {
                if f9 || recorder.ended() {
                    return self.finish(window, cx);
                }
                let seconds = started.elapsed().as_secs();
                if seconds != *shown {
                    *shown = seconds;
                    self.status = clock(seconds).into();
                    cx.notify();
                }
            }
            Phase::Ready | Phase::Busy => {}
        }
    }

    fn set_ready(&mut self, status: &'static str, cx: &mut Context<Self>) {
        self.phase = Phase::Ready;
        self.status = status.into();
        cx.notify();
    }

    fn start_countdown(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.countdown = countdown_seconds(&self.root);
        if self.countdown == 0 {
            return self.record(window, cx);
        }
        self.close_popups(window, cx);
        self.phase = Phase::Countdown(Instant::now());
        self.status = "Countdown".into();
        cx.notify();
    }

    fn record(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_popups(window, cx);
        self.phase = Phase::Busy;
        self.status = "Starting…".into();
        cx.notify();
        let root = self.root.clone();
        let region = self.region;
        let audio = AUDIO[self.audio].0;
        let microphone = self
            .microphones
            .get(self.microphone)
            .map(|device| device.name.clone());
        let work = cx.background_executor().spawn(async move {
            let rect = (region.left, region.top, region.width(), region.height());
            ffmpeg::start(&root, rect, audio, microphone.as_deref())
        });
        cx.spawn(async move |this, cx| {
            // An aborted frame drops the recorder, which deletes the file.
            let result = work.await;
            let _ = this.update(cx, |this, cx| match result {
                Ok((recorder, warning)) => {
                    // Forget a press made before the start.
                    let _ = f9_pressed();
                    this.phase = Phase::Recording {
                        recorder,
                        started: Instant::now(),
                        shown: 0,
                    };
                    this.status = clock(0).into();
                    // The hovered button is gone, so it will not clear its hint.
                    this.hint = None;
                    if !warning.is_empty() {
                        crate::console::print_note(&format!("⚠️ {warning}"));
                        this.notice = Some((warning.into(), Instant::now()));
                    }
                    cx.notify();
                }
                Err(err) => this.fail(&err, cx),
            });
        })
        .detach();
    }

    fn finish(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Phase::Recording { recorder, .. } = std::mem::replace(&mut self.phase, Phase::Busy)
        else {
            return;
        };
        self.status = "Saving…".into();
        cx.notify();
        let work = cx
            .background_executor()
            .spawn(async move { recorder.stop() });
        cx.spawn_in(window, async move |this, cx| {
            let result = work.await;
            let _ = this.update_in(cx, |this, window, cx| match result {
                Ok(path) => {
                    window.remove_window();
                    let (root, dark) = (this.root.clone(), this.dark);
                    cx.defer(move |cx| {
                        let note = format!("Recording saved: {}", path.display());
                        crate::console::print_note(&note);
                        editor::open(cx, root, dark, path);
                        crate::toast::show(cx, &note, 3000, true);
                    });
                }
                Err(err) => this.fail(&err, cx),
            });
        })
        .detach();
    }

    fn fail(&mut self, error: &str, cx: &mut Context<Self>) {
        self.set_ready("Recording failed", cx);
        let (dark, text) = (self.dark, error.trim().to_string());
        crate::console::print_note(&format!("❌ {text}"));
        cx.defer(move |cx| crate::dialog_parts::open_message(cx, dark, TITLE, &text));
    }

    fn close_popups(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        self.edit = None;
        self.hint = None;
        self.drag = None;
        self.focus.focus(window, cx);
    }

    fn choose(&mut self, menu: Menu, index: usize, cx: &mut Context<Self>) {
        self.menu = None;
        match menu {
            Menu::Audio => {
                self.audio = index;
                save_audio(&self.root, AUDIO[index].0);
            }
            Menu::Microphone => {
                self.microphone = index;
                if let Some(device) = self.microphones.get(index) {
                    crate::speech::save_microphone(device.id);
                }
            }
        }
        cx.notify();
    }

    fn edit_size(&mut self, side: Side, window: &mut Window, cx: &mut Context<Self>) {
        let value = match side {
            Side::Width => self.region.width(),
            Side::Height => self.region.height(),
        };
        let input = cx.new(|cx| InputState::new(window, cx).default_value(value.to_string()));
        let events = cx.subscribe_in(&input, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.apply_size(window, cx);
            }
        });
        input.update(cx, |input, cx| {
            input.focus(window, cx);
            input.select_all(window, cx);
        });
        self.menu = None;
        self.edit = Some(SizeEdit {
            side,
            input,
            _events: events,
        });
        cx.notify();
    }

    fn apply_size(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(edit) = self.edit.take() else {
            return;
        };
        self.focus.focus(window, cx);
        cx.notify();
        let Ok(value) = edit.input.read(cx).value().trim().parse::<i32>() else {
            return;
        };
        let value = Some(value.max(MIN_REGION));
        let (width, height) = match edit.side {
            Side::Width => (value, None),
            Side::Height => (None, value),
        };
        self.region = resize_to(self.region, width, height, self.desktop);
    }

    fn mouse_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        if self.menu.take().is_some() {
            return;
        }
        if self.edit.is_some() {
            return self.apply_size(window, cx);
        }
        if !self.ready() {
            return;
        }
        let scale = window.scale_factor();
        let point = self.screen_point(event.position, scale);
        if let Some(handle) = frame_handle(self.region, point, scale) {
            self.load_snap(cx);
            self.drag = Some(Drag {
                handle,
                from: point,
                region: self.region,
            });
        }
    }

    fn mouse_move(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        let scale = window.scale_factor();
        let point = self.screen_point(event.position, scale);
        if let Some(drag) = &self.drag {
            let delta = (point.0 - drag.from.0, point.1 - drag.from.1);
            let moved = transform_rect(drag.region, drag.handle, delta, self.desktop);
            let threshold = (SNAP * scale).round() as i32;
            let (xs, ys) = &self.snap;
            let snapped = snap_to_edges(moved, drag.handle, xs, ys, threshold, self.desktop);
            self.region = fit_region(snapped, drag.handle, self.desktop);
            return cx.notify();
        }
        let hover = self
            .ready()
            .then(|| frame_handle(self.region, point, scale))
            .flatten();
        if hover != self.hover {
            self.hover = hover;
            cx.notify();
        }
    }

    fn screen_point(&self, position: Point<Pixels>, scale: f32) -> (i32, i32) {
        (
            self.desktop.left + (f32::from(position.x) * scale).round() as i32,
            self.desktop.top + (f32::from(position.y) * scale).round() as i32,
        )
    }

    /// Everything the window shows, in window coordinates.
    fn layout(&self, scale: f32) -> Layout {
        let px = |value: f32| (value * scale).round() as i32;
        let monitor = hsk_win::monitor_rect_at(self.region.center().0, self.region.center().1);
        Layout::new(
            self.region
                .translated(-self.desktop.left, -self.desktop.top),
            IRect::new(monitor.0, monitor.1, monitor.2, monitor.3)
                .intersected(self.desktop)
                .translated(-self.desktop.left, -self.desktop.top),
            (
                px(f32::from(self.toolbar.width)),
                px(f32::from(self.toolbar.height)),
            ),
            scale,
        )
    }

    /// Cut the window to its visible parts after this update.
    fn show_only(&mut self, rects: Vec<(i32, i32, i32, i32)>, window: &Window, cx: &mut App) {
        if self.visible.as_ref() == Some(&rects) {
            return;
        }
        self.visible = Some(rects.clone());
        window.defer(cx, move |_, _| {
            let _ = hsk_win::set_gpui_window_hit_rects(FRAME_TITLE, &rects);
        });
    }

    fn border(&self, layout: &Layout, scale: f32) -> impl IntoElement {
        let color = if self.recording() { RED } else { BLUE };
        // The handles reach into the picture, so a recording goes without them.
        let handles: &[IRect] = if self.ready() { &layout.handles } else { &[] };
        layout
            .border
            .iter()
            .chain(handles)
            .map(|rect| place(div(), *rect, scale).bg(rgba(color)))
            .collect::<Vec<_>>()
            .into_iter()
            .fold(div().absolute().inset_0(), ParentElement::child)
    }

    fn size_label(
        &self,
        side: Side,
        rect: IRect,
        scale: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (id, value) = match side {
            Side::Width => ("record-width", self.region.width()),
            Side::Height => ("record-height", self.region.height()),
        };
        place(div(), rect, scale)
            .id(id)
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(4.))
            .bg(rgba(0x14_14_14_C0))
            .text_color(rgba(0xE6_E6_E6_FF))
            .text_size(px(17.))
            .font_weight(FontWeight::BOLD)
            .cursor(CursorStyle::IBeam)
            .child(value.to_string())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    if this.edit.is_some() {
                        this.apply_size(window, cx);
                    } else if event.click_count == 2 {
                        this.edit_size(side, window, cx);
                    }
                }),
            )
    }

    fn tool_button(
        id: &'static str,
        icon: LucideIcon,
        color: u32,
        tip: String,
        cx: &mut Context<Self>,
    ) -> Stateful<IdentityDiv> {
        let tip = SharedString::from(tip);
        h_flex()
            .id(id)
            .flex_shrink_0()
            .justify_center()
            .gap_1()
            .min_w(px(40.))
            .h(px(34.))
            .px(px(8.))
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(0x88_88_88))
            .bg(rgba(0x32_32_32_DC))
            .hover(|style| style.bg(rgba(0x50_50_50_F5)).border_color(rgb(0xCC_CC_CC)))
            .cursor_pointer()
            .child(Icon::new(icon).size(px(20.)).text_color(rgba(color)))
            .on_hover(cx.listener(move |this, inside: &bool, _, cx| {
                this.set_hint(&tip, *inside, cx);
            }))
    }

    fn set_hint(&mut self, tip: &SharedString, inside: bool, cx: &mut Context<Self>) {
        if inside {
            self.hint = Some(tip.clone());
        } else if self.hint.as_ref() == Some(tip) {
            self.hint = None;
        }
        cx.notify();
    }

    fn combo(
        &self,
        menu: Menu,
        width: f32,
        label: String,
        tip: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let id = match menu {
            Menu::Audio => "record-audio",
            Menu::Microphone => "record-microphone",
        };
        let enabled = self.ready();
        let tip = SharedString::from(tip);
        h_flex()
            .id(id)
            .relative()
            .flex_shrink_0()
            .w(px(width))
            .h(px(34.))
            .px(px(8.))
            .gap_1()
            .rounded(px(4.))
            .border_1()
            .border_color(rgb(0x88_88_88))
            .bg(rgb(0x33_33_33))
            .text_color(rgb(if enabled { 0xFF_FF_FF } else { 0x88_88_88 }))
            .child(div().flex_1().min_w_0().truncate().child(label))
            .child(Icon::new(LucideIcon::ChevronDown).size(px(14.)))
            .on_hover(cx.listener(move |this, inside: &bool, _, cx| {
                this.set_hint(&tip, *inside, cx);
            }))
            .when(enabled, |el| {
                el.cursor_pointer()
                    .hover(|style| style.bg(rgb(0x44_44_44)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.menu = (this.menu != Some(menu)).then_some(menu);
                        cx.notify();
                    }))
            })
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let ready = self.ready();
        let idle = !self.recording();
        let microphone = self
            .microphones
            .get(self.microphone)
            .map_or("No microphone found".to_string(), |device| {
                device.name.clone()
            });
        let view = cx.weak_entity();
        h_flex()
            .flex_shrink_0()
            .px(px(8.))
            .py(px(6.))
            .gap(px(6.))
            .rounded(px(8.))
            .bg(rgba(0x1E_1E_1E_E6))
            .text_sm()
            .text_color(rgb(0xFF_FF_FF))
            .whitespace_nowrap()
            .on_prepaint(move |bounds, _, cx| {
                let _ = view.update(cx, |this, cx| {
                    if this.toolbar != bounds.size {
                        this.toolbar = bounds.size;
                        cx.notify();
                    }
                });
            })
            .child(
                div()
                    .flex_shrink_0()
                    .px(px(4.))
                    .font_weight(FontWeight::BOLD)
                    .child(self.status.clone()),
            )
            .when(idle, |el| {
                el.child(self.combo(
                    Menu::Audio,
                    136.,
                    AUDIO[self.audio].1.into(),
                    "Audio source for the recording",
                    cx,
                ))
                .when(self.uses_microphone(), |el| {
                    el.child(self.combo(Menu::Microphone, 200., microphone, "Microphone", cx))
                })
                .child(
                    Self::tool_button(
                        "record-now",
                        LucideIcon::CircleDot,
                        ICON_RED,
                        "Record now (start immediately)".into(),
                        cx,
                    )
                    .when(!ready, |el| el.opacity(0.5))
                    .when(ready, |el| {
                        el.on_click(cx.listener(|this, _, window, cx| this.record(window, cx)))
                    }),
                )
                .child(
                    Self::tool_button(
                        "record-countdown",
                        LucideIcon::Timer,
                        0xFF_FF_FF_FF,
                        format!("Countdown {}s then record", self.countdown),
                        cx,
                    )
                    .child(self.countdown.to_string())
                    .when(!ready, |el| el.opacity(0.5))
                    .when(ready, |el| {
                        el.on_click(
                            cx.listener(|this, _, window, cx| this.start_countdown(window, cx)),
                        )
                    }),
                )
            })
            .when(!idle, |el| {
                el.child(
                    Self::tool_button(
                        "record-stop",
                        LucideIcon::SquareStop,
                        ICON_RED,
                        "Stop recording and open editor (F9)".into(),
                        cx,
                    )
                    .on_click(cx.listener(|this, _, window, cx| this.finish(window, cx))),
                )
            })
            .child(
                Self::tool_button(
                    "record-abort",
                    LucideIcon::X,
                    0xFF_FF_FF_FF,
                    "Abort without saving".into(),
                    cx,
                )
                .on_click(|_, window, _| window.remove_window()),
            )
    }

    fn menu_list(&self, menu: Menu, cx: &mut Context<Self>) -> impl IntoElement {
        let (labels, current): (Vec<String>, usize) = match menu {
            Menu::Audio => (
                AUDIO.iter().map(|(_, label)| label.to_string()).collect(),
                self.audio,
            ),
            Menu::Microphone => (
                self.microphones
                    .iter()
                    .map(|device| device.name.clone())
                    .collect(),
                self.microphone,
            ),
        };
        let mut list = v_flex()
            .size_full()
            .p(px(3.))
            .bg(rgb(0x2A_2A_2A))
            .border_1()
            .border_color(rgb(0x66_66_66))
            .text_sm()
            .text_color(rgb(0xFF_FF_FF));
        for (index, label) in labels.into_iter().enumerate() {
            list = list.child(
                h_flex()
                    .id(("record-choice", index))
                    .w_full()
                    .h(px(MENU_ROW))
                    .px(px(10.))
                    .when(index == current, |el| el.bg(rgb(0x2F_6A_8F)))
                    .hover(|style| style.bg(rgb(0x3A_7C_A5)))
                    .cursor_pointer()
                    .child(div().w_full().truncate().child(label))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _, _, cx| this.choose(menu, index, cx))),
            );
        }
        list
    }

    fn hint_label(
        text: SharedString,
        rect: IRect,
        scale: f32,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let view = cx.weak_entity();
        place(div(), rect, scale).child(
            div()
                .absolute()
                .left_0()
                .top_0()
                .px(px(8.))
                .py(px(4.))
                .rounded(px(4.))
                .bg(rgb(0x2A_2A_2A))
                .border_1()
                .border_color(rgb(0x66_66_66))
                .text_xs()
                .text_color(rgb(0xFF_FF_FF))
                .whitespace_nowrap()
                .on_prepaint(move |bounds, _, cx| {
                    let _ = view.update(cx, |this, cx| {
                        if this.hint_size != bounds.size {
                            this.hint_size = bounds.size;
                            cx.notify();
                        }
                    });
                })
                .child(text),
        )
    }
}

impl Render for FrameView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let scale = window.scale_factor();
        let layout = self.layout(scale);
        let ready = self.ready();
        let mut visible: Vec<IRect> = layout.border.to_vec();
        if ready {
            visible.extend(layout.handles);
        }
        visible.push(layout.toolbar);

        let mut root = div()
            .id("record-frame")
            .size_full()
            .relative()
            .track_focus(&self.focus)
            .cursor(self.hover.map_or(CursorStyle::Arrow, |handle| {
                crate::screenshot::handle_cursor(Some(handle))
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" && (this.menu.is_some() || this.edit.is_some()) {
                    this.close_popups(window, cx);
                    cx.notify();
                }
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_move(cx.listener(Self::mouse_move))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.drag = None;
                    cx.notify();
                }),
            )
            .child(self.border(&layout, scale));

        if ready {
            for (side, rect) in [(Side::Width, layout.width), (Side::Height, layout.height)] {
                visible.push(rect);
                root = root.child(self.size_label(side, rect, scale, cx));
            }
        }
        if let Phase::Countdown(started) = &self.phase {
            let left = self.countdown.saturating_sub(started.elapsed().as_secs());
            visible.push(layout.digits);
            root = root.child(digits(left, layout.digits, scale));
        }
        root = root.child(
            place(div(), layout.toolbar, scale)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        cx.stop_propagation();
                        this.menu = None;
                        this.apply_size(window, cx);
                        cx.notify();
                    }),
                )
                // The toolbar takes its natural size, which the layout then uses.
                .child(div().absolute().left_0().top_0().child(self.toolbar(cx))),
        );
        let hint = self.hint.clone().filter(|_| self.menu.is_none());
        let notice = self.notice.as_ref().map(|item| item.0.clone());
        let idle_tip = ready && matches!(self.hover, Some(Handle::Move));
        if let Some(text) = hint
            .or(notice)
            .or_else(|| idle_tip.then(|| IDLE_TIP.into()))
        {
            let (w, h) = (self.hint_size.width, self.hint_size.height);
            let hint_size = (
                (f32::from(w) * scale).ceil() as i32,
                (f32::from(h) * scale).ceil() as i32,
            );
            let rect = layout.beside_toolbar(hint_size, scale);
            visible.push(rect);
            root = root.child(Self::hint_label(text, rect, scale, cx));
        }
        if let Some(edit) = &self.edit {
            let label = match edit.side {
                Side::Width => layout.width,
                Side::Height => layout.height,
            };
            root = root.child(
                place(
                    div(),
                    centered(label.center(), LABEL_EDITOR, layout.monitor, scale),
                    scale,
                )
                .rounded(px(4.))
                .border_1()
                .border_color(rgba(BLUE))
                .bg(crate::dialog_chrome::fill(cx))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(Input::new(&edit.input).small().size_full()),
            );
        }
        if let Some(menu) = self.menu {
            let rows = match menu {
                Menu::Audio => AUDIO.len(),
                Menu::Microphone => self.microphones.len(),
            };
            if rows > 0 {
                let width = if menu == Menu::Audio { 170. } else { 330. };
                let menu_size = (
                    (width * scale) as i32,
                    ((rows as f32 * MENU_ROW + 8.) * scale) as i32,
                );
                let rect = layout.beside_toolbar(menu_size, scale);
                root = root.child(place(div(), rect, scale).child(self.menu_list(menu, cx)));
            }
        }
        // A drag, list or text field takes clicks from the whole screen.
        let whole = self.drag.is_some() || self.menu.is_some() || self.edit.is_some();
        let rects = if whole {
            Vec::new()
        } else {
            visible
                .into_iter()
                .map(|rect| (rect.left, rect.top, rect.right, rect.bottom))
                .collect()
        };
        self.show_only(rects, window, cx);
        root
    }
}

/// Places of the frame parts in physical window pixels.
struct Layout {
    monitor: IRect,
    border: [IRect; 4],
    handles: [IRect; 8],
    width: IRect,
    height: IRect,
    toolbar: IRect,
    digits: IRect,
}

impl Layout {
    fn new(region: IRect, monitor: IRect, toolbar: (i32, i32), scale: f32) -> Self {
        let px = |value: f32| (value * scale).round() as i32;
        let line = px(BORDER).max(1);
        let outer = region.inflated(line);
        let border = [
            IRect::new(outer.left, outer.top, outer.right, region.top),
            IRect::new(outer.left, region.bottom, outer.right, outer.bottom),
            IRect::new(outer.left, region.top, region.left, region.bottom),
            IRect::new(region.right, region.top, outer.right, region.bottom),
        ];
        // The first point is the top-left corner, which moves the frame.
        let mut side = px(MOVE_HANDLE);
        let handles = handle_points(region).map(|(x, y)| {
            let rect = IRect::from_size(x - side / 2, y - side / 2, side, side);
            side = px(HANDLE);
            rect
        });

        let gap = line + px(LABEL_GAP);
        let label = (px(LABEL.0), px(LABEL.1));
        let (cx, cy) = region.center();
        let above = region.top - gap - label.1;
        let top = if above >= monitor.top {
            above
        } else {
            region.top + gap
        };
        let after = region.right + gap;
        let left = if after + label.0 <= monitor.right {
            after
        } else {
            region.right - gap - label.0
        };

        let below = region.bottom + px(TOOLBAR_GAP);
        let y = if below + toolbar.1 <= monitor.bottom {
            below
        } else {
            let inner = px(INNER_MARGIN);
            (region.bottom.min(monitor.bottom) - toolbar.1 - inner).max(region.top + inner)
        };
        let bar = IRect::from_size(cx - toolbar.0 / 2, y, toolbar.0, toolbar.1);
        let max_side = region.width().min(region.height()).min(px(280.));
        let digit_side = max_side.max(px(80.));
        Self {
            monitor,
            border,
            handles,
            width: IRect::from_size(cx - label.0 / 2, top, label.0, label.1),
            height: IRect::from_size(left, cy - label.1 / 2, label.0, label.1),
            toolbar: shifted_into(bar, monitor),
            digits: IRect::from_size(
                cx - digit_side / 2,
                cy - digit_side / 2,
                digit_side,
                digit_side,
            ),
        }
    }

    /// A list or hint under the toolbar, or above it at the bottom of the screen.
    fn beside_toolbar(&self, size: (i32, i32), scale: f32) -> IRect {
        let gap = (4. * scale).round() as i32;
        let below = self.toolbar.bottom + gap;
        let top = if below + size.1 <= self.monitor.bottom {
            below
        } else {
            self.toolbar.top - gap - size.1
        };
        let rect = IRect::from_size(self.toolbar.center().0 - size.0 / 2, top, size.0, size.1);
        shifted_into(rect, self.monitor)
    }
}

fn shifted_into(rect: IRect, bounds: IRect) -> IRect {
    let dx = (bounds.right - rect.right).min(0);
    let rect = rect.translated(dx.max(bounds.left - rect.left), 0);
    if rect.left < bounds.left {
        return rect.translated(bounds.left - rect.left, 0);
    }
    rect
}

fn centered(center: (i32, i32), size: (f32, f32), bounds: IRect, scale: f32) -> IRect {
    let (w, h) = ((size.0 * scale) as i32, (size.1 * scale) as i32);
    let top = (center.1 - h / 2).max(bounds.top);
    shifted_into(IRect::from_size(center.0 - w / 2, top, w, h), bounds)
}

fn place<E: Styled>(el: E, rect: IRect, scale: f32) -> E {
    el.absolute()
        .left(px(rect.left as f32 / scale))
        .top(px(rect.top as f32 / scale))
        .w(px(rect.width() as f32 / scale))
        .h(px(rect.height() as f32 / scale))
}

/// White countdown number with a gray outline.
fn digits(number: u64, rect: IRect, scale: f32) -> impl IntoElement {
    let side = rect.width() as f32 / scale;
    let text_size = (side * 0.55).max(48.);
    let outline = (text_size / 24.).max(2.);
    let copy = |dx: f32, dy: f32, color: u32| {
        div()
            .absolute()
            .left(px(dx))
            .top(px(dy))
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(text_size))
            .line_height(px(text_size * 1.2))
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(color))
            .child(number.to_string())
    };
    let mut el = place(div(), rect, scale);
    for step in 0_u8..12 {
        let angle = f32::from(step) * std::f32::consts::TAU / 12.;
        el = el.child(copy(
            angle.cos() * outline,
            angle.sin() * outline,
            0x50_50_50,
        ));
    }
    el.child(copy(0., 0., 0xFF_FF_FF))
}

/// Handle under `point`. The top-left corner and the free border move the frame.
fn frame_handle(region: IRect, point: (i32, i32), scale: f32) -> Option<Handle> {
    let zone = (HANDLE * scale).round() as i32;
    match hit_test_handle(region, point, zone) {
        Some(Handle::NW) => Some(Handle::Move),
        // The inside belongs to the program under the frame.
        Some(Handle::Move) => None,
        handle => handle,
    }
}

/// Keep the frame at least `MIN_REGION` on each side and on the desktop.
fn fit_region(rect: IRect, handle: Handle, desktop: IRect) -> IRect {
    let mut rect = rect;
    if rect.width() < MIN_REGION {
        if handle.west() {
            rect.left = rect.right - MIN_REGION;
        } else {
            rect.right = rect.left + MIN_REGION;
        }
    }
    if rect.height() < MIN_REGION {
        if handle.north() {
            rect.top = rect.bottom - MIN_REGION;
        } else {
            rect.bottom = rect.top + MIN_REGION;
        }
    }
    transform_rect(rect, Handle::Move, (0, 0), desktop)
}

fn clock(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

fn countdown_seconds(root: &Path) -> u64 {
    crate::config::load_app_config(root)
        .and_then(|config| {
            config
                .get("apps")?
                .get("screen_record_countdown_seconds")?
                .as_i64()
        })
        .unwrap_or(3)
        .clamp(0, 30)
        .unsigned_abs()
}

fn saved_audio(root: &Path) -> usize {
    let path = root.join("config").join("config-temp.json");
    let mode = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|config| Some(config.get("screen_record_audio")?.as_str()?.to_lowercase()));
    AUDIO
        .iter()
        .position(|(id, _)| Some(*id) == mode.as_deref())
        .unwrap_or(DEFAULT_AUDIO)
}

fn save_audio(root: &Path, mode: &str) {
    let folder = root.join("config");
    let temp = folder.join("config-temp.json");
    if !temp.is_file() {
        let _ = std::fs::write(&temp, "{}\n");
    }
    let _ = harrix_rslib::dev::config_update_value(
        "screen_record_audio",
        serde_json::json!(mode),
        folder.join("config.json"),
        true,
    );
}

/// F9 is down, or was pressed since the last call.
fn f9_pressed() -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
        unsafe { GetAsyncKeyState(0x78) != 0 }
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::{fit_region, frame_handle, Handle, IRect, Layout};
    use crate::screenshot::geometry::transform_rect;

    const SCREEN: IRect = IRect::new(0, 0, 1920, 1080);

    #[test]
    fn resize_keeps_the_minimum_size() {
        let start = IRect::from_size(10, 10, 100, 80);
        let moved = transform_rect(start, Handle::W, (90, 0), SCREEN);
        let fitted = fit_region(moved, Handle::W, SCREEN);
        assert_eq!((fitted.width(), fitted.right), (32, 110));
    }

    #[test]
    fn top_left_corner_moves_and_the_inside_is_free() {
        let region = IRect::from_size(100, 100, 400, 300);
        assert_eq!(frame_handle(region, (102, 98), 1.), Some(Handle::Move));
        assert_eq!(frame_handle(region, (300, 402), 1.), Some(Handle::S));
        assert_eq!(frame_handle(region, (300, 250), 1.), None);
    }

    #[test]
    fn toolbar_goes_inside_at_the_bottom_of_the_screen() {
        let bar = (400, 48);
        let free = Layout::new(IRect::from_size(500, 200, 600, 400), SCREEN, bar, 1.);
        assert_eq!(free.toolbar, IRect::from_size(600, 616, 400, 48));
        assert!(free.width.bottom < 200 && free.height.left > 1100);
        let full = Layout::new(SCREEN, SCREEN, bar, 1.);
        assert_eq!(full.toolbar.bottom, 1072);
        assert!(SCREEN.contains_rect(full.width) && SCREEN.contains_rect(full.height));
        let corner = Layout::new(IRect::from_size(0, 0, 100, 100), SCREEN, bar, 1.);
        assert_eq!(corner.toolbar.left, 0);
    }
}
