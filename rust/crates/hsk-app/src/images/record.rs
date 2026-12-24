//! ShareX-like region recording: adjustable frame, audio, countdown, timer, F9 stop.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::Disableable as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use parking_lot::Mutex;
use std::cell::RefCell;
use std::rc::Rc;

use crate::identity_menu::{div, h_flex};

const RECORD_TITLE: &str = "Record region";
const FRAME_TITLE: &str = "Record region frame";
const BORDER: i32 = 8;
const TOOLBAR: i32 = 56;
const TOOLBAR_MIN: i32 = 980;
const MIN_REGION: i32 = 32;
const AUDIO_MODES: [&str; 4] = ["none", "mic", "system", "mic_and_system"];

struct Recorder {
    child: Option<Child>,
    output: Option<PathBuf>,
}

static RECORDER: Mutex<Recorder> = Mutex::new(Recorder {
    child: None,
    output: None,
});

#[derive(Clone, Copy, PartialEq, Eq)]
enum Handle {
    Move,
    N,
    S,
    E,
    W,
    Ne,
    Se,
    Sw,
}

struct FrameView {
    root: PathBuf,
    dark: bool,
    region: (i32, i32, i32, i32),
    audio: usize,
    countdown_left: i32,
    recording: bool,
    started: Option<Instant>,
    status: String,
    drag: Option<(Handle, i32, i32, (i32, i32, i32, i32))>,
    close_requested: bool,
}

/// Start region selection, then show the recording frame.
pub fn start(cx: &mut App, root: PathBuf, dark: bool) {
    if RECORDER.lock().child.is_some() {
        crate::text_result::show_text(
            cx,
            dark,
            RECORD_TITLE,
            "A recording session is already open.",
        );
        return;
    }
    if !root.join("ffmpeg.exe").is_file() {
        crate::text_result::show_text(
            cx,
            dark,
            RECORD_TITLE,
            "ffmpeg.exe was not found in the project root.\nUse Development → Download optimize dependencies.",
        );
        return;
    }
    crate::screenshot::pick_region(cx, move |cx, region| {
        let Some(region) = region else {
            crate::text_result::show_text(
                cx,
                dark,
                RECORD_TITLE,
                "Screen recording cancelled or unavailable",
            );
            return;
        };
        open_frame(cx, root.clone(), dark, region);
    });
}

fn open_frame(cx: &mut App, root: PathBuf, dark: bool, region: (i32, i32, i32, i32)) {
    let audio = default_audio(&root);
    let bounds = Bounds::new(point(px(0.), px(0.)), size(px(640.), px(360.)));
    let slot: Rc<RefCell<Option<Entity<FrameView>>>> = Rc::new(RefCell::new(None));
    let slot_open = slot.clone();
    let task = gpui_kit::open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(FRAME_TITLE.into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            kind: WindowKind::PopUp,
            focus: true,
            show: false,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            ..Default::default()
        },
        cx,
        move |window, cx| {
            Theme::change(
                if dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                },
                None,
                cx,
            );
            crate::fonts::apply_ui_font(cx);
            window.set_background_appearance(WindowBackgroundAppearance::Transparent);
            let view = cx.new(|_| FrameView {
                root,
                dark,
                region,
                audio,
                countdown_left: 0,
                recording: false,
                started: None,
                status: "Ready".into(),
                drag: None,
                close_requested: false,
            });
            *slot_open.borrow_mut() = Some(view.clone());
            view
        },
    );
    cx.spawn(async move |cx| {
        if task.await.is_err() {
            return;
        }
        let Some(view) = slot.borrow().clone() else {
            return;
        };
        let _ = cx.update(|cx| {
            let region = view.read(cx).region;
            let _ = hsk_win::prepare_gpui_popup(FRAME_TITLE);
            place_frame(region);
            apply_hit_rects(region);
            let _ = hsk_win::activate_gpui_window(FRAME_TITLE);
        });
        loop {
            cx.background_executor()
                .timer(Duration::from_millis(50))
                .await;
            let keep = cx.update(|cx| {
                view.update(cx, |view, cx| {
                    view.tick_async(cx);
                });
                true
            });
            if !keep {
                break;
            }
        }
    })
    .detach();
}

