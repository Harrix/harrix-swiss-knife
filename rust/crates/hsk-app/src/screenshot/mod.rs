//! Native region screenshot: overlay selection and Fluent preview.

mod annotate;
mod overlay;
mod preview;
mod raster;

use std::sync::Arc;

use gpui_kit::*;
use overlay::{
    ArrangeView, OverlayOptions, OverlayResult, OverlayView, ARRANGE_TITLE, OVERLAY_TITLE,
};
use preview::{open_preview_window, PreviewView, WINDOW_TITLE};
use raster::ShotImage;

/// Which screenshot action started the capture.
#[derive(Clone, Copy, Debug)]
pub struct CaptureRequest {
    pub preview: bool,
    pub ocr_translate: bool,
}

struct ScreenshotState {
    busy: bool,
    hidden: Vec<isize>,
    preview: Option<(AnyWindowHandle, Entity<PreviewView>)>,
    options: OverlayOptions,
    request: CaptureRequest,
}

impl Global for ScreenshotState {}

/// Start a region screenshot from the Rust tray.
pub fn start_capture(cx: &mut App, request: CaptureRequest) {
    if cx
        .try_global::<ScreenshotState>()
        .is_some_and(|state| state.busy)
    {
        return;
    }
    let keep_windows = true;
    cx.set_global(ScreenshotState {
        busy: true,
        hidden: Vec::new(),
        preview: cx
            .try_global::<ScreenshotState>()
            .and_then(|state| state.preview.clone()),
        options: OverlayOptions {
            clipboard_only: !request.preview && !request.ocr_translate,
            ocr_translate: request.ocr_translate,
            keep_windows,
            adjust: false,
            guides: false,
            pick_region: false,
            return_image: false,
        },
        request,
    });
    begin_pass(cx, true);
}

type RegionCallback = Arc<dyn Fn(&mut App, Option<(i32, i32, i32, i32)>) + Send + Sync>;
type ImageCallback = Arc<dyn Fn(&mut App, Option<Vec<u8>>) + Send + Sync>;

struct RegionPickState {
    then: RegionCallback,
}

impl Global for RegionPickState {}

struct ImageCaptureState {
    then: ImageCallback,
}

impl Global for ImageCaptureState {}

/// Select a screen rectangle without capturing pixels (used by Record region).
pub fn pick_region(
    cx: &mut App,
    then: impl Fn(&mut App, Option<(i32, i32, i32, i32)>) + Send + Sync + 'static,
) {
    if cx
        .try_global::<ScreenshotState>()
        .is_some_and(|state| state.busy)
    {
        then(cx, None);
        return;
    }
    cx.set_global(RegionPickState {
        then: Arc::new(then),
    });
    cx.set_global(ScreenshotState {
        busy: true,
        hidden: Vec::new(),
        preview: cx
            .try_global::<ScreenshotState>()
            .and_then(|state| state.preview.clone()),
        options: OverlayOptions {
            clipboard_only: true,
            ocr_translate: false,
            keep_windows: true,
            adjust: true,
            guides: false,
            pick_region: true,
            return_image: false,
        },
        request: CaptureRequest {
            preview: false,
            ocr_translate: false,
        },
    });
    begin_pass(cx, true);
}

/// Capture a screen region and return PNG bytes without opening the preview.
pub fn capture_image(cx: &mut App, then: impl Fn(&mut App, Option<Vec<u8>>) + Send + Sync + 'static) {
    if cx
        .try_global::<ScreenshotState>()
        .is_some_and(|state| state.busy)
    {
        then(cx, None);
        return;
    }
    cx.set_global(ImageCaptureState {
        then: Arc::new(then),
    });
    cx.set_global(ScreenshotState {
        busy: true,
        hidden: Vec::new(),
        preview: cx
            .try_global::<ScreenshotState>()
            .and_then(|state| state.preview.clone()),
        options: OverlayOptions {
            clipboard_only: true,
            ocr_translate: false,
            keep_windows: true,
            adjust: false,
            guides: false,
            pick_region: false,
            return_image: true,
        },
        request: CaptureRequest {
            preview: false,
            ocr_translate: false,
        },
    });
    begin_pass(cx, true);
}

fn begin_pass(cx: &mut App, grab_with_windows: bool) {
    if !grab_with_windows {
        let hidden = hsk_win::hide_visible_gpui_windows();
        if let Some(state) = cx.try_global::<ScreenshotState>() {
            // keep previously hidden list if already concealed
            let _ = hidden;
            let _ = state;
        }
        cx.set_global_hidden(hsk_win::hide_visible_gpui_windows());
    }
    cx.spawn(async move |cx| {
        let grabs = cx
            .background_executor()
            .spawn(async { hsk_win::capture_all_screens() })
            .await;
        let _ = cx.update(|cx| open_overlay(cx, grabs));
    })
    .detach();
}

trait HiddenExt {
    fn set_global_hidden(&mut self, hidden: Vec<isize>);
}

