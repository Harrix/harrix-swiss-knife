//! Rust tray shell + GPUI windows; catalog actions run natively.
mod about_window;
mod action_hotkeys;
mod action_log;
mod ai;
mod ai_screenshot_fab;
mod android;
mod app_menu;
mod beat_saber;
mod bg_jobs;
mod caption_chrome;
mod catalog;
mod cell_edit;
mod clipboard_image;
mod commands_window;
mod config;
mod console;
mod dev;
mod dialog_chrome;
mod dialog_parts;
mod field_chrome;
mod file_drop;
mod files;
mod finance;
mod fitness;
mod fonts;
mod food;
mod gallery_window;
mod git_commit;
mod habits;
mod icons_actions;
mod icons_catalog;
mod icons_details;
mod icons_jobs;
mod icons_model;
mod icons_pinned;
mod icons_thumbs;
mod icons_window;
mod identity_menu;
mod image_actions;
mod image_decode;
mod image_picker;
mod image_table;
mod images;
mod ipc;
mod job_cancel;
mod keyboard_nav;
mod maintenance;
mod markdown;
mod name_prompt;
mod native_actions;
mod native_catalog;
mod native_prefs;
mod ocr;
mod path_picker;
mod picture_list;
mod presentation_mode;
mod python;
mod quick_launcher;
mod quick_paste;
mod rust_actions;
mod screenshot;
mod scroll_pane;
mod shortcuts_window;
mod site;
mod size_limit;
mod soft_calendar;
mod speech;
mod speech_dialog;
mod splitter;
mod system_blur;
mod table_export;
mod table_list;
mod table_result;
mod text_actions;
mod text_result;
mod toast;
mod tooltip;
mod tray_menu;
mod tray_menu_geom;
mod vscode_actions;
mod window_placement;
mod worker;

use std::collections::HashSet;
use std::time::Duration;

use about_window::open_about_window;
use anyhow::{Context, Result};
use catalog::Catalog;
use commands_window::open_commands_window;
use gallery_window::open_gallery_window;
use gpui_kit::*;
use hsk_win::{
    claim_instance, set_handler, show_tray, shutdown_tray_process, InstanceRole, Labels, TrayEvent,
};
use icons_window::open_icons_window;
use ipc::Prefs;
use parking_lot::Mutex as ParkingMutex;
use worker::{app_icon_path, find_project_root};

pub struct AppGlobals {
    catalog: Catalog,
    prefs: ParkingMutex<Prefs>,
    icon_path: std::path::PathBuf,
    project_root: std::path::PathBuf,
    window: ParkingMutex<Option<AnyWindowHandle>>,
    commands_view: ParkingMutex<Option<Entity<commands_window::CommandsView>>>,
    icons_window: ParkingMutex<Option<AnyWindowHandle>>,
    about_window: ParkingMutex<Option<AnyWindowHandle>>,
    gallery_window: ParkingMutex<Option<AnyWindowHandle>>,
    food_window: ParkingMutex<Option<AnyWindowHandle>>,
    fitness_window: ParkingMutex<Option<AnyWindowHandle>>,
    habits_window: ParkingMutex<Option<AnyWindowHandle>>,
    finance_window: ParkingMutex<Option<AnyWindowHandle>>,
    git_commit_window: ParkingMutex<Option<AnyWindowHandle>>,
    beat_saber_window: ParkingMutex<Option<AnyWindowHandle>>,
    maintenance_window: ParkingMutex<Option<AnyWindowHandle>>,
    quick_paste_window: ParkingMutex<Option<AnyWindowHandle>>,
    quick_paste_view: ParkingMutex<Option<Entity<quick_paste::QuickPasteView>>>,
    launcher_window: ParkingMutex<Option<AnyWindowHandle>>,
    pub(crate) tray_menu_window: ParkingMutex<Option<AnyWindowHandle>>,
    /// Tracker action ids that should open next in presentation mode.
    pub(crate) pending_presentation: ParkingMutex<HashSet<String>>,
}

impl AppGlobals {
    pub(crate) fn dark(&self) -> bool {
        self.prefs.lock().dark()
    }

    pub(crate) fn icon_path(&self) -> std::path::PathBuf {
        self.icon_path.clone()
    }

    pub(crate) fn project_root(&self) -> std::path::PathBuf {
        self.project_root.clone()
    }

    pub(crate) fn catalog(&self) -> Catalog {
        self.catalog.clone()
    }
}

