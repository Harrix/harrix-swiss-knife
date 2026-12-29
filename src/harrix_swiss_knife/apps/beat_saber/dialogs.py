"""Album and song detail dialogs for the Beat Saber tracker."""

from __future__ import annotations

from datetime import datetime
from pathlib import Path
from typing import TYPE_CHECKING

import matplotlib.dates as mdates
import matplotlib.pyplot as plt
from matplotlib.backends.backend_qtagg import FigureCanvasQTAgg as FigureCanvas
from PySide6.QtCore import QDateTime, QSize, Qt, Signal
from PySide6.QtGui import QColor, QFont, QIcon, QMouseEvent, QPixmap
from PySide6.QtWidgets import (
    QAbstractItemView,
    QComboBox,
    QCompleter,
    QDateTimeEdit,
    QDialog,
    QDialogButtonBox,
    QFormLayout,
    QHBoxLayout,
    QHeaderView,
    QLabel,
    QListWidget,
    QListWidgetItem,
    QSizePolicy,
    QSpinBox,
    QSplitter,
    QTableWidget,
    QTableWidgetItem,
    QTabWidget,
    QToolButton,
    QVBoxLayout,
    QWidget,
)

from harrix_swiss_knife import qt_modality
from harrix_swiss_knife.apps.beat_saber import covers, places
from harrix_swiss_knife.apps.beat_saber.cover_pixmaps import new_clear_tooltip, square_cover_pixmap
from harrix_swiss_knife.apps.beat_saber.database_manager import append_place_suffix, format_place_mark
from harrix_swiss_knife.apps.common import message_box
from harrix_swiss_knife.apps.common.chart_hover import create_chart_canvas
from harrix_swiss_knife.apps.common.chart_theme import (
    CHART_LINEWIDTH,
    CHART_MARKERSIZE,
    apply_theme,
    finish_chart_layout,
    themed_axes,
    themed_figure,
)
from harrix_swiss_knife.apps.common.ui_chrome import (
    BRAND_INK,
    BUTTON_DANGER_BG,
    BUTTON_SUCCESS_BG,
    MUTED_TEXT,
    SELECTION_BORDER,
    SELECTION_TEXT,
)
from harrix_swiss_knife.apps.common.widgets.image_picker import ImagePicker
from harrix_swiss_knife.apps.common.widgets.image_picker_mode import ImagePickerMode
from harrix_swiss_knife.apps.common.widgets.selectable_image_gallery import (
    CheckedImageGalleryDialog,
    RasterPathLightboxDialog,
    SelectableGalleryItem,
)
from harrix_swiss_knife.beat_saber_saves.clear_goal import CLEAR_GOAL_DEFAULT, clear_status_kind
from harrix_swiss_knife.beat_saber_saves.report import DIFFICULTY_NAMES
from harrix_swiss_knife.qt_lucide_icon import (
    apply_lucide_button_icon,
    apply_lucide_dialog_buttons,
    create_lucide_icon,
    style_delete_button,
)

if TYPE_CHECKING:
    from collections.abc import Callable

    from harrix_swiss_knife.apps.beat_saber.covers import MissingSongCover
    from harrix_swiss_knife.apps.beat_saber.database_manager import (
        ChartProgressRow,
        ClearHistorySnapshot,
        DatabaseManager,
        LeaderboardPlaceSnapshot,
        PackSongSummary,
        SourceClearState,
    )
    from harrix_swiss_knife.apps.beat_saber.places import ParsedLeaderboardPlace

_ROLE_LEVEL_ID = Qt.ItemDataRole.UserRole
_ROLE_CHART_KEY = Qt.ItemDataRole.UserRole
_ROLE_SCREENSHOT_PATH = Qt.ItemDataRole.UserRole + 1
_COVER_EDGE = 160
_THUMB_EDGE = 56
_CAUTION = "#c47d1a"
_PROGRESS_PC_COLUMN = 1
_PROGRESS_QUEST_COLUMN = 2
_PROGRESS_CHART_MIN_WIDTH = 200
_PROGRESS_SCORE_MIN_WIDTH = 200
_PLACE_SHOT_BUTTON = 16
_PLACE_SHOT_ICON = 12
_PROGRESS_TABLE_MIN_WIDTH = 680
_HISTORY_PANEL_MIN_WIDTH = 420
_HISTORY_CHART_MIN_HEIGHT = 180
_CHART_KEY_PARTS = 2
_SONG_DATA_PARTS = 3
_MIN_DISTINCT_PLACE_HISTORY = 2
_PC_LINE_COLOR = SELECTION_BORDER
_QUEST_LINE_COLOR = BUTTON_DANGER_BG
_SONG_DETAIL_MIN_SIZE = (1280, 680)
_SONG_DETAIL_DEFAULT_SIZE = (1480, 820)
_SONG_DETAIL_SPLIT_SIZES = (820, 560)


