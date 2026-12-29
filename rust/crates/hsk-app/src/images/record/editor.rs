//! Editor of a finished recording: preview, trim and export.

use std::cell::RefCell;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{sync_channel, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::ElementExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{Disableable as _, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::ffmpeg::{self, Export, ExportFormat, FrameSpan, VideoInfo};
use crate::caption_chrome as caption;
use crate::dialog_parts::{main_text, muted_text};
use crate::identity_menu::{div, h_flex, v_flex};

const FPS: u64 = 30;
const FRAME_MS: i64 = 33;
/// Decoded frames waiting for the screen. Bounds the memory of a paused window.
const QUEUE: usize = 4;
/// Largest picture for playback; a paused frame may be sharper.
const PLAY_LIMIT: (u32, u32) = (1280, 720);
const FRAME_LIMIT: (u32, u32) = (2560, 1440);
const POLL: Duration = Duration::from_millis(12);
const SOUND: &str = "hsk_record_sound";

thread_local! {
    /// The open editor. A new recording replaces it.
    static EDITOR: RefCell<Option<AnyWindowHandle>> = const { RefCell::new(None) };
}

struct Playback {
    frames: Receiver<Vec<u8>>,
    size: (u32, u32),
    from_ms: u64,
    /// Set by the first frame, so slow ffmpeg starts do not skip pictures.
    started: Option<Instant>,
    taken: u64,
    ended: bool,
}

struct EditorView {
    root: PathBuf,
    dark: bool,
    path: PathBuf,
    title: SharedString,
    icon: PathBuf,
    info: Option<VideoInfo>,
    in_ms: u64,
    out_ms: u64,
    position: u64,
    slider: Entity<SliderState>,
    picture: Option<Arc<RenderImage>>,
    message: SharedString,
    preview: Size<Pixels>,
    /// Position of the frame that is being decoded, and the one wanted after it.
    grabbing: bool,
    wanted: Option<u64>,
    playback: Option<Playback>,
    muted: bool,
    sound: Option<PathBuf>,
    sound_ms: u64,
    format: ExportFormat,
    remove_audio: bool,
    exporting: bool,
    focus: FocusHandle,
    _events: Subscription,
}

impl Drop for EditorView {
    fn drop(&mut self) {
        if let Some(wav) = self.sound.take() {
            close_sound();
            if let Some(folder) = wav.parent() {
                let _ = std::fs::remove_dir_all(folder);
            }
        }
    }
}

/// Show the editor for `path` in place of an earlier one.
pub(super) fn open(cx: &mut App, root: PathBuf, dark: bool, path: PathBuf) {
    if let Some(previous) = EDITOR.with(|slot| slot.borrow_mut().take()) {
        let _ = previous.update(cx, |_, window, _| window.remove_window());
    }
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let title = format!("Recording editor — {name}");
    let mut options = TitleBar::window_options();
    let bounds = Bounds::centered(None, size(px(920.), px(680.)), cx);
    options.window_bounds = Some(WindowBounds::Windowed(bounds));
    options.window_background = WindowBackgroundAppearance::Opaque;
    options.window_min_size = Some(size(px(820.), px(520.)));
    let options = crate::dialog_chrome::with_title(options, title.clone());
    let icon = caption::app_caption_icon_path(cx);
    let window_title = title.clone();
    let open_title = window_title.clone();
    let task = gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_window_title(&title);
        crate::dialog_chrome::apply_taskbar_icon();
        crate::caption_chrome::raise_app_window(window, &open_title);
        let deferred = open_title.clone();
        window.defer(cx, move |window, _| {
            crate::caption_chrome::raise_app_window(window, &deferred);
        });
        let mode = if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        Theme::change(mode, Some(window), cx);
        crate::fonts::apply_ui_font(cx);
        cx.new(|cx| EditorView::new(root, dark, path, title.into(), icon, window, cx))
    });
    cx.spawn(async move |cx| {
        let Ok((handle, view)) = task.await else {
            return;
        };
        EDITOR.with(|slot| *slot.borrow_mut() = Some(handle.into()));
        let _ = cx.update(|cx| {
            let _ = handle.update(cx, |_, window, cx| {
                crate::caption_chrome::raise_app_window(window, &window_title);
                view.update(cx, |view, cx| view.load(window, cx));
            });
        });
        loop {
            cx.background_executor().timer(POLL).await;
            let alive = cx.update(|cx| {
                handle.update(cx, |_, window, cx| {
                    view.update(cx, |view, cx| view.advance(window, cx));
                })
            });
            if alive.is_err() {
                return;
            }
        }
    })
    .detach();
}

