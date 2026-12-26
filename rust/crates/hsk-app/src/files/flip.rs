//! Flip `/` and `\` in the clipboard text, keeping protocol separators.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::TextareaState;
use gpui_kit::*;

use crate::dialog_parts::open_dialog_with;
use crate::identity_menu::{div, h_flex, v_flex};
use crate::text_result::{close_on_escape, copy_with_toast, fill_textarea};

const TITLE: &str = "Flip slashes";

struct FlipView {
    body: Entity<TextareaState>,
}

impl Render for FlipView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl FlipView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        v_flex()
            .size_full()
            .bg(crate::dialog_chrome::fill(cx))
            .on_key_down(close_on_escape)
            .child(crate::dialog_chrome::title_bar(
                format!("{TITLE} - Harrix Swiss Knife"),
                window,
                cx,
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap_2()
                    .child(fill_textarea(&self.body, cx))
                    .child(
                        h_flex()
                            .flex_shrink_0()
                            .gap_2()
                            .child(
                                Button::new("flip-convert")
                                    .primary()
                                    .icon(LucideIcon::ArrowLeftRight)
                                    .label("Convert")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let text = flip_slashes(&this.body.read(cx).value());
                                        this.body.update(cx, |input, cx| {
                                            input.set_value(text.clone(), window, cx);
                                        });
                                        copy_with_toast(cx, text);
                                    })),
                            )
                            .child(
                                Button::new("flip-copy")
                                    .icon(LucideIcon::ClipboardCopy)
                                    .label("Copy to Clipboard")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let text = this.body.read(cx).value().to_string();
                                        copy_with_toast(cx, text);
                                    })),
                            )
                            .child(div().flex_1())
                            .child(
                                Button::new("flip-close")
                                    .icon(LucideIcon::X)
                                    .label("Close")
                                    .on_click(|_, window, _| window.remove_window()),
                            ),
                    ),
            )
    }
}

/// Open the clipboard text in an editor that converts it in place.
pub fn run_action(cx: &mut App, dark: bool) {
    let initial = clipboard_text(cx);
    open_dialog_with(cx, dark, TITLE, 720., 420., move |_, window, cx| {
        let body = cx.new(|cx| TextareaState::new(window, cx).default_value(initial));
        body.read(cx).focus_handle(cx).focus(window, cx);
        FlipView { body }
    });
}
/// Flip `/` and `\`. A doubled `\\` becomes one, and `scheme://` stays.
fn flip_slashes(text: &str) -> String {
    let mut protected = Vec::new();
    let mut converted = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars.get(i) == Some(&'\\')
            && chars.get(i + 1) == Some(&'\\')
            && chars.get(i + 2) == Some(&':')
        {
            protected.push("\\\\:".to_string());
            converted.push_str(&format!("\u{e000}{}\u{e000}", protected.len() - 1));
            i += 3;
            continue;
        }
        if let Some(scheme) = protocol_at(&chars, i) {
            protected.push(scheme.clone());
            converted.push_str(&format!("\u{e000}{}\u{e000}", protected.len() - 1));
            i += scheme.chars().count();
            continue;
        }
        converted.push(chars[i]);
        i += 1;
    }
    converted = converted.replace("\\\\", "\u{e001}");
    converted = converted
        .replace('/', "\u{e002}")
        .replace('\\', "/")
        .replace('\u{e002}', "\\");
    converted = converted.replace('\u{e001}', "\\");
    for (index, original) in protected.iter().enumerate() {
        converted = converted.replace(&format!("\u{e000}{index}\u{e000}"), original);
    }
    converted
}

fn protocol_at(chars: &[char], start: usize) -> Option<String> {
    if !chars.get(start)?.is_ascii_alphabetic() {
        return None;
    }
    let mut i = start + 1;
    while i < chars.len()
        && (chars[i].is_ascii_alphanumeric() || matches!(chars[i], '+' | '.' | '-'))
    {
        i += 1;
    }
    // A one-letter `D:\\` is a drive, not a scheme.
    if chars.get(i) != Some(&':') || i - start < 2 {
        return None;
    }
    if chars.get(i + 1) == Some(&'/') && chars.get(i + 2) == Some(&'/') {
        return Some(chars[start..i + 3].iter().collect());
    }
    if chars.get(i + 1) == Some(&'\\') && chars.get(i + 2) == Some(&'\\') {
        return Some(chars[start..i + 3].iter().collect());
    }
    None
}

fn clipboard_text(cx: &App) -> String {
    let Some(item) = cx.read_from_clipboard() else {
        return String::new();
    };
    for entry in item.entries() {
        if let gpui_kit::ClipboardEntry::String(text) = entry {
            return text.text().to_string();
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::flip_slashes;

    #[test]
    fn single_slashes_swap() {
        assert_eq!(flip_slashes(r"a/b\c"), r"a\b/c");
        assert_eq!(flip_slashes(r"D:\GitHub\app"), "D:/GitHub/app");
    }

    #[test]
    fn protocols_stay_and_doubled_backslash_collapses() {
        assert_eq!(flip_slashes("https://a.b/c"), r"https://a.b\c");
        assert_eq!(flip_slashes(r"https:\\a/b"), r"https:\\a\b");
        assert_eq!(flip_slashes(r"D:\\dir\\file"), r"D:\dir\file");
        assert_eq!(flip_slashes(r"\\: x"), r"\\: x");
    }
}