class AlbumSongsDialog(QDialog):
    """Modal dialog listing songs in one pack; opens song detail on activate."""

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


class MissingSongCoversDialog(QDialog):
    """Modal list of official songs that still have no cached cover."""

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


class PcPlaceImportDialog(QDialog):
    """Pick or drop local leaderboard screenshots for later import."""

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


class PlaceImportResultDialog(QDialog):
    """Show a detailed table of place-import outcomes."""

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


class PlaceScreenshotReviewDialog(QDialog):
    """Review or manually fill one leaderboard screenshot parse result."""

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


class QuestPlaceScreenshotGalleryDialog(CheckedImageGalleryDialog):
    """Select which newly pulled Quest screenshots to parse; unchecked may be skipped or rejected."""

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


class SongDetailDialog(QDialog):
    """Modal dialog with cover, clears matrix, and per-chart score history."""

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


class _ProgressSourceCell(QWidget):
    """Progress-table cell that selects its row when the label is clicked."""

    def __init__(self, table: QTableWidget, row_index: int) -> None:
        """Keep the host table and row so a click can select the chart."""
        super().__init__(table)
        self._table = table
        self._row_index = row_index

    def mousePressEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Select the chart row, then handle the press as a normal widget click."""
        self._table.selectRow(self._row_index)
        super().mousePressEvent(event)


class _ReviewPreviewLabel(QLabel):
    """Fitted review screenshot that opens a lightbox on double-click."""

    double_clicked = Signal()

    def mouseDoubleClickEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Ask the review dialog to open the screenshot lightbox."""
        if event.button() == Qt.MouseButton.LeftButton:
            self.double_clicked.emit()
            event.accept()
            return
        super().mouseDoubleClickEvent(event)


def place_screenshot_review_title(screenshot_index: int, screenshot_total: int) -> str:
    """Return the review dialog title with the current screenshot position."""
    if screenshot_index < 1 or screenshot_total < 1:
        return "Review leaderboard screenshot"
    return f"Review leaderboard screenshot {screenshot_index}/{screenshot_total}"


def _clear_result_text(state: SourceClearState | None, *, with_score: bool = False) -> str:
    if state is None:
        return "—"
    result = f"{state.rank_name} Full Combo" if state.full_combo else state.rank_name
    if with_score and state.high_score > 0:
        return f"{result} · {_format_score(state.high_score)}"
    return result


def _configure_table(table: QTableWidget, *, stretch_columns: tuple[int, ...]) -> None:
    table.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
    table.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
    table.setSelectionMode(QAbstractItemView.SelectionMode.SingleSelection)
    table.setAlternatingRowColors(True)
    table.setShowGrid(False)
    table.setWordWrap(False)
    table.verticalHeader().setVisible(False)
    table.verticalHeader().setDefaultSectionSize(28)
    table.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
    header = table.horizontalHeader()
    header.setHighlightSections(False)
    header.setDefaultAlignment(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter)
    header.setMinimumSectionSize(72)
    header.setSectionResizeMode(QHeaderView.ResizeMode.ResizeToContents)
    for column in stretch_columns:
        header.setSectionResizeMode(column, QHeaderView.ResizeMode.Stretch)
    header.setStretchLastSection(False)


def _format_history_observed_at(value: str) -> str:
    """Format an ISO timestamp as `DD.MM.YYYY HH:MM`."""
    when = _parse_observed_at(value)
    if when is None:
        text = value.strip()
        return text or "—"
    return when.strftime("%d.%m.%Y %H:%M")


def _format_place_summary(rows: list[LeaderboardPlaceSnapshot]) -> str:
    """Return a short per-source summary for the selected chart."""
    if not rows:
        return "No leaderboard screenshots for this chart yet."
    latest_by_source: dict[str, LeaderboardPlaceSnapshot] = {}
    for row in rows:
        current = latest_by_source.get(row.source)
        if current is None or row.observed_at > current.observed_at:
            latest_by_source[row.source] = row
    parts: list[str] = []
    for source in ("pc", "quest"):
        row = latest_by_source.get(source)
        if row is None:
            continue
        parts.append(
            f"{source.upper()}: #{row.place} · {_format_score(row.score) if row.score > 0 else '—'} · "
            f"{_format_history_observed_at(row.observed_at)}"
        )
    return "Latest places: " + (" | ".join(parts) if parts else "No leaderboard screenshots yet.")


