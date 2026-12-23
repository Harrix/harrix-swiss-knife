//! Native region screenshot: overlay selection and Fluent preview.

mod annotate;
mod canvas;
mod canvas_paint;
mod dialogs;
mod edit;
mod export;
mod footer;
mod geometry;
mod overlay;
mod preview;
mod raster;
mod settings;
mod text_bar;

use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::*;
use overlay::{OverlayOptions, OverlayResult};
use preview::{open_preview_window, PreviewView};
use raster::ShotImage;

/// Time Windows needs to repaint the desktop after HSK windows hide or return.
const HIDE_SETTLE: Duration = Duration::from_millis(200);

/// Which screenshot action started the capture.
#[derive(Clone, Copy, Debug)]
pub struct CaptureRequest {
    pub preview: bool,
    pub ocr_translate: bool,
}

type RegionCallback = Rc<dyn Fn(&mut App, Option<(i32, i32, i32, i32)>)>;
type ImageCallback = Rc<dyn Fn(&mut App, Option<Vec<u8>>)>;

/// Who receives the result of the current capture.
#[derive(Clone)]
enum Receiver {
    User,
    Region(RegionCallback),
    Image(ImageCallback),
}

struct Session {
    options: OverlayOptions,
    receiver: Receiver,
    /// Windows the user asked to leave out of the grab.
    hidden: Vec<isize>,
    /// Windows hidden only while the overlay is open, so it receives every click.
    concealed: Vec<isize>,
}

#[derive(Default)]
struct ScreenshotState {
    session: Option<Session>,
    preview: Option<(AnyWindowHandle, Entity<PreviewView>)>,
}

impl Global for ScreenshotState {}

/// Start a region screenshot from the Rust tray.
pub fn start_capture(cx: &mut App, request: CaptureRequest) {
    let options = OverlayOptions {
        clipboard_only: !request.preview && !request.ocr_translate,
        ocr_translate: request.ocr_translate,
        keep_windows: true,
        adjust: false,
        guides: false,
        pick_region: false,
        return_image: false,
    };
    let _ = start_session(cx, options, Receiver::User);
}

/// Select a screen rectangle without capturing pixels (used by Record region).
pub fn pick_region(
    cx: &mut App,
    then: impl Fn(&mut App, Option<(i32, i32, i32, i32)>) + Send + Sync + 'static,
) {
    let options = OverlayOptions {
        clipboard_only: true,
        ocr_translate: false,
        keep_windows: false,
        adjust: false,
        guides: false,
        pick_region: true,
        return_image: false,
    };
    let then: RegionCallback = Rc::new(then);
    if !start_session(cx, options, Receiver::Region(Rc::clone(&then))) {
        then(cx, None);
    }
}

/// Capture a screen region and return PNG bytes without opening the preview.
pub fn capture_image(
    cx: &mut App,
    then: impl Fn(&mut App, Option<Vec<u8>>) + Send + Sync + 'static,
) {
    let options = OverlayOptions {
        clipboard_only: true,
        ocr_translate: false,
        keep_windows: false,
        adjust: false,
        guides: false,
        pick_region: false,
        return_image: true,
    };
    let then: ImageCallback = Rc::new(then);
    if !start_session(cx, options, Receiver::Image(Rc::clone(&then))) {
        then(cx, None);
    }
}

/// Returns `false` when another capture is already running.
fn start_session(cx: &mut App, options: OverlayOptions, receiver: Receiver) -> bool {
    let state = cx.default_global::<ScreenshotState>();
    if state.session.is_some() {
        return false;
    }
    // Captures for an app must not show the app itself, as in Python `hide_app`.
    let hidden = if options.keep_windows {
        Vec::new()
    } else {
        hsk_win::hide_visible_gpui_windows()
    };
    // The caller may have hidden its own windows already, so wait in any case.
    let settle = !options.keep_windows;
    state.session = Some(Session {
        options,
        receiver,
        hidden,
        concealed: Vec::new(),
    });
    begin_pass(cx, settle);
    true
}

fn session_mut(cx: &mut App) -> Option<&mut Session> {
    cx.default_global::<ScreenshotState>().session.as_mut()
}

/// Freeze the desktop and open the overlay. `settle` waits for hidden windows first.
fn begin_pass(cx: &mut App, settle: bool) {
    cx.spawn(async move |cx| {
        if settle {
            cx.background_executor().timer(HIDE_SETTLE).await;
        }
        let (windows, grabs) = cx
            .background_executor()
            .spawn(async {
                let windows = hsk_win::snap_rects::list_snap_rects();
                (windows, hsk_win::capture_all_screens())
            })
            .await;
        let _ = cx.update(|cx| {
            let concealed = hsk_win::hide_visible_gpui_windows();
            let Some(session) = session_mut(cx) else {
                hsk_win::restore_gpui_windows(&concealed);
                return;
            };
            session.concealed = concealed;
            let options = session.options.clone();
            overlay::open_overlay(cx, grabs, &windows, options, Rc::new(handle_overlay));
        });
    })
    .detach();
}

