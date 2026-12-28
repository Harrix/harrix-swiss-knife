"""Beat Saber Charts tab: Clear-goal dashboard and activity heatmap."""

from __future__ import annotations

from datetime import date, datetime
from typing import TYPE_CHECKING, Any

from PySide6.QtCore import Qt
from PySide6.QtGui import QColor, QPainter, QPaintEvent
from PySide6.QtWidgets import (
    QFrame,
    QGroupBox,
    QHBoxLayout,
    QLabel,
    QRadioButton,
    QScrollArea,
    QSizePolicy,
    QVBoxLayout,
    QWidget,
)

from harrix_swiss_knife.apps.beat_saber.fitness_calories import (
    FITNESS_CALORIES_EXERCISE_NAME,
    beat_saber_kcal_by_day,
    resolve_fitness_db_path,
)
from harrix_swiss_knife.apps.common.calendar_heatmap import heatmap_year_bands
from harrix_swiss_knife.apps.common.chart_page_chrome import (
    ChartToolbar,
    MetricStrip,
    build_chart_type_radios,
    polish_chart_type_group,
)
from harrix_swiss_knife.apps.common.chart_widgets import KpiRow, KpiSpec
from harrix_swiss_knife.apps.common.tracker_layout_chrome import quiet_group_box
from harrix_swiss_knife.apps.common.ui_chrome import (
    BRAND_INK,
    BUTTON_DANGER_BG,
    BUTTON_SUCCESS_BG,
    HAIRLINE,
    MUTED_TEXT,
    SELECTION_BORDER,
    muted_caption_qss,
)
from harrix_swiss_knife.apps.common.year_heatmap import YearHeatmapStack
from harrix_swiss_knife.apps.habits.habit_process_charts import (
    habit_calendar_model,
    habit_legend_colors,
    habit_period_stats,
    habit_token_color,
)
from harrix_swiss_knife.beat_saber_saves.clear_goal import (
    CLEAR_GOAL_CHOICES,
    CLEAR_GOAL_DEFAULT,
    clear_goal_require_screenshot_from_config,
)
from harrix_swiss_knife.fluent.tokens import SPACE_M, SPACE_S, SPACE_XS
from harrix_swiss_knife.fluent.widgets.card_base import FluentCard
from harrix_swiss_knife.fluent.widgets.enums import TextRole, TextStyle
from harrix_swiss_knife.fluent.widgets.text import CaptionLabel
from harrix_swiss_knife.fluent.widgets.text_base import FluentText
from harrix_swiss_knife.qt_lucide_icon import create_lucide_icon

if TYPE_CHECKING:
    from harrix_swiss_knife.apps.beat_saber.database_manager import (
        ClearGoalReport,
        DatabaseManager,
        SourceStat,
    )

_CHART_OPTIONS: tuple[tuple[str, str], ...] = (
    ("clear_goal", "Clear goal"),
    ("heatmap", "Heatmap"),
    ("calories", "Calories"),
)
_HEATMAP_KEYS = frozenset({"heatmap", "calories"})
_COLUMN_KEYS: tuple[str, ...] = ("pc", "quest", "combined")
_COLUMN_LABELS: dict[str, str] = {
    "pc": "PC",
    "quest": "Quest",
    "combined": "PC + Quest",
}
_COLUMN_ICONS: dict[str, str] = {
    "pc": "monitor",
    "quest": "rectangle-goggles",
    "combined": "layers",
}
_PCT_HIGH = 80.0
_PCT_MID = 50.0