def _format_score(score: int) -> str:
    return f"{score:,}"


def _history_series(
    rows: list[ClearHistorySnapshot],
    source: str,
) -> tuple[list[datetime], list[float]]:
    points: list[tuple[datetime, float]] = []
    for snap in rows:
        if snap.source != source or snap.high_score <= 0:
            continue
        when = _parse_observed_at(snap.observed_at)
        if when is None:
            continue
        points.append((when, float(snap.high_score)))
    points.sort(key=lambda item: item[0])
    return [when for when, _score in points], [score for _when, score in points]


def _load_cover_pixmap(path: Path | None, edge: int) -> QPixmap:
    return square_cover_pixmap(path, edge)


def _load_preview_pixmap(path: Path, edge: int) -> QPixmap:
    from harrix_swiss_knife.apps.common.avif_manager import load_image_pixmap  # noqa: PLC0415

    pixmap = load_image_pixmap(path) or QPixmap(str(path))
    if pixmap is None or pixmap.isNull():
        return square_cover_pixmap(None, edge)
    return pixmap.scaled(
        edge,
        edge,
        Qt.AspectRatioMode.KeepAspectRatio,
        Qt.TransformationMode.SmoothTransformation,
    )


def _open_place_history_screenshot(parent: QWidget, paths: list[Path], index: int) -> None:
    """Open archived place screenshots in a lightbox starting at `index`."""
    existing = [(path_index, path) for path_index, path in enumerate(paths) if path.is_file()]
    if not existing:
        message_box.information(parent, "View screenshot", "Screenshot file was not found on disk.")
        return
    current = 0
    for lightbox_index, (path_index, _path) in enumerate(existing):
        if path_index == index:
            current = lightbox_index
            break
    RasterPathLightboxDialog(
        [path for _path_index, path in existing],
        current_index=current,
        parent=parent,
    ).exec()


def _open_progress_screenshot(table: QTableWidget, row_index: int, path: Path) -> None:
    """Select the chart row and open its place screenshot in the shared lightbox."""
    table.selectRow(row_index)
    if not path.is_file():
        return
    RasterPathLightboxDialog([path], parent=table.window()).exec()


def _parse_observed_at(value: str) -> datetime | None:
    text = value.strip()
    if not text:
        return None
    normalized = text.replace("Z", "+00:00")
    try:
        return datetime.fromisoformat(normalized)
    except ValueError:
        return None


def _place_history_chart(parent: QWidget, rows: list[LeaderboardPlaceSnapshot]) -> QWidget:
    """Build a chart of leaderboard places over time."""
    filtered = [row for row in rows if row.place > 0]
    if len({row.place for row in filtered}) < _MIN_DISTINCT_PLACE_HISTORY:
        empty = QLabel("Place history appears here once screenshots show at least two different places.", parent)
        empty.setStyleSheet(f"color: {MUTED_TEXT};")
        empty.setWordWrap(True)
        return empty

    points: dict[str, list[tuple[datetime, int]]] = {"pc": [], "quest": []}
    for row in filtered:
        when = _parse_observed_at(row.observed_at)
        if when is None or row.source not in points:
            continue
        points[row.source].append((when, row.place))

    fig = themed_figure()
    ax = themed_axes(fig)
    for source, color, label in (
        ("pc", _PC_LINE_COLOR, "PC"),
        ("quest", _QUEST_LINE_COLOR, "Quest"),
    ):
        series = sorted(points[source], key=lambda item: item[0])
        if not series:
            continue
        xs = [when for when, _place in series]
        ys = [float(place) for _when, place in series]
        ax.plot(
            xs,
            ys,
            marker="o",
            linewidth=CHART_LINEWIDTH,
            markersize=CHART_MARKERSIZE,
            color=color,
            label=label,
            alpha=0.95,
        )
    ax.invert_yaxis()
    ax.xaxis.set_major_formatter(mdates.DateFormatter("%d.%m.%Y"))
    ax.tick_params(axis="x", labelrotation=25)
    ax.set_ylabel("Place")
    if any(points[source] for source in points):
        ax.legend(loc="best")
    apply_theme(fig, ax)
    finish_chart_layout(fig)
    canvas = create_chart_canvas(fig)
    canvas.setParent(parent)
    return canvas


