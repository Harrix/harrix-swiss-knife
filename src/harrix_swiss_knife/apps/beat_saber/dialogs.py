"""Album and song detail dialogs for the Beat Saber tracker."""

from __future__ import annotations

from datetime import datetime
from typing import TYPE_CHECKING

import matplotlib.dates as mdates
import matplotlib.pyplot as plt
from matplotlib.backends.backend_qtagg import FigureCanvasQTAgg as FigureCanvas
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
_ROLE_CHART_KEY = Qt.ItemDataRole.UserRole
_COVER_EDGE = 160
_THUMB_EDGE = 56
_CAUTION = "#c47d1a"
_PROGRESS_PC_COLUMN = 1
_PROGRESS_QUEST_COLUMN = 2
_HISTORY_CHART_MIN_HEIGHT = 180
_CHART_KEY_PARTS = 2
_PC_LINE_COLOR = SELECTION_BORDER
_QUEST_LINE_COLOR = BUTTON_DANGER_BG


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
    """Modal dialog with cover, clears matrix, and per-chart score history."""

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
    when = _parse_observed_at(value)
    if when is None:
        text = value.strip()
        return text or "—"
    return when.strftime("%d.%m.%Y %H:%M")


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


def _parse_observed_at(value: str) -> datetime | None:
    text = value.strip()
    if not text:
        return None
    normalized = text.replace("Z", "+00:00")
    try:
        return datetime.fromisoformat(normalized)
    except ValueError:
        return None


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
            if column == 0:
                item.setData(_ROLE_CHART_KEY, (chart.characteristic, chart.difficulty))
            if column == _PROGRESS_PC_COLUMN:
                _style_result_item(item, chart.pc, difficulty=chart.difficulty, clear_goal=clear_goal)
            elif column == _PROGRESS_QUEST_COLUMN:
                _style_result_item(item, chart.quest, difficulty=chart.difficulty, clear_goal=clear_goal)
            table.setItem(row_index, column, item)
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

    fig = themed_figure(figsize=(5.0, 2.4), layout="constrained")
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