impl Render for FrameView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.close_requested {
            window.remove_window();
        }
        let scale = frame_scale(self.region);
        let border = (BORDER as f32) / scale;
        let toolbar = (TOOLBAR as f32) / scale;
        let width = self.region.2 as f32 / scale;
        let height = self.region.3 as f32 / scale;
        let frame_w = width + border * 2.;
        let timer = self
            .started
            .map(|start| {
                let secs = start.elapsed().as_secs();
                format!("{:02}:{:02}", secs / 60, secs % 60)
            })
            .unwrap_or_else(|| "00:00".into());
        let audio_label = audio_label(AUDIO_MODES[self.audio]);
        div()
            .id("record-frame")
            .size_full()
            .relative()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    if this.recording || this.countdown_left > 0 {
                        return;
                    }
                    let (x, y) = physical_point(this.region, event.position);
                    if let Some(handle) = hit_handle(this.region, x, y) {
                        this.drag = Some((handle, x, y, this.region));
                        let _ = hsk_win::set_gpui_window_hit_rects(FRAME_TITLE, &[]);
                    }
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                let Some((handle, start_x, start_y, start)) = this.drag else {
                    return;
                };
                let (x, y) = physical_point(this.region, event.position);
                this.region = transform(start, handle, x - start_x, y - start_y);
                place_frame(this.region);
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.drag.take().is_some() {
                        apply_hit_rects(this.region);
                    }
                    cx.notify();
                }),
            )
            .child(frame_bar(0., 0., frame_w, border))
            .child(frame_bar(0., border + height, frame_w, border))
            .child(frame_bar(0., border, border, height))
            .child(frame_bar(border + width, border, border, height))
            .child(
                div()
                    .absolute()
                    .left(px(0.))
                    .bottom(px(0.))
                    .w_full()
                    .h(px(toolbar))
                    .bg(rgb(0x1f1f1f))
                    .child(
                        h_flex()
                            .size_full()
                            .px_2()
                            .gap_2()
                            .items_center()
                            .child(
                                div().text_sm().text_color(rgb(0xf5f5f5)).child(format!(
                                    "{} · {} · {}",
                                    self.status, timer, audio_label
                                )),
                            )
                            .child(
                                Button::new("record-audio")
                                    .label(audio_label)
                                    .disabled(self.recording)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.audio = (this.audio + 1) % AUDIO_MODES.len();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("record-now")
                                    .primary()
                                    .icon(LucideIcon::CircleDot)
                                    .label("Record")
                                    .disabled(self.recording || self.countdown_left > 0)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.begin_record(cx);
                                    })),
                            )
                            .child(
                                Button::new("record-count")
                                    .icon(LucideIcon::Timer)
                                    .label(format!("Countdown {}", countdown_seconds(&self.root)))
                                    .disabled(self.recording || self.countdown_left > 0)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let seconds = countdown_seconds(&this.root);
                                        if seconds == 0 {
                                            this.begin_record(cx);
                                        } else {
                                            this.countdown_left = seconds;
                                            this.status = format!("Recording in {seconds}");
                                            reset_second_clock();
                                            cx.notify();
                                        }
                                    })),
                            )
                            .child(
                                Button::new("record-stop")
                                    .icon(LucideIcon::Square)
                                    .label("Stop")
                                    .disabled(!self.recording)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.finish_record(window, cx);
                                    })),
                            )
                            .child(
                                Button::new("record-abort")
                                    .icon(LucideIcon::X)
                                    .label("Abort")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.abort(window, cx);
                                    })),
                            ),
                    ),
            )
            .when(self.countdown_left > 0, |el| {
                el.child(
                    div()
                        .absolute()
                        .left(px(border))
                        .top(px(border))
                        .w(px(width))
                        .h(px(height))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .text_3xl()
                                .text_color(rgb(0xffffff))
                                .child(self.countdown_left.to_string()),
                        ),
                )
            })
    }
}

