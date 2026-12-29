//! Speech source dialog — Python `AudioSourceDialog` parity.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::Duration;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectEvent, SelectState};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{Disableable as _, IndexPath};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::identity_menu::{div, h_flex, v_flex};
use crate::speech::{self, InputDevice, Recorder};
use crate::text_actions::pending;

type MicSelect = SelectState<SearchableVec<String>>;

struct SpeechView {
    devices: Vec<InputDevice>,
    mic_select: Entity<MicSelect>,
    recorder: Option<Recorder>,
    recorded_pcm: Vec<u8>,
    recorded_path: Option<PathBuf>,
    file_path: Option<PathBuf>,
    status: String,
    confirm_replace: bool,
    peaks: Vec<f32>,
    focus: FocusHandle,
    tx: Sender<PathBuf>,
    root: PathBuf,
}

impl SpeechView {
    fn new(
        root: PathBuf,
        mic_select: Entity<MicSelect>,
        devices: Vec<InputDevice>,
        focus: FocusHandle,
        tx: Sender<PathBuf>,
    ) -> Self {
        let status = if devices.is_empty() {
            "No microphone found".into()
        } else {
            "No audio selected yet".into()
        };
        Self {
            devices,
            mic_select,
            recorder: None,
            recorded_pcm: Vec::new(),
            recorded_path: None,
            file_path: None,
            status,
            confirm_replace: false,
            peaks: Vec::new(),
            focus,
            tx,
            root,
        }
    }

    fn recording(&self) -> bool {
        self.recorder.is_some()
    }

    fn preview_path(&self) -> Option<PathBuf> {
        if let Some(path) = &self.file_path {
            return Some(path.clone());
        }
        self.recorded_path.clone()
    }

    fn has_audio(&self) -> bool {
        self.preview_path().is_some_and(|path| path.is_file())
    }

    fn selected_device(&self, cx: &App) -> Option<u32> {
        let index = self.mic_select.read(cx).selected_index(cx)?.row;
        self.devices.get(index).map(|device| device.id)
    }

    fn refresh_status(&mut self) {
        if self.recording() {
            self.status = "Recording…".into();
            return;
        }
        let Some(path) = self.preview_path() else {
            self.status = if self.devices.is_empty() {
                "No microphone found".into()
            } else {
                "No audio selected yet".into()
            };
            return;
        };
        let size = path.metadata().map(|meta| meta.len()).unwrap_or(0);
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("audio");
        self.status = format!(
            "Ready for recognition: {name} · {}",
            pending::format_file_size(size)
        );
    }

    fn set_file(&mut self, path: PathBuf) {
        if pending::mime_from_suffix(path.extension().and_then(|ext| ext.to_str()).unwrap_or(""))
            .is_none()
            || !path.is_file()
        {
            self.status = "Unsupported audio format".into();
            return;
        }
        self.stop_playback();
        self.clear_recording();
        self.file_path = Some(path);
        self.peaks = Vec::new();
        self.confirm_replace = false;
        self.refresh_status();
    }

    fn clear_file(&mut self) {
        self.stop_playback();
        self.file_path = None;
        self.peaks = Vec::new();
        self.refresh_status();
    }

    fn clear_recording(&mut self) {
        self.recorded_pcm.clear();
        self.recorded_path = None;
        if self.file_path.is_none() {
            self.peaks.clear();
        }
    }

    fn stop_playback(&self) {
        speech::stop_playback();
    }

    fn toggle_record(&mut self, cx: &mut Context<Self>) {
        if self.recording() {
            self.finish_recording();
            cx.notify();
            return;
        }
        if self.has_audio() && !self.confirm_replace {
            self.confirm_replace = true;
            self.status = if self.file_path.is_some() {
                "Start a new recording? The selected audio file will be replaced.".into()
            } else {
                "You already have a recording. Continue it or start a new one?".into()
            };
            cx.notify();
            return;
        }
        self.start_recording(false, cx);
    }