def _place_history_table(
    parent: QWidget,
    rows: list[LeaderboardPlaceSnapshot],
    *,
    db_path: Path,
) -> QWidget:
    """Build a read-only table of screenshot place snapshots for one chart."""
    if not rows:
        empty = QLabel("No screenshot-derived leaderboard places yet.", parent)
        empty.setStyleSheet(f"color: {MUTED_TEXT};")
        empty.setWordWrap(True)
        return empty

    table = QTableWidget(parent)
    headers = ["Observed", "Source", "Place", "Score", "Parse"]
    table.setColumnCount(len(headers))
    table.setHorizontalHeaderLabels(headers)
    table.setRowCount(len(rows))
    table.setToolTip("Double-click a row to open the saved screenshot.")
    _configure_table(table, stretch_columns=(0,))
    paths: list[Path] = []
    for row_index, snap in enumerate(rows):
        path = places.resolve_place_screenshot_path(db_path, snap.screenshot_relpath)
        paths.append(path if path is not None else Path())
        values = (
            _format_history_observed_at(snap.observed_at),
            snap.source.upper() if snap.source in {"pc", "quest"} else snap.source,
            f"#{snap.place}" if snap.place > 0 else "—",
            _format_score(snap.score) if snap.score > 0 else "—",
            snap.parse_mode,
        )
        for column, value in enumerate(values):
            item = QTableWidgetItem(value)
            if value == "—" or column in {0, 1, 4}:
                item.setForeground(QColor(MUTED_TEXT))
            else:
                item.setForeground(QColor(SELECTION_TEXT))
            if path is not None:
                item.setData(_ROLE_SCREENSHOT_PATH, str(path))
            table.setItem(row_index, column, item)

    def _on_double_click(row_index: int, _column: int) -> None:
        _open_place_history_screenshot(parent.window(), paths, row_index)

    table.cellDoubleClicked.connect(_on_double_click)
    return table


def _progress_source_text(
    state: SourceClearState | None,
    place: int | None,
    *,
    with_score: bool = False,
) -> str:
    """Return the song-detail source label, with score and `#place` when present."""
    return append_place_suffix(_clear_result_text(state, with_score=with_score), place)


def _progress_source_widget(
    table: QTableWidget,
    row_index: int,
    item: QTableWidgetItem,
    *,
    result_text: str,
    place: int | None,
    screenshot: Path | None,
) -> QWidget:
    """Build a progress cell with rank, muted place, and optional lightbox button."""
    host = _ProgressSourceCell(table, row_index)
    row = QHBoxLayout(host)
    row.setContentsMargins(4, 0, 4, 0)
    row.setSpacing(4)
    label = QLabel(result_text, host)
    label.setFont(item.font())
    color = item.foreground().color().name()
    weight = "600" if item.font().weight() >= QFont.Weight.DemiBold else "400"
    label.setStyleSheet(f"color: {color}; font-weight: {weight};")
    if item.toolTip():
        label.setToolTip(item.toolTip())
        host.setToolTip(item.toolTip())
    if result_text:
        row.addWidget(label)
    place_mark = format_place_mark(place)
    if place_mark is not None:
        place_text = place_mark if not result_text or result_text == "—" else f"· {place_mark}"
        place_label = QLabel(place_text, host)
        place_label.setObjectName("placeMarkLabel")
        place_label.setStyleSheet(f"color: {MUTED_TEXT};")
        row.addWidget(place_label)
    if screenshot is not None and screenshot.is_file():
        button = QToolButton(host)
        button.setObjectName("placeScreenshotButton")
        button.setAutoRaise(True)
        button.setCursor(Qt.CursorShape.PointingHandCursor)
        button.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        button.setFixedSize(_PLACE_SHOT_BUTTON, _PLACE_SHOT_BUTTON)
        button.setIcon(create_lucide_icon("image", _PLACE_SHOT_ICON, color=MUTED_TEXT))
        button.setIconSize(QSize(_PLACE_SHOT_ICON, _PLACE_SHOT_ICON))
        button.setToolTip("View place screenshot")
        button.setStyleSheet("QToolButton { border: none; background: transparent; padding: 0px; }")
        button.clicked.connect(
            lambda _checked=False, path=screenshot, current=row_index: _open_progress_screenshot(
                table,
                current,
                path,
            )
        )
        row.addWidget(button, alignment=Qt.AlignmentFlag.AlignVCenter)
    row.addStretch(1)
    return host


