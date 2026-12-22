//! Track fire-and-forget action jobs so Maintenance can wait like Python `QThread`.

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
    begin();
    let title = title.to_string();
    cx.spawn(async move |cx| {
        let text = cx
            .background_executor()
            .spawn(async move {
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)) {
                    Ok(text) => text,
                    Err(_) => "Action failed: background job panicked".into(),
                }
            })
            .await;
        let _ = cx.update(|cx| crate::text_result::show_text(cx, dark, &title, &text));
        end();
    })
    .detach();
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
