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
    MUTED_TEXT,
    SELECTION_BORDER,
)
from harrix_swiss_knife.qt_lucide_icon import apply_lucide_dialog_buttons, create_lucide_icon

if TYPE_CHECKING:
    from pathlib import Path

    from harrix_swiss_knife.apps.beat_saber.database_manager import (
        ClearDetail,
        DatabaseManager,
        PackSongSummary,
    )

_ROLE_LEVEL_ID = Qt.ItemDataRole.UserRole
_COVER_EDGE = 160
_THUMB_EDGE = 56
_FC_COLUMN = 4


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
        self.resize(640, 520)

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
        item.setSizeHint(QSize(200, _THUMB_EDGE + 18))
        self.list_widget.addItem(item)

    def _open_song(self, item: QListWidgetItem) -> None:
        level_id = item.data(_ROLE_LEVEL_ID)
        if not isinstance(level_id, str) or not level_id:
            return
        dialog = SongDetailDialog(self, db_manager=self._db_manager, level_id=level_id)
        dialog.exec()


class SongDetailDialog(QDialog):
    """Modal dialog with cover, clears, and recent history for one song."""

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
        self.resize(720, 560)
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
        new_pc = any(row.is_new and row.source == "pc" for row in detail.clears)
        new_quest = any(row.is_new and row.source == "quest" for row in detail.clears)
        if new_pc or new_quest:
            badges = QHBoxLayout()
            if new_pc:
                badges.addWidget(_source_badge_label(self, "PC", SELECTION_BORDER))
            if new_quest:
                badges.addWidget(_source_badge_label(self, "Quest", BUTTON_DANGER_BG))
            badges.addStretch(1)
            meta.addLayout(badges)
        meta.addStretch(1)
        header.addLayout(meta, stretch=1)
        root.addLayout(header)

        root.addWidget(QLabel("Clears", self))
        clears_table = _clears_table(self, detail.clears)
        root.addWidget(clears_table, stretch=2)

        root.addWidget(QLabel("Recent history", self))
        history_table = _clears_table(self, detail.history)
        root.addWidget(history_table, stretch=2)

        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
        buttons.rejected.connect(self.reject)
        buttons.accepted.connect(self.accept)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)


def _clears_table(parent: QWidget, rows: tuple[ClearDetail, ...]) -> QTableWidget:
    table = QTableWidget(parent)
    headers = ["Mode", "Diff", "Source", "Rank", "FC", "Score", "Plays", "Observed", "New"]
    table.setColumnCount(len(headers))
    table.setHorizontalHeaderLabels(headers)
    table.setRowCount(len(rows))
    table.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
    table.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
    table.verticalHeader().setVisible(False)
    muted = QColor(MUTED_TEXT)
    for r, row in enumerate(rows):
        values = (
            row.characteristic,
            row.difficulty_name,
            row.source,
            row.rank_name,
            "yes" if row.full_combo else "—",
            str(row.high_score),
            str(row.play_count),
            row.observed_at,
            _new_badge_text(row),
        )
        for c, value in enumerate(values):
            item = QTableWidgetItem(value)
            if row.is_new and c == len(values) - 1:
                item.setBackground(QColor(_new_badge_color(row)))
                item.setForeground(QColor("#ffffff"))
                item.setTextAlignment(Qt.AlignmentFlag.AlignCenter)
            elif not row.full_combo and c == _FC_COLUMN:
                item.setForeground(muted)
            table.setItem(r, c, item)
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
    return "New"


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
