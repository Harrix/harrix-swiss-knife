"""Album and song detail dialogs for the Beat Saber tracker."""

from __future__ import annotations

from typing import TYPE_CHECKING

from PySide6.QtCore import QSize, Qt
from PySide6.QtGui import QColor, QIcon, QPixmap
from PySide6.QtWidgets import (
    QAbstractItemView,
    QDialog,
    QDialogButtonBox,
    QHBoxLayout,
    QLabel,
    QListWidget,
    QListWidgetItem,
    QTableWidget,
    QTableWidgetItem,
    QVBoxLayout,
    QWidget,
)

from harrix_swiss_knife import qt_modality
from harrix_swiss_knife.apps.beat_saber import covers
from harrix_swiss_knife.apps.common.ui_chrome import (
    BRAND_INK,
    BUTTON_DANGER_BG,
    BUTTON_SUCCESS_BG,
    MUTED_TEXT,
    SELECTION_BORDER,
)
from harrix_swiss_knife.beat_saber_saves.chart_order import characteristic_display_name, is_ss_rank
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
_HISTORY_RANK_COLUMN = 2
_HISTORY_FC_COLUMN = 3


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
        self.resize(860, 640)
        root = QVBoxLayout(self)

        header = QHBoxLayout()
        cover = QLabel(self)
        cover.setFixedSize(_COVER_EDGE, _COVER_EDGE)
        cover.setAlignment(Qt.AlignmentFlag.AlignCenter)
        cover_path = covers.resolve_cached_song_cover(db_manager.db_path, detail.level_id)
        cover.setPixmap(_load_cover_pixmap(cover_path, _COVER_EDGE))
        header.addWidget(cover)

        meta = QVBoxLayout()
        title = QLabel(detail.title, self)
        title.setWordWrap(True)
        title_font = title.font()
        title_font.setPointSize(title_font.pointSize() + 4)
        title_font.setBold(True)
        title.setFont(title_font)
        meta.addWidget(title)
        pack_line = detail.pack or "—"
        meta.addWidget(QLabel(f"Pack: {pack_line}", self))
        meta.addWidget(QLabel(f"level_id: {detail.level_id}", self))
        new_pc = any(row.pc is not None and row.pc.is_new for row in detail.charts)
        new_quest = any(row.quest is not None and row.quest.is_new for row in detail.charts)
        if new_pc or new_quest:
            badges = QHBoxLayout()
            if new_pc:
                badges.addWidget(_source_badge_label(self, "PC", SELECTION_BORDER))
            if new_quest:
                badges.addWidget(_source_badge_label(self, "Quest", BUTTON_DANGER_BG))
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

        root.addWidget(QLabel("Clears (PC · Quest)", self))
        root.addWidget(_progress_table(self, detail.charts), stretch=3)

        history_pc = tuple(row for row in detail.history if row.source == "pc")
        history_quest = tuple(row for row in detail.history if row.source == "quest")
        history_row = QHBoxLayout()
        pc_col = QVBoxLayout()
        pc_col.addWidget(QLabel("Recent history · PC", self))
        pc_col.addWidget(_history_table(self, history_pc), stretch=1)
        quest_col = QVBoxLayout()
        quest_col.addWidget(QLabel("Recent history · Quest", self))
        quest_col.addWidget(_history_table(self, history_quest), stretch=1)
        history_row.addLayout(pc_col, stretch=1)
        history_row.addLayout(quest_col, stretch=1)
        root.addLayout(history_row, stretch=2)

        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
        buttons.rejected.connect(self.reject)
        buttons.accepted.connect(self.accept)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)


def _fc_text(state: SourceClearState | None) -> str:
    if state is None:
        return "—"
    return "Full Combo" if state.full_combo else "—"


