"""Album detail side panel with Fluent song cards for the Beat Saber tracker."""

from __future__ import annotations

from typing import TYPE_CHECKING

from PySide6.QtCore import QPoint, QRectF, QSize, Qt, Signal
from PySide6.QtGui import QColor, QFont, QFontMetrics, QMouseEvent, QPainter, QPainterPath, QPixmap
from PySide6.QtWidgets import (
    QGridLayout,
    QHBoxLayout,
    QLabel,
    QSizePolicy,
    QToolButton,
    QVBoxLayout,
    QWidget,
)

from harrix_swiss_knife.apps.beat_saber import covers
from harrix_swiss_knife.apps.beat_saber.cover_pixmaps import (
    NEW_CLEAR_BADGE,
    cover_icon_with_badge_slot,
    new_clear_tooltip,
    notification_badge_pad,
    square_cover_pixmap,
)
from harrix_swiss_knife.apps.beat_saber.database_manager import format_card_source, format_place_mark
from harrix_swiss_knife.apps.common.ui_chrome import (
    BRAND_INK,
    BUTTON_DANGER_BG,
    BUTTON_SUCCESS_BG,
    MUTED_TEXT,
)
from harrix_swiss_knife.apps.common.widgets.selectable_image_gallery import RasterPathLightboxDialog
from harrix_swiss_knife.beat_saber_saves.clear_goal import CLEAR_GOAL_DEFAULT, clear_status_kind
from harrix_swiss_knife.fluent.theme import bind_theme, fluent_font
from harrix_swiss_knife.fluent.tokens import (
    ICON_SIZE,
    RADIUS_CONTROL,
    SPACE_L,
    SPACE_M,
    SPACE_S,
    SPACE_XS,
    TYPE_BODY,
    TYPE_CAPTION,
)
from harrix_swiss_knife.fluent.widgets.card_base import FluentInteractiveCard
from harrix_swiss_knife.fluent.widgets.views import FluentScrollArea
from harrix_swiss_knife.qt_lucide_icon import create_lucide_icon

if TYPE_CHECKING:
    from pathlib import Path

    from harrix_swiss_knife.apps.beat_saber.database_manager import (
        ChartProgressRow,
        DatabaseManager,
        PackSongSummary,
        SourceClearState,
    )

_COVER_EDGE = 72
_COVER_SLOT = _COVER_EDGE + notification_badge_pad(_COVER_EDGE)
_PACK_COVER_EDGE = 96
_PACK_COVER_SLOT = _PACK_COVER_EDGE + notification_badge_pad(_PACK_COVER_EDGE)
_CARD_MIN_HEIGHT = 96
_CAUTION = "#c47d1a"
# Shared grid mins so PC / Quest columns line up across song cards.
_MODE_COLUMN_SAMPLE = "360 Degree Expert+"
_SOURCE_COLUMN_SAMPLE = "SS Full Combo · #0000000"
_PLACE_SHOT_BUTTON = 16
_PLACE_SHOT_ICON = 12


