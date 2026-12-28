//! GPUI dialogs for Dev tray actions and most other catalog actions.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::theme::Theme;
use gpui_kit::component::Disableable as _;

pub use crate::dialog_parts::ChoiceItem;
use crate::dialog_parts::{
    self, dialog_shell, finish, footer, list_frame, open_dialog, scroll_list, wait_result,
    DialogKey,
};
use crate::identity_menu::{div, h_flex, v_flex};
use crate::path_picker::{self, PathRequest};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Height of one check box row. Rows are equal, so only the visible ones are drawn.
const CHECK_ROW_HEIGHT: f32 = 28.;
/// Tallest list of check boxes before it starts to scroll.
const CHECK_LIST_HEIGHT: f32 = 520.;

#[derive(Clone)]
pub struct CheckItem {
    pub label: String,
    pub checked: bool,
    pub disabled: bool,
}

/// Optional parts of the check box dialog.
#[derive(Default)]
pub struct ChecksExtra {
    /// Bytes per row. A line below the list sums the checked rows.
    pub sizes: Vec<i64>,
    /// Labels are file paths and may be checked by extension.
    pub by_extension: bool,
    /// Buttons that check only the listed labels.
    pub presets: Vec<(String, Vec<String>)>,
}

#[derive(Clone)]
pub enum DialogResult {
    Cancel,
    Choice(usize),
    Yes,
    No,
    Checks(Vec<bool>),
    Dual { first: Vec<bool>, second: Vec<bool> },
}

struct ChecksView {
    title: String,
    prompt: String,
    items: Vec<CheckItem>,
    extra: ChecksExtra,
    scroll: UniformListScrollHandle,
    focus: FocusHandle,
    tx: Sender<DialogResult>,
}

impl Render for ChecksView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl ChecksView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let rows = uniform_list(
            "checks-list",
            self.items.len(),
            cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                range.map(|index| this.row(index, cx)).collect()
            }),
        )
        .track_scroll(&self.scroll)
        .size_full();
        let height = (self.items.len() as f32 * CHECK_ROW_HEIGHT).min(CHECK_LIST_HEIGHT);
        let list = div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(rows)
            .child(Scrollbar::vertical(&self.scroll));
        let select_row = h_flex()
            .flex_shrink_0()
            .gap_2()
            .child(
                Button::new("checks-select-all")
                    .icon(LucideIcon::SquareCheck)
                    .label("Select All")
                    .on_click(cx.listener(|this, _, _, cx| this.set_all(true, cx))),
            )
            .child(
                Button::new("checks-deselect-all")
                    .icon(LucideIcon::Square)
                    .label("Deselect All")
                    .on_click(cx.listener(|this, _, _, cx| this.set_all(false, cx))),
            )
            .when(self.extra.by_extension, |row| {
                row.child(
                    Button::new("checks-by-extension")
                        .icon(LucideIcon::Puzzle)
                        .label("Select by extension…")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.ask_extensions(dark, cx);
                        })),
                )
            });
        let presets = self
            .extra
            .presets
            .iter()
            .enumerate()
            .map(|(index, (label, labels))| {
                let labels = labels.clone();
                Button::new(("checks-preset", index))
                    .icon(LucideIcon::ListChecks)
                    .label(label.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        for item in &mut this.items {
                            item.checked = !item.disabled && labels.contains(&item.label);
                        }
                        cx.notify();
                    }))
            })
            .collect::<Vec<_>>();
        let select_row = select_row.children(presets);
        let on_key = cx.listener(|this, key: &DialogKey, window, _| match key {
            DialogKey::Accept => finish(&this.tx, this.answer(), window),
            DialogKey::Cancel => window.remove_window(),
            DialogKey::Move(_) => {}
        });
        dialog_shell(
            &self.title,
            v_flex()
                .w_full()
                .min_h_0()
                .p_3()
                .gap_2()
                .child(div().flex_shrink_0().text_sm().child(self.prompt.clone()))
                .child(
                    v_flex()
                        // The frame adds a border and padding of 5 px on both sides.
                        .h(px(height + 10.))
                        .flex_shrink(1.)
                        .min_h_0()
                        .p_1()
                        .rounded_md()
                        .border_1()
                        .border_color(if dark {
                            rgb(0x3A_3A_3A)
                        } else {
                            rgb(0xDB_DB_DB)
                        })
                        .bg(crate::field_chrome::field_fill(cx))
                        .child(list),
                )
                .child(select_row)
                .when(!self.extra.sizes.is_empty(), |el| {
                    el.child(
                        div()
                            .flex_shrink_0()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .child(size_summary(&self.items, &self.extra.sizes)),
                    )
                })
                .child(footer(self.tx.clone(), self.answer())),
            720.,
            &self.focus,
            on_key,
            window,
            cx,
        )
    }

    fn row(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(item) = self.items.get(index) else {
            return div().into_any_element();
        };
        h_flex()
            .id(("check-row", index))
            .h(px(CHECK_ROW_HEIGHT))
            .w_full()
            .px_2()
            .truncate()
            .child(
                Checkbox::new(("check", index))
                    .label(item.label.clone())
                    .checked(item.checked)
                    .disabled(item.disabled)
                    .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                        if let Some(row) = this.items.get_mut(index) {
                            row.checked = *checked && !row.disabled;
                        }
                        cx.notify();
                    })),
            )
            .into_any_element()
    }

    fn answer(&self) -> DialogResult {
        DialogResult::Checks(self.items.iter().map(|item| item.checked).collect())
    }

    fn set_all(&mut self, checked: bool, cx: &mut Context<Self>) {
        for item in &mut self.items {
            if !item.disabled {
                item.checked = checked;
            }
        }
        cx.notify();
    }

    fn ask_extensions(&mut self, dark: bool, cx: &mut Context<Self>) {
        let rows = extension_rows(&self.items);
        if rows.is_empty() {
            return;
        }
        let checks = cx.weak_entity();
        open_dialog(cx, dark, "Select extensions", 720., 420., move |focus| {
            ExtensionsView {
                rows,
                checks,
                focus,
            }
        });
    }
}