impl Global for AppGlobals {}

fn mutex_name() -> String {
    let user = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "user".into());
    let safe: String = user
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '-'
            }
        })
        .collect();
    format!("Local\\harrix-swiss-knife-rust-tray-{safe}")
}

fn raise_opened_window(handle: AnyWindowHandle, title: &str, cx: &mut App) -> bool {
    let title = title.to_string();
    let deferred = title.clone();
    let raised = handle
        .update(cx, |_, window, cx| {
            crate::caption_chrome::raise_app_window(window, &title);
            window.defer(cx, move |window, _| {
                crate::caption_chrome::raise_app_window(window, &deferred);
            });
        })
        .is_ok();
    if raised {
        let _ = hsk_win::activate_gpui_window(&title);
    }
    raised
}

pub(crate) fn show_or_open_window(cx: &mut App) {
    let existing = cx
        .try_global::<AppGlobals>()
        .and_then(|g| Some((g.window.lock().clone()?, g.commands_view.lock().clone()?)));
    if let Some((handle, view)) = existing {
        let _ = hsk_win::show_gpui_window(commands_window::WINDOW_TITLE);
        let reshown = handle
            .update(cx, |_, window, cx| {
                let _ = view.update(cx, |this, cx| this.on_reshow(window, cx));
            })
            .is_ok();
        if reshown && raise_opened_window(handle, commands_window::WINDOW_TITLE, cx) {
            return;
        }
        if let Some(globals) = cx.try_global::<AppGlobals>() {
            *globals.window.lock() = None;
            *globals.commands_view.lock() = None;
        }
    }

    let Some(globals) = cx.try_global::<AppGlobals>() else {
        return;
    };
    let catalog = globals.catalog.clone();
    let prefs = globals.prefs.lock().clone();
    let icon_path = globals.icon_path.clone();
    let recent = native_prefs::recent_ids(&globals.project_root(), 32);
    let open = open_commands_window(catalog, prefs, recent, icon_path, cx);
    cx.spawn(async move |cx| match open.await {
        Ok((handle, view)) => {
            let _ = cx.update(|cx| {
                if let Some(globals) = cx.try_global::<AppGlobals>() {
                    *globals.window.lock() = Some(handle);
                    *globals.commands_view.lock() = Some(view.clone());
                }
                let _ = handle.update(cx, |_, window, cx| {
                    let _ = view.update(cx, |this, cx| this.on_reshow(window, cx));
                });
                let _ = raise_opened_window(handle, commands_window::WINDOW_TITLE, cx);
            });
        }
        Err(err) => {
            eprintln!("failed to open Commands window: {err:#}");
        }
    })
    .detach();
}

fn show_or_open_icons_window(cx: &mut App) {
    let existing = cx
        .try_global::<AppGlobals>()
        .and_then(|g| g.icons_window.lock().clone());
    if let Some(handle) = existing {
        let _ = hsk_win::show_gpui_window(icons_window::WINDOW_TITLE);
        let activated = handle
            .downcast::<icons_window::IconsView>()
            .and_then(|typed| {
                typed
                    .update(cx, |view, window, cx| {
                        view.on_reshow(window, cx);
                    })
                    .ok()
            })
            .is_some();
        if activated && raise_opened_window(handle, icons_window::WINDOW_TITLE, cx) {
            return;
        }
        if let Some(globals) = cx.try_global::<AppGlobals>() {
            *globals.icons_window.lock() = None;
        }
    }

    let Some(globals) = cx.try_global::<AppGlobals>() else {
        return;
    };
    let prefs = globals.prefs.lock().clone();
    let icon_path = globals.icon_path.clone();
    let open = open_icons_window(prefs.dark(), icon_path, cx);
    cx.spawn(async move |cx| match open.await {
        Ok(handle) => {
            let _ = cx.update(|cx| {
                if let Some(globals) = cx.try_global::<AppGlobals>() {
                    *globals.icons_window.lock() = Some(handle);
                }
                let _ = raise_opened_window(handle, icons_window::WINDOW_TITLE, cx);
            });
        }
        Err(err) => eprintln!("failed to open Vector Icons window: {err:#}"),
    })
    .detach();
}

