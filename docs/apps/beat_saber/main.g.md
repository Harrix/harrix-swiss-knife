---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `main.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `MainWindow`](#%EF%B8%8F-class-mainwindow)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `closeEvent`](#%EF%B8%8F-method-closeevent)
  - [⚙️ Method `nativeEvent`](#%EF%B8%8F-method-nativeevent)
  - [⚙️ Method `on_settings`](#%EF%B8%8F-method-on_settings)
- [🏛️ Class `SongCompareCoverDelegate`](#%EF%B8%8F-class-songcomparecoverdelegate)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-1)
  - [⚙️ Method `paint`](#%EF%B8%8F-method-paint)
- [🏛️ Class `SongMergeProxyModel`](#%EF%B8%8F-class-songmergeproxymodel)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-2)
  - [⚙️ Method `data`](#%EF%B8%8F-method-data)
  - [⚙️ Method `set_song_column`](#%EF%B8%8F-method-set_song_column)
- [🔧 Function `main`](#-function-main)

</details>

## 🏛️ Class `MainWindow`

```python
class MainWindow(AppWindowMixin, QMainWindow, Ui_MainWindow)
```

Track official Beat Saber clears across PC and Quest.

<details>
<summary>Code:</summary>

```python
class MainWindow(AppWindowMixin, QMainWindow, Ui_MainWindow):

    about_app_name = "Beat Saber tracker"
    about_description = "Compare PC/Quest ranks, find missing difficulties, and backup local saves."
    settings_app_id = "beat_saber"

    def __init__(self, *, hide_on_close: bool = False, presentation_mode: bool = False) -> None:
        """Build the window, open SQLite, and seed from backups when empty."""
        super().__init__()
        self.presentation_mode = presentation_mode
        self._busy_operation = False
        self._cover_future: Future[covers.CoverFetchResult] | None = None
        self._cover_pool = ThreadPoolExecutor(max_workers=1)
        self._cover_cancel = threading.Event()
        self._cover_total = 0
        self._cover_last_progress: covers.CoverFetchProgress | None = None
        self._scores_proxy: SongMergeProxyModel | None = None
        self._scores_cover_delegate: SongCompareCoverDelegate | None = None
        self._scores_default_delegate: QStyledItemDelegate | None = None
        self._song_cover_cache: dict[tuple[str, int], QPixmap] = {}
        self._scores_search_timer = QTimer(self)
        self._scores_search_timer.setSingleShot(True)
        self._scores_search_timer.setInterval(_SCORES_SEARCH_DEBOUNCE_MS)
        self._charts_panel: BeatSaberChartsPanel | None = None
        self._scores_splitter: QSplitter | None = None
        self._places_preview: PlacesScreenshotPreview | None = None
        self._scores_mode_pivot: FluentPivot | None = None
        self._apply_fluent_window_chrome()
        self.setupUi(self)
        ensure_beat_saber_clear_goal_require_screenshot_setting()
        self._app_config: dict[str, Any] = h.dev.config_load(get_config_path_str())
        self.db_manager: database_manager.DatabaseManager | None = None
        self._setup_ui()
        self._finish_fluent_window_chrome()
        apply_window_icon(self)
        self._init_hide_on_close(hide_on_close=hide_on_close)
        self._init_database()
        self._apply_new_clear_sync_window()
        self._maybe_seed_from_backups()
        self._ensure_official_catalog()
        self._refresh_all_views()
        self._start_cover_fetch()

    def closeEvent(self, event) -> None:  # noqa: ANN001, N802
        """Shut down the cover fetch pool when the window closes."""
        self._cancel_cover_fetch()
        with contextlib.suppress(Exception):
            self._cover_pool.shutdown(wait=False, cancel_futures=True)
        super().closeEvent(event)

    def nativeEvent(self, event_type, message) -> tuple[bool, int]:  # noqa: ANN001, N802
        """Drag, resize, and size the client area for the custom caption bar."""
        handled = try_handle_win11_caption_native_event(self, event_type, message)
        if handled is not None:
            return handled
        return cast("tuple[bool, int]", super().nativeEvent(event_type, message))

    def on_settings(self) -> None:
        """Open settings, then reload clear-goal coloring from `config.json`."""
        ensure_beat_saber_new_clear_sync_window_setting()
        ensure_beat_saber_clear_goal_require_screenshot_setting()
        super().on_settings()
        self._app_config = h.dev.config_load(get_config_path_str())
        self._apply_new_clear_sync_window()
        self._refresh_all_views()

    def _apply_menu_action_icons(self) -> None:
        """Attach Lucide icons to Sync and Saves menu actions."""
        menu_icon_color = neutral_lucide_color()
        for attr_name, icon_name in _MENU_ACTION_ICONS:
            action = getattr(self, attr_name, None)
            if isinstance(action, QAction):
                apply_lucide_action_icon(action, icon_name, color=menu_icon_color)
        for menu_name in ("menuSync", "menuSaves", "menuFile", "menuHelp"):
            menu = getattr(self, menu_name, None)
            if isinstance(menu, QMenu):
                apply_menu_icon_size(menu)

    def _apply_new_clear_sync_window(self) -> None:
        """Apply the New-badge sync window from `config.json` to the database."""
        if self.db_manager is None:
            return
        self.db_manager.new_clear_sync_window = get_beat_saber_new_clear_sync_window(self._app_config)

    def _apply_scores_song_cover_chrome(self, *, mode: str, song_column: int) -> None:
        """Use a spanning cover delegate in Compare/Missing; keep compact icons elsewhere."""
        table = self.tableView_scores
        if self._scores_default_delegate is None:
            self._scores_default_delegate = QStyledItemDelegate(table)
        for column in (0, 1):
            table.setItemDelegateForColumn(column, self._scores_default_delegate)
        if mode in {"compare", "missing"}:
            table.setIconSize(QSize(_SCORE_COVER_COMPARE_SLOT, _SCORE_COVER_COMPARE_SLOT))
            if self._scores_cover_delegate is None:
                self._scores_cover_delegate = SongCompareCoverDelegate(
                    table,
                    cover_size=_SCORE_COVER_COMPARE,
                    level_role=_ROLE_LEVEL_ID,
                )
            table.setItemDelegateForColumn(song_column, self._scores_cover_delegate)
            return
        table.setIconSize(QSize(_SCORE_COVER_SLOT, _SCORE_COVER_SLOT))

    def _cancel_cover_fetch(self) -> None:
        """Request cancellation of the active background cover fetch."""
        self._cover_cancel.set()
        future = self._cover_future
        if future is not None and not future.done():
            future.cancel()

    def _clear_goal(self) -> str:
        """Return the configured clear goal for coloring and Missing mode."""
        return clear_goal_from_config(self._app_config)

    def _ensure_idle(self) -> bool:
        """Return `True` when no long sync/export/import is already running."""
        if not self._busy_operation:
            return True
        message_box.warning(self, "Beat Saber tracker", "Another operation is already running.")
        return False

    def _ensure_official_catalog(self) -> None:
        """Upsert bundled official songs so new pack tracks appear without a manual refresh."""
        if self.db_manager is None or self.presentation_mode:
            return
        with contextlib.suppress(Exception):
            seed_official_catalog(self.db_manager.db_path)

    def _host_header_on_current_tab(self) -> None:
        """Keep summary/filters under the caption on Albums/Scores (not Charts)."""
        page = self.tabWidget.currentWidget()
        if page is self.tab_charts:
            self.frame_header.hide()
            return
        self.frame_header.show()
        if not isinstance(page, QWidget):
            return
        layout = page.layout()
        if not isinstance(layout, QVBoxLayout):
            return
        if layout.indexOf(self.frame_header) != 0:
            self.frame_header.setParent(None)
            layout.insertWidget(0, self.frame_header, 0)
        self._tighten_albums_header_layout()

    def _init_database(self) -> None:
        """Open `sqlite_beat_saber` (create from `recover.sql` when missing)."""
        app_dir = Path(__file__).parent
        configured = Path(str(self._app_config.get("sqlite_beat_saber") or ""))
        if not str(configured):
            local = self._app_config.get("sqlite_habits")
            configured = (
                Path(str(local)).with_name("beat_saber.db")
                if local
                else Path.home() / "Dropbox" / "Databases" / "beat_saber.db"
            )

        with contextlib.suppress(Exception):
            QtSqliteDatabaseManagerBase.resolve_db_path_with_fallback(configured, "beat_saber")

        self.db_manager = init_tracker_database(
            self,
            configured,
            "beat_saber",
            app_dir / "recover.sql",
            database_manager.DatabaseManager,
            has_required_tables=lambda dm: dm.table_exists("songs") and dm.table_exists("clears_current"),
            missing_table_label="songs/clears_current",
        )

    def _mark_seen_if_needed(self, *, remote_name: str, remote_size: int, place_id: int | None) -> None:
        if self.db_manager is None or not remote_name:
            return
        self.db_manager.mark_place_screenshot_seen(
            remote_name=remote_name,
            remote_size=remote_size,
            imported_at=datetime.now().astimezone().isoformat(timespec="seconds"),
            place_id=place_id,
        )

    def _maybe_seed_from_backups(self) -> None:
        """On empty DB, load catalog and ingest BeatSaber backup ZIPs."""
        if self.db_manager is None or self.presentation_mode:
            return
        if not self.db_manager.needs_first_run_seed():
            return
        db_path = self.db_manager.db_path
        folder = beat_saber_backup_root(self._app_config)

        def _work() -> tuple[Any, Any]:
            seed = seed_official_catalog(db_path)
            imported = ingest_backup_folder(db_path, folder, seed_catalog=False)
            return seed, imported

        seed, imported = self._run_with_toast("Seeding Beat Saber from backups…", _work)
        message_box.information(
            self,
            "Beat Saber tracker",
            f"{seed.message}\n{imported.message}\n\n" + "\n".join(imported.lines[:12]),
        )

    def _on_album_activated(self, item: QListWidgetItem) -> None:
        """Show the selected pack in the album detail side panel."""
        if self.db_manager is None:
            return
        pack = item.data(_ROLE_PACK)
        if not isinstance(pack, str) or not pack:
            return
        self._album_detail.set_clear_goal(self._clear_goal())
        self._album_detail.set_require_screenshot(require_screenshot=self._require_screenshot())
        self._album_detail.set_pack(pack, self.db_manager)

    def _on_album_song_activated(self, level_id: str) -> None:
        """Open the song detail dialog from an album song card."""
        if self.db_manager is None or not level_id:
            return
        dialog = dialogs.SongDetailDialog(
            self,
            db_manager=self.db_manager,
            level_id=level_id,
            clear_goal=self._clear_goal(),
            require_screenshot=self._require_screenshot(),
        )
        dialog.exec()

    def _on_albums_context_menu(self, pos: QPoint) -> None:
        """Set / clear a dedicated album cover for the pack under the cursor."""
        if self.db_manager is None:
            return
        item = self.list_albums.itemAt(pos)
        if item is None:
            return
        pack_name = item.data(_ROLE_PACK)
        if not isinstance(pack_name, str) or not pack_name:
            return
        menu = QMenu(self)
        set_action = menu.addAction("Set album cover…")
        clear_action = menu.addAction("Clear album cover")
        clear_action.setEnabled(covers.has_dedicated_pack_cover(self.db_manager.db_path, pack_name))
        chosen = menu.exec(self.list_albums.viewport().mapToGlobal(pos))
        if chosen is set_action:
            self._set_album_cover_from_file(pack_name)
        elif chosen is clear_action and covers.clear_pack_cover(self.db_manager.db_path, pack_name):
            self.statusBar().showMessage(f"Cleared album cover for {pack_name}")
            self._refresh_albums()

    def _on_backup_db(self) -> None:
        if self.db_manager is None or not self._ensure_idle():
            return
        stamp = datetime.now(UTC).astimezone().strftime("%Y%m%d-%H%M%S")
        dest_dir = beat_saber_backup_root(self._app_config) / "db" / f"beat-saber-db-{stamp}"
        db_path = self.db_manager.db_path
        dest = dest_dir / "beat_saber.db"

        def _work() -> Path:
            dest_dir.mkdir(parents=True, exist_ok=True)
            shutil.copy2(db_path, dest)
            return dest

        copied = self._run_with_toast("Backing up Beat Saber database…", _work)
        message_box.information(self, "Backup DB", f"Copied database to:\n{copied}")

    def _on_backup_quest_screenshots(self) -> None:
        """Copy every Quest screenshot into the Oculus backups folder."""
        if not self._ensure_idle():
            return
        device = self._pick_quest_device()
        if device is None:
            return
        adb, serial = device
        dest = oculus_screenshots_backup_root(self._app_config)
        cancel_event = threading.Event()

        def _work() -> Any:
            return backup_quest_screenshots(adb, serial, dest, should_cancel=cancel_event.is_set)

        result = self._run_with_toast(
            "Copying Quest screenshots…",
            _work,
            cancellable=True,
            cancel_event=cancel_event,
        )
        text = result.message
        if result.lines:
            text += "\n\n" + "\n".join(result.lines)
        message_box.information_scrollable(self, "Backup Quest screenshots", text)

    def _on_cover_status_clicked(self) -> None:
        """Open songs without covers when the cover status bar message is clicked."""
        if self.db_manager is None:
            return
        message = self.statusBar().currentMessage().lower()
        if "cover" not in message:
            return
        if not any(token in message for token in ("failed", "unavailable", "song covers")):
            return
        missing = covers.list_songs_without_covers(self.db_manager.db_path)
        if not missing:
            message_box.information(self, "Song covers", "Every official song already has a cached cover.")
            return
        dialogs.MissingSongCoversDialog(
            self,
            songs=missing,
            on_download=self._on_download_covers,
        ).exec()

    def _on_download_album_covers(self) -> None:
        """Download dedicated pack covers from curated Spotify playlists."""
        if self.db_manager is None or not self._ensure_idle():
            return
        db_path = self.db_manager.db_path
        cancel_event = threading.Event()
        latest: dict[str, int | str] = {"done": 0, "total": 1, "detail": ""}

        def _on_progress(done: int, total: int, detail: str) -> None:
            latest["done"] = done
            latest["total"] = max(total, 1)
            latest["detail"] = detail

        def _work() -> covers.PackCoverFetchResult:
            return covers.fetch_missing_pack_covers(
                db_path,
                overwrite=True,
                cancel_event=cancel_event,
                on_progress=_on_progress,
            )

        self._busy_operation = True
        toast = ToastProgressNotification(
            "Downloading album covers…",
            total=max(len(covers.load_spotify_pack_playlist_ids()), 1),
            parent=self,
            cancellable=True,
        )
        toast.cancel_requested.connect(cancel_event.set)
        toast.start_countdown()
        try:
            with ThreadPoolExecutor(max_workers=1) as pool:
                job = pool.submit(_work)
                while not job.done():
                    done = int(latest["done"])
                    total = int(latest["total"])
                    detail = str(latest["detail"])
                    toast.set_progress(done, total)
                    if detail:
                        toast.set_detail(detail)
                        toast.set_message(f"Downloading album covers… {done}/{total}")
                    toast.pump_events()
                    sleep(0.05)
                result = job.result()
        finally:
            toast.mark_completed()
            toast.close()
            self._busy_operation = False

        self.statusBar().showMessage(result.message)
        message_box.information(self, "Download album covers", result.message)
        self._refresh_all_views()

    def _on_download_covers(self) -> None:
        """Cancel background cover fetch and download missing covers with a progress toast."""
        if self.db_manager is None or not self._ensure_idle():
            return
        self._cancel_cover_fetch()
        future = self._cover_future
        if future is not None:
            with contextlib.suppress(Exception):
                future.result(timeout=15.0)
        self._cover_future = None
        self._cover_last_progress = None

        db_path = self.db_manager.db_path
        cancel_event = threading.Event()
        latest: dict[str, covers.CoverFetchProgress | None] = {"value": None}

        def _on_progress(progress: covers.CoverFetchProgress) -> None:
            latest["value"] = progress

        def _work() -> covers.CoverFetchResult:
            return covers.fetch_missing_song_covers(
                db_path,
                retry_misses=True,
                cancel_event=cancel_event,
                on_progress=_on_progress,
            )

        self._busy_operation = True
        toast = ToastProgressNotification(
            "Downloading song covers…",
            total=max(self._cover_total, 1),
            parent=self,
            cancellable=True,
        )
        toast.cancel_requested.connect(cancel_event.set)
        toast.start_countdown()
        try:
            with ThreadPoolExecutor(max_workers=1) as pool:
                job = pool.submit(_work)
                while not job.done():
                    progress = latest["value"]
                    if progress is not None:
                        toast.set_progress(progress.work_done, max(progress.work_total, 1))
                        detail = progress.detail or progress.current_level_id
                        if progress.failed or progress.unavailable:
                            detail = f"{detail}  |  failed {progress.failed}, unavailable {progress.unavailable}"
                        toast.set_detail(detail)
                        toast.set_message(f"Downloading song covers… {progress.cached}/{progress.total_songs}")
                        self._cover_last_progress = progress
                        self._update_cover_status(done=False, progress=progress)
                    toast.pump_events()
                    sleep(0.05)
                result = job.result()
        finally:
            toast.mark_completed()
            toast.close()
            self._busy_operation = False

        self._cover_last_progress = None
        self.statusBar().showMessage(result.message)
        message_box.information(self, "Download song covers", result.message)
        self._song_cover_cache.clear()
        self._refresh_all_views()
        if not result.cancelled and result.cached < result.total_songs:
            # Keep quiet background retry for remaining temporary failures.
            self._start_cover_fetch(retry_misses=False)

    def _on_export(self, source: str) -> None:
        if self.db_manager is None or not self._ensure_idle():
            return
        zip_path = default_export_zip_path(self._app_config)
        platform = "PC" if source == "pc" else "Quest"
        proceed = message_box.question(
            self,
            f"Export from {platform}",
            (
                f"Backup Beat Saber saves from {platform} into a ZIP?\n"
                "This does not write to the game — it only copies saves out.\n"
                "The tracker will also update from that backup.\n\n"
                f"Save as:\n{zip_path}"
            ),
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.No,
        )
        if proceed != QMessageBox.StandardButton.Yes:
            return
        db_path = self.db_manager.db_path
        cancel_event = threading.Event()
        if source == "pc":

            def _work_pc() -> Any:
                result = export_pc_saves(zip_path, should_cancel=cancel_event.is_set)
                if result.ok and result.zip_path is not None:
                    ingest_backup_zip(db_path, result.zip_path, source_override=source)
                return result

            result = self._run_with_toast(
                "Exporting Beat Saber PC saves…",
                _work_pc,
                cancellable=True,
                cancel_event=cancel_event,
            )
        else:
            device = self._pick_quest_device()
            if device is None:
                return
            adb, serial = device

            def _work_quest() -> Any:
                result = export_quest_saves(adb, serial, zip_path, should_cancel=cancel_event.is_set)
                if result.ok and result.zip_path is not None:
                    ingest_backup_zip(db_path, result.zip_path, source_override=source)
                return result

            result = self._run_with_toast(
                "Exporting Beat Saber Quest saves…",
                _work_quest,
                cancellable=True,
                cancel_event=cancel_event,
            )
        text = result.message
        if result.lines:
            text += "\n\n" + "\n".join(result.lines)
        message_box.information_scrollable(self, f"Export from {platform}", text)
        if result.ok:
            self._refresh_all_views()
            self._start_cover_fetch()

    def _on_import_backups(self) -> None:
        if self.db_manager is None or not self._ensure_idle():
            return
        folder = beat_saber_backup_root(self._app_config)
        choice = message_box.question(
            self,
            "Import backups",
            f"Import all `beat-saber-*.zip` from:\n{folder}\n\nYes = folder, No = pick ZIP files.",
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.Yes,
        )
        db_path = self.db_manager.db_path
        if choice == QMessageBox.StandardButton.Yes:
            result = self._run_with_toast(
                "Importing Beat Saber backups…",
                lambda: ingest_backup_folder(db_path, folder),
            )
            import_text = result.message
            if result.lines:
                import_text += "\n\n" + "\n".join(result.lines)
            message_box.information_scrollable(self, "Import backups", import_text)
            self._refresh_all_views()
            self._start_cover_fetch()
            return
        files, _ = QFileDialog.getOpenFileNames(
            self,
            "Select Beat Saber backup ZIPs",
            str(folder),
            "ZIP archives (*.zip)",
        )
        if not files:
            return

        def _work_files() -> list[str]:
            lines: list[str] = []
            for file_path in files:
                one = ingest_backup_zip(db_path, file_path)
                lines.append(f"{Path(file_path).name}: {one.message}")
            return lines

        lines = self._run_with_toast("Importing Beat Saber backup ZIPs…", _work_files)
        message_box.information_scrollable(self, "Import backups", "\n".join(lines))
        self._refresh_all_views()
        self._start_cover_fetch()

    def _on_import_pc_places(self) -> None:
        """Import local leaderboard screenshots and store place history."""
        if self.db_manager is None or not self._ensure_idle():
            return
        dialog = dialogs.PcPlaceImportDialog(self)
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        selected = dialog.selected_paths()
        if not selected:
            message_box.information(self, "Import PC places", "No screenshots selected.")
            return
        staged = [places.copy_pc_screenshot_to_inbox(self.db_manager.db_path, path) for path in selected]
        staged_rows: list[tuple[Path, str, str, str, int]] = [
            (path, "pc", places.observed_at_from_path(path), "", 0) for path in staged
        ]
        result_rows = self._process_staged_place_batch(staged_rows)
        self._show_place_import_result("Import PC places", result_rows)

    def _on_import_quest_places(self) -> None:
        """Pull new headset screenshots, let the user pick, then parse place history."""
        if self.db_manager is None or not self._ensure_idle():
            return
        device = self._pick_quest_device()
        if device is None:
            return
        adb, serial = device
        seen_names = self.db_manager.seen_place_screenshot_names()
        db_path = self.db_manager.db_path

        def _work() -> list[tuple[Path, str, str, str, int]]:
            staged_rows: list[tuple[Path, str, str, str, int]] = []
            screenshots = places.list_new_quest_screenshots(adb, serial, seen_names)
            for screenshot in screenshots:
                local_path = places.pull_quest_screenshot(db_path, adb, serial, screenshot)
                staged_rows.append(
                    (
                        local_path,
                        "quest",
                        screenshot.observed_at,
                        screenshot.remote_name,
                        screenshot.remote_size,
                    )
                )
            return staged_rows

        staged = self._run_with_toast("Importing Beat Saber Quest places…", _work)
        if not staged:
            message_box.information(self, "Import Quest places", "No new Beat Saber screenshots found on Quest.")
            return

        gallery_items = [
            SelectableGalleryItem(
                path=path,
                checked=True,
                caption=places.quest_screenshot_gallery_caption(remote_name or path.name),
                key=remote_name,
            )
            for path, _source, _observed_at, remote_name, _remote_size in staged
        ]
        picker = dialogs.QuestPlaceScreenshotGalleryDialog(self, gallery_items)
        if picker.exec() != QDialog.DialogCode.Accepted:
            for path, *_rest in staged:
                path.unlink(missing_ok=True)
            return

        by_path = {
            path: (source, observed_at, remote_name, remote_size)
            for path, source, observed_at, remote_name, remote_size in staged
        }
        result_rows: list[places.PlaceImportResultRow] = []
        reject_unselected = picker.unselected_rejected()
        for item in picker.unchecked_items():
            meta = by_path.get(item.path)
            if meta is None:
                continue
            source, observed_at, remote_name, remote_size = meta
            if reject_unselected:
                # Reject is permanent: do not offer this Quest screenshot again.
                self._mark_seen_if_needed(remote_name=remote_name, remote_size=remote_size, place_id=None)
            item.path.unlink(missing_ok=True)
            result_rows.append(
                places.place_import_result_row(
                    "Rejected" if reject_unselected else "Skipped",
                    source=source,
                    observed_at=observed_at,
                    file_name=remote_name or item.path.name,
                )
            )

        selected_rows = [(item.path, *by_path[item.path]) for item in picker.checked_items() if item.path in by_path]
        if selected_rows:
            result_rows.extend(self._process_staged_place_batch(selected_rows))
        self._show_place_import_result("Import Quest places", result_rows)

    def _on_import_save(self, source: str) -> None:
        if self.db_manager is None or not self._ensure_idle():
            return
        folder = beat_saber_backup_root(self._app_config)
        platform = "PC" if source == "pc" else "Quest"
        chosen, _ = QFileDialog.getOpenFileName(self, f"Import ZIP to {platform}", str(folder), "ZIP (*.zip)")
        if not chosen:
            return
        zip_path = Path(chosen)
        proceed = message_box.question(
            self,
            f"Import to {platform}",
            f"Overwrite Beat Saber saves on {platform} with `{zip_path.name}`?\nQuit Beat Saber first.",
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.No,
        )
        if proceed != QMessageBox.StandardButton.Yes:
            return
        db_path = self.db_manager.db_path
        if source == "pc":

            def _work_pc() -> Any:
                result = import_pc_saves(zip_path)
                if result.ok:
                    ingest_backup_zip(db_path, zip_path, source_override=source)
                return result

            result = self._run_with_toast("Importing Beat Saber ZIP to PC…", _work_pc)
        else:
            device = self._pick_quest_device()
            if device is None:
                return
            adb, serial = device

            def _work_quest() -> Any:
                result = import_quest_saves(adb, serial, zip_path)
                if result.ok:
                    ingest_backup_zip(db_path, zip_path, source_override=source)
                return result

            result = self._run_with_toast("Importing Beat Saber ZIP to Quest…", _work_quest)
        message_box.information(self, f"Import to {platform}", result.message)
        self._refresh_all_views()
        self._start_cover_fetch()

    def _on_mode_changed(self) -> None:
        """Update the mode caption and refresh the Scores table."""
        mode = self._selected_mode()
        self.label_mode_caption.setText(_MODE_CAPTIONS.get(mode, ""))
        self.label_mode_caption.setStyleSheet(muted_caption_qss())
        self._update_filter_visibility()
        if self.tabWidget.currentWidget() is self.tab_scores:
            self._refresh_scores_table()

    def _on_open_song_from_scores(self) -> None:
        """Open the song detail dialog for the current Scores selection."""
        if self.db_manager is None:
            return
        level_id = self._selected_score_level_id()
        if not level_id:
            return
        dialog = dialogs.SongDetailDialog(
            self,
            db_manager=self.db_manager,
            level_id=level_id,
            clear_goal=self._clear_goal(),
            require_screenshot=self._require_screenshot(),
        )
        dialog.exec()

    def _on_refresh_catalog(self) -> None:
        if self.db_manager is None:
            return
        lines: list[str] = []
        with contextlib.suppress(Exception):
            sync_report = sync_and_write_official_songs(db_path=self.db_manager.db_path)
            synced = f"{sync_report['matched']}/{sync_report['catalog_songs']}"
            lines.append(f"Catalog sync ({sync_report['source']}): {synced} songs, {len(sync_report['packs'])} packs")
            if sync_report["unmatched"]:
                lines.append(f"Unmatched: {', '.join(sync_report['unmatched'][:12])}")
        result = seed_official_catalog(self.db_manager.db_path)
        lines.append(result.message)
        message_box.information_scrollable(self, "Refresh catalog", "\n".join(lines))
        self._refresh_all_views()
        self._start_cover_fetch()

    def _on_scores_context_menu(self, pos: QPoint) -> None:
        """Show Open song… / View screenshot… for the Scores table."""
        index = self.tableView_scores.indexAt(pos)
        if not index.isValid():
            return
        self.tableView_scores.setCurrentIndex(index)
        menu = QMenu(self)
        menu_icon_color = neutral_lucide_color()
        open_action = menu.addAction("Open song…")
        apply_lucide_action_icon(open_action, "music", color=menu_icon_color)
        view_action = None
        screenshot_path = self._screenshot_path_from_scores_index(index)
        if self._selected_mode() == "places":
            view_action = menu.addAction("View screenshot…")
            apply_lucide_action_icon(view_action, "image", color=menu_icon_color)
            view_action.setEnabled(screenshot_path is not None)
        apply_menu_icon_size(menu)
        chosen = menu.exec(self.tableView_scores.viewport().mapToGlobal(pos))
        if chosen is open_action:
            self._on_open_song_from_scores()
        elif view_action is not None and chosen is view_action:
            self._open_place_screenshot(screenshot_path)

    def _on_scores_double_clicked(self, _index: QModelIndex) -> None:
        """Open song detail on double-click."""
        self._on_open_song_from_scores()

    def _on_scores_mode_tab_changed(self, index: int) -> None:
        """Update the pivot tooltip and refresh Scores for the selected mode tab."""
        if 0 <= index < len(_SCORE_MODE_TABS) and self._scores_mode_pivot is not None:
            self._scores_mode_pivot.setToolTip(_SCORE_MODE_TABS[index][2])
        self._on_mode_changed()

    def _on_scores_search_commit(self) -> None:
        """Apply the debounced Scores search filter."""
        if self.tabWidget.currentWidget() is self.tab_scores:
            self._refresh_scores_table()

    def _on_scores_search_text_changed(self, _text: str) -> None:
        """Restart the Scores search debounce timer."""
        self._scores_search_timer.start()

    def _on_scores_selection_changed(
        self,
        current: QModelIndex,
        _previous: QModelIndex | None = None,
    ) -> None:
        """Refresh the Places screenshot pane when the Scores selection moves."""
        del _previous
        if self._selected_mode() != "places":
            return
        self._update_places_screenshot_preview(current)

    def _on_sync_pc(self) -> None:
        if self.db_manager is None or not self._ensure_idle():
            return
        player = pc_saves_dir() / "PlayerData.dat"
        if not player.is_file():
            message_box.warning(self, "Sync from PC", f"`PlayerData.dat` not found:\n{player}")
            return
        db_path = self.db_manager.db_path
        result = self._run_with_toast(
            "Syncing Beat Saber clears from PC…",
            lambda: ingest_player_data(db_path, player, source="pc", note="sync from PC"),
        )
        message_box.information(self, "Sync from PC", result.message)
        self._refresh_all_views()
        self._start_cover_fetch()

    def _on_sync_quest(self) -> None:
        if self.db_manager is None or not self._ensure_idle():
            return
        device = self._pick_quest_device()
        if device is None:
            return
        adb, serial = device
        remote = f"{quest_remote_files_dir()}/PlayerData.dat"
        db_path = self.db_manager.db_path

        def _work() -> tuple[Any, str]:
            with tempfile.TemporaryDirectory(prefix="hsk-bs-sync-") as tmp:
                local = Path(tmp) / "PlayerData.dat"
                process = adb_pull(adb, serial, remote, local)
                if process.returncode != 0 or not local.is_file():
                    detail = "\n".join(part for part in (process.stdout.strip(), process.stderr.strip()) if part)
                    return None, detail
                result = ingest_player_data(
                    db_path,
                    local,
                    source="quest",
                    note=f"sync from Quest {serial}",
                )
                return result, ""

        result, detail = self._run_with_toast("Syncing Beat Saber clears from Quest…", _work)
        if result is None:
            message_box.warning(self, "Sync from Quest", f"adb pull failed.\n{detail}")
            return
        message_box.information(self, "Sync from Quest", result.message)
        self._refresh_all_views()
        self._start_cover_fetch()

    def _on_tab_changed(self, _index: int) -> None:
        """Move shared filters onto the active tab and refresh its content."""
        self._host_header_on_current_tab()
        self._update_filter_visibility()
        self._refresh_all_views()

    def _open_place_screenshot(self, path: Path | None) -> None:
        """Open one archived place screenshot in the shared lightbox."""
        if not isinstance(path, Path) or not path.is_file():
            message_box.information(self, "View screenshot", "Screenshot file was not found on disk.")
            return
        RasterPathLightboxDialog([path], parent=self).exec()

    def _pack_cover_pixmap(self, pack: PackSummary) -> QPixmap:
        if self.db_manager is None:
            return cover_icon_with_badge_slot(square_cover_pixmap(None, _ALBUM_ICON))
        path = covers.resolve_cached_pack_cover(
            self.db_manager.db_path,
            pack.pack,
            list(pack.song_level_ids),
        )
        return cover_icon_with_badge_slot(
            square_cover_pixmap(path, _ALBUM_ICON),
            show_badge=pack.is_new,
        )

    def _pack_scores_header_controls(self) -> None:
        """Group Scores filters into one host so Albums can hide them without leftover gaps."""
        host = QWidget(self.frame_header)
        host.setObjectName("header_scores_controls")
        host.setSizePolicy(QSizePolicy.Policy.Preferred, QSizePolicy.Policy.Maximum)
        host_layout = QVBoxLayout(host)
        host_layout.setContentsMargins(0, 0, 0, 0)
        host_layout.setSpacing(4)

        # removeItem() leaves child-layout holes that still reserve height under summary.
        while self.verticalLayout_header.count() > 1:
            self.verticalLayout_header.takeAt(1)

        host_layout.addLayout(self.horizontalLayout_filters)
        host_layout.addLayout(self.horizontalLayout_modes)
        host_layout.addWidget(self.label_mode_caption)

        self.verticalLayout_header.setSpacing(2)
        self.verticalLayout_header.setContentsMargins(0, 0, 0, 0)
        self.verticalLayout_header.addWidget(host)
        self._header_scores_controls = host

        # wordWrap sizeHint can be 2+ lines while the stats stay on one — that pads the albums.
        self.label_summary.setWordWrap(False)
        self.label_summary.setContentsMargins(0, 0, 0, 0)
        self.label_summary.setMargin(0)
        for layout in (self.verticalLayout_albums, self.verticalLayout_scores):
            layout.setSpacing(0)
            layout.setContentsMargins(9, 0, 9, 9)

    def _pick_quest_device(self) -> tuple[Path, str] | None:
        adb = resolve_adb()
        if adb is None:
            message_box.warning(self, "Quest", f"adb not found. {ANDROID_SDK_SETUP_HINT}")
            return None
        authorized, unauthorized, output = list_adb_device_states(adb)
        if unauthorized and not authorized:
            message_box.warning(self, "Quest", "Headset unauthorized — allow USB debugging on Quest.")
            return None
        if not authorized:
            message_box.warning(self, "Quest", "No authorized adb devices.\n" + (output or ""))
            return None
        if len(authorized) == 1:
            return adb, authorized[0]
        return adb, authorized[0]

    def _places_preview_caption(self, index: QModelIndex) -> str:
        """Build a short caption from the selected Places row."""
        if not index.isValid() or index.model() is None:
            return ""
        song = str(index.sibling(index.row(), 0).data() or "").strip()
        chart = str(index.sibling(index.row(), 2).data() or "").strip()
        source = str(index.sibling(index.row(), 3).data() or "").strip()
        place = str(index.sibling(index.row(), 4).data() or "").strip()
        parts = [part for part in (song, chart, place, source.upper() if source else "") if part]
        return " · ".join(parts)

    def _poll_cover_fetch(self) -> None:
        """Refresh albums while covers download, then once more when finished."""
        future = self._cover_future
        if future is None:
            return
        progress = self._cover_last_progress
        self._update_cover_status(done=future.done(), progress=progress)
        if self.tabWidget.currentWidget() is self.tab_albums:
            # Update icons in place so scroll position is not reset every second.
            self._refresh_album_icons()
        if not future.done():
            QTimer.singleShot(1000, self._poll_cover_fetch)
            return
        self._cover_future = None
        result: covers.CoverFetchResult | None = None
        with contextlib.suppress(Exception):
            result = future.result()
        if result is not None:
            self.statusBar().showMessage(result.message)
        else:
            self._update_cover_status(done=True, progress=progress)
        if self.tabWidget.currentWidget() is self.tab_albums:
            self._refresh_albums()
        elif self.tabWidget.currentWidget() is self.tab_scores:
            self._song_cover_cache.clear()
            self._refresh_scores_table()

    def _process_one_staged_place(
        self,
        *,
        staged_path: Path,
        source: str,
        observed_at: str,
        remote_name: str,
        remote_size: int,
        show_ai_toast: bool = True,
        bothub_state: BothubRequestState | None = None,
        progress_toast: ToastProgressNotification | None = None,
        cancel_event: threading.Event | None = None,
        screenshot_index: int = 1,
        screenshot_total: int = 1,
    ) -> places.PlaceImportResultRow:
        """Process one staged screenshot and return a result-table row."""
        file_name = remote_name or staged_path.name
        if self.db_manager is None:
            return places.place_import_result_row(
                "Cancelled",
                source=source,
                observed_at=observed_at,
                file_name=file_name,
            )
        catalog = [
            places.OfficialSongCatalogEntry(level_id=level_id, title=title, pack=pack)
            for level_id, title, pack in self.db_manager.official_song_catalog()
        ]
        parsed: places.ParsedLeaderboardPlace | None
        try:
            parsed = places.parse_leaderboard_place_with_ai(
                self,
                app_config=self._app_config,
                screenshot_path=staged_path,
                catalog=catalog,
                source=source,
                observed_at=observed_at,
                show_toast=show_ai_toast,
                bothub_state=bothub_state,
            )
        except ValueError as exc:
            message_box.warning(self, "Beat Saber places", str(exc))
            parsed = None

        if cancel_event is not None and cancel_event.is_set():
            return places.place_import_result_row(
                "Cancelled",
                parsed=parsed,
                source=source,
                observed_at=observed_at,
                file_name=file_name,
            )

        needs_review = parsed is None or not parsed.confident or not parsed.level_id or parsed.place <= 0
        duplicate_warning = ""
        if parsed is not None and parsed.level_id and parsed.place > 0:
            duplicate = self.db_manager.find_duplicate_leaderboard_place(
                level_id=parsed.level_id,
                characteristic=parsed.characteristic,
                difficulty=parsed.difficulty,
                place=parsed.place,
                score=parsed.score,
            )
            if duplicate is not None:
                needs_review = True
                duplicate_warning = (
                    "Duplicate warning: this chart already has place "
                    f"#{duplicate.place:,} with score {duplicate.score:,} "
                    f"(saved {duplicate.observed_at}, source {duplicate.source}). "
                    "Saving will add another history row."
                )

        if needs_review:
            if progress_toast is not None:
                progress_toast.hide()
            review = dialogs.PlaceScreenshotReviewDialog(
                self,
                db_manager=self.db_manager,
                screenshot_path=staged_path,
                parsed=parsed,
                duplicate_warning=duplicate_warning,
                screenshot_index=screenshot_index,
                screenshot_total=screenshot_total,
            )
            result_code = review.exec()
            if progress_toast is not None:
                progress_toast.show()
                progress_toast.raise_()
                progress_toast.restack_group(pinned=progress_toast.is_pinned)
            if review.was_rejected:
                # Reject is permanent: mark Quest screenshots as seen so they are not offered again.
                self._mark_seen_if_needed(remote_name=remote_name, remote_size=remote_size, place_id=None)
                staged_path.unlink(missing_ok=True)
                return places.place_import_result_row(
                    "Rejected",
                    parsed=parsed,
                    source=source,
                    observed_at=observed_at,
                    file_name=file_name,
                )
            if review.was_skipped:
                # Skip is temporary: do not mark Quest screenshots as seen.
                staged_path.unlink(missing_ok=True)
                return places.place_import_result_row(
                    "Skipped",
                    parsed=parsed,
                    source=source,
                    observed_at=observed_at,
                    file_name=file_name,
                )
            if result_code != QDialog.DialogCode.Accepted:
                return places.place_import_result_row(
                    "Cancelled",
                    parsed=parsed,
                    source=source,
                    observed_at=observed_at,
                    file_name=file_name,
                )
            parsed = review.result_place()
            if parsed is None:
                return places.place_import_result_row(
                    "Cancelled",
                    source=source,
                    observed_at=observed_at,
                    file_name=file_name,
                )

        try:
            archived = places.archive_place_screenshot(
                self.db_manager.db_path,
                staged_path=staged_path,
                pack=parsed.pack,
                title=parsed.song_title,
                source=parsed.source,
                difficulty=parsed.difficulty,
                observed_at=parsed.observed_at,
            )
        except (OSError, RuntimeError, ValueError) as exc:
            message_box.warning(self, "Beat Saber places", f"Could not store screenshot as AVIF:\n{exc}")
            return places.place_import_result_row(
                "Cancelled",
                parsed=parsed,
                source=source,
                observed_at=observed_at,
                file_name=file_name,
            )
        relpath = archived.relative_to(self.db_manager.db_path.parent).as_posix()
        place_id = self.db_manager.insert_leaderboard_place(
            level_id=parsed.level_id,
            characteristic=parsed.characteristic,
            difficulty=parsed.difficulty,
            source=parsed.source,
            place=parsed.place,
            score=parsed.score,
            observed_at=parsed.observed_at,
            screenshot_relpath=relpath,
            parse_mode=parsed.parse_mode,
        )
        self._mark_seen_if_needed(remote_name=remote_name, remote_size=remote_size, place_id=place_id)
        self._refresh_all_views()
        return places.place_import_result_row(
            "Imported",
            parsed=parsed,
            source=source,
            observed_at=observed_at,
            file_name=archived.name,
        )

    def _process_staged_place_batch(
        self,
        staged: list[tuple[Path, str, str, str, int]],
    ) -> list[places.PlaceImportResultRow]:
        """Parse or manually confirm staged screenshots; return result rows."""
        if self.db_manager is None:
            return []
        total = len(staged)
        use_progress = total > 1
        bothub_state = BothubRequestState() if use_progress else None
        cancel_event = threading.Event()
        progress_toast: ToastProgressNotification | None = None
        if use_progress:
            progress_toast = ToastProgressNotification(
                "Recognizing Beat Saber places…",
                total=total,
                parent=self,
                cancellable=True,
            )

            def _on_progress_cancel() -> None:
                cancel_event.set()
                worker = bothub_state.worker if bothub_state is not None else None
                if worker is not None:
                    worker.cancel()

            progress_toast.cancel_requested.connect(_on_progress_cancel)
            progress_toast.start_countdown()

        rows: list[places.PlaceImportResultRow] = []
        try:
            for index, (staged_path, source, observed_at, remote_name, remote_size) in enumerate(staged):
                if cancel_event.is_set():
                    rows.append(
                        places.place_import_result_row(
                            "Cancelled",
                            source=source,
                            observed_at=observed_at,
                            file_name=remote_name or staged_path.name,
                        )
                    )
                    break
                if progress_toast is not None:
                    progress_toast.set_progress(index, total)
                    progress_toast.set_message(f"Recognizing Beat Saber places… {index + 1}/{total}")
                    progress_toast.set_detail(remote_name or staged_path.name)
                    progress_toast.pump_events()
                row = self._process_one_staged_place(
                    staged_path=staged_path,
                    source=source,
                    observed_at=observed_at,
                    remote_name=remote_name,
                    remote_size=remote_size,
                    show_ai_toast=not use_progress,
                    bothub_state=bothub_state,
                    progress_toast=progress_toast,
                    cancel_event=cancel_event if use_progress else None,
                    screenshot_index=index + 1,
                    screenshot_total=total,
                )
                if progress_toast is not None:
                    progress_toast.set_progress(index + 1, total)
                    progress_toast.pump_events()
                rows.append(row)
                if row.status == "Cancelled" or cancel_event.is_set():
                    break
        finally:
            if progress_toast is not None:
                progress_toast.mark_completed()
                progress_toast.close()
        return rows

    def _refresh_album_icons(self) -> None:
        """Update pack cover icons without rebuilding the list (keeps scroll)."""
        if self.db_manager is None:
            return
        packs_by_name = {pack.pack: pack for pack in self.db_manager.list_packs()}
        for index in range(self.list_albums.count()):
            item = self.list_albums.item(index)
            if item is None:
                continue
            pack_name = item.data(_ROLE_PACK)
            if not isinstance(pack_name, str):
                continue
            pack = packs_by_name.get(pack_name)
            if pack is not None:
                item.setIcon(QIcon(self._pack_cover_pixmap(pack)))

    def _refresh_albums(self) -> None:
        """Rebuild the Albums cover grid."""
        if self.db_manager is None:
            return
        selected_pack = self._album_detail.current_pack()
        packs = self.db_manager.list_packs()
        scroll_value = self.list_albums.verticalScrollBar().value()
        self.list_albums.setUpdatesEnabled(False)
        self.list_albums.clear()
        selected_row = -1
        try:
            for pack in packs:
                item = QListWidgetItem()
                item.setData(_ROLE_PACK, pack.pack)
                progress = f"{pack.clears_count}/{pack.total_charts} charts"
                item.setText(f"{pack.pack}\n{pack.song_count} songs · {progress}")
                item.setIcon(QIcon(self._pack_cover_pixmap(pack)))
                if pack.is_new:
                    item.setToolTip(new_clear_tooltip())
                    item.setBackground(QBrush(QColor(NEW_CLEAR_BG)))
                item.setSizeHint(QSize(_ALBUM_CARD_WIDTH, _ALBUM_CARD_HEIGHT))
                item.setTextAlignment(Qt.AlignmentFlag.AlignHCenter | Qt.AlignmentFlag.AlignTop)
                self.list_albums.addItem(item)
                if pack.pack == selected_pack:
                    selected_row = self.list_albums.count() - 1
        finally:
            self.list_albums.setUpdatesEnabled(True)
        if selected_row < 0 and self.list_albums.count() > 0:
            selected_row = next(
                (index for index, pack in enumerate(packs) if pack.is_new),
                0,
            )
            chosen = self.list_albums.item(selected_row)
            pack_name = chosen.data(_ROLE_PACK) if chosen is not None else None
            selected_pack = pack_name if isinstance(pack_name, str) else ""
        if selected_row >= 0 and selected_pack:
            self.list_albums.setCurrentRow(selected_row)
            self._album_detail.set_clear_goal(self._clear_goal())
            self._album_detail.set_require_screenshot(require_screenshot=self._require_screenshot())
            self._album_detail.set_pack(selected_pack, self.db_manager)
        else:
            self._album_detail.clear()
        # setCurrentRow scrolls the selected item into view; restore the user's position.
        self.list_albums.verticalScrollBar().setValue(scroll_value)
        QTimer.singleShot(0, lambda value=scroll_value: self.list_albums.verticalScrollBar().setValue(value))

    def _refresh_all_views(self) -> None:
        """Reload summary and the active tab content."""
        if self.db_manager is None:
            return
        self._app_config = h.dev.config_load(get_config_path_str())
        self._apply_new_clear_sync_window()
        stats = self.db_manager.summary_stats(
            clear_goal=self._clear_goal(),
            require_screenshot=self._require_screenshot(),
        )
        self.label_summary.setText(
            f"Official songs: {stats.official_songs} | "
            f"PC clears: {stats.clears_pc} (Full Combo {stats.fc_pc}) | "
            f"Quest clears: {stats.clears_quest} (Full Combo {stats.fc_quest}) | "
            f"Missing Standard (best): {stats.missing_standard} | "
            f"Sync runs: {stats.sync_runs}"
        )
        self._sync_summary_label_height()
        current = self.tabWidget.currentWidget()
        if current is self.tab_albums:
            self._refresh_albums()
        elif current is self.tab_charts:
            self._refresh_charts()
        else:
            self._refresh_scores_table()

    def _refresh_charts(self) -> None:
        """Reload the Charts tab from the current database and Clear goal."""
        if self._charts_panel is None:
            return
        self._charts_panel.set_app_config(self._app_config)
        self._charts_panel.set_clear_goal(self._clear_goal())
        self._charts_panel.set_database(self.db_manager)

    def _refresh_scores_table(self) -> None:
        """Reload the unified Scores table for the selected mode."""
        if self.db_manager is None:
            return
        mode = self._selected_mode()
        source = self._selected_source()
        difficulty = self._selected_difficulty()
        require_fc = self.check_require_fc.isChecked()
        search = self.line_search.text()
        clear_goal = self._clear_goal()
        db = self.db_manager

        toast = ToastCountdownNotification("Loading scores…", parent=self)
        toast.start_countdown(activate=False)
        table = self.tableView_scores
        table.setUpdatesEnabled(False)
        try:

            def _query() -> tuple[list[str], list[database_manager.ScoreTableRow]]:
                if mode == "places":
                    return db.list_place_rows(
                        source=source,
                        difficulty=difficulty,
                        search=search,
                        sort_by=self._selected_place_sort(),
                    )
                return db.list_score_rows(
                    mode=mode,
                    source=source,
                    difficulty=difficulty,
                    require_fc=require_fc,
                    search=search,
                    clear_goal=clear_goal,
                    require_screenshot=self._require_screenshot(),
                )

            with ThreadPoolExecutor(max_workers=1) as pool:
                future = pool.submit(_query)
                while not future.done():
                    toast.pump_events()
                    sleep(0.05)
                headers, rows = future.result()

            # Song is column 1 in History (after Observed), else column 0.
            song_column = 1 if mode == "history" else 0
            cover_edge = _SCORE_COVER_COMPARE if mode in {"compare", "missing", "places"} else _SCORE_COVER
            merge_icons = mode in {"compare", "missing", "places"}

            model = QStandardItemModel(self)
            model.setHorizontalHeaderLabels(list(headers))
            muted = QColor(MUTED_TEXT)
            pale_bg = QColor(SELECTION_BG)
            pale_bg.setAlpha(110)
            band_a = QColor("#f7fafc")
            band_b = QColor("#eef3f8")
            previous_level = ""
            band_toggle = False
            cover_icons: dict[str, QIcon] = {}
            new_levels = {row.level_id for row in rows if row.is_new}

            for row_index, row in enumerate(rows):
                song_start = row.level_id != previous_level
                if song_start:
                    band_toggle = not band_toggle
                    previous_level = row.level_id
                band = band_a if band_toggle else band_b
                items: list[QStandardItem] = []
                for column, value in enumerate(row.cells):
                    item = QStandardItem(str(value))
                    item.setEditable(False)
                    item.setData(row.level_id, _ROLE_LEVEL_ID)
                    if row.screenshot_relpath:
                        item.setData(row.screenshot_relpath, _ROLE_SCREENSHOT_RELPATH)
                    if column == song_column and (song_start or not merge_icons):
                        icon = cover_icons.get(row.level_id)
                        if icon is None:
                            cover = cover_icon_with_badge_slot(
                                self._song_cover_pixmap(row.level_id, edge=cover_edge),
                                show_badge=row.level_id in new_levels,
                            )
                            icon = QIcon(cover)
                            cover_icons[row.level_id] = icon
                        item.setIcon(icon)
                        if row.level_id in new_levels:
                            item.setToolTip(new_clear_tooltip())
                    if row.is_pale:
                        item.setForeground(QBrush(muted))
                        item.setBackground(QBrush(pale_bg))
                    else:
                        item.setBackground(QBrush(band))
                        item.setForeground(QBrush(QColor(SELECTION_TEXT)))
                    items.append(item)
                model.appendRow(items)
                if row_index > 0 and row_index % _SCORES_BUILD_PUMP_EVERY == 0:
                    toast.set_message(f"Loading scores… {row_index}/{len(rows)}")
                    toast.pump_events()

            proxy = SongMergeProxyModel(self)
            proxy.set_song_column(song_column)
            proxy.setSourceModel(model)
            self._scores_proxy = proxy
            table.setModel(proxy)
            self._apply_scores_song_cover_chrome(mode=mode, song_column=song_column)
            apply_stored_table_header_sort(table)
            make_table_columns_resizable(table, stretch_last=True, force_reinit=True)
            selection = table.selectionModel()
            if selection is not None:
                selection.currentRowChanged.connect(self._on_scores_selection_changed)
            if mode == "places" and proxy.rowCount() > 0:
                first = proxy.index(0, 0)
                table.setCurrentIndex(first)
                self._update_places_screenshot_preview(first)
            else:
                self._update_places_screenshot_preview(QModelIndex())
        finally:
            table.setUpdatesEnabled(True)
            toast.close()

    def _require_screenshot(self) -> bool:
        """Return whether the clear goal also requires a leaderboard screenshot."""
        return clear_goal_require_screenshot_from_config(self._app_config)

    def _run_with_toast(
        self,
        message: str,
        work: Callable[[], _T],
        *,
        cancellable: bool = False,
        cancel_event: threading.Event | None = None,
    ) -> _T:
        """Run blocking I/O off the UI thread while a countdown toast is visible."""
        self._busy_operation = True
        toast: ToastCountdownNotification | ToastProgressNotification
        if cancellable:
            toast = ToastProgressNotification(message, total=0, parent=self, cancellable=True)
            if cancel_event is not None:
                toast.cancel_requested.connect(cancel_event.set)
        else:
            toast = ToastCountdownNotification(message, parent=self)
        toast.start_countdown()
        try:
            with ThreadPoolExecutor(max_workers=1) as pool:
                future = pool.submit(work)
                while not future.done():
                    toast.pump_events()
                    sleep(0.05)
                return future.result()
        finally:
            if isinstance(toast, ToastProgressNotification):
                toast.mark_completed()
            toast.close()
            self._busy_operation = False

    def _screenshot_path_from_scores_index(self, index: QModelIndex) -> Path | None:
        """Resolve the archived place screenshot for a Scores table index."""
        if self.db_manager is None or not index.isValid():
            return None
        relpath = index.data(_ROLE_SCREENSHOT_RELPATH)
        if not isinstance(relpath, str) or not relpath:
            for column in range(index.model().columnCount() if index.model() else 0):
                value = index.sibling(index.row(), column).data(_ROLE_SCREENSHOT_RELPATH)
                if isinstance(value, str) and value:
                    relpath = value
                    break
        if not isinstance(relpath, str) or not relpath:
            return None
        return places.resolve_place_screenshot_path(self.db_manager.db_path, relpath)

    def _selected_difficulty(self) -> int | None:
        index = self.combo_difficulty.currentIndex()
        if index <= 0:
            return None
        return index - 1

    def _selected_mode(self) -> str:
        pivot = self._scores_mode_pivot
        if pivot is None:
            return "history"
        index = pivot.current()
        if 0 <= index < len(_SCORE_MODE_TABS):
            return _SCORE_MODE_TABS[index][0]
        return "history"

    def _selected_place_sort(self) -> str:
        text = self.combo_place_sort.currentText().casefold()
        if "newest" in text:
            return "newest"
        if "stale" in text:
            return "stale_first"
        return "best_place"

    def _selected_score_level_id(self) -> str | None:
        indexes = (
            self.tableView_scores.selectionModel().selectedRows() if self.tableView_scores.selectionModel() else []
        )
        if not indexes:
            current = self.tableView_scores.currentIndex()
            indexes = [current] if current.isValid() else []
        if not indexes:
            return None
        index = indexes[0]
        level_id = index.sibling(index.row(), 0).data(_ROLE_LEVEL_ID)
        if isinstance(level_id, str) and level_id:
            return level_id
        # Fallback: read from any column.
        for column in range(index.model().columnCount() if index.model() else 0):
            value = index.sibling(index.row(), column).data(_ROLE_LEVEL_ID)
            if isinstance(value, str) and value:
                return value
        return None

    def _selected_source(self) -> str:
        text = self.combo_source.currentText().casefold()
        if text == "pc":
            return "pc"
        if text == "quest":
            return "quest"
        return "best"

    def _set_album_cover_from_file(self, pack_name: str) -> None:
        if self.db_manager is None:
            return
        chosen, _ = QFileDialog.getOpenFileName(
            self,
            f"Set album cover — {pack_name}",
            "",
            "Images (*.png *.jpg *.jpeg *.webp *.bmp);;All files (*.*)",
        )
        if not chosen:
            return
        source = Path(chosen)
        pixmap = QPixmap(str(source))
        if pixmap.isNull():
            message_box.warning(self, "Set album cover", f"Could not read image:\n{source}")
            return
        dest = covers.pack_cover_path(self.db_manager.db_path, pack_name)
        dest.parent.mkdir(parents=True, exist_ok=True)
        if not pixmap.save(str(dest), "JPG", 92) and not covers.set_pack_cover_from_file(
            self.db_manager.db_path,
            pack_name,
            source,
        ):
            message_box.warning(self, "Set album cover", f"Could not save cover for {pack_name}")
            return
        self.statusBar().showMessage(f"Saved album cover for {pack_name}")
        self._refresh_albums()

    def _setup_albums_list(self) -> None:
        layout = self.verticalLayout_albums
        albums_index = layout.indexOf(self.list_albums)
        if albums_index >= 0:
            layout.removeWidget(self.list_albums)
        self._album_detail = AlbumDetailPanel(self.tab_albums)
        self._album_detail.set_clear_goal(self._clear_goal())
        self._album_detail.set_require_screenshot(require_screenshot=self._require_screenshot())
        self._album_detail.song_activated.connect(self._on_album_song_activated)
        splitter = QSplitter(Qt.Orientation.Horizontal, self.tab_albums)
        splitter.setObjectName("splitter_albums")
        splitter.setChildrenCollapsible(False)
        splitter.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        splitter.addWidget(self.list_albums)
        splitter.addWidget(self._album_detail)
        splitter.setStretchFactor(0, 3)
        splitter.setStretchFactor(1, 2)
        splitter.setSizes([640, 420])
        if albums_index >= 0:
            layout.insertWidget(albums_index, splitter, 1)
        else:
            layout.addWidget(splitter, 1)
        self._albums_splitter = splitter
        self._tighten_albums_header_layout()

        self.list_albums.setViewMode(QListWidget.ViewMode.IconMode)
        self.list_albums.setResizeMode(QListWidget.ResizeMode.Adjust)
        self.list_albums.setMovement(QListWidget.Movement.Static)
        self.list_albums.setSpacing(_ALBUM_GRID_GAP)
        self.list_albums.setUniformItemSizes(True)
        self.list_albums.setWordWrap(True)
        self.list_albums.setTextElideMode(Qt.TextElideMode.ElideNone)
        self.list_albums.setIconSize(QSize(_ALBUM_ICON_SLOT, _ALBUM_ICON_SLOT))
        self.list_albums.setGridSize(QSize(_ALBUM_CARD_WIDTH + _ALBUM_GRID_GAP, _ALBUM_CARD_HEIGHT + _ALBUM_GRID_GAP))
        self.list_albums.setSelectionMode(QAbstractItemView.SelectionMode.SingleSelection)
        self.list_albums.setViewportMargins(0, 0, 0, 0)
        self.list_albums.itemClicked.connect(self._on_album_activated)
        self.list_albums.itemActivated.connect(self._on_album_activated)
        self.list_albums.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.list_albums.customContextMenuRequested.connect(self._on_albums_context_menu)
        self.list_albums.setStyleSheet(
            f"""
            QListWidget {{
                outline: none;
                background: transparent;
                padding: 0px;
                margin: 0px;
                border: none;
            }}
            QListWidget::item {{
                border: 1px solid transparent;
                border-radius: 6px;
                padding: 10px 10px 2px 4px;
                color: {SELECTION_TEXT};
            }}
            QListWidget::item:hover {{
                background: #f3f7fb;
                border-color: {SELECTION_BORDER};
            }}
            QListWidget::item:selected {{
                background: {SELECTION_BG};
                border-color: {SELECTION_BORDER};
                color: {SELECTION_TEXT};
            }}
            """
        )

    def _setup_charts_tab(self) -> None:
        """Embed the Charts panel into `widget_charts_host`."""
        host = self.widget_charts_host
        layout = host.layout()
        if layout is None:
            layout = QVBoxLayout(host)
            layout.setContentsMargins(0, 0, 0, 0)
            layout.setSpacing(0)
        self._charts_panel = BeatSaberChartsPanel(host)
        self._charts_panel.set_app_config(self._app_config)
        layout.addWidget(self._charts_panel)

    def _setup_scores_mode_tabs(self) -> None:
        """Replace Scores mode radios with Fluent pivot tabs."""
        host = self.widget_scores_modes
        host.setSizePolicy(QSizePolicy.Policy.Preferred, QSizePolicy.Policy.Fixed)
        layout = host.layout()
        if layout is None:
            layout = QHBoxLayout(host)
            layout.setContentsMargins(0, 0, 0, 0)
            layout.setSpacing(0)
        while layout.count():
            item = layout.takeAt(0)
            widget = item.widget() if item is not None else None
            if widget is not None:
                widget.deleteLater()

        pivot = FluentPivot(host, items=[label for _mode, label, _tip in _SCORE_MODE_TABS])
        pivot.setObjectName("scoresModePivot")
        pivot.setToolTip(_SCORE_MODE_TABS[0][2])
        pivot.current_changed.connect(self._on_scores_mode_tab_changed)
        layout.addWidget(pivot)
        layout.setAlignment(pivot, Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter)
        hint = pivot.sizeHint()
        host.setMinimumSize(hint)
        host.setFixedHeight(hint.height())
        self._scores_mode_pivot = pivot
        self.label_mode_caption.setText(_MODE_CAPTIONS[_SCORE_MODE_TABS[0][0]])

    def _setup_scores_table(self) -> None:
        table = self.tableView_scores
        layout = self.verticalLayout_scores
        table_index = layout.indexOf(table)
        if table_index >= 0:
            layout.removeWidget(table)

        preview = PlacesScreenshotPreview(self.tab_scores)
        preview.open_requested.connect(self._open_place_screenshot)
        self._places_preview = preview

        splitter = QSplitter(Qt.Orientation.Horizontal, self.tab_scores)
        splitter.setObjectName("splitter_scores")
        splitter.setChildrenCollapsible(False)
        splitter.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        splitter.addWidget(table)
        splitter.addWidget(preview)
        splitter.setStretchFactor(0, 3)
        splitter.setStretchFactor(1, 2)
        splitter.setSizes([780, 360])
        if table_index >= 0:
            layout.insertWidget(table_index, splitter, 1)
        else:
            layout.addWidget(splitter, 1)
        self._scores_splitter = splitter

        table.setAlternatingRowColors(False)
        table.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
        table.setSelectionMode(QAbstractItemView.SelectionMode.SingleSelection)
        table.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
        table.setSortingEnabled(True)
        table.setIconSize(QSize(_SCORE_COVER_SLOT, _SCORE_COVER_SLOT))
        table.verticalHeader().setVisible(False)
        table.verticalHeader().setDefaultSectionSize(max(28, _SCORE_COVER_SLOT + 8))
        table.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        table.customContextMenuRequested.connect(self._on_scores_context_menu)
        table.doubleClicked.connect(self._on_scores_double_clicked)
        style_fluent_table(table)
        enable_table_header_sorting(table)
        make_table_columns_resizable(table, stretch_last=True)
        self._sync_places_preview_pane()

    def _setup_ui(self) -> None:
        """Wire menus, filters, caption chrome, albums, and Scores table."""
        self._place_menu_bar_on_tab_row()
        install_win11_caption(self)
        self._apply_exit_about_menu_emojis()
        self._apply_menu_action_icons()

        self.action_sync_pc.triggered.connect(self._on_sync_pc)
        self.action_sync_quest.triggered.connect(self._on_sync_quest)
        self.action_import_pc_places.triggered.connect(self._on_import_pc_places)
        self.action_import_quest_places.triggered.connect(self._on_import_quest_places)
        self.action_backup_quest_screenshots.triggered.connect(self._on_backup_quest_screenshots)
        self.action_import_backups.triggered.connect(self._on_import_backups)
        self.action_refresh_catalog.triggered.connect(self._on_refresh_catalog)
        self.action_download_covers.triggered.connect(self._on_download_covers)
        self.action_download_album_covers.triggered.connect(self._on_download_album_covers)
        self.action_refresh_views.triggered.connect(self._refresh_all_views)
        self.action_export_pc.triggered.connect(lambda: self._on_export("pc"))
        self.action_export_quest.triggered.connect(lambda: self._on_export("quest"))
        self.action_import_pc.triggered.connect(lambda: self._on_import_save("pc"))
        self.action_import_quest.triggered.connect(lambda: self._on_import_save("quest"))
        self.action_backup_db.triggered.connect(self._on_backup_db)

        self.combo_source.currentIndexChanged.connect(self._refresh_all_views)
        self.combo_difficulty.currentIndexChanged.connect(self._refresh_all_views)
        self.check_require_fc.setText("Strict SS Full Combo")
        self.check_require_fc.setToolTip(
            "Missing mode override: require SS Full Combo for every difficulty, ignoring the Clear goal from Settings."
        )
        self.check_require_fc.stateChanged.connect(self._refresh_all_views)
        self.combo_place_sort.currentIndexChanged.connect(self._refresh_all_views)
        self.line_search.setMinimumWidth(220)
        self.line_search.setClearButtonEnabled(True)
        self.line_search.setPlaceholderText("Search song or pack…")
        self.line_search.setToolTip("Filter Scores by song title or pack name")
        self._scores_search_timer.timeout.connect(self._on_scores_search_commit)
        self.line_search.textChanged.connect(self._on_scores_search_text_changed)
        self.tabWidget.currentChanged.connect(self._on_tab_changed)
        self.label_mode_caption.setStyleSheet(muted_caption_qss())

        self._pack_scores_header_controls()
        self._setup_scores_mode_tabs()
        self._setup_albums_list()
        self._setup_scores_table()
        self._setup_charts_tab()
        self._host_header_on_current_tab()
        self._update_filter_visibility()
        self.statusBar().setVisible(True)
        self.statusBar().showMessage("Ready")
        self._cover_status_click = _CoverStatusClickFilter(self._on_cover_status_clicked, parent=self)
        self.statusBar().installEventFilter(self._cover_status_click)
        self._setup_window_size_and_position()
        self._connect_exit_about_actions()

    def _show_place_import_result(
        self,
        title: str,
        rows: list[places.PlaceImportResultRow],
    ) -> None:
        cancelled = any(row.status == "Cancelled" for row in rows)
        dialog = dialogs.PlaceImportResultDialog(
            self,
            title=title,
            rows=rows,
            cancelled=cancelled,
        )
        dialog.exec()
        self._refresh_all_views()

    def _song_cover_pixmap(self, level_id: str, *, edge: int = _SCORE_COVER) -> QPixmap:
        """Return a square song cover for Scores table rows (cached per level/edge)."""
        cached = self._song_cover_cache.get((level_id, edge))
        if cached is not None:
            return cached
        if self.db_manager is None:
            pixmap = square_cover_pixmap(None, edge, smooth=False)
        else:
            path = covers.resolve_cached_song_cover(self.db_manager.db_path, level_id)
            pixmap = square_cover_pixmap(path, edge, smooth=False)
        self._song_cover_cache[(level_id, edge)] = pixmap
        return pixmap

    def _start_cover_fetch(self, *, retry_misses: bool = False) -> None:
        """Fetch missing BeatLeader covers in the background."""
        if self.db_manager is None or self.presentation_mode:
            return
        if self._cover_future is not None and not self._cover_future.done():
            return
        db_path = self.db_manager.db_path
        self._cover_total = len(self.db_manager.official_level_ids())
        self._cover_cancel = threading.Event()
        self._cover_last_progress = None

        def _on_progress(progress: covers.CoverFetchProgress) -> None:
            self._cover_last_progress = progress

        self._cover_future = self._cover_pool.submit(
            covers.fetch_missing_song_covers,
            db_path,
            retry_misses=retry_misses,
            cancel_event=self._cover_cancel,
            on_progress=_on_progress,
        )
        self._update_cover_status(done=False)
        QTimer.singleShot(500, self._poll_cover_fetch)

    def _sync_places_preview_pane(self) -> None:
        """Show the screenshot pane only on Scores → Places."""
        preview = self._places_preview
        splitter = self._scores_splitter
        if preview is None or splitter is None:
            return
        on_places = self.tabWidget.currentWidget() is self.tab_scores and self._selected_mode() == "places"
        preview.setVisible(on_places)
        if on_places:
            sizes = splitter.sizes()
            if len(sizes) > 1 and sizes[1] <= 0:
                total = max(sum(sizes), 1)
                splitter.setSizes([max(total - 360, 480), 360])
            self._update_places_screenshot_preview(self.tableView_scores.currentIndex())
        else:
            preview.clear_preview()

    def _sync_summary_label_height(self) -> None:
        """Keep summary to one text line so wordWrap sizeHint cannot pad the albums."""
        line = max(1, self.label_summary.fontMetrics().height())
        self.label_summary.setFixedHeight(line)

    def _tighten_albums_header_layout(self) -> None:
        """Keep the shared header compact so tab content fills the rest."""
        self.frame_header.setSizePolicy(QSizePolicy.Policy.Preferred, QSizePolicy.Policy.Maximum)
        self.label_summary.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
        self.label_summary.setAlignment(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter)
        self._sync_summary_label_height()
        self.verticalLayout_header.setAlignment(Qt.AlignmentFlag.AlignTop)
        self.verticalLayout_header.setSpacing(2)
        on_scores = self.tabWidget.currentWidget() is self.tab_scores
        if on_scores:
            self.frame_header.setMinimumHeight(0)
            self.frame_header.setMaximumHeight(16777215)
        else:
            self.frame_header.setFixedHeight(self.label_summary.height())
        for layout in (self.verticalLayout_albums, self.verticalLayout_scores):
            header_index = layout.indexOf(self.frame_header)
            if header_index >= 0:
                layout.setStretch(header_index, 0)
        splitter = getattr(self, "_albums_splitter", None)
        if splitter is not None:
            splitter_index = self.verticalLayout_albums.indexOf(splitter)
            if splitter_index >= 0:
                self.verticalLayout_albums.setStretch(splitter_index, 1)
        scores_splitter = getattr(self, "_scores_splitter", None)
        if scores_splitter is not None:
            scores_index = self.verticalLayout_scores.indexOf(scores_splitter)
            if scores_index >= 0:
                self.verticalLayout_scores.setStretch(scores_index, 1)
        else:
            scores_index = self.verticalLayout_scores.indexOf(self.tableView_scores)
            if scores_index >= 0:
                self.verticalLayout_scores.setStretch(scores_index, 1)

    def _update_cover_status(
        self,
        *,
        done: bool,
        progress: covers.CoverFetchProgress | None = None,
    ) -> None:
        """Show song-cover cache progress on the window status bar (stays until replaced)."""
        if self.db_manager is None:
            return
        total = self._cover_total or len(self.db_manager.official_level_ids())
        cached = covers.cached_song_cover_count(self.db_manager.db_path)
        if total <= 0:
            return
        bar = self.statusBar()
        clickable = cached < total
        if progress is not None:
            cached = progress.cached
            total = progress.total_songs or total
            clickable = cached < total or progress.failed > 0 or progress.unavailable > 0
            extra = []
            if progress.failed:
                extra.append(f"failed {progress.failed}")
            if progress.unavailable:
                extra.append(f"unavailable {progress.unavailable}")
            if progress.detail and not done and not progress.cancelled:
                extra.append(progress.detail)
            suffix = f" ({', '.join(extra)})" if extra else ""
            if done or progress.cancelled:
                prefix = "Cover download cancelled" if progress.cancelled else "Song covers"
                bar.showMessage(f"{prefix}: {cached}/{total}{suffix}")
            else:
                bar.showMessage(f"Downloading song covers… {cached}/{total}{suffix}")
        elif done:
            bar.showMessage(f"Song covers: {cached}/{total}")
        else:
            bar.showMessage(f"Downloading song covers… {cached}/{total}")
        bar.setCursor(Qt.CursorShape.PointingHandCursor if clickable else Qt.CursorShape.ArrowCursor)
        bar.setToolTip("Click to show songs without covers" if clickable else "")

    def _update_filter_visibility(self) -> None:
        """Show Scores filters under the summary; collapse that block on Albums/Charts."""
        on_scores = self.tabWidget.currentWidget() is self.tab_scores
        host = self._header_scores_controls
        header = self.verticalLayout_header
        if on_scores:
            host.setMaximumHeight(16777215)
            if header.indexOf(host) < 0:
                header.addWidget(host)
            host.setVisible(True)
            self.line_search.setPlaceholderText("Search song or pack…")
            on_places = self._selected_mode() == "places"
            self.combo_place_sort.setVisible(on_places)
            self.check_require_fc.setVisible(not on_places)
        else:
            host.setVisible(False)
            if header.indexOf(host) >= 0:
                header.removeWidget(host)
            host.setParent(self.frame_header)
            host.setMaximumHeight(0)
        self._sync_places_preview_pane()
        self._tighten_albums_header_layout()
        self.frame_header.updateGeometry()

    def _update_places_screenshot_preview(self, index: QModelIndex | None = None) -> None:
        """Load the archived screenshot for the current or given Scores index."""
        preview = self._places_preview
        if preview is None:
            return
        if self._selected_mode() != "places":
            preview.clear_preview()
            return
        current = index if index is not None else self.tableView_scores.currentIndex()
        if current is None or not current.isValid():
            preview.clear_preview()
            return
        path = self._screenshot_path_from_scores_index(current)
        preview.set_screenshot(path, caption=self._places_preview_caption(current))
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, *, hide_on_close: bool = False, presentation_mode: bool = False) -> None
```

Build the window, open SQLite, and seed from backups when empty.

<details>
<summary>Code:</summary>

```python
def __init__(self, *, hide_on_close: bool = False, presentation_mode: bool = False) -> None:
        super().__init__()
        self.presentation_mode = presentation_mode
        self._busy_operation = False
        self._cover_future: Future[covers.CoverFetchResult] | None = None
        self._cover_pool = ThreadPoolExecutor(max_workers=1)
        self._cover_cancel = threading.Event()
        self._cover_total = 0
        self._cover_last_progress: covers.CoverFetchProgress | None = None
        self._scores_proxy: SongMergeProxyModel | None = None
        self._scores_cover_delegate: SongCompareCoverDelegate | None = None
        self._scores_default_delegate: QStyledItemDelegate | None = None
        self._song_cover_cache: dict[tuple[str, int], QPixmap] = {}
        self._scores_search_timer = QTimer(self)
        self._scores_search_timer.setSingleShot(True)
        self._scores_search_timer.setInterval(_SCORES_SEARCH_DEBOUNCE_MS)
        self._charts_panel: BeatSaberChartsPanel | None = None
        self._scores_splitter: QSplitter | None = None
        self._places_preview: PlacesScreenshotPreview | None = None
        self._scores_mode_pivot: FluentPivot | None = None
        self._apply_fluent_window_chrome()
        self.setupUi(self)
        ensure_beat_saber_clear_goal_require_screenshot_setting()
        self._app_config: dict[str, Any] = h.dev.config_load(get_config_path_str())
        self.db_manager: database_manager.DatabaseManager | None = None
        self._setup_ui()
        self._finish_fluent_window_chrome()
        apply_window_icon(self)
        self._init_hide_on_close(hide_on_close=hide_on_close)
        self._init_database()
        self._apply_new_clear_sync_window()
        self._maybe_seed_from_backups()
        self._ensure_official_catalog()
        self._refresh_all_views()
        self._start_cover_fetch()
