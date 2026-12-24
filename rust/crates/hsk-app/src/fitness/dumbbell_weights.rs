//! Dumbbell weight editor for Commands → Edit dumbbell weights.

use std::collections::HashSet;
use std::sync::mpsc::Sender;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::{Theme, ThemeMode};

use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

const TEMPLATE: &str = "Dumbbell bicep curls standing";

/// One row in the dumbbell-weight editor.
#[derive(Clone, Debug)]
pub struct WeightDraft {
    pub original_name: Option<String>,
    pub name: String,
    pub calories_modifier: f64,
    pub name_local: String,
}

/// Adds, renames, and deletes produced by the editor.
pub struct WeightEditPlan {
    pub to_add: Vec<WeightDraft>,
    pub to_delete: Vec<String>,
    pub to_rename: Vec<(String, String)>,
}

/// Build add/rename/delete operations from the editor rows.
pub fn build_weight_edit_plan(
    drafts: &[WeightDraft],
    original_names: &[String],
) -> Result<WeightEditPlan, String> {
    let names: Vec<String> = drafts
        .iter()
        .map(|draft| draft.name.trim().to_string())
        .collect();
    if names.iter().any(|name| name.is_empty()) {
        return Err("Weight name cannot be empty.".into());
    }
    let folded: Vec<String> = names.iter().map(|name| name.to_lowercase()).collect();
    let unique: HashSet<&String> = folded.iter().collect();
    if unique.len() != folded.len() {
        return Err("Weight names must be unique.".into());
    }
    let to_add = drafts
        .iter()
        .filter(|draft| draft.original_name.is_none())
        .cloned()
        .collect();
    let to_rename = drafts
        .iter()
        .filter_map(|draft| {
            let original = draft.original_name.as_ref()?;
            if original.trim().eq_ignore_ascii_case(draft.name.trim()) {
                None
            } else {
                Some((original.clone(), draft.name.trim().to_string()))
            }
        })
        .collect();
    let kept: HashSet<String> = drafts
        .iter()
        .filter_map(|draft| draft.original_name.as_ref())
        .map(|name| name.trim().to_lowercase())
        .collect();
    let to_delete = original_names
        .iter()
        .filter(|name| !kept.contains(&name.trim().to_lowercase()))
        .cloned()
        .collect();
    Ok(WeightEditPlan {
        to_add,
        to_delete,
        to_rename,
    })
}

/// Open the editor. `then` receives `None` when the dialog is cancelled.
pub fn open_editor(
    cx: &mut App,
    dark: bool,
    drafts: Vec<WeightDraft>,
    used_names: HashSet<String>,
    then: impl FnOnce(&mut App, Option<Vec<WeightDraft>>) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let bounds = Bounds::centered(None, size(px(420.), px(520.)), cx);
    let used: HashSet<String> = used_names
        .into_iter()
        .map(|name| name.trim().to_lowercase())
        .collect();
    let window_title = "Edit dumbbell weights";
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::window_options(bounds, window_title),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, window_title);
            Theme::change(
                if dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                },
                Some(window),
                cx,
            );
            crate::fonts::apply_ui_font(cx);
            cx.new(|_| EditorView {
                drafts,
                used,
                selected: None,
                dark,
                tx: Some(tx),
            })
        },
    );
    cx.spawn(async move |cx| {
        let received = cx
            .background_executor()
            .spawn(async move { rx.recv() })
            .await;
        let _ = cx.update(|cx| then(cx, received.ok().flatten()));
    })
    .detach();
}

struct EditorView {
    drafts: Vec<WeightDraft>,
    used: HashSet<String>,
    selected: Option<usize>,
    dark: bool,
    tx: Option<Sender<Option<Vec<WeightDraft>>>>,
}

impl EditorView {
    fn is_used(&self, name: &str) -> bool {
        self.used.contains(&name.trim().to_lowercase())
    }

    fn finish(&mut self, drafts: Option<Vec<WeightDraft>>, window: &mut Window) {
        if let Some(tx) = self.tx.take() {
            let _ = tx.send(drafts);
        }
        window.remove_window();
    }
}

impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl EditorView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let bg = if self.dark {
            rgb(0x20_20_20)
        } else {
            rgb(0xFF_FF_FF)
        };
        let text = if self.dark {
            rgb(0xF3_F3_F3)
        } else {
            rgb(0x1A_1A_1A)
        };
        let muted = if self.dark {
            rgb(0xA0_A0_A0)
        } else {
            rgb(0x5C_63_70)
        };
        let selected = self.selected;
        let can_delete = selected.is_some_and(|index| {
            self.drafts.get(index).is_some_and(|draft| {
                !self.is_used(draft.original_name.as_deref().unwrap_or(&draft.name))
            })
        });
        let content = v_flex()
            .bg(bg)
            .text_color(text)
            .child(crate::dialog_chrome::title_bar(
                "Edit dumbbell weights",
                window,
                cx,
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap_2()
                    .child(div().text_sm().text_color(muted).child(format!(
                        "Possible dumbbell weights from '{TEMPLATE}'. OK saves the list and syncs it to other dumbbell exercises."
                    )))
                    .child(
                        div()
                            .id("dumbbell-weight-list")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scrollbar()
                            .border_1()
                            .border_color(rgb(0xDB_DB_DB))
                            .rounded_md()
                            .children(self.drafts.iter().enumerate().map(|(index, draft)| {
                                let used = self.is_used(
                                    draft.original_name.as_deref().unwrap_or(&draft.name),
                                );
                                let active = selected == Some(index);
                                let label = if used {
                                    format!("{}  · used in sets", draft.name)
                                } else {
                                    draft.name.clone()
                                };
                                div()
                                    .id(("dumbbell-weight-row", index))
                                    .px_2()
                                    .py_1()
                                    .cursor_pointer()
                                    .when(active, |el| {
                                        el.bg(if self.dark {
                                            rgb(0x2A_3F_55)
                                        } else {
                                            rgb(0xEA_F1_F8)
                                        })
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.selected = Some(index);
                                        cx.notify();
                                    }))
                                    .child(label)
                            })),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                Button::new("dumbbell-add")
                                    .icon(LucideIcon::Plus)
                                    .label("Add")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let entity = cx.entity();
                                        crate::text_result::prompt_text(
                                            cx,
                                            this.dark,
                                            "Add dumbbell weight",
                                            "",
                                            move |cx, name| {
                                                let name = name.trim().to_string();
                                                if name.is_empty() {
                                                    return;
                                                }
                                                let _ = entity.update(cx, |this, cx| {
                                                    this.drafts.push(WeightDraft {
                                                        original_name: None,
                                                        name,
                                                        calories_modifier: 1.0,
                                                        name_local: String::new(),
                                                    });
                                                    this.selected = Some(this.drafts.len() - 1);
                                                    cx.notify();
                                                });
                                            },
                                        );
                                    })),
                            )
                            .child(
                                Button::new("dumbbell-rename")
                                    .icon(LucideIcon::Pencil)
                                    .label("Rename")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let Some(index) = this.selected else {
                                            return;
                                        };
                                        let current = this
                                            .drafts
                                            .get(index)
                                            .map(|draft| draft.name.clone())
                                            .unwrap_or_default();
                                        let entity = cx.entity();
                                        crate::text_result::prompt_text(
                                            cx,
                                            this.dark,
                                            "Rename dumbbell weight",
                                            &current,
                                            move |cx, name| {
                                                let name = name.trim().to_string();
                                                if name.is_empty() {
                                                    return;
                                                }
                                                let _ = entity.update(cx, |this, cx| {
                                                    if let Some(draft) = this.drafts.get_mut(index) {
                                                        draft.name = name;
                                                    }
                                                    cx.notify();
                                                });
                                            },
                                        );
                                    })),
                            )
                            .child(
                                Button::new("dumbbell-delete")
                                    .icon(LucideIcon::Trash)
                                    .label("Delete")
                                    .when(!can_delete, |el| el.opacity(0.5))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let Some(index) = this.selected else {
                                            return;
                                        };
                                        let Some(draft) = this.drafts.get(index) else {
                                            return;
                                        };
                                        let used_name = draft
                                            .original_name
                                            .as_deref()
                                            .unwrap_or(&draft.name)
                                            .to_string();
                                        if this.is_used(&used_name) {
                                            crate::app_menu::show_text_dialog(
                                                cx,
                                                this.dark,
                                                "Cannot delete weight",
                                                &format!(
                                                    "'{used_name}' is used in at least one set and cannot be deleted."
                                                ),
                                            );
                                            return;
                                        }
                                        this.drafts.remove(index);
                                        this.selected = if this.drafts.is_empty() {
                                            None
                                        } else {
                                            Some(index.min(this.drafts.len() - 1))
                                        };
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        h_flex()
                            .justify_end()
                            .gap_2()
                            .child(
                                Button::new("dumbbell-cancel")
                                    .icon(LucideIcon::X)
                                    .label("Cancel")
                                    .on_click(cx.listener(|this, _, window, _| {
                                        this.finish(None, window);
                                    })),
                            )
                            .child(
                                Button::new("dumbbell-ok")
                                    .primary()
                                    .icon(LucideIcon::CircleCheck)
                                    .label("OK")
                                    .on_click(cx.listener(|this, _, window, _| {
                                        this.finish(Some(this.drafts.clone()), window);
                                    })),
                            ),
                    ),
            );
        crate::dialog_chrome::fit_height(content, 520., window, cx)
    }
}
