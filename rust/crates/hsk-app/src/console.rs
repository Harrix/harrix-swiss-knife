//! Console service output — Python `ActionBase.add_line` / cancel print parity.

use std::io::{self, Write};
use std::sync::Mutex;

static LIVE_LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Make the attached Windows console accept the same UTF-8 action lines as Python.
pub fn enable_utf8() {
    #[cfg(windows)]
    {
        use windows::Win32::System::Console::{SetConsoleCP, SetConsoleOutputCP};
        unsafe {
            let _ = SetConsoleOutputCP(65001);
            let _ = SetConsoleCP(65001);
        }
    }
}

/// Print one service line and remember it for the current action result.
pub fn print_line(line: &str) {
    write_line(line);
    crate::action_log::append(line);
    if let Ok(mut live) = LIVE_LINES.lock() {
        live.push(line.to_string());
    }
}

/// Print a finished action result, skipping lines already printed live.
pub fn print_result(text: &str) {
    let live = take_live();
    let trimmed = text.trim_end_matches('\n');
    if live.is_empty() {
        print_text_raw(trimmed);
        return;
    }
    let live_text = live.join("\n");
    if live_text == trimmed {
        return;
    }
    if let Some(rest) = trimmed.strip_prefix(&live_text) {
        let rest = rest.trim_start_matches('\n');
        if !rest.is_empty() {
            print_text_raw(rest);
        }
        return;
    }
    print_text_raw(trimmed);
}

/// Print app/dialog service text without consuming the live action buffer.
pub fn print_text(text: &str) {
    print_text_raw(text.trim_end_matches('\n'));
}

/// Print one app/status line without treating it as action log output.
pub fn print_note(line: &str) {
    write_line(line);
}

/// Python prints this when a toast/action worker is cancelled.
pub fn print_cancelled() {
    write_line("❌ Request cancelled by user.");
    crate::action_log::finish_with("❌ Request cancelled by user.");
    let _ = take_live();
}

fn print_text_raw(text: &str) {
    if text.is_empty() {
        return;
    }
    for line in text.lines() {
        write_line(line);
    }
}

fn write_line(line: &str) {
    let mut out = io::stdout().lock();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

fn take_live() -> Vec<String> {
    LIVE_LINES
        .lock()
        .map(|mut live| std::mem::take(&mut *live))
        .unwrap_or_default()
}
