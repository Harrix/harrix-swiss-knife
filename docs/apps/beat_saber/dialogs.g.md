---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `dialogs.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `AlbumSongsDialog`](#%EF%B8%8F-class-albumsongsdialog)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
- [🏛️ Class `MissingSongCoversDialog`](#%EF%B8%8F-class-missingsongcoversdialog)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-1)
- [🏛️ Class `SongDetailDialog`](#%EF%B8%8F-class-songdetaildialog)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-2)

</details>

## 🏛️ Class `AlbumSongsDialog`

```python
class AlbumSongsDialog(QDialog)
```

Modal dialog listing songs in one pack; opens song detail on activate.

<details>
<summary>Code:</summary>

```python
class AlbumSongsDialog(QDialog):

    def __init__(
        self,
        parent: QWidget | None,
        *,
        db_manager: DatabaseManager,
        pack: str,
        clear_goal: str = CLEAR_GOAL_DEFAULT,
    ) -> None:
        """Build the album songs dialog for `pack`."""
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self._db_manager = db_manager
        self._clear_goal = clear_goal or CLEAR_GOAL_DEFAULT
        self.setWindowTitle(pack)
        self.resize(720, 560)

        songs = db_manager.list_pack_songs(pack)
        root = QVBoxLayout(self)

        header = QHBoxLayout()
        cover = QLabel(self)
        cover.setFixedSize(_COVER_EDGE, _COVER_EDGE)
        cover.setAlignment(Qt.AlignmentFlag.AlignCenter)
        level_ids = [song.level_id for song in songs]
        cover_path = covers.resolve_cached_pack_cover(db_manager.db_path, pack, level_ids)
        cover.setPixmap(_load_cover_pixmap(cover_path, _COVER_EDGE))
        header.addWidget(cover)
        meta = QVBoxLayout()
        title = QLabel(pack, self)
        title_font = title.font()
        title_font.setPointSize(title_font.pointSize() + 3)
        title_font.setBold(True)
        title.setFont(title_font)
        meta.addWidget(title)
        meta.addWidget(QLabel(f"{len(songs)} songs", self))
        meta.addStretch(1)
        header.addLayout(meta, stretch=1)
        root.addLayout(header)

        self.list_widget = QListWidget(self)
        self.list_widget.setSelectionMode(QAbstractItemView.SelectionMode.SingleSelection)
        self.list_widget.itemActivated.connect(self._open_song)
        self.list_widget.itemDoubleClicked.connect(self._open_song)
        for song in songs:
            self._add_song_item(song)
        root.addWidget(self.list_widget, stretch=1)

        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
        buttons.rejected.connect(self.reject)
        buttons.accepted.connect(self.accept)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)

    def _add_song_item(self, song: PackSongSummary) -> None:
        item = QListWidgetItem()
        item.setData(_ROLE_LEVEL_ID, song.level_id)
        item.setText(f"{song.title}\n{song.summary}")
        thumb = covers.resolve_cached_song_cover(self._db_manager.db_path, song.level_id)
        item.setIcon(QIcon(_load_cover_pixmap(thumb, _THUMB_EDGE)))
        line_count = max(2, song.summary.count("\n") + 2)
        item.setSizeHint(QSize(240, max(_THUMB_EDGE + 18, 18 * line_count)))
        self.list_widget.addItem(item)

    def _open_song(self, item: QListWidgetItem) -> None:
        level_id = item.data(_ROLE_LEVEL_ID)
        if not isinstance(level_id, str) or not level_id:
            return
        dialog = SongDetailDialog(
            self,
            db_manager=self._db_manager,
            level_id=level_id,
            clear_goal=self._clear_goal,
        )
        dialog.exec()
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None, *, db_manager: DatabaseManager, pack: str, clear_goal: str = CLEAR_GOAL_DEFAULT) -> None
```

Build the album songs dialog for `pack`.

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        parent: QWidget | None,
        *,
        db_manager: DatabaseManager,
        pack: str,
        clear_goal: str = CLEAR_GOAL_DEFAULT,
    ) -> None:
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self._db_manager = db_manager
        self._clear_goal = clear_goal or CLEAR_GOAL_DEFAULT
        self.setWindowTitle(pack)
        self.resize(720, 560)

        songs = db_manager.list_pack_songs(pack)
        root = QVBoxLayout(self)

        header = QHBoxLayout()
        cover = QLabel(self)
        cover.setFixedSize(_COVER_EDGE, _COVER_EDGE)
        cover.setAlignment(Qt.AlignmentFlag.AlignCenter)
        level_ids = [song.level_id for song in songs]
        cover_path = covers.resolve_cached_pack_cover(db_manager.db_path, pack, level_ids)
        cover.setPixmap(_load_cover_pixmap(cover_path, _COVER_EDGE))
        header.addWidget(cover)
        meta = QVBoxLayout()
        title = QLabel(pack, self)
        title_font = title.font()
        title_font.setPointSize(title_font.pointSize() + 3)
        title_font.setBold(True)
        title.setFont(title_font)
        meta.addWidget(title)
        meta.addWidget(QLabel(f"{len(songs)} songs", self))
        meta.addStretch(1)
        header.addLayout(meta, stretch=1)
        root.addLayout(header)

        self.list_widget = QListWidget(self)
        self.list_widget.setSelectionMode(QAbstractItemView.SelectionMode.SingleSelection)
        self.list_widget.itemActivated.connect(self._open_song)
        self.list_widget.itemDoubleClicked.connect(self._open_song)
        for song in songs:
            self._add_song_item(song)
        root.addWidget(self.list_widget, stretch=1)

        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
        buttons.rejected.connect(self.reject)
        buttons.accepted.connect(self.accept)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)
```

