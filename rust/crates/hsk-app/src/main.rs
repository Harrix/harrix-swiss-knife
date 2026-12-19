//! Rust tray shell + GPUI Commands window; Python worker runs On* actions.

mod about_window;
mod caption_chrome;
mod catalog;
mod commands_window;
mod config;
mod field_chrome;
mod finance;
mod fitness;
mod fonts;
mod food;
mod gallery_window;
mod icons_model;
mod icons_thumbs;
mod icons_window;
mod ipc;
mod quick_launcher;
mod screenshot;
mod soft_calendar;
mod system_blur;
mod window_placement;
mod worker;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use about_window::open_about_window;
use anyhow::{Context, Result};
use catalog::Catalog;
use commands_window::open_commands_window;
use gallery_window::open_gallery_window;
use gpui_kit::*;
use hsk_win::{claim_instance, set_handler, show_tray, InstanceRole, Labels, TrayEvent};
use icons_window::open_icons_window;
use ipc::{Prefs, WorkerClient};
use parking_lot::Mutex as ParkingMutex;
use worker::{app_icon_path, find_project_root, spawn_worker};

pub struct AppGlobals {
    pub worker: Arc<Mutex<WorkerClient>>,
    catalog: Catalog,
    prefs: ParkingMutex<Prefs>,
    icon_path: std::path::PathBuf,
    project_root: std::path::PathBuf,
    window: ParkingMutex<Option<AnyWindowHandle>>,
    icons_window: ParkingMutex<Option<AnyWindowHandle>>,
    about_window: ParkingMutex<Option<AnyWindowHandle>>,
    gallery_window: ParkingMutex<Option<AnyWindowHandle>>,
    food_window: ParkingMutex<Option<AnyWindowHandle>>,
    fitness_window: ParkingMutex<Option<AnyWindowHandle>>,
    finance_window: ParkingMutex<Option<AnyWindowHandle>>,
    launcher_window: ParkingMutex<Option<AnyWindowHandle>>,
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

fn show_or_open_window(cx: &mut App) {
    let existing = cx
        .try_global::<AppGlobals>()
        .and_then(|g| g.window.lock().clone());
    if let Some(handle) = existing {
        let _ = hsk_win::show_gpui_window(commands_window::WINDOW_TITLE);
        let activated = handle
            .update(cx, |_, window, _| {
                window.activate_window();
            })
            .is_ok();
        if activated {
            return;
        }
        if let Some(globals) = cx.try_global::<AppGlobals>() {
            *globals.window.lock() = None;
        }
    }

    let Some(globals) = cx.try_global::<AppGlobals>() else {
        return;
    };
    let catalog = globals.catalog.clone();
    let worker = Arc::clone(&globals.worker);
    let prefs = globals.prefs.lock().clone();
    let icon_path = globals.icon_path.clone();
    let recent = {
        match worker.lock() {
            Ok(mut client) => client.list_recent(8).unwrap_or_default(),
            Err(_) => Vec::new(),
        }
    };
    let open = open_commands_window(catalog, worker, prefs, recent, icon_path, cx);
    cx.spawn(async move |cx| match open.await {
        Ok(handle) => {
            let _ = cx.update(|cx| {
                if let Some(globals) = cx.try_global::<AppGlobals>() {
                    *globals.window.lock() = Some(handle);
                }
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
            .update(cx, |_, window, _| {
                window.activate_window();
            })
            .is_ok();
        if activated {
            return;
        }
        if let Some(globals) = cx.try_global::<AppGlobals>() {
            *globals.icons_window.lock() = None;
        }
    }

    let Some(globals) = cx.try_global::<AppGlobals>() else {
        return;
    };
    let worker = Arc::clone(&globals.worker);
    let prefs = globals.prefs.lock().clone();
    let icon_path = globals.icon_path.clone();
    let open = open_icons_window(worker, prefs.dark(), icon_path, cx);
    cx.spawn(async move |cx| match open.await {
        Ok(handle) => {
            let _ = cx.update(|cx| {
                if let Some(globals) = cx.try_global::<AppGlobals>() {
                    *globals.icons_window.lock() = Some(handle);
                }
            });
        }
        Err(err) => eprintln!("failed to open Vector Icons window: {err:#}"),
    })
    .detach();
}

fn show_or_open_about_window(cx: &mut App) {
    let existing = cx
        .try_global::<AppGlobals>()
        .and_then(|g| g.about_window.lock().clone());
    if let Some(handle) = existing {
        let _ = hsk_win::show_gpui_window(about_window::WINDOW_TITLE);
        let activated = handle
            .update(cx, |_, window, _| {
                window.activate_window();
            })
            .is_ok();
        if activated {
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
        let activated = handle
            .update(cx, |_, window, _| {
                window.activate_window();
            })
            .is_ok();
        if activated {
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
    let project_root = globals.project_root.clone();
    let open = open_gallery_window(prefs.dark(), icon_path, project_root, cx);
    cx.spawn(async move |cx| match open.await {
        Ok(handle) => {
            let _ = cx.update(|cx| {
                if let Some(globals) = cx.try_global::<AppGlobals>() {
                    *globals.gallery_window.lock() = Some(handle);
                }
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
        let activated = handle
            .update(cx, |_, window, _| {
                window.activate_window();
            })
            .is_ok();
        if activated {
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
        let activated = handle
            .update(cx, |_, window, _| {
                window.activate_window();
            })
            .is_ok();
        if activated {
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
            });
        }
        Err(err) => eprintln!("failed to open Fitness tracker: {err:#}"),
    })
    .detach();
}

fn show_or_open_finance_window(cx: &mut App) {
    let existing = cx
        .try_global::<AppGlobals>()
        .and_then(|g| g.finance_window.lock().clone());
    if let Some(handle) = existing {
        let _ = hsk_win::show_gpui_window(finance::WINDOW_TITLE);
        let activated = handle
            .update(cx, |_, window, _| {
                window.activate_window();
            })
            .is_ok();
        if activated {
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
        let activated = handle
            .update(cx, |_, window, _| {
                window.activate_window();
            })
            .is_ok();
        if activated {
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
    let mut actions: Vec<_> = globals
        .catalog()
        .items
        .into_iter()
        .filter(|item| item.quick_launcher)
        .collect();
    actions.sort_by(|a, b| a.plain_title().cmp(b.plain_title()));
    let open =
        quick_launcher::open_quick_launcher(prefs.dark(), icon_path, project_root, actions, cx);
    cx.spawn(async move |cx| match open.await {
        Ok(handle) => {
            let _ = cx.update(|cx| {
                if let Some(globals) = cx.try_global::<AppGlobals>() {
                    *globals.launcher_window.lock() = Some(handle);
                }
            });
        }
        Err(err) => eprintln!("failed to open Quick launcher: {err:#}"),
    })
    .detach();
}

pub(crate) fn run_action_id(cx: &mut App, action_id: &str) {
    // Native GPUI windows for apps already ported off the Python UI.
    if action_id == "OnIcons" {
        show_or_open_icons_window(cx);
        return;
    }
    if action_id == "OnAboutDialog" {
        show_or_open_about_window(cx);
        return;
    }
    if action_id == "OnFluentGallery" {
        show_or_open_gallery_window(cx);
        return;
    }
    if action_id == "OnFood" {
        show_or_open_food_window(cx);
        return;
    }
    if action_id == "OnFitness" {
        show_or_open_fitness_window(cx);
        return;
    }
    if action_id == "OnFinance" {
        show_or_open_finance_window(cx);
        return;
    }
    if action_id == "OnQuickLauncher" {
        toggle_quick_launcher(cx);
        return;
    }
    if action_id == "OnScreenshotRegion" {
        screenshot::start_capture(
            cx,
            screenshot::CaptureRequest {
                preview: true,
                ocr_translate: false,
            },
        );
        return;
    }
    if action_id == "OnScreenshotRegionClipboard" {
        screenshot::start_capture(
            cx,
            screenshot::CaptureRequest {
                preview: false,
                ocr_translate: false,
            },
        );
        return;
    }
    if action_id == "OnScreenshotRegionTranslate" {
        screenshot::start_capture(
            cx,
            screenshot::CaptureRequest {
                preview: false,
                ocr_translate: true,
            },
        );
        return;
    }
    let Some(globals) = cx.try_global::<AppGlobals>() else {
        return;
    };
    // Keep the GPUI / tray message loop free while Python runs (dialogs, long jobs).
    let worker = Arc::clone(&globals.worker);
    let id = action_id.to_string();
    cx.spawn(async move |cx| {
        let result = cx
            .background_executor()
            .spawn(async move {
                match worker.lock() {
                    Ok(mut client) => client.run_action(&id),
                    Err(err) => Err(anyhow::anyhow!("worker lock poisoned: {err}")),
                }
            })
            .await;
        if let Err(err) = result {
            eprintln!("run_action failed: {err:#}");
        }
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

    let project_root = find_project_root()?;
    let worker_proc = spawn_worker(&project_root)?;
    let port = worker_proc.port;
    let (catalog, prefs) = {
        let mut client = WorkerClient::connect("127.0.0.1", port)?;
        client.ping()?;
        let catalog = client.list_catalog().context("list_catalog")?;
        let prefs = client.get_prefs().unwrap_or_default();
        (catalog, prefs)
    };
    let worker_client = Arc::new(Mutex::new(WorkerClient::connect("127.0.0.1", port)?));

    let icon = app_icon_path(&project_root);
    hsk_win::tray::set_icon_file(Some(&icon));
    if icon.is_file() {
        let _ = hsk_win::apply_window_icons(Some(icon.as_path()));
    }

    let (tray_tx, tray_rx) = crossbeam_channel::unbounded::<TrayEvent>();
    set_handler(move |event| {
        let _ = tray_tx.send(event);
    });
    let quit_icon = project_root.join("src/harrix_swiss_knife/assets/actions/symbol__not.svg");
    show_tray(Labels {
        tooltip: "Harrix Swiss Knife".into(),
        // Left-click opens Commands; tray menu matches Python (no synthetic Open item).
        open: String::new(),
        quit: "Exit".into(),
        quit_icon_path: if quit_icon.is_file() {
            quit_icon.to_string_lossy().into_owned()
        } else {
            String::new()
        },
        items: catalog.to_tray_menu(),
    });

    let child_killer = Arc::new(ParkingMutex::new(Some(worker_proc)));
    let child_killer_for_app = Arc::clone(&child_killer);
    let open_on_startup = prefs.show_on_startup;

    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            fonts::install_app_fonts(cx);
            // Tray process must survive overlay close; last-window quit would kill capture.
            cx.set_quit_mode(gpui_kit::QuitMode::Explicit);

            cx.set_global(AppGlobals {
                worker: Arc::clone(&worker_client),
                catalog: catalog.clone(),
                prefs: ParkingMutex::new(prefs),
                icon_path: icon,
                project_root: project_root.clone(),
                window: ParkingMutex::new(None),
                icons_window: ParkingMutex::new(None),
                about_window: ParkingMutex::new(None),
                gallery_window: ParkingMutex::new(None),
                food_window: ParkingMutex::new(None),
                fitness_window: ParkingMutex::new(None),
                finance_window: ParkingMutex::new(None),
                launcher_window: ParkingMutex::new(None),
            });

            if let Some(hotkey) = quick_launcher::quick_launcher_hotkey(&project_root) {
                hsk_win::spawn_action_hotkey(hotkey, "OnQuickLauncher".into());
            }

            if open_on_startup {
                show_or_open_window(cx);
            }

            let killer = child_killer_for_app;
            cx.spawn(async move |cx| loop {
                cx.background_executor()
                    .timer(Duration::from_millis(50))
                    .await;
                let mut open = false;
                let mut quit = false;
                let mut run_ids = Vec::new();
                while let Ok(ev) = tray_rx.try_recv() {
                    match ev {
                        TrayEvent::Open => open = true,
                        TrayEvent::Quit => quit = true,
                        TrayEvent::RunAction(id) => run_ids.push(id),
                    }
                }
                while activate_rx.try_recv().is_ok() {
                    open = true;
                }
                if quit {
                    if let Some(proc) = killer.lock().take() {
                        proc.shutdown();
                    }
                    let _ = cx.update(|cx| cx.quit());
                    break;
                }
                for id in run_ids {
                    let _ = cx.update(|cx| run_action_id(cx, &id));
                }
                if open {
                    let _ = cx.update(show_or_open_window);
                }
            })
            .detach();
        });

    if let Some(proc) = child_killer.lock().take() {
        proc.shutdown();
    }
    Ok(())
}