def _progress_table(
    parent: QWidget,
    charts: tuple[ChartProgressRow, ...],
    *,
    clear_goal: str = CLEAR_GOAL_DEFAULT,
    require_screenshot: bool = False,
) -> QTableWidget:
    table = QTableWidget(parent)
    headers = ["Chart", "PC", "Quest"]
    table.setColumnCount(len(headers))
    table.setHorizontalHeaderLabels(headers)
    table.setRowCount(max(len(charts), 1))
    _configure_table(table, stretch_columns=(1, 2))

    if not charts:
        empty = QTableWidgetItem("No charts yet")
        empty.setForeground(QColor(MUTED_TEXT))
        table.setItem(0, 0, empty)
        table.setItem(0, 1, QTableWidgetItem(""))
        table.setItem(0, 2, QTableWidgetItem(""))
        _size_progress_columns(table)
        return table

    for row_index, chart in enumerate(charts):
        chart_item = QTableWidgetItem(chart.label)
        chart_item.setData(_ROLE_CHART_KEY, (chart.characteristic, chart.difficulty))
        chart_item.setToolTip(chart.label)
        table.setItem(row_index, 0, chart_item)
        _set_progress_source_cell(
            table,
            row_index,
            _PROGRESS_PC_COLUMN,
            chart.pc,
            difficulty=chart.difficulty,
            clear_goal=clear_goal,
            require_screenshot=require_screenshot,
            place=chart.pc_place,
            screenshot=chart.pc_screenshot,
        )
        _set_progress_source_cell(
            table,
            row_index,
            _PROGRESS_QUEST_COLUMN,
            chart.quest,
            difficulty=chart.difficulty,
            clear_goal=clear_goal,
            require_screenshot=require_screenshot,
            place=chart.quest_place,
            screenshot=chart.quest_screenshot,
        )
    _size_progress_columns(table)
    return table


def _score_history_chart(parent: QWidget, rows: list[ClearHistorySnapshot]) -> QWidget:
    """Build a PC / Quest score-over-time chart for one chart key."""
    pc_x, pc_y = _history_series(rows, "pc")
    quest_x, quest_y = _history_series(rows, "quest")
    if not pc_x and not quest_x:
        empty = QLabel("No score snapshots for this chart yet.", parent)
        empty.setAlignment(Qt.AlignmentFlag.AlignCenter)
        empty.setStyleSheet(f"color: {MUTED_TEXT};")
        empty.setWordWrap(True)
        empty.setMinimumHeight(_HISTORY_CHART_MIN_HEIGHT)
        return empty

    fig = themed_figure(figsize=(4.2, 2.3), layout="constrained")
    ax = themed_axes(fig, 111)
    series = (
        ("PC", pc_x, pc_y, _PC_LINE_COLOR),
        ("Quest", quest_x, quest_y, _QUEST_LINE_COLOR),
    )
    for label, xs, ys, color in series:
        if not xs:
            continue
        ax.plot(
            mdates.date2num(xs),
            ys,
            color=color,
            marker="o",
            linestyle="-",
            linewidth=CHART_LINEWIDTH,
            markersize=CHART_MARKERSIZE,
            markerfacecolor=color,
            markeredgecolor=color,
            label=label,
            alpha=0.95,
        )
    ax.xaxis.set_major_formatter(mdates.DateFormatter("%d.%m.%Y"))
    ax.tick_params(axis="x", labelrotation=25)
    ax.set_ylabel("Score")
    if sum(1 for _label, xs, _ys, _color in series if xs) > 1:
        ax.legend(loc="best")
    apply_theme(fig, ax)
    finish_chart_layout(fig)
    canvas = create_chart_canvas(fig)
    canvas.setParent(parent)
    return canvas


def _score_history_table(parent: QWidget, rows: list[ClearHistorySnapshot]) -> QWidget:
    """Build a read-only table of sync snapshots for one chart."""
    if not rows:
        empty = QLabel("No score history yet — sync after a clear improves.", parent)
        empty.setStyleSheet(f"color: {MUTED_TEXT};")
        empty.setWordWrap(True)
        return empty

    table = QTableWidget(parent)
    headers = ["Observed", "Source", "Rank", "Full Combo", "Score", "Plays"]
    table.setColumnCount(len(headers))
    table.setHorizontalHeaderLabels(headers)
    table.setRowCount(len(rows))
    _configure_table(table, stretch_columns=(0,))
    for row_index, snap in enumerate(rows):
        values = (
            _format_history_observed_at(snap.observed_at),
            snap.source.upper() if snap.source in {"pc", "quest"} else snap.source,
            snap.rank_name,
            "Full Combo" if snap.full_combo else "—",
            _format_score(snap.high_score) if snap.high_score > 0 else "—",
            str(snap.play_count),
        )
        for column, value in enumerate(values):
            item = QTableWidgetItem(value)
            if value == "—" or column in {0, 1, 5}:
                item.setForeground(QColor(MUTED_TEXT))
            else:
                item.setForeground(QColor(SELECTION_TEXT))
            table.setItem(row_index, column, item)
    return table