```

</details>

### ⚙️ Method `closeEvent`

```python
def closeEvent(self, event) -> None
```

Shut down the cover fetch pool when the window closes.

<details>
<summary>Code:</summary>

```python
def closeEvent(self, event) -> None:  # noqa: ANN001, N802
        self._cancel_cover_fetch()
        with contextlib.suppress(Exception):
            self._cover_pool.shutdown(wait=False, cancel_futures=True)
        super().closeEvent(event)
```

</details>

### ⚙️ Method `nativeEvent`

```python
def nativeEvent(self, event_type, message) -> tuple[bool, int]
```

Drag, resize, and size the client area for the custom caption bar.

<details>
<summary>Code:</summary>

```python
def nativeEvent(self, event_type, message) -> tuple[bool, int]:  # noqa: ANN001, N802
        handled = try_handle_win11_caption_native_event(self, event_type, message)
        if handled is not None:
            return handled
        return cast("tuple[bool, int]", super().nativeEvent(event_type, message))
```

</details>

### ⚙️ Method `on_settings`

```python
def on_settings(self) -> None
```

Open settings, then reload clear-goal coloring from `config.json`.

<details>
<summary>Code:</summary>

```python
def on_settings(self) -> None:
        ensure_beat_saber_new_clear_sync_window_setting()
        ensure_beat_saber_clear_goal_require_screenshot_setting()
        super().on_settings()
        self._app_config = h.dev.config_load(get_config_path_str())
        self._apply_new_clear_sync_window()
        self._refresh_all_views()