    fn start_recording(&mut self, append: bool, cx: &mut Context<Self>) {
        let Some(device_id) = self.selected_device(cx) else {
            self.status = "No microphone selected".into();
            cx.notify();
            return;
        };
        self.stop_playback();
        self.confirm_replace = false;
        self.file_path = None;
        if !append {
            self.clear_recording();
        }
        speech::save_microphone(device_id);
        match Recorder::start(device_id) {
            Ok(recorder) => {
                self.recorder = Some(recorder);
                self.status = "Recording…".into();
                self.watch_recording(cx);
            }
            Err(err) => self.status = format!("❌ {err}"),
        }
        cx.notify();
    }

    fn finish_recording(&mut self) {
        let Some(recorder) = self.recorder.take() else {
            return;
        };
        match recorder.stop() {
            Ok(pcm) => {
                self.recorded_pcm.extend_from_slice(&pcm);
                let path = self.root.join("temp").join("audio").join("hsk-voice.wav");
                match speech::write_wav(&path, &self.recorded_pcm, speech::RECORD_SAMPLE_RATE) {
                    Ok(()) => {
                        self.recorded_path = Some(path);
                        self.peaks = peaks_from_pcm(&self.recorded_pcm);
                        self.refresh_status();
                    }
                    Err(err) => self.status = format!("❌ {err}"),
                }
            }
            Err(err) => {
                self.refresh_status();
                self.status = format!("❌ {err}");
            }
        }
    }

