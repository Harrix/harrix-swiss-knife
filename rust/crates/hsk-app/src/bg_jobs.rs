//! Track fire-and-forget action jobs and modal dialogs so Maintenance can wait
//! like Python `QThread` and a blocking checklist dialog.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use gpui_kit::*;

static PENDING: AtomicUsize = AtomicUsize::new(0);

/// Mark one background action job as started.
pub fn begin() {
    PENDING.fetch_add(1, Ordering::SeqCst);
}

/// Mark one background action job as finished.
pub fn end() {
    let _ = PENDING.try_update(Ordering::SeqCst, Ordering::SeqCst, |count| {
        Some(count.saturating_sub(1))
    });
}

/// Whether any tracked action job is still running.
pub fn pending() -> bool {
    PENDING.load(Ordering::SeqCst) > 0
}

/// Run `job` off the UI thread, then show the text result.
pub fn show_text_bg(
    cx: &mut App,
    dark: bool,
    title: &str,
    job: impl FnOnce() -> String + Send + 'static,
) {
    show_result_bg(cx, dark, title, move || (job(), None));
}

/// Run `job` off the UI thread, then show the text result and Open folder.
pub fn show_result_bg(
    cx: &mut App,
    dark: bool,
    title: &str,
    job: impl FnOnce() -> (String, Option<std::path::PathBuf>) + Send + 'static,
) {
    let result_title = title.to_string();
    run_bg(cx, dark, title, job, move |cx, (text, folder)| {
        if text == "Command cancelled" {
            show_cancelled(cx);
        } else {
            crate::text_result::show_result(cx, dark, &result_title, &text, folder);
        }
    });
}

/// Run `job` off the UI thread under a countdown toast, then pass its value to `then`.
///
/// `then` is skipped when the user cancels. A panic is shown as a text result.
pub fn run_bg<T: Send + 'static>(
    cx: &mut App,
    dark: bool,
    title: &str,
    job: impl FnOnce() -> T + Send + 'static,
    then: impl FnOnce(&mut App, T) + 'static,
) {
    begin();
    let title = title.to_string();
    let (cancel, toast) = crate::toast::begin_countdown(cx, &title);
    cx.spawn(async move |cx| {
        let job_cancel = cancel.clone();
        let outcome = cx
            .background_executor()
            .spawn(async move {
                crate::job_cancel::install(&job_cancel);
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)).ok();
                crate::job_cancel::clear();
                outcome
            })
            .await;
        let _ = cx.update(|cx| {
            crate::toast::close(cx, toast);
            if cancel.is_cancelled() {
                show_cancelled(cx);
                return;
            }
            match outcome {
                Some(value) => then(cx, value),
                None => crate::text_result::show_text(
                    cx,
                    dark,
                    &title,
                    "Action failed: background job panicked",
                ),
            }
        });
        end();
    })
    .detach();
}

/// Record the cancel and say so.
pub fn show_cancelled(cx: &mut App) {
    mark_cancelled();
    crate::toast::show(cx, "Cancelled", 1800, true);
}
static CANCELLED: AtomicUsize = AtomicUsize::new(0);

/// Remember that the latest finished job was cancelled by the user.
pub fn mark_cancelled() {
    CANCELLED.fetch_add(1, Ordering::SeqCst);
}

/// Snapshot of cancelled-job count, used to skip usage recording.
pub fn cancelled_count() -> usize {
    CANCELLED.load(Ordering::SeqCst)
}

/// Wait until tracked jobs finish. A short lead-in lets the action register work.
pub async fn wait_idle(cx: &AsyncApp) {
    cx.background_executor()
        .timer(Duration::from_millis(30))
        .await;
    while pending() {
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
    }
}
