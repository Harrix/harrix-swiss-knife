//! Lightbox over the whole window: the picture, the timer, and the form of a set.

use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::ElementExt as _;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::select::Select;
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState};
use gpui_kit::component::{Disableable as _, Sizable as _};

use super::images::avif_key;
use super::media::{preview_slot_size, store_preview_slot};
use super::sets::plain_icon;
use super::stopwatch::{
    allocated_seconds, clock, is_seconds_unit, target_seconds, Phase, Stopwatch,
};
use super::*;
use crate::app_menu::view_item;

/// Button on the backdrop: its colour does not follow the theme.
fn backdrop_button(id: &'static str, ink: Hsla, cx: &App) -> Button {
    let style = ButtonCustomVariant::new(cx)
        .color(gpui_kit::transparent_black())
        .foreground(ink)
        .hover(ink.opacity(0.12))
        .hover_foreground(ink)
        .active(ink.opacity(0.2));
    Button::new(id).custom(style)
}

const SIDEBAR_W: f32 = 300.;
const TICK: Duration = Duration::from_millis(100);
const BACKDROP_KEY: &str = "lightbox_backdrop_color";
const GREEN: u32 = 0x16_A3_4A;
const RED: u32 = 0xDC_26_26;
const BLUE: u32 = 0x3B_82_F6;
/// Speed of the animation in percent.
const SPEED: (f32, f32) = (5., 400.);

/// Exercise in the lightbox, with the row of the workout it belongs to.
struct Entry {
    name: String,
    item: Option<i64>,
}

pub(super) struct Lightbox {
    entries: Vec<Entry>,
    index: usize,
    /// Part of the workout for one exercise.
    slot_seconds: Option<u32>,
    countdown: u32,
    unit: String,
    has_types: bool,
    types: TextSelect,
    value: Entity<InputState>,
    minutes: Entity<InputState>,
    seconds: Entity<InputState>,
    /// Value to begin with; the timer replaces it while an exercise is going on.
    planned: String,
    watch: Stopwatch,
    ticked: Instant,
    /// The last number said in the countdown.
    said: Option<u32>,
    overtime: bool,
    speed: f32,
    speed_slider: Entity<SliderState>,
    speed_input: Entity<InputState>,
    speed_edit: bool,
    black: bool,
    /// When the animation was drawn last, and its position in milliseconds.
    play: Cell<(Instant, f64)>,
    /// Where the picture was painted.
    place: Rc<Cell<Bounds<Pixels>>>,
    zoom: f32,
    pan_x: f32,
    pan_y: f32,
    drag: Option<(f32, f32, f32, f32, bool)>,
    panned: bool,
    _tick: Task<()>,
    _subs: Vec<Subscription>,
}

impl Lightbox {
    pub fn inputs(&self) -> impl Iterator<Item = &Entity<InputState>> {
        [&self.value, &self.minutes, &self.seconds, &self.speed_input].into_iter()
    }

    fn entry(&self) -> &Entry {
        &self.entries[self.index]
    }

    /// Timer for the planned value: up to the target, or the slot of the workout.
    fn new_watch(&self) -> Stopwatch {
        let target = target_seconds(&self.unit, self.planned.parse().unwrap_or(0.));
        match target {
            Some(target) => Stopwatch::new(self.countdown, Some(target), true),
            None => Stopwatch::new(self.countdown, self.slot_seconds, false),
        }
    }

    fn set_value(&self, value: &str, window: &mut Window, cx: &mut App) {
        if !is_seconds_unit(&self.unit) {
            return set_input(&self.value, value, window, cx);
        }
        let total = value.parse::<f64>().unwrap_or(0.).max(0.).round() as i64;
        set_input(&self.minutes, &(total / 60).to_string(), window, cx);
        set_input(&self.seconds, &(total % 60).to_string(), window, cx);
    }

    fn typed_value(&self, cx: &App) -> Option<String> {
        if !is_seconds_unit(&self.unit) {
            return plan::clean_value(&input_text(&self.value, cx));
        }
        let whole = |input| input_text(input, cx).parse::<i64>().unwrap_or(0).max(0);
        Some((whole(&self.minutes) * 60 + whole(&self.seconds)).to_string())
    }
}

/// What is shown over the picture, and whether it moves.
fn playback(watch: &Stopwatch) -> (Option<&'static str>, bool) {
    match watch.phase {
        Phase::Countdown => (Some("Prepare"), false),
        Phase::Finished => (Some("Finish"), false),
        Phase::Running if watch.running => (watch.overtime().then_some("Finish"), true),
        Phase::Running => (watch.overtime().then_some("Finish"), false),
        // The exercise is shown in motion only while the timer goes.
        Phase::Idle => (None, false),
    }
}