impl FrameView {
    fn tick_async(&mut self, cx: &mut Context<Self>) {
        if f9_pressed() && (self.recording || self.countdown_left > 0) {
            if self.countdown_left > 0 {
                self.countdown_left = 0;
                self.status = "Countdown cancelled".into();
                cx.notify();
                return;
            } else if self.recording {
                self.recording = false;
                match stop_ffmpeg() {
                    Ok(path) => {
                        crate::text_result::show_text(
                            cx,
                            self.dark,
                            RECORD_TITLE,
                            &format!("Recording saved: {}", path.display()),
                        );
                        self.status = "Saved".into();
                        self.started = None;
                        self.close_requested = true;
                    }
                    Err(err) => self.status = format!("❌ {err}"),
                }
                cx.notify();
                return;
            }
        }
        if self.countdown_left > 0 {
            // The loop wakes every 50 ms; count whole seconds from the label.
            if self.status.starts_with("Recording in ") {
                // handled below by second stamp
            }
        }
        if self.countdown_left > 0 && second_elapsed() {
            self.countdown_left -= 1;
            if self.countdown_left <= 0 {
                self.begin_record(cx);
            } else {
                self.status = format!("Recording in {}", self.countdown_left);
            }
        }
        if self.recording {
            cx.notify();
        } else if self.countdown_left > 0 {
            cx.notify();
        }
    }

    fn begin_record(&mut self, cx: &mut Context<Self>) {
        self.countdown_left = 0;
        match start_ffmpeg(&self.root, self.region, AUDIO_MODES[self.audio]) {
            Ok((path, warning)) => {
                self.recording = true;
                self.started = Some(Instant::now());
                self.status = if warning.is_empty() {
                    format!("Recording {}", path.display())
                } else {
                    warning
                };
            }
            Err(err) => self.status = format!("❌ {err}"),
        }
        cx.notify();
    }

    fn finish_record(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.recording {
            return;
        }
        self.recording = false;
        match stop_ffmpeg() {
            Ok(path) => {
                crate::text_result::show_text(
                    cx,
                    self.dark,
                    RECORD_TITLE,
                    &format!("Recording saved: {}", path.display()),
                );
                window.remove_window();
            }
            Err(err) => {
                self.status = format!("❌ {err}");
                cx.notify();
            }
        }
    }

    fn abort(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.countdown_left = 0;
        if self.recording {
            let _ = stop_ffmpeg();
            if let Some(path) = RECORDER.lock().output.clone() {
                let _ = std::fs::remove_file(path);
            }
            self.recording = false;
        }
        let _ = cx;
        window.remove_window();
    }
}

fn frame_window_size(region: (i32, i32, i32, i32)) -> (i32, i32) {
    let (_, _, w, h) = region;
    let scale = frame_scale(region);
    let min_toolbar = ((TOOLBAR_MIN as f32) * scale).round() as i32;
    let width = (w + BORDER * 2).max(min_toolbar);
    let height = h + BORDER * 2 + TOOLBAR;
    (width, height)
}

fn frame_bar(left: f32, top: f32, width: f32, height: f32) -> impl IntoElement {
    div()
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(width.max(1.)))
        .h(px(height.max(1.)))
        .bg(rgb(0x00AEFF))
}

fn place_frame(region: (i32, i32, i32, i32)) {
    let (x, y, _, _) = region;
    let left = x - BORDER;
    let top = y - BORDER;
    let (width, height) = frame_window_size(region);
    let _ = hsk_win::place_gpui_topmost_window(FRAME_TITLE, left, top, width, height);
}

