//! Windows file and folder picker with a start folder and file types.
//!
//! GPUI's own path prompt has neither, and it leaves the focus elsewhere when the
//! system dialog is replaced by another program.

use std::path::PathBuf;
use std::time::Duration;

use gpui_kit::*;

/// File types of the picker: label and pattern such as `*.zip`.
pub type Filters = &'static [(&'static str, &'static str)];

/// What to ask for.
#[derive(Default)]
pub struct PathRequest {
    pub title: String,
    /// Start folder. An empty path leaves the choice to Windows.
    pub start: PathBuf,
    pub pick_folder: bool,
    pub multiple: bool,
    pub filters: Filters,
    /// The request comes from an open dialog, not from the window behind it.
    pub from_dialog: bool,
}

/// Show the picker, then pass on the chosen paths. The list is empty on cancel.
pub fn ask_paths(
    cx: &mut App,
    request: PathRequest,
    then: impl FnOnce(&mut App, Vec<PathBuf>) + 'static,
) {
    crate::bg_jobs::begin();
    cx.spawn(async move |cx| {
        // The dialog that led here keeps its owner disabled for a moment after closing.
        let mut found = None;
        for _ in 0..10 {
            found = cx.update(|_| hsk_win::window_vis::picker_owner_hwnd(request.from_dialog));
            if found.is_some_and(|(_, enabled)| enabled) {
                break;
            }
            cx.background_executor()
                .timer(Duration::from_millis(20))
                .await;
        }
        let owner = found.map(|(owner, _)| owner);
        let paths = cx
            .background_executor()
            .spawn(async move {
                let start = Some(request.start.as_path()).filter(|path| path.is_dir());
                hsk_win::open_dialog::ask_open_paths(&hsk_win::open_dialog::OpenRequest {
                    owner,
                    title: &request.title,
                    folder: start,
                    pick_folder: request.pick_folder,
                    multiple: request.multiple,
                    filters: request.filters,
                })
            })
            .await;
        let _ = cx.update(|cx| {
            if let Some(owner) = owner {
                let _ = hsk_win::window_vis::activate_picker_owner(owner);
            }
            if paths.is_empty() {
                crate::bg_jobs::mark_cancelled();
            }
            then(cx, paths);
        });
        crate::bg_jobs::end();
    })
    .detach();
}

/// Show the picker for one path, then pass it on, or `None` on cancel.
pub fn ask_path(
    cx: &mut App,
    request: PathRequest,
    then: impl FnOnce(&mut App, Option<PathBuf>) + 'static,
) {
    ask_paths(cx, request, move |cx, paths| {
        then(cx, paths.into_iter().next());
    });
}

/// Ask for a folder that opens in `start`. Nothing happens on cancel.
pub fn pick_folder(
    cx: &mut App,
    title: &str,
    start: PathBuf,
    then: impl FnOnce(&mut App, PathBuf) + 'static,
) {
    let request = PathRequest {
        title: title.to_string(),
        start,
        pick_folder: true,
        ..Default::default()
    };
    ask_path(cx, request, move |cx, path| {
        if let Some(path) = path {
            then(cx, path);
        }
    });
}