/// Files with one extension in the check box dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ExtensionRow {
    /// Lowercase with a dot, or empty.
    extension: String,
    count: usize,
    /// `None` is the mixed state: these rows stay as they are.
    checked: Option<bool>,
}

struct ExtensionsView {
    rows: Vec<ExtensionRow>,
    checks: WeakEntity<ChecksView>,
    focus: FocusHandle,
}

impl Render for ExtensionsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl ExtensionsView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let mut list = scroll_list("extensions-list");
        for (index, row) in self.rows.iter().enumerate() {
            let name = if row.extension.is_empty() {
                "(no extension)"
            } else {
                &row.extension
            };
            list = list.child(
                div().flex_shrink_0().px_2().py_1().child(
                    Checkbox::new(("extension", index))
                        .label(format!("{name} ({})", row.count))
                        .checked(row.checked == Some(true))
                        .indeterminate(row.checked.is_none())
                        .on_click(cx.listener(move |this, _: &bool, _, cx| {
                            if let Some(row) = this.rows.get_mut(index) {
                                row.checked = next_state(row.checked);
                            }
                            cx.notify();
                        })),
                ),
            );
        }
        let on_key = cx.listener(|this, key: &DialogKey, window, cx| match key {
            DialogKey::Accept => this.apply(window, cx),
            DialogKey::Cancel => window.remove_window(),
            DialogKey::Move(_) => {}
        });
        dialog_shell(
            "Select extensions",
            v_flex()
                .w_full()
                .min_h_0()
                .p_3()
                .gap_2()
                .child(div().flex_shrink_0().text_sm().child(
                    "Choose extension states: checked = select all, unchecked = deselect all, mixed = keep.",
                ))
                .child(list_frame(list, dark, cx).flex_1())
                .child(
                    h_flex()
                        .w_full()
                        .flex_shrink_0()
                        .justify_end()
                        .gap_2()
                        .child(
                            Button::new("extensions-cancel")
                                .icon(LucideIcon::X)
                                .label("Cancel")
                                .on_click(|_, window, _| window.remove_window()),
                        )
                        .child(dialog_parts::primary_ok_with("OK", cx.listener(
                            |this, _: &ClickEvent, window, cx| this.apply(window, cx),
                        ))),
                ),
            520.,
            &self.focus,
            on_key,
            window,
            cx,
        )
    }

    fn apply(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rows = std::mem::take(&mut self.rows);
        let _ = self.checks.update(cx, |checks, cx| {
            apply_extensions(&mut checks.items, &rows);
            cx.notify();
        });
        window.remove_window();
    }
}