/// Frame of the animation at `ms`.
fn frame_at(image: &RenderImage, ms: f64) -> usize {
    let count = image.frame_count();
    let delays: Vec<f64> = (0..count)
        .map(|index| Duration::from(image.delay(index)).as_secs_f64() * 1000.)
        .collect();
    let total: f64 = delays.iter().sum();
    if count < 2 || total <= 0. {
        return 0;
    }
    let mut left = ms % total;
    for (index, delay) in delays.iter().enumerate() {
        if left < *delay {
            return index;
        }
        left -= delay;
    }
    count - 1
}

/// The largest box of the image's shape inside `bounds`.
fn contain(bounds: Bounds<Pixels>, image: Size<DevicePixels>) -> Bounds<Pixels> {
    let (width, height) = (image.width.0.max(1) as f32, image.height.0.max(1) as f32);
    let (area_w, area_h) = (px_f32(bounds.size.width), px_f32(bounds.size.height));
    let scale = (area_w / width).min(area_h / height);
    let fitted = size(px(width * scale), px(height * scale));
    let left = (area_w - width * scale) / 2.;
    let top = (area_h - height * scale) / 2.;
    Bounds::new(bounds.origin + point(px(left), px(top)), fitted)
}

fn contain_zoomed(
    bounds: Bounds<Pixels>,
    image: Size<DevicePixels>,
    zoom: f32,
    pan_x: f32,
    pan_y: f32,
) -> Bounds<Pixels> {
    let fitted = contain(bounds, image);
    let width = px_f32(fitted.size.width) * zoom;
    let height = px_f32(fitted.size.height) * zoom;
    let area_w = px_f32(bounds.size.width);
    let area_h = px_f32(bounds.size.height);
    let left = (area_w - width) / 2. + pan_x;
    let top = (area_h - height) / 2. + pan_y;
    Bounds::new(
        bounds.origin + point(px(left), px(top)),
        size(px(width), px(height)),
    )
}

fn frame_canvas(
    image: Arc<RenderImage>,
    frame: usize,
    place: Rc<Cell<Bounds<Pixels>>>,
    zoom: f32,
    pan_x: f32,
    pan_y: f32,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let fitted = contain_zoomed(bounds, image.size(frame), zoom, pan_x, pan_y);
            place.set(fitted);
            let _ = window.paint_image(
                fitted,
                fitted,
                Corners::default(),
                image.clone(),
                frame,
                false,
            );
        },
    )
    .size_full()
}

impl FitnessView {
    /// Browse the exercises of the visible list, beginning with `name`.
    pub(super) fn open_lightbox(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let list = match self.page {
            Page::Charts => self.filtered_names(&self.charts.names, cx),
            Page::Exercises => self.catalog_names(),
            _ => self.filtered_names(&self.sets_names, cx),
        };
        let index = list.iter().position(|item| item == name);
        let names = match index {
            Some(_) => list,
            None => vec![name.to_string()],
        };
        let entries = names
            .into_iter()
            .map(|name| Entry { name, item: None })
            .collect();
        self.show_lightbox(entries, index.unwrap_or(0), None, window, cx);
    }

    /// Browse the exercises of the workout.
    pub(super) fn open_item_lightbox(
        &mut self,
        id: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let items = &self.workouts.items;
        let index = items.iter().position(|item| item.id == id).unwrap_or(0);
        let slot = allocated_seconds(self.workouts.minutes(), items.len());
        let entries: Vec<Entry> = items
            .iter()
            .map(|item| Entry {
                name: item.exercise_name.clone(),
                item: Some(item.id),
            })
            .collect();
        if entries.is_empty() {
            return self.message("Error", "Select an exercise", cx);
        }
        self.show_lightbox(entries, index, slot, window, cx);
    }