class BeatSaberChartsPanel(QWidget):
    """Left chart-type radios and a Clear-goal dashboard or activity heatmap."""

    def __init__(self, parent: QWidget | None = None) -> None:
        """Build an empty Charts shell; call `set_database` then `refresh`."""
        super().__init__(parent)
        self._db: DatabaseManager | None = None
        self._app_config: dict[str, Any] = {}
        self._clear_goal = CLEAR_GOAL_DEFAULT
        self._heatmap_year: int | None = None
        self._activity: dict[date, int] = {}

        root = QHBoxLayout(self)
        root.setContentsMargins(SPACE_S, SPACE_S, SPACE_S, SPACE_S)
        root.setSpacing(SPACE_S)

        left = QWidget(self)
        left_layout = QVBoxLayout(left)
        left_layout.setContentsMargins(0, 0, 0, 0)
        left_layout.setSpacing(SPACE_S)
        group = QGroupBox("Chart", left)
        group.setObjectName("groupBox_beat_saber_charts")
        group_layout = QVBoxLayout(group)
        button_group, radios = build_chart_type_radios(group, _CHART_OPTIONS, checked_key="clear_goal")
        for radio in radios.values():
            group_layout.addWidget(radio)
            radio.toggled.connect(self._on_chart_type_changed)
        polish_chart_type_group(group)
        quiet_group_box(group)
        left_layout.addWidget(group)
        left_layout.addStretch(1)
        left.setFixedWidth(200)
        self._radios = radios
        self._button_group = button_group

        right = QWidget(self)
        right_layout = QVBoxLayout(right)
        right_layout.setContentsMargins(0, 0, 0, 0)
        right_layout.setSpacing(SPACE_XS)

        # Goal caption + Refresh / year nav share one row (toolbar back on the right).
        top_row = QHBoxLayout()
        top_row.setSpacing(SPACE_S)
        top_row.setAlignment(Qt.AlignmentFlag.AlignTop)
        self._goal_caption = CaptionLabel("", right)
        self._goal_caption.setWordWrap(True)
        top_row.addWidget(self._goal_caption, stretch=1)

        self._toolbar = ChartToolbar()
        toolbar_frame = self._toolbar.build(right)
        toolbar_frame.setObjectName("frame_charts_controls_refresh")
        toolbar_frame.setSizePolicy(QSizePolicy.Policy.Maximum, QSizePolicy.Policy.Fixed)
        top_row.addWidget(toolbar_frame, 0, Qt.AlignmentFlag.AlignTop | Qt.AlignmentFlag.AlignRight)
        self._toolbar.polish()
        self._toolbar.connect_refresh(self.refresh)
        self._toolbar.connect_presets(
            prev_year=self._on_heatmap_prev_year,
            next_year=self._on_heatmap_next_year,
        )
        self._toolbar.set_mode("refresh_only")
        right_layout.addLayout(top_row)

        self._metrics = MetricStrip(right)
        right_layout.addWidget(self._metrics)

        self._report_host = QScrollArea(right)
        self._report_host.setWidgetResizable(True)
        self._report_host.setFrameShape(QFrame.Shape.NoFrame)
        self._report_host.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        self._report_body = QWidget(self._report_host)
        self._report_layout = QVBoxLayout(self._report_body)
        self._report_layout.setContentsMargins(0, 0, SPACE_S, 0)
        self._report_layout.setSpacing(SPACE_S)
        self._kpi_row = KpiRow(self._report_body)
        self._report_layout.addWidget(self._kpi_row)

        self._platform_row = QWidget(self._report_body)
        self._platform_layout = QHBoxLayout(self._platform_row)
        self._platform_layout.setContentsMargins(0, 0, 0, 0)
        self._platform_layout.setSpacing(SPACE_S)
        self._platform_cards: dict[str, _PlatformCard] = {}
        for key in _COLUMN_KEYS:
            card = _PlatformCard(self._platform_row)
            self._platform_layout.addWidget(card, stretch=1)
            self._platform_cards[key] = card
        self._report_layout.addWidget(self._platform_row)
        self._platform_note = CaptionLabel(
            "PC + Quest counts both platforms: full Quest alone is 50%.",
            self._report_body,
        )
        self._platform_note.setWordWrap(True)
        self._platform_note.setStyleSheet(muted_caption_qss())
        self._report_layout.addWidget(self._platform_note)

        self._difficulty_section = _SectionCard("By difficulty (Standard)", self._report_body)
        self._difficulty_section.set_icon("bar-chart-3")
        self._report_layout.addWidget(self._difficulty_section)

        self._mode_section = _SectionCard("By mode", self._report_body)
        self._mode_section.set_icon("swords")
        self._report_layout.addWidget(self._mode_section)
        self._report_layout.addStretch(1)
        self._report_host.setWidget(self._report_body)

        self._heatmap_host = QWidget(right)
        self._heatmap_layout = QVBoxLayout(self._heatmap_host)
        self._heatmap_layout.setContentsMargins(0, 0, 0, 0)
        self._heatmap_layout.setSpacing(SPACE_S)

        right_layout.addWidget(self._report_host, stretch=1)
        right_layout.addWidget(self._heatmap_host, stretch=1)

        root.addWidget(left)
        root.addWidget(right, stretch=1)
        self._apply_chart_mode_visibility()

    def refresh(self) -> None:
        """Reload the active chart from the database."""
        key = self._active_chart_key()
        if key in _HEATMAP_KEYS:
            self._render_active_heatmap()
            return
        if self._db is None:
            return
        self._render_clear_goal_report()

    def set_app_config(self, config: dict[str, Any] | None) -> None:
        """Attach app config used to resolve the Fitness database path."""
        self._app_config = dict(config or {})
        if self._active_chart_key() == "calories":
            self.refresh()

    def set_clear_goal(self, goal: str) -> None:
        """Update the Clear-goal setting used by the report."""
        self._clear_goal = goal or CLEAR_GOAL_DEFAULT
        if self._active_chart_key() == "clear_goal":
            self.refresh()

    def set_database(self, db: DatabaseManager | None) -> None:
        """Attach the tracker database (or clear it)."""
        self._db = db
        self.refresh()

    def _active_chart_key(self) -> str:
        for key, radio in self._radios.items():
            if radio.isChecked():
                return key
        return "clear_goal"

    def _apply_chart_mode_visibility(self) -> None:
        key = self._active_chart_key()
        is_heatmap = key in _HEATMAP_KEYS
        self._report_host.setVisible(not is_heatmap)
        self._heatmap_host.setVisible(is_heatmap)
        self._goal_caption.setVisible(True)
        self._metrics.setVisible(is_heatmap)
        if is_heatmap:
            self._toolbar.set_mode("heatmap")
            # Year nav only — Beat Saber heatmap does not use the Period combo.
            if self._toolbar.label_period is not None:
                self._toolbar.label_period.hide()
            if self._toolbar.combo_period is not None:
                self._toolbar.combo_period.hide()
        else:
            self._toolbar.set_mode("refresh_only")

    def _clear_heatmap_layout(self) -> None:
        while self._heatmap_layout.count():
            item = self._heatmap_layout.takeAt(0)
            widget = item.widget() if item is not None else None
            if widget is not None:
                widget.deleteLater()

    def _goal_label(self) -> str:
        for key, label in CLEAR_GOAL_CHOICES:
            if key == self._clear_goal:
                return label
        return self._clear_goal

    def _on_chart_type_changed(self, *_args: object) -> None:
        sender = self.sender()
        if isinstance(sender, QRadioButton) and not sender.isChecked():
            return
        self._apply_chart_mode_visibility()
        self.refresh()

    def _on_heatmap_next_year(self) -> None:
        today = datetime.now().astimezone().date()
        year = self._heatmap_year or today.year
        self._heatmap_year = min(year + 1, today.year)
        self._render_active_heatmap()

    def _on_heatmap_prev_year(self) -> None:
        today = datetime.now().astimezone().date()
        year = self._heatmap_year or today.year
        years = sorted({day.year for day in self._activity if day.year <= today.year})
        min_year = years[0] if years else today.year
        self._heatmap_year = max(year - 1, min_year)
        self._render_active_heatmap()

    def _populate_dashboard(self, report: ClearGoalReport) -> None:
        combined_songs = report.songs["combined"]
        combined_charts = report.standard_charts["combined"]
        combined_fc = report.full_combo["combined"]
        combined_ss = report.ss_full_combo["combined"]
        self._kpi_row.set_metrics(
            [
                KpiSpec(
                    "Songs cleared",
                    _format_percent(combined_songs),
                    detail=_format_fraction(combined_songs),
                    trend=_percent_trend(combined_songs.percent),
                    icon="music",
                ),
                KpiSpec(
                    "Standard charts",
                    _format_percent(combined_charts),
                    detail=_format_fraction(combined_charts),
                    trend=_percent_trend(combined_charts.percent),
                    icon="layout-grid",
                ),
                KpiSpec(
                    "Full Combo",
                    _format_percent(combined_fc),
                    detail=_format_fraction(combined_fc),
                    trend=_percent_trend(combined_fc.percent),
                    icon="circle-check",
                ),
                KpiSpec(
                    "SS Full Combo",
                    _format_percent(combined_ss),
                    detail=_format_fraction(combined_ss),
                    trend=_percent_trend(combined_ss.percent),
                    icon="trophy",
                ),
            ]
        )
        for key, card in self._platform_cards.items():
            card.set_platform(
                key=key,
                songs=report.songs[key],
                charts=report.standard_charts[key],
            )
        self._difficulty_section.set_rows(list(report.by_difficulty))
        mode_rows = [(name, stats) for name, stats in report.by_characteristic if name != "Standard"]
        self._mode_section.set_rows(mode_rows)
        self._mode_section.setVisible(bool(mode_rows))

    def _render_active_heatmap(self) -> None:
        """Render clears or Fitness calories heatmap for the selected radio."""
        if self._active_chart_key() == "calories":
            self._render_calories_heatmap()
            return
        self._render_heatmap()

    def _render_calories_heatmap(self) -> None:
        """Show daily Oculus Move kcal from Fitness as a year heatmap."""
        fitness_path = resolve_fitness_db_path(self._app_config)
        self._goal_caption.setText(f"{FITNESS_CALORIES_EXERCISE_NAME} calories by day (from Fitness)")
        self._goal_caption.setStyleSheet(muted_caption_qss())
        if fitness_path is None:
            self._clear_heatmap_layout()
            self._activity = {}
            self._render_heatmap_empty(
                "Fitness database not found. Set sqlite_fitness in config.json.",
            )
            return
        self._activity = beat_saber_kcal_by_day(fitness_path)
        self._render_year_activity_heatmap(
            caption=f"{FITNESS_CALORIES_EXERCISE_NAME} calories by day (from Fitness)",
            title_prefix=f"{FITNESS_CALORIES_EXERCISE_NAME} kcal",
            tooltip_label="kcal",
            metric_days="Days with calories",
            metric_total="kcal in view",
            empty_message=(
                f"No {FITNESS_CALORIES_EXERCISE_NAME} calorie logs in Fitness. Add the exercise and log sessions there."
            ),
        )

    def _render_clear_goal_report(self) -> None:
        if self._db is None:
            return
        require_screenshot = clear_goal_require_screenshot_from_config(self._app_config)
        report = self._db.clear_goal_report(
            clear_goal=self._clear_goal,
            require_screenshot=require_screenshot,
        )
        caption = f"Clear goal: {self._goal_label()}"
        if require_screenshot:
            caption = f"{caption} · screenshot required"
        self._goal_caption.setText(caption)
        self._goal_caption.setStyleSheet(muted_caption_qss())
        self._metrics.set_metrics([])
        self._populate_dashboard(report)

    def _render_heatmap(self) -> None:
        if self._db is None:
            self._clear_heatmap_layout()
            self._activity = {}
            self._render_heatmap_empty("No new clears to show.")
            return
        self._activity = self._db.clear_activity_by_day()
        self._render_year_activity_heatmap(
            caption="New chart clears by day (first time each chart was cleared)",
            title_prefix="New clears",
            tooltip_label="New clears",
            metric_days="Days with new clears",
            metric_total="New clears in view",
            empty_message="No new clears to show.",
        )

    def _render_heatmap_empty(self, message: str) -> None:
        empty = FluentText(message, word_wrap=True, role=TextRole.SECONDARY)
        self._heatmap_layout.addWidget(empty)
        self._heatmap_layout.addStretch(1)
        self._metrics.set_metrics([])

    def _render_year_activity_heatmap(
        self,
        *,
        caption: str,
        title_prefix: str,
        tooltip_label: str,
        metric_days: str,
        metric_total: str,
        empty_message: str,
    ) -> None:
        """Paint `self._activity` as a year heatmap with shared chrome."""
        self._clear_heatmap_layout()
        today = datetime.now().astimezone().date()
        years = sorted({day.year for day in self._activity if day.year <= today.year}, reverse=True)
        self._goal_caption.setText(caption)
        self._goal_caption.setStyleSheet(muted_caption_qss())
        if not years:
            self._render_heatmap_empty(empty_message)
            return

        focus_year = self._heatmap_year or years[0]
        if focus_year not in years:
            focus_year = years[0]
        self._heatmap_year = focus_year
        bands = heatmap_year_bands([focus_year], today=today)
        if not bands:
            self._render_heatmap_empty(empty_message)
            return

        start = bands[-1][1]
        end = bands[0][2]
        first_day = min(self._activity)
        tokens, _marks, legend, bin_count = habit_calendar_model(
            self._activity,
            start,
            end,
            is_bool=False,
            activity_start=first_day,
            today=today,
        )
        colors = {cell: habit_token_color(state, bin_count=bin_count) for cell, state in tokens.items()}
        tips = {cell: f"{cell.isoformat()}\n{tooltip_label}: {self._activity.get(cell, 0)}" for cell in tokens}
        title = QLabel(f"{title_prefix} · {focus_year}  ·  hover a day for count")
        title.setStyleSheet(f"color: {MUTED_TEXT};")
        self._heatmap_layout.addWidget(title)
        stack = YearHeatmapStack()
        stack.set_years(
            bands,
            colors,
            legend=habit_legend_colors(legend, bin_count=bin_count),
            marks=None,
            tooltips=tips,
        )
        stack.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        self._heatmap_layout.addWidget(stack, 1)
        stats = habit_period_stats(self._activity, start, end, is_bool=False, today=today)
        best = max((self._activity.get(day, 0) for day in self._activity if start <= day <= end), default=0)
        self._metrics.set_metrics(
            [
                (metric_days, str(stats.completed)),
                (metric_total, str(int(stats.total))),
                ("Best day", str(int(best))),
                ("Longest streak", str(stats.longest_streak)),
            ]
        )


