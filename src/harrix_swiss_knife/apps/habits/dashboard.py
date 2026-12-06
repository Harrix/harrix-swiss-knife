"""Habitify-like master-detail dashboard for the habits app."""

from __future__ import annotations

import calendar
import logging
from datetime import UTC, date, datetime, timedelta
from typing import TYPE_CHECKING, Any

from PySide6.QtCore import QPoint, Qt, QTimer, Signal
from PySide6.QtWidgets import (
    QDialog,
    QFrame,
    QGridLayout,
    QHBoxLayout,
    QLabel,
    QListWidget,
    QListWidgetItem,
    QMenu,
    QMessageBox,
    QPushButton,
    QScrollArea,
    QStackedWidget,
    QToolTip,
    QVBoxLayout,
    QWidget,
)

from harrix_swiss_knife.apps.common.apps_config import get_habits_sport_habit_name
from harrix_swiss_knife.apps.habits.checkin_sounds import play_habit_checkin_sound, preload_habit_checkin_sounds
from harrix_swiss_knife.apps.habits.dashboard_widgets import (
    MONTHS_IN_YEAR,
    HabitIconBadge,
    HabitRow,
    HabitRowListHost,
    MonthCalendarGrid,
    StatCard,
    WeekDayHeader,
    absent_dates_in_month,
    weekday_short,
)
from harrix_swiss_knife.apps.habits.database_manager import HabitStats
from harrix_swiss_knife.apps.habits.habit_comments import (
    HabitCommentsStore,
    persist_habit_comments_root,
    preview_habit_comment,
)
from harrix_swiss_knife.apps.habits.habit_comments_list_dialog import HabitCommentsListDialog
from harrix_swiss_knife.apps.habits.habit_day_comment_dialog import HabitDayCommentDialog
from harrix_swiss_knife.apps.habits.habit_day_picker import HabitDayPickerPopup
from harrix_swiss_knife.apps.habits.habit_edit_dialog import HabitEditDialog
from harrix_swiss_knife.apps.habits.habit_emojis import normalize_habit_emoji
from harrix_swiss_knife.apps.habits.sport_habit_sync import habit_names_match
from harrix_swiss_knife.fluent.style import accent_button_qss, item_view_qss
from harrix_swiss_knife.fluent.theme import bind_theme, css, mix, palette_for
from harrix_swiss_knife.fluent.tokens import (
    CONTROL_HEIGHT,
    RADIUS_CARD,
    RADIUS_CONTROL,
    SPACE_L,
    SPACE_M,
    SPACE_S,
    SPACE_XL,
    SPACE_XS,
    SPACE_XXL,
    FluentPalette,
)
from harrix_swiss_knife.fluent.widgets.navigation import FluentSplitter
from harrix_swiss_knife.qt_flat_scrollbar import with_flat_scrollbars
from harrix_swiss_knife.qt_lucide_icon import add_lucide_action, make_lucide_push_button

if TYPE_CHECKING:
    from PySide6.QtGui import QColor

    from harrix_swiss_knife.apps.habits.database_manager import DatabaseManager

logger = logging.getLogger(__name__)

_ARCHIVED_COLUMN = 3
_EMOJI_COLUMN = 4
_ICON_LUCIDE_COLUMN = 5
_IS_BOOL_COLUMN = 2
_NAME_COLUMN = 1