pub(crate) fn show_or_open_about_window(cx: &mut App) {
    let existing = cx
        .try_global::<AppGlobals>()
        .and_then(|g| g.about_window.lock().clone());
    if let Some(handle) = existing {
        let _ = hsk_win::show_gpui_window(about_window::WINDOW_TITLE);
        hsk_win::window_vis::bind_modal_dialog(about_window::WINDOW_TITLE);
        if raise_opened_window(handle, about_window::WINDOW_TITLE, cx) {
            return;
        }
        if let Some(globals) = cx.try_global::<AppGlobals>() {
            *globals.about_window.lock() = None;
        }
    }

    let Some(globals) = cx.try_global::<AppGlobals>() else {
        return;
    };
    let prefs = globals.prefs.lock().clone();
    let icon_path = globals.icon_path.clone();
    let project_root = globals.project_root.clone();
    let open = open_about_window(prefs.dark(), icon_path, project_root, cx);
    cx.spawn(async move |cx| match open.await {
        Ok(handle) => {
            let _ = cx.update(|cx| {
                if let Some(globals) = cx.try_global::<AppGlobals>() {
                    *globals.about_window.lock() = Some(handle);
                }
                let _ = raise_opened_window(handle, about_window::WINDOW_TITLE, cx);
            });
        }
        Err(err) => eprintln!("failed to open About window: {err:#}"),
    })
    .detach();
}

fn show_or_open_gallery_window(cx: &mut App) {
    let existing = cx
        .try_global::<AppGlobals>()
        .and_then(|g| g.gallery_window.lock().clone());
    if let Some(handle) = existing {
        let _ = hsk_win::show_gpui_window(gallery_window::WINDOW_TITLE);
        if raise_opened_window(handle, gallery_window::WINDOW_TITLE, cx) {
            return;
        }
        if let Some(globals) = cx.try_global::<AppGlobals>() {
            *globals.gallery_window.lock() = None;
        }
    }

    let Some(globals) = cx.try_global::<AppGlobals>() else {
        return;
    };
    let prefs = globals.prefs.lock().clone();
    let icon_path = globals.icon_path.clone();
    let open = open_gallery_window(prefs.dark(), icon_path, cx);
    cx.spawn(async move |cx| match open.await {
        Ok(handle) => {
            let _ = cx.update(|cx| {
                if let Some(globals) = cx.try_global::<AppGlobals>() {
                    *globals.gallery_window.lock() = Some(handle);
                }
                let _ = raise_opened_window(handle, gallery_window::WINDOW_TITLE, cx);
            });
        }
        Err(err) => eprintln!("failed to open Fluent gallery: {err:#}"),
    })
    .detach();
}

fn show_or_open_food_window(cx: &mut App) {
    let existing = cx
        .try_global::<AppGlobals>()
        .and_then(|g| g.food_window.lock().clone());
    if let Some(handle) = existing {
        let _ = hsk_win::show_gpui_window(food::WINDOW_TITLE);
        // Match Python: Food is a normal app window, not always-on-top.
        let _ = hsk_win::clear_gpui_window_topmost(food::WINDOW_TITLE);
        if raise_opened_window(handle, food::WINDOW_TITLE, cx) {
            ai_screenshot_fab::sync(cx);
            return;
        }
        if let Some(globals) = cx.try_global::<AppGlobals>() {
            *globals.food_window.lock() = None;
        }
    }

    let Some(globals) = cx.try_global::<AppGlobals>() else {
        return;
    };
    let prefs = globals.prefs.lock().clone();
    let icon_path = globals.icon_path.clone();
    let project_root = globals.project_root.clone();
    let open = food::open_food_window(prefs.dark(), icon_path, project_root, cx);
    cx.spawn(async move |cx| match open.await {
        Ok(handle) => {
            let _ = cx.update(|cx| {
                if let Some(globals) = cx.try_global::<AppGlobals>() {
                    *globals.food_window.lock() = Some(handle);
                }
                let _ = raise_opened_window(handle, food::WINDOW_TITLE, cx);
            });
        }
        Err(err) => eprintln!("failed to open Food tracker: {err:#}"),
    })
    .detach();
}

