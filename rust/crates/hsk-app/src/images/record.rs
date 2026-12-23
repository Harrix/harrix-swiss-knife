//! ShareX-like region recording: pick a rectangle, then start/stop ffmpeg gdigrab.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::theme::{Theme, ThemeMode};

use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::*;
use parking_lot::Mutex;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

const RECORD_TITLE: &str = "Record region";

struct RecordUi {
    dark: bool,
    region: (i32, i32, i32, i32),
    status: String,
    recording: bool,
}

struct Recorder {
    child: Option<Child>,
    output: Option<PathBuf>,
}

static RECORDER: Mutex<Recorder> = Mutex::new(Recorder {
    child: None,
    output: None,
});

/// Start region selection, then show the recording controls.
pub fn start(cx: &mut App, root: PathBuf, dark: bool) {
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
        open_controls(cx, root.clone(), dark, region);
    });
}

fn open_controls(cx: &mut App, root: PathBuf, dark: bool, region: (i32, i32, i32, i32)) {
    let bounds = Bounds::centered(None, size(px(420.), px(180.)), cx);
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::window_options(bounds, RECORD_TITLE),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, RECORD_TITLE);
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
            let view = cx.new(|_| RecordView {
                ui: RecordUi {
                    dark,
                    region,
                    status: format!(
                        "Region {}×{} at {}, {}",
                        region.2, region.3, region.0, region.1
                    ),
                    recording: false,
                },
                root: root.clone(),
            });
            let _ = window;
            view
        },
    );
}

struct RecordView {
    ui: RecordUi,
    root: PathBuf,
}

impl Render for RecordView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl RecordView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        v_flex()
            .size_full()
            .child(crate::dialog_chrome::title_bar(RECORD_TITLE, window, cx))
            .child(
                v_flex()
                    .flex_1()
                    .p_3()
                    .gap_2()
                    .child(div().text_sm().child(self.ui.status.clone()))
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                Button::new("record-close")
                                    .icon(LucideIcon::X)
                                    .label("Close")
                                    .on_click(|_, window, _| window.remove_window()),
                            )
                            .child(
                                Button::new("record-start")
                                    .primary()
                                    .icon(LucideIcon::CircleDot)
                                    .label("Record")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if this.ui.recording {
                                            return;
                                        }
                                        match start_ffmpeg(&this.root, this.ui.region) {
                                            Ok(path) => {
                                                this.ui.recording = true;
                                                this.ui.status =
                                                    format!("Recording… {}", path.display());
                                            }
                                            Err(err) => {
                                                this.ui.status = format!("❌ {err}");
                                            }
                                        }
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("record-stop")
                                    .icon(LucideIcon::Square)
                                    .label("Stop")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        if !this.ui.recording {
                                            window.remove_window();
                                            return;
                                        }
                                        match stop_ffmpeg() {
                                            Ok(path) => {
                                                crate::text_result::show_text(
                                                    cx,
                                                    this.ui.dark,
                                                    RECORD_TITLE,
                                                    &format!("Recording saved: {}", path.display()),
                                                );
                                                window.remove_window();
                                            }
                                            Err(err) => {
                                                this.ui.status = format!("❌ {err}");
                                                this.ui.recording = false;
                                                cx.notify();
                                            }
                                        }
                                    })),
                            ),
                    ),
            )
    }
}

fn start_ffmpeg(root: &Path, region: (i32, i32, i32, i32)) -> Result<PathBuf, String> {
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
    let mut cmd = Command::new(&ffmpeg);
    cmd.args([
        "-y",
        "-f",
        "gdigrab",
        "-framerate",
        "30",
        "-offset_x",
        &x.to_string(),
        "-offset_y",
        &y.to_string(),
        "-video_size",
        &format!("{w}x{h}"),
        "-i",
        "desktop",
        "-c:v",
        "libx264",
        "-pix_fmt",
        "yuv420p",
        &output.to_string_lossy(),
    ])
    .stdin(Stdio::piped())
    .stdout(Stdio::null())
    .stderr(Stdio::null());
    hide_console(&mut cmd);
    let child = cmd.spawn().map_err(|err| err.to_string())?;
    recorder.child = Some(child);
    recorder.output = Some(output.clone());
    Ok(output)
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

#[cfg(windows)]
fn hide_console(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000);
}

#[cfg(not(windows))]
fn hide_console(_cmd: &mut Command) {}
