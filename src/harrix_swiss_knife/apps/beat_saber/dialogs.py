"""Album and song detail dialogs for the Beat Saber tracker."""

from __future__ import annotations

from datetime import datetime
from typing import TYPE_CHECKING

from PySide6.QtCore import QSize, Qt
from PySide6.QtGui import QColor, QFont, QIcon, QPixmap
from PySide6.QtWidgets import (
    QAbstractItemView,
    QDialog,
    QDialogButtonBox,
    QHBoxLayout,
    QHeaderView,
    QLabel,
    QListWidget,
    QListWidgetItem,
    QSizePolicy,
    QTableWidget,
    QTableWidgetItem,
    QVBoxLayout,
    QWidget,
)

from harrix_swiss_knife import qt_modality
from harrix_swiss_knife.apps.beat_saber import covers
from harrix_swiss_knife.apps.beat_saber.cover_pixmaps import new_clear_tooltip, square_cover_pixmap
from harrix_swiss_knife.apps.common.ui_chrome import (
    BRAND_INK,
    BUTTON_DANGER_BG,
    BUTTON_SUCCESS_BG,
    MUTED_TEXT,
    SELECTION_BORDER,
    SELECTION_TEXT,
)
from harrix_swiss_knife.beat_saber_saves.clear_goal import CLEAR_GOAL_DEFAULT, clear_status_kind
from harrix_swiss_knife.qt_lucide_icon import apply_lucide_dialog_buttons

if TYPE_CHECKING:
    from collections.abc import Callable
    from pathlib import Path

    from harrix_swiss_knife.apps.beat_saber.covers import MissingSongCover
    from harrix_swiss_knife.apps.beat_saber.database_manager import (
        ChartProgressRow,
        ClearHistorySnapshot,
        DatabaseManager,
        PackSongSummary,
        SourceClearState,
    )

_ROLE_LEVEL_ID = Qt.ItemDataRole.UserRole
_COVER_EDGE = 160
_THUMB_EDGE = 56
_CAUTION = "#c47d1a"
_PROGRESS_PC_COLUMN = 1
_PROGRESS_QUEST_COLUMN = 2


class AlbumSongsDialog(QDialog):
    """Modal dialog listing songs in one pack; opens song detail on activate."""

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


class SongDetailDialog(QDialog):
    """Modal dialog with cover and PC/Quest clears matrix."""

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

        self.setWindowTitle(detail.title)
        self.setMinimumSize(720, 560)
        self.resize(820, 720)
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

        progress = _progress_table(self, detail.charts, clear_goal=goal)
        root.addWidget(progress, stretch=1)

        history_title = QLabel("Score history", self)
        history_title_font = history_title.font()
        history_title_font.setBold(True)
        history_title.setFont(history_title_font)
        root.addWidget(history_title)
        history_caption = QLabel(
            "Snapshots from sync when the clear changed (not every in-game attempt).",
            self,
        )
        history_caption.setWordWrap(True)
        history_caption.setStyleSheet(f"color: {MUTED_TEXT};")
        root.addWidget(history_caption)
        history_rows = db_manager.list_song_clear_history(level_id)
        root.addWidget(_score_history_table(self, history_rows), stretch=1)

        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
        buttons.rejected.connect(self.reject)
        buttons.accepted.connect(self.accept)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)


def _clear_result_text(state: SourceClearState | None, *, with_score: bool = False) -> str:
    if state is None:
        return "—"
    result = f"{state.rank_name} Full Combo" if state.full_combo else f"{state.rank_name} ·"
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
    text = value.strip()
    if not text:
        return "—"
    normalized = text.replace("Z", "+00:00")
    try:
        when = datetime.fromisoformat(normalized)
    except ValueError:
        if "T" in text:
            return text.replace("T", " ", 1)[:16]
        return text
    return when.strftime("%d.%m.%Y %H:%M")


def _format_score(score: int) -> str:
    return f"{score:,}"


def _load_cover_pixmap(path: Path | None, edge: int) -> QPixmap:
    return square_cover_pixmap(path, edge)


def _progress_table(
    parent: QWidget,
    charts: tuple[ChartProgressRow, ...],
    *,
    clear_goal: str = CLEAR_GOAL_DEFAULT,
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
        return table

    for row_index, chart in enumerate(charts):
        values = (
            chart.label,
            _clear_result_text(chart.pc, with_score=True),
            _clear_result_text(chart.quest, with_score=True),
        )
        for column, value in enumerate(values):
            item = QTableWidgetItem(value)
            if column == _PROGRESS_PC_COLUMN:
                _style_result_item(item, chart.pc, difficulty=chart.difficulty, clear_goal=clear_goal)
            elif column == _PROGRESS_QUEST_COLUMN:
                _style_result_item(item, chart.quest, difficulty=chart.difficulty, clear_goal=clear_goal)
            table.setItem(row_index, column, item)
    return table


def _score_history_table(parent: QWidget, rows: list[ClearHistorySnapshot]) -> QWidget:
    """Build a read-only table of sync snapshots for one song."""
    if not rows:
        empty = QLabel("No score history yet — sync after a clear improves.", parent)
        empty.setStyleSheet(f"color: {MUTED_TEXT};")
        empty.setWordWrap(True)
        return empty

    table = QTableWidget(parent)
    headers = ["Observed", "Source", "Chart", "Rank", "Full Combo", "Score", "Plays"]
    table.setColumnCount(len(headers))
    table.setHorizontalHeaderLabels(headers)
    table.setRowCount(len(rows))
    _configure_table(table, stretch_columns=(2,))
    for row_index, snap in enumerate(rows):
        values = (
            _format_history_observed_at(snap.observed_at),
            snap.source.upper() if snap.source in {"pc", "quest"} else snap.source,
            snap.chart_label,
            snap.rank_name,
            "Full Combo" if snap.full_combo else "—",
            _format_score(snap.high_score) if snap.high_score > 0 else "—",
            str(snap.play_count),
        )
        for column, value in enumerate(values):
            item = QTableWidgetItem(value)
            if value == "—" or column in {0, 1, 6}:
                item.setForeground(QColor(MUTED_TEXT))
            else:
                item.setForeground(QColor(SELECTION_TEXT))
            table.setItem(row_index, column, item)
    return table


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


def _style_result_item(
    item: QTableWidgetItem,
    state: SourceClearState | None,
    *,
    difficulty: int,
    clear_goal: str,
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