fn show_or_open_fitness_window(cx: &mut App) {
    let existing = cx
        .try_global::<AppGlobals>()
        .and_then(|g| g.fitness_window.lock().clone());
    if let Some(handle) = existing {
        let _ = hsk_win::show_gpui_window(fitness::WINDOW_TITLE);
        if raise_opened_window(handle, fitness::WINDOW_TITLE, cx) {
            return;
        }
        if let Some(globals) = cx.try_global::<AppGlobals>() {
            *globals.fitness_window.lock() = None;
        }
    }

    let Some(globals) = cx.try_global::<AppGlobals>() else {
        return;
    };
    let prefs = globals.prefs.lock().clone();
    let icon_path = globals.icon_path.clone();
    let project_root = globals.project_root.clone();
    let open = fitness::open_fitness_window(prefs.dark(), icon_path, project_root, cx);
    cx.spawn(async move |cx| match open.await {
        Ok(handle) => {
            let _ = cx.update(|cx| {
                if let Some(globals) = cx.try_global::<AppGlobals>() {
                    *globals.fitness_window.lock() = Some(handle);
                }
                let _ = raise_opened_window(handle, fitness::WINDOW_TITLE, cx);
            });
        }
        Err(err) => eprintln!("failed to open Fitness tracker: {err:#}"),
    })
    .detach();
}

pub(crate) fn show_or_open_habits_window(cx: &mut App) {
    let existing = cx
        .try_global::<AppGlobals>()
        .and_then(|g| g.habits_window.lock().clone());
    if let Some(handle) = existing {
        let _ = hsk_win::show_gpui_window(habits::WINDOW_TITLE);
        if raise_opened_window(handle, habits::WINDOW_TITLE, cx) {
            return;
        }
        if let Some(globals) = cx.try_global::<AppGlobals>() {
            *globals.habits_window.lock() = None;
        }
    }

    let Some(globals) = cx.try_global::<AppGlobals>() else {
        return;
    };
    let prefs = globals.prefs.lock().clone();
    let icon_path = globals.icon_path.clone();
    let project_root = globals.project_root.clone();
    let open = habits::open_habits_window(prefs.dark(), icon_path, project_root, cx);
    cx.spawn(async move |cx| match open.await {
        Ok(handle) => {
            let _ = cx.update(|cx| {
                if let Some(globals) = cx.try_global::<AppGlobals>() {
                    *globals.habits_window.lock() = Some(handle);
                }
                let _ = raise_opened_window(handle, habits::WINDOW_TITLE, cx);
            });
        }
        Err(err) => eprintln!("failed to open Habit tracker: {err:#}"),
    })
    .detach();
}

pub(crate) fn show_or_open_git_commit_window(cx: &mut App) {
    let existing = cx
        .try_global::<AppGlobals>()
        .and_then(|g| g.git_commit_window.lock().clone());
    if let Some(handle) = existing {
        let _ = hsk_win::show_gpui_window(git_commit::WINDOW_TITLE);
        if raise_opened_window(handle, git_commit::WINDOW_TITLE, cx) {
            return;
        }
        if let Some(globals) = cx.try_global::<AppGlobals>() {
            *globals.git_commit_window.lock() = None;
        }
    }

    let Some(globals) = cx.try_global::<AppGlobals>() else {
        return;
    };
    let prefs = globals.prefs.lock().clone();
    let icon_path = globals.icon_path.clone();
    let project_root = globals.project_root.clone();
    let open = git_commit::open_git_commit_window(prefs.dark(), icon_path, project_root, cx);
    crate::bg_jobs::begin();
    cx.spawn(async move |cx| {
        match open.await {
            Ok(handle) => {
                let _ = cx.update(|cx| {
                    if let Some(globals) = cx.try_global::<AppGlobals>() {
                        *globals.git_commit_window.lock() = Some(handle);
                    }
                    let _ = raise_opened_window(handle, git_commit::WINDOW_TITLE, cx);
                });
            }
            Err(err) => eprintln!("failed to open Git commit: {err:#}"),
        }
        crate::bg_jobs::end();
    })
    .detach();
}

pub(crate) fn show_or_open_beat_saber_window(cx: &mut App) {
    let existing = cx
        .try_global::<AppGlobals>()
        .and_then(|g| g.beat_saber_window.lock().clone());
    if let Some(handle) = existing {
        let _ = hsk_win::show_gpui_window(beat_saber::WINDOW_TITLE);
        if raise_opened_window(handle, beat_saber::WINDOW_TITLE, cx) {
            return;
        }
        if let Some(globals) = cx.try_global::<AppGlobals>() {
            *globals.beat_saber_window.lock() = None;
        }
    }

    let Some(globals) = cx.try_global::<AppGlobals>() else {
        return;
    };
    let prefs = globals.prefs.lock().clone();
    let icon_path = globals.icon_path.clone();
    let project_root = globals.project_root.clone();
    let open = beat_saber::open_beat_saber_window(prefs.dark(), icon_path, project_root, cx);
    cx.spawn(async move |cx| match open.await {
        Ok(handle) => {
            let _ = cx.update(|cx| {
                if let Some(globals) = cx.try_global::<AppGlobals>() {
                    *globals.beat_saber_window.lock() = Some(handle);
                }
                let _ = raise_opened_window(handle, beat_saber::WINDOW_TITLE, cx);
            });
        }
        Err(err) => eprintln!("failed to open Beat Saber tracker: {err:#}"),
    })
    .detach();
}