    fn show_lightbox(
        &mut self,
        entries: Vec<Entry>,
        index: usize,
        slot_seconds: Option<u32>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let countdown = app_setting(&self.project_root, "fitness_lightbox_countdown_seconds")
            .and_then(|value| value.as_u64())
            .unwrap_or(5) as u32;
        let black = crate::config::load_app_config(&self.project_root)
            .and_then(|config| config.get(BACKDROP_KEY)?.as_str().map(|c| c == "black"))
            .unwrap_or(false);
        let [value, minutes, seconds] = [(); 3].map(|()| text_field("0", "", window, cx));
        let speed_input = text_field("1.00", "", window, cx);
        let speed_slider = cx.new(|_| {
            SliderState::new()
                .min(SPEED.0)
                .max(SPEED.1)
                .step(5.)
                .default_value(100.)
        });
        let mut subs = Vec::new();
        for input in [&value, &minutes, &seconds] {
            subs.push(
                cx.subscribe_in(
                    input,
                    window,
                    |this, _, event: &InputEvent, window, cx| match event {
                        InputEvent::Change => this.plan_value(cx),
                        InputEvent::PressEnter { .. } => this.add_lightbox_set(window, cx),
                        _ => {}
                    },
                ),
            );
        }
        subs.push(
            cx.subscribe_in(&speed_input, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    this.accept_speed(window, cx);
                }
            }),
        );
        subs.push(
            cx.subscribe(&speed_slider, |this, _, event: &SliderEvent, cx| {
                let (SliderEvent::Change(value) | SliderEvent::Release(value)) = event;
                if let Some(lightbox) = this.lightbox.as_mut() {
                    lightbox.speed = value.end() / 100.;
                    cx.notify();
                }
            }),
        );
        let tick = cx.spawn_in(window, async move |this, cx| loop {
            cx.background_executor().timer(TICK).await;
            let ticked = this.update_in(cx, |this, window, cx| this.tick_lightbox(window, cx));
            if ticked.is_err() {
                break;
            }
        });
        let speed = self.lightbox.as_ref().map_or(1., |lightbox| lightbox.speed);
        self.lightbox = Some(Lightbox {
            entries,
            index,
            slot_seconds,
            countdown,
            unit: String::new(),
            has_types: false,
            types: text_select(&[NO_TYPE], 0, window, cx),
            value,
            minutes,
            seconds,
            planned: String::new(),
            watch: Stopwatch::new(countdown, None, false),
            ticked: Instant::now(),
            said: None,
            overtime: false,
            speed,
            speed_slider,
            speed_input,
            speed_edit: false,
            black,
            play: Cell::new((Instant::now(), 0.)),
            place: Rc::default(),
            zoom: 1.0,
            pan_x: 0.,
            pan_y: 0.,
            drag: None,
            panned: false,
            _tick: tick,
            _subs: subs,
        });
        self.set_speed(speed, window, cx);
        self.bind_entry(window, cx);
        // Space starts the timer, so no field has the focus at first.
        window.blur(cx);
        cx.notify();
    }

    /// Fill the form with the exercise that is shown now.
    fn bind_entry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(lightbox) = self.lightbox.as_ref() else {
            return;
        };
        let (name, item) = (lightbox.entry().name.clone(), lightbox.entry().item);
        let row = item.and_then(|id| self.workouts.items.iter().find(|row| row.id == id));
        let wanted = row.map(|row| row.type_name.clone());
        let planned = row
            .map(|row| row.target_value.trim().to_string())
            .filter(|value| !value.is_empty())
            .or_else(|| self.last_value(&name))
            .unwrap_or_else(|| "0".into());
        let kind = self.default_type(&name, wanted.as_deref().filter(|name| !name.is_empty()));
        let types = self.type_items(Some(&name));
        let unit = self.unit_of(&name).to_string();
        let saved = item.and_then(|id| self.take_timer(id));
        let auto = item.is_some() && self.in_session();
        let Some(lightbox) = self.lightbox.as_mut() else {
            return;
        };
        lightbox.unit = unit;
        lightbox.has_types = types.len() > 1;
        lightbox.planned = plan::clean_value(&planned).unwrap_or(planned);
        lightbox.said = None;
        lightbox.overtime = false;
        lightbox.play.set((Instant::now(), 0.));
        lightbox.watch = lightbox.new_watch();
        fill_select(&lightbox.types, types, 0, window, cx);
        select_text(&lightbox.types, &kind, window, cx);
        lightbox.set_value(&lightbox.planned, window, cx);
        if let Some(saved) = saved {
            lightbox.overtime = saved.overtime();
            lightbox.watch = saved;
        } else if auto {
            self.start_timer(cx);
        }
        cx.notify();
    }

    fn step_lightbox(&mut self, step: isize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(lightbox) = self.lightbox.as_mut() {
            let count = lightbox.entries.len() as isize;
            lightbox.index = (lightbox.index as isize + step).rem_euclid(count) as usize;
            lightbox.zoom = 1.0;
            lightbox.pan_x = 0.;
            lightbox.pan_y = 0.;
            lightbox.drag = None;
            lightbox.panned = false;
            self.bind_entry(window, cx);
        }
    }

    fn zoom_lightbox(&mut self, factor: f32, anchor: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(lightbox) = self.lightbox.as_mut() else {
            return;
        };
        let old = lightbox.zoom;
        let next = (old * factor).clamp(1.0, 8.0);
        if next == old {
            return;
        }
        let place = lightbox.place.get();
        if !place.is_empty() {
            let scale = next / old;
            let center_x = f32::from(place.center().x);
            let center_y = f32::from(place.center().y);
            let anchor_x = f32::from(anchor.x);
            let anchor_y = f32::from(anchor.y);
            lightbox.pan_x += anchor_x - (anchor_x - center_x) * scale - center_x;
            lightbox.pan_y += anchor_y - (anchor_y - center_y) * scale - center_y;
        }
        lightbox.zoom = next;
        cx.notify();
    }

    fn close_lightbox(&mut self, cx: &mut Context<Self>) {
        if let Some(lightbox) = self.lightbox.take() {
            if let Some(item) = lightbox.entry().item {
                self.keep_timer(item, lightbox.watch);
            }
        }
        cx.notify();
    }

    pub(super) fn lightbox_key(
        &mut self,
        key: &str,
        typing: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match key {
            "escape" => self.close_lightbox(cx),
            "left" if !typing => self.step_lightbox(-1, window, cx),
            "right" if !typing => self.step_lightbox(1, window, cx),
            "space" if !typing => {
                let running = self.lightbox.as_ref().is_some_and(|it| it.watch.running);
                if running {
                    self.pause_timer(cx);
                } else {
                    self.start_timer(cx);
                }
            }
            _ => {}
        }
    }

    // Timer

    /// The value typed before the start is the new target.
    fn plan_value(&mut self, cx: &mut Context<Self>) {
        let Some(lightbox) = self.lightbox.as_mut() else {
            return;
        };
        if lightbox.watch.phase == Phase::Idle {
            if let Some(value) = lightbox.typed_value(cx) {
                lightbox.planned = value;
                lightbox.watch = lightbox.new_watch();
            }
        }
        cx.notify();
    }

    fn start_timer(&mut self, cx: &mut Context<Self>) {
        let Some(lightbox) = self.lightbox.as_mut() else {
            return;
        };
        let fresh = matches!(lightbox.watch.phase, Phase::Idle | Phase::Finished);
        lightbox.ticked = Instant::now();
        if fresh {
            lightbox.said = None;
            lightbox.overtime = false;
            lightbox.play.set((Instant::now(), 0.));
        }
        lightbox.watch.start();
        let sound = match (fresh, lightbox.watch.phase) {
            (false, _) => "continue",
            (true, Phase::Countdown) => "ready",
            _ => "go",
        };
        play_sound(&self.project_root, sound);
        cx.notify();
    }

    fn pause_timer(&mut self, cx: &mut Context<Self>) {
        if let Some(lightbox) = self.lightbox.as_mut() {
            lightbox.watch.pause();
            play_sound(&self.project_root, "pause");
            cx.notify();
        }
    }

    fn stop_timer(&mut self, cx: &mut Context<Self>) {
        if let Some(lightbox) = self.lightbox.as_mut() {
            lightbox.watch.stop();
            if !lightbox.overtime {
                lightbox.overtime = true;
                play_sound(&self.project_root, "time_over");
            }
            cx.notify();
        }
    }

    fn restart_timer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(lightbox) = self.lightbox.as_mut() {
            lightbox.watch = lightbox.new_watch();
            lightbox.set_value(&lightbox.planned, window, cx);
            self.start_timer(cx);
        }
    }

    fn tick_lightbox(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(lightbox) = self.lightbox.as_mut() else {
            return;
        };
        if !lightbox.watch.running {
            return;
        }
        let now = Instant::now();
        let passed = now.duration_since(lightbox.ticked).as_millis() as u64;
        lightbox.ticked = now;
        let before = (lightbox.watch.phase, lightbox.watch.seconds());
        lightbox.watch.advance(passed);
        let after = (lightbox.watch.phase, lightbox.watch.seconds());
        let mut sound = None;
        if after.0 == Phase::Countdown {
            if after.1 <= 3 && lightbox.said != Some(after.1) {
                lightbox.said = Some(after.1);
                sound = ["1", "2", "3"]
                    .get(after.1.saturating_sub(1) as usize)
                    .copied();
            }
        } else if before.0 == Phase::Countdown {
            sound = Some("go");
        }
        if lightbox.watch.overtime() && !lightbox.overtime {
            lightbox.overtime = true;
            // A slot of the workout is only a hint, so it ends without the sound.
            if lightbox.watch.stops_at_limit() {
                sound = Some("time_over");
            }
        }
        if let Some(sound) = sound {
            play_sound(&self.project_root, sound);
        }
        if before != after {
            if is_seconds_unit(&lightbox.unit) && after.0 != Phase::Countdown {
                lightbox.set_value(&after.1.to_string(), window, cx);
            }
            cx.notify();
        }
    }

    // Saving

    fn add_lightbox_set(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(lightbox) = self.lightbox.as_ref() else {
            return;
        };
        let (name, item) = (lightbox.entry().name.clone(), lightbox.entry().item);
        let Some(value) = lightbox.typed_value(cx) else {
            return self.message("Error", "Enter a number", cx);
        };
        let kind = selected_text(&lightbox.types, cx);
        let Some(row) = self.exercise(&name).cloned() else {
            let text = format!("Exercise '{name}' not found in database");
            return self.message("Error", &text, cx);
        };
        let today = CivilDate::today().format();
        let Some(set) = self.save_set(&row, &kind, &value, &today, cx) else {
            return;
        };
        play_sound(&self.project_root, "paste");
        let Some(item) = item else {
            self.lightbox = None;
            self.after_sets_change(cx);
            self.set_page(Page::Sets, window, cx);
            return self.apply_exercise(&name, window, cx);
        };
        let done = self
            .workouts
            .items
            .iter()
            .any(|row| row.id == item && row.is_done);
        if !done {
            let marked = self
                .db
                .as_ref()
                .map(|db| db.mark_workout_item(item, Some(set), true));
            if let Some(Err(err)) = marked {
                self.database_error("Failed to mark workout item done", &err, cx);
            }
        }
        self.after_sets_change(cx);
        self.reload_workouts(cx);
        if self.in_session() {
            self.lightbox = None;
            return self.session_progress(window, cx);
        }
        let last = self
            .lightbox
            .as_ref()
            .is_none_or(|lightbox| lightbox.index + 1 >= lightbox.entries.len());
        if last {
            self.close_lightbox(cx);
        } else {
            self.step_lightbox(1, window, cx);
        }
    }

    // Speed and backdrop

    fn set_speed(&mut self, speed: f32, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(lightbox) = self.lightbox.as_mut() {
            lightbox.speed = speed.clamp(SPEED.0 / 100., SPEED.1 / 100.);
            let percent = lightbox.speed * 100.;
            lightbox
                .speed_slider
                .update(cx, |slider, cx| slider.set_value(percent, window, cx));
        }
    }

    fn edit_speed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(lightbox) = self.lightbox.as_mut() {
            lightbox.speed_edit = true;
            let text = format!("{:.2}", lightbox.speed);
            set_input(&lightbox.speed_input, &text, window, cx);
            lightbox
                .speed_input
                .update(cx, |input, cx| input.focus(window, cx));
            cx.notify();
        }
    }

    fn accept_speed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(lightbox) = self.lightbox.as_mut().filter(|it| it.speed_edit) else {
            return;
        };
        lightbox.speed_edit = false;
        let text = input_text(&lightbox.speed_input, cx).replace(',', ".");
        if let Ok(speed) = text.trim_end_matches('x').parse::<f32>() {
            self.set_speed(speed, window, cx);
        }
        window.blur(cx);
        cx.notify();
    }

    fn set_backdrop(&mut self, black: bool, cx: &mut Context<Self>) {
        if let Some(lightbox) = self.lightbox.as_mut() {
            lightbox.black = black;
        }
        let temp = crate::config::temp_config_file_path(&self.project_root);
        if !temp.is_file() {
            let _ = std::fs::write(&temp, "{}\n");
        }
        let color = if black { "black" } else { "white" };
        let _ = harrix_rslib::dev::config_update_value(
            BACKDROP_KEY,
            serde_json::json!(color),
            crate::config::config_file_path(&self.project_root),
            true,
        );
        cx.notify();
    }

    // Rendering

    pub(super) fn render_lightbox(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let Some(lightbox) = self.lightbox.as_ref() else {
            return div().into_any_element();
        };
        let ink = if lightbox.black {
            hexa(0xF9_FA_FB, 1.)
        } else {
            hexa(0x11_18_27, 1.)
        };
        let side = self.lightbox_side(lightbox, ink, cx).into_any_element();
        let picture = self
            .lightbox_picture(lightbox, ink, window, p, cx)
            .into_any_element();
        let view = cx.entity();
        let black = lightbox.black;
        div()
            .id("fit-lightbox")
            .absolute()
            .inset_0()
            .occlude()
            .bg(hexa(if black { 0 } else { 0xFF_FF_FF }, 1.))
            .child(
                h_flex()
                    .size_full()
                    .child(side)
                    .child(div().flex_1().min_w_0().h_full().child(picture)),
            )
            .context_menu(move |menu, _, cx| {
                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                let item = |label: &'static str, icon, black: bool| {
                    view_item(label, icon, view.clone(), move |this: &mut Self, _, cx| {
                        this.set_backdrop(black, cx);
                    })
                };
                menu.item(item("White backdrop", LucideIcon::Sun, false))
                    .item(item("Black backdrop", LucideIcon::Moon, true))
            })
            .into_any_element()
    }

    /// Opaque fill of the fields: their text follows the theme, not the backdrop.
    fn lightbox_field_fill(&self) -> Hsla {
        hexa(if self.dark { 0x2A_2A_2A } else { 0xFF_FF_FF }, 1.)
    }

    fn lightbox_side(
        &self,
        lightbox: &Lightbox,
        ink: Hsla,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let watch = &lightbox.watch;
        let muted = if lightbox.black {
            hexa(0x9C_A3_AF, 1.)
        } else {
            hexa(0x6B_72_80, 1.)
        };
        let color = match watch.phase {
            Phase::Countdown => hexa(0x25_63_EB, 1.),
            Phase::Finished => hexa(GREEN, 1.),
            Phase::Running if watch.overtime() => hexa(RED, 1.),
            _ => ink,
        };
        let limit = watch.limit_seconds().map(|limit| {
            let word = if watch.stops_at_limit() {
                "Target"
            } else {
                "Slot"
            };
            format!("{word} {}", clock(limit))
        });
        let off = hexa(0x9C_A3_AF, 0.6);
        let button = |id: &'static str, icon, tip: &'static str, color: Hsla, enabled: bool| {
            backdrop_button(id, ink, cx)
                .w(px(36.))
                .h(px(36.))
                .icon(plain_icon(icon, 22., if enabled { color } else { off }))
                .tooltip(tip)
                .disabled(!enabled)
        };
        let started = !matches!(watch.phase, Phase::Idle | Phase::Finished);
        let buttons = h_flex()
            .gap_2()
            .child(
                button(
                    "fit-timer-start",
                    LucideIcon::Play,
                    "Start",
                    hexa(GREEN, 1.),
                    !watch.running,
                )
                .on_click(cx.listener(|this, _, _, cx| this.start_timer(cx))),
            )
            .child(
                button(
                    "fit-timer-pause",
                    LucideIcon::Pause,
                    "Pause",
                    ink,
                    watch.running,
                )
                .on_click(cx.listener(|this, _, _, cx| this.pause_timer(cx))),
            )
            .child(
                button(
                    "fit-timer-stop",
                    LucideIcon::SquareStop,
                    "Stop",
                    hexa(RED, 1.),
                    started,
                )
                .on_click(cx.listener(|this, _, _, cx| this.stop_timer(cx))),
            )
            .child(
                button(
                    "fit-timer-restart",
                    LucideIcon::RotateCw,
                    "Restart",
                    ink,
                    true,
                )
                .on_click(cx.listener(|this, _, window, cx| this.restart_timer(window, cx))),
            );
        let name = &lightbox.entry().name;
        let local = self
            .exercise(name)
            .map(|row| row.name_local.clone())
            .filter(|local| !local.is_empty());
        let fill = self.lightbox_field_fill();
        let field = |input: &Entity<InputState>, width: f32| {
            div()
                .w(px(width))
                .h(px(72.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(16.))
                .border_1()
                .border_color(muted.opacity(0.5))
                .bg(fill)
                .child(
                    Input::new(input)
                        .appearance(false)
                        .w_full()
                        .h(px(60.))
                        .text_size(px(40.))
                        .line_height(px(48.))
                        .font_weight(FontWeight::BOLD)
                        .text_center(),
                )
        };
        let small = |text: String| div().text_size(px(16.)).text_color(muted).child(text);
        let value = if is_seconds_unit(&lightbox.unit) {
            h_flex()
                .gap_3()
                .child(
                    v_flex()
                        .items_center()
                        .gap_1()
                        .child(field(&lightbox.minutes, 118.))
                        .child(small("min".into())),
                )
                .child(
                    v_flex()
                        .items_center()
                        .gap_1()
                        .child(field(&lightbox.seconds, 118.))
                        .child(small("sec".into())),
                )
                .into_any_element()
        } else {
            v_flex()
                .items_center()
                .gap_1()
                .child(field(&lightbox.value, 220.))
                .child(small(lightbox.unit.clone()))
                .into_any_element()
        };
        let add = div()
            .id("fit-lightbox-add")
            .w(px(220.))
            .h(px(56.))
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .rounded(px(16.))
            .cursor_pointer()
            .bg(hexa(BLUE, 1.))
            .hover(|style| style.bg(hexa(0x25_63_EB, 1.)))
            .text_color(gpui_kit::white())
            .text_size(px(20.))
            .font_weight(FontWeight::BOLD)
            .child(plain_icon(LucideIcon::Plus, 22., gpui_kit::white()))
            .child("Add")
            .on_click(cx.listener(|this, _, window, cx| this.add_lightbox_set(window, cx)));
        v_flex()
            .w(px(SIDEBAR_W))
            .flex_shrink_0()
            .h_full()
            .px_4()
            .py_6()
            .gap_3()
            .items_center()
            .child(div().flex_1())
            .child(
                div()
                    .text_size(px(56.))
                    .line_height(px(64.))
                    .font_weight(FontWeight::EXTRA_BOLD)
                    .text_color(color)
                    .child(clock(watch.seconds())),
            )
            .children(limit.map(|text| div().text_sm().text_color(muted).child(text)))
            .child(buttons)
            .child(
                div()
                    .w_full()
                    .text_center()
                    .text_size(px(22.))
                    .line_height(px(28.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(ink)
                    .child(name.clone()),
            )
            .children(local.map(|text| {
                div()
                    .w_full()
                    .text_center()
                    .text_sm()
                    .text_color(muted)
                    .child(text)
            }))
            .child(div().flex_1())
            .when(lightbox.has_types, |el| {
                let types = Select::new(&lightbox.types)
                    .large()
                    .bg(self.lightbox_field_fill());
                el.child(div().w(px(220.)).child(types))
            })
            .child(value)
            .child(add)
            .child(div().flex_1())
    }

    fn lightbox_picture(
        &self,
        lightbox: &Lightbox,
        ink: Hsla,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let name = lightbox.entry().name.clone();
        let slot = preview_slot_size(&self.lightbox_slot, (640., 480.));
        let zoom = lightbox.zoom;
        let pan_x = lightbox.pan_x;
        let pan_y = lightbox.pan_y;
        let key = avif_key(&name, true);
        // Asks for the frames when they are not decoded yet.
        let still = self.exercise_preview_fitted(
            &name,
            true,
            (slot.0 * zoom, slot.1 * zoom),
            "fit-avif-lightbox",
            cx,
        );
        let image = self.animations.borrow().get(&key).cloned();
        let (overlay, moves) = playback(&lightbox.watch);
        let picture = match image {
            Some(image) => {
                let (drawn, mut position) = lightbox.play.get();
                let now = Instant::now();
                if moves {
                    let passed = now.duration_since(drawn).as_secs_f64() * 1000.;
                    position += passed * f64::from(lightbox.speed);
                    if image.frame_count() > 1 {
                        window.request_animation_frame();
                    }
                }
                if matches!(lightbox.watch.phase, Phase::Countdown) {
                    position = 0.;
                }
                lightbox.play.set((now, position));
                let frame = frame_at(&image, position);
                frame_canvas(image, frame, lightbox.place.clone(), zoom, pan_x, pan_y)
                    .into_any_element()
            }
            // The slot is not measured on the first draw: keep the picture in the middle.
            None => div()
                .size_full()
                .relative()
                .child(
                    div()
                        .absolute()
                        .left(px((slot.0 - slot.0 * zoom) / 2. + pan_x))
                        .top(px((slot.1 - slot.1 * zoom) / 2. + pan_y))
                        .child(still),
                )
                .into_any_element(),
        };
        let entity = cx.entity();
        let count = lightbox.entries.len();
        let round = |id: &'static str, icon, tip: &'static str| {
            backdrop_button(id, ink, cx)
                .w(px(44.))
                .h(px(44.))
                .icon(plain_icon(icon, 26., ink))
                .tooltip(tip)
        };
        let veil = overlay.map(|title| {
            let number = (lightbox.watch.phase == Phase::Countdown)
                .then(|| lightbox.watch.seconds().to_string());
            v_flex()
                .absolute()
                .inset_0()
                .items_center()
                .justify_center()
                .bg(hexa(0, 150. / 255.))
                .text_color(gpui_kit::white())
                .font_weight(FontWeight::BOLD)
                .child(div().text_size(px(48.)).line_height(px(60.)).child(title))
                .children(
                    number.map(|text| div().text_size(px(96.)).line_height(px(110.)).child(text)),
                )
        });
        let top = h_flex()
            .w_full()
            .flex_shrink_0()
            .justify_end()
            .child(
                round(
                    "fit-lightbox-backdrop",
                    if lightbox.black {
                        LucideIcon::Sun
                    } else {
                        LucideIcon::Moon
                    },
                    if lightbox.black {
                        "Switch to white backdrop"
                    } else {
                        "Switch to black backdrop"
                    },
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    let black = this.lightbox.as_ref().is_some_and(|it| it.black);
                    this.set_backdrop(!black, cx);
                })),
            )
            .child(
                round("fit-lightbox-close", LucideIcon::X, "Close (Esc)")
                    .on_click(cx.listener(|this, _, _, cx| this.close_lightbox(cx))),
            );
        let stage = div()
            .id("fit-lightbox-stage")
            .flex_1()
            .min_w_0()
            .h_full()
            .relative()
            .overflow_hidden()
            .on_prepaint(move |bounds, _, cx| {
                entity.update(cx, |this, cx| {
                    if store_preview_slot(&this.lightbox_slot, bounds) {
                        cx.notify();
                    }
                });
            })
            .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                if this.lightbox.as_ref().is_some_and(|it| it.panned) {
                    if let Some(lightbox) = this.lightbox.as_mut() {
                        lightbox.panned = false;
                    }
                    return;
                }
                let place = this.lightbox.as_ref().map(|it| it.place.get());
                let is_beside = place
                    .is_some_and(|place| !place.is_empty() && !place.contains(&event.position()));
                if event.click_count() == 2 || is_beside {
                    this.close_lightbox(cx);
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, _| {
                    if let Some(lightbox) = this.lightbox.as_mut() {
                        lightbox.panned = false;
                        lightbox.drag = Some((
                            f32::from(event.position.x),
                            f32::from(event.position.y),
                            lightbox.pan_x,
                            lightbox.pan_y,
                            false,
                        ));
                    }
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                let Some(lightbox) = this.lightbox.as_mut() else {
                    return;
                };
                let Some(drag) = lightbox.drag.as_mut() else {
                    return;
                };
                let dx = f32::from(event.position.x) - drag.0;
                let dy = f32::from(event.position.y) - drag.1;
                if dx.abs() + dy.abs() >= 3. {
                    drag.4 = true;
                }
                if lightbox.zoom > 1.0 && drag.4 {
                    lightbox.pan_x = drag.2 + dx;
                    lightbox.pan_y = drag.3 + dy;
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if let Some(lightbox) = this.lightbox.as_mut() {
                        if lightbox.drag.take().is_some_and(|drag| drag.4) {
                            lightbox.panned = true;
                            cx.notify();
                        }
                    }
                }),
            )
            .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                if !event.modifiers.control {
                    return;
                }
                let dy = f32::from(event.delta.pixel_delta(px(24.)).y);
                if dy == 0. {
                    return;
                }
                let factor = if dy > 0. { 1.2 } else { 1. / 1.2 };
                this.zoom_lightbox(factor, event.position, cx);
                cx.stop_propagation();
            }))
            .child(picture)
            .children(veil);
        let middle = h_flex()
            .w_full()
            .flex_1()
            .min_h_0()
            .items_center()
            .gap_2()
            .when(count > 1, |el| {
                el.child(
                    round("fit-lightbox-prev", LucideIcon::ChevronLeft, "Previous").on_click(
                        cx.listener(|this, _, window, cx| this.step_lightbox(-1, window, cx)),
                    ),
                )
            })
            .child(stage)
            .when(count > 1, |el| {
                el.child(
                    round("fit-lightbox-next", LucideIcon::ChevronRight, "Next").on_click(
                        cx.listener(|this, _, window, cx| this.step_lightbox(1, window, cx)),
                    ),
                )
            });
        let caption = if count > 1 {
            format!("{name}  ·  {} / {count}", lightbox.index + 1)
        } else {
            name
        };
        let speed = if lightbox.speed_edit {
            div()
                .w(px(72.))
                .child(
                    Input::new(&lightbox.speed_input)
                        .small()
                        .bg(self.lightbox_field_fill()),
                )
                .into_any_element()
        } else {
            div()
                .id("fit-lightbox-speed-value")
                .w(px(72.))
                .text_sm()
                .cursor_pointer()
                .tooltip(crate::tooltip::hover("Double-click to type a value"))
                .child(format!("{:.2}x", lightbox.speed))
                .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                    if event.click_count() == 2 {
                        this.edit_speed(window, cx);
                    }
                }))
                .into_any_element()
        };
        let bottom = v_flex()
            .w_full()
            .flex_shrink_0()
            .items_center()
            .gap_2()
            .text_color(ink)
            .child(div().text_sm().child(caption))
            .child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .child(div().text_sm().child("Speed"))
                    .child(
                        div()
                            .w(px(240.))
                            .child(Slider::new(&lightbox.speed_slider).bg(p.accent)),
                    )
                    .child(speed),
            );
        v_flex()
            .size_full()
            .p_3()
            .gap_2()
            .child(top)
            .child(middle)
            .child(bottom)
    }
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn picture_waits_for_the_countdown() {
        let mut watch = Stopwatch::new(5, Some(20), true);
        assert_eq!(playback(&watch), (None, false));
        watch.start();
        assert_eq!(playback(&watch), (Some("Prepare"), false));
        watch.advance(5000);
        assert_eq!(playback(&watch), (None, true));
        watch.pause();
        assert_eq!(playback(&watch), (None, false));
        watch.start();
        watch.advance(20_000);
        assert_eq!(playback(&watch), (Some("Finish"), false));
    }

    #[test]
    fn picture_keeps_its_shape() {
        let area = Bounds::new(point(px(10.), px(0.)), size(px(200.), px(100.)));
        let fitted = contain(area, size(DevicePixels(50), DevicePixels(50)));
        assert_eq!(px_f32(fitted.origin.x), 60.);
        assert_eq!(px_f32(fitted.size.width), 100.);
        assert_eq!(px_f32(fitted.size.height), 100.);
        let zoomed = contain_zoomed(area, size(DevicePixels(50), DevicePixels(50)), 2., 0., 0.);
        assert_eq!(px_f32(zoomed.size.width), 200.);
        assert_eq!(px_f32(zoomed.origin.x), 10.);
    }
}