    fn watch_recording(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(Duration::from_millis(200))
                .await;
            let keep = this
                .update(cx, |this, cx| {
                    let Some(recorder) = this.recorder.as_ref() else {
                        return false;
                    };
                    this.peaks = recorder.peaks();
                    cx.notify();
                    true
                })
                .unwrap_or(false);
            if !keep {
                break;
            }
        })
        .detach();
    }

    fn recognize(&mut self, window: &mut Window) {
        let Some(path) = self.preview_path() else {
            return;
        };
        if self.recording() || !path.is_file() {
            return;
        }
        self.stop_playback();
        let _ = self.tx.send(path);
        window.remove_window();
    }

    fn cancel(&mut self, window: &mut Window) {
        if let Some(recorder) = self.recorder.take() {
            recorder.cancel();
        }
        self.stop_playback();
        window.remove_window();
    }

    fn play_or_pause(&mut self) {
        let Some(path) = self.preview_path() else {
            return;
        };
        if self.recording() || !path.is_file() {
            return;
        }
        match speech::playback_mode().as_str() {
            "playing" => speech::pause_playback(),
            "paused" => speech::resume_playback(),
            _ => {
                if let Err(err) = speech::play_file(&path) {
                    self.status = format!("❌ {err}");
                }
            }
        }
    }

    fn browse_file(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Select audio file".into()),
        });
        cx.spawn(async move |this, cx| {
            let path = match rx.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next(),
                _ => None,
            };
            let Some(path) = path else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.set_file(path);
                cx.notify();
            });
        })
        .detach();
    }

    fn save_audio(&mut self, cx: &mut Context<Self>) {
        let Some(source) = self.preview_path() else {
            return;
        };
        if !source.is_file() {
            return;
        }
        let start = source
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| self.root.clone());
        let suggested = source
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("audio.wav")
            .to_string();
        let rx = cx.prompt_for_new_path(&start, Some(&suggested));
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(destination))) = rx.await else {
                return;
            };
            let result = if source == destination {
                Ok(())
            } else {
                std::fs::copy(&source, &destination).map(|_| ())
            };
            let _ = this.update(cx, |this, cx| {
                this.status = match result {
                    Ok(()) => format!("Saved to {}", destination.display()),
                    Err(err) => format!("Could not save audio: {err}"),
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn open_preview_folder(&self) {
        let Some(path) = self.preview_path() else {
            return;
        };
        let Some(folder) = path.parent() else {
            return;
        };
        let _ = std::process::Command::new("explorer").arg(folder).spawn();
    }
}

impl Drop for SpeechView {
    fn drop(&mut self) {
        if let Some(recorder) = self.recorder.take() {
            recorder.cancel();
        }
        speech::stop_playback();
    }
}

impl Render for SpeechView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl SpeechView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let recording = self.recording();
        let has_file = self.file_path.is_some();
        let has_recording = self.recorded_path.is_some();
        let show_recording = !has_file;
        let show_file = !has_recording && !recording;
        let can_recognize = self.has_audio() && !recording;
        let playback = speech::playback_mode();
        let elapsed = self
            .recorder
            .as_ref()
            .map(|recorder| recorder.elapsed_secs())
            .unwrap_or(0);
        let dark = Theme::global(cx).is_dark();
        let muted = if dark {
            rgb(0xA0_A0_A0)
        } else {
            rgb(0x5C_63_70)
        };

        let content = v_flex()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "enter" => {
                        if this.recording() {
                            this.finish_recording();
                            cx.notify();
                        } else if this.has_audio() {
                            this.recognize(window);
                        } else {
                            this.toggle_record(cx);
                        }
                    }
                    "space" => {
                        this.play_or_pause();
                        cx.notify();
                    }
                    "escape" => this.cancel(window),
                    _ => {}
                }
            }))
            .child(crate::dialog_chrome::title_bar(
                "Speech to text with AI - Harrix Swiss Knife",
                window,
                cx,
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap_2()
                    .child(
                        div().text_sm().child(
                            "Record speech or drop an audio file, then click Recognize to convert it to text.\nEnter: record / stop / recognize · Space: play / pause",
                        ),
                    )
                    .when(show_recording, |el| {
                        el.child(div().text_sm().child("Microphone:"))
                            .child(Select::new(&self.mic_select).w_full().bg(crate::field_chrome::field_fill(cx)))
                            .child(self.record_controls(recording, elapsed, &playback, cx))
                    })
                    .child(
                        div()
                            .text_sm()
                            .text_color(muted)
                            .w_full()
                            .text_center()
                            .child(self.status.clone()),
                    )
                    .when(self.has_audio() && !recording, |el| {
                        el.child(
                            div()
                                .id("speech-file-link")
                                .text_sm()
                                .text_color(rgb(0x15_65_C0))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, _| this.open_preview_folder()))
                                .child(
                                    self.preview_path()
                                        .and_then(|path| {
                                            path.file_name()
                                                .and_then(|name| name.to_str())
                                                .map(str::to_string)
                                        })
                                        .unwrap_or_default(),
                                ),
                        )
                    })
                    .when(!self.peaks.is_empty() || recording, |el| {
                        el.child(level_bars(&self.peaks))
                    })
                    .when(self.confirm_replace, |el| {
                        el.child(
                            h_flex()
                                .gap_2()
                                .when(has_recording && !has_file, |row| {
                                    row.child(
                                        Button::new("speech-continue")
                                            .icon(LucideIcon::Play)
                                            .label("Continue")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.start_recording(true, cx);
                                            })),
                                    )
                                })
                                .child(
                                    Button::new("speech-start-over")
                                        .danger()
                                        .label("Start over")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.start_recording(false, cx);
                                        })),
                                )
                                .child(
                                    Button::new("speech-replace-cancel")
                                        .icon(LucideIcon::X)
                                        .label("Cancel")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.confirm_replace = false;
                                            this.refresh_status();
                                            cx.notify();
                                        })),
                                ),
                        )
                    })
                    .when(show_file, |el| {
                        el.child(
                            div()
                                .text_sm()
                                .w_full()
                                .text_center()
                                .child("— or —"),
                        )
                        .child(div().text_sm().child("Audio file:"))
                        .child(self.drop_zone(cx))
                    })
                    .child(self.footer(can_recognize, has_recording, has_file, recording, cx)),
            );
        crate::dialog_chrome::fit_height(content, 720., window, cx)
    }

    fn record_controls(
        &self,
        recording: bool,
        elapsed: u64,
        playback: &str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let caption = if recording { "Stop" } else { "Record" };
        v_flex()
            .w_full()
            .items_center()
            .gap_1()
            .child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .child(
                        div()
                            .id("speech-record")
                            .w(px(56.))
                            .h(px(56.))
                            .rounded_full()
                            .border_2()
                            .border_color(rgb(0xC6_28_28))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_record(cx)))
                            .child(if recording {
                                div()
                                    .w(px(18.))
                                    .h(px(18.))
                                    .rounded_sm()
                                    .bg(rgb(0xC6_28_28))
                                    .into_any_element()
                            } else {
                                div()
                                    .w(px(28.))
                                    .h(px(28.))
                                    .rounded_full()
                                    .bg(rgb(0xC6_28_28))
                                    .into_any_element()
                            }),
                    )
                    .when(self.has_audio() && !recording, |row| {
                        row.child(
                            Button::new("speech-play")
                                .icon(if playback == "playing" {
                                    LucideIcon::Pause
                                } else {
                                    LucideIcon::Play
                                })
                                .label(if playback == "playing" {
                                    "Pause"
                                } else {
                                    "Play"
                                })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.play_or_pause();
                                    cx.notify();
                                })),
                        )
                        .when(
                            playback == "playing" || playback == "paused",
                            |row| {
                                row.child(
                                    Button::new("speech-stop-play")
                                        .icon(LucideIcon::SquareStop)
                                        .label("Stop")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.stop_playback();
                                            cx.notify();
                                        })),
                                )
                            },
                        )
                    }),
            )
            .child(
                div()
                    .id("speech-record-caption")
                    .text_sm()
                    .text_color(rgb(0xC6_28_28))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_record(cx)))
                    .child(caption),
            )
            .when(recording, |el| {
                el.child(
                    div()
                        .text_sm()
                        .child(format!("{}:{:02}", elapsed / 60, elapsed % 60)),
                )
            })
    }

    fn drop_zone(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.file_path.is_some();
        let label = if selected {
            "Audio file selected"
        } else {
            "Drag and drop audio file here or click button"
        };
        v_flex()
            .gap_2()
            .child(
                div()
                    .id("speech-drop")
                    .w_full()
                    .min_h(px(60.))
                    .px_3()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_md()
                    .border_2()
                    .border_color(if selected {
                        rgb(0x4C_AF_50)
                    } else {
                        rgb(0xDB_DB_DB)
                    })
                    .bg(crate::field_chrome::field_fill(cx))
                    .text_sm()
                    .child(label)
                    .drag_over::<ExternalPaths>(|style, _, _, _| {
                        style.border_color(rgb(0x3A_78_BC))
                    })
                    .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                        if let Some(path) = paths.paths().iter().find(|path| {
                            pending::mime_from_suffix(
                                path.extension().and_then(|ext| ext.to_str()).unwrap_or(""),
                            )
                            .is_some()
                        }) {
                            this.set_file(path.clone());
                            cx.notify();
                        }
                    })),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("speech-browse")
                            .icon(LucideIcon::Folder)
                            .label("Select Audio File")
                            .flex_1()
                            .on_click(cx.listener(|this, _, _, cx| this.browse_file(cx))),
                    )
                    .child(
                        Button::new("speech-clear")
                            .danger()
                            .icon(LucideIcon::Broom)
                            .label("Clear")
                            .flex_1()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.clear_file();
                                cx.notify();
                            })),
                    ),
            )
    }

    fn footer(
        &self,
        can_recognize: bool,
        has_recording: bool,
        has_file: bool,
        recording: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        h_flex()
            .w_full()
            .justify_end()
            .gap_2()
            .child(
                Button::new("speech-cancel")
                    .icon(LucideIcon::X)
                    .label("Cancel")
                    .on_click(cx.listener(|this, _, window, _| this.cancel(window))),
            )
            .when(has_recording && !has_file && !recording, |row| {
                row.child(
                    Button::new("speech-continue-footer")
                        .icon(LucideIcon::Play)
                        .label("Continue recording")
                        .on_click(cx.listener(|this, _, _, cx| this.start_recording(true, cx))),
                )
                .child(
                    Button::new("speech-rerecord")
                        .icon(LucideIcon::RefreshCw)
                        .label("Re-record")
                        .on_click(cx.listener(|this, _, _, cx| this.start_recording(false, cx))),
                )
            })
            .when(can_recognize, |row| {
                row.child(
                    Button::new("speech-save")
                        .icon(LucideIcon::Save)
                        .label("Save audio")
                        .on_click(cx.listener(|this, _, _, cx| this.save_audio(cx))),
                )
            })
            .child(
                Button::new("speech-recognize")
                    .primary()
                    .icon(LucideIcon::Mic)
                    .label("Recognize")
                    .disabled(!can_recognize)
                    .on_click(cx.listener(|this, _, window, _| this.recognize(window))),
            )
    }
}