```

</details>

## 🏛️ Class `SongCompareCoverDelegate`

```python
class SongCompareCoverDelegate(QStyledItemDelegate)
```

Paint a large song cover sliced across Compare rows that share a level_id.

<details>
<summary>Code:</summary>

```python
class SongCompareCoverDelegate(QStyledItemDelegate):

    def __init__(self, parent: QWidget | None, *, cover_size: int, level_role: int) -> None:
        """Create a Compare song-column delegate with a target cover edge length."""
        super().__init__(parent)
        self._cover_size = cover_size
        self._level_role = level_role
        self._pad = 4

    def paint(
        self,
        painter: QPainter,
        option: QStyleOptionViewItem,
        index: QModelIndex | QPersistentModelIndex,
    ) -> None:
        """Draw band background plus a group-sized cover and centered song title."""
        painter.save()
        try:
            if option.state & QStyle.StateFlag.State_Selected:
                painter.fillRect(option.rect, option.palette.highlight())
            else:
                background = index.data(Qt.ItemDataRole.BackgroundRole)
                if isinstance(background, QBrush | QColor):
                    painter.fillRect(option.rect, background)
                else:
                    painter.fillRect(option.rect, option.palette.base())

            model = index.model()
            if model is None:
                return
            level_id = index.data(self._level_role)
            if not level_id:
                return

            column = index.column()
            row = index.row()
            first = row
            while first > 0 and model.index(first - 1, column).data(self._level_role) == level_id:
                first -= 1
            last = row
            row_count = model.rowCount()
            while last + 1 < row_count and model.index(last + 1, column).data(self._level_role) == level_id:
                last += 1

            span = last - first + 1
            row_height = max(1, option.rect.height())
            group_height = span * row_height
            content = min(self._cover_size, max(24, group_height - 2 * self._pad))
            slot = content + notification_badge_pad(content)
            group_top = option.rect.top() - (row - first) * row_height
            cover_left = option.rect.left() + self._pad
            cover_top = group_top + max(0, (group_height - slot) // 2)
            cover_rect = QRect(cover_left, cover_top, slot, slot)

            painter.setClipRect(option.rect)
            icon = model.index(first, column).data(Qt.ItemDataRole.DecorationRole)
            if isinstance(icon, QIcon) and not icon.isNull():
                painter.drawPixmap(cover_rect, icon.pixmap(QSize(slot, slot)))

            title = model.index(first, column).data(Qt.ItemDataRole.DisplayRole)
            if isinstance(title, str) and title:
                text_left = cover_left + slot + self._pad
                text_rect = QRect(
                    text_left,
                    group_top,
                    max(0, option.rect.right() - text_left - self._pad),
                    group_height,
                )
                color = index.data(Qt.ItemDataRole.ForegroundRole)
                if isinstance(color, QBrush):
                    painter.setPen(color.color())
                elif isinstance(color, QColor):
                    painter.setPen(color)
                elif option.state & QStyle.StateFlag.State_Selected:
                    painter.setPen(option.palette.highlightedText().color())
                else:
                    painter.setPen(option.palette.text().color())
                painter.drawText(
                    text_rect,
                    int(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter),
                    title,
                )
        finally:
            painter.restore()
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None, *, cover_size: int, level_role: int) -> None
```

Create a Compare song-column delegate with a target cover edge length.

<details>
<summary>Code:</summary>

```python
def __init__(self, parent: QWidget | None, *, cover_size: int, level_role: int) -> None:
        super().__init__(parent)
        self._cover_size = cover_size
        self._level_role = level_role
        self._pad = 4