class _BreakdownRow(QWidget):
    """One named metric with three compact platform progress cells."""

    def __init__(self, parent: QWidget | None = None) -> None:
        """Create an empty breakdown row."""
        super().__init__(parent)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
        layout = QHBoxLayout(self)
        layout.setContentsMargins(0, 2, 0, 2)
        layout.setSpacing(SPACE_S)
        self._name = FluentText("", self, style=TextStyle.BODY_STRONG)
        self._name.setMinimumWidth(120)
        layout.addWidget(self._name, stretch=2)
        self._cells: dict[str, tuple[CaptionLabel, _RoundedBar, FluentText]] = {}
        for key in _COLUMN_KEYS:
            cell = QWidget(self)
            cell_layout = QVBoxLayout(cell)
            cell_layout.setContentsMargins(0, 0, 0, 0)
            cell_layout.setSpacing(2)
            caption = CaptionLabel(_COLUMN_LABELS[key], cell)
            bar = _RoundedBar(cell)
            value = FluentText("", cell, style=TextStyle.BODY_STRONG)
            cell_layout.addWidget(caption)
            cell_layout.addWidget(bar)
            cell_layout.addWidget(value)
            layout.addWidget(cell, stretch=3)
            self._cells[key] = (caption, bar, value)

    def set_row(self, name: str, stats: dict[str, SourceStat]) -> None:
        """Fill the row for one difficulty or characteristic."""
        self._name.setText(name)
        for key, (caption, bar, value) in self._cells.items():
            stat = stats[key]
            color = _percent_color(stat.percent)
            caption.setText(_COLUMN_LABELS[key])
            bar.set_progress(round(stat.percent), color)
            value.setText(f"{_format_percent(stat)}  ·  {_format_fraction(stat)}")
            value.setStyleSheet(f"color: {color}; background: transparent;")


