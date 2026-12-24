//! App menus on the caption row, before the theme toggle and window buttons.
//!
//! The left side keeps the icon, title, and tabs. These helpers draw the menu
//! strip on the right with GPUI popovers, regular-weight labels, hover
//! switching, and Lucide colors from the Python menu.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::component::popover::Popover;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::caption_chrome::{CAPTION_COMPACT_PX, CAPTION_ROW_PX};
use crate::identity_menu::{div, h_flex, v_flex};

thread_local! {
    static MENU_DARK: Cell<bool> = const { Cell::new(false) };
}

type MenuBuilder = Rc<dyn Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu>;

/// One top-level File / Commands / Help trigger.
pub struct AppMenuButton {
    id: &'static str,
    label: &'static str,
    build: MenuBuilder,
}

#[derive(Default)]
struct AppMenuBarState {
    open: Option<&'static str>,
}

#[derive(Default)]
struct DropdownMenuState {
    menu: Option<Entity<PopupMenu>>,
}

/// File / Commands / Help strip on the caption row.
pub fn menu_bar(
    file: AppMenuButton,
    commands: AppMenuButton,
    help: AppMenuButton,
) -> impl IntoElement {
    menu_bar_items(vec![file, commands, help])
}

/// Caption menu strip for any number of top-level menus.
pub fn menu_bar_items(items: Vec<AppMenuButton>) -> impl IntoElement {
    AppMenuBar { items }
}

/// Compact menu-bar button that opens `build`.
pub fn menu_button(
    id: &'static str,
    label: &'static str,
    build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
) -> AppMenuButton {
    AppMenuButton {
        id,
        label,
        build: Rc::new(build),
    }
}

/// Remember the current theme so dropdown and context menus use the same ink.
pub fn set_menu_dark(dark: bool) {
    MENU_DARK.set(dark);
}

/// Colored Lucide icon matching Python `lucide_color_for`.
pub fn menu_icon(icon: LucideIcon) -> Icon {
    Icon::new(icon).text_color(lucide_menu_color(icon))
}

/// Neutral Lucide icon matching Python `neutral_lucide_color`.
pub fn menu_icon_neutral(icon: LucideIcon) -> Icon {
    let dark = MENU_DARK.get();
    let hex = if dark { 0xE8_EA_ED } else { 0x12_2A_3A };
    Icon::new(icon).text_color(rgb(hex))
}

/// Menu row that runs `run` on the host view.
pub fn view_item<V: 'static>(
    label: impl Into<SharedString>,
    icon: LucideIcon,
    view: Entity<V>,
    run: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
) -> PopupMenuItem {
    PopupMenuItem::new(label)
        .icon(menu_icon(icon))
        .on_click(move |_, window, cx| {
            let _ = view.update(cx, |this, cx| run(this, window, cx));
        })
}

/// Menu row with the neutral Beat Saber Sync/Saves icon color.
pub fn view_item_neutral<V: 'static>(
    label: impl Into<SharedString>,
    icon: LucideIcon,
    view: Entity<V>,
    run: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
) -> PopupMenuItem {
    PopupMenuItem::new(label)
        .icon(menu_icon_neutral(icon))
        .on_click(move |_, window, cx| {
            let _ = view.update(cx, |this, cx| run(this, window, cx));
        })
}

/// App-level menu row that does not need the host view.
pub fn app_item(
    label: impl Into<SharedString>,
    icon: LucideIcon,
    run: impl Fn(&mut Window, &mut App) + 'static,
) -> PopupMenuItem {
    PopupMenuItem::new(label)
        .icon(menu_icon(icon))
        .on_click(move |_, window, cx| run(window, cx))
}

/// Shared File menu: optional extra rows, then database, settings, and Exit.
pub fn file_menu(
    menu: PopupMenu,
    extra: Vec<PopupMenuItem>,
    db_path: Option<PathBuf>,
    settings_app_id: &'static str,
    settings_title: &'static str,
    project_root: PathBuf,
    dark: bool,
    hide: impl Fn(&mut App) + 'static,
) -> PopupMenu {
    let mut menu = menu;
    for item in extra {
        menu = menu.item(item);
    }
    menu.item(app_item(
        "Show database in folder",
        LucideIcon::FolderOpen,
        move |_, cx| reveal_database(db_path.clone(), dark, cx),
    ))
    .item(app_item("Settings", LucideIcon::Settings, {
        let project_root = project_root.clone();
        move |_, cx| {
            crate::dev::settings::open_for_app(
                cx,
                project_root.clone(),
                dark,
                settings_app_id,
                settings_title,
            );
        }
    }))
    .item(app_item("Exit", LucideIcon::LogOut, move |_, cx| hide(cx)))
}

