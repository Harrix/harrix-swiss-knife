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
from harrix_swiss_knife.apps.common.ui_chrome import (
    BUTTON_DANGER_BG,
    BUTTON_SUCCESS_BG,
    MUTED_TEXT,
    SELECTION_BORDER,
)
from harrix_swiss_knife.beat_saber_saves.chart_order import chart_label, is_ss_rank
from harrix_swiss_knife.qt_lucide_icon import apply_lucide_dialog_buttons, create_lucide_icon

if TYPE_CHECKING:
    from pathlib import Path

    from harrix_swiss_knife.apps.beat_saber.database_manager import (
        ChartProgressRow,
        ClearDetail,
        DatabaseManager,
        PackSongSummary,
        SourceClearState,
    )

_ROLE_LEVEL_ID = Qt.ItemDataRole.UserRole
_COVER_EDGE = 160
_THUMB_EDGE = 56
_CAUTION = "#c47d1a"
_HISTORY_RESULT_COLUMN = 2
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
    ) -> None:
        """Build the album songs dialog for `pack`."""
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self._db_manager = db_manager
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
        dialog = SongDetailDialog(self, db_manager=self._db_manager, level_id=level_id)
        dialog.exec()


class SongDetailDialog(QDialog):
    """Modal dialog with cover, PC/Quest clears matrix, and recent history."""

    def __init__(
        self,
        parent: QWidget | None,
        *,
        db_manager: DatabaseManager,
        level_id: str,
    ) -> None:
        """Build the song detail dialog for `level_id`."""
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        detail = db_manager.song_detail(level_id)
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
        self.setMinimumSize(780, 560)
        self.resize(980, 720)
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
            "Green = SS + Full Combo · Amber = SS without Full Combo · "
            "Red = not SS or missing Full Combo · — = not cleared",
            self,
        )
        legend.setWordWrap(True)
        legend.setStyleSheet(f"color: {MUTED_TEXT};")
        meta.addWidget(legend)
        meta.addStretch(1)
        header.addLayout(meta, stretch=1)
        root.addLayout(header)

        root.addWidget(_section_title(self, "Clears"))
        progress = _progress_table(self, detail.charts)
        progress.setMinimumHeight(180)
        root.addWidget(progress, stretch=3)

        root.addWidget(_section_title(self, "Recent history"))
        history = _history_table(self, detail.history)
        history.setMinimumHeight(160)
        root.addWidget(history, stretch=2)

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


def _configure_table(table: QTableWidget, *, stretch_column: int) -> None:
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
    header.setSectionResizeMode(stretch_column, QHeaderView.ResizeMode.Stretch)
    header.setStretchLastSection(False)


def _format_observed(value: str) -> str:
    text = value.strip()
    if not text:
        return "—"
    normalized = text.replace("Z", "+00:00")
    try:
        when = datetime.fromisoformat(normalized)
    except ValueError:
        if "T" in text:
            return text.replace("T", " ", 1)[:19]
        return text
    return when.strftime("%Y-%m-%d %H:%M")


def _format_score(score: int) -> str:
    return f"{score:,}"


def _history_table(parent: QWidget, rows: tuple[ClearDetail, ...]) -> QTableWidget:
    table = QTableWidget(parent)
    headers = ["Source", "Chart", "Result", "Score", "Plays", "Observed"]
    table.setColumnCount(len(headers))
    table.setHorizontalHeaderLabels(headers)
    table.setRowCount(max(len(rows), 1))
    _configure_table(table, stretch_column=1)

    if not rows:
        empty = QTableWidgetItem("No history yet")
        empty.setForeground(QColor(MUTED_TEXT))
        table.setItem(0, 0, empty)
        for column in range(1, len(headers)):
            table.setItem(0, column, QTableWidgetItem(""))
        return table

    muted = QColor(MUTED_TEXT)
    for row_index, row in enumerate(rows):
        result = f"{row.rank_name} Full Combo" if row.full_combo else f"{row.rank_name} ·"
        if row.source == "pc":
            source_label = "PC"
        elif row.source == "quest":
            source_label = "Quest"
        else:
            source_label = row.source
        values = (
            source_label,
            chart_label(row.characteristic, row.difficulty),
            result,
            _format_score(row.high_score),
            str(row.play_count),
            _format_observed(row.observed_at),
        )
        for column, value in enumerate(values):
            item = QTableWidgetItem(value)
            if column == _HISTORY_RESULT_COLUMN:
                if is_ss_rank(row.rank_name) and row.full_combo:
                    item.setForeground(QColor(BUTTON_SUCCESS_BG))
                    font = item.font()
                    font.setWeight(QFont.Weight.DemiBold)
                    item.setFont(font)
                elif not is_ss_rank(row.rank_name):
                    item.setForeground(QColor(BUTTON_DANGER_BG))
                    font = item.font()
                    font.setWeight(QFont.Weight.DemiBold)
                    item.setFont(font)
                elif not row.full_combo:
                    item.setForeground(QColor(_CAUTION))
                    font = item.font()
                    font.setWeight(QFont.Weight.DemiBold)
                    item.setFont(font)
            elif column in {3, 4, 5}:
                item.setForeground(muted)
            if row.is_new and column == 0:
                item.setToolTip("New on latest sync")
            table.setItem(row_index, column, item)
    return table


def _load_cover_pixmap(path: Path | None, edge: int) -> QPixmap:
    if path is not None and path.is_file():
        pixmap = QPixmap(str(path))
        if not pixmap.isNull():
            return pixmap.scaled(
                edge,
                edge,
                Qt.AspectRatioMode.KeepAspectRatioByExpanding,
                Qt.TransformationMode.SmoothTransformation,
            )
    return create_lucide_icon("disc-3", edge, color=SELECTION_BORDER).pixmap(QSize(edge, edge))


def _progress_table(parent: QWidget, charts: tuple[ChartProgressRow, ...]) -> QTableWidget:
    table = QTableWidget(parent)
    headers = ["Chart", "PC", "Quest"]
    table.setColumnCount(len(headers))
    table.setHorizontalHeaderLabels(headers)
    table.setRowCount(max(len(charts), 1))
    _configure_table(table, stretch_column=0)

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
                _style_result_item(item, chart.pc)
            elif column == _PROGRESS_QUEST_COLUMN:
                _style_result_item(item, chart.quest)
            table.setItem(row_index, column, item)
    return table


def _section_title(parent: QWidget, text: str) -> QLabel:
    label = QLabel(text, parent)
    font = label.font()
    font.setBold(True)
    label.setFont(font)
    return label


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


def _style_result_item(item: QTableWidgetItem, state: SourceClearState | None) -> None:
    if state is None:
        item.setForeground(QColor(MUTED_TEXT))
        return
    font = item.font()
    font.setWeight(QFont.Weight.DemiBold)
    item.setFont(font)
    if state.is_ss and state.full_combo:
        item.setForeground(QColor(BUTTON_SUCCESS_BG))
    elif not state.is_ss:
        item.setForeground(QColor(BUTTON_DANGER_BG))
    else:
        item.setForeground(QColor(_CAUTION))
    if state.is_new:
        item.setToolTip("New on latest sync")