fn apply_hit_rects(region: (i32, i32, i32, i32)) {
    let (_, _, w, h) = region;
    let frame_w = w + BORDER * 2;
    let (width, height) = frame_window_size(region);
    let rects = [
        (0, 0, frame_w, BORDER),
        (0, BORDER + h, frame_w, BORDER * 2 + h),
        (0, BORDER, BORDER, BORDER + h),
        (BORDER + w, BORDER, frame_w, BORDER + h),
        (0, BORDER * 2 + h, width, height),
    ];
    let _ = hsk_win::set_gpui_window_hit_rects(FRAME_TITLE, &rects);
}

fn frame_scale(region: (i32, i32, i32, i32)) -> f32 {
    hsk_win::scale_factor_at(region.0, region.1).max(0.5)
}

fn physical_point(region: (i32, i32, i32, i32), position: Point<Pixels>) -> (i32, i32) {
    let scale = frame_scale(region);
    let (x, y, _, _) = region;
    (
        x - BORDER + (f32::from(position.x) * scale).round() as i32,
        y - BORDER + (f32::from(position.y) * scale).round() as i32,
    )
}

fn hit_handle(region: (i32, i32, i32, i32), x: i32, y: i32) -> Option<Handle> {
    let (rx, ry, rw, rh) = region;
    let left = rx - BORDER;
    let top = ry - BORDER;
    let right = rx + rw + BORDER;
    let bottom = ry + rh + BORDER;
    if x < left || y < top || x > right || y > bottom {
        return None;
    }
    let near_left = (x - rx).abs() <= BORDER;
    let near_right = (x - (rx + rw)).abs() <= BORDER;
    let near_top = (y - ry).abs() <= BORDER;
    let near_bottom = (y - (ry + rh)).abs() <= BORDER;
    Some(match (near_left, near_right, near_top, near_bottom) {
        (true, _, true, _) => Handle::Move,
        (_, true, true, _) => Handle::Ne,
        (true, _, _, true) => Handle::Sw,
        (_, true, _, true) => Handle::Se,
        (true, _, _, _) => Handle::W,
        (_, true, _, _) => Handle::E,
        (_, _, true, _) => Handle::N,
        (_, _, _, true) => Handle::S,
        _ => Handle::Move,
    })
}

fn transform(
    start: (i32, i32, i32, i32),
    handle: Handle,
    dx: i32,
    dy: i32,
) -> (i32, i32, i32, i32) {
    let (mut x, mut y, mut w, mut h) = start;
    match handle {
        Handle::Move => {
            x += dx;
            y += dy;
        }
        Handle::E => w = (w + dx).max(MIN_REGION),
        Handle::S => h = (h + dy).max(MIN_REGION),
        Handle::W => {
            let next = (w - dx).max(MIN_REGION);
            x += w - next;
            w = next;
        }
        Handle::N => {
            let next = (h - dy).max(MIN_REGION);
            y += h - next;
            h = next;
        }
        Handle::Se => {
            w = (w + dx).max(MIN_REGION);
            h = (h + dy).max(MIN_REGION);
        }
        Handle::Ne => {
            w = (w + dx).max(MIN_REGION);
            let next = (h - dy).max(MIN_REGION);
            y += h - next;
            h = next;
        }
        Handle::Sw => {
            let next = (w - dx).max(MIN_REGION);
            x += w - next;
            w = next;
            h = (h + dy).max(MIN_REGION);
        }
    }
    (x, y, w, h)
}

fn countdown_seconds(root: &Path) -> i32 {
    crate::config::load_app_config(root)
        .and_then(|config| {
            config
                .get("apps")
                .and_then(|apps| apps.get("screen_record_countdown_seconds"))
                .and_then(|value| value.as_i64())
        })
        .unwrap_or(3)
        .clamp(0, 30) as i32
}

fn default_audio(root: &Path) -> usize {
    let mode = crate::config::load_app_config(root)
        .and_then(|config| {
            config
                .get("screen_record_audio")
                .and_then(|value| value.as_str())
                .map(ToOwned::to_owned)
        })
        .unwrap_or_else(|| "system".into());
    AUDIO_MODES
        .iter()
        .position(|item| *item == mode)
        .unwrap_or(2)
}