/// Shared Help menu: keyboard shortcuts, then About.
pub fn help_menu(
    menu: PopupMenu,
    app_name: &'static str,
    about_description: &'static str,
    shortcuts: String,
    project_root: PathBuf,
    dark: bool,
) -> PopupMenu {
    menu.item(app_item(
        "Keyboard shortcuts",
        LucideIcon::Keyboard,
        move |_, cx| show_shortcuts_help(cx, dark, app_name, &shortcuts),
    ))
    .item(app_item("About", LucideIcon::Info, move |_, cx| {
        show_app_about(cx, dark, app_name, about_description, &project_root);
    }))
}

/// Show the shared keyboard-shortcuts window. Python keeps this non-modal.
pub fn show_shortcuts_help(cx: &mut App, dark: bool, app_name: &str, shortcuts: &str) {
    show_text_window(
        cx,
        dark,
        &format!("{app_name} — Keyboard shortcuts"),
        shortcuts,
        false,
        true,
        false,
    );
}

/// True when `event` is bare F1 (Help).
pub fn is_f1_key(event: &KeystrokeEvent) -> bool {
    event.keystroke.key.as_str() == "f1" && !event.keystroke.modifiers.modified()
}

/// Bind F1 in this window to the shortcuts dialog. Keep the subscription on the view.
pub fn bind_f1_shortcuts<T: 'static>(
    cx: &mut Context<T>,
    window: &Window,
    app_name: &'static str,
    shortcuts: String,
    dark: impl Fn(&T) -> bool + 'static,
) -> Subscription {
    let handle = window.window_handle();
    cx.observe_keystrokes(move |this, event, window, cx| {
        if window.window_handle() != handle || !is_f1_key(event) {
            return;
        }
        show_shortcuts_help(cx, dark(this), app_name, &shortcuts);
    })
}

/// Shared tracker shortcuts plus any app-specific rows.
pub fn tracker_shortcuts(extra: &[(&str, &str, &str)]) -> String {
    let mut lines = vec![
        "Tables\tCtrl+C\tCopy selected table cells to the clipboard".to_string(),
        "Forms\tEnter\tActivate Add when an add control is focused".to_string(),
        "Help\tF1\tShow this keyboard shortcuts help".to_string(),
    ];
    for (category, keys, action) in extra {
        lines.push(format!("{category}\t{keys}\t{action}"));
    }
    lines.join("\n")
}

/// Open Explorer with the SQLite file selected.
pub fn reveal_database(path: Option<PathBuf>, dark: bool, cx: &mut App) {
    let Some(path) = path else {
        show_text_dialog(cx, dark, "Database", "Database path is not available.");
        return;
    };
    if !path.is_file() {
        show_text_dialog(
            cx,
            dark,
            "Database",
            &format!("Database file was not found:\n{}", path.display()),
        );
        return;
    }
    if let Err(err) = crate::icons_catalog::reveal(&path) {
        show_text_dialog(cx, dark, "Database", &err.to_string());
    }
}

/// Fixed dialog with selectable text. Does not copy to the clipboard.
pub fn show_text_dialog(cx: &mut App, dark: bool, title: &str, text: &str) {
    crate::console::print_text(text);
    let copy = title == "About";
    show_text_window(cx, dark, title, text, true, false, copy);
}

fn show_text_window(
    cx: &mut App,
    dark: bool,
    title: &str,
    text: &str,
    modal: bool,
    close_only: bool,
    copy: bool,
) {
    let title = title.to_string();
    let body = text.to_string();
    let bounds = Bounds::centered(None, size(px(640.), px(240.)), cx);
    let window_title = title.clone();
    let options = if modal {
        crate::dialog_chrome::window_options(bounds, window_title.clone())
    } else {
        crate::dialog_chrome::nonmodal_window_options(bounds, window_title.clone())
    };
    let _ = gpui_kit::open_window(options, cx, move |window, cx| {
        crate::dialog_chrome::apply_taskbar_chrome(window, &window_title);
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
        cx.new(|_| TextDialog {
            title,
            body,
            dark,
            close_only,
            copy,
        })
    });
}