impl EditorView {
    fn new(
        root: PathBuf,
        dark: bool,
        path: PathBuf,
        title: SharedString,
        icon: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let slider = cx.new(|_| SliderState::new().min(0.).max(1.).step(1.));
        let events = cx.subscribe_in(&slider, window, |this, _, event, window, cx| {
            let (SliderEvent::Change(value) | SliderEvent::Release(value)) = event;
            this.pause();
            this.position = this.clamped(value.end() as i64);
            this.show_frame(window, cx);
        });
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        Self {
            root,
            dark,
            path,
            title,
            icon,
            info: None,
            in_ms: 0,
            out_ms: 0,
            position: 0,
            slider,
            picture: None,
            message: "Loading frame…".into(),
            preview: Size::default(),
            grabbing: false,
            wanted: None,
            playback: None,
            muted: false,
            sound: None,
            sound_ms: 0,
            format: ExportFormat::Mp4,
            remove_audio: false,
            exporting: false,
            focus,
            _events: events,
        }
    }

    fn ffmpeg(&self) -> PathBuf {
        self.root.join("ffmpeg.exe")
    }

    /// Read the length and the first frame, then prepare the sound.
    fn load(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (ffmpeg, path) = (self.ffmpeg(), self.path.clone());
        let probe = cx
            .background_executor()
            .spawn(async move { ffmpeg::probe(&ffmpeg, &path) });
        cx.spawn_in(window, async move |this, cx| {
            let info = probe.await;
            let _ = this.update_in(cx, |this, window, cx| {
                let Some(info) = info.filter(|info| info.duration_ms > 0) else {
                    this.message = "The recording could not be read".into();
                    return cx.notify();
                };
                this.info = Some(info);
                this.out_ms = info.duration_ms;
                this.sync_range(window, cx);
                this.show_frame(window, cx);
                if info.audio {
                    this.load_sound(cx);
                }
            });
        })
        .detach();
    }

    fn load_sound(&self, cx: &mut Context<Self>) {
        let (ffmpeg, path) = (self.ffmpeg(), self.path.clone());
        let work = cx.background_executor().spawn(async move {
            let folder = crate::images::optimize::temp_folder("hsk_record_sound");
            std::fs::create_dir_all(&folder).ok()?;
            let wav = folder.join("sound.wav");
            let done = ffmpeg::extract_audio(&ffmpeg, &path, &wav).is_ok();
            if !done {
                let _ = std::fs::remove_dir_all(&folder);
            }
            done.then_some(wav)
        });
        cx.spawn(async move |this, cx| {
            let Some(wav) = work.await else {
                return;
            };
            let folder = wav.parent().map(Path::to_path_buf);
            let kept = this.update(cx, |this, _| {
                if let Some(length) = open_sound(&wav) {
                    this.sound = Some(wav);
                    this.sound_ms = length;
                    this.play_sound();
                }
            });
            if let (Err(_), Some(folder)) = (kept, folder) {
                let _ = std::fs::remove_dir_all(folder);
            }
        })
        .detach();
    }

    fn clamped(&self, position: i64) -> u64 {
        let last = self.out_ms.saturating_sub(1).max(self.in_ms);
        u64::try_from(position).unwrap_or(0).clamp(self.in_ms, last)
    }

    fn sync_range(&self, window: &mut Window, cx: &mut Context<Self>) {
        let (low, high) = (self.in_ms as f32, self.out_ms.max(self.in_ms + 1) as f32);
        self.slider.update(cx, |slider, cx| {
            slider.set_max(high, window, cx);
            slider.set_min(low, window, cx);
        });
    }

    fn sync_slider(&self, window: &mut Window, cx: &mut Context<Self>) {
        let value = self.position as f32;
        self.slider.update(cx, |slider, cx| {
            if (slider.value().end() - value).abs() > f32::EPSILON {
                slider.set_value(value, window, cx);
            }
        });
    }

    fn seek(&mut self, position: i64, window: &mut Window, cx: &mut Context<Self>) {
        self.pause();
        self.position = self.clamped(position);
        self.show_frame(window, cx);
    }