class _PlatformCard(FluentCard):
    """One platform column: large percent plus song/chart fractions."""

    def __init__(self, parent: QWidget | None = None) -> None:
        """Create an empty platform summary card."""
        super().__init__(parent)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
        root = QVBoxLayout(self)
        root.setContentsMargins(SPACE_M, SPACE_S, SPACE_M, SPACE_S)
        root.setSpacing(SPACE_XS)

        header = QHBoxLayout()
        header.setSpacing(SPACE_S)
        self._icon = QLabel(self)
        self._icon.setFixedSize(20, 20)
        self._title = FluentText("", self, style=TextStyle.BODY_STRONG)
        header.addWidget(self._icon, 0, Qt.AlignmentFlag.AlignVCenter)
        header.addWidget(self._title, stretch=1)
        root.addLayout(header)

        self._percent = FluentText("", self, style=TextStyle.TITLE_LARGE)
        root.addWidget(self._percent)
        self._songs = CaptionLabel("", self)
        self._charts = CaptionLabel("", self)
        root.addWidget(self._songs)
        root.addWidget(self._charts)
        self._bar = _RoundedBar(self)
        root.addWidget(self._bar)

    def set_platform(
        self,
        *,
        key: str,
        songs: SourceStat,
        charts: SourceStat,
    ) -> None:
        """Fill the card for one of PC / Quest / PC+Quest."""
        label = _COLUMN_LABELS[key]
        icon_name = _COLUMN_ICONS[key]
        color = _percent_color(songs.percent)
        self._title.setText(label)
        qicon = create_lucide_icon(icon_name, 20, color=MUTED_TEXT)
        self._icon.setPixmap(qicon.pixmap(20, 20))
        self._percent.setText(_format_percent(songs))
        self._percent.setStyleSheet(f"color: {color}; background: transparent;")
        self._songs.setText(f"Songs {_format_fraction(songs)}")
        self._charts.setText(f"Charts {_format_fraction(charts)}")
        self._bar.set_progress(round(songs.percent), color)