```

</details>

### ⚙️ Method `paint`

```python
def paint(self, painter: QPainter, option: QStyleOptionViewItem, index: QModelIndex | QPersistentModelIndex) -> None
```

Draw band background plus a group-sized cover and centered song title.

<details>
<summary>Code:</summary>

```python
def paint(
        self,
        painter: QPainter,
        option: QStyleOptionViewItem,
        index: QModelIndex | QPersistentModelIndex,
    ) -> None:
        painter.save()
        try:
            if option.state & QStyle.StateFlag.State_Selected:
                painter.fillRect(option.rect, option.palette.highlight())
            else:
                background = index.data(Qt.ItemDataRole.BackgroundRole)
                if isinstance(background, QBrush | QColor):
                    painter.fillRect(option.rect, background)
                else:
                    painter.fillRect(option.rect, option.palette.base())

            model = index.model()
            if model is None:
                return
            level_id = index.data(self._level_role)
            if not level_id:
                return

            column = index.column()
            row = index.row()
            first = row
            while first > 0 and model.index(first - 1, column).data(self._level_role) == level_id:
                first -= 1
            last = row
            row_count = model.rowCount()
            while last + 1 < row_count and model.index(last + 1, column).data(self._level_role) == level_id:
                last += 1

            span = last - first + 1
            row_height = max(1, option.rect.height())
            group_height = span * row_height
            content = min(self._cover_size, max(24, group_height - 2 * self._pad))
            slot = content + notification_badge_pad(content)
            group_top = option.rect.top() - (row - first) * row_height
            cover_left = option.rect.left() + self._pad
            cover_top = group_top + max(0, (group_height - slot) // 2)
            cover_rect = QRect(cover_left, cover_top, slot, slot)

            painter.setClipRect(option.rect)
            icon = model.index(first, column).data(Qt.ItemDataRole.DecorationRole)
            if isinstance(icon, QIcon) and not icon.isNull():
                painter.drawPixmap(cover_rect, icon.pixmap(QSize(slot, slot)))

            title = model.index(first, column).data(Qt.ItemDataRole.DisplayRole)
            if isinstance(title, str) and title:
                text_left = cover_left + slot + self._pad
                text_rect = QRect(
                    text_left,
                    group_top,
                    max(0, option.rect.right() - text_left - self._pad),
                    group_height,
                )
                color = index.data(Qt.ItemDataRole.ForegroundRole)
                if isinstance(color, QBrush):
                    painter.setPen(color.color())
                elif isinstance(color, QColor):
                    painter.setPen(color)
                elif option.state & QStyle.StateFlag.State_Selected:
                    painter.setPen(option.palette.highlightedText().color())
                else:
                    painter.setPen(option.palette.text().color())
                painter.drawText(
                    text_rect,
                    int(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter),
                    title,
                )
        finally:
            painter.restore()
```

</details>

## 🏛️ Class `SongMergeProxyModel`

```python
class SongMergeProxyModel(RecordIdSortProxyModel)
```

Blank repeated Song cells when consecutive visible rows share a level_id.

<details>
<summary>Code:</summary>

```python
class SongMergeProxyModel(RecordIdSortProxyModel):

    def __init__(self, parent: QWidget | None = None) -> None:
        """Create a proxy that merges consecutive song titles."""
        super().__init__(parent)
        self._song_column = 1
        self._level_role = _ROLE_LEVEL_ID

    def data(
        self,
        index: QModelIndex | QPersistentModelIndex,
        role: int = int(Qt.ItemDataRole.DisplayRole),
    ) -> object:
        """Return blank song text/icon when the previous visible row is the same song."""
        if (
            role in {Qt.ItemDataRole.DisplayRole, Qt.ItemDataRole.DecorationRole}
            and index.isValid()
            and index.column() == self._song_column
            and index.row() > 0
        ):
            level_id = super().data(index, self._level_role)
            prev = self.index(index.row() - 1, self._song_column)
            prev_level = super().data(prev, self._level_role) if prev.isValid() else None
            if level_id and level_id == prev_level:
                return "" if role == Qt.ItemDataRole.DisplayRole else None
        return super().data(index, role)

    def set_song_column(self, column: int) -> None:
        """Set the display column that shows the song title."""
        self._song_column = column
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None = None) -> None
```

Create a proxy that merges consecutive song titles.

<details>
<summary>Code:</summary>

```python
def __init__(self, parent: QWidget | None = None) -> None:
        super().__init__(parent)
        self._song_column = 1
        self._level_role = _ROLE_LEVEL_ID