    /// Decode the picture at the playhead. While one is decoding, only the last wish stays.
    fn show_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_slider(window, cx);
        cx.notify();
        self.wanted = Some(self.position);
        if !self.grabbing {
            self.grab_wanted(window, cx);
        }
    }

    fn grab_wanted(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(size) = self.picture_size(FRAME_LIMIT, window) else {
            return;
        };
        let Some(position) = self.wanted.take() else {
            return;
        };
        self.grabbing = true;
        let (ffmpeg, path) = (self.ffmpeg(), self.path.clone());
        let work = cx
            .background_executor()
            .spawn(async move { ffmpeg::grab_frame(&ffmpeg, &path, position, size) });
        cx.spawn_in(window, async move |this, cx| {
            let bytes = work.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.grabbing = false;
                if this.playback.is_none() {
                    match bytes {
                        Some(bytes) => this.set_picture(bytes, size, window, cx),
                        None if this.picture.is_none() => {
                            this.message = "No preview".into();
                            cx.notify();
                        }
                        None => {}
                    }
                }
                this.grab_wanted(window, cx);
            });
        })
        .detach();
    }

    fn set_picture(
        &mut self,
        bgra: Vec<u8>,
        size: (u32, u32),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(image) = crate::screenshot::bgra_to_render_image(size.0, size.1, bgra) else {
            return;
        };
        if let Some(old) = self.picture.replace(image) {
            cx.drop_image(old, Some(window));
        }
        cx.notify();
    }

    /// Video size reduced to the preview area in screen pixels.
    fn picture_size(&self, limit: (u32, u32), window: &Window) -> Option<(u32, u32)> {
        let info = self.info?;
        let scale = window.scale_factor();
        let side = |value: Pixels| (f32::from(value) * scale).max(320.) as u32;
        let area = (
            side(self.preview.width).min(limit.0),
            side(self.preview.height).min(limit.1),
        );
        Some(fit((info.width, info.height), area))
    }

    fn toggle_play(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.exporting {
            return;
        }
        if self.playback.is_some() {
            self.pause();
            return self.show_frame(window, cx);
        }
        let Some(size) = self.picture_size(PLAY_LIMIT, window) else {
            return;
        };
        if self.position < self.in_ms || self.position + 1 >= self.clamped(i64::MAX) {
            self.position = self.in_ms;
        }
        let span = FrameSpan::Until(self.out_ms);
        let child = ffmpeg::spawn_frames(&self.ffmpeg(), &self.path, self.position, span, size);
        let Ok(mut child) = child else {
            crate::toast::show(cx, "❌ ffmpeg did not start", 3000, false);
            return;
        };
        let (tx, frames) = sync_channel(QUEUE);
        std::thread::spawn(move || {
            if let Some(mut out) = child.stdout.take() {
                loop {
                    let mut frame = vec![0; ffmpeg::frame_bytes(size)];
                    // A closed receiver means pause.
                    if out.read_exact(&mut frame).is_err() || tx.send(frame).is_err() {
                        break;
                    }
                }
            }
            let _ = child.kill();
            let _ = child.wait();
        });
        self.wanted = None;
        self.playback = Some(Playback {
            frames,
            size,
            from_ms: self.position,
            started: None,
            taken: 0,
            ended: false,
        });
        cx.notify();
    }

    fn pause(&mut self) {
        if self.playback.take().is_some() && self.sound.is_some() {
            sound_command(&format!("stop {SOUND}"));
        }
    }

    /// Show the frame that is due now.
    fn advance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(play) = &mut self.playback else {
            return;
        };
        let elapsed = play
            .started
            .map_or(0, |started| started.elapsed().as_millis() as u64);
        let due = elapsed * FPS / 1000 + 1;
        let mut latest = None;
        while play.taken < due && !play.ended {
            match play.frames.try_recv() {
                Ok(frame) => {
                    play.taken += 1;
                    latest = Some(frame);
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => play.ended = true,
            }
        }
        let (size, ended) = (play.size, play.ended);
        let position = play.from_ms + elapsed;
        if let Some(frame) = latest {
            if play.started.is_none() {
                play.started = Some(Instant::now());
                self.play_sound();
            }
            self.position = self.clamped(position as i64);
            self.sync_slider(window, cx);
            self.set_picture(frame, size, window, cx);
        }
        if ended {
            self.seek(i64::MAX, window, cx);
        }
    }

    /// Play the sound from the current place of the running video.
    fn play_sound(&self) {
        let Some(play) = &self.playback else {
            return;
        };
        let Some(started) = play.started else {
            return;
        };
        if self.muted || self.sound.is_none() {
            return;
        }
        let from = play.from_ms + started.elapsed().as_millis() as u64;
        // The sound may be a little shorter than the video.
        let to = self.out_ms.min(self.sound_ms);
        if from < to {
            sound_command(&format!("play {SOUND} from {from} to {to}"));
        }
    }

    fn toggle_mute(&mut self, cx: &mut Context<Self>) {
        self.muted = !self.muted;
        if self.muted && self.sound.is_some() {
            sound_command(&format!("stop {SOUND}"));
        } else {
            self.play_sound();
        }
        cx.notify();
    }

    fn delete_left(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.in_ms = self.position;
        self.sync_range(window, cx);
        self.seek(self.in_ms as i64, window, cx);
    }

    fn delete_right(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.out_ms = self.position.max(self.in_ms + 1);
        self.sync_range(window, cx);
        self.seek(i64::MAX, window, cx);
    }

    fn save_as(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.pause();
        self.exporting = true;
        cx.notify();
        let owner =
            hsk_win::window_vis::gpui_hwnd_for_title(&self.title).map(|hwnd| hwnd.0 as isize);
        let format = self.format;
        let source = self.path.clone();
        let root = self.root.clone();
        let (start_ms, end_ms) = (self.in_ms, self.out_ms);
        let remove_audio = self.remove_audio;
        let work = cx.background_executor().spawn(async move {
            let stem = source.file_stem().unwrap_or_default().to_string_lossy();
            let name = format!("{stem}_edit.{}", format.extension());
            let (mut destination, _) =
                hsk_win::save_dialog::ask_save_path(&hsk_win::save_dialog::SaveRequest {
                    owner,
                    title: "Save recording",
                    folder: source.parent(),
                    name: &name,
                    filters: &[format.filter(), ("All files (*.*)", "*.*")],
                    selected: 0,
                })?;
            let matches = destination
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case(format.extension()));
            if !matches {
                destination.set_extension(format.extension());
            }
            let job = Export {
                source,
                destination: destination.clone(),
                format,
                start_ms,
                end_ms,
                remove_audio,
            };
            Some(ffmpeg::export(&root, &job).map(|()| destination))
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = work.await;
            let _ = this.update_in(cx, |this, _, cx| {
                this.exporting = false;
                cx.notify();
                let dark = this.dark;
                match result {
                    Some(Ok(path)) => {
                        let text = format!("Saved:\n{}", path.display());
                        crate::console::print_note(&format!("💾 {}", path.display()));
                        cx.defer(move |cx| {
                            crate::dialog_parts::open_message(cx, dark, "Export", &text);
                        });
                    }
                    Some(Err(err)) => {
                        crate::console::print_note(&format!("❌ Export failed: {err}"));
                        cx.defer(move |cx| {
                            crate::dialog_parts::open_message(cx, dark, "Export failed", &err);
                        });
                    }
                    None => {}
                }
            });
        })
        .detach();
    }

    fn title_bar(&self, text: Hsla, window: &Window) -> impl IntoElement {
        let title = format!("{} - Harrix Swiss Knife", self.title);
        caption::caption_title_bar()
            .h(px(caption::CAPTION_ROW_PX))
            .child(caption::caption_icon_title(
                self.icon.clone(),
                self.title.clone(),
                title,
                text,
                window,
            ))
    }

    fn preview(&self, cx: &Context<Self>) -> impl IntoElement {
        let view = cx.weak_entity();
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .rounded(px(4.))
            .overflow_hidden()
            .bg(rgb(0x11_11_11))
            .flex()
            .items_center()
            .justify_center()
            .text_color(rgb(0xAA_AA_AA))
            .on_prepaint(move |bounds, window, cx| {
                let changed = view.read_with(cx, |this, _| this.preview != bounds.size);
                if changed.unwrap_or(false) {
                    let view = view.clone();
                    window.defer(cx, move |window, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.preview = bounds.size;
                            if this.playback.is_none() && this.info.is_some() {
                                this.show_frame(window, cx);
                            }
                        });
                    });
                }
            })
            .map(|el| match &self.picture {
                Some(picture) => el.child(
                    img(Arc::clone(picture))
                        .size_full()
                        .object_fit(ObjectFit::Contain),
                ),
                None => el.child(self.message.clone()),
            })
    }

    fn transport(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let off = self.info.is_none() || self.exporting;
        let playing = self.playback.is_some();
        let (play_icon, play_label) = if playing {
            (LucideIcon::Pause, "Pause")
        } else {
            (LucideIcon::Play, "Play")
        };
        let (mute_icon, mute_label) = if self.muted {
            (LucideIcon::VolumeX, "Unmute")
        } else {
            (LucideIcon::Volume2, "Mute")
        };
        h_flex()
            .flex_shrink_0()
            .w_full()
            .flex_wrap()
            .gap_2()
            .child(
                Button::new("video-play")
                    .icon(play_icon)
                    .label(play_label)
                    .tooltip("Play / Pause (Space)")
                    .disabled(off)
                    .on_click(cx.listener(|this, _, window, cx| this.toggle_play(window, cx))),
            )
            .child(
                Button::new("video-stop")
                    .icon(LucideIcon::SquareStop)
                    .label("Stop")
                    .tooltip("Stop and jump to the start of the kept range")
                    .disabled(off)
                    .on_click(cx.listener(|this, _, window, cx| this.seek(0, window, cx))),
            )
            .child(
                Button::new("video-mute")
                    .icon(mute_icon)
                    .label(mute_label)
                    .tooltip("Mute / unmute playback")
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_mute(cx))),
            )
            .child(
                Button::new("video-previous")
                    .ml_2()
                    .icon(LucideIcon::SkipBack)
                    .label("Prev frame")
                    .tooltip("Previous frame (~33 ms)")
                    .disabled(off)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.seek(this.position as i64 - FRAME_MS, window, cx);
                    })),
            )
            .child(
                Button::new("video-next")
                    .icon(LucideIcon::SkipForward)
                    .label("Next frame")
                    .tooltip("Next frame (~33 ms)")
                    .disabled(off)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.seek(this.position as i64 + FRAME_MS, window, cx);
                    })),
            )
            .child(
                Button::new("video-delete-left")
                    .icon(LucideIcon::Scissors)
                    .label("Delete left")
                    .tooltip("Remove everything before the playhead")
                    .disabled(off)
                    .on_click(cx.listener(|this, _, window, cx| this.delete_left(window, cx))),
            )
            .child(
                Button::new("video-delete-right")
                    .icon(LucideIcon::Scissors)
                    .label("Delete right")
                    .tooltip("Remove everything after the playhead")
                    .disabled(off)
                    .on_click(cx.listener(|this, _, window, cx| this.delete_right(window, cx))),
            )
    }

    fn export_row(&self, text: Rgba, cx: &mut Context<Self>) -> impl IntoElement {
        let off = self.info.is_none() || self.exporting;
        let current = self.format;
        let video = current == ExportFormat::Mp4;
        let view = cx.weak_entity();
        h_flex()
            .flex_shrink_0()
            .w_full()
            .flex_wrap()
            .gap_2()
            .text_color(text)
            .child("Save as:")
            .child(
                Button::new("video-format")
                    .outline()
                    .label(current.label())
                    .dropdown_caret(true)
                    .tooltip("Export format. AVIF optimized works like Images → Optimize")
                    .disabled(self.exporting)
                    .dropdown_menu(move |menu, _, cx| {
                        crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                        ExportFormat::ALL
                            .into_iter()
                            .fold(menu.min_w(px(160.)), |menu, format| {
                                let view = view.clone();
                                menu.item(
                                    PopupMenuItem::new(format.label())
                                        .checked(format == current)
                                        .on_click(move |_, _, cx| {
                                            let _ = view.update(cx, |this, cx| {
                                                this.format = format;
                                                cx.notify();
                                            });
                                        }),
                                )
                            })
                    }),
            )
            .child(
                Checkbox::new("video-silent")
                    .label("Remove audio")
                    .checked(self.remove_audio || !video)
                    .disabled(!video)
                    .tooltip("Strip audio from the exported file (always for GIF/AVIF)")
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.remove_audio = *checked;
                        cx.notify();
                    })),
            )
            .child(
                Button::new("video-save")
                    .primary()
                    .icon(LucideIcon::Save)
                    .label(if self.exporting {
                        "Exporting…"
                    } else {
                        "Save As…"
                    })
                    .tooltip("Export the kept (trimmed) range")
                    .disabled(off)
                    .on_click(cx.listener(|this, _, window, cx| this.save_as(window, cx))),
            )
            .child(
                Button::new("video-folder")
                    .icon(LucideIcon::FolderOpen)
                    .label("Open folder")
                    .on_click(cx.listener(|this, _, _, _| {
                        if let Some(folder) = this.path.parent() {
                            let _ = std::process::Command::new("explorer").arg(folder).spawn();
                        }
                    })),
            )
            .child(
                Button::new("video-close")
                    .icon(LucideIcon::X)
                    .label("Close")
                    .on_click(|_, window, _| window.remove_window()),
            )
    }
}

impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let text = main_text(dark);
        let kept = self.out_ms - self.in_ms;
        let line = |value: String, color: Rgba| {
            div()
                .flex_shrink_0()
                .w_full()
                .text_sm()
                .text_color(color)
                .child(value)
        };
        let content = v_flex()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "space" {
                    cx.stop_propagation();
                    this.toggle_play(window, cx);
                }
            }))
            .bg(caption::window_fill(dark, caption::light_window_bg()))
            .child(self.title_bar(text.into(), window))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap_2()
                    .child(self.preview(cx))
                    .child(line(self.path.display().to_string(), muted_text(dark)))
                    .child(line(
                        format!("{} / {}", time_text(self.position), time_text(self.out_ms)),
                        text,
                    ))
                    .child(
                        div().flex_shrink_0().w_full().px_2().child(
                            Slider::new(&self.slider)
                                .bg(rgb(0x3A_78_BC))
                                .disabled(self.info.is_none()),
                        ),
                    )
                    .child(line(
                        format!(
                            "Keep: {} → {}  ({})",
                            time_text(self.in_ms),
                            time_text(self.out_ms),
                            time_text(kept)
                        ),
                        text,
                    ))
                    .child(self.transport(cx))
                    .child(self.export_row(text, cx)),
            )
            .when(self.exporting, |el| {
                el.cursor(CursorStyle::OperationNotAllowed)
            });
        crate::identity_menu::attach(window, cx, content)
    }
}