fn audio_label(mode: &str) -> &'static str {
    match mode {
        "mic" => "Microphone",
        "system" => "System audio",
        "mic_and_system" => "Mic + system",
        _ => "No audio",
    }
}

fn start_ffmpeg(
    root: &Path,
    region: (i32, i32, i32, i32),
    audio: &str,
) -> Result<(PathBuf, String), String> {
    let mut recorder = RECORDER.lock();
    if recorder.child.is_some() {
        return Err("Recording already in progress".into());
    }
    let ffmpeg = root.join("ffmpeg.exe");
    if !ffmpeg.is_file() {
        return Err(format!("ffmpeg.exe not found in {}", root.display()));
    }
    let videos = root.join("temp").join("videos");
    std::fs::create_dir_all(&videos).map_err(|err| err.to_string())?;
    let output = next_dated_path(&videos, ".mp4");
    let (x, y, w, h) = even_region(region);
    let mut args = vec![
        "-y".into(),
        "-f".into(),
        "gdigrab".into(),
        "-framerate".into(),
        "30".into(),
        "-offset_x".into(),
        x.to_string(),
        "-offset_y".into(),
        y.to_string(),
        "-video_size".into(),
        format!("{w}x{h}"),
        "-i".into(),
        "desktop".into(),
    ];
    let (audio_args, warning) = audio_input_args(&ffmpeg, audio);
    args.extend(audio_args);
    args.extend([
        "-c:v".into(),
        "libx264".into(),
        "-preset".into(),
        "ultrafast".into(),
        "-pix_fmt".into(),
        "yuv420p".into(),
        output.to_string_lossy().into_owned(),
    ]);
    let mut cmd = Command::new(&ffmpeg);
    cmd.args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    hide_console(&mut cmd);
    let child = cmd.spawn().map_err(|err| err.to_string())?;
    recorder.child = Some(child);
    recorder.output = Some(output.clone());
    Ok((output, warning))
}

fn audio_input_args(ffmpeg: &Path, audio: &str) -> (Vec<String>, String) {
    if audio == "none" {
        return (Vec::new(), String::new());
    }
    let wasapi = wasapi_available(ffmpeg);
    if audio == "system" || audio == "mic_and_system" && first_mic(ffmpeg).is_none() {
        if !wasapi {
            return (
                Vec::new(),
                "System audio needs ffmpeg with WASAPI; recording video only".into(),
            );
        }
        let warning = if audio == "mic_and_system" {
            "Microphone not found; using system audio only".into()
        } else {
            String::new()
        };
        return (
            vec![
                "-f".into(),
                "wasapi".into(),
                "-loopback".into(),
                "1".into(),
                "-i".into(),
                "default".into(),
            ],
            warning,
        );
    }
    let Some(mic) = first_mic(ffmpeg) else {
        return (
            Vec::new(),
            "Microphone not found; recording video only".into(),
        );
    };
    if audio == "mic" {
        return (
            vec![
                "-f".into(),
                "dshow".into(),
                "-i".into(),
                format!("audio={mic}"),
            ],
            String::new(),
        );
    }
    if !wasapi {
        return (
            vec![
                "-f".into(),
                "dshow".into(),
                "-i".into(),
                format!("audio={mic}"),
            ],
            "System audio needs ffmpeg with WASAPI; recording microphone only".into(),
        );
    }
    (
        vec![
            "-f".into(),
            "dshow".into(),
            "-i".into(),
            format!("audio={mic}"),
            "-f".into(),
            "wasapi".into(),
            "-loopback".into(),
            "1".into(),
            "-i".into(),
            "default".into(),
            "-filter_complex".into(),
            "[1:a][2:a]amix=inputs=2:duration=longest[aout]".into(),
            "-map".into(),
            "0:v".into(),
            "-map".into(),
            "[aout]".into(),
            "-c:a".into(),
            "aac".into(),
        ],
        String::new(),
    )
}