</details>

## 🏛️ Class `MissingSongCoversDialog`

```python
class MissingSongCoversDialog(QDialog)
```

Modal list of official songs that still have no cached cover.

<details>
<summary>Code:</summary>

```python
class MissingSongCoversDialog(QDialog):

    def __init__(
        self,
        parent: QWidget | None,
        *,
        songs: tuple[MissingSongCover, ...],
        on_download: Callable[[], None] | None = None,
    ) -> None:
        """Build a table of songs without covers."""
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self.setWindowTitle("Songs without covers")
        self.resize(720, 480)
        self._on_download = on_download

        root = QVBoxLayout(self)
        root.addWidget(QLabel(f"{len(songs)} song(s) without a cached cover.", self))

        table = QTableWidget(self)
        table.setColumnCount(3)
        table.setHorizontalHeaderLabels(["Song", "Pack", "Status"])
        table.setRowCount(len(songs))
        table.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
        table.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
        table.setSelectionMode(QAbstractItemView.SelectionMode.SingleSelection)
        table.setAlternatingRowColors(True)
        table.setShowGrid(False)
        table.verticalHeader().setVisible(False)
        table.verticalHeader().setDefaultSectionSize(28)
        header = table.horizontalHeader()
        header.setHighlightSections(False)
        header.setStretchLastSection(False)
        header.setSectionResizeMode(0, QHeaderView.ResizeMode.Stretch)
        header.setSectionResizeMode(1, QHeaderView.ResizeMode.ResizeToContents)
        header.setSectionResizeMode(2, QHeaderView.ResizeMode.ResizeToContents)
        for row, song in enumerate(songs):
            table.setItem(row, 0, QTableWidgetItem(song.title))
            table.setItem(row, 1, QTableWidgetItem(song.pack))
            status = QTableWidgetItem(song.status)
            status.setForeground(QColor(MUTED_TEXT))
            table.setItem(row, 2, status)
        root.addWidget(table, stretch=1)

        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
        if on_download is not None:
            download = buttons.addButton("Download missing…", QDialogButtonBox.ButtonRole.ActionRole)
            download.clicked.connect(self._download_missing)
        buttons.rejected.connect(self.reject)
        buttons.accepted.connect(self.accept)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)

    def _download_missing(self) -> None:
        """Close this dialog, then run the cover download callback."""
        callback = self._on_download
        self.accept()
        if callback is not None:
            callback()
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None, *, songs: tuple[MissingSongCover, ...], on_download: Callable[[], None] | None = None) -> None
```

Build a table of songs without covers.

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        parent: QWidget | None,
        *,
        songs: tuple[MissingSongCover, ...],
        on_download: Callable[[], None] | None = None,
    ) -> None:
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self.setWindowTitle("Songs without covers")
        self.resize(720, 480)
        self._on_download = on_download

        root = QVBoxLayout(self)
        root.addWidget(QLabel(f"{len(songs)} song(s) without a cached cover.", self))

        table = QTableWidget(self)
        table.setColumnCount(3)
        table.setHorizontalHeaderLabels(["Song", "Pack", "Status"])
        table.setRowCount(len(songs))
        table.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
        table.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
        table.setSelectionMode(QAbstractItemView.SelectionMode.SingleSelection)
        table.setAlternatingRowColors(True)
        table.setShowGrid(False)
        table.verticalHeader().setVisible(False)
        table.verticalHeader().setDefaultSectionSize(28)
        header = table.horizontalHeader()
        header.setHighlightSections(False)
        header.setStretchLastSection(False)
        header.setSectionResizeMode(0, QHeaderView.ResizeMode.Stretch)
        header.setSectionResizeMode(1, QHeaderView.ResizeMode.ResizeToContents)
        header.setSectionResizeMode(2, QHeaderView.ResizeMode.ResizeToContents)
        for row, song in enumerate(songs):
            table.setItem(row, 0, QTableWidgetItem(song.title))
            table.setItem(row, 1, QTableWidgetItem(song.pack))
            status = QTableWidgetItem(song.status)
            status.setForeground(QColor(MUTED_TEXT))
            table.setItem(row, 2, status)
        root.addWidget(table, stretch=1)

        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
        if on_download is not None:
            download = buttons.addButton("Download missing…", QDialogButtonBox.ButtonRole.ActionRole)
            download.clicked.connect(self._download_missing)
        buttons.rejected.connect(self.reject)
        buttons.accepted.connect(self.accept)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)