/// State after a click, in the order of a three-state Qt check box.
fn next_state(checked: Option<bool>) -> Option<bool> {
    match checked {
        Some(false) => None,
        None => Some(true),
        Some(true) => Some(false),
    }
}

fn extension_of(label: &str) -> String {
    Path::new(label)
        .extension()
        .map(|ext| format!(".{}", ext.to_string_lossy().to_lowercase()))
        .unwrap_or_default()
}

/// Extensions of the listed files, the most frequent first.
fn extension_rows(items: &[CheckItem]) -> Vec<ExtensionRow> {
    let mut counts: std::collections::BTreeMap<String, (usize, usize)> = Default::default();
    for item in items {
        let entry = counts.entry(extension_of(&item.label)).or_default();
        entry.0 += 1;
        entry.1 += usize::from(item.checked);
    }
    let mut rows: Vec<ExtensionRow> = counts
        .into_iter()
        .map(|(extension, (count, checked))| ExtensionRow {
            extension,
            count,
            checked: match checked {
                0 => Some(false),
                all if all == count => Some(true),
                _ => None,
            },
        })
        .collect();
    // The map is sorted by extension, and the sort is stable.
    rows.sort_by_key(|row| std::cmp::Reverse(row.count));
    rows
}

fn apply_extensions(items: &mut [CheckItem], rows: &[ExtensionRow]) {
    for item in items.iter_mut().filter(|item| !item.disabled) {
        let extension = extension_of(&item.label);
        let state = rows
            .iter()
            .find(|row| row.extension == extension)
            .and_then(|row| row.checked);
        if let Some(checked) = state {
            item.checked = checked;
        }
    }
}

fn size_summary(items: &[CheckItem], sizes: &[i64]) -> String {
    let selected: i64 = items
        .iter()
        .zip(sizes)
        .filter(|(item, _)| item.checked)
        .map(|(_, size)| size)
        .sum();
    format!(
        "Selected: {}  ·  Total available: {}",
        harrix_rslib::file::format_byte_size(selected),
        harrix_rslib::file::format_byte_size(sizes.iter().sum())
    )
}
struct DualView {
    title: String,
    first_title: String,
    first_label: String,
    second_title: String,
    second_label: String,
    first: Vec<CheckItem>,
    second: Vec<CheckItem>,
    focus: FocusHandle,
    tx: Sender<DialogResult>,
}

impl Render for DualView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl DualView {
    fn answer(&self) -> DialogResult {
        DialogResult::Dual {
            first: self.first.iter().map(|item| item.checked).collect(),
            second: self.second.iter().map(|item| item.checked).collect(),
        }
    }

    fn items(&mut self, first: bool) -> &mut Vec<CheckItem> {
        if first {
            &mut self.first
        } else {
            &mut self.second
        }
    }