fn wasapi_available(ffmpeg: &Path) -> bool {
    let mut cmd = Command::new(ffmpeg);
    cmd.args(["-hide_banner", "-h", "demuxer=wasapi"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    hide_console(&mut cmd);
    let Ok(output) = cmd.output() else {
        return false;
    };
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    !text.contains("Unknown format") && text.to_ascii_lowercase().contains("wasapi")
}

fn first_mic(ffmpeg: &Path) -> Option<String> {
    let mut cmd = Command::new(ffmpeg);
    cmd.args(["-list_devices", "true", "-f", "dshow", "-i", "dummy"])
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    hide_console(&mut cmd);
    let output = cmd.output().ok()?;
    let text = String::from_utf8_lossy(&output.stderr);
    for line in text.lines() {
        if let Some(start) = line.find('"') {
            let rest = &line[start + 1..];
            if let Some(end) = rest.find('"') {
                if line.to_ascii_lowercase().contains("audio") {
                    return Some(rest[..end].to_string());
                }
            }
        }
    }
    None
}

fn stop_ffmpeg() -> Result<PathBuf, String> {
    let mut recorder = RECORDER.lock();
    let output = recorder.output.clone();
    if let Some(child) = recorder.child.as_mut() {
        if let Some(stdin) = child.stdin.as_mut() {
            let _ = stdin.write_all(b"q\n");
            let _ = stdin.flush();
        }
        let _ = child.wait();
    }
    recorder.child = None;
    recorder.output = None;
    let Some(output) = output else {
        return Err("No active recording".into());
    };
    if output.is_file() && output.metadata().map(|meta| meta.len()).unwrap_or(0) > 0 {
        Ok(output)
    } else {
        Err("Recording failed".into())
    }
}

fn even_region(region: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
    let (x, y, w, h) = region;
    (x, y, (w - (w % 2)).max(2), (h - (h % 2)).max(2))
}

fn next_dated_path(folder: &Path, extension: &str) -> PathBuf {
    let day = crate::soft_calendar::CivilDate::today().format();
    let mut used = std::collections::HashSet::new();
    if let Ok(entries) = std::fs::read_dir(folder) {
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            let Some(rest) = stem.strip_prefix(&format!("{day}_")) else {
                continue;
            };
            if let Ok(index) = rest.parse::<u32>() {
                used.insert(index);
            }
        }
    }
    let mut index = 1;
    while used.contains(&index) {
        index += 1;
    }
    folder.join(format!("{day}_{index:02}{extension}"))
}

fn f9_pressed() -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
        let state = unsafe { GetAsyncKeyState(0x78) } as u16;
        state & 0x8000 != 0 || state & 0x0001 != 0
    }
    #[cfg(not(windows))]
    {
        false
    }
}

fn reset_second_clock() {
    *SECOND_CLOCK.lock() = Some(Instant::now());
}

fn second_elapsed() -> bool {
    let mut last = SECOND_CLOCK.lock();
    let now = Instant::now();
    match *last {
        Some(prev) if now.duration_since(prev) < Duration::from_secs(1) => false,
        _ => {
            *last = Some(now);
            true
        }
    }
}

static SECOND_CLOCK: Mutex<Option<Instant>> = Mutex::new(None);

#[cfg(windows)]
fn hide_console(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000);
}

#[cfg(not(windows))]
fn hide_console(_cmd: &mut Command) {}

#[cfg(test)]
mod tests {
    use super::{even_region, transform, Handle};

    #[test]
    fn resize_keeps_minimum_and_even_size() {
        let moved = transform((10, 10, 100, 80), Handle::W, 90, 0);
        assert_eq!(moved.2, 32);
        assert_eq!(even_region((0, 0, 101, 81)), (0, 0, 100, 80));
    }
}