```

</details>

## 🏛️ Class `SongDetailDialog`

```python
class SongDetailDialog(QDialog)
```

Modal dialog with cover, clears matrix, and per-chart score history.

<details>
<summary>Code:</summary>

```python
class SongDetailDialog(QDialog):

    def __init__(
        self,
        parent: QWidget | None,
        *,
        db_manager: DatabaseManager,
        level_id: str,
        clear_goal: str = CLEAR_GOAL_DEFAULT,
    ) -> None:
        """Build the song detail dialog for `level_id`."""
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        detail = db_manager.song_detail(level_id)
        goal = clear_goal or CLEAR_GOAL_DEFAULT
        if detail is None:
            self.setWindowTitle("Song")
            layout = QVBoxLayout(self)
            layout.addWidget(QLabel("Song not found."))
            buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
            buttons.rejected.connect(self.reject)
            buttons.accepted.connect(self.accept)
            layout.addWidget(buttons)
            apply_lucide_dialog_buttons(buttons)
            return

        self._history = db_manager.list_song_clear_history(level_id)
        self._selected_chart: tuple[str, int] | None = None

        self.setWindowTitle(detail.title)
        self.setMinimumSize(960, 560)
        self.resize(1120, 680)
        root = QVBoxLayout(self)
        root.setSpacing(12)

        header = QHBoxLayout()
        header.setSpacing(16)
        cover = QLabel(self)
        cover.setFixedSize(_COVER_EDGE, _COVER_EDGE)
        cover.setAlignment(Qt.AlignmentFlag.AlignCenter)
        cover_path = covers.resolve_cached_song_cover(db_manager.db_path, detail.level_id)
        cover.setPixmap(_load_cover_pixmap(cover_path, _COVER_EDGE))
        header.addWidget(cover, alignment=Qt.AlignmentFlag.AlignTop)

        meta = QVBoxLayout()
        meta.setSpacing(4)
        title = QLabel(detail.title, self)
        title.setWordWrap(True)
        title.setToolTip(detail.level_id)
        title_font = title.font()
        title_font.setPointSize(title_font.pointSize() + 4)
        title_font.setBold(True)
        title.setFont(title_font)
        meta.addWidget(title)

        pack_label = QLabel(detail.pack or "No pack", self)
        pack_label.setStyleSheet(f"color: {MUTED_TEXT};")
        meta.addWidget(pack_label)

        pc_charts = sum(1 for row in detail.charts if row.pc is not None)
        quest_charts = sum(1 for row in detail.charts if row.quest is not None)
        summary = QLabel(
            f"{len(detail.charts)} charts · PC {pc_charts} · Quest {quest_charts}",
            self,
        )
        summary.setStyleSheet(f"color: {MUTED_TEXT};")
        meta.addWidget(summary)

        new_pc = any(row.pc is not None and row.pc.is_new for row in detail.charts)
        new_quest = any(row.quest is not None and row.quest.is_new for row in detail.charts)
        if new_pc or new_quest:
            badges = QHBoxLayout()
            badges.setSpacing(6)
            if new_pc:
                badges.addWidget(_source_badge_label(self, "New on PC", SELECTION_BORDER))
            if new_quest:
                badges.addWidget(_source_badge_label(self, "New on Quest", BUTTON_DANGER_BG))
            badges.addStretch(1)
            meta.addLayout(badges)

        legend = QLabel(
            "Green = SS Full Combo · Blue = goal met · Amber/Red = below clear goal · — = not cleared",
            self,
        )
        legend.setWordWrap(True)
        legend.setStyleSheet(f"color: {MUTED_TEXT};")
        meta.addWidget(legend)
        meta.addStretch(1)
        header.addLayout(meta, stretch=1)
        root.addLayout(header)

        body = QHBoxLayout()
        body.setSpacing(16)

        self._progress = _progress_table(self, detail.charts, clear_goal=goal)
        body.addWidget(self._progress, stretch=3)

        history_column = QVBoxLayout()
        history_column.setSpacing(8)
        self._history_title = QLabel("Score history", self)
        history_title_font = self._history_title.font()
        history_title_font.setBold(True)
        self._history_title.setFont(history_title_font)
        history_column.addWidget(self._history_title)
        history_caption = QLabel(
            "Click a chart cell. Lines show PC / Quest score snapshots from sync.",
            self,
        )
        history_caption.setWordWrap(True)
        history_caption.setStyleSheet(f"color: {MUTED_TEXT};")
        history_column.addWidget(history_caption)

        self._chart_host = QWidget(self)
        self._chart_host.setMinimumHeight(_HISTORY_CHART_MIN_HEIGHT)
        self._chart_host.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        self._chart_layout = QVBoxLayout(self._chart_host)
        self._chart_layout.setContentsMargins(0, 0, 0, 0)
        self._chart_layout.setSpacing(0)
        history_column.addWidget(self._chart_host, stretch=2)

        self._history_host = QWidget(self)
        self._history_host.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        self._history_layout = QVBoxLayout(self._history_host)
        self._history_layout.setContentsMargins(0, 0, 0, 0)
        self._history_layout.setSpacing(0)
        history_column.addWidget(self._history_host, stretch=3)

        body.addLayout(history_column, stretch=4)
        root.addLayout(body, stretch=1)

        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
        buttons.rejected.connect(self.reject)
        buttons.accepted.connect(self.accept)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)

        self._progress.itemSelectionChanged.connect(self._on_progress_selection_changed)
        if detail.charts:
            self._progress.selectRow(0)
        else:
            self._show_selected_chart(None)

    def _clear_layout(self, layout: QVBoxLayout) -> None:
        while layout.count():
            item = layout.takeAt(0)
            widget = item.widget() if item is not None else None
            if widget is None:
                continue
            if isinstance(widget, FigureCanvas) and hasattr(widget, "figure"):
                plt.close(widget.figure)
            widget.deleteLater()

    def _on_progress_selection_changed(self) -> None:
        model = self._progress.selectionModel()
        if model is None:
            return
        rows = model.selectedRows()
        if not rows:
            return
        item = self._progress.item(rows[0].row(), 0)
        if item is None:
            return
        key = item.data(_ROLE_CHART_KEY)
        if not isinstance(key, tuple) or len(key) != _CHART_KEY_PARTS:
            return
        characteristic, difficulty = key
        if not isinstance(characteristic, str) or not isinstance(difficulty, int):
            return
        selected = (characteristic, difficulty)
        if selected == self._selected_chart:
            return
        self._show_selected_chart(selected)

    def _show_selected_chart(self, chart_key: tuple[str, int] | None) -> None:
        self._selected_chart = chart_key
        if chart_key is None:
            self._history_title.setText("Score history")
            rows: list[ClearHistorySnapshot] = []
        else:
            characteristic, difficulty = chart_key
            rows = [
                snap
                for snap in self._history
                if snap.characteristic == characteristic and snap.difficulty == difficulty
            ]
            label = rows[0].chart_label if rows else None
            if label is None:
                chart_item = self._progress.item(self._progress.currentRow(), 0)
                label = chart_item.text() if chart_item is not None else "Chart"
            self._history_title.setText(f"Score history · {label}")

        self._clear_layout(self._chart_layout)
        self._clear_layout(self._history_layout)
        self._chart_layout.addWidget(_score_history_chart(self._chart_host, rows))
        self._history_layout.addWidget(_score_history_table(self._history_host, rows))
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None, *, db_manager: DatabaseManager, level_id: str, clear_goal: str = CLEAR_GOAL_DEFAULT) -> None
```

Build the song detail dialog for `level_id`.

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        parent: QWidget | None,
        *,
        db_manager: DatabaseManager,
        level_id: str,
        clear_goal: str = CLEAR_GOAL_DEFAULT,
    ) -> None:
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        detail = db_manager.song_detail(level_id)
        goal = clear_goal or CLEAR_GOAL_DEFAULT
        if detail is None:
            self.setWindowTitle("Song")
            layout = QVBoxLayout(self)
            layout.addWidget(QLabel("Song not found."))
            buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
            buttons.rejected.connect(self.reject)
            buttons.accepted.connect(self.accept)
            layout.addWidget(buttons)
            apply_lucide_dialog_buttons(buttons)
            return

        self._history = db_manager.list_song_clear_history(level_id)
        self._selected_chart: tuple[str, int] | None = None

        self.setWindowTitle(detail.title)
        self.setMinimumSize(960, 560)
        self.resize(1120, 680)
        root = QVBoxLayout(self)
        root.setSpacing(12)

        header = QHBoxLayout()
        header.setSpacing(16)
        cover = QLabel(self)
        cover.setFixedSize(_COVER_EDGE, _COVER_EDGE)
        cover.setAlignment(Qt.AlignmentFlag.AlignCenter)
        cover_path = covers.resolve_cached_song_cover(db_manager.db_path, detail.level_id)
        cover.setPixmap(_load_cover_pixmap(cover_path, _COVER_EDGE))
        header.addWidget(cover, alignment=Qt.AlignmentFlag.AlignTop)

        meta = QVBoxLayout()
        meta.setSpacing(4)
        title = QLabel(detail.title, self)
        title.setWordWrap(True)
        title.setToolTip(detail.level_id)
        title_font = title.font()
        title_font.setPointSize(title_font.pointSize() + 4)
        title_font.setBold(True)
        title.setFont(title_font)
        meta.addWidget(title)

        pack_label = QLabel(detail.pack or "No pack", self)
        pack_label.setStyleSheet(f"color: {MUTED_TEXT};")
        meta.addWidget(pack_label)

        pc_charts = sum(1 for row in detail.charts if row.pc is not None)
        quest_charts = sum(1 for row in detail.charts if row.quest is not None)
        summary = QLabel(
            f"{len(detail.charts)} charts · PC {pc_charts} · Quest {quest_charts}",
            self,
        )
        summary.setStyleSheet(f"color: {MUTED_TEXT};")
        meta.addWidget(summary)

        new_pc = any(row.pc is not None and row.pc.is_new for row in detail.charts)
        new_quest = any(row.quest is not None and row.quest.is_new for row in detail.charts)
        if new_pc or new_quest:
            badges = QHBoxLayout()
            badges.setSpacing(6)
            if new_pc:
                badges.addWidget(_source_badge_label(self, "New on PC", SELECTION_BORDER))
            if new_quest:
                badges.addWidget(_source_badge_label(self, "New on Quest", BUTTON_DANGER_BG))
            badges.addStretch(1)
            meta.addLayout(badges)

        legend = QLabel(
            "Green = SS Full Combo · Blue = goal met · Amber/Red = below clear goal · — = not cleared",
            self,
        )
        legend.setWordWrap(True)
        legend.setStyleSheet(f"color: {MUTED_TEXT};")
        meta.addWidget(legend)
        meta.addStretch(1)
        header.addLayout(meta, stretch=1)
        root.addLayout(header)

        body = QHBoxLayout()
        body.setSpacing(16)

        self._progress = _progress_table(self, detail.charts, clear_goal=goal)
        body.addWidget(self._progress, stretch=3)

        history_column = QVBoxLayout()
        history_column.setSpacing(8)
        self._history_title = QLabel("Score history", self)
        history_title_font = self._history_title.font()
        history_title_font.setBold(True)
        self._history_title.setFont(history_title_font)
        history_column.addWidget(self._history_title)
        history_caption = QLabel(
            "Click a chart cell. Lines show PC / Quest score snapshots from sync.",
            self,
        )
        history_caption.setWordWrap(True)
        history_caption.setStyleSheet(f"color: {MUTED_TEXT};")
        history_column.addWidget(history_caption)

        self._chart_host = QWidget(self)
        self._chart_host.setMinimumHeight(_HISTORY_CHART_MIN_HEIGHT)
        self._chart_host.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        self._chart_layout = QVBoxLayout(self._chart_host)
        self._chart_layout.setContentsMargins(0, 0, 0, 0)
        self._chart_layout.setSpacing(0)
        history_column.addWidget(self._chart_host, stretch=2)

        self._history_host = QWidget(self)
        self._history_host.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        self._history_layout = QVBoxLayout(self._history_host)
        self._history_layout.setContentsMargins(0, 0, 0, 0)
        self._history_layout.setSpacing(0)
        history_column.addWidget(self._history_host, stretch=3)

        body.addLayout(history_column, stretch=4)
        root.addLayout(body, stretch=1)

        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
        buttons.rejected.connect(self.reject)
        buttons.accepted.connect(self.accept)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)

        self._progress.itemSelectionChanged.connect(self._on_progress_selection_changed)
        if detail.charts:
            self._progress.selectRow(0)
        else:
            self._show_selected_chart(None)
```

</details>