fn level_bars(peaks: &[f32]) -> impl IntoElement {
    let mut row = h_flex()
        .w_full()
        .h(px(48.))
        .px_1()
        .items_end()
        .gap_1()
        .rounded_md()
        .bg(rgb(0x1E_1E_1E))
        .border_1()
        .border_color(rgb(0x42_42_42));
    let samples = if peaks.is_empty() {
        vec![0.08; 24]
    } else {
        peaks.to_vec()
    };
    for (index, peak) in samples.iter().enumerate() {
        let height = 4.0 + peak.clamp(0.0, 1.0) * 36.0;
        row = row.child(
            div()
                .id(("speech-peak", index))
                .flex_1()
                .h(px(height))
                .bg(rgb(0x4C_AF_50)),
        );
    }
    row
}

fn peaks_from_pcm(pcm: &[u8]) -> Vec<f32> {
    if pcm.len() < 2 {
        return Vec::new();
    }
    let samples = pcm.len() / 2;
    let buckets = 64.min(samples).max(1);
    let mut peaks = Vec::with_capacity(buckets);
    for bucket in 0..buckets {
        let start = bucket * samples / buckets;
        let end = ((bucket + 1) * samples / buckets).max(start + 1);
        let mut peak = 0i16;
        for index in start..end.min(samples) {
            let offset = index * 2;
            let value = i16::from_le_bytes([pcm[offset], pcm[offset + 1]]).saturating_abs();
            if value > peak {
                peak = value;
            }
        }
        peaks.push((peak as f32 / 32768.0).clamp(0.04, 1.0));
    }
    peaks
}