impl HiddenExt for App {
    fn set_global_hidden(&mut self, hidden: Vec<isize>) {
        self.global_mut::<ScreenshotState>().hidden = hidden;
    }
}

fn open_overlay(cx: &mut App, grabs: Vec<(hsk_win::ScreenInfo, hsk_win::CapturedScreen)>) {
    let screens: Vec<_> = grabs.iter().map(|(screen, _)| screen.clone()).collect();
    let Some((vx, vy, vw, vh)) = hsk_win::virtual_screen_bounds(&screens) else {
        finish_session(cx, None);
        return;
    };
    let Some(canvas) = stitch(&grabs, vx, vy, vw, vh) else {
        finish_session(cx, None);
        return;
    };
    // Conceal HSK windows after the freeze so the overlay receives clicks.
    let hidden = hsk_win::hide_visible_gpui_windows();
    if let Some(state) = cx.try_global::<ScreenshotState>() {
        let preview = state.preview.clone();
        let options = state.options.clone();
        let request = state.request;
        cx.set_global(ScreenshotState {
            busy: true,
            hidden,
            preview,
            options: options.clone(),
            request,
        });
        let scale = cx.primary_display().map(|_| 1.0).unwrap_or(1.0);
        let _ = scale;
        let bounds = Bounds::new(
            point(px(vx as f32), px(vy as f32)),
            size(px(vw as f32), px(vh as f32)),
        );
        let options_window = overlay::overlay_options(bounds, OVERLAY_TITLE);
        let done: Arc<dyn Fn(OverlayResult, &mut App) + Send + Sync> =
            Arc::new(|result, cx| handle_overlay(cx, result));
        let open = gpui_kit::open_window(options_window, cx, move |window, cx| {
            crate::fonts::apply_ui_font(cx);
            let view = cx.new(|cx| OverlayView::new(canvas, vx, vy, options, done, cx));
            let focus = view.read(cx).focus.clone();
            window.focus(&focus, cx);
            view
        });
        cx.spawn(async move |cx| {
            let _ = open.await;
            let _ = cx.update(|_cx| {
                let _ = hsk_win::place_gpui_topmost_window(OVERLAY_TITLE, vx, vy, vw, vh);
                let _ = hsk_win::activate_gpui_window(OVERLAY_TITLE);
            });
        })
        .detach();
    }
}