fn handle_overlay(result: OverlayResult, options: OverlayOptions, cx: &mut App) {
    let Some(session) = session_mut(cx) else {
        return;
    };
    session.options = options.clone();
    let concealed = std::mem::take(&mut session.concealed);
    hsk_win::restore_gpui_windows(&concealed);
    match result {
        OverlayResult::Cancel => finish_session(cx, None),
        OverlayResult::Region(region) => {
            if let Some(Receiver::Region(then)) = end_session(cx) {
                then(cx, Some(region));
            }
        }
        OverlayResult::Arrange => overlay::open_arrange_window(cx, |capture, cx| {
            if capture {
                begin_pass(cx, true);
            } else {
                finish_session(cx, None);
            }
        }),
        OverlayResult::Retake => {
            if options.keep_windows {
                let hidden = std::mem::take(&mut session.hidden);
                hsk_win::restore_gpui_windows(&hidden);
            } else {
                session.hidden.extend(hsk_win::hide_visible_gpui_windows());
            }
            begin_pass(cx, true);
        }
        OverlayResult::Captured(image) => {
            play_shutter_sound(cx);
            finish_session(cx, Some((image, options)));
        }
    }
}

/// Restore hidden windows and release the capture lock.
fn end_session(cx: &mut App) -> Option<Receiver> {
    let session = cx.default_global::<ScreenshotState>().session.take()?;
    hsk_win::restore_gpui_windows(&session.concealed);
    hsk_win::restore_gpui_windows(&session.hidden);
    Some(session.receiver)
}

fn finish_session(cx: &mut App, shot: Option<(ShotImage, OverlayOptions)>) {
    let Some(receiver) = end_session(cx) else {
        return;
    };
    let (image, options) = match (receiver, shot) {
        (Receiver::Region(then), _) => return then(cx, None),
        (Receiver::Image(then), shot) => {
            let png = shot.and_then(|(image, _)| raster::encode_png(&image));
            return then(cx, png);
        }
        (Receiver::User, None) => {
            crate::console::print_note("Screenshot cancelled");
            return;
        }
        (Receiver::User, Some(shot)) => shot,
    };
    copy_to_clipboard(cx, &image);
    if options.ocr_translate {
        start_ocr_translate(cx, &image);
    } else if !options.clipboard_only {
        show_preview(cx, image);
    }
    let message = "Screenshot copied to clipboard";
    crate::console::print_note(message);
    crate::toast::show(cx, message, 2000, true);
}

fn copy_to_clipboard(cx: &mut App, image: &ShotImage) {
    if let Some(png) = raster::encode_png(image) {
        cx.write_to_clipboard(ClipboardItem::new_image(&Image::from_bytes(
            ImageFormat::Png,
            png,
        )));
    }
}

fn start_ocr_translate(cx: &mut App, image: &ShotImage) {
    let Some(path) = write_temp_png(cx, image) else {
        return;
    };
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return;
    };
    let (root, dark) = (globals.project_root(), globals.dark());
    crate::image_actions::run(
        cx,
        root,
        dark,
        "OnScreenshotRegionTranslate",
        path,
        None,
        false,
    );
}

fn show_preview(cx: &mut App, image: ShotImage) {
    let existing = cx.default_global::<ScreenshotState>().preview.clone();
    if let Some((handle, view)) = existing {
        let updated = handle.update(cx, |_, window, cx| {
            let title = view.update(cx, |preview, cx| {
                preview.push_image(image.clone(), window, cx);
                preview.window_title()
            });
            window.activate_window();
            title
        });
        if let Ok(title) = updated {
            let _ = hsk_win::show_gpui_window(&title);
            return;
        }
    }
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return;
    };
    let dark = globals.dark();
    let icon = globals.icon_path();
    let root = globals.project_root();
    let open = open_preview_window(dark, icon, root, image, cx);
    cx.spawn(async move |cx| {
        if let Ok(opened) = open.await {
            let _ = cx.update(|cx| {
                cx.default_global::<ScreenshotState>().preview = Some(opened);
            });
        }
    })
    .detach();
}

/// Camera click after a capture; `screenshot_shutter_sound` turns it off.
fn play_shutter_sound(cx: &App) {
    use windows::core::HSTRING;
    use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_FILENAME, SND_NODEFAULT};

    let muted = std::env::var("HSK_MUTE_SOUNDS")
        .is_ok_and(|value| matches!(value.trim().to_lowercase().as_str(), "1" | "true" | "yes"));
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return;
    };
    let root = globals.project_root();
    let enabled = crate::config::load_app_config(&root)
        .and_then(|config| config.get("screenshot_shutter_sound")?.as_bool())
        .unwrap_or(true);
    let sound = root.join("src/harrix_swiss_knife/assets/sounds/screenshot_shutter.wav");
    if muted || !enabled || !sound.is_file() {
        return;
    }
    let sound = HSTRING::from(sound.as_os_str());
    unsafe {
        let _ = PlaySoundW(&sound, None, SND_FILENAME | SND_ASYNC | SND_NODEFAULT);
    }
}

fn write_temp_png(cx: &App, image: &ShotImage) -> Option<PathBuf> {
    let root = cx.try_global::<crate::AppGlobals>()?.project_root();
    let dir = root.join("temp").join("images");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("screenshot-rust.png");
    std::fs::write(&path, raster::encode_png(image)?).ok()?;
    Some(path)
}