fn apply_theme(dark: bool, cx: &mut App) {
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
}

/// Open the speech source dialog and return the chosen audio path.
pub fn prompt_audio(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    then: impl FnOnce(&mut App, PathBuf) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let bounds = Bounds::centered(None, size(px(640.), px(560.)), cx);
    let window_title = "Speech to text with AI - Harrix Swiss Knife";
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::resizable_window_options(bounds, window_title),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, cx, window_title);
            apply_theme(dark, cx);
            let devices = speech::list_input_devices();
            let names: Vec<String> = devices.iter().map(|device| device.name.clone()).collect();
            let saved = speech::load_saved_microphone();
            let selected = saved
                .and_then(|id| devices.iter().position(|device| device.id == id))
                .unwrap_or(0);
            let mic_select = cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(if names.is_empty() {
                        vec!["No microphone found".into()]
                    } else {
                        names
                    }),
                    Some(IndexPath::new(selected)),
                    window,
                    cx,
                )
            });
            let focus = cx.focus_handle();
            focus.focus(window, cx);
            let view = cx.new(|_| SpeechView::new(root, mic_select.clone(), devices, focus, tx));
            cx.subscribe(&mic_select, {
                let view = view.clone();
                move |select, event, cx| {
                    if matches!(event, SelectEvent::Confirm(_)) {
                        if let Some(index) = select.read(cx).selected_index(cx) {
                            let _ = view.update(cx, |this, _| {
                                if let Some(device) = this.devices.get(index.row) {
                                    speech::save_microphone(device.id);
                                }
                            });
                        }
                    }
                }
            })
            .detach();
            view
        },
    );
    cx.spawn(async move |cx| {
        let received = cx
            .background_executor()
            .spawn(async move { rx.recv() })
            .await;
        if let Ok(path) = received {
            let _ = cx.update(|cx| then(cx, path));
        }
    })
    .detach();
}