pub(crate) fn show_or_open_maintenance_window(cx: &mut App) {
    let existing = cx
        .try_global::<AppGlobals>()
        .and_then(|g| g.maintenance_window.lock().clone());
    if let Some(handle) = existing {
        let _ = hsk_win::show_gpui_window(maintenance::WINDOW_TITLE);
        if raise_opened_window(handle, maintenance::WINDOW_TITLE, cx) {
            crate::console::print_note("✅ Maintenance checklist is already open");
            return;
        }
        if let Some(globals) = cx.try_global::<AppGlobals>() {
            *globals.maintenance_window.lock() = None;
        }
    }

    let Some(globals) = cx.try_global::<AppGlobals>() else {
        return;
    };
    let prefs = globals.prefs.lock().clone();
    let icon_path = globals.icon_path.clone();
    let project_root = globals.project_root.clone();
    let open = maintenance::open_maintenance_window(prefs.dark(), icon_path, project_root, cx);
    cx.spawn(async move |cx| match open.await {
        Ok(handle) => {
            let _ = cx.update(|cx| {
                if let Some(globals) = cx.try_global::<AppGlobals>() {
                    *globals.maintenance_window.lock() = Some(handle);
                }
                let _ = raise_opened_window(handle, maintenance::WINDOW_TITLE, cx);
                crate::console::print_note("✅ Maintenance checklist opened");
            });
        }
        Err(err) => eprintln!("failed to open Maintenance checklist: {err:#}"),
    })
    .detach();
}

pub(crate) fn toggle_quick_paste(cx: &mut App) {
    if hsk_win::gpui_window_visible(quick_paste::WINDOW_TITLE) {
        let _ = hsk_win::hide_gpui_window(quick_paste::WINDOW_TITLE);
        return;
    }
    let existing = cx.try_global::<AppGlobals>().and_then(|g| {
        Some((
            g.quick_paste_window.lock().clone()?,
            g.quick_paste_view.lock().clone()?,
        ))
    });
    if let Some((handle, view)) = existing {
        let _ = hsk_win::show_gpui_window(quick_paste::WINDOW_TITLE);
        let _ = hsk_win::set_gpui_window_topmost(quick_paste::WINDOW_TITLE);
        let activated = handle
            .update(cx, |_, window, cx| {
                let _ = view.update(cx, |this, cx| this.present(window, cx));
            })
            .is_ok();
        if activated && raise_opened_window(handle, quick_paste::WINDOW_TITLE, cx) {
            let _ = hsk_win::set_gpui_window_topmost(quick_paste::WINDOW_TITLE);
            return;
        }
        if let Some(globals) = cx.try_global::<AppGlobals>() {
            *globals.quick_paste_window.lock() = None;
            *globals.quick_paste_view.lock() = None;
        }
    }

    let Some(globals) = cx.try_global::<AppGlobals>() else {
        return;
    };
    let prefs = globals.prefs.lock().clone();
    let icon_path = globals.icon_path.clone();
    let project_root = globals.project_root.clone();
    let open = quick_paste::open_quick_paste_window(prefs.dark(), icon_path, project_root, cx);
    cx.spawn(async move |cx| match open.await {
        Ok((handle, view)) => {
            let _ = cx.update(|cx| {
                if let Some(globals) = cx.try_global::<AppGlobals>() {
                    *globals.quick_paste_window.lock() = Some(handle);
                    *globals.quick_paste_view.lock() = Some(view);
                }
                let _ = raise_opened_window(handle, quick_paste::WINDOW_TITLE, cx);
            });
            let _ = hsk_win::set_gpui_window_topmost(quick_paste::WINDOW_TITLE);
        }
        Err(err) => eprintln!("failed to open Quick paste: {err:#}"),
    })
    .detach();
}

