//! Tracker File / Commands / Help menus on the caption row, left of the tabs.
//!
//! Python moves the app `QMenuBar` onto the tab row with bold labels and a
//! vertical separator. These helpers draw the same chrome with GPUI dropdowns.

use std::path::{Path, PathBuf};

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::*;

use crate::caption_chrome::{CAPTION_COMPACT_PX, CAPTION_ROW_PX};

/// Bold File / Commands / Help strip plus the Python tab-row separator.
pub fn menu_bar(
    file: impl IntoElement,
    commands: impl IntoElement,
    help: impl IntoElement,
) -> impl IntoElement {
    div()
        .id("app-menu-bar")
        .h(px(CAPTION_ROW_PX))
        .flex()
        .items_center()
        .flex_shrink_0()
        .gap_0()
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            cx.stop_propagation();
            window.prevent_default();
        })
        .child(file)
        .child(commands)
        .child(help)
        .child(div().w(px(1.)).h(px(18.)).mx_1().bg(rgb(0xDB_DB_DB)))
}

/// Compact bold menu-bar button that opens `build`.
pub fn menu_button(
    id: &'static str,
    label: &'static str,
    build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
) -> impl IntoElement {
    div()
        .h(px(CAPTION_COMPACT_PX))
        .flex()
        .items_center()
        .font_weight(FontWeight::BOLD)
        .child(Button::new(id).ghost().label(label).dropdown_menu(build))
}

/// Menu row that runs `run` on the host view.
pub fn view_item<V: 'static>(
    label: impl Into<SharedString>,
    icon: LucideIcon,
    view: Entity<V>,
    run: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
) -> PopupMenuItem {
    PopupMenuItem::new(label)
        .icon(icon)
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
        .icon(icon)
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
    let shortcuts_title = format!("{app_name} — Keyboard shortcuts");
    menu.item(app_item(
        "Keyboard shortcuts",
        LucideIcon::Keyboard,
        move |_, cx| show_text_dialog(cx, dark, &shortcuts_title, &shortcuts),
    ))
    .item(app_item("About", LucideIcon::Info, move |_, cx| {
        show_app_about(cx, dark, app_name, about_description, &project_root);
    }))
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
    let title = title.to_string();
    let body = text.to_string();
    let bounds = Bounds::centered(None, size(px(640.), px(420.)), cx);
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::window_options(bounds),
        cx,
        move |window, cx| {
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
            cx.new(|_| TextDialog { title, body, dark })
        },
    );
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
}

impl Render for TextDialog {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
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
        gpui_kit::component::v_flex()
            .size_full()
            .bg(bg)
            .text_color(text)
            .child(crate::dialog_chrome::title_bar(self.title.clone()))
            .child(
                div()
                    .id("app-menu-text")
                    .flex_1()
                    .min_h_0()
                    .p_4()
                    .overflow_y_scroll()
                    .child(self.body.clone()),
            )
    }
}
