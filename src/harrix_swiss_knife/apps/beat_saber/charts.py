"""Beat Saber Charts tab: Clear-goal dashboard and activity heatmap."""

from __future__ import annotations

from datetime import date, datetime
from typing import TYPE_CHECKING

from PySide6.QtCore import Qt
from PySide6.QtWidgets import (
    QFrame,
    QGroupBox,
    QHBoxLayout,
    QLabel,
    QProgressBar,
    QRadioButton,
    QScrollArea,
    QSizePolicy,
    QVBoxLayout,
    QWidget,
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
from harrix_swiss_knife.beat_saber_saves.clear_goal import CLEAR_GOAL_CHOICES, CLEAR_GOAL_DEFAULT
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
)
_COLUMN_KEYS: tuple[str, ...] = ("pc", "quest", "either")
_COLUMN_LABELS: dict[str, str] = {
    "pc": "PC",
    "quest": "Quest",
    "either": "Either",
}
_COLUMN_ICONS: dict[str, str] = {
    "pc": "monitor",
    "quest": "smartphone",
    "either": "layers",
}
_PCT_HIGH = 80.0
_PCT_MID = 50.0


class BeatSaberChartsPanel(QWidget):
    """Left chart-type radios and a Clear-goal dashboard or activity heatmap."""

    def __init__(self, parent: QWidget | None = None) -> None:
        """Build an empty Charts shell; call `set_database` then `refresh`."""
        super().__init__(parent)
        self._db: DatabaseManager | None = None
        self._clear_goal = CLEAR_GOAL_DEFAULT
        self._heatmap_year: int | None = None
        self._activity: dict[date, int] = {}

        root = QHBoxLayout(self)
        root.setContentsMargins(SPACE_M, SPACE_M, SPACE_M, SPACE_M)
        root.setSpacing(SPACE_M)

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
        right_layout.setSpacing(SPACE_S)

        self._toolbar = ChartToolbar()
        toolbar_frame = self._toolbar.build(right)
        right_layout.addWidget(toolbar_frame)
        self._toolbar.polish()
        self._toolbar.connect_refresh(self.refresh)
        self._toolbar.connect_presets(
            prev_year=self._on_heatmap_prev_year,
            next_year=self._on_heatmap_next_year,
        )
        self._toolbar.set_mode("labels_only")

        self._goal_caption = CaptionLabel("", right)
        self._goal_caption.setWordWrap(True)
        right_layout.addWidget(self._goal_caption)

        self._metrics = MetricStrip(right)
        right_layout.addWidget(self._metrics)

        self._report_host = QScrollArea(right)
        self._report_host.setWidgetResizable(True)
        self._report_host.setFrameShape(QFrame.Shape.NoFrame)
        self._report_host.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        self._report_body = QWidget(self._report_host)
        self._report_layout = QVBoxLayout(self._report_body)
        self._report_layout.setContentsMargins(0, 0, SPACE_S, 0)
        self._report_layout.setSpacing(SPACE_M)
        self._kpi_row = KpiRow(self._report_body)
        self._report_layout.addWidget(self._kpi_row)

        self._platform_row = QWidget(self._report_body)
        self._platform_layout = QHBoxLayout(self._platform_row)
        self._platform_layout.setContentsMargins(0, 0, 0, 0)
        self._platform_layout.setSpacing(SPACE_M)
        self._platform_cards: dict[str, _PlatformCard] = {}
        for key in _COLUMN_KEYS:
            card = _PlatformCard(self._platform_row)
            self._platform_layout.addWidget(card, stretch=1)
            self._platform_cards[key] = card
        self._report_layout.addWidget(self._platform_row)
        self._platform_note = CaptionLabel(
            "Either = cleared on PC or Quest (union), not PC+Quest as a sum.",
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
        if self._db is None:
            return
        key = self._active_chart_key()
        if key == "heatmap":
            self._render_heatmap()
        else:
            self._render_clear_goal_report()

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
        is_heatmap = key == "heatmap"
        self._report_host.setVisible(not is_heatmap)
        self._heatmap_host.setVisible(is_heatmap)
        self._goal_caption.setVisible(True)
        self._metrics.setVisible(is_heatmap)
        if is_heatmap:
            self._toolbar.set_mode("heatmap")
        else:
            self._toolbar.set_mode("labels_only")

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
        self._render_heatmap()

    def _on_heatmap_prev_year(self) -> None:
        today = datetime.now().astimezone().date()
        year = self._heatmap_year or today.year
        years = sorted({day.year for day in self._activity if day.year <= today.year})
        min_year = years[0] if years else today.year
        self._heatmap_year = max(year - 1, min_year)
        self._render_heatmap()

    def _populate_dashboard(self, report: ClearGoalReport) -> None:
        either_songs = report.songs["either"]
        either_charts = report.standard_charts["either"]
        either_fc = report.full_combo["either"]
        either_ss = report.ss_full_combo["either"]
        self._kpi_row.set_metrics(
            [
                KpiSpec(
                    "Songs cleared",
                    _format_percent(either_songs),
                    detail=_format_fraction(either_songs),
                    trend=_percent_trend(either_songs.percent),
                    icon="music",
                ),
                KpiSpec(
                    "Standard charts",
                    _format_percent(either_charts),
                    detail=_format_fraction(either_charts),
                    trend=_percent_trend(either_charts.percent),
                    icon="layout-grid",
                ),
                KpiSpec(
                    "Full Combo",
                    _format_percent(either_fc),
                    detail=_format_fraction(either_fc),
                    trend=_percent_trend(either_fc.percent),
                    icon="circle-check",
                ),
                KpiSpec(
                    "SS Full Combo",
                    _format_percent(either_ss),
                    detail=_format_fraction(either_ss),
                    trend=_percent_trend(either_ss.percent),
                    icon="trophy",
                ),
            ]
        )
        songs_pc = report.songs["pc"]
        songs_quest = report.songs["quest"]
        songs_either = report.songs["either"]
        charts_pc = report.standard_charts["pc"]
        charts_quest = report.standard_charts["quest"]
        charts_either = report.standard_charts["either"]
        song_overlap = _union_breakdown(songs_pc, songs_quest, songs_either)
        chart_overlap = _union_breakdown(charts_pc, charts_quest, charts_either)
        for key, card in self._platform_cards.items():
            note = ""
            if key == "either":
                note = (
                    f"Songs: PC-only {song_overlap[0]} · shared {song_overlap[1]} · "
                    f"Quest-only {song_overlap[2]}\n"
                    f"Charts: PC-only {chart_overlap[0]} · shared {chart_overlap[1]} · "
                    f"Quest-only {chart_overlap[2]}"
                )
            card.set_platform(
                key=key,
                songs=report.songs[key],
                charts=report.standard_charts[key],
                note=note,
            )
        self._difficulty_section.set_rows(list(report.by_difficulty))
        mode_rows = [(name, stats) for name, stats in report.by_characteristic if name != "Standard"]
        self._mode_section.set_rows(mode_rows)
        self._mode_section.setVisible(bool(mode_rows))

    def _render_clear_goal_report(self) -> None:
        if self._db is None:
            return
        report = self._db.clear_goal_report(clear_goal=self._clear_goal)
        self._goal_caption.setText(f"Clear goal: {self._goal_label()}")
        self._goal_caption.setStyleSheet(muted_caption_qss())
        self._metrics.set_metrics([])
        self._populate_dashboard(report)

    def _render_heatmap(self) -> None:
        if self._db is None:
            return
        self._clear_heatmap_layout()
        today = datetime.now().astimezone().date()
        self._activity = self._db.clear_activity_by_day()
        years = sorted({day.year for day in self._activity if day.year <= today.year}, reverse=True)
        self._goal_caption.setText("Clear activity by day (from sync observations)")
        self._goal_caption.setStyleSheet(muted_caption_qss())
        if not years:
            empty = FluentText("No clear activity to show.", word_wrap=True, role=TextRole.SECONDARY)
            self._heatmap_layout.addWidget(empty)
            self._heatmap_layout.addStretch(1)
            self._metrics.set_metrics([])
            return

        focus_year = self._heatmap_year or years[0]
        if focus_year not in years:
            focus_year = years[0]
        self._heatmap_year = focus_year
        bands = heatmap_year_bands([focus_year], today=today)
        if not bands:
            empty = FluentText("No clear activity to show.", word_wrap=True, role=TextRole.SECONDARY)
            self._heatmap_layout.addWidget(empty)
            self._heatmap_layout.addStretch(1)
            return

        start = bands[-1][1]
        end = bands[0][2]
        first_day = min(self._activity)
        tokens, marks, legend, bin_count = habit_calendar_model(
            self._activity,
            start,
            end,
            is_bool=False,
            activity_start=first_day,
            today=today,
        )
        colors = {cell: habit_token_color(state, bin_count=bin_count) for cell, state in tokens.items()}
        tips = {cell: f"{cell.isoformat()}\nClears observed: {self._activity.get(cell, 0)}" for cell in tokens}
        title = QLabel(f"Clear activity · {focus_year}")
        title.setStyleSheet(f"color: {MUTED_TEXT};")
        self._heatmap_layout.addWidget(title)
        stack = YearHeatmapStack()
        stack.set_years(
            bands,
            colors,
            legend=habit_legend_colors(legend, bin_count=bin_count),
            marks=marks,
            tooltips=tips,
        )
        stack.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        self._heatmap_layout.addWidget(stack, 1)
        stats = habit_period_stats(self._activity, start, end, is_bool=False, today=today)
        best = max((self._activity.get(day, 0) for day in self._activity if start <= day <= end), default=0)
        self._metrics.set_metrics(
            [
                ("Days with clears", str(stats.completed)),
                ("Clears in view", str(int(stats.total))),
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
        layout.setContentsMargins(0, SPACE_XS, 0, SPACE_XS)
        layout.setSpacing(SPACE_M)
        self._name = FluentText("", self, style=TextStyle.BODY_STRONG)
        self._name.setMinimumWidth(120)
        layout.addWidget(self._name, stretch=2)
        self._cells: dict[str, tuple[CaptionLabel, QProgressBar, FluentText]] = {}
        for key in _COLUMN_KEYS:
            cell = QWidget(self)
            cell_layout = QVBoxLayout(cell)
            cell_layout.setContentsMargins(0, 0, 0, 0)
            cell_layout.setSpacing(2)
            caption = CaptionLabel(_COLUMN_LABELS[key], cell)
            bar = QProgressBar(cell)
            bar.setRange(0, 100)
            bar.setTextVisible(False)
            bar.setFixedHeight(8)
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
            bar.setValue(round(stat.percent))
            bar.setStyleSheet(
                f"""
                QProgressBar {{
                    border: none;
                    background: {HAIRLINE};
                    border-radius: 4px;
                }}
                QProgressBar::chunk {{
                    background: {color};
                    border-radius: 4px;
                }}
                """
            )
            value.setText(f"{_format_percent(stat)}  ·  {_format_fraction(stat)}")
            value.setStyleSheet(f"color: {color}; background: transparent;")


class _PlatformCard(FluentCard):
    """One platform column: large percent plus song/chart fractions."""

    def __init__(self, parent: QWidget | None = None) -> None:
        """Create an empty platform summary card."""
        super().__init__(parent)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
        root = QVBoxLayout(self)
        root.setContentsMargins(SPACE_M, SPACE_M, SPACE_M, SPACE_M)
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
        self._note = CaptionLabel("", self)
        self._note.setWordWrap(True)
        self._note.setStyleSheet(muted_caption_qss())
        self._note.setVisible(False)
        root.addWidget(self._songs)
        root.addWidget(self._charts)
        root.addWidget(self._note)
        self._bar = QProgressBar(self)
        self._bar.setRange(0, 100)
        self._bar.setTextVisible(False)
        self._bar.setFixedHeight(8)
        root.addWidget(self._bar)

    def set_platform(
        self,
        *,
        key: str,
        songs: SourceStat,
        charts: SourceStat,
        note: str = "",
    ) -> None:
        """Fill the card for one of PC / Quest / either."""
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
        self._note.setText(note)
        self._note.setVisible(bool(note))
        self._bar.setValue(round(songs.percent))
        self._bar.setStyleSheet(
            f"""
            QProgressBar {{
                border: none;
                background: {HAIRLINE};
                border-radius: 4px;
            }}
            QProgressBar::chunk {{
                background: {color};
                border-radius: 4px;
            }}
            """
        )


class _SectionCard(FluentCard):
    """Titled group of breakdown rows."""

    def __init__(self, title: str, parent: QWidget | None = None) -> None:
        """Create a section card with a bold title."""
        super().__init__(parent)
        root = QVBoxLayout(self)
        root.setContentsMargins(SPACE_M, SPACE_M, SPACE_M, SPACE_M)
        root.setSpacing(SPACE_S)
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
        self._body.setSpacing(SPACE_XS)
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


def _union_breakdown(
    pc: SourceStat,
    quest: SourceStat,
    either: SourceStat,
) -> tuple[int, int, int]:
    """Return (pc_only, shared, quest_only) counts for a union column."""
    shared = pc.done + quest.done - either.done
    pc_only = either.done - quest.done
    quest_only = either.done - pc.done
    return max(0, pc_only), max(0, shared), max(0, quest_only)