fn show_or_open_finance_window(cx: &mut App) {
    let existing = cx
        .try_global::<AppGlobals>()
        .and_then(|g| g.finance_window.lock().clone());
    if let Some(handle) = existing {
        let _ = hsk_win::show_gpui_window(finance::WINDOW_TITLE);
        let _ = hsk_win::clear_gpui_window_topmost(finance::WINDOW_TITLE);
        if raise_opened_window(handle, finance::WINDOW_TITLE, cx) {
            ai_screenshot_fab::sync(cx);
            return;
        }
        if let Some(globals) = cx.try_global::<AppGlobals>() {
            *globals.finance_window.lock() = None;
        }
    }

    let Some(globals) = cx.try_global::<AppGlobals>() else {
        return;
    };
    let prefs = globals.prefs.lock().clone();
    let icon_path = globals.icon_path.clone();
    let project_root = globals.project_root.clone();
    let open = finance::open_finance_window(prefs.dark(), icon_path, project_root, cx);
    cx.spawn(async move |cx| match open.await {
        Ok(handle) => {
            let _ = cx.update(|cx| {
                if let Some(globals) = cx.try_global::<AppGlobals>() {
                    *globals.finance_window.lock() = Some(handle);
                }
                let _ = raise_opened_window(handle, finance::WINDOW_TITLE, cx);
            });
        }
        Err(err) => eprintln!("failed to open Finance tracker: {err:#}"),
    })
    .detach();
}

fn toggle_quick_launcher(cx: &mut App) {
    if hsk_win::gpui_window_visible(quick_launcher::WINDOW_TITLE) {
        let _ = hsk_win::hide_gpui_window(quick_launcher::WINDOW_TITLE);
        return;
    }

    let existing = cx
        .try_global::<AppGlobals>()
        .and_then(|g| g.launcher_window.lock().clone());
    if let Some(handle) = existing {
        let _ = hsk_win::show_gpui_window(quick_launcher::WINDOW_TITLE);
        let _ = hsk_win::set_gpui_window_topmost(quick_launcher::WINDOW_TITLE);
        if raise_opened_window(handle, quick_launcher::WINDOW_TITLE, cx) {
            let _ = hsk_win::set_gpui_window_topmost(quick_launcher::WINDOW_TITLE);
            return;
        }
        if let Some(globals) = cx.try_global::<AppGlobals>() {
            *globals.launcher_window.lock() = None;
        }
    }

    let Some(globals) = cx.try_global::<AppGlobals>() else {
        return;
    };
    let prefs = globals.prefs.lock().clone();
    let icon_path = globals.icon_path.clone();
    let project_root = globals.project_root.clone();
    let (split, _) = quick_launcher::load_markdown_choices(&project_root);
    let actions = quick_launcher::launcher_actions(globals.catalog().items, split);
    let open =
        quick_launcher::open_quick_launcher(prefs.dark(), icon_path, project_root, actions, cx);
    cx.spawn(async move |cx| match open.await {
        Ok(handle) => {
            let _ = cx.update(|cx| {
                if let Some(globals) = cx.try_global::<AppGlobals>() {
                    *globals.launcher_window.lock() = Some(handle);
                }
                let _ = raise_opened_window(handle, quick_launcher::WINDOW_TITLE, cx);
            });
            let _ = hsk_win::set_gpui_window_topmost(quick_launcher::WINDOW_TITLE);
        }
        Err(err) => eprintln!("failed to open Quick launcher: {err:#}"),
    })
    .detach();
}

/// Ask the next open of `action_id` (tracker) to start in presentation mode.
pub(crate) fn request_presentation_launch(cx: &mut App, action_id: &str) {
    if let Some(globals) = cx.try_global::<AppGlobals>() {
        globals
            .pending_presentation
            .lock()
            .insert(action_id.to_string());
    }
}

/// Consume a pending presentation launch for `action_id` (one-shot).
pub(crate) fn take_presentation_launch(cx: &App, action_id: &str) -> bool {
    let Some(globals) = cx.try_global::<AppGlobals>() else {
        return false;
    };
    globals.pending_presentation.lock().remove(action_id)
}

fn record_gui_usage(cx: &mut App, action_id: &str) {
    if let Some(globals) = cx.try_global::<AppGlobals>() {
        native_prefs::record_gui(&globals.project_root(), action_id);
    }
    // A long action ends after its click handler, so Recent is refreshed here.
    cx.defer(|cx| {
        let view = cx
            .try_global::<AppGlobals>()
            .and_then(|globals| globals.commands_view.lock().clone());
        if let Some(view) = view {
            view.update(cx, |view, cx| view.refresh_recent(cx));
        }
    });
}

