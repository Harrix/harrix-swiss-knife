//! Snappable window rectangles for screenshot region capture.
//!
//! Mirrors Python `screenshot/window_rects.py`: top-level frames, client areas,
//! and child controls. Controls come before their parents, so the first
//! rectangle that contains a point is the most specific one.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, TRUE};
use windows::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, EnumWindows, GetClassNameW, GetClientRect, GetWindowLongW, GetWindowRect,
    IsIconic, IsWindowVisible, GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};

const MIN_SIDE: i32 = 4;
const TIMEOUT: Duration = Duration::from_secs(3);
/// NVIDIA GeForce overlay covers the desktop without drawing anything.
const IGNORED_CLASSES: [&str; 1] = ["CEF-OSC-WIDGET"];

/// Screen rectangle in physical pixels. `right` and `bottom` are exclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SnapRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl SnapRect {
    fn from_rect(rect: RECT) -> Self {
        Self {
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
        }
    }

    fn usable(self) -> bool {
        self.right - self.left >= MIN_SIDE && self.bottom - self.top >= MIN_SIDE
    }

    fn intersected(self, other: Self) -> Self {
        Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        }
    }

    fn contains_rect(self, other: Self) -> bool {
        self.left <= other.left
            && self.top <= other.top
            && self.right >= other.right
            && self.bottom >= other.bottom
    }
}

struct Candidate {
    rect: SnapRect,
    is_window: bool,
}

struct Walker {
    candidates: Vec<Candidate>,
    visited: HashSet<isize>,
    deadline: Instant,
}

/// List snappable regions, most specific first.
pub fn list_snap_rects() -> Vec<SnapRect> {
    let mut walker = Walker {
        candidates: Vec::new(),
        visited: HashSet::new(),
        deadline: Instant::now() + TIMEOUT,
    };
    for hwnd in top_level_windows() {
        walker.visit(hwnd, None);
    }
    filter_nested(&walker.candidates)
}

impl Walker {
    fn visit(&mut self, hwnd: HWND, clip: Option<SnapRect>) {
        if Instant::now() > self.deadline || self.visited.contains(&(hwnd.0 as isize)) {
            return;
        }
        if !unsafe { IsWindowVisible(hwnd) }.as_bool() {
            return;
        }
        let is_window = clip.is_none();
        if is_window && is_ignored_top_level(hwnd) {
            return;
        }
        let rect = if is_window {
            frame_bounds(hwnd)
        } else {
            window_rect(hwnd)
        };
        let Some(mut rect) = rect else {
            return;
        };
        if let Some(clip) = clip {
            rect = rect.intersected(clip);
        }
        if !rect.usable() {
            return;
        }
        self.visited.insert(hwnd.0 as isize);
        for child in child_windows(hwnd) {
            self.visit(child, Some(rect));
        }
        if is_window {
            if let Some(client) = client_rect(hwnd) {
                if client != rect {
                    self.candidates.push(Candidate {
                        rect: client,
                        is_window: false,
                    });
                }
            }
        }
        self.candidates.push(Candidate { rect, is_window });
    }
}

/// Keep every window frame; drop controls already covered by an earlier region.
fn filter_nested(candidates: &[Candidate]) -> Vec<SnapRect> {
    let mut result: Vec<SnapRect> = Vec::new();
    for item in candidates {
        if !item.is_window && result.iter().any(|kept| kept.contains_rect(item.rect)) {
            continue;
        }
        result.push(item.rect);
    }
    result
}

fn top_level_windows() -> Vec<HWND> {
    let mut found: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut found as *mut _ as isize));
    }
    found
}

fn child_windows(parent: HWND) -> Vec<HWND> {
    let mut found: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumChildWindows(
            Some(parent),
            Some(collect),
            LPARAM(&mut found as *mut _ as isize),
        );
    }
    found
}

unsafe extern "system" fn collect(hwnd: HWND, data: LPARAM) -> BOOL {
    let found = unsafe { &mut *(data.0 as *mut Vec<HWND>) };
    found.push(hwnd);
    TRUE
}

fn is_ignored_top_level(hwnd: HWND) -> bool {
    unsafe {
        if IsIconic(hwnd).as_bool() {
            return true;
        }
        let mut cloaked = 0u32;
        let known = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            (&mut cloaked as *mut u32).cast(),
            std::mem::size_of::<u32>() as u32,
        );
        if known.is_ok() && cloaked != 0 {
            return true;
        }
        let mut class = [0u16; 256];
        let len = GetClassNameW(hwnd, &mut class).max(0) as usize;
        let class = String::from_utf16_lossy(&class[..len]);
        if IGNORED_CLASSES.contains(&class.as_str()) {
            return true;
        }
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        ex_style & WS_EX_TOOLWINDOW.0 != 0 && ex_style & WS_EX_NOACTIVATE.0 != 0
    }
}

fn frame_bounds(hwnd: HWND) -> Option<SnapRect> {
    let mut rect = RECT::default();
    let known = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&mut rect as *mut RECT).cast(),
            std::mem::size_of::<RECT>() as u32,
        )
    };
    if known.is_ok() {
        return Some(SnapRect::from_rect(rect));
    }
    window_rect(hwnd)
}

fn window_rect(hwnd: HWND) -> Option<SnapRect> {
    let mut rect = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut rect) }.ok()?;
    Some(SnapRect::from_rect(rect))
}

fn client_rect(hwnd: HWND) -> Option<SnapRect> {
    let mut rect = RECT::default();
    let mut origin = POINT::default();
    unsafe {
        GetClientRect(hwnd, &mut rect).ok()?;
        if !ClientToScreen(hwnd, &mut origin).as_bool() {
            return None;
        }
    }
    let client = SnapRect {
        left: origin.x,
        top: origin.y,
        right: origin.x + rect.right,
        bottom: origin.y + rect.bottom,
    };
    client.usable().then_some(client)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> SnapRect {
        SnapRect {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn nested_controls_are_dropped_but_windows_stay() {
        let candidates = vec![
            Candidate {
                rect: rect(10, 10, 100, 100),
                is_window: false,
            },
            Candidate {
                rect: rect(20, 20, 50, 50),
                is_window: false,
            },
            Candidate {
                rect: rect(20, 20, 60, 60),
                is_window: true,
            },
        ];
        assert_eq!(
            filter_nested(&candidates),
            vec![rect(10, 10, 100, 100), rect(20, 20, 60, 60)]
        );
    }

    #[test]
    fn listed_rects_are_usable() {
        assert!(list_snap_rects().into_iter().all(SnapRect::usable));
    }
}