class AlbumDetailPanel(QWidget):
    """Right-hand album panel: pack header plus Fluent song cards."""

    song_activated = Signal(str)

    def __init__(self, parent: QWidget | None = None) -> None:
        """Create an empty album detail panel."""
        super().__init__(parent)
        self._db_manager: DatabaseManager | None = None
        self._pack = ""
        self._clear_goal = CLEAR_GOAL_DEFAULT
        self._require_screenshot = False
        self.setMinimumWidth(360)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)

        root = QVBoxLayout(self)
        root.setContentsMargins(0, 0, 0, 0)
        root.setSpacing(SPACE_M)

        self._empty = QLabel("Select an album to see songs and clears.", self)
        self._empty.setWordWrap(True)
        self._empty.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._empty.setStyleSheet(f"color: {MUTED_TEXT}; padding: 24px;")
        root.addWidget(self._empty, stretch=1)

        self._content = QWidget(self)
        self._content.setVisible(False)
        content_layout = QVBoxLayout(self._content)
        content_layout.setContentsMargins(0, 0, 0, 0)
        content_layout.setSpacing(SPACE_M)

        header = QHBoxLayout()
        header.setSpacing(SPACE_M)
        self._pack_cover = QLabel(self._content)
        self._pack_cover.setFixedSize(_PACK_COVER_SLOT, _PACK_COVER_SLOT)
        self._pack_cover.setAlignment(Qt.AlignmentFlag.AlignCenter)
        header.addWidget(self._pack_cover)
        meta = QVBoxLayout()
        meta.setSpacing(SPACE_XS)
        self._pack_title = QLabel(self._content)
        self._pack_title.setWordWrap(True)
        title_font = self._pack_title.font()
        title_font.setBold(True)
        title_font.setPointSize(title_font.pointSize() + 2)
        self._pack_title.setFont(title_font)
        meta.addWidget(self._pack_title)
        self._pack_subtitle = QLabel(self._content)
        self._pack_subtitle.setStyleSheet(f"color: {MUTED_TEXT};")
        self._pack_subtitle.setWordWrap(True)
        meta.addWidget(self._pack_subtitle)
        meta.addStretch(1)
        header.addLayout(meta, stretch=1)
        content_layout.addLayout(header)

        self._scroll = FluentScrollArea(self._content)
        self._songs_host = QWidget(self._scroll)
        self._songs_layout = QVBoxLayout(self._songs_host)
        self._songs_layout.setContentsMargins(0, 0, SPACE_S, 0)
        self._songs_layout.setSpacing(SPACE_S)
        self._songs_layout.addStretch(1)
        self._scroll.setWidget(self._songs_host)
        content_layout.addWidget(self._scroll, stretch=1)
        root.addWidget(self._content, stretch=1)

    def clear(self) -> None:
        """Show the empty state and drop the current pack."""
        self._pack = ""
        self._clear_song_cards()
        self._content.setVisible(False)
        self._empty.setVisible(True)

    def current_pack(self) -> str:
        """Return the pack currently shown, or an empty string."""
        return self._pack

    def set_clear_goal(self, goal: str) -> None:
        """Set how clears are colored on song cards (applied on the next `set_pack`)."""
        self._clear_goal = goal or CLEAR_GOAL_DEFAULT

    def set_pack(self, pack: str, db_manager: DatabaseManager) -> None:
        """Load songs for `pack` into Fluent cards."""
        self._db_manager = db_manager
        self._pack = pack
        songs = db_manager.list_pack_songs(pack)
        self._empty.setVisible(False)
        self._content.setVisible(True)
        self._pack_title.setText(pack)
        new_count = sum(1 for song in songs if song.is_new)
        subtitle = f"{len(songs)} songs"
        if new_count:
            subtitle = f"{subtitle} · {new_count} new"
            self._pack_subtitle.setToolTip(new_clear_tooltip())
        else:
            self._pack_subtitle.setToolTip("")
        self._pack_subtitle.setText(subtitle)
        cover_path = covers.resolve_cached_pack_cover(
            db_manager.db_path,
            pack,
            [song.level_id for song in songs],
        )
        pack_cover = cover_icon_with_badge_slot(
            _cover_pixmap(cover_path, _PACK_COVER_EDGE),
            show_badge=bool(new_count),
        )
        self._pack_cover.setPixmap(pack_cover)
        self._pack_cover.setToolTip(new_clear_tooltip() if new_count else "")
        self._clear_song_cards()
        for song in songs:
            card = AlbumSongCard(
                song,
                db_manager.db_path,
                self._songs_host,
                clear_goal=self._clear_goal,
                require_screenshot=self._require_screenshot,
            )
            card.clicked.connect(lambda level_id=song.level_id: self.song_activated.emit(level_id))
            self._songs_layout.insertWidget(self._songs_layout.count() - 1, card)

    def set_require_screenshot(self, *, require_screenshot: bool) -> None:
        """Set whether a missing screenshot keeps a clear below the goal."""
        self._require_screenshot = bool(require_screenshot)

    def _clear_song_cards(self) -> None:
        while self._songs_layout.count() > 1:
            item = self._songs_layout.takeAt(0)
            widget = item.widget()
            if widget is not None:
                widget.deleteLater()