fn handle_overlay(cx: &mut App, result: OverlayResult) {
    match result {
        OverlayResult::Cancel => {
            finish_region_pick(cx, None);
            finish_image_capture(cx, None);
            finish_session(cx, None);
        }
        OverlayResult::Region {
            x,
            y,
            w,
            h,
            origin_x,
            origin_y,
        } => {
            finish_region_pick(cx, Some((origin_x + x, origin_y + y, w, h)));
            finish_session(cx, None);
        }
        OverlayResult::Arrange => open_arrange(cx),
        OverlayResult::Retake { keep_windows } => {
            restore_hidden(cx);
            if let Some(state) = cx.try_global::<ScreenshotState>() {
                let mut options = state.options.clone();
                options.keep_windows = keep_windows;
                let preview = state.preview.clone();
                let request = state.request;
                let hidden = if keep_windows {
                    Vec::new()
                } else {
                    hsk_win::hide_visible_gpui_windows()
                };
                cx.set_global(ScreenshotState {
                    busy: true,
                    hidden,
                    preview,
                    options,
                    request,
                });
            }
            begin_pass(cx, keep_windows);
        }
        OverlayResult::Captured(image) => {
            let options = cx
                .try_global::<ScreenshotState>()
                .map(|state| state.options.clone());
            if options.as_ref().is_some_and(|opts| opts.return_image) {
                finish_image_capture(cx, raster::encode_png(&image));
                finish_session(cx, None);
                return;
            }
            if let Some(png) = raster::encode_png(&image) {
                cx.write_to_clipboard(ClipboardItem::new_image(&Image::from_bytes(
                    ImageFormat::Png,
                    png,
                )));
            }
            let ocr = options.as_ref().is_some_and(|opts| opts.ocr_translate);
            let show_preview = options
                .as_ref()
                .is_some_and(|opts| !opts.clipboard_only && !opts.ocr_translate);
            if ocr {
                if let Some(path) = write_temp_png(cx, &image) {
                    let dark = cx
                        .try_global::<crate::AppGlobals>()
                        .map(|globals| globals.dark())
                        .unwrap_or(false);
                    let root = cx
                        .try_global::<crate::AppGlobals>()
                        .map(|globals| globals.project_root())
                        .unwrap_or_default();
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
            }
            finish_session(cx, if show_preview { Some(image) } else { None });
        }
    }
}

fn open_arrange(cx: &mut App) {
    let bounds = Bounds::new(point(px(24.), px(180.)), size(px(160.), px(120.)));
    let options = overlay::overlay_options(bounds, ARRANGE_TITLE);
    let done: Arc<dyn Fn(bool, &mut App) + Send + Sync> = Arc::new(|ok, cx| {
        if ok {
            begin_pass(cx, true);
        } else {
            finish_session(cx, None);
        }
    });
    let open = gpui_kit::open_window(options, cx, move |window, cx| {
        crate::fonts::apply_ui_font(cx);
        let view = cx.new(|cx| ArrangeView::new(done, cx));
        let focus = view.read(cx).focus.clone();
        window.focus(&focus, cx);
        view
    });
    cx.spawn(async move |cx| {
        let _ = open.await;
        let _ = cx.update(|_| {
            let _ = hsk_win::place_gpui_topmost_window(ARRANGE_TITLE, 24, 180, 180, 140);
            let _ = hsk_win::activate_gpui_window(ARRANGE_TITLE);
        });
    })
    .detach();
}

fn finish_session(cx: &mut App, image: Option<ShotImage>) {
    restore_hidden(cx);
    let preview_state = cx
        .try_global::<ScreenshotState>()
        .and_then(|state| state.preview.clone());
    if let Some(image) = image {
        show_preview(cx, image, preview_state);
    } else if let Some(state) = cx.try_global::<ScreenshotState>() {
        let preview = state.preview.clone();
        cx.set_global(ScreenshotState {
            busy: false,
            hidden: Vec::new(),
            preview,
            options: state.options.clone(),
            request: state.request,
        });
    }
}

fn show_preview(
    cx: &mut App,
    image: ShotImage,
    existing: Option<(AnyWindowHandle, Entity<PreviewView>)>,
) {
    if let Some((handle, view)) = existing {
        let updated = handle
            .update(cx, |_, window, cx| {
                view.update(cx, |preview, cx| {
                    preview.push_image(image.clone());
                    cx.notify();
                });
                window.activate_window();
            })
            .is_ok();
        if updated {
            let _ = hsk_win::show_gpui_window(WINDOW_TITLE);
            if let Some(state) = cx.try_global::<ScreenshotState>() {
                cx.set_global(ScreenshotState {
                    busy: false,
                    hidden: Vec::new(),
                    preview: Some((handle, view)),
                    options: state.options.clone(),
                    request: state.request,
                });
            }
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
        if let Ok((handle, view)) = open.await {
            let _ = cx.update(|cx| {
                if let Some(state) = cx.try_global::<ScreenshotState>() {
                    let options = state.options.clone();
                    let request = state.request;
                    cx.set_global(ScreenshotState {
                        busy: false,
                        hidden: Vec::new(),
                        preview: Some((handle, view)),
                        options,
                        request,
                    });
                }
            });
        }
    })
    .detach();
}

fn finish_region_pick(cx: &mut App, region: Option<(i32, i32, i32, i32)>) {
    if let Some(state) = cx.try_global::<RegionPickState>() {
        let then = Arc::clone(&state.then);
        cx.remove_global::<RegionPickState>();
        then(cx, region);
    }
}

fn finish_image_capture(cx: &mut App, png: Option<Vec<u8>>) {
    if let Some(state) = cx.try_global::<ImageCaptureState>() {
        let then = Arc::clone(&state.then);
        cx.remove_global::<ImageCaptureState>();
        then(cx, png);
    }
}

fn restore_hidden(cx: &mut App) {
    if let Some(state) = cx.try_global::<ScreenshotState>() {
        hsk_win::restore_gpui_windows(&state.hidden);
    }
}

fn write_temp_png(cx: &App, image: &ShotImage) -> Option<std::path::PathBuf> {
    let root = cx.try_global::<crate::AppGlobals>()?.project_root();
    let dir = root.join("temp").join("images");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("screenshot-rust.png");
    let bytes = raster::encode_png(image)?;
    std::fs::write(&path, bytes).ok()?;
    Some(path)
}

fn stitch(
    grabs: &[(hsk_win::ScreenInfo, hsk_win::CapturedScreen)],
    vx: i32,
    vy: i32,
    vw: i32,
    vh: i32,
) -> Option<ShotImage> {
    if vw <= 0 || vh <= 0 {
        return None;
    }
    let mut rgba = vec![0u8; (vw * vh * 4) as usize];
    for (screen, image) in grabs {
        for row in 0..image.height {
            let dy = screen.y - vy + row as i32;
            if dy < 0 || dy >= vh {
                continue;
            }
            let dx = screen.x - vx;
            let src = (row * image.width * 4) as usize;
            let dst = ((dy * vw + dx) * 4) as usize;
            let n = (image.width * 4) as usize;
            if dst + n <= rgba.len() && src + n <= image.rgba.len() {
                rgba[dst..dst + n].copy_from_slice(&image.rgba[src..src + n]);
            }
        }
    }
    Some(ShotImage {
        width: vw as u32,
        height: vh as u32,
        rgba,
    })
}
