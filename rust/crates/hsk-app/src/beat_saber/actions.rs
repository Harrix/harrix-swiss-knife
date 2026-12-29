//! Menu actions of the tracker: sync, save files, covers and leaderboard places.

use std::path::{Path, PathBuf};
use std::sync::mpsc::TryRecvError;
use std::time::Duration;

use crate::android::adb::{list_adb_device_states, resolve_adb};
use crate::android::backup::beat_saber_backup_root;
use crate::android::saves::{
    default_export_zip_path, export_pc_saves, export_quest_saves, import_pc_saves,
    import_quest_saves, pc_saves_dir, TransferResult,
};
use crate::android::ANDROID_SDK_SETUP_HINT;
use crate::dialog_parts::{open_message, open_question, QuestionButtons, YES_NO};
use crate::job_cancel::Token;
use crate::path_picker::{ask_path, ask_paths, PathRequest};
use gpui_kit::*;
use parking_lot::Mutex;
use std::sync::Arc;

use super::covers::{
    fetch_missing_song_covers, fetch_pack_covers, list_songs_without_covers,
    set_pack_cover_from_file, CoverProgress, CoverResult,
};
use super::dialogs::{self, answer, Decision};
use super::ingest::{
    backup_database, file_name, ingest_backup_folder, ingest_backup_zip, ingest_player_data,
    seed_official_catalog, sync_quest, SyncInfo,
};
use super::places::{self, result_row, ParsedPlace, ResultRow, Staged};
use super::BeatSaberView;

const APP: &str = "Beat Saber tracker";
/// `Yes` is the default answer, unlike in [`YES_NO`].
const YES_NO_YES: QuestionButtons = QuestionButtons {
    enter_accepts: true,
    ..YES_NO
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Device {
    Pc,
    Quest,
}

impl Device {
    fn name(self) -> &'static str {
        match self {
            Self::Pc => "PC",
            Self::Quest => "Quest",
        }
    }

    fn source(self) -> &'static str {
        match self {
            Self::Pc => "pc",
            Self::Quest => "quest",
        }
    }
}

/// Message and its details as one text.
fn with_lines(message: String, lines: &[String]) -> String {
    if lines.is_empty() {
        message
    } else {
        format!("{message}\n\n{}", lines.join("\n"))
    }
}