class AlbumSongCard(FluentInteractiveCard):
    """Song card with cover and a PC / Quest chart progress grid."""

    def __init__(
        self,
        song: PackSongSummary,
        db_path: Path,
        parent: QWidget | None = None,
        *,
        clear_goal: str = CLEAR_GOAL_DEFAULT,
        require_screenshot: bool = False,
    ) -> None:
        """Create a song card for `song`."""
        self._level_id = song.level_id
        super().__init__(parent)
        self.setMinimumHeight(_CARD_MIN_HEIGHT)
        self.setMinimumWidth(320)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Minimum)
        # Soft success wash so New-badge songs stand out beside plain cards.
        self.set_success_tint(enabled=song.is_new)
        bind_theme(self, self.update)

        root = QHBoxLayout(self)
        root.setContentsMargins(SPACE_L, SPACE_M, SPACE_L, SPACE_M)
        root.setSpacing(SPACE_M)

        cover = QLabel(self)
        cover.setFixedSize(_COVER_SLOT, _COVER_SLOT)
        cover.setAlignment(Qt.AlignmentFlag.AlignCenter)
        cover_path = covers.resolve_cached_song_cover(db_path, song.level_id)
        cover_pixmap = cover_icon_with_badge_slot(
            _rounded_cover(cover_path, _COVER_EDGE),
            show_badge=song.is_new,
        )
        if song.is_new:
            cover.setToolTip(new_clear_tooltip())
        cover.setPixmap(cover_pixmap)
        cover.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        root.addWidget(cover, alignment=Qt.AlignmentFlag.AlignTop)

        body = QVBoxLayout()
        body.setSpacing(SPACE_XS)
        title_row = QHBoxLayout()
        title_row.setSpacing(SPACE_S)
        title = QLabel(song.title, self)
        title.setWordWrap(True)
        title.setFont(fluent_font(self.font(), TYPE_BODY, weight=QFont.Weight.DemiBold))
        title.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        title_row.addWidget(title, stretch=1)
        body.addLayout(title_row)
        body.addWidget(
            _ChartProgressGrid(
                song.charts,
                self,
                clear_goal=clear_goal,
                require_screenshot=require_screenshot,
            )
        )
        root.addLayout(body, stretch=1)

        chevron = QLabel(self)
        chevron.setPixmap(create_lucide_icon("chevron-right", ICON_SIZE, color=MUTED_TEXT).pixmap(ICON_SIZE, ICON_SIZE))
        chevron.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        root.addWidget(chevron, alignment=Qt.AlignmentFlag.AlignVCenter)

    def level_id(self) -> str:
        """Return the Beat Saber `level_id` for this card."""
        return self._level_id

    def mousePressEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Ignore presses that land on a place-screenshot button."""
        if _place_screenshot_button_at(self, event.position().toPoint()) is not None:
            event.accept()
            return
        super().mousePressEvent(event)

    def mouseReleaseEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Open the song unless the release landed on a place-screenshot button."""
        if _place_screenshot_button_at(self, event.position().toPoint()) is not None:
            self._pressed = False
            self.update()
            event.accept()
            return
        super().mouseReleaseEvent(event)


class _ChartProgressGrid(QWidget):
    """Two-column PC / Quest chart progress table.

    Mode / PC / Quest use shared minimum column widths so cards in the same
    album list keep those columns vertically aligned.

    """

    def __init__(
        self,
        charts: tuple[ChartProgressRow, ...],
        parent: QWidget | None = None,
        *,
        clear_goal: str = CLEAR_GOAL_DEFAULT,
        require_screenshot: bool = False,
    ) -> None:
        super().__init__(parent)
        self.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        grid = QGridLayout(self)
        grid.setContentsMargins(0, 0, 0, 0)
        grid.setHorizontalSpacing(SPACE_M)
        grid.setVerticalSpacing(2)
        grid.setColumnStretch(0, 0)
        grid.setColumnStretch(1, 1)
        grid.setColumnStretch(2, 1)

        header_font = fluent_font(self.font(), TYPE_CAPTION, weight=QFont.Weight.DemiBold)
        caption_font = fluent_font(self.font(), TYPE_CAPTION)
        metrics = QFontMetrics(caption_font)
        grid.setColumnMinimumWidth(0, metrics.horizontalAdvance(_MODE_COLUMN_SAMPLE) + 4)
        source_min = max(
            metrics.horizontalAdvance(_SOURCE_COLUMN_SAMPLE) + _PLACE_SHOT_BUTTON + SPACE_XS,
            QFontMetrics(header_font).horizontalAdvance("Quest"),
        )
        grid.setColumnMinimumWidth(1, source_min + 4)
        grid.setColumnMinimumWidth(2, source_min + 4)

        for column, text in enumerate(("", "PC", "Quest")):
            label = QLabel(text, self)
            label.setFont(header_font)
            label.setStyleSheet(f"color: {MUTED_TEXT};")
            grid.addWidget(label, 0, column)

        if not charts:
            empty = QLabel("No charts yet", self)
            empty.setStyleSheet(f"color: {MUTED_TEXT};")
            grid.addWidget(empty, 1, 0, 1, 3)
            return

        for row_index, chart in enumerate(charts, start=1):
            mode = QLabel(chart.label, self)
            mode.setFont(caption_font)
            mode.setStyleSheet(f"color: {MUTED_TEXT};")
            grid.addWidget(mode, row_index, 0)
            grid.addWidget(
                _source_cell(
                    self,
                    chart.pc,
                    caption_font,
                    difficulty=chart.difficulty,
                    clear_goal=clear_goal,
                    require_screenshot=require_screenshot,
                    place=chart.pc_place,
                    screenshot=chart.pc_screenshot,
                ),
                row_index,
                1,
            )
            grid.addWidget(
                _source_cell(
                    self,
                    chart.quest,
                    caption_font,
                    difficulty=chart.difficulty,
                    clear_goal=clear_goal,
                    require_screenshot=require_screenshot,
                    place=chart.quest_place,
                    screenshot=chart.quest_screenshot,
                ),
                row_index,
                2,
            )