```

</details>

### ⚙️ Method `data`

```python
def data(self, index: QModelIndex | QPersistentModelIndex, role: int = int(Qt.ItemDataRole.DisplayRole)) -> object
```

Return blank song text/icon when the previous visible row is the same song.

<details>
<summary>Code:</summary>

```python
def data(
        self,
        index: QModelIndex | QPersistentModelIndex,
        role: int = int(Qt.ItemDataRole.DisplayRole),
    ) -> object:
        if (
            role in {Qt.ItemDataRole.DisplayRole, Qt.ItemDataRole.DecorationRole}
            and index.isValid()
            and index.column() == self._song_column
            and index.row() > 0
        ):
            level_id = super().data(index, self._level_role)
            prev = self.index(index.row() - 1, self._song_column)
            prev_level = super().data(prev, self._level_role) if prev.isValid() else None
            if level_id and level_id == prev_level:
                return "" if role == Qt.ItemDataRole.DisplayRole else None
        return super().data(index, role)
```

</details>

### ⚙️ Method `set_song_column`

```python
def set_song_column(self, column: int) -> None
```

Set the display column that shows the song title.

<details>
<summary>Code:</summary>

```python
def set_song_column(self, column: int) -> None:
        self._song_column = column
```

</details>

## 🔧 Function `main`

```python
def main() -> None
```

Run the Beat Saber tracker as a standalone app.

<details>
<summary>Code:</summary>

```python
def main() -> None:
    run_app_main(MainWindow)
```

</details>
