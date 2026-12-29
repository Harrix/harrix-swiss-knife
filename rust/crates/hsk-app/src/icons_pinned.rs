//! Manage pinned Vector Icons folders — Python `ManagePinnedFoldersDialog`.

use std::path::PathBuf;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::TitleBar;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::icons_window::IconsView;
use crate::identity_menu::{div, h_flex, v_flex};

const WINDOW_TITLE: &str = "Manage pinned folders";

struct PinnedView {
    project_root: PathBuf,
    dark: bool,
    paths: Vec<PathBuf>,
    selected: usize,
    icons: Entity<IconsView>,
}

impl PinnedView {
    fn add_folder(&mut self, cx: &mut Context<Self>) {
        let view = cx.entity();
        crate::dev::dialogs::pick_folder(cx, "Add pinned folder", move |cx, path| {
            let Some(path) = path else {
                return;
            };
            let _ =
                view.update(cx, |this, cx| {
                    let resolved = path.canonicalize().unwrap_or(path);
                    if !resolved.is_dir() {
                        return;
                    }
                    if this.paths.iter().any(|item| {
                        item.canonicalize().unwrap_or_else(|_| item.clone()) == resolved
                    }) {
                        return;
                    }
                    this.paths.push(resolved);
                    this.selected = this.paths.len().saturating_sub(1);
                    cx.notify();
                });
        });
    }

    fn remove_selected(&mut self, cx: &mut Context<Self>) {
        if self.selected >= self.paths.len() {
            return;
        }
        self.paths.remove(self.selected);
        if self.selected >= self.paths.len() {
            self.selected = self.paths.len().saturating_sub(1);
        }
        cx.notify();
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        crate::icons_catalog::save_pinned_list(&self.project_root, &self.paths);
        let _ = self.icons.update(cx, |this, cx| this.refresh(cx));
        window.remove_window();
    }
}

impl Render for PinnedView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl PinnedView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selection_bg = if self.dark {
            rgb(0x2A_3A_4C)
        } else {
            rgb(0xEA_F1_F8)
        };
        let selection_border = rgb(0x3A_78_BC);
        let muted = if self.dark {
            rgb(0xA1_A7_B3)
        } else {
            rgb(0x5C_63_70)
        };
        let mut list = v_flex()
            .id("pinned-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scrollbar()
            .gap_1()
            .p_2();
        if self.paths.is_empty() {
            list = list.child(
                div()
                    .px_2()
                    .py_1()
                    .text_sm()
                    .text_color(muted)
                    .child("No pinned folders"),
            );
        }
        for (index, path) in self.paths.iter().enumerate() {
            let selected = index == self.selected;
            let missing = !path.is_dir();
            let label = if missing {
                format!("{}  (missing)", path.display())
            } else {
                path.display().to_string()
            };
            list = list.child(
                div()
                    .id(("pinned-row", index))
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .when(selected, |el| {
                        el.bg(selection_bg)
                            .border_1()
                            .border_color(selection_border)
                    })
                    .when(!selected, |el| {
                        el.hover(|el| {
                            el.bg(if self.dark {
                                rgb(0x2A_2A_2A)
                            } else {
                                rgb(0xF3_F7_FB)
                            })
                        })
                    })
                    .text_sm()
                    .text_color(if missing {
                        muted
                    } else if self.dark {
                        rgb(0xF3_F3_F3)
                    } else {
                        rgb(0x12_2A_3A)
                    })
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected = index;
                        cx.notify();
                    })),
            );
        }
        v_flex()
            .size_full()
            .bg(crate::dialog_chrome::fill(cx))
            .child(crate::caption_chrome::caption_title_bar().child(
                crate::caption_chrome::caption_icon_title(
                    crate::caption_chrome::app_caption_icon_path(cx),
                    WINDOW_TITLE,
                    WINDOW_TITLE,
                    if self.dark {
                        rgb(0xF3_F3_F3).into()
                    } else {
                        rgb(0x12_2A_3A).into()
                    },
                    window,
                ),
            ))
            .child(
                div()
                    .px_3()
                    .py_2()
                    .text_sm()
                    .text_color(muted)
                    .child("Pinned folders appear under File → Pinned folders."),
            )
            .child(list)
            .child(
                h_flex()
                    .p_3()
                    .gap_2()
                    .child(
                        Button::new("pinned-add")
                            .icon(LucideIcon::FolderPlus)
                            .label("Add…")
                            .on_click(cx.listener(|this, _, _, cx| this.add_folder(cx))),
                    )
                    .child(
                        Button::new("pinned-remove")
                            .icon(LucideIcon::Trash)
                            .label("Remove")
                            .on_click(cx.listener(|this, _, _, cx| this.remove_selected(cx))),
                    )
                    .child(div().flex_1())
                    .child(
                        Button::new("pinned-cancel")
                            .icon(LucideIcon::X)
                            .label("Cancel")
                            .on_click(|_, window, _| window.remove_window()),
                    )
                    .child(
                        Button::new("pinned-save")
                            .icon(LucideIcon::Save)
                            .label("Save")
                            .primary()
                            .on_click(cx.listener(|this, _, window, cx| this.save(window, cx))),
                    ),
            )
    }
}

/// Open the pinned-folders editor and refresh the icons view after Save.
pub fn open_manage_pinned(
    cx: &mut App,
    dark: bool,
    project_root: PathBuf,
    icons: Entity<IconsView>,
) {
    let paths = crate::icons_catalog::pinned_list(&project_root);
    let bounds = Bounds::centered(None, size(px(640.), px(480.)), cx);
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::make_modal(crate::dialog_chrome::with_title(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitleBar::title_bar_options()),
                window_min_size: Some(size(px(480.), px(320.))),
                ..Default::default()
            },
            WINDOW_TITLE,
        )),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, cx, WINDOW_TITLE);
            Theme::change(
                if dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                },
                None,
                cx,
            );
            crate::fonts::apply_ui_font(cx);
            cx.new(|_| PinnedView {
                project_root,
                dark,
                paths,
                selected: 0,
                icons,
            })
        },
    );
}