/// Tracker About text matching Python `AppWindowMixin.on_about`.
pub fn show_app_about(
    cx: &mut App,
    dark: bool,
    app_name: &str,
    description: &str,
    project_root: &Path,
) {
    let version = crate::about_window::version_from_pyproject(project_root);
    let mut lines = vec![
        app_name.to_string(),
        String::new(),
        format!("Version: {version}"),
        String::new(),
    ];
    if !description.is_empty() {
        lines.push(description.to_string());
        lines.push(String::new());
    }
    lines.extend([
        "Part of Harrix Swiss Knife.".into(),
        String::new(),
        "Author: Anton Sergienko (Harrix)".into(),
        "License: MIT License".into(),
        "GitHub: https://github.com/harrix/harrix-swiss-knife".into(),
    ]);
    show_text_dialog(cx, dark, "About", &lines.join("\n"));
}

struct TextDialog {
    title: String,
    body: String,
    dark: bool,
    close_only: bool,
    copy: bool,
}

impl Render for TextDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl TextDialog {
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
        let content = v_flex()
            .bg(bg)
            .text_color(text)
            .child(crate::dialog_chrome::title_bar(
                self.title.clone(),
                window,
                cx,
            ))
            .child(
                div()
                    .id("app-menu-text")
                    .flex_1()
                    .min_h_0()
                    .p_4()
                    .overflow_y_scrollbar()
                    .child(self.body.clone()),
            )
            .child(self.footer());
        crate::dialog_chrome::fit_height(content, 560., window, cx)
    }

    fn footer(&self) -> impl IntoElement {
        let copy_text = self.body.clone();
        h_flex()
            .flex_shrink_0()
            .gap_2()
            .p_3()
            .justify_end()
            .when(self.copy, |row| {
                row.child(
                    Button::new("text-dialog-copy")
                        .icon(LucideIcon::ClipboardCopy)
                        .label("Copy")
                        .tooltip("Copy")
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(copy_text.clone()));
                        }),
                )
            })
            .child(if self.close_only {
                Button::new("text-dialog-close")
                    .icon(LucideIcon::X)
                    .label("Close")
                    .tooltip("Close")
                    .on_click(|_, window, _| window.remove_window())
            } else {
                Button::new("text-dialog-ok")
                    .primary()
                    .icon(LucideIcon::CircleCheck)
                    .label("OK")
                    .tooltip("OK")
                    .on_click(|_, window, _| window.remove_window())
            })
    }
}

#[derive(IntoElement)]
struct AppMenuBar {
    items: Vec<AppMenuButton>,
}

impl RenderOnce for AppMenuBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        set_menu_dark(Theme::global(cx).is_dark());
        let bar_state =
            window.use_keyed_state("app-menu-bar", cx, |_, _| AppMenuBarState::default());
        let open = bar_state.read(cx).open;
        let mut bar = div()
            .id("app-menu-bar")
            .h(px(CAPTION_ROW_PX))
            .flex()
            .items_center()
            .flex_shrink_0()
            .gap_0()
            .font_weight(FontWeight::NORMAL)
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                cx.stop_propagation();
                window.prevent_default();
            });
        for item in self.items {
            let is_open = open == Some(item.id);
            bar = bar.child(render_menu_button(
                item,
                is_open,
                bar_state.clone(),
                window,
                cx,
            ));
        }
        bar
    }
}