fn cover_extra(progress: &CoverProgress) -> Vec<String> {
    let mut extra = Vec::new();
    if progress.failed > 0 {
        extra.push(format!("failed {}", progress.failed));
    }
    if progress.unavailable > 0 {
        extra.push(format!("unavailable {}", progress.unavailable));
    }
    if !progress.detail.is_empty() {
        extra.push(progress.detail.clone());
    }
    extra
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CoverKind {
    Songs { retry_misses: bool },
    Packs,
}

fn fetch_covers(
    kind: CoverKind,
    root: &Path,
    db_path: &Path,
    cancel: &Token,
    on_progress: &(dyn Fn(&CoverProgress) + Sync),
) -> CoverResult {
    match kind {
        CoverKind::Songs { retry_misses } => {
            fetch_missing_song_covers(root, db_path, retry_misses, cancel, on_progress)
        }
        CoverKind::Packs => fetch_pack_covers(root, db_path, cancel, on_progress),
    }
}

impl BeatSaberView {
    fn message(&self, title: &str, text: &str, cx: &mut App) {
        open_message(cx, self.dark, title, text);
    }

    /// Same for a text that can be long: import logs and the table of an export.
    fn report(&self, title: &str, text: &str, cx: &mut App) {
        crate::text_result::show_report(cx, self.dark, title, text);
    }

    /// Whether a new operation may start. If not, the user sees why.
    fn is_idle(&self, cx: &mut App) -> bool {
        if self.busy {
            self.message(APP, "Another operation is already running.", cx);
        }
        !self.busy
    }

    /// Run `job` in the background under a toast, then `then` on the UI thread.
    fn run_job<T: Send + 'static>(
        &mut self,
        label: &str,
        cancellable: bool,
        cx: &mut Context<Self>,
        job: impl FnOnce(&Path, &Path) -> T + Send + 'static,
        then: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        self.busy = true;
        cx.notify();
        let (root, db_path) = (self.project_root.clone(), self.db.path.clone());
        let (cancel, toast) = if cancellable {
            crate::toast::begin_countdown(cx, label)
        } else {
            (Token::new(), crate::toast::progress(cx, label, 0, None))
        };
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&cancel);
                    let result = job(&root, &db_path);
                    crate::job_cancel::clear();
                    result
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                crate::toast::close(cx, toast);
                this.busy = false;
                then(this, result, cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// Show the new data after an import, and look for covers of new songs.
    fn after_import(&mut self, cx: &mut Context<Self>) {
        self.reload_all(cx);
        self.start_cover_fetch(cx);
    }

    /// Find the headset, then run `then` with adb and its serial number.
    fn with_quest(
        &mut self,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, PathBuf, String, &mut Context<Self>) + 'static,
    ) {
        let Some(adb) = resolve_adb() else {
            let text = format!("adb not found. {ANDROID_SDK_SETUP_HINT}");
            self.message("Quest", &text, cx);
            return;
        };
        // The first call starts the adb server, which takes a few seconds.
        cx.spawn(async move |this, cx| {
            let program = adb.clone();
            let (authorized, unauthorized, output) = cx
                .background_executor()
                .spawn(async move { list_adb_device_states(&program) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Some(serial) = authorized.into_iter().next() {
                    then(this, adb, serial, cx);
                } else if unauthorized.is_empty() {
                    let text = format!("No authorized adb devices.\n{output}");
                    this.message("Quest", text.trim(), cx);
                } else {
                    let text = "Headset unauthorized — allow USB debugging on Quest.";
                    this.message("Quest", text, cx);
                }
            });
        })
        .detach();
    }

    // ---------------------------------------------------------------- sync

    /// Fill an empty database from the catalog and the backups.
    pub(super) fn seed_from_backups(&mut self, cx: &mut Context<Self>) {
        self.run_job(
            "Seeding Beat Saber from backups…",
            false,
            cx,
            |root, db_path| {
                let seed = seed_official_catalog(root, db_path);
                let folder = beat_saber_backup_root(root);
                (
                    seed.message,
                    ingest_backup_folder(root, db_path, &folder, false),
                )
            },
            |this, (seed, imported), cx| {
                let lines: Vec<String> = imported.lines.into_iter().take(12).collect();
                let text = with_lines(format!("{seed}\n{}", imported.message), &lines);
                this.message(APP, &text, cx);
                this.after_import(cx);
            },
        );
    }

    pub(super) fn sync_from_pc(&mut self, cx: &mut Context<Self>) {
        if !self.is_idle(cx) {
            return;
        }
        let player = pc_saves_dir().join("PlayerData.dat");
        if !player.is_file() {
            let text = format!("`PlayerData.dat` not found:\n{}", player.display());
            self.message("Sync from PC", &text, cx);
            return;
        }
        self.run_job(
            "Syncing Beat Saber clears from PC…",
            false,
            cx,
            move |root, db_path| {
                let info = SyncInfo {
                    source: "pc",
                    note: "sync from PC".into(),
                    backup_path: None,
                    observed_at: None,
                };
                ingest_player_data(root, db_path, &player, &info, true)
            },
            |this, result, cx| {
                this.message("Sync from PC", &result.message, cx);
                this.after_import(cx);
            },
        );
    }

    pub(super) fn sync_from_quest(&mut self, cx: &mut Context<Self>) {
        if !self.is_idle(cx) {
            return;
        }
        self.with_quest(cx, |this, adb, serial, cx| {
            this.run_job(
                "Syncing Beat Saber clears from Quest…",
                false,
                cx,
                move |root, db_path| sync_quest(root, db_path, &adb, &serial),
                |this, result, cx| match result {
                    Ok(result) => {
                        this.message("Sync from Quest", &result.message, cx);
                        this.after_import(cx);
                    }
                    Err(detail) => {
                        let text = format!("adb pull failed.\n{detail}");
                        this.message("Sync from Quest", text.trim(), cx);
                    }
                },
            );
        });
    }

    pub(super) fn import_backups(&mut self, cx: &mut Context<Self>) {
        if !self.is_idle(cx) {
            return;
        }
        let folder = beat_saber_backup_root(&self.project_root);
        let text = format!(
            "Import all `beat-saber-*.zip` from:\n{}\n\nYes = folder, No = pick ZIP files.",
            folder.display()
        );
        let view = cx.weak_entity();
        open_question(
            cx,
            self.dark,
            "Import backups",
            &text,
            YES_NO_YES,
            move |cx, whole_folder| {
                if whole_folder {
                    let _ = view.update(cx, |this, cx| this.import_backup_folder(folder, cx));
                    return;
                }
                let request = PathRequest {
                    title: "Select Beat Saber backup ZIPs".into(),
                    start: folder,
                    multiple: true,
                    filters: &[("ZIP archives", "*.zip")],
                    ..Default::default()
                };
                ask_paths(cx, request, move |cx, files| {
                    if !files.is_empty() {
                        let _ = view.update(cx, |this, cx| this.import_backup_files(files, cx));
                    }
                });
            },
        );
    }

    fn import_backup_folder(&mut self, folder: PathBuf, cx: &mut Context<Self>) {
        self.run_job(
            "Importing Beat Saber backups…",
            false,
            cx,
            move |root, db_path| ingest_backup_folder(root, db_path, &folder, true),
            |this, result, cx| {
                let text = with_lines(result.message, &result.lines);
                this.report("Import backups", &text, cx);
                this.after_import(cx);
            },
        );
    }

    fn import_backup_files(&mut self, files: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.run_job(
            "Importing Beat Saber backup ZIPs…",
            false,
            cx,
            move |root, db_path| {
                let lines = files.iter().map(|file| {
                    let result = ingest_backup_zip(root, db_path, file, None, true);
                    format!("{}: {}", file_name(file), result.message)
                });
                lines.collect::<Vec<_>>().join("\n")
            },
            |this, text, cx| {
                this.report("Import backups", &text, cx);
                this.after_import(cx);
            },
        );
    }

    pub(super) fn refresh_catalog(&mut self, cx: &mut Context<Self>) {
        if !self.is_idle(cx) {
            return;
        }
        self.run_job(
            "Refreshing Beat Saber catalog…",
            false,
            cx,
            |root, db_path| {
                let mut lines = Vec::new();
                match super::catalog_sync::sync_catalog(root, db_path) {
                    Ok(report) => {
                        lines.push(format!(
                            "Catalog sync ({}): {}/{} songs, {} packs",
                            report.source, report.matched, report.songs, report.packs
                        ));
                        if !report.unmatched.is_empty() {
                            let names: Vec<_> = report.unmatched.into_iter().take(12).collect();
                            lines.push(format!("Unmatched: {}", names.join(", ")));
                        }
                    }
                    Err(err) => lines.push(format!("Wikipedia sync failed: {err}")),
                }
                lines.push(seed_official_catalog(root, db_path).message);
                lines.join("\n")
            },
            |this, text, cx| {
                this.message("Refresh catalog", &text, cx);
                this.after_import(cx);
            },
        );
    }

    // --------------------------------------------------------------- saves

    pub(super) fn export_saves(&mut self, device: Device, cx: &mut Context<Self>) {
        if !self.is_idle(cx) {
            return;
        }
        let zip = default_export_zip_path(&self.project_root);
        let name = device.name();
        let text = format!(
            "Backup Beat Saber saves from {name} into a ZIP?\n\
             This does not write to the game — it only copies saves out.\n\
             The tracker will also update from that backup.\n\nSave as:\n{}",
            zip.display()
        );
        let title = format!("Export from {name}");
        let view = cx.weak_entity();
        open_question(cx, self.dark, &title, &text, YES_NO, move |cx, yes| {
            if !yes {
                return;
            }
            let _ = view.update(cx, |this, cx| match device {
                Device::Pc => this.run_export(device, zip, export_pc_saves, cx),
                Device::Quest => this.with_quest(cx, move |this, adb, serial, cx| {
                    let export = move |zip: &Path| export_quest_saves(&adb, &serial, zip);
                    this.run_export(device, zip, export, cx);
                }),
            });
        });
    }

    fn run_export(
        &mut self,
        device: Device,
        zip: PathBuf,
        export: impl FnOnce(&Path) -> TransferResult + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let label = format!("Exporting Beat Saber {} saves…", device.name());
        self.run_job(
            &label,
            true,
            cx,
            move |root, db_path| {
                let result = export(&zip);
                if result.ok {
                    ingest_backup_zip(root, db_path, &zip, Some(device.source()), true);
                }
                result
            },
            move |this, result, cx| {
                let title = format!("Export from {}", device.name());
                this.report(&title, &with_lines(result.message, &result.lines), cx);
                if result.ok {
                    this.after_import(cx);
                }
            },
        );
    }

    pub(super) fn import_saves(&mut self, device: Device, cx: &mut Context<Self>) {
        if !self.is_idle(cx) {
            return;
        }
        let dark = self.dark;
        let request = PathRequest {
            title: format!("Import ZIP to {}", device.name()),
            start: beat_saber_backup_root(&self.project_root),
            filters: &[("ZIP", "*.zip")],
            ..Default::default()
        };
        let view = cx.weak_entity();
        ask_path(cx, request, move |cx, zip| {
            let Some(zip) = zip else {
                return;
            };
            let name = device.name();
            let title = format!("Import to {name}");
            let text = format!(
                "Overwrite Beat Saber saves on {name} with `{}`?\nQuit Beat Saber first.",
                file_name(&zip)
            );
            open_question(cx, dark, &title, &text, YES_NO, move |cx, yes| {
                if !yes {
                    return;
                }
                let _ = view.update(cx, |this, cx| match device {
                    Device::Pc => this.run_import(device, zip, import_pc_saves, cx),
                    Device::Quest => this.with_quest(cx, move |this, adb, serial, cx| {
                        let import = move |zip: &Path| import_quest_saves(&adb, &serial, zip);
                        this.run_import(device, zip, import, cx);
                    }),
                });
            });
        });
    }

    fn run_import(
        &mut self,
        device: Device,
        zip: PathBuf,
        import: impl FnOnce(&Path) -> TransferResult + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let label = format!("Importing Beat Saber ZIP to {}…", device.name());
        self.run_job(
            &label,
            false,
            cx,
            move |root, db_path| {
                let result = import(&zip);
                if result.ok {
                    ingest_backup_zip(root, db_path, &zip, Some(device.source()), true);
                }
                result
            },
            move |this, result, cx| {
                let title = format!("Import to {}", device.name());
                this.message(&title, &result.message, cx);
                this.after_import(cx);
            },
        );
    }

    pub(super) fn backup_db(&mut self, cx: &mut Context<Self>) {
        if !self.is_idle(cx) {
            return;
        }
        self.run_job(
            "Backing up Beat Saber database…",
            false,
            cx,
            backup_database,
            |this, result, cx| {
                let text = match result {
                    Ok(path) => format!("Copied database to:\n{}", path.display()),
                    Err(err) => format!("Could not copy the database:\n{err}"),
                };
                this.message("Backup DB", &text, cx);
            },
        );
    }

    // -------------------------------------------------------------- covers

    /// Fetch missing song covers quietly. Only the status bar shows the progress.
    pub(super) fn start_cover_fetch(&mut self, cx: &mut Context<Self>) {
        let skip = std::env::var("HSK_SKIP_COVER_FETCH").is_ok_and(|value| {
            matches!(value.trim().to_lowercase().as_str(), "1" | "true" | "yes")
        });
        if skip || self.cover_fetch.is_some() {
            return;
        }
        let cancel = Token::new();
        self.cover_fetch = Some(cancel.clone());
        let kind = CoverKind::Songs {
            retry_misses: false,
        };
        self.watch_covers(
            kind,
            cancel,
            Duration::from_secs(1),
            cx,
            |this, progress, cx| {
                let extra = cover_extra(progress);
                this.status = format!(
                    "Downloading song covers… {}/{}{}",
                    progress.cached,
                    progress.total,
                    if extra.is_empty() {
                        String::new()
                    } else {
                        format!(" ({})", extra.join(", "))
                    }
                );
                cx.notify();
            },
            |this, result, cx| {
                this.cover_fetch = None;
                if let Some(result) = result {
                    this.status = result.message;
                }
                cx.notify();
            },
        );
    }

    /// Run a cover download and report its progress every `period`.
    fn watch_covers(
        &self,
        kind: CoverKind,
        cancel: Token,
        period: Duration,
        cx: &mut Context<Self>,
        on_progress: impl Fn(&mut Self, &CoverProgress, &mut Context<Self>) + 'static,
        then: impl FnOnce(&mut Self, Option<CoverResult>, &mut Context<Self>) + 'static,
    ) {
        let (root, db_path) = (self.project_root.clone(), self.db.path.clone());
        let latest = Arc::new(Mutex::new(None::<CoverProgress>));
        let shared = latest.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        cx.background_executor()
            .spawn(async move {
                let report = |progress: &CoverProgress| *shared.lock() = Some(progress.clone());
                let _ = tx.send(fetch_covers(kind, &root, &db_path, &cancel, &report));
            })
            .detach();
        cx.spawn(async move |this, cx| {
            let mut waited = Duration::ZERO;
            let step = Duration::from_millis(100);
            let result = loop {
                cx.background_executor().timer(step).await;
                match rx.try_recv() {
                    Ok(result) => break Some(result),
                    Err(TryRecvError::Disconnected) => break None,
                    Err(TryRecvError::Empty) => {}
                }
                waited += step;
                if waited < period {
                    continue;
                }
                waited = Duration::ZERO;
                let progress = latest.lock().take();
                if let Some(progress) = progress {
                    if this
                        .update(cx, |this, cx| on_progress(this, &progress, cx))
                        .is_err()
                    {
                        return;
                    }
                }
            };
            let _ = this.update(cx, |this, cx| then(this, result, cx));
        })
        .detach();
    }

    pub(super) fn download_song_covers(&mut self, cx: &mut Context<Self>) {
        if !self.is_idle(cx) {
            return;
        }
        self.busy = true;
        if let Some(cancel) = &self.cover_fetch {
            cancel.cancel();
        }
        // The background download writes the same files, so wait until it stops.
        cx.spawn(async move |this, cx| {
            for _ in 0..150 {
                match this.update(cx, |this, _| this.cover_fetch.is_some()) {
                    Ok(true) => {}
                    Ok(false) => break,
                    Err(_) => return,
                }
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
            }
            let _ = this.update(cx, |this, cx| {
                this.download_covers(
                    CoverKind::Songs { retry_misses: true },
                    "Downloading song covers…",
                    "Download song covers",
                    cx,
                );
            });
        })
        .detach();
    }

    pub(super) fn download_album_covers(&mut self, cx: &mut Context<Self>) {
        if self.is_idle(cx) {
            self.download_covers(
                CoverKind::Packs,
                "Downloading album covers…",
                "Download album covers",
                cx,
            );
        }
    }

    fn download_covers(
        &mut self,
        kind: CoverKind,
        label: &'static str,
        title: &'static str,
        cx: &mut Context<Self>,
    ) {
        self.busy = true;
        let (cancel, toast) = crate::toast::begin_progress(cx, label, 1);
        self.watch_covers(
            kind,
            cancel,
            Duration::from_millis(200),
            cx,
            move |_, progress, cx| {
                let mut detail = progress.detail.clone();
                if progress.failed > 0 || progress.unavailable > 0 {
                    detail.push_str(&format!(
                        "  |  failed {}, unavailable {}",
                        progress.failed, progress.unavailable
                    ));
                }
                let (done, total) = (progress.work_done, progress.work_total.max(1));
                crate::toast::set_progress(cx, toast, done as u32, total as u32, &detail);
                let (shown, of) = if kind == CoverKind::Packs {
                    (done, total)
                } else {
                    (progress.cached, progress.total)
                };
                crate::toast::set_message(cx, toast, &format!("{label} {shown}/{of}"));
            },
            move |this, result, cx| {
                crate::toast::close(cx, toast);
                this.busy = false;
                this.forget_covers();
                this.reload_all(cx);
                let Some(result) = result else {
                    return;
                };
                this.status.clone_from(&result.message);
                this.message(title, &result.message, cx);
                let songs = kind != CoverKind::Packs;
                if songs && !result.cancelled && result.cached < result.total {
                    // Temporary failures are tried again without disturbing the user.
                    this.start_cover_fetch(cx);
                }
            },
        );
    }

    pub(super) fn show_missing_covers(&mut self, cx: &mut Context<Self>) {
        let missing = list_songs_without_covers(&self.db.path);
        if missing.is_empty() {
            let text = "Every official song already has a cached cover.";
            self.message("Song covers", text, cx);
            return;
        }
        let rx = dialogs::missing_covers(cx, self.dark, missing);
        cx.spawn(async move |this, cx| {
            if answer(cx, rx).await.is_some() {
                let _ = this.update(cx, |this, cx| this.download_song_covers(cx));
            }
        })
        .detach();
    }

    pub(super) fn set_album_cover(&mut self, pack: String, cx: &mut Context<Self>) {
        let request = PathRequest {
            title: format!("Set album cover — {pack}"),
            filters: &[
                ("Images", "*.png;*.jpg;*.jpeg;*.webp;*.bmp;*.avif"),
                ("All files", "*.*"),
            ],
            ..Default::default()
        };
        let view = cx.weak_entity();
        ask_path(cx, request, move |cx, path| {
            let Some(path) = path else {
                return;
            };
            let _ = view.update(cx, |this, cx| {
                match set_pack_cover_from_file(&this.db.path, &pack, &path) {
                    Ok(()) => {
                        this.status = format!("Saved album cover for {pack}");
                        this.forget_covers();
                        this.reload_albums();
                    }
                    Err(err) => this.message("Set album cover", &err, cx),
                }
                cx.notify();
            });
        });
    }

    // -------------------------------------------------------------- places

    pub(super) fn import_pc_places(&mut self, cx: &mut Context<Self>) {
        const TITLE: &str = "Import PC places";
        if !self.is_idle(cx) {
            return;
        }
        let rx = dialogs::pc_import(cx, self.dark);
        let db_path = self.db.path.clone();
        cx.spawn(async move |this, cx| {
            let Some(files) = answer(cx, rx).await else {
                return;
            };
            let staged = if files.is_empty() {
                Err("No screenshots selected.".to_string())
            } else {
                cx.background_executor()
                    .spawn(async move { places::stage_pc_files(&db_path, &files) })
                    .await
            };
            let _ = this.update(cx, |this, cx| match staged {
                Ok(staged) => this.import_places(TITLE, staged, Vec::new(), cx),
                Err(err) => this.message(TITLE, &err, cx),
            });
        })
        .detach();
    }

    pub(super) fn import_quest_places(&mut self, cx: &mut Context<Self>) {
        const TITLE: &str = "Import Quest places";
        if !self.is_idle(cx) {
            return;
        }
        self.with_quest(cx, |this, adb, serial, cx| {
            let seen = this.db.seen_place_names();
            this.run_job(
                "Importing Beat Saber Quest places…",
                false,
                cx,
                move |_, db_path| places::stage_quest_files(db_path, &adb, &serial, &seen),
                |this, staged, cx| match staged {
                    Err(err) => this.message(TITLE, &err, cx),
                    Ok(staged) if staged.is_empty() => {
                        let text = "No new Beat Saber screenshots found on Quest.";
                        this.message(TITLE, text, cx);
                    }
                    Ok(staged) => this.choose_quest_places(TITLE, staged, cx),
                },
            );
        });
    }

    pub(super) fn backup_quest_screenshots(&mut self, cx: &mut Context<Self>) {
        const TITLE: &str = "Backup Quest screenshots";
        if !self.is_idle(cx) {
            return;
        }
        self.with_quest(cx, |this, adb, serial, cx| {
            let root = this.project_root.clone();
            this.run_job(
                "Copying Quest screenshots…",
                true,
                cx,
                move |_, _| {
                    let dest = crate::android::backup::oculus_screenshots_backup_root(&root);
                    crate::android::quest::backup_quest_screenshots(&adb, &serial, &dest)
                },
                |this, result, cx| {
                    this.report(TITLE, &result.lines.join("\n"), cx);
                },
            );
        });
    }

    fn choose_quest_places(
        &mut self,
        title: &'static str,
        staged: Vec<Staged>,
        cx: &mut Context<Self>,
    ) {
        let rx = dialogs::quest_gallery(cx, self.dark, &staged);
        cx.spawn(async move |this, cx| {
            let Some(choice) = answer(cx, rx).await else {
                remove_files(&staged);
                return;
            };
            let _ = this.update(cx, |this, cx| {
                let (mut chosen, mut rows) = (Vec::new(), Vec::new());
                for (item, checked) in staged.into_iter().zip(choice.checked) {
                    if checked {
                        chosen.push(item);
                        continue;
                    }
                    if choice.reject_unselected {
                        this.db.mark_place_seen(&item.remote_name, None);
                        rows.push(result_row("Rejected", None, &item));
                    } else {
                        rows.push(result_row("Skipped", None, &item));
                    }
                    let _ = std::fs::remove_file(&item.path);
                }
                this.import_places(title, chosen, rows, cx);
            });
        })
        .detach();
    }

    /// Recognize the screenshots one by one, ask about doubtful ones and save them.
    fn import_places(
        &mut self,
        title: &'static str,
        staged: Vec<Staged>,
        mut rows: Vec<ResultRow>,
        cx: &mut Context<Self>,
    ) {
        self.busy = true;
        cx.spawn(async move |this, cx| {
            let total = staged.len();
            // One progress toast covers the whole batch, so it does not blink between screenshots.
            let batch = (total > 1).then(|| {
                cx.update(|cx| {
                    crate::toast::begin_progress(cx, "Recognizing Beat Saber places…", total as u32)
                })
            });
            for (index, item) in staged.iter().enumerate() {
                if batch
                    .as_ref()
                    .is_some_and(|(cancel, _)| cancel.is_cancelled())
                {
                    rows.push(result_row("Cancelled", None, item));
                    break;
                }
                if let Some((_, toast)) = batch {
                    cx.update(|cx| {
                        let label = format!("Recognizing Beat Saber places… {}/{total}", index + 1);
                        crate::toast::set_message(cx, toast, &label);
                        crate::toast::set_progress(
                            cx,
                            toast,
                            index as u32,
                            total as u32,
                            &item.name(),
                        );
                    });
                }
                let row =
                    Self::import_place(&this, item, batch.clone(), index + 1, total, cx).await;
                let stop = row.status == "Cancelled";
                if let Some((_, toast)) = batch {
                    cx.update(|cx| {
                        crate::toast::set_progress(
                            cx,
                            toast,
                            (index + 1) as u32,
                            total as u32,
                            &item.name(),
                        );
                    });
                }
                rows.push(row);
                if stop {
                    break;
                }
            }
            if let Some((_, toast)) = batch {
                cx.update(|cx| crate::toast::close(cx, toast));
            }
            // The rest was not processed. These are copies: the originals stay in place.
            remove_files(&staged);
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                this.reload_all(cx);
                dialogs::place_results(cx, this.dark, title, rows);
                cx.notify();
            });
        })
        .detach();
    }

    async fn import_place(
        this: &WeakEntity<Self>,
        item: &Staged,
        batch: Option<(Token, crate::toast::ToastId)>,
        screenshot_index: usize,
        screenshot_total: usize,
        cx: &mut AsyncApp,
    ) -> ResultRow {
        let cancelled = |parsed: Option<&ParsedPlace>| result_row("Cancelled", parsed, item);
        let Ok((root, db, dark)) = this.update(cx, |this, _| {
            (this.project_root.clone(), this.db.clone(), this.dark)
        }) else {
            return cancelled(None);
        };
        let (cancel, toast, own_toast) = if let Some((cancel, toast)) = batch {
            (cancel, toast, false)
        } else {
            let (cancel, toast) =
                cx.update(|cx| crate::toast::begin_http(cx, "Recognizing Beat Saber place…"));
            (cancel, toast, true)
        };
        let recognized = cx
            .background_executor()
            .spawn({
                let (root, db, item, cancel) =
                    (root.clone(), db.clone(), item.clone(), cancel.clone());
                async move {
                    crate::job_cancel::install(&cancel);
                    let place = places::recognize(&root, &item, &db.official_catalog());
                    crate::job_cancel::clear();
                    place
                }
            })
            .await;
        // A single-shot toast blocks the tracker, so it goes away before a question appears.
        // The batch progress toast stays open and is only hidden while a dialog is up.
        if own_toast {
            cx.update(|cx| crate::toast::close(cx, toast));
        }
        let (parsed, problem) = match recognized {
            Ok(place) => (Some(place), String::new()),
            Err(err) => (None, err),
        };
        if cancel.is_cancelled() {
            return cancelled(parsed.as_ref());
        }
        let duplicate = parsed.as_ref().is_some_and(|place| {
            place.confident
                && !place.level_id.is_empty()
                && place.place > 0
                && place.score > 0
                && db
                    .find_duplicate_place(
                        &place.level_id,
                        &place.characteristic,
                        place.difficulty,
                        place.place,
                        place.score,
                    )
                    .is_some()
        });
        let doubtful = places::needs_review(parsed.as_ref(), duplicate);
        let place = if doubtful {
            if !own_toast {
                cx.update(|cx| crate::toast::hide(cx, toast));
            }
            let rx = cx.update(|cx| {
                dialogs::review(
                    cx,
                    dark,
                    db.clone(),
                    item,
                    parsed.clone(),
                    problem,
                    screenshot_index,
                    screenshot_total,
                )
            });
            let decision = answer(cx, rx).await;
            if !own_toast && decision.is_some() {
                cx.update(|cx| crate::toast::reveal(cx, toast));
            }
            match decision {
                Some(Decision::Save(place)) => place,
                Some(Decision::Skip) => {
                    let _ = std::fs::remove_file(&item.path);
                    return result_row("Skipped", parsed.as_ref(), item);
                }
                Some(Decision::Reject) => {
                    db.mark_place_seen(&item.remote_name, None);
                    let _ = std::fs::remove_file(&item.path);
                    return result_row("Rejected", parsed.as_ref(), item);
                }
                None => return cancelled(parsed.as_ref()),
            }
        } else if let Some(place) = parsed {
            place
        } else {
            return cancelled(None);
        };
        let saved = cx
            .background_executor()
            .spawn({
                let (db, item, place) = (db.clone(), item.clone(), place.clone());
                async move {
                    let file = places::archive(&root, &db.path, &item.path, &place)
                        .map_err(|err| format!("Could not store screenshot as AVIF:\n{err}"))?;
                    let relpath = places::relative_path(&db.path, &file);
                    let id = db
                        .insert_place(&place, &relpath)
                        .map_err(|err| format!("Could not save the place:\n{err}"))?;
                    db.mark_place_seen(&item.remote_name, Some(id));
                    Ok::<_, String>(file)
                }
            })
            .await;
        match saved {
            Ok(file) => {
                let _ = this.update(cx, |this, cx| this.reload_all(cx));
                let mut row = result_row("Imported", Some(&place), item);
                row.cells[8] = file_name(&file);
                row
            }
            Err(err) => {
                if !own_toast {
                    cx.update(|cx| crate::toast::hide(cx, toast));
                }
                cx.update(|cx| open_message(cx, dark, "Beat Saber places", &err));
                if !own_toast {
                    cx.update(|cx| crate::toast::reveal(cx, toast));
                }
                cancelled(Some(&place))
            }
        }
    }
}

/// Delete staged copies that are still in the inbox.
fn remove_files(staged: &[Staged]) {
    for item in staged {
        let _ = std::fs::remove_file(&item.path);
    }
}