def _set_progress_source_cell(
    table: QTableWidget,
    row_index: int,
    column: int,
    state: SourceClearState | None,
    *,
    difficulty: int,
    clear_goal: str,
    require_screenshot: bool,
    place: int | None,
    screenshot: Path | None,
) -> None:
    """Fill one PC/Quest progress cell with rank, place, and optional screenshot button."""
    value = _progress_source_text(state, place, with_score=True)
    item = QTableWidgetItem(value)
    item.setToolTip(value)
    _style_result_item(
        item,
        state,
        difficulty=difficulty,
        clear_goal=clear_goal,
        require_screenshot=require_screenshot,
    )
    result_text = _clear_result_text(state, with_score=True)
    if state is not None and state.is_new:
        result_text = f"{result_text}  ●"
    if result_text == "—" and format_place_mark(place) is not None:
        result_text = ""
    table.setItem(row_index, column, item)
    widget = _progress_source_widget(
        table,
        row_index,
        item,
        result_text=result_text,
        place=place,
        screenshot=screenshot,
    )
    item.setText("")
    table.setCellWidget(row_index, column, widget)


def _size_progress_columns(table: QTableWidget) -> None:
    """Size Chart/PC/Quest from content, then let PC/Quest share leftover width."""
    header = table.horizontalHeader()
    header.setMinimumSectionSize(96)
    for column in range(table.columnCount()):
        header.setSectionResizeMode(column, QHeaderView.ResizeMode.ResizeToContents)
    table.resizeColumnsToContents()
    header.setSectionResizeMode(0, QHeaderView.ResizeMode.Interactive)
    header.resizeSection(0, max(table.columnWidth(0), _PROGRESS_CHART_MIN_WIDTH))
    for column in (_PROGRESS_PC_COLUMN, _PROGRESS_QUEST_COLUMN):
        width = max(table.columnWidth(column), _PROGRESS_SCORE_MIN_WIDTH)
        header.setSectionResizeMode(column, QHeaderView.ResizeMode.Interactive)
        header.resizeSection(column, width)
        header.setSectionResizeMode(column, QHeaderView.ResizeMode.Stretch)


def _source_badge_label(parent: QWidget, text: str, color: str) -> QLabel:
    label = QLabel(text, parent)
    label.setAlignment(Qt.AlignmentFlag.AlignCenter)
    label.setStyleSheet(
        f"""
        QLabel {{
            background-color: {color};
            color: #ffffff;
            border-radius: 4px;
            padding: 2px 8px;
            font-weight: 600;
        }}
        """
    )
    return label


def _status_color(status: str) -> str:
    if status == "Imported":
        return BUTTON_SUCCESS_BG
    if status == "Skipped":
        return _CAUTION
    if status in {"Rejected", "Cancelled"}:
        return BUTTON_DANGER_BG
    return MUTED_TEXT


def _style_result_item(
    item: QTableWidgetItem,
    state: SourceClearState | None,
    *,
    difficulty: int,
    clear_goal: str,
    require_screenshot: bool = False,
) -> None:
    if state is None:
        item.setForeground(QColor(MUTED_TEXT))
        return
    font = item.font()
    font.setWeight(QFont.Weight.DemiBold)
    item.setFont(font)
    kind = clear_status_kind(
        difficulty=difficulty,
        rank_name=state.rank_name,
        full_combo=state.full_combo,
        goal=clear_goal,
        require_screenshot=require_screenshot,
        has_screenshot=state.has_screenshot,
    )
    if kind == "perfect":
        item.setForeground(QColor(BUTTON_SUCCESS_BG))
    elif kind == "done":
        item.setForeground(QColor(BRAND_INK))
    elif kind == "short":
        item.setForeground(QColor(_CAUTION if state.is_ss else BUTTON_DANGER_BG))
    else:
        item.setForeground(QColor(MUTED_TEXT))
    if state.is_new:
        item.setText(f"{item.text()}  ●")
        item.setToolTip(new_clear_tooltip())