fn run_native_action(cx: &mut App, action_id: &str) -> bool {
    // Native GPUI windows for apps already ported off the Python UI.
    if action_id == "OnIcons" {
        show_or_open_icons_window(cx);
        return true;
    }
    if action_id == "OnAboutDialog" {
        show_or_open_about_window(cx);
        return true;
    }
    if action_id == "OnFluentGallery" {
        show_or_open_gallery_window(cx);
        return true;
    }
    if action_id == "OnFood" {
        show_or_open_food_window(cx);
        return true;
    }
    if action_id == "OnFitness" {
        show_or_open_fitness_window(cx);
        return true;
    }
    if action_id == "OnHabits" {
        show_or_open_habits_window(cx);
        return true;
    }
    if action_id == "OnFinance" {
        show_or_open_finance_window(cx);
        return true;
    }
    if action_id == "OnGitCommit" {
        show_or_open_git_commit_window(cx);
        return true;
    }
    if action_id == "OnBeatSaber" {
        show_or_open_beat_saber_window(cx);
        return true;
    }
    if action_id == "OnSnippets" {
        toggle_quick_paste(cx);
        return true;
    }
    if action_id == "OnRunMaintenanceChecklist" {
        show_or_open_maintenance_window(cx);
        return true;
    }
    if action_id == "OnQuickLauncher" {
        toggle_quick_launcher(cx);
        return true;
    }
    if images::run(cx, action_id) {
        return true;
    }
    if markdown::run(cx, action_id) {
        return true;
    }
    if python::run(cx, action_id) {
        return true;
    }
    if rust_actions::run(cx, action_id) {
        return true;
    }
    if site::run(cx, action_id) {
        return true;
    }
    if text_actions::run(cx, action_id) {
        return true;
    }
    if vscode_actions::run(cx, action_id) {
        return true;
    }
    if action_id == "OnExit" {
        cx.quit();
        return true;
    }
    native_actions::run(cx, action_id)
}

pub(crate) fn run_action_id(cx: &mut App, action_id: &str) {
    if let Some(globals) = cx.try_global::<AppGlobals>() {
        crate::action_log::begin(&globals.project_root(), action_id);
    }
    if run_native_action(cx, action_id) {
        if crate::bg_jobs::pending() {
            let id = action_id.to_string();
            let cancelled_before = crate::bg_jobs::cancelled_count();
            cx.spawn(async move |cx| {
                crate::bg_jobs::wait_idle(cx).await;
                if crate::bg_jobs::cancelled_count() == cancelled_before {
                    let _ = cx.update(|cx| record_gui_usage(cx, &id));
                }
                crate::action_log::finish();
            })
            .detach();
        } else {
            record_gui_usage(cx, action_id);
            crate::action_log::finish();
        }
        return;
    }
    // Python parity: every catalog card still runs. Fall back to the rust_bridge
    // worker for actions that are not yet implemented natively. Python
    // `ActionBase` records usage after a completed run, so Rust does not
    // increment here (that would double-count the shared `action_usage.json`).
    let Some(globals) = cx.try_global::<AppGlobals>() else {
        eprintln!("unknown action: {action_id}");
        return;
    };
    let root = globals.project_root();
    let dark = globals.dark();
    let id = action_id.to_string();
    crate::bg_jobs::begin();
    let cancel = crate::job_cancel::Token::new();
    let toast = crate::toast::countdown(cx, &id, cancel.clone());
    cx.spawn(async move |cx| {
        let job_cancel = cancel.clone();
        let outcome = std::thread::spawn(move || {
            crate::job_cancel::install(&job_cancel);
            let outcome = worker::run_action_once(&root, &id);
            crate::job_cancel::clear();
            outcome
        })
        .join()
        .unwrap_or_else(|_| Err(anyhow::anyhow!("worker thread panicked")));
        let _ = cx.update(|cx| {
            crate::toast::close(cx, toast);
            if cancel.is_cancelled() {
                crate::bg_jobs::mark_cancelled();
                crate::toast::show(cx, "Cancelled", 1800, true);
            } else if let Err(err) = outcome {
                crate::text_result::show_text(cx, dark, "Action failed", &format!("{err:#}"));
            } else {
                crate::action_log::finish();
            }
        });
        crate::bg_jobs::end();
    })
    .detach();
}