    /// A group box: title, explanation, list, Select All and Deselect All.
    fn section(&self, first: bool, dark: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let (key, title, label, items) = if first {
            ("dual-a", &self.first_title, &self.first_label, &self.first)
        } else {
            (
                "dual-b",
                &self.second_title,
                &self.second_label,
                &self.second,
            )
        };
        // Rows with their gaps, and the frame of the list. An empty list keeps one row.
        let height = items.len().max(1) as f32 * CHECK_ROW_HEIGHT + 10.;
        let mut list = scroll_list(key);
        for (index, item) in items.iter().enumerate() {
            list = list.child(
                h_flex()
                    .flex_shrink_0()
                    .h(px(CHECK_ROW_HEIGHT - 4.))
                    .px_2()
                    .truncate()
                    .child(
                        Checkbox::new(format!("{key}-{index}"))
                            .label(item.label.clone())
                            .checked(item.checked)
                            .disabled(item.disabled)
                            .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                                if let Some(row) = this.items(first).get_mut(index) {
                                    row.checked = *checked && !row.disabled;
                                }
                                cx.notify();
                            })),
                    ),
            );
        }
        let mark = |checked: bool, icon: LucideIcon, text: &'static str| {
            Button::new(SharedString::from(format!("{key}-{text}")))
                .icon(icon)
                .label(text)
                .on_click(cx.listener(move |this, _, _, cx| {
                    for item in this.items(first) {
                        item.checked = checked && !item.disabled;
                    }
                    cx.notify();
                }))
        };
        v_flex()
            .w_full()
            .flex_shrink(1.)
            .min_h_0()
            .p_2()
            .gap_1p5()
            .rounded_md()
            .border_1()
            .border_color(if dark {
                rgb(0x3A_3A_3A)
            } else {
                rgb(0xDB_DB_DB)
            })
            .child(
                div()
                    .flex_shrink_0()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title.clone()),
            )
            .child(div().flex_shrink_0().text_sm().child(label.clone()))
            .child(list_frame(list, dark, cx).h(px(height)).flex_shrink(1.))
            .child(
                h_flex()
                    .flex_shrink_0()
                    .gap_2()
                    .child(mark(true, LucideIcon::SquareCheck, "Select All"))
                    .child(mark(false, LucideIcon::Square, "Deselect All")),
            )
    }

    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let first = self.section(true, dark, cx);
        let second = self.section(false, dark, cx);
        let payload = self.answer();
        let on_key = cx.listener(|this, key: &DialogKey, window, _| match key {
            DialogKey::Accept => finish(&this.tx, this.answer(), window),
            DialogKey::Cancel => window.remove_window(),
            DialogKey::Move(_) => {}
        });

        dialog_shell(
            &self.title,
            v_flex()
                .w_full()
                .min_h_0()
                .p_3()
                .gap_2()
                .child(first)
                .child(second)
                .child(footer(self.tx.clone(), payload)),
            780.,
            &self.focus,
            on_key,
            window,
            cx,
        )
    }
}

pub fn open_choice(
    cx: &mut App,
    dark: bool,
    title: &str,
    prompt: &str,
    items: Vec<ChoiceItem>,
    then: impl FnOnce(&mut App, DialogResult) + 'static,
) {
    dialog_parts::open_list(cx, dark, title, prompt, items, 0, |cx, index| {
        then(cx, index.map_or(DialogResult::Cancel, DialogResult::Choice));
    });
}

pub fn open_yes_no(
    cx: &mut App,
    dark: bool,
    title: &str,
    message: &str,
    then: impl FnOnce(&mut App, DialogResult) + 'static,
) {
    let buttons = dialog_parts::YES_NO;
    dialog_parts::open_question(cx, dark, title, message, buttons, |cx, yes| {
        let result = if yes {
            DialogResult::Yes
        } else {
            DialogResult::No
        };
        then(cx, result);
    });
}

pub fn open_checks(
    cx: &mut App,
    dark: bool,
    title: &str,
    prompt: &str,
    items: Vec<CheckItem>,
    then: impl FnOnce(&mut App, DialogResult) + 'static,
) {
    open_checks_with(cx, dark, title, prompt, items, ChecksExtra::default(), then);
}