/// `size` reduced to `area` with the same proportions and even sides.
fn fit(size: (u32, u32), area: (u32, u32)) -> (u32, u32) {
    let ratio = (f64::from(area.0) / f64::from(size.0))
        .min(f64::from(area.1) / f64::from(size.1))
        .min(1.);
    let side = |value: u32| ((f64::from(value) * ratio / 2.).round() as u32 * 2).max(2);
    (side(size.0), side(size.1))
}

/// `0:05.120`, with hours for long recordings.
fn time_text(ms: u64) -> String {
    let (seconds, rest) = (ms / 1000, ms % 1000);
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}.{rest:03}")
    } else {
        format!("{minutes}:{seconds:02}.{rest:03}")
    }
}

/// Open the sound and return its length in milliseconds.
fn open_sound(wav: &Path) -> Option<u64> {
    close_sound();
    let path = wav.display();
    crate::speech::mci(&format!("open \"{path}\" type waveaudio alias {SOUND}")).ok()?;
    crate::speech::mci(&format!("set {SOUND} time format milliseconds")).ok()?;
    let length = crate::speech::mci_query(&format!("status {SOUND} length")).ok()?;
    length.parse().ok()
}

fn close_sound() {
    let _ = crate::speech::mci(&format!("close {SOUND}"));
}

fn sound_command(command: &str) {
    if let Err(err) = crate::speech::mci(command) {
        crate::console::print_note(&format!("⚠️ {err}"));
    }
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::{fit, time_text};

    #[test]
    fn pictures_keep_their_proportions() {
        assert_eq!(fit((1920, 1080), (960, 900)), (960, 540));
        assert_eq!(fit((300, 200), (960, 900)), (300, 200));
        assert_eq!(fit((31, 2000), (100, 100)), (2, 100));
    }

    #[test]
    fn time_has_milliseconds() {
        assert_eq!(time_text(5_120), "0:05.120");
        assert_eq!(time_text(3_723_004), "1:02:03.004");
    }
}