class _RoundedBar(QWidget):
    """Capsule progress track; keeps rounding when the fill is only a few pixels wide."""

    def __init__(self, parent: QWidget | None = None, *, height: int = 8) -> None:
        """Create an empty bar with a fixed height."""
        super().__init__(parent)
        self._value = 0
        self._fill = MUTED_TEXT
        self.setFixedHeight(height)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)

    def paintEvent(self, _event: QPaintEvent) -> None:  # noqa: N802
        """Draw the track and a width-aware rounded fill."""
        painter = QPainter(self)
        painter.setRenderHint(QPainter.RenderHint.Antialiasing)
        painter.setPen(Qt.PenStyle.NoPen)
        track = self.rect()
        track_radius = track.height() / 2
        painter.setBrush(QColor(HAIRLINE))
        painter.drawRoundedRect(track, track_radius, track_radius)
        if self._value <= 0 or track.width() <= 0:
            return
        fill_width = max(1, round(track.width() * self._value / 100))
        fill_width = min(fill_width, track.width())
        fill_radius = min(track_radius, fill_width / 2)
        painter.setBrush(QColor(self._fill))
        painter.drawRoundedRect(0, 0, fill_width, track.height(), fill_radius, fill_radius)

    def set_progress(self, value: int, color: str) -> None:
        """Set 0-100 progress and fill color."""
        self._value = max(0, min(100, value))
        self._fill = color
        self.update()


