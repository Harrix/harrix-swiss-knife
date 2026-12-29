//! Keyboard shortcuts of one window: a searchable table that can stay open.

use std::cell::RefCell;
use std::collections::HashMap;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::theme::{ActiveTheme as _, Theme, ThemeMode};
use gpui_kit::*;

use crate::identity_menu::{div, h_flex, v_flex, IdentityDiv};

const HINT: &str = "This window is non-modal — keep it open while you work.";
const CATEGORY_W: f32 = 84.;
const KEYS_W: f32 = 176.;

thread_local! {
    static OPEN: RefCell<HashMap<String, AnyWindowHandle>> = RefCell::default();
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    category: String,
    keys: String,
    action: String,
}

/// Rows of `category\tkeys\taction` lines, sorted as in the Python version.
fn parse(lines: &str) -> Vec<Entry> {
    let mut entries: Vec<Entry> = lines
        .lines()
        .filter_map(|line| {
            let mut parts = line.splitn(3, '\t');
            Some(Entry {
                category: parts.next()?.to_string(),
                keys: parts.next()?.to_string(),
                action: parts.next()?.to_string(),
            })
        })
        .collect();
    entries.sort_by_key(|entry| {
        (
            entry.category.to_lowercase(),
            entry.keys.to_lowercase(),
            entry.action.to_lowercase(),
        )
    });
    entries.dedup();
    entries
}

fn matches(entry: &Entry, needle: &str) -> bool {
    let needle = needle.trim().to_lowercase();
    [&entry.category, &entry.keys, &entry.action]
        .iter()
        .any(|text| text.to_lowercase().contains(&needle))
}

/// Show the shortcuts, or bring the window to the front when it is already open.
pub fn show(cx: &mut App, dark: bool, title: &str, lines: &str) {
    let open = OPEN.with_borrow(|open| open.get(title).copied());
    if let Some(handle) = open {
        let raised = handle.update(cx, |_, window, cx| {
            crate::caption_chrome::raise_app_window(window, title);
            let deferred = title.to_string();
            window.defer(cx, move |window, _| {
                crate::caption_chrome::raise_app_window(window, &deferred);
            });
        });
        if raised.is_ok() {
            return;
        }
    }
    let entries = parse(lines);
    let bounds = Bounds::centered(None, size(px(740.), px(520.)), cx);
    let options =
        crate::dialog_chrome::resizable_nonmodal_window_options(bounds, title.to_string());
    let window_title = title.to_string();
    let _ = gpui_kit::open_window(options, cx, move |window, cx| {
        crate::dialog_chrome::apply_taskbar_chrome(window, cx, &window_title);
        let mode = if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        Theme::change(mode, Some(window), cx);
        crate::fonts::apply_ui_font(cx);
        OPEN.with_borrow_mut(|open| open.insert(window_title.clone(), window.window_handle()));
        cx.new(|cx| ShortcutsWindow::new(window_title, entries, window, cx))
    });
}

struct ShortcutsWindow {
    title: String,
    entries: Vec<Entry>,
    search: Entity<InputState>,
    scroll: ScrollHandle,
    _subscriptions: [Subscription; 2],
}

impl ShortcutsWindow {
    fn new(
        title: String,
        entries: Vec<Entry>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search =
            cx.new(|cx| InputState::new(window, cx).placeholder("Search keys or actions…"));
        search.update(cx, |search, cx| search.focus(window, cx));
        let filter = cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        let escape = crate::dialog_chrome::close_on_escape(window, cx);
        Self {
            title,
            entries,
            search,
            scroll: ScrollHandle::new(),
            _subscriptions: [filter, escape],
        }
    }

    fn row(category: IdentityDiv, keys: IdentityDiv, action: IdentityDiv) -> IdentityDiv {
        h_flex()
            .w_full()
            .px_2()
            .gap_2()
            .items_start()
            .child(category.flex_shrink_0().w(px(CATEGORY_W)))
            .child(keys.flex_shrink_0().w(px(KEYS_W)))
            .child(action.flex_1().min_w_0())
    }

    fn render_content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let needle = self.search.read(cx).value().to_string();
        let theme = cx.theme();
        let (text, muted, border) = (theme.foreground, theme.muted_foreground, theme.border);
        let rows = self
            .entries
            .iter()
            .filter(|entry| matches(entry, &needle))
            .map(|entry| {
                Self::row(
                    div().text_color(muted).child(entry.category.clone()),
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(entry.keys.clone()),
                    div().child(entry.action.clone()),
                )
                .py(px(5.))
                .border_b_1()
                .border_color(border)
            });
        let body = v_flex().w_full().children(rows);
        v_flex()
            .size_full()
            .bg(crate::dialog_chrome::fill(cx))
            .text_color(text)
            .child(crate::dialog_chrome::title_bar(
                self.title.clone(),
                window,
                cx,
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .px_4()
                    .pt_3()
                    .gap_2()
                    .child(div().text_color(muted).child(HINT))
                    .child(
                        Input::new(&self.search)
                            .bg(crate::field_chrome::field_fill(cx))
                            .prefix(crate::field_chrome::search_prefix(cx)),
                    )
                    .child(
                        Self::row(
                            div().child("Category"),
                            div().child("Shortcut"),
                            div().child("Action"),
                        )
                        .font_weight(FontWeight::SEMIBOLD)
                        .pr(px(20.))
                        .pb_1()
                        .border_b_1()
                        .border_color(border),
                    )
                    .child(crate::scroll_pane::vertical(
                        "shortcuts-rows",
                        &self.scroll,
                        body,
                    )),
            )
            .child(
                h_flex().flex_shrink_0().p_3().justify_end().child(
                    Button::new("shortcuts-close")
                        .icon(LucideIcon::X)
                        .label("Close")
                        .on_click(|_, window, _| window.remove_window()),
                ),
            )
    }
}

impl Render for ShortcutsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn rows_are_sorted_and_searchable() {
        let entries = parse("Tables\tCtrl+C\tCopy cells\nForms\tEnter\tAdd\nbroken line");
        let categories: Vec<&str> = entries.iter().map(|e| e.category.as_str()).collect();
        assert_eq!(categories, ["Forms", "Tables"]);
        assert!(matches(&entries[1], " ctrl "));
        assert!(matches(&entries[0], ""));
        assert!(!matches(&entries[0], "copy"));
    }
}
