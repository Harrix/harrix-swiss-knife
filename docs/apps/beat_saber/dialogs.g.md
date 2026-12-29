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
- [🏛️ Class `PcPlaceImportDialog`](#%EF%B8%8F-class-pcplaceimportdialog)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-2)
  - [⚙️ Method `selected_paths`](#%EF%B8%8F-method-selected_paths)
- [🏛️ Class `PlaceImportResultDialog`](#%EF%B8%8F-class-placeimportresultdialog)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-3)
- [🏛️ Class `PlaceScreenshotReviewDialog`](#%EF%B8%8F-class-placescreenshotreviewdialog)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-4)
  - [⚙️ Method `accept`](#%EF%B8%8F-method-accept)
  - [⚙️ Method `result_place`](#%EF%B8%8F-method-result_place)
  - [⚙️ Method `was_rejected (property)`](#%EF%B8%8F-method-was_rejected-property)
  - [⚙️ Method `was_skipped (property)`](#%EF%B8%8F-method-was_skipped-property)
- [🏛️ Class `QuestPlaceScreenshotGalleryDialog`](#%EF%B8%8F-class-questplacescreenshotgallerydialog)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-5)
- [🏛️ Class `SongDetailDialog`](#%EF%B8%8F-class-songdetaildialog)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-6)
- [🔧 Function `place_screenshot_review_title`](#-function-place_screenshot_review_title)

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
        require_screenshot: bool = False,
    ) -> None:
        """Build the album songs dialog for `pack`."""
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self._db_manager = db_manager
        self._clear_goal = clear_goal or CLEAR_GOAL_DEFAULT
        self._require_screenshot = bool(require_screenshot)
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
            require_screenshot=self._require_screenshot,
        )
        dialog.exec()
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None, *, db_manager: DatabaseManager, pack: str, clear_goal: str = CLEAR_GOAL_DEFAULT, require_screenshot: bool = False) -> None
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
        require_screenshot: bool = False,
    ) -> None:
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self._db_manager = db_manager
        self._clear_goal = clear_goal or CLEAR_GOAL_DEFAULT
        self._require_screenshot = bool(require_screenshot)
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

## 🏛️ Class `PcPlaceImportDialog`

```python
class PcPlaceImportDialog(QDialog)
```

Pick or drop local leaderboard screenshots for later import.

<details>
<summary>Code:</summary>

```python
class PcPlaceImportDialog(QDialog):

    _IMAGE_EXTS = frozenset({".jpg", ".jpeg", ".png", ".webp", ".avif"})

    def __init__(self, parent: QWidget | None = None) -> None:
        """Build the PC screenshot picker with the shared image drop zone."""
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self.setWindowTitle("Import PC places")
        self.resize(840, 560)

        root = QVBoxLayout(self)
        caption = QLabel(
            "Add Beat Saber leaderboard screenshots from PC. These files will be parsed and stored as place history.",
            self,
        )
        caption.setWordWrap(True)
        caption.setStyleSheet(f"color: {MUTED_TEXT};")
        root.addWidget(caption)

        self._picker = ImagePicker(
            self,
            mode=ImagePickerMode.MULTI,
            hint_text="Drag and drop leaderboard screenshots here",
            accept_path=self._is_allowed_image,
            show_screenshot_button=False,
        )
        root.addWidget(self._picker, stretch=1)

        buttons = QDialogButtonBox(
            QDialogButtonBox.StandardButton.Ok | QDialogButtonBox.StandardButton.Cancel,
            self,
        )
        buttons.button(QDialogButtonBox.StandardButton.Ok).setText("Import")
        buttons.accepted.connect(self.accept)
        buttons.rejected.connect(self.reject)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)

    def selected_paths(self) -> list[Path]:
        """Return selected image paths filtered to screenshot-like files."""
        return [Path(path) for path in self._picker.get_image_paths() if Path(path).is_file()]

    def _is_allowed_image(self, path: str) -> bool:
        return Path(path).suffix.lower() in self._IMAGE_EXTS
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None = None) -> None
```

Build the PC screenshot picker with the shared image drop zone.

<details>
<summary>Code:</summary>

```python
def __init__(self, parent: QWidget | None = None) -> None:
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self.setWindowTitle("Import PC places")
        self.resize(840, 560)

        root = QVBoxLayout(self)
        caption = QLabel(
            "Add Beat Saber leaderboard screenshots from PC. These files will be parsed and stored as place history.",
            self,
        )
        caption.setWordWrap(True)
        caption.setStyleSheet(f"color: {MUTED_TEXT};")
        root.addWidget(caption)

        self._picker = ImagePicker(
            self,
            mode=ImagePickerMode.MULTI,
            hint_text="Drag and drop leaderboard screenshots here",
            accept_path=self._is_allowed_image,
            show_screenshot_button=False,
        )
        root.addWidget(self._picker, stretch=1)

        buttons = QDialogButtonBox(
            QDialogButtonBox.StandardButton.Ok | QDialogButtonBox.StandardButton.Cancel,
            self,
        )
        buttons.button(QDialogButtonBox.StandardButton.Ok).setText("Import")
        buttons.accepted.connect(self.accept)
        buttons.rejected.connect(self.reject)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)
```

</details>

### ⚙️ Method `selected_paths`

```python
def selected_paths(self) -> list[Path]
```

Return selected image paths filtered to screenshot-like files.

<details>
<summary>Code:</summary>

```python
def selected_paths(self) -> list[Path]:
        return [Path(path) for path in self._picker.get_image_paths() if Path(path).is_file()]
```

</details>

## 🏛️ Class `PlaceImportResultDialog`

```python
class PlaceImportResultDialog(QDialog)
```

Show a detailed table of place-import outcomes.

<details>
<summary>Code:</summary>

```python
class PlaceImportResultDialog(QDialog):

    _HEADERS = (
        "Status",
        "Song",
        "Pack",
        "Chart",
        "Place",
        "Score",
        "Source",
        "Parse",
        "Observed",
        "File",
    )

    def __init__(
        self,
        parent: QWidget | None,
        *,
        title: str,
        rows: list[places.PlaceImportResultRow],
        cancelled: bool = False,
    ) -> None:
        """Build the import-result summary dialog."""
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self.setWindowTitle(title)
        self.resize(1100, 520)

        root = QVBoxLayout(self)
        imported = sum(1 for row in rows if row.status == "Imported")
        skipped = sum(1 for row in rows if row.status == "Skipped")
        rejected = sum(1 for row in rows if row.status == "Rejected")
        summary = QLabel(
            f"Imported: {imported} · Skipped: {skipped} · Rejected: {rejected}"
            + (" · Batch cancelled before all screenshots were processed." if cancelled else ""),
            self,
        )
        summary.setWordWrap(True)
        summary.setStyleSheet(f"color: {MUTED_TEXT};")
        root.addWidget(summary)

        table = QTableWidget(self)
        table.setColumnCount(len(self._HEADERS))
        table.setHorizontalHeaderLabels(list(self._HEADERS))
        table.setRowCount(len(rows))
        _configure_table(table, stretch_columns=(1, 9))
        for row_index, row in enumerate(rows):
            values = (
                row.status,
                row.song,
                row.pack,
                row.chart,
                row.place,
                row.score,
                row.source,
                row.parse_mode,
                _format_history_observed_at(row.observed_at) if row.observed_at else "",
                row.file_name,
            )
            for column, value in enumerate(values):
                item = QTableWidgetItem(value)
                if column == 0:
                    item.setForeground(QColor(_status_color(row.status)))
                elif not value or column in {2, 7, 8, 9}:
                    item.setForeground(QColor(MUTED_TEXT))
                else:
                    item.setForeground(QColor(SELECTION_TEXT))
                table.setItem(row_index, column, item)
        root.addWidget(table, stretch=1)

        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
        buttons.rejected.connect(self.reject)
        buttons.accepted.connect(self.accept)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None, *, title: str, rows: list[places.PlaceImportResultRow], cancelled: bool = False) -> None
```

Build the import-result summary dialog.

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        parent: QWidget | None,
        *,
        title: str,
        rows: list[places.PlaceImportResultRow],
        cancelled: bool = False,
    ) -> None:
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self.setWindowTitle(title)
        self.resize(1100, 520)

        root = QVBoxLayout(self)
        imported = sum(1 for row in rows if row.status == "Imported")
        skipped = sum(1 for row in rows if row.status == "Skipped")
        rejected = sum(1 for row in rows if row.status == "Rejected")
        summary = QLabel(
            f"Imported: {imported} · Skipped: {skipped} · Rejected: {rejected}"
            + (" · Batch cancelled before all screenshots were processed." if cancelled else ""),
            self,
        )
        summary.setWordWrap(True)
        summary.setStyleSheet(f"color: {MUTED_TEXT};")
        root.addWidget(summary)

        table = QTableWidget(self)
        table.setColumnCount(len(self._HEADERS))
        table.setHorizontalHeaderLabels(list(self._HEADERS))
        table.setRowCount(len(rows))
        _configure_table(table, stretch_columns=(1, 9))
        for row_index, row in enumerate(rows):
            values = (
                row.status,
                row.song,
                row.pack,
                row.chart,
                row.place,
                row.score,
                row.source,
                row.parse_mode,
                _format_history_observed_at(row.observed_at) if row.observed_at else "",
                row.file_name,
            )
            for column, value in enumerate(values):
                item = QTableWidgetItem(value)
                if column == 0:
                    item.setForeground(QColor(_status_color(row.status)))
                elif not value or column in {2, 7, 8, 9}:
                    item.setForeground(QColor(MUTED_TEXT))
                else:
                    item.setForeground(QColor(SELECTION_TEXT))
                table.setItem(row_index, column, item)
        root.addWidget(table, stretch=1)

        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
        buttons.rejected.connect(self.reject)
        buttons.accepted.connect(self.accept)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)
```

</details>

## 🏛️ Class `PlaceScreenshotReviewDialog`

```python
class PlaceScreenshotReviewDialog(QDialog)
```

Review or manually fill one leaderboard screenshot parse result.

<details>
<summary>Code:</summary>

```python
class PlaceScreenshotReviewDialog(QDialog):

    def __init__(
        self,
        parent: QWidget | None,
        *,
        db_manager: DatabaseManager,
        screenshot_path: Path,
        parsed: ParsedLeaderboardPlace | None = None,
        duplicate_warning: str = "",
        screenshot_index: int = 1,
        screenshot_total: int = 1,
    ) -> None:
        """Build the manual-review dialog for one screenshot."""
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self._db_manager = db_manager
        self._screenshot_path = screenshot_path
        self._result: ParsedLeaderboardPlace | None = None
        self._skipped = False
        self._rejected = False

        self.setWindowTitle(place_screenshot_review_title(screenshot_index, screenshot_total))
        self.resize(1080, 720)

        root = QHBoxLayout(self)
        root.setSpacing(16)

        preview = _ReviewPreviewLabel(self)
        preview.setAlignment(Qt.AlignmentFlag.AlignCenter)
        preview.setMinimumSize(420, 540)
        preview.setPixmap(_load_preview_pixmap(screenshot_path, 520))
        preview.setCursor(Qt.CursorShape.PointingHandCursor)
        preview.setToolTip("Double-click to preview")
        preview.double_clicked.connect(self._open_screenshot_lightbox)
        root.addWidget(preview, stretch=1)

        right = QVBoxLayout()
        right.setSpacing(12)
        root.addLayout(right, stretch=1)

        intro = QLabel(
            "Confirm the song, mode, difficulty, leaderboard place, and the score shown on the screenshot.",
            self,
        )
        intro.setWordWrap(True)
        intro.setStyleSheet(f"color: {MUTED_TEXT};")
        right.addWidget(intro)

        self._duplicate_label = QLabel(self)
        self._duplicate_label.setWordWrap(True)
        self._duplicate_label.setStyleSheet(f"color: {_CAUTION}; font-weight: 600;")
        self._duplicate_label.setVisible(False)
        right.addWidget(self._duplicate_label)

        form = QFormLayout()
        form.setFieldGrowthPolicy(QFormLayout.FieldGrowthPolicy.ExpandingFieldsGrow)

        self._song_combo = QComboBox(self)
        self._song_combo.setEditable(True)
        self._song_combo.setInsertPolicy(QComboBox.InsertPolicy.NoInsert)
        self._song_rows = list(db_manager.official_song_catalog())
        for level_id, title, pack in self._song_rows:
            self._song_combo.addItem(f"{title} — {pack}", (level_id, title, pack))
        completer = self._song_combo.completer()
        if completer is not None:
            completer.setCompletionMode(QCompleter.CompletionMode.PopupCompletion)
            completer.setCaseSensitivity(Qt.CaseSensitivity.CaseInsensitive)
            completer.setFilterMode(Qt.MatchFlag.MatchContains)
        form.addRow("Song", self._song_combo)

        self._characteristic = QComboBox(self)
        for value in ("Standard", "OneSaber", "NoArrows", "90Degree", "360Degree"):
            self._characteristic.addItem(value, value)
        form.addRow("Mode", self._characteristic)

        self._difficulty = QComboBox(self)
        for index, name in enumerate(DIFFICULTY_NAMES):
            self._difficulty.addItem(name, index)
        form.addRow("Difficulty", self._difficulty)

        self._source = QComboBox(self)
        self._source.addItem("Quest", "quest")
        self._source.addItem("PC", "pc")
        form.addRow("Source", self._source)

        self._observed = QDateTimeEdit(self)
        self._observed.setCalendarPopup(True)
        self._observed.setDisplayFormat("dd.MM.yyyy HH:mm:ss")
        form.addRow("Observed", self._observed)

        self._place = QSpinBox(self)
        self._place.setRange(1, 50_000_000)
        self._place.setGroupSeparatorShown(True)
        form.addRow("Place", self._place)

        self._score = QSpinBox(self)
        self._score.setRange(0, 2_147_483_647)
        self._score.setGroupSeparatorShown(True)
        form.addRow("Leaderboard score", self._score)

        right.addLayout(form)
        right.addStretch(1)

        buttons = QDialogButtonBox(self)
        # Desired order: Cancel → Skip → Reject → Save.
        cancel_button = buttons.addButton("Cancel batch", QDialogButtonBox.ButtonRole.RejectRole)
        skip_button = buttons.addButton("Skip screenshot", QDialogButtonBox.ButtonRole.ActionRole)
        reject_button = buttons.addButton("Reject screenshot", QDialogButtonBox.ButtonRole.DestructiveRole)
        save_button = buttons.addButton("Save", QDialogButtonBox.ButtonRole.AcceptRole)
        save_button.clicked.connect(self.accept)
        skip_button.clicked.connect(self._skip)
        reject_button.clicked.connect(self._reject)
        cancel_button.clicked.connect(self.reject)
        right.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)
        apply_lucide_button_icon(reject_button, "ban")
        style_delete_button(reject_button)
        button_layout = buttons.layout()
        if isinstance(button_layout, QHBoxLayout):
            for button in (cancel_button, skip_button, reject_button, save_button):
                button_layout.addWidget(button)

        self._song_combo.currentIndexChanged.connect(self._refresh_duplicate_warning)
        self._characteristic.currentIndexChanged.connect(self._refresh_duplicate_warning)
        self._difficulty.currentIndexChanged.connect(self._refresh_duplicate_warning)
        self._place.valueChanged.connect(self._refresh_duplicate_warning)
        self._score.valueChanged.connect(self._refresh_duplicate_warning)

        self._apply_prefill(parsed)
        if duplicate_warning:
            self._duplicate_label.setText(duplicate_warning)
            self._duplicate_label.setVisible(True)
        else:
            self._refresh_duplicate_warning()

    def accept(self) -> None:
        """Validate the form and return one manual place snapshot."""
        data = self._song_combo.currentData()
        if not isinstance(data, tuple) or len(data) != _SONG_DATA_PARTS:
            return
        level_id, title, pack = (str(data[0]), str(data[1]), str(data[2]))
        observed_at = self._observed.dateTime().toPython().astimezone().isoformat(timespec="seconds")
        self._result = places.ParsedLeaderboardPlace(
            level_id=level_id,
            song_title=title,
            pack=pack,
            characteristic=str(self._characteristic.currentData() or "Standard"),
            difficulty=int(self._difficulty.currentData() or 0),
            source=str(self._source.currentData() or "quest"),
            place=int(self._place.value()),
            score=int(self._score.value()),
            observed_at=observed_at,
            screenshot_path=self._screenshot_path,
            confident=True,
            parse_mode="manual",
        )
        super().accept()

    def result_place(self) -> ParsedLeaderboardPlace | None:
        """Return the reviewed place data after `accept()`."""
        return self._result

    @property
    def was_rejected(self) -> bool:
        """Return whether the user permanently rejected this screenshot."""
        return self._rejected

    @property
    def was_skipped(self) -> bool:
        """Return whether the user explicitly skipped this screenshot."""
        return self._skipped

    def _apply_prefill(self, parsed: ParsedLeaderboardPlace | None) -> None:
        observed_at = places.observed_at_from_path(self._screenshot_path)
        song_index = 0
        source = "quest"
        characteristic = "Standard"
        difficulty = 0
        place_value = 1
        score_value = 0
        if parsed is not None:
            observed_at = parsed.observed_at or observed_at
            source = parsed.source or source
            characteristic = parsed.characteristic or characteristic
            difficulty = parsed.difficulty
            place_value = max(1, parsed.place)
            score_value = max(0, parsed.score)
            for index in range(self._song_combo.count()):
                data = self._song_combo.itemData(index)
                if isinstance(data, tuple) and len(data) == _SONG_DATA_PARTS and str(data[0]) == parsed.level_id:
                    song_index = index
                    break
        self._song_combo.setCurrentIndex(song_index)
        self._set_combo_by_data(self._characteristic, characteristic)
        self._set_combo_by_data(self._difficulty, difficulty)
        self._set_combo_by_data(self._source, source)
        when = _parse_observed_at(observed_at) or datetime.now().astimezone()
        self._observed.setDateTime(QDateTime(when))
        self._place.setValue(place_value)
        self._score.setValue(score_value)

    def _open_screenshot_lightbox(self) -> None:
        """Open the reviewed screenshot in the shared lightbox."""
        if not self._screenshot_path.is_file():
            return
        RasterPathLightboxDialog([self._screenshot_path], parent=self).exec()

    def _refresh_duplicate_warning(self, *_args: object) -> None:
        data = self._song_combo.currentData()
        if not isinstance(data, tuple) or len(data) != _SONG_DATA_PARTS:
            self._duplicate_label.clear()
            self._duplicate_label.setVisible(False)
            return
        level_id = str(data[0])
        duplicate = self._db_manager.find_duplicate_leaderboard_place(
            level_id=level_id,
            characteristic=str(self._characteristic.currentData() or "Standard"),
            difficulty=int(self._difficulty.currentData() or 0),
            place=int(self._place.value()),
            score=int(self._score.value()),
        )
        if duplicate is None:
            self._duplicate_label.clear()
            self._duplicate_label.setVisible(False)
            return
        self._duplicate_label.setText(
            "Duplicate warning: this chart already has place "
            f"#{duplicate.place:,} with score {duplicate.score:,} "
            f"(saved {duplicate.observed_at}, source {duplicate.source}). "
            "Saving will add another history row."
        )
        self._duplicate_label.setVisible(True)

    def _reject(self) -> None:
        self._rejected = True
        self.done(3)

    def _set_combo_by_data(self, combo: QComboBox, wanted: object) -> None:
        for index in range(combo.count()):
            if combo.itemData(index) == wanted:
                combo.setCurrentIndex(index)
                return

    def _skip(self) -> None:
        self._skipped = True
        self.done(2)
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None, *, db_manager: DatabaseManager, screenshot_path: Path, parsed: ParsedLeaderboardPlace | None = None, duplicate_warning: str = '', screenshot_index: int = 1, screenshot_total: int = 1) -> None
```

Build the manual-review dialog for one screenshot.

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        parent: QWidget | None,
        *,
        db_manager: DatabaseManager,
        screenshot_path: Path,
        parsed: ParsedLeaderboardPlace | None = None,
        duplicate_warning: str = "",
        screenshot_index: int = 1,
        screenshot_total: int = 1,
    ) -> None:
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self._db_manager = db_manager
        self._screenshot_path = screenshot_path
        self._result: ParsedLeaderboardPlace | None = None
        self._skipped = False
        self._rejected = False

        self.setWindowTitle(place_screenshot_review_title(screenshot_index, screenshot_total))
        self.resize(1080, 720)

        root = QHBoxLayout(self)
        root.setSpacing(16)

        preview = _ReviewPreviewLabel(self)
        preview.setAlignment(Qt.AlignmentFlag.AlignCenter)
        preview.setMinimumSize(420, 540)
        preview.setPixmap(_load_preview_pixmap(screenshot_path, 520))
        preview.setCursor(Qt.CursorShape.PointingHandCursor)
        preview.setToolTip("Double-click to preview")
        preview.double_clicked.connect(self._open_screenshot_lightbox)
        root.addWidget(preview, stretch=1)

        right = QVBoxLayout()
        right.setSpacing(12)
        root.addLayout(right, stretch=1)

        intro = QLabel(
            "Confirm the song, mode, difficulty, leaderboard place, and the score shown on the screenshot.",
            self,
        )
        intro.setWordWrap(True)
        intro.setStyleSheet(f"color: {MUTED_TEXT};")
        right.addWidget(intro)

        self._duplicate_label = QLabel(self)
        self._duplicate_label.setWordWrap(True)
        self._duplicate_label.setStyleSheet(f"color: {_CAUTION}; font-weight: 600;")
        self._duplicate_label.setVisible(False)
        right.addWidget(self._duplicate_label)

        form = QFormLayout()
        form.setFieldGrowthPolicy(QFormLayout.FieldGrowthPolicy.ExpandingFieldsGrow)

        self._song_combo = QComboBox(self)
        self._song_combo.setEditable(True)
        self._song_combo.setInsertPolicy(QComboBox.InsertPolicy.NoInsert)
        self._song_rows = list(db_manager.official_song_catalog())
        for level_id, title, pack in self._song_rows:
            self._song_combo.addItem(f"{title} — {pack}", (level_id, title, pack))
        completer = self._song_combo.completer()
        if completer is not None:
            completer.setCompletionMode(QCompleter.CompletionMode.PopupCompletion)
            completer.setCaseSensitivity(Qt.CaseSensitivity.CaseInsensitive)
            completer.setFilterMode(Qt.MatchFlag.MatchContains)
        form.addRow("Song", self._song_combo)

        self._characteristic = QComboBox(self)
        for value in ("Standard", "OneSaber", "NoArrows", "90Degree", "360Degree"):
            self._characteristic.addItem(value, value)
        form.addRow("Mode", self._characteristic)

        self._difficulty = QComboBox(self)
        for index, name in enumerate(DIFFICULTY_NAMES):
            self._difficulty.addItem(name, index)
        form.addRow("Difficulty", self._difficulty)

        self._source = QComboBox(self)
        self._source.addItem("Quest", "quest")
        self._source.addItem("PC", "pc")
        form.addRow("Source", self._source)

        self._observed = QDateTimeEdit(self)
        self._observed.setCalendarPopup(True)
        self._observed.setDisplayFormat("dd.MM.yyyy HH:mm:ss")
        form.addRow("Observed", self._observed)

        self._place = QSpinBox(self)
        self._place.setRange(1, 50_000_000)
        self._place.setGroupSeparatorShown(True)
        form.addRow("Place", self._place)

        self._score = QSpinBox(self)
        self._score.setRange(0, 2_147_483_647)
        self._score.setGroupSeparatorShown(True)
        form.addRow("Leaderboard score", self._score)

        right.addLayout(form)
        right.addStretch(1)

        buttons = QDialogButtonBox(self)
        # Desired order: Cancel → Skip → Reject → Save.
        cancel_button = buttons.addButton("Cancel batch", QDialogButtonBox.ButtonRole.RejectRole)
        skip_button = buttons.addButton("Skip screenshot", QDialogButtonBox.ButtonRole.ActionRole)
        reject_button = buttons.addButton("Reject screenshot", QDialogButtonBox.ButtonRole.DestructiveRole)
        save_button = buttons.addButton("Save", QDialogButtonBox.ButtonRole.AcceptRole)
        save_button.clicked.connect(self.accept)
        skip_button.clicked.connect(self._skip)
        reject_button.clicked.connect(self._reject)
        cancel_button.clicked.connect(self.reject)
        right.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)
        apply_lucide_button_icon(reject_button, "ban")
        style_delete_button(reject_button)
        button_layout = buttons.layout()
        if isinstance(button_layout, QHBoxLayout):
            for button in (cancel_button, skip_button, reject_button, save_button):
                button_layout.addWidget(button)

        self._song_combo.currentIndexChanged.connect(self._refresh_duplicate_warning)
        self._characteristic.currentIndexChanged.connect(self._refresh_duplicate_warning)
        self._difficulty.currentIndexChanged.connect(self._refresh_duplicate_warning)
        self._place.valueChanged.connect(self._refresh_duplicate_warning)
        self._score.valueChanged.connect(self._refresh_duplicate_warning)

        self._apply_prefill(parsed)
        if duplicate_warning:
            self._duplicate_label.setText(duplicate_warning)
            self._duplicate_label.setVisible(True)
        else:
            self._refresh_duplicate_warning()
```

</details>

### ⚙️ Method `accept`

```python
def accept(self) -> None
```

Validate the form and return one manual place snapshot.

<details>
<summary>Code:</summary>

```python
def accept(self) -> None:
        data = self._song_combo.currentData()
        if not isinstance(data, tuple) or len(data) != _SONG_DATA_PARTS:
            return
        level_id, title, pack = (str(data[0]), str(data[1]), str(data[2]))
        observed_at = self._observed.dateTime().toPython().astimezone().isoformat(timespec="seconds")
        self._result = places.ParsedLeaderboardPlace(
            level_id=level_id,
            song_title=title,
            pack=pack,
            characteristic=str(self._characteristic.currentData() or "Standard"),
            difficulty=int(self._difficulty.currentData() or 0),
            source=str(self._source.currentData() or "quest"),
            place=int(self._place.value()),
            score=int(self._score.value()),
            observed_at=observed_at,
            screenshot_path=self._screenshot_path,
            confident=True,
            parse_mode="manual",
        )
        super().accept()
```

</details>

### ⚙️ Method `result_place`

```python
def result_place(self) -> ParsedLeaderboardPlace | None
```

Return the reviewed place data after `accept()`.

<details>
<summary>Code:</summary>

```python
def result_place(self) -> ParsedLeaderboardPlace | None:
        return self._result
```

</details>

### ⚙️ Method `was_rejected (property)`

```python
def was_rejected(self) -> bool
```

Return whether the user permanently rejected this screenshot.

<details>
<summary>Code:</summary>

```python
def was_rejected(self) -> bool:
        return self._rejected
```

</details>

### ⚙️ Method `was_skipped (property)`

```python
def was_skipped(self) -> bool
```

Return whether the user explicitly skipped this screenshot.

<details>
<summary>Code:</summary>

```python
def was_skipped(self) -> bool:
        return self._skipped
```

</details>

## 🏛️ Class `QuestPlaceScreenshotGalleryDialog`

```python
class QuestPlaceScreenshotGalleryDialog(CheckedImageGalleryDialog)
```

Select which newly pulled Quest screenshots to parse; unchecked may be skipped or rejected.

<details>
<summary>Code:</summary>

```python
class QuestPlaceScreenshotGalleryDialog(CheckedImageGalleryDialog):

    def __init__(self, parent: QWidget | None, items: list[SelectableGalleryItem]) -> None:
        """Build the Quest places pre-import gallery."""
        super().__init__(
            parent,
            title="Import Quest places",
            caption=(
                "Newer screenshots are first. Leave a check on shots to parse. "
                "Uncheck a shot to skip it until the next import, or reject it permanently. "
                "Double-click a thumbnail to preview fullscreen. "
                "During review: Skip keeps the shot for the next import; Reject marks it seen forever."
            ),
            items=items,
            accept_label="Parse selected",
            unselected_skip_label="Parse selected and skip unselected",
            unselected_reject_label="Parse selected and reject unselected",
        )
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None, items: list[SelectableGalleryItem]) -> None
```

Build the Quest places pre-import gallery.

<details>
<summary>Code:</summary>

```python
def __init__(self, parent: QWidget | None, items: list[SelectableGalleryItem]) -> None:
        super().__init__(
            parent,
            title="Import Quest places",
            caption=(
                "Newer screenshots are first. Leave a check on shots to parse. "
                "Uncheck a shot to skip it until the next import, or reject it permanently. "
                "Double-click a thumbnail to preview fullscreen. "
                "During review: Skip keeps the shot for the next import; Reject marks it seen forever."
            ),
            items=items,
            accept_label="Parse selected",
            unselected_skip_label="Parse selected and skip unselected",
            unselected_reject_label="Parse selected and reject unselected",
        )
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
        require_screenshot: bool = False,
    ) -> None:
        """Build the song detail dialog for `level_id`."""
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        detail = db_manager.song_detail(level_id)
        goal = clear_goal or CLEAR_GOAL_DEFAULT
        needs_screenshot = bool(require_screenshot)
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

        self._db_manager = db_manager
        self._history = db_manager.list_song_clear_history(level_id)
        self._place_history = db_manager.list_song_place_history(level_id)
        self._selected_chart: tuple[str, int] | None = None

        self.setWindowTitle(detail.title)
        self.setMinimumSize(*_SONG_DETAIL_MIN_SIZE)
        self.resize(*_SONG_DETAIL_DEFAULT_SIZE)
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

        body = QSplitter(Qt.Orientation.Horizontal, self)
        body.setChildrenCollapsible(False)
        body.setHandleWidth(8)

        self._progress = _progress_table(
            body,
            detail.charts,
            clear_goal=goal,
            require_screenshot=needs_screenshot,
        )
        self._progress.setObjectName("progressTable")
        self._progress.setMinimumWidth(_PROGRESS_TABLE_MIN_WIDTH)
        body.addWidget(self._progress)

        history_panel = QWidget(body)
        history_panel.setMinimumWidth(_HISTORY_PANEL_MIN_WIDTH)
        history_column = QVBoxLayout(history_panel)
        history_column.setContentsMargins(0, 0, 0, 0)
        history_column.setSpacing(8)
        self._history_title = QLabel("Score history", history_panel)
        history_title_font = self._history_title.font()
        history_title_font.setBold(True)
        self._history_title.setFont(history_title_font)
        history_column.addWidget(self._history_title)
        history_caption = QLabel(
            "Click a chart cell. Lines show PC / Quest score snapshots from sync.",
            history_panel,
        )
        history_caption.setWordWrap(True)
        history_caption.setStyleSheet(f"color: {MUTED_TEXT};")
        history_column.addWidget(history_caption)

        self._place_summary = QLabel(
            "Select a chart to view leaderboard places from screenshots.",
            history_panel,
        )
        self._place_summary.setWordWrap(True)
        self._place_summary.setStyleSheet(f"color: {MUTED_TEXT};")
        history_column.addWidget(self._place_summary)

        self._tabs = QTabWidget(history_panel)
        self._score_tab = QWidget(self._tabs)
        self._place_tab = QWidget(self._tabs)
        self._tabs.addTab(self._score_tab, "Score history")
        self._tabs.addTab(self._place_tab, "Place history")

        score_layout = QVBoxLayout(self._score_tab)
        score_layout.setContentsMargins(0, 0, 0, 0)
        score_layout.setSpacing(8)
        self._chart_host = QWidget(self._score_tab)
        self._chart_host.setMinimumHeight(_HISTORY_CHART_MIN_HEIGHT)
        self._chart_host.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        self._chart_layout = QVBoxLayout(self._chart_host)
        self._chart_layout.setContentsMargins(0, 0, 0, 0)
        self._chart_layout.setSpacing(0)
        score_layout.addWidget(self._chart_host, stretch=2)

        self._history_host = QWidget(self._score_tab)
        self._history_host.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        self._history_layout = QVBoxLayout(self._history_host)
        self._history_layout.setContentsMargins(0, 0, 0, 0)
        self._history_layout.setSpacing(0)
        score_layout.addWidget(self._history_host, stretch=3)

        place_layout = QVBoxLayout(self._place_tab)
        place_layout.setContentsMargins(0, 0, 0, 0)
        place_layout.setSpacing(8)
        self._place_chart_host = QWidget(self._place_tab)
        self._place_chart_host.setMinimumHeight(_HISTORY_CHART_MIN_HEIGHT)
        self._place_chart_host.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        self._place_chart_layout = QVBoxLayout(self._place_chart_host)
        self._place_chart_layout.setContentsMargins(0, 0, 0, 0)
        self._place_chart_layout.setSpacing(0)
        place_layout.addWidget(self._place_chart_host, stretch=2)

        self._place_table_host = QWidget(self._place_tab)
        self._place_table_host.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        self._place_table_layout = QVBoxLayout(self._place_table_host)
        self._place_table_layout.setContentsMargins(0, 0, 0, 0)
        self._place_table_layout.setSpacing(0)
        place_layout.addWidget(self._place_table_host, stretch=3)
        history_column.addWidget(self._tabs, stretch=1)
        body.addWidget(history_panel)
        body.setStretchFactor(0, 3)
        body.setStretchFactor(1, 2)
        body.setSizes(list(_SONG_DETAIL_SPLIT_SIZES))
        root.addWidget(body, stretch=1)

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
            self._history_title.setText("History")
            rows: list[ClearHistorySnapshot] = []
            place_rows: list[LeaderboardPlaceSnapshot] = []
            label = None
        else:
            characteristic, difficulty = chart_key
            rows = [
                snap
                for snap in self._history
                if snap.characteristic == characteristic and snap.difficulty == difficulty
            ]
            place_rows = [
                snap
                for snap in self._place_history
                if snap.characteristic == characteristic and snap.difficulty == difficulty
            ]
            label = rows[0].chart_label if rows else None
            if label is None and place_rows:
                label = place_rows[0].chart_label
            if label is None:
                chart_item = self._progress.item(self._progress.currentRow(), 0)
                label = chart_item.text() if chart_item is not None else "Chart"
            self._history_title.setText(f"History · {label}")

        self._clear_layout(self._chart_layout)
        self._clear_layout(self._history_layout)
        self._clear_layout(self._place_chart_layout)
        self._clear_layout(self._place_table_layout)
        self._chart_layout.addWidget(_score_history_chart(self._chart_host, rows))
        self._history_layout.addWidget(_score_history_table(self._history_host, rows))
        self._place_summary.setText(_format_place_summary(place_rows))

        distinct_places = {row.place for row in place_rows if row.place > 0}
        place_tab_index = self._tabs.indexOf(self._place_tab)
        has_places = bool(place_rows)
        db_path = self._db_manager.db_path
        if len(distinct_places) >= _MIN_DISTINCT_PLACE_HISTORY:
            self._place_chart_layout.addWidget(_place_history_chart(self._place_chart_host, place_rows))
        elif has_places:
            empty = QLabel(
                "Place chart appears here once screenshots show at least two different places.",
                self._place_chart_host,
            )
            empty.setStyleSheet(f"color: {MUTED_TEXT};")
            empty.setWordWrap(True)
            self._place_chart_layout.addWidget(empty)
        self._place_table_layout.addWidget(_place_history_table(self._place_table_host, place_rows, db_path=db_path))
        self._tabs.setTabVisible(place_tab_index, has_places)
        if not has_places and self._tabs.currentWidget() is self._place_tab:
            self._tabs.setCurrentWidget(self._score_tab)
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None, *, db_manager: DatabaseManager, level_id: str, clear_goal: str = CLEAR_GOAL_DEFAULT, require_screenshot: bool = False) -> None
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
        require_screenshot: bool = False,
    ) -> None:
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        detail = db_manager.song_detail(level_id)
        goal = clear_goal or CLEAR_GOAL_DEFAULT
        needs_screenshot = bool(require_screenshot)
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

        self._db_manager = db_manager
        self._history = db_manager.list_song_clear_history(level_id)
        self._place_history = db_manager.list_song_place_history(level_id)
        self._selected_chart: tuple[str, int] | None = None

        self.setWindowTitle(detail.title)
        self.setMinimumSize(*_SONG_DETAIL_MIN_SIZE)
        self.resize(*_SONG_DETAIL_DEFAULT_SIZE)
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

        body = QSplitter(Qt.Orientation.Horizontal, self)
        body.setChildrenCollapsible(False)
        body.setHandleWidth(8)

        self._progress = _progress_table(
            body,
            detail.charts,
            clear_goal=goal,
            require_screenshot=needs_screenshot,
        )
        self._progress.setObjectName("progressTable")
        self._progress.setMinimumWidth(_PROGRESS_TABLE_MIN_WIDTH)
        body.addWidget(self._progress)

        history_panel = QWidget(body)
        history_panel.setMinimumWidth(_HISTORY_PANEL_MIN_WIDTH)
        history_column = QVBoxLayout(history_panel)
        history_column.setContentsMargins(0, 0, 0, 0)
        history_column.setSpacing(8)
        self._history_title = QLabel("Score history", history_panel)
        history_title_font = self._history_title.font()
        history_title_font.setBold(True)
        self._history_title.setFont(history_title_font)
        history_column.addWidget(self._history_title)
        history_caption = QLabel(
            "Click a chart cell. Lines show PC / Quest score snapshots from sync.",
            history_panel,
        )
        history_caption.setWordWrap(True)
        history_caption.setStyleSheet(f"color: {MUTED_TEXT};")
        history_column.addWidget(history_caption)

        self._place_summary = QLabel(
            "Select a chart to view leaderboard places from screenshots.",
            history_panel,
        )
        self._place_summary.setWordWrap(True)
        self._place_summary.setStyleSheet(f"color: {MUTED_TEXT};")
        history_column.addWidget(self._place_summary)

        self._tabs = QTabWidget(history_panel)
        self._score_tab = QWidget(self._tabs)
        self._place_tab = QWidget(self._tabs)
        self._tabs.addTab(self._score_tab, "Score history")
        self._tabs.addTab(self._place_tab, "Place history")

        score_layout = QVBoxLayout(self._score_tab)
        score_layout.setContentsMargins(0, 0, 0, 0)
        score_layout.setSpacing(8)
        self._chart_host = QWidget(self._score_tab)
        self._chart_host.setMinimumHeight(_HISTORY_CHART_MIN_HEIGHT)
        self._chart_host.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        self._chart_layout = QVBoxLayout(self._chart_host)
        self._chart_layout.setContentsMargins(0, 0, 0, 0)
        self._chart_layout.setSpacing(0)
        score_layout.addWidget(self._chart_host, stretch=2)

        self._history_host = QWidget(self._score_tab)
        self._history_host.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        self._history_layout = QVBoxLayout(self._history_host)
        self._history_layout.setContentsMargins(0, 0, 0, 0)
        self._history_layout.setSpacing(0)
        score_layout.addWidget(self._history_host, stretch=3)

        place_layout = QVBoxLayout(self._place_tab)
        place_layout.setContentsMargins(0, 0, 0, 0)
        place_layout.setSpacing(8)
        self._place_chart_host = QWidget(self._place_tab)
        self._place_chart_host.setMinimumHeight(_HISTORY_CHART_MIN_HEIGHT)
        self._place_chart_host.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        self._place_chart_layout = QVBoxLayout(self._place_chart_host)
        self._place_chart_layout.setContentsMargins(0, 0, 0, 0)
        self._place_chart_layout.setSpacing(0)
        place_layout.addWidget(self._place_chart_host, stretch=2)

        self._place_table_host = QWidget(self._place_tab)
        self._place_table_host.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        self._place_table_layout = QVBoxLayout(self._place_table_host)
        self._place_table_layout.setContentsMargins(0, 0, 0, 0)
        self._place_table_layout.setSpacing(0)
        place_layout.addWidget(self._place_table_host, stretch=3)
        history_column.addWidget(self._tabs, stretch=1)
        body.addWidget(history_panel)
        body.setStretchFactor(0, 3)
        body.setStretchFactor(1, 2)
        body.setSizes(list(_SONG_DETAIL_SPLIT_SIZES))
        root.addWidget(body, stretch=1)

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

## 🔧 Function `place_screenshot_review_title`

```python
def place_screenshot_review_title(screenshot_index: int, screenshot_total: int) -> str
```

Return the review dialog title with the current screenshot position.

<details>
<summary>Code:</summary>

```python
def place_screenshot_review_title(screenshot_index: int, screenshot_total: int) -> str:
    if screenshot_index < 1 or screenshot_total < 1:
        return "Review leaderboard screenshot"
    return f"Review leaderboard screenshot {screenshot_index}/{screenshot_total}"
```

</details>