class _SectionCard(FluentCard):
    """Titled group of breakdown rows."""

    def __init__(self, title: str, parent: QWidget | None = None) -> None:
        """Create a section card with a bold title."""
        super().__init__(parent)
        root = QVBoxLayout(self)
        root.setContentsMargins(SPACE_M, SPACE_S, SPACE_M, SPACE_S)
        root.setSpacing(SPACE_XS)
        header = QHBoxLayout()
        header.setSpacing(SPACE_S)
        self._icon = QLabel(self)
        self._icon.setFixedSize(18, 18)
        self._title = FluentText(title, self, style=TextStyle.SUBTITLE)
        header.addWidget(self._icon, 0, Qt.AlignmentFlag.AlignVCenter)
        header.addWidget(self._title, stretch=1)
        root.addLayout(header)
        self._body = QVBoxLayout()
        self._body.setContentsMargins(0, 0, 0, 0)
        self._body.setSpacing(0)
        root.addLayout(self._body)

    def set_icon(self, name: str) -> None:
        """Show a Lucide icon next to the section title."""
        qicon = create_lucide_icon(name, 18, color=BRAND_INK)
        self._icon.setPixmap(qicon.pixmap(18, 18))

    def set_rows(self, rows: list[tuple[str, dict[str, SourceStat]]]) -> None:
        """Replace breakdown rows."""
        while self._body.count():
            item = self._body.takeAt(0)
            widget = item.widget() if item is not None else None
            if widget is not None:
                widget.deleteLater()
        for name, stats in rows:
            row = _BreakdownRow(self)
            row.set_row(name, stats)
            self._body.addWidget(row)


def _format_fraction(stat: SourceStat) -> str:
    if stat.total <= 0:
        return str(stat.done)
    return f"{stat.done} / {stat.total}"


def _format_percent(stat: SourceStat) -> str:
    return f"{stat.percent:.0f}%"


def _percent_color(percent: float) -> str:
    if percent >= _PCT_HIGH:
        return BUTTON_SUCCESS_BG
    if percent >= _PCT_MID:
        return SELECTION_BORDER
    if percent > 0:
        return BUTTON_DANGER_BG
    return MUTED_TEXT


def _percent_trend(percent: float) -> str:
    if percent >= _PCT_HIGH:
        return "up"
    if percent <= 0:
        return "down"
    return "flat"