def _add_place_screenshot_button(row: QHBoxLayout, host: QWidget, screenshot: Path | None) -> None:
    """Add a small image button when the place screenshot file exists."""
    if screenshot is None or not screenshot.is_file():
        return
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
    button.clicked.connect(lambda _checked=False, path=screenshot: _open_place_screenshot(host, path))
    row.addWidget(button, alignment=Qt.AlignmentFlag.AlignVCenter)


def _cover_pixmap(path: Path | None, edge: int) -> QPixmap:
    return square_cover_pixmap(path, edge)


def _inline_notification_dot(parent: QWidget) -> QLabel:
    """Small green unread marker next to a newly changed clear."""
    label = QLabel(parent)
    label.setFixedSize(8, 8)
    label.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
    label.setToolTip(new_clear_tooltip())
    label.setStyleSheet(
        f"""
        QLabel {{
            background-color: {NEW_CLEAR_BADGE};
            border: 1px solid #ffffff;
            border-radius: 4px;
        }}
        """
    )
    return label


def _open_place_screenshot(host: QWidget, path: Path) -> None:
    """Open one place screenshot in the shared lightbox."""
    if not path.is_file():
        return
    RasterPathLightboxDialog([path], parent=host.window()).exec()


def _place_screenshot_button_at(card: QWidget, pos: QPoint) -> QWidget | None:
    """Return the place-screenshot button under `pos`, if any."""
    child = card.childAt(pos)
    while child is not None and child is not card:
        if child.objectName() == "placeScreenshotButton":
            return child
        child = child.parentWidget()
    return None


def _rounded_cover(path: Path | None, edge: int) -> QPixmap:
    source = _cover_pixmap(path, edge)
    result = QPixmap(edge, edge)
    result.fill(QColor(0, 0, 0, 0))
    painter = QPainter(result)
    painter.setRenderHint(QPainter.RenderHint.Antialiasing)
    clip = QPainterPath()
    clip.addRoundedRect(QRectF(0, 0, edge, edge), RADIUS_CONTROL, RADIUS_CONTROL)
    painter.setClipPath(clip)
    painter.drawPixmap(0, 0, source)
    painter.end()
    return result


def _source_cell(
    parent: QWidget,
    state: SourceClearState | None,
    font: QFont,
    *,
    difficulty: int,
    clear_goal: str,
    require_screenshot: bool = False,
    place: int | None = None,
    screenshot: Path | None = None,
) -> QWidget:
    host = QWidget(parent)
    host.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
    row = QHBoxLayout(host)
    row.setContentsMargins(0, 0, 0, 0)
    row.setSpacing(SPACE_XS)

    label = QLabel(host)
    label.setFont(font)
    place_mark = format_place_mark(place)
    if state is None:
        label.setText(format_card_source(None, place))
        label.setStyleSheet(f"color: {MUTED_TEXT};")
        row.addWidget(label)
        _add_place_screenshot_button(row, host, screenshot)
        row.addStretch(1)
        return host

    label.setText(format_card_source(state, None))
    kind = clear_status_kind(
        difficulty=difficulty,
        rank_name=state.rank_name,
        full_combo=state.full_combo,
        goal=clear_goal,
        require_screenshot=require_screenshot,
        has_screenshot=state.has_screenshot,
    )
    if kind == "perfect":
        color = BUTTON_SUCCESS_BG
    elif kind == "done":
        color = BRAND_INK
    elif kind == "short":
        color = _CAUTION if state.is_ss else BUTTON_DANGER_BG
    else:
        color = MUTED_TEXT
    label.setStyleSheet(f"color: {color}; font-weight: 600;")
    row.addWidget(label)
    if place_mark is not None:
        place_label = QLabel(f"· {place_mark}", host)
        place_label.setFont(font)
        place_label.setStyleSheet(f"color: {MUTED_TEXT};")
        row.addWidget(place_label)
    _add_place_screenshot_button(row, host, screenshot)
    if state.is_new:
        row.addWidget(_inline_notification_dot(host), alignment=Qt.AlignmentFlag.AlignVCenter)
        host.setToolTip(new_clear_tooltip())
    row.addStretch(1)
    return host