class HabitDashboardWidget(QWidget):
    """Master-detail habits dashboard matching the design TZ screenshot."""

    data_changed = Signal()
    sport_habit_assign_requested = Signal(str)

    def __init__(self, parent: QWidget | None = None, *, app_config: dict[str, Any] | None = None) -> None:  # noqa: D107
        super().__init__(parent)
        self._db: DatabaseManager | None = None
        self._selected_habit_id: int | None = None
        today = _local_today()
        self._calendar_year = today.year
        self._calendar_month = today.month
        self._week_dates: list[date] = []
        self._habit_rows: dict[int, HabitRow] = {}
        self._app_config: dict[str, Any] = app_config if app_config is not None else {}
        self._comments = HabitCommentsStore.from_config(self._app_config)
        self._comment_index: dict[int, set[str]] = {}
        # Per-refresh caches: without them one refresh costs ~10 queries per habit.
        self._habits_cache: list[list[Any]] | None = None
        self._stats_cache: dict[int, HabitStats] | None = None
        self._week_values_cache: dict[int, dict[str, int]] | None = None

        self.setAutoFillBackground(True)
        self._build_ui()
        bind_theme(self, self._refresh_theme)
        preload_habit_checkin_sounds()

    def add_habit(self) -> None:
        """Prompt for a habit and add it to the database."""
        if self._db is None:
            return
        dialog = HabitEditDialog(self, title="Add Habit")
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        if self._db.add_habit(
            dialog.habit_name(),
            is_bool=dialog.habit_is_bool(),
            is_archived=dialog.habit_is_archived(),
            emoji=dialog.habit_emoji(),
            icon_lucide=dialog.habit_icon_lucide(),
        ):
            self.refresh()
            self.data_changed.emit()
        else:
            QMessageBox.warning(self, "Database Error", "Failed to add habit.")

    def refresh(self) -> None:
        """Reload list, week rings, and detail pane from the database."""
        self._invalidate_caches()
        if self._db is None:
            self._comment_index = {}
            self._clear_habit_list()
            self._show_empty_detail()
            self._set_empty_state_visible(visible=True)
            return

        habits = self._habits()
        if not habits:
            self._week_dates = _last_seven_days(_local_today())
            self._comment_index = {}
            self._clear_habit_list()
            self._selected_habit_id = None
            self._show_empty_detail()
            self._set_empty_state_visible(visible=True)
            return

        self._set_empty_state_visible(visible=False)
        self._week_dates = _last_seven_days(_local_today())
        self._reload_comment_index()
        self._update_week_bar()
        self._rebuild_habit_list()
        self._refresh_detail()

    def set_database(self, db_manager: DatabaseManager | None) -> None:
        """Attach database manager and refresh."""
        self._db = db_manager
        self.refresh()

    def _after_checkin_changed(self, habit_id: int, *, sound_value: int | None) -> None:
        """Paint the new checkmark first, then sync tables and play sound."""
        self._invalidate_caches()
        self._update_week_bar()
        self._update_habit_row(habit_id)
        if self._selected_habit_id == habit_id:
            self._refresh_detail()
        play_habit_checkin_sound(sound_value)
        # Parent table reload is heavy; defer so the dashboard paints first.
        QTimer.singleShot(0, self.data_changed.emit)

    def _archive_habit(self, habit_id: int) -> None:
        """Hide `habit_id` from the active list via `is_archived`."""
        if self._db is None:
            return
        if not self._db.set_habit_archived(habit_id, is_archived=True):
            QMessageBox.warning(self, "Database Error", "Failed to archive habit.")
            return
        if self._selected_habit_id == habit_id:
            self._selected_habit_id = None
        self.refresh()
        self.data_changed.emit()

    def _build_empty_state(self) -> QWidget:
        """Build a full-dashboard call-to-action shown when there are no habits."""
        pane = QFrame()
        pane.setObjectName("habitDashEmptyState")
        layout = QVBoxLayout(pane)
        layout.setContentsMargins(SPACE_XL + SPACE_S, SPACE_XXL + SPACE_M, SPACE_XL + SPACE_S, SPACE_XXL + SPACE_M)
        layout.setSpacing(SPACE_L)

        self._empty_title = QLabel("No habits yet")
        self._empty_title.setAlignment(Qt.AlignmentFlag.AlignCenter)

        self._empty_subtitle = QLabel("Add your first habit to start tracking days, streaks, and check-ins.")
        self._empty_subtitle.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._empty_subtitle.setWordWrap(True)

        self._empty_add_button = make_lucide_push_button("Add habit", "plus")
        self._empty_add_button.setObjectName("habitDashAddHabitButton")
        self._empty_add_button.setCursor(Qt.CursorShape.PointingHandCursor)
        self._empty_add_button.setMinimumSize(280, 64)
        self._empty_add_button.clicked.connect(self.add_habit)

        layout.addStretch(1)
        layout.addWidget(self._empty_title)
        layout.addWidget(self._empty_subtitle)
        layout.addWidget(self._empty_add_button, 0, Qt.AlignmentFlag.AlignHCenter)
        layout.addStretch(1)
        self._empty_state_pane = pane
        return pane

    def _build_left_pane(self) -> QWidget:
        pane = QFrame()
        pane.setObjectName("habitDashLeft")
        self._left_pane = pane
        layout = QVBoxLayout(pane)
        layout.setContentsMargins(SPACE_L, SPACE_M, SPACE_L, SPACE_M)
        layout.setSpacing(SPACE_M)

        header = QHBoxLayout()
        self._list_title = QLabel("Habit")
        header.addWidget(self._list_title)
        layout.addLayout(header)

        week_row = QHBoxLayout()
        week_row.setSpacing(SPACE_XS)
        self._week_headers: list[WeekDayHeader] = []
        for _ in range(7):
            cell = WeekDayHeader()
            self._week_headers.append(cell)
            week_row.addWidget(cell, 1)
        week_row_host = QWidget()
        week_row_host.setLayout(week_row)
        week_row_host.setToolTip(
            "Shared progress for the last seven days (ending today): completed habits ÷ all habits."
        )
        layout.addWidget(week_row_host)

        self._list_scroll = QScrollArea()
        self._list_scroll.setObjectName("habitDashListScroll")
        self._list_scroll.setWidgetResizable(True)
        self._list_scroll.setFrameShape(QFrame.Shape.NoFrame)
        self._list_scroll.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        self._list_scroll.setVerticalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAsNeeded)
        self._list_host = HabitRowListHost()
        self._list_host.habits_reordered.connect(self._on_habits_reordered)
        self._list_layout = QVBoxLayout(self._list_host)
        self._list_layout.setContentsMargins(0, 0, 0, 0)
        self._list_layout.setSpacing(0)
        self._list_layout.addStretch(1)
        self._list_scroll.setWidget(self._list_host)
        self._list_scroll.viewport().setAutoFillBackground(True)
        layout.addWidget(self._list_scroll, 1)
        return pane

    def _build_right_pane(self) -> QWidget:
        pane = QFrame()
        pane.setObjectName("habitDashRight")
        self._right_pane = pane
        layout = QVBoxLayout(pane)
        layout.setContentsMargins(20, SPACE_M, 20, SPACE_M)
        layout.setSpacing(14)

        header = QHBoxLayout()
        self._detail_icon = HabitIconBadge(size=44)
        self._detail_name = QLabel("Select a habit")
        self._detail_name.setWordWrap(True)
        header.addWidget(self._detail_icon)
        header.addWidget(self._detail_name, 1)
        self._detail_more = QPushButton("⋯")
        self._detail_more.setFixedSize(CONTROL_HEIGHT, CONTROL_HEIGHT)
        self._detail_more.setCursor(Qt.CursorShape.PointingHandCursor)
        self._detail_more.clicked.connect(self._on_detail_menu)
        header.addWidget(self._detail_more)
        layout.addLayout(header)

        stats = QGridLayout()
        stats.setSpacing(10)
        self._stat_monthly = StatCard("Monthly check-ins", "✓", "success")
        self._stat_total = StatCard("Total check-ins", "⚡", "accent")
        self._stat_rate = StatCard("Monthly check-in rate", "%", "caution")
        self._stat_streak = StatCard("Streak", "🔥", "critical")
        self._stat_monthly.set_hint("Days with a completed check-in (value > 0) in the visible calendar month.")
        self._stat_total.set_hint("All-time completed check-in days for this habit.")
        self._stat_rate.set_hint(
            "Completed check-ins ÷ days elapsed in the visible month "
            "(through today when the month is current). Empty and Not done days lower the rate."
        )
        self._stat_streak.set_hint("Consecutive completed days ending today or yesterday.")
        stats.addWidget(self._stat_monthly, 0, 0)
        stats.addWidget(self._stat_total, 0, 1)
        stats.addWidget(self._stat_rate, 1, 0)
        stats.addWidget(self._stat_streak, 1, 1)
        layout.addLayout(stats)

        self._calendar = MonthCalendarGrid()
        self._calendar.day_toggled.connect(self._on_calendar_day_toggled)
        self._calendar.day_value_set.connect(self._on_calendar_day_value_set)
        self._calendar.day_comment_requested.connect(self._on_calendar_day_comment_requested)
        self._calendar.all_comments_requested.connect(self._show_all_comments)
        self._calendar.fill_absent_not_done.connect(self._on_calendar_fill_absent_not_done)
        self._calendar.month_changed.connect(self._on_calendar_month_changed)
        layout.addWidget(self._calendar)

        log_header = QHBoxLayout()
        log_title = QLabel("Habit Log on —.")
        log_title.setObjectName("habitLogTitle")
        self._log_title = log_title
        log_header.addWidget(log_title, 1)
        self._all_comments_button = QPushButton("All comments…")
        self._all_comments_button.setCursor(Qt.CursorShape.PointingHandCursor)
        self._all_comments_button.setFlat(True)
        self._all_comments_button.clicked.connect(self._show_all_comments)
        log_header.addWidget(self._all_comments_button)
        layout.addLayout(log_header)

        self._log_placeholder = QLabel("No comments this month yet.")
        self._log_placeholder.setWordWrap(True)
        layout.addWidget(self._log_placeholder)

        self._log_list = QListWidget()
        self._log_list.setObjectName("habitLogList")
        self._log_list.setMaximumHeight(160)
        self._log_list.itemActivated.connect(self._on_log_item_activated)
        self._log_list.hide()
        layout.addWidget(self._log_list)
        layout.addStretch(1)
        return pane

    # --- UI construction -------------------------------------------------

    def _build_ui(self) -> None:
        root = QHBoxLayout(self)
        root.setContentsMargins(SPACE_S, SPACE_S, SPACE_S, SPACE_S)
        root.setSpacing(0)

        splitter = FluentSplitter(Qt.Orientation.Horizontal)
        splitter.setObjectName("habitDashSplitter")
        splitter.setChildrenCollapsible(False)

        left = self._build_left_pane()
        right = self._build_right_pane()
        splitter.addWidget(left)
        splitter.addWidget(right)
        splitter.setStretchFactor(0, 3)
        splitter.setStretchFactor(1, 2)
        splitter.setSizes([720, 480])

        self._stack = QStackedWidget()
        self._empty_state = self._build_empty_state()
        self._stack.addWidget(splitter)
        self._stack.addWidget(self._empty_state)
        root.addWidget(self._stack)
        self._set_empty_state_visible(visible=True)

    def _clear_habit_list(self) -> None:
        while self._list_layout.count() > 1:
            item = self._list_layout.takeAt(0)
            widget = item.widget()
            if widget is not None:
                widget.deleteLater()
        self._habit_rows.clear()

    def _edit_day_comment(self, habit_id: int, date_str: str) -> None:
        """Open the editor for one habit-day comment and persist it."""
        if not self._ensure_comments_repository():
            return
        name = self._habit_display_name(habit_id)
        current = self._comments.comment(habit_id, date_str)
        dialog = HabitDayCommentDialog(self, habit_name=name, date_str=date_str, text=current)
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        new_text = dialog.comment_text()
        if new_text == current:
            return
        if not current and not new_text:
            return
        self._comments.set_comment(habit_id, date_str, new_text, habit_name=name)
        self.refresh()

    def _edit_selected_habit(self) -> None:
        if self._db is None or self._selected_habit_id is None:
            return
        habit = self._db.get_habit_by_id(self._selected_habit_id)
        if habit is None:
            return
        habit_id = int(habit[0])
        name = str(habit[_NAME_COLUMN] or "")
        is_bool = bool(habit[_IS_BOOL_COLUMN] == 1) if len(habit) > _IS_BOOL_COLUMN else True
        is_archived = bool(habit[_ARCHIVED_COLUMN] == 1) if len(habit) > _ARCHIVED_COLUMN else False
        emoji = normalize_habit_emoji(
            str(habit[_EMOJI_COLUMN]) if len(habit) > _EMOJI_COLUMN else "", habit_id=habit_id
        )
        icon_lucide = _habit_icon_lucide(habit)
        dialog = HabitEditDialog(
            self,
            title="Edit Habit",
            name=name,
            is_bool=is_bool,
            is_archived=is_archived,
            emoji=emoji,
            icon_lucide=icon_lucide,
            habit_id=habit_id,
            app_config=self._app_config,
        )
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        if self._db.update_habit(
            habit_id,
            dialog.habit_name(),
            is_bool=dialog.habit_is_bool(),
            is_archived=dialog.habit_is_archived(),
            emoji=dialog.habit_emoji(),
            icon_lucide=dialog.habit_icon_lucide(),
        ):
            if dialog.habit_is_archived() and self._selected_habit_id == habit_id:
                self._selected_habit_id = None
            self.refresh()
            self.data_changed.emit()
        else:
            QMessageBox.warning(self, "Database Error", "Failed to update habit.")

    def _ensure_comments_repository(self) -> bool:
        """Create Notes-Habits with Git when the comments folder is missing."""
        if not self._comments.is_configured():
            QMessageBox.warning(
                self,
                "Comments",
                "Habit comments folder is not configured. Set path_notes or path_habit_comments in config.json.",
            )
            return False
        root = self._comments.root()
        if root is None:
            return False
        created = not root.is_dir()
        if not self._comments.ensure_repository():
            QMessageBox.warning(self, "Comments", f"Could not create habit comments folder:\n{root}")
            return False
        if created and not str(self._app_config.get("path_habit_comments") or "").strip():
            persist_habit_comments_root(root, self._app_config)
        return True

    def _habit_display_name(self, habit_id: int) -> str:
        if self._db is None:
            return f"Habit {habit_id}"
        habit = self._db.get_habit_by_id(habit_id)
        if habit is None:
            return f"Habit {habit_id}"
        return str(habit[_NAME_COLUMN] or f"Habit {habit_id}")

    def _habit_name(self, habit_id: int) -> str:
        """Return the stored habit name, or empty when the habit is unknown."""
        for row in self._habits():
            if int(row[0]) == habit_id:
                return str(row[1] or "").strip()
        if self._db is not None:
            habit = self._db.get_habit_by_id(habit_id)
            if habit is not None:
                return str(habit[_NAME_COLUMN] or "").strip()
        return ""

    def _habit_stats(self, habit_id: int) -> HabitStats:
        """Return all-time totals for one habit, loading the whole map once per refresh."""
        if self._stats_cache is None:
            self._stats_cache = self._db.get_habit_stats_map() if self._db else {}
        return self._stats_cache.get(habit_id, HabitStats(total_checkins=0, streak=0))

    def _habits(self) -> list[list[Any]]:
        """Return active habits, loading them once per refresh."""
        if self._habits_cache is None:
            self._habits_cache = self._db.get_habits(include_archived=False) if self._db else []
        return self._habits_cache

    def _invalidate_caches(self) -> None:
        """Drop per-refresh caches so the next read reloads from the database."""
        self._habits_cache = None
        self._stats_cache = None
        self._week_values_cache = None

    def _on_calendar_day_comment_requested(self, date_str: str) -> None:
        if self._selected_habit_id is None:
            return
        self._edit_day_comment(self._selected_habit_id, date_str)

    def _on_calendar_day_toggled(self, date_str: str) -> None:
        if self._db is None or self._selected_habit_id is None:
            return
        self._toggle_date(self._selected_habit_id, date_str)

    def _on_calendar_day_value_set(self, date_str: str, value: object) -> None:
        if self._db is None or self._selected_habit_id is None:
            return
        self._set_date_value(self._selected_habit_id, date_str, value)

    def _on_calendar_fill_absent_not_done(self) -> None:
        if self._db is None or self._selected_habit_id is None:
            return
        habit_id = self._selected_habit_id
        year, month = self._calendar_year, self._calendar_month
        last_day = calendar.monthrange(year, month)[1]
        month_start = f"{year:04d}-{month:02d}-01"
        month_end = f"{year:04d}-{month:02d}-{last_day:02d}"
        day_values = self._db.get_habit_values_between(habit_id, month_start, month_end)
        dates = absent_dates_in_month(year, month, day_values, _local_today())
        if not dates:
            return
        try:
            self._db.upsert_habit_checkins([(habit_id, date_str, 0) for date_str in dates])
        except RuntimeError:
            QMessageBox.warning(self, "Database Error", "Failed to fill empty days.")
            return
        self._after_checkin_changed(habit_id, sound_value=0)

    def _on_calendar_month_changed(self, year: int, month: int) -> None:
        self._calendar_year = year
        self._calendar_month = month
        self._refresh_detail()

    def _on_detail_menu(self) -> None:
        if self._db is None or self._selected_habit_id is None:
            return
        menu = QMenu(self)
        act_edit = add_lucide_action(menu, "Edit habit", "pencil")
        act_comments = add_lucide_action(menu, "All comments…", "message-square")
        act_archive = add_lucide_action(menu, "Archive habit", "archive")
        act_delete = add_lucide_action(menu, "Delete habit", "trash")
        chosen = menu.exec_(self._detail_more.mapToGlobal(self._detail_more.rect().bottomLeft()))
        habit_id = self._selected_habit_id
        if chosen == act_edit:
            self._edit_selected_habit()
        elif chosen == act_comments:
            self._show_all_comments()
        elif chosen == act_archive:
            self._archive_habit(habit_id)
        elif chosen == act_delete:
            reply = QMessageBox.question(
                self,
                "Delete Habit",
                "Delete this habit and all of its check-ins?",
                QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
                QMessageBox.StandardButton.No,
            )
            if reply == QMessageBox.StandardButton.Yes:
                # Delete process records first, then habit
                self._db.execute_simple_query(
                    "DELETE FROM process_habits WHERE _id_habit = :id",
                    {"id": habit_id},
                )
                if self._db.delete_habit(habit_id):
                    self._selected_habit_id = None
                    self.refresh()
                    self.data_changed.emit()

    # --- Interactions ----------------------------------------------------

    def _on_habit_edit_requested(self, habit_id: int) -> None:
        self._on_habit_selected(habit_id)
        self._edit_selected_habit()

    def _on_habit_row_context_menu(self, habit_id: int, global_pos: QPoint) -> None:
        if self._selected_habit_id != habit_id:
            self._on_habit_selected(habit_id)
        HabitDayPickerPopup.hide_active()
        QToolTip.hideText()
        menu = QMenu(self)
        act_edit = add_lucide_action(menu, "Edit habit", "pencil")
        act_comments = add_lucide_action(menu, "All comments…", "message-square")
        act_archive = add_lucide_action(menu, "Archive habit", "archive")
        act_sport = None
        habit_name = self._habit_name(habit_id)
        if habit_name and not habit_names_match(habit_name, get_habits_sport_habit_name(self._app_config)):
            act_sport = add_lucide_action(menu, "Assign as sport habit", "person-standing")
        chosen = menu.exec_(global_pos)
        if chosen == act_edit:
            self._edit_selected_habit()
        elif chosen == act_comments:
            self._show_all_comments()
        elif chosen == act_archive:
            self._archive_habit(habit_id)
        elif act_sport is not None and chosen == act_sport:
            self.sport_habit_assign_requested.emit(habit_name)

    def _on_habit_selected(self, habit_id: int) -> None:
        self._selected_habit_id = habit_id
        habits_by_id = {int(row[0]): row for row in self._habits()}
        for hid, row in self._habit_rows.items():
            # Re-apply selection style without full rebuild
            habit = habits_by_id.get(hid)
            name = str(habit[_NAME_COLUMN]) if habit else ""
            emoji = (
                normalize_habit_emoji(str(habit[_EMOJI_COLUMN]) if len(habit) > _EMOJI_COLUMN else "", habit_id=hid)
                if habit
                else ""
            )
            stats = self._habit_stats(hid)
            row.set_habit_data(
                hid,
                name,
                stats.total_checkins,
                stats.streak,
                self._week_values_for(hid),
                selected=hid == habit_id,
                emoji=emoji,
                icon_lucide=_habit_icon_lucide(habit) if habit else "",
                allows_number=_habit_allows_number(habit),
                week_comments=self._week_comments_for(hid),
                week_dates=self._week_dates,
            )
        self._refresh_detail()

    def _on_habits_reordered(self, habit_ids: object) -> None:
        if self._db is None or not isinstance(habit_ids, list):
            return
        ordered_ids = [int(habit_id) for habit_id in habit_ids]
        if not ordered_ids:
            return
        if not self._db.reorder_habits(ordered_ids):
            QMessageBox.warning(self, "Database Error", "Failed to save habit order.")
            return
        self._invalidate_caches()
        self._rebuild_habit_list()
        self.data_changed.emit()

    def _on_log_item_activated(self, item: QListWidgetItem) -> None:
        date_str = item.data(Qt.ItemDataRole.UserRole)
        if self._selected_habit_id is None or not isinstance(date_str, str):
            return
        self._edit_day_comment(self._selected_habit_id, date_str)

    def _on_week_all_comments_requested(self, habit_id: int) -> None:
        self._on_habit_selected(habit_id)
        self._show_all_comments()

    def _on_week_day_comment_requested(self, habit_id: int, day_index: int) -> None:
        if day_index < 0 or day_index >= len(self._week_dates):
            return
        # Opening a note selects the habit so the right pane matches the note context.
        self._on_habit_selected(habit_id)
        self._edit_day_comment(habit_id, self._week_dates[day_index].isoformat())

    def _on_week_day_toggled(self, habit_id: int, day_index: int) -> None:
        if self._db is None or day_index < 0 or day_index >= len(self._week_dates):
            return
        # Mark the row's habit/date only — do not switch the detail pane by accident.
        day = self._week_dates[day_index]
        self._toggle_date(habit_id, day.isoformat())

    def _on_week_day_value_set(self, habit_id: int, day_index: int, value: object) -> None:
        if self._db is None or day_index < 0 or day_index >= len(self._week_dates):
            return
        day = self._week_dates[day_index]
        self._set_date_value(habit_id, day.isoformat(), value)

    def _rebuild_habit_list(self) -> None:
        if self._db is None:
            return
        self._clear_habit_list()
        habits = self._habits()
        if not habits:
            self._selected_habit_id = None
            return

        habit_ids = [int(row[0]) for row in habits]
        if self._selected_habit_id not in habit_ids:
            self._selected_habit_id = habit_ids[0]

        for row in habits:
            habit_id = int(row[0])
            name = str(row[_NAME_COLUMN])
            emoji = normalize_habit_emoji(
                str(row[_EMOJI_COLUMN]) if len(row) > _EMOJI_COLUMN else "",
                habit_id=habit_id,
            )
            stats = self._habit_stats(habit_id)
            habit_row = HabitRow()
            habit_row.set_habit_data(
                habit_id,
                name,
                stats.total_checkins,
                stats.streak,
                self._week_values_for(habit_id),
                selected=habit_id == self._selected_habit_id,
                emoji=emoji,
                icon_lucide=_habit_icon_lucide(row),
                allows_number=_habit_allows_number(row),
                week_comments=self._week_comments_for(habit_id),
                week_dates=self._week_dates,
            )
            habit_row.selected.connect(self._on_habit_selected)
            habit_row.edit_requested.connect(self._on_habit_edit_requested)
            habit_row.context_menu_requested.connect(self._on_habit_row_context_menu)
            habit_row.day_toggled.connect(self._on_week_day_toggled)
            habit_row.day_value_set.connect(self._on_week_day_value_set)
            habit_row.day_comment_requested.connect(self._on_week_day_comment_requested)
            habit_row.all_comments_requested.connect(self._on_week_all_comments_requested)
            self._habit_rows[habit_id] = habit_row
            self._list_layout.insertWidget(self._list_layout.count() - 1, habit_row)

    def _refresh_detail(self) -> None:
        if self._db is None or self._selected_habit_id is None:
            self._show_empty_detail()
            return

        habit = next((row for row in self._habits() if int(row[0]) == self._selected_habit_id), None)
        if habit is None:
            self._show_empty_detail()
            return

        habit_id = int(habit[0])
        name = str(habit[_NAME_COLUMN])
        emoji = normalize_habit_emoji(
            str(habit[_EMOJI_COLUMN]) if len(habit) > _EMOJI_COLUMN else "",
            habit_id=habit_id,
        )
        self._detail_icon.set_habit(habit_id, emoji, icon_lucide=_habit_icon_lucide(habit))
        self._detail_name.setText(name)

        year, month = self._calendar_year, self._calendar_month
        month_start = f"{year:04d}-{month:02d}-01"
        last_day = calendar.monthrange(year, month)[1]
        month_end = f"{year:04d}-{month:02d}-{last_day:02d}"
        today = _local_today()
        # Rate uses days elapsed in month (up to today for current month)
        if year == today.year and month == today.month:
            days_in_period = today.day
        elif (year, month) > (today.year, today.month):
            days_in_period = 0
        else:
            days_in_period = last_day

        monthly = self._db.count_habit_checkins_between(habit_id, month_start, month_end)
        stats = self._habit_stats(habit_id)
        rate = round(100 * monthly / days_in_period) if days_in_period > 0 else 0

        self._stat_monthly.set_value(f"{monthly} Days")
        self._stat_total.set_value(f"{stats.total_checkins} Days")
        self._stat_rate.set_value(f"{rate}%")
        self._stat_streak.set_value(f"{stats.streak} Days")

        day_values = self._db.get_habit_values_between(habit_id, month_start, month_end)
        self._calendar.set_available_years(self._db.get_habit_years(habit_id))
        comment_dates = self._comment_index.get(habit_id, set())
        self._calendar.set_month(
            year,
            month,
            day_values,
            allows_number=_habit_allows_number(habit),
            today=today,
            comment_dates=comment_dates,
            habit_name=name,
        )
        self._log_title.setText(f"Habit Log on {_month_name(month)}.")
        self._refresh_habit_log(habit_id, month_start, month_end, comment_dates)

    def _refresh_habit_log(
        self,
        habit_id: int | None,
        month_start: str,
        month_end: str,
        comment_dates: set[str],
    ) -> None:
        self._log_list.clear()
        if habit_id is None:
            self._log_placeholder.setText("No comments this month yet.")
            self._log_placeholder.show()
            self._log_list.hide()
            return
        month_dates = sorted(
            (day for day in comment_dates if month_start <= day <= month_end),
            reverse=True,
        )
        if not month_dates:
            self._log_placeholder.setText("No comments this month yet.")
            self._log_placeholder.show()
            self._log_list.hide()
            return
        self._log_placeholder.hide()
        self._log_list.show()
        for date_str in month_dates:
            text = self._comments.comment(habit_id, date_str)
            row = QListWidgetItem(f"{date_str}  {preview_habit_comment(text)}")
            row.setData(Qt.ItemDataRole.UserRole, date_str)
            self._log_list.addItem(row)

    def _refresh_theme(self) -> None:
        """Apply Fluent window/layer/text colors to dashboard chrome."""
        palette = palette_for(self)
        surface = _card_surface(palette)
        layer = mix(palette.window_bg, palette.layer_bg)
        primary = css(_text_primary(palette))
        secondary = css(_text_secondary(palette))
        tertiary = css(_text_tertiary(palette))
        surface_css = css(surface)
        self.setStyleSheet(f"HabitDashboardWidget {{ background: {surface_css}; }}")
        self._left_pane.setStyleSheet(f"QFrame#habitDashLeft {{ background: {surface_css}; border: none; }}")
        self._right_pane.setStyleSheet(f"QFrame#habitDashRight {{ background: {surface_css}; }}")
        self._list_title.setStyleSheet(f"color: {primary}; font-weight: 600;")
        self._detail_name.setStyleSheet(f"color: {primary}; font-weight: 600;")
        self._log_title.setStyleSheet(f"color: {primary}; font-weight: 600;")
        self._log_placeholder.setStyleSheet(f"color: {tertiary}; padding: 0px;")
        self._all_comments_button.setStyleSheet(
            f"QPushButton {{ background: transparent; border: none; color: {css(palette.accent_text)}; }}"
            f"QPushButton:hover {{ color: {css(palette.accent)}; }}"
        )
        hover = css(mix(surface, palette.subtle_hover))
        self._detail_more.setStyleSheet(
            f"""
            QPushButton {{
                background: transparent; border: none; color: {secondary};
                font-size: 16px; border-radius: {RADIUS_CONTROL}px;
            }}
            QPushButton:hover {{ background: {hover}; color: {primary}; }}
            """
        )
        scroll_style = with_flat_scrollbars(
            f"""
QScrollArea#habitDashListScroll {{
    background: {surface_css};
    border: none;
}}
QScrollArea#habitDashListScroll > QWidget > QWidget {{
    background: {surface_css};
}}
"""
        )
        self._list_scroll.setStyleSheet(scroll_style)
        self._list_scroll.viewport().setStyleSheet(f"background: {surface_css};")
        self._log_list.setStyleSheet(item_view_qss(palette, "QListWidget#habitLogList", transparent=False))
        empty_border = css(mix(layer, palette.card_stroke))
        self._empty_state_pane.setStyleSheet(
            f"""
            QFrame#habitDashEmptyState {{
                background: {css(layer)};
                border: 1px solid {empty_border};
                border-radius: {RADIUS_CARD + RADIUS_CONTROL}px;
            }}
            """
        )
        self._empty_title.setStyleSheet(f"color: {primary}; font-weight: 800;")
        self._empty_subtitle.setStyleSheet(f"color: {secondary};")
        self._empty_add_button.setStyleSheet(
            accent_button_qss(palette, "QPushButton#habitDashAddHabitButton")
            + f"""
QPushButton#habitDashAddHabitButton {{
    font-weight: 700;
    border-radius: {RADIUS_CARD + SPACE_XS}px;
    padding: {SPACE_L}px {SPACE_XL}px;
    min-height: 64px;
}}
"""
        )

    def _reload_comment_index(self) -> None:
        if self._db is None or not self._comments.is_configured():
            self._comment_index = {}
            return
        habit_ids = [int(row[0]) for row in self._habits()]
        self._comment_index = self._comments.dates_with_comments(habit_ids)

    def _set_date_value(self, habit_id: int, date_str: str, value: object) -> None:
        if self._db is None or _is_future_date(date_str):
            return
        if value is not None and not isinstance(value, int):
            return
        stored = None if value is None else int(value)
        ok = self._db.set_habit_checkin(habit_id, date_str, stored)
        if not ok:
            QMessageBox.warning(self, "Database Error", "Failed to set check-in.")
            return
        self._after_checkin_changed(habit_id, sound_value=stored)

    def _set_empty_state_visible(self, *, visible: bool) -> None:
        """Show the Add habit call-to-action instead of the habit list.

        Args:

        - `visible` (`bool`): When `True`, show the empty-state button page.

        """
        stack = getattr(self, "_stack", None)
        empty = getattr(self, "_empty_state", None)
        if stack is None or empty is None:
            return
        stack.setCurrentWidget(empty if visible else stack.widget(0))

    def _show_all_comments(self) -> None:
        if self._selected_habit_id is None:
            return
        if not self._comments.is_configured():
            QMessageBox.warning(
                self,
                "Comments",
                "Habit comments folder is not configured. Set path_notes or path_habit_comments in config.json.",
            )
            return
        habit_id = self._selected_habit_id
        name = self._habit_display_name(habit_id)
        dialog = HabitCommentsListDialog(self, habit_name=name, comments=self._comments.comments_for_habit(habit_id))
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        date_str = dialog.chosen_date()
        if date_str:
            self._edit_day_comment(habit_id, date_str)

    def _show_empty_detail(self) -> None:
        self._detail_name.setText("Select a habit")
        self._stat_monthly.set_value("-")
        self._stat_total.set_value("-")
        self._stat_rate.set_value("-")
        self._stat_streak.set_value("-")
        today = _local_today()
        self._calendar.set_available_years([])
        self._calendar.set_month(today.year, today.month, {}, today=today)
        self._log_title.setText(f"Habit Log on {_month_name(today.month)}.")
        self._refresh_habit_log(None, "", "", set())

    def _toggle_date(self, habit_id: int, date_str: str) -> None:
        if self._db is None or _is_future_date(date_str):
            return
        ok = self._db.toggle_habit_checkin(habit_id, date_str)
        if not ok:
            QMessageBox.warning(self, "Database Error", "Failed to toggle check-in.")
            return
        stored = self._db.get_habit_values_between(habit_id, date_str, date_str)
        self._after_checkin_changed(habit_id, sound_value=stored.get(date_str))

    def _update_habit_row(self, habit_id: int) -> None:
        """Refresh one list row without destroying the widget tree."""
        row = self._habit_rows.get(habit_id)
        if row is None:
            return
        habits_by_id = {int(item[0]): item for item in self._habits()}
        habit = habits_by_id.get(habit_id)
        if habit is None:
            return
        name = str(habit[_NAME_COLUMN] or f"Habit {habit_id}")
        emoji = normalize_habit_emoji(
            str(habit[_EMOJI_COLUMN]) if len(habit) > _EMOJI_COLUMN else "",
            habit_id=habit_id,
        )
        stats = self._habit_stats(habit_id)
        row.set_habit_data(
            habit_id,
            name,
            stats.total_checkins,
            stats.streak,
            self._week_values_for(habit_id),
            selected=habit_id == self._selected_habit_id,
            emoji=emoji,
            icon_lucide=_habit_icon_lucide(habit),
            allows_number=_habit_allows_number(habit),
            week_comments=self._week_comments_for(habit_id),
            week_dates=self._week_dates,
        )

    # --- Data refresh ----------------------------------------------------

    def _update_week_bar(self) -> None:
        if self._db is None:
            return
        today = _local_today()
        habit_ids = [int(row[0]) for row in self._habits()]
        total = len(habit_ids)
        week_values = self._week_values_map()
        for i, day in enumerate(self._week_dates):
            caption = f"{weekday_short(day.weekday())} {day.day}"
            if total == 0:
                done = 0
                ratio = 0.0
            else:
                date_str = day.isoformat()
                done = sum(1 for hid in habit_ids if (week_values.get(hid, {}).get(date_str) or 0) > 0)
                ratio = done / total
            self._week_headers[i].set_day(
                caption,
                ratio,
                is_today=day == today,
                done=done,
                total=total,
            )

    def _week_comments_for(self, habit_id: int) -> list[bool]:
        """Return whether each visible week day has a comment."""
        dates = self._comment_index.get(habit_id, set())
        return [day.isoformat() in dates for day in self._week_dates]

    def _week_values_for(self, habit_id: int) -> list[int | None]:
        """Return stored values for the visible week, or ``None`` when no record exists."""
        if self._db is None or not self._week_dates:
            return [None] * 7
        stored = self._week_values_map().get(habit_id, {})
        return [stored.get(day.isoformat()) for day in self._week_dates]

    def _week_values_map(self) -> dict[int, dict[str, int]]:
        """Return week values for all habits, loading them once per refresh."""
        if self._week_values_cache is None:
            if self._db is None or not self._week_dates:
                self._week_values_cache = {}
            else:
                self._week_values_cache = self._db.get_habit_values_between_map(
                    [int(row[0]) for row in self._habits()],
                    self._week_dates[0].isoformat(),
                    self._week_dates[-1].isoformat(),
                )
        return self._week_values_cache