fn main() {
    if let Err(err) = run() {
        eprintln!("hsk_tray error: {err:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let role = claim_instance(&mutex_name()).context("single instance")?;
    let InstanceRole::Primary {
        _mutex,
        activate_rx,
    } = role
    else {
        return Ok(());
    };
    std::mem::forget(_mutex);

    console::enable_utf8();
    hsk_win::ensure_app_user_model_id();
    let project_root = find_project_root()?;
    crate::action_log::prune(&crate::action_log::output_dir(&project_root));
    let catalog = native_catalog::load(&project_root);
    let prefs = native_prefs::load(&project_root);
    hsk_win::window_vis::set_app_dark_mode(prefs.dark());

    let icon = app_icon_path(&project_root);
    hsk_win::tray::set_icon_file(Some(&icon));

    let (tray_tx, tray_rx) = crossbeam_channel::unbounded::<TrayEvent>();
    set_handler(move |event| {
        let _ = tray_tx.send(event);
    });
    show_tray(Labels {
        tooltip: "Harrix Swiss Knife".into(),
    });

    let open_on_startup = prefs.show_on_startup;

    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            fonts::install_app_fonts(cx);
            // Tray process must survive overlay close; last-window quit would kill capture.
            cx.set_quit_mode(gpui_kit::QuitMode::Explicit);

            cx.set_global(AppGlobals {
                catalog: catalog.clone(),
                prefs: ParkingMutex::new(prefs),
                icon_path: icon,
                project_root: project_root.clone(),
                window: ParkingMutex::new(None),
                commands_view: ParkingMutex::new(None),
                icons_window: ParkingMutex::new(None),
                about_window: ParkingMutex::new(None),
                gallery_window: ParkingMutex::new(None),
                food_window: ParkingMutex::new(None),
                fitness_window: ParkingMutex::new(None),
                habits_window: ParkingMutex::new(None),
                finance_window: ParkingMutex::new(None),
                git_commit_window: ParkingMutex::new(None),
                beat_saber_window: ParkingMutex::new(None),
                maintenance_window: ParkingMutex::new(None),
                quick_paste_window: ParkingMutex::new(None),
                quick_paste_view: ParkingMutex::new(None),
                launcher_window: ParkingMutex::new(None),
                tray_menu_window: ParkingMutex::new(None),
                pending_presentation: ParkingMutex::new(HashSet::new()),
            });

            let hotkey_bindings: Vec<(String, String)> =
                action_hotkeys::load_action_hotkeys(&project_root)
                    .into_iter()
                    .map(|b| (b.hotkey, b.action))
                    .collect();
            if !hotkey_bindings.is_empty() {
                hsk_win::spawn_action_hotkeys(hotkey_bindings);
            }

            if open_on_startup {
                show_or_open_window(cx);
            }

            cx.spawn(async move |cx| {
                let mut menu_seen_foreground = false;
                let mut menu_visible_since = None;
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(50))
                        .await;
                    let mut open = false;
                    let mut quit = false;
                    let mut run_ids = Vec::new();
                    let mut menu_at = None;
                    while let Ok(ev) = tray_rx.try_recv() {
                        match ev {
                            TrayEvent::Open => open = true,
                            TrayEvent::Quit => quit = true,
                            TrayEvent::RunAction(id) => run_ids.push(id),
                            TrayEvent::ShowMenu { x, y } => menu_at = Some((x, y)),
                        }
                    }
                    while activate_rx.try_recv().is_ok() {
                        open = true;
                    }
                    if quit {
                        let _ = cx.update(|cx| cx.quit());
                        break;
                    }
                    for id in run_ids {
                        let _ = cx.update(|cx| run_action_id(cx, &id));
                    }
                    if let Some((x, y)) = menu_at {
                        menu_seen_foreground = false;
                        menu_visible_since = None;
                        let _ = cx.update(|cx| tray_menu::show(cx, x, y));
                    }
                    if open {
                        let _ = cx.update(show_or_open_window);
                    }
                    let _ = cx.update(|cx| {
                        tray_menu::dismiss_if_inactive(
                            cx,
                            &mut menu_seen_foreground,
                            &mut menu_visible_since,
                        );
                    });
                }
            })
            .detach();
        });

    shutdown_tray_process();
    Ok(())
}