def _history_table(parent: QWidget, rows: tuple[ClearDetail, ...]) -> QTableWidget:
    table = QTableWidget(parent)
    headers = ["Mode", "Diff", "Rank", "Full Combo", "Score", "Plays", "Observed", ""]
    table.setColumnCount(len(headers))
    table.setHorizontalHeaderLabels(headers)
    table.setRowCount(len(rows))
    table.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
    table.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
    table.verticalHeader().setVisible(False)
    muted = QColor(MUTED_TEXT)
    for row_index, row in enumerate(rows):
        values = (
            characteristic_display_name(row.characteristic) or "Standard",
            row.difficulty_name,
            row.rank_name,
            "Full Combo" if row.full_combo else "—",
            str(row.high_score),
            str(row.play_count),
            row.observed_at,
            _new_badge_text(row),
        )
        for column, value in enumerate(values):
            item = QTableWidgetItem(value)
            if column == _HISTORY_RANK_COLUMN:
                if is_ss_rank(row.rank_name) and row.full_combo:
                    item.setForeground(QColor(BUTTON_SUCCESS_BG))
                elif not is_ss_rank(row.rank_name):
                    item.setForeground(QColor(BUTTON_DANGER_BG))
                elif not row.full_combo:
                    item.setForeground(QColor(_CAUTION))
            elif column == _HISTORY_FC_COLUMN and not row.full_combo:
                item.setForeground(muted)
            elif row.is_new and column == len(values) - 1:
                item.setBackground(QColor(_new_badge_color(row)))
                item.setForeground(QColor("#ffffff"))
                item.setTextAlignment(Qt.AlignmentFlag.AlignCenter)
            table.setItem(row_index, column, item)
    table.resizeColumnsToContents()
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


def _new_badge_color(row: ClearDetail) -> str:
    if row.source == "pc":
        return SELECTION_BORDER
    if row.source == "quest":
        return BUTTON_DANGER_BG
    return BRAND_INK


def _new_badge_text(row: ClearDetail) -> str:
    if not row.is_new:
        return ""
    if row.source == "pc":
        return "PC"
    if row.source == "quest":
        return "Quest"
    return ""


def _progress_table(parent: QWidget, charts: tuple[ChartProgressRow, ...]) -> QTableWidget:
    table = QTableWidget(parent)
    headers = ["Mode", "Diff", "PC", "Full Combo", "Quest", "Full Combo"]
    table.setColumnCount(len(headers))
    table.setHorizontalHeaderLabels(headers)
    table.setRowCount(len(charts))
    table.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
    table.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
    table.verticalHeader().setVisible(False)
    for row_index, chart in enumerate(charts):
        values = (
            characteristic_display_name(chart.characteristic) or "Standard",
            chart.difficulty_name,
            _rank_text(chart.pc),
            _fc_text(chart.pc),
            _rank_text(chart.quest),
            _fc_text(chart.quest),
        )
        for column, value in enumerate(values):
            item = QTableWidgetItem(value)
            if column in {2, 3}:
                _style_progress_item(item, chart.pc, column=column)
            elif column in {4, 5}:
                _style_progress_item(item, chart.quest, column=column)
            table.setItem(row_index, column, item)
    table.resizeColumnsToContents()
    return table


def _rank_text(state: SourceClearState | None) -> str:
    if state is None:
        return "—"
    return state.rank_name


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


def _style_progress_item(item: QTableWidgetItem, state: SourceClearState | None, *, column: int) -> None:
    if state is None:
        item.setForeground(QColor(MUTED_TEXT))
        return
    if column in {2, 4}:
        if state.is_ss and state.full_combo:
            item.setForeground(QColor(BUTTON_SUCCESS_BG))
        elif not state.is_ss:
            item.setForeground(QColor(BUTTON_DANGER_BG))
        else:
            item.setForeground(QColor(_CAUTION))
    elif column in {3, 5}:
        if state.full_combo:
            item.setForeground(QColor(BUTTON_SUCCESS_BG))
        else:
            item.setForeground(QColor(BUTTON_DANGER_BG))
    if state.is_new:
        item.setToolTip("New on latest sync")