pub fn open_checks_with(
    cx: &mut App,
    dark: bool,
    title: &str,
    prompt: &str,
    items: Vec<CheckItem>,
    extra: ChecksExtra,
    then: impl FnOnce(&mut App, DialogResult) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    open_dialog(cx, dark, title, 1024., 640., {
        let title = title.to_string();
        let prompt = prompt.to_string();
        move |focus| ChecksView {
            title,
            prompt,
            items,
            extra,
            scroll: UniformListScrollHandle::new(),
            focus,
            tx,
        }
    });
    wait_result(cx, rx, |cx, result| {
        then(cx, result.unwrap_or(DialogResult::Cancel));
    });
}

pub fn open_dual(
    cx: &mut App,
    dark: bool,
    title: &str,
    first_title: &str,
    first_label: &str,
    first: Vec<CheckItem>,
    second_title: &str,
    second_label: &str,
    second: Vec<CheckItem>,
    then: impl FnOnce(&mut App, DialogResult) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    open_dialog(cx, dark, title, 920., 620., {
        let title = title.to_string();
        let first_title = first_title.to_string();
        let first_label = first_label.to_string();
        let second_title = second_title.to_string();
        let second_label = second_label.to_string();
        move |focus| DualView {
            title,
            first_title,
            first_label,
            second_title,
            second_label,
            first,
            second,
            focus,
            tx,
        }
    });
    wait_result(cx, rx, |cx, result| {
        then(cx, result.unwrap_or(DialogResult::Cancel));
    });
}

pub fn pick_folder(
    cx: &mut App,
    prompt: &str,
    then: impl FnOnce(&mut App, Option<PathBuf>) + 'static,
) {
    let request = PathRequest {
        title: prompt.to_string(),
        pick_folder: true,
        ..Default::default()
    };
    path_picker::ask_path(cx, request, then);
}

pub fn pick_files(cx: &mut App, prompt: &str, then: impl FnOnce(&mut App, Vec<PathBuf>) + 'static) {
    let request = PathRequest {
        title: prompt.to_string(),
        multiple: true,
        ..Default::default()
    };
    path_picker::ask_paths(cx, request, then);
}

pub fn pick_file(
    cx: &mut App,
    prompt: &str,
    then: impl FnOnce(&mut App, Option<PathBuf>) + 'static,
) {
    let request = PathRequest {
        title: prompt.to_string(),
        ..Default::default()
    };
    path_picker::ask_path(cx, request, then);
}

#[cfg(test)]
mod tests {
    use super::{apply_extensions, extension_rows, next_state, size_summary, CheckItem};

    fn items() -> Vec<CheckItem> {
        [
            ("D:/a/one.py", true),
            ("D:/a/two.PY", false),
            ("D:/a/.env", true),
            ("D:/a/note.md", false),
        ]
        .into_iter()
        .map(|(label, checked)| CheckItem {
            label: label.into(),
            checked,
            disabled: false,
        })
        .collect()
    }

    #[test]
    fn extensions_are_grouped_by_count() {
        let rows = extension_rows(&items());
        let names: Vec<_> = rows
            .iter()
            .map(|row| (row.extension.as_str(), row.count, row.checked))
            .collect();
        assert_eq!(
            names,
            [
                (".py", 2, None),
                ("", 1, Some(true)),
                (".md", 1, Some(false))
            ]
        );
    }

    #[test]
    fn mixed_extension_keeps_its_rows() {
        let mut list = items();
        let mut rows = extension_rows(&list);
        rows[2].checked = Some(true);
        apply_extensions(&mut list, &rows);
        let checked: Vec<_> = list.iter().map(|item| item.checked).collect();
        assert_eq!(checked, [true, false, true, true]);
        assert_eq!(next_state(None), Some(true));
    }

    #[test]
    fn summary_counts_checked_rows() {
        let text = size_summary(&items(), &[1024, 1, 1024, 2048]);
        assert!(text.starts_with("Selected: 2"), "{text}");
        assert!(text.contains("Total available: 4"), "{text}");
    }
}