fn render_menu_button(
    button: AppMenuButton,
    open: bool,
    bar_state: Entity<AppMenuBarState>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let id = button.id;
    let menu_state = window.use_keyed_state(id, cx, |_, _| DropdownMenuState::default());
    if !open {
        menu_state.update(cx, |state, _| {
            state.menu = None;
        });
    }
    let builder = button.build.clone();
    let hover_state = bar_state.clone();
    let change_state = bar_state;
    div()
        .id(SharedString::from(format!("{id}-hover")))
        .h(px(CAPTION_COMPACT_PX))
        .flex()
        .items_center()
        .font_weight(FontWeight::NORMAL)
        .on_hover(move |hovered, window, cx| {
            if !*hovered {
                return;
            }
            let switched = hover_state.update(cx, |state, cx| {
                if state.open.is_some() && state.open != Some(id) {
                    state.open = Some(id);
                    cx.notify();
                    true
                } else {
                    false
                }
            });
            if switched {
                window.refresh();
            }
        })
        .child(
            Popover::new(SharedString::from(format!("popover:{id}")))
                .anchor(Anchor::TopLeft)
                .appearance(false)
                .overlay_closable(false)
                .open(open)
                .on_open_change(move |is_open, window, cx| {
                    change_state.update(cx, |state, cx| {
                        if *is_open {
                            state.open = Some(id);
                        } else if state.open == Some(id) {
                            state.open = None;
                        }
                        cx.notify();
                    });
                    window.refresh();
                })
                .trigger(
                    Button::new(id)
                        .ghost()
                        .label(button.label)
                        .font_weight(FontWeight::NORMAL)
                        .child(
                            Icon::new(LucideIcon::ChevronDown)
                                .with_size(px(10.))
                                .text_color(rgb(if Theme::global(cx).is_dark() {
                                    0xC8_CD_D6
                                } else {
                                    0x40_46_54
                                })),
                        )
                        // Win11 QMenuBar::item:selected plate while the menu is open.
                        .when(open, |btn| {
                            btn.bg(rgb(if Theme::global(cx).is_dark() {
                                0x3A_3A_3A
                            } else {
                                0xE5_E5_E5
                            }))
                        }),
                )
                .content(move |_, window, cx| {
                    let menu = match menu_state.read(cx).menu.clone() {
                        Some(menu) => menu,
                        None => {
                            let builder = builder.clone();
                            let menu = PopupMenu::build(window, cx, move |menu, window, cx| {
                                builder(menu, window, cx)
                            });
                            menu_state.update(cx, |state, _| {
                                state.menu = Some(menu.clone());
                            });
                            menu.focus_handle(cx).focus(window, cx);

                            let popover_state = cx.entity().downgrade();
                            window
                                .subscribe(&menu, cx, {
                                    let menu_state = menu_state.downgrade();
                                    move |_, _: &DismissEvent, window, cx| {
                                        if let Some(popover_state) = popover_state.upgrade() {
                                            popover_state.update(cx, |state, cx| {
                                                state.dismiss(window, cx);
                                            });
                                        }
                                        _ = menu_state.update(cx, |state, _| {
                                            state.menu = None;
                                        });
                                    }
                                })
                                .detach();

                            menu
                        }
                    };
                    div()
                        .font_weight(FontWeight::NORMAL)
                        .child(menu)
                        .into_any_element()
                }),
        )
}

fn lucide_menu_color(icon: LucideIcon) -> Hsla {
    let path = icon.path();
    let name = path
        .as_ref()
        .trim_start_matches("icons/")
        .trim_end_matches(".svg");
    let dark = MENU_DARK.get();
    let hex = match name {
        "archive-restore" | "check" | "circle-check" | "download" | "plus" | "save"
        | "square-check" | "arrow-up-from-line" | "upload" => 0x4C_AF_50,
        "ban" | "circle-x" | "trash" | "x" => 0xCC_58_4C,
        "info" | "link" | "search" | "settings" | "sparkles" => 0x3A_78_BC,
        "clipboard-copy" | "clipboard-list" | "clipboard-paste" | "copy" => 0x79_B1_D1,
        "refresh-cw" | "rotate-ccw" | "rotate-cw" | "undo-2" | "broom" | "eraser" => {
            if dark {
                0x79_B1_D1
            } else {
                0x03_83_87
            }
        }
        "edit" | "pencil" | "scissors" | "square-pen" => 0xFF_A0_00,
        "alert-triangle" | "star" | "trophy" => 0xEE_C6_46,
        "coffee" | "cup-soda" | "cooking-pot" | "salad" => 0x2A_56_87,
        _ if dark => 0xE8_EA_ED,
        _ => 0x12_2A_3A,
    };
    rgb(hex).into()
}