def _card_surface(palette: FluentPalette) -> QColor:
    """Return an opaque card/list surface for the current palette."""
    return mix(palette.window_bg, palette.card_bg)


def _habit_allows_number(habit: list[Any] | None) -> bool:
    """Return whether a habit row can store values other than 0/1."""
    if habit is None or len(habit) <= _IS_BOOL_COLUMN:
        return False
    return habit[_IS_BOOL_COLUMN] != 1


def _habit_icon_lucide(habit: list[Any] | None) -> str:
    """Return stored Lucide ID from a habit row, or empty."""
    if habit is None or len(habit) <= _ICON_LUCIDE_COLUMN:
        return ""
    return str(habit[_ICON_LUCIDE_COLUMN] or "").strip()


def _is_future_date(date_str: str) -> bool:
    """Return whether ``date_str`` is after today in the local timezone."""
    try:
        day = date.fromisoformat(date_str)
    except ValueError:
        return True
    return day > _local_today()


def _last_seven_days(today: date) -> list[date]:
    """Return 7 dates ending at ``today`` (oldest first)."""
    return [today - timedelta(days=offset) for offset in range(6, -1, -1)]


def _local_today() -> date:
    """Return today's date in the local timezone."""
    return datetime.now(UTC).astimezone().date()


def _month_name(month: int) -> str:
    names = (
        "Jan",
        "Feb",
        "Mar",
        "Apr",
        "May",
        "Jun",
        "Jul",
        "Aug",
        "Sep",
        "Oct",
        "Nov",
        "Dec",
    )
    if 1 <= month <= MONTHS_IN_YEAR:
        return names[month - 1]
    return str(month)


def _text_primary(palette: FluentPalette) -> QColor:
    return mix(palette.window_bg, palette.text_primary)


def _text_secondary(palette: FluentPalette) -> QColor:
    return mix(palette.window_bg, palette.text_secondary)


def _text_tertiary(palette: FluentPalette) -> QColor:
    return mix(palette.window_bg, palette.text_tertiary)
