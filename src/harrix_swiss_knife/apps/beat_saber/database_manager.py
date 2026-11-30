"""SQLite helpers for the Beat Saber tracker."""

from __future__ import annotations

import sqlite3
from dataclasses import dataclass
from pathlib import Path

from harrix_swiss_knife.apps.common.qt_database_manager_base import QtSqliteDatabaseManagerBase
from harrix_swiss_knife.beat_saber_saves.chart_order import (
    characteristic_display_name,
    chart_label,
    chart_sort_key,
    difficulty_display_name,
    is_ss_rank,
)
from harrix_swiss_knife.beat_saber_saves.ingest import STANDARD_DIFFICULTIES
from harrix_swiss_knife.beat_saber_saves.pack_order import is_hidden_pack, pack_sort_key
from harrix_swiss_knife.beat_saber_saves.report import DIFFICULTY_NAMES


@dataclass(frozen=True, slots=True)
class ChartProgressRow:
    """One catalog chart with optional PC and Quest clears."""

    characteristic: str
    difficulty: int
    difficulty_name: str
    label: str
    pc: SourceClearState | None
    quest: SourceClearState | None


@dataclass(frozen=True, slots=True)
class ClearDetail:
    """One clear row for the song detail dialog."""

    characteristic: str
    difficulty: int
    difficulty_name: str
    source: str
    rank_name: str
    full_combo: bool
    high_score: int
    play_count: int
    observed_at: str
    is_new: bool


class DatabaseManager(QtSqliteDatabaseManagerBase):
    """Beat Saber tracker database (Qt connection + sqlite3 query helpers)."""

    def __init__(self, db_filename: str) -> None:
        """Open the tracker database at `db_filename`."""
        super().__init__(prefix="beat_saber_db", db_filename=db_filename)
        self.ensure_schema()

    @property
    def db_path(self) -> Path:
        """Return the SQLite file path."""
        return Path(self._db_filename)

    def ensure_schema(self) -> None:
        """Add optional columns used by the redesigned tracker UI."""
        with sqlite3.connect(self.db_path) as conn:
            if not conn.execute("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'songs'").fetchone():
                return
            cols = {str(row[1]) for row in conn.execute("PRAGMA table_info(songs)")}
            if "cover_url" not in cols:
                conn.execute("ALTER TABLE songs ADD COLUMN cover_url TEXT NOT NULL DEFAULT ''")
            conn.commit()

    def is_empty_tracker(self) -> bool:
        """Return `True` when catalog and clears are empty (first-run seed needed)."""
        with sqlite3.connect(self.db_path) as conn:
            songs = conn.execute("SELECT COUNT(*) FROM songs").fetchone()
            clears = conn.execute("SELECT COUNT(*) FROM clears_current").fetchone()
        return int(songs[0] if songs else 0) == 0 and int(clears[0] if clears else 0) == 0

    def latest_sync_run_id(self) -> int | None:
        """Return the newest `sync_runs._id`, or `None` when none exist."""
        with sqlite3.connect(self.db_path) as conn:
            row = conn.execute("SELECT MAX(_id) FROM sync_runs").fetchone()
        if row is None or row[0] is None:
            return None
        return int(row[0])

    def latest_sync_run_ids_by_source(self) -> dict[str, int]:
        """Return `{source: max sync_runs._id}` for PC and Quest syncs."""
        with sqlite3.connect(self.db_path) as conn:
            rows = conn.execute("SELECT source, MAX(_id) FROM sync_runs GROUP BY source").fetchall()
        return {str(source): int(max_id) for source, max_id in rows if max_id is not None}

    def list_clears(self, *, source: str, search: str) -> list[tuple[str, ...]]:
        """Return current clears rows (legacy helper)."""
        _headers, rows = self._score_clears(source=source, difficulty=None, search=search, pale_catalog=False)
        return [row.cells for row in rows if not row.is_pale]

    def list_compare(self, *, difficulty: int | None, search: str) -> list[tuple[str, ...]]:
        """Return compare rows that have at least one clear (legacy helper)."""
        _headers, rows = self._score_compare(difficulty=difficulty, search=search)
        return [row.cells for row in rows if not row.is_pale]

    def list_history(self, *, search: str, limit: int = 500) -> list[tuple[str, ...]]:
        """Return recent history rows (legacy helper)."""
        _headers, rows = self._score_history(search=search, limit=limit)
        return [row.cells for row in rows]

    def list_missing(
        self,
        *,
        source: str,
        difficulty: int | None,
        require_fc: bool,
        search: str,
    ) -> list[tuple[str, str, str, str, str]]:
        """Return missing official Standard rows (legacy helper)."""
        _headers, rows = self._score_missing(
            source=source,
            difficulty=difficulty,
            require_fc=require_fc,
            search=search,
        )
        out: list[tuple[str, str, str, str, str]] = []
        for row in rows:
            if row.is_pale:
                continue
            cells = row.cells
            out.append((cells[0], cells[1], cells[2], cells[3], row.level_id))
        return out

    def list_pack_songs(self, pack: str) -> list[PackSongSummary]:
        """Return songs in `pack` with PC/Quest chart progress rows."""
        latest_by_source = self.latest_sync_run_ids_by_source()
        with sqlite3.connect(self.db_path) as conn:
            songs = conn.execute(
                """
                SELECT level_id, title
                FROM songs
                WHERE is_official = 1 AND pack = ?
                ORDER BY title COLLATE NOCASE
                """,
                (pack,),
            ).fetchall()
            modes = conn.execute(
                """
                SELECT level_id, characteristic, difficulty
                FROM song_modes
                WHERE level_id IN (SELECT level_id FROM songs WHERE pack = ?)
                """,
                (pack,),
            ).fetchall()
            clears = conn.execute(
                """
                SELECT level_id, characteristic, difficulty, source, rank_name, full_combo,
                       high_score, sync_run_id
                FROM clears_current
                WHERE level_id NOT LIKE 'custom_level_%'
                  AND level_id IN (SELECT level_id FROM songs WHERE pack = ?)
                """,
                (pack,),
            ).fetchall()

        modes_by_level: dict[str, set[tuple[str, int]]] = {}
        for level_id, characteristic, difficulty in modes:
            modes_by_level.setdefault(str(level_id), set()).add((str(characteristic), int(difficulty)))

        clears_by_level: dict[str, dict[tuple[str, int, str], tuple[str, bool, int, bool]]] = {}
        for (
            level_id,
            characteristic,
            difficulty,
            source,
            rank_name,
            full_combo,
            high_score,
            sync_run_id,
        ) in clears:
            level_key = str(level_id)
            chart_key = (str(characteristic), int(difficulty), str(source))
            sync_i = int(sync_run_id) if sync_run_id is not None else None
            clears_by_level.setdefault(level_key, {})[chart_key] = (
                str(rank_name),
                bool(int(full_combo)),
                int(high_score),
                _is_new_for_source(str(source), sync_i, latest_by_source),
            )

        rows: list[PackSongSummary] = []
        for level_id_raw, title in songs:
            level_id = str(level_id_raw)
            level_clears = clears_by_level.get(level_id, {})
            chart_keys = set(modes_by_level.get(level_id, set()))
            if not chart_keys:
                chart_keys = {("Standard", diff) for diff in STANDARD_DIFFICULTIES}
            for characteristic, difficulty, _source in level_clears:
                chart_keys.add((characteristic, difficulty))
            charts = tuple(
                _chart_progress_row(characteristic, difficulty, level_clears)
                for characteristic, difficulty in sorted(chart_keys, key=lambda item: chart_sort_key(*item))
            )
            is_new_pc = any(row.pc is not None and row.pc.is_new for row in charts)
            is_new_quest = any(row.quest is not None and row.quest.is_new for row in charts)
            rows.append(
                PackSongSummary(
                    level_id=level_id,
                    title=str(title),
                    pack=pack,
                    is_new=is_new_pc or is_new_quest,
                    is_new_pc=is_new_pc,
                    is_new_quest=is_new_quest,
                    charts=charts,
                )
            )
        return rows

    def list_packs(self) -> list[PackSummary]:
        """Return official packs with clear progress and New badge state."""
        latest = self.latest_sync_run_id()
        with sqlite3.connect(self.db_path) as conn:
            songs = conn.execute(
                """
                SELECT pack, level_id, title
                FROM songs
                WHERE is_official = 1 AND pack != ''
                ORDER BY pack COLLATE NOCASE, title COLLATE NOCASE
                """
            ).fetchall()
            clears = conn.execute(
                """
                SELECT level_id, difficulty, source, sync_run_id
                FROM clears_current
                WHERE characteristic = 'Standard' AND level_id NOT LIKE 'custom_level_%'
                """
            ).fetchall()

        cleared_keys: set[tuple[str, int]] = set()
        new_levels: set[str] = set()
        for level_id, difficulty, _source, sync_run_id in clears:
            cleared_keys.add((str(level_id), int(difficulty)))
            if latest is not None and sync_run_id is not None and int(sync_run_id) == latest:
                new_levels.add(str(level_id))

        by_pack: dict[str, list[tuple[str, str]]] = {}
        for pack, level_id, title in songs:
            pack_name = str(pack)
            if is_hidden_pack(pack_name):
                continue
            by_pack.setdefault(pack_name, []).append((str(level_id), str(title)))

        rows: list[PackSummary] = []
        for pack, entries in sorted(by_pack.items(), key=lambda item: pack_sort_key(item[0])):
            level_ids = [level_id for level_id, _title in entries]
            total_charts = len(level_ids) * len(STANDARD_DIFFICULTIES)
            clears_count = sum(
                1 for level_id in level_ids for diff in STANDARD_DIFFICULTIES if (level_id, diff) in cleared_keys
            )
            rows.append(
                PackSummary(
                    pack=pack,
                    song_count=len(level_ids),
                    clears_count=clears_count,
                    total_charts=total_charts,
                    is_new=any(level_id in new_levels for level_id in level_ids),
                    song_level_ids=tuple(level_ids),
                )
            )
        return rows

    def list_score_rows(
        self,
        *,
        mode: str,
        source: str,
        difficulty: int | None,
        require_fc: bool,
        search: str,
    ) -> tuple[list[str], list[ScoreTableRow]]:
        """Return headers and rows for the unified Scores table `mode`."""
        if mode == "history":
            return self._score_history(search=search)
        if mode == "clears":
            return self._score_clears(source=source, difficulty=difficulty, search=search)
        if mode == "compare":
            return self._score_compare(difficulty=difficulty, search=search)
        return self._score_missing(
            source=source,
            difficulty=difficulty,
            require_fc=require_fc,
            search=search,
        )

    def needs_first_run_seed(self) -> bool:
        """Return `True` when no sync has completed yet (retry seed after a failed first open)."""
        with sqlite3.connect(self.db_path) as conn:
            sync_runs = conn.execute("SELECT COUNT(*) FROM sync_runs").fetchone()
        return int(sync_runs[0] if sync_runs else 0) == 0

    def official_level_ids(self) -> list[str]:
        """Return official catalog `level_id` values."""
        with sqlite3.connect(self.db_path) as conn:
            rows = conn.execute(
                "SELECT level_id FROM songs WHERE is_official = 1 ORDER BY title COLLATE NOCASE"
            ).fetchall()
        return [str(level_id) for (level_id,) in rows]

    def song_detail(self, level_id: str) -> SongDetail | None:
        """Return song metadata, current clears, and recent history for `level_id`."""
        latest_by_source = self.latest_sync_run_ids_by_source()
        with sqlite3.connect(self.db_path) as conn:
            song = conn.execute(
                "SELECT level_id, title, pack, is_official FROM songs WHERE level_id = ?",
                (level_id,),
            ).fetchone()
            if song is None:
                song = (level_id, level_id, "", 0)
            modes = conn.execute(
                """
                SELECT characteristic, difficulty
                FROM song_modes
                WHERE level_id = ?
                """,
                (level_id,),
            ).fetchall()
            clears = conn.execute(
                """
                SELECT characteristic, difficulty, source, rank_name, full_combo,
                       high_score, play_count, observed_at, sync_run_id
                FROM clears_current
                WHERE level_id = ?
                """,
                (level_id,),
            ).fetchall()
            history = conn.execute(
                """
                SELECT characteristic, difficulty, source, rank_name, full_combo,
                       high_score, play_count, observed_at, sync_run_id
                FROM clears_history
                WHERE level_id = ?
                ORDER BY observed_at DESC, _id DESC
                LIMIT 40
                """,
                (level_id,),
            ).fetchall()

        current = _clear_detail_rows(list(clears), latest_by_source=latest_by_source)
        current.sort(key=lambda row: (*chart_sort_key(row.characteristic, row.difficulty), row.source))
        chart_keys = {(str(characteristic), int(difficulty)) for characteristic, difficulty in modes}
        if not chart_keys:
            chart_keys = {("Standard", diff) for diff in STANDARD_DIFFICULTIES}
        for row in current:
            chart_keys.add((row.characteristic, row.difficulty))
        clears_map: dict[tuple[str, int, str], tuple[str, bool, int, bool]] = {
            (row.characteristic, row.difficulty, row.source): (
                row.rank_name,
                row.full_combo,
                row.high_score,
                row.is_new,
            )
            for row in current
        }
        charts = tuple(
            _chart_progress_row(characteristic, difficulty, clears_map)
            for characteristic, difficulty in sorted(chart_keys, key=lambda item: chart_sort_key(*item))
        )
        return SongDetail(
            level_id=str(song[0]),
            title=str(song[1]),
            pack=str(song[2]),
            is_official=bool(int(song[3])),
            is_new=any(row.is_new for row in current),
            clears=tuple(current),
            charts=charts,
            history=tuple(_clear_detail_rows(list(history), latest_by_source=latest_by_source)),
        )

    def summary_stats(self) -> SummaryStats:
        """Return aggregate counts for the summary label."""
        with sqlite3.connect(self.db_path) as conn:
            official = conn.execute("SELECT COUNT(*) FROM songs WHERE is_official = 1").fetchone()
            clears_pc = conn.execute(
                "SELECT COUNT(*) FROM clears_current WHERE source = 'pc' AND level_id NOT LIKE 'custom_level_%'"
            ).fetchone()
            clears_quest = conn.execute(
                "SELECT COUNT(*) FROM clears_current WHERE source = 'quest' AND level_id NOT LIKE 'custom_level_%'"
            ).fetchone()
            fc_pc = conn.execute(
                "SELECT COUNT(*) FROM clears_current WHERE source = 'pc' AND full_combo = 1 "
                "AND level_id NOT LIKE 'custom_level_%'"
            ).fetchone()
            fc_quest = conn.execute(
                "SELECT COUNT(*) FROM clears_current WHERE source = 'quest' AND full_combo = 1 "
                "AND level_id NOT LIKE 'custom_level_%'"
            ).fetchone()
            sync_runs = conn.execute("SELECT COUNT(*) FROM sync_runs").fetchone()
            missing = len(self.list_missing(source="best", difficulty=None, require_fc=False, search=""))
        return SummaryStats(
            official_songs=int(official[0] if official else 0),
            clears_pc=int(clears_pc[0] if clears_pc else 0),
            clears_quest=int(clears_quest[0] if clears_quest else 0),
            fc_pc=int(fc_pc[0] if fc_pc else 0),
            fc_quest=int(fc_quest[0] if fc_quest else 0),
            missing_standard=missing,
            sync_runs=int(sync_runs[0] if sync_runs else 0),
        )

    def _load_official_songs(self) -> list[tuple[str, str, str]]:
        with sqlite3.connect(self.db_path) as conn:
            return [
                (str(level_id), str(title), str(pack))
                for level_id, title, pack in conn.execute(
                    "SELECT level_id, title, pack FROM songs WHERE is_official = 1 ORDER BY title COLLATE NOCASE"
                ).fetchall()
            ]

    def _score_clears(
        self,
        *,
        source: str,
        difficulty: int | None,
        search: str,
        pale_catalog: bool = True,
    ) -> tuple[list[str], list[ScoreTableRow]]:
        headers = ["Song", "Pack", "Source", "Mode", "Diff", "Rank", "Full Combo", "Score", "Plays", "Observed"]
        latest_by_source = self.latest_sync_run_ids_by_source()
        needle = search.strip().casefold()
        diffs = STANDARD_DIFFICULTIES if difficulty is None else (difficulty,)
        songs = self._load_official_songs()
        with sqlite3.connect(self.db_path) as conn:
            clears = conn.execute(
                """
                SELECT level_id, characteristic, difficulty, source, rank_name, full_combo,
                       high_score, play_count, observed_at, sync_run_id
                FROM clears_current
                WHERE level_id NOT LIKE 'custom_level_%'
                """
            ).fetchall()

        by_key: dict[tuple[str, str, int, str], tuple[str, int, int, int, str, int | None]] = {}
        for (
            level_id,
            characteristic,
            diff,
            src,
            rank_name,
            full_combo,
            high_score,
            play_count,
            observed_at,
            sync_run_id,
        ) in clears:
            by_key[(str(level_id), str(characteristic), int(diff), str(src))] = (
                str(rank_name),
                int(full_combo),
                int(high_score),
                int(play_count),
                str(observed_at),
                int(sync_run_id) if sync_run_id is not None else None,
            )

        rows: list[ScoreTableRow] = []
        sources = (source,) if source in {"pc", "quest"} else ("pc", "quest")
        for level_id, title, pack in songs:
            if needle and needle not in title.casefold() and needle not in pack.casefold():
                continue
            for diff in diffs:
                for src in sources:
                    key = (level_id, "Standard", int(diff), src)
                    clear = by_key.get(key)
                    if clear is None and not pale_catalog:
                        continue
                    if clear is None:
                        rows.append(
                            ScoreTableRow(
                                level_id=level_id,
                                cells=(
                                    title,
                                    pack,
                                    src,
                                    "Standard",
                                    DIFFICULTY_NAMES[diff],
                                    "—",
                                    "—",
                                    "—",
                                    "—",
                                    "—",
                                ),
                                is_pale=True,
                            )
                        )
                        continue
                    rank_name, full_combo, high_score, play_count, observed_at, sync_id = clear
                    is_new_pc, is_new_quest = _new_flags_for_source(src, sync_id, latest_by_source)
                    rows.append(
                        ScoreTableRow(
                            level_id=level_id,
                            cells=(
                                title,
                                pack,
                                src,
                                "Standard",
                                DIFFICULTY_NAMES[diff],
                                rank_name,
                                "Full Combo" if full_combo else "—",
                                str(high_score),
                                str(play_count),
                                observed_at,
                            ),
                            is_pale=False,
                            is_new_pc=is_new_pc,
                            is_new_quest=is_new_quest,
                        )
                    )

        # Played OneSaber / NoArrows / 360 / etc. — shown when present (no pale catalog fill).
        title_by_id = {level_id: (title, pack) for level_id, title, pack in songs}
        for (level_id, characteristic, diff, src), clear in by_key.items():
            if characteristic == "Standard":
                continue
            if source in {"pc", "quest"} and src != source:
                continue
            if difficulty is not None and diff != difficulty:
                continue
            title, pack = title_by_id.get(level_id, (level_id, ""))
            if needle and needle not in title.casefold() and needle not in pack.casefold():
                continue
            rank_name, full_combo, high_score, play_count, observed_at, sync_id = clear
            diff_name = DIFFICULTY_NAMES[diff] if 0 <= diff < len(DIFFICULTY_NAMES) else str(diff)
            is_new_pc, is_new_quest = _new_flags_for_source(src, sync_id, latest_by_source)
            mode_name = characteristic_display_name(characteristic) or characteristic
            rows.append(
                ScoreTableRow(
                    level_id=level_id,
                    cells=(
                        title,
                        pack,
                        src,
                        mode_name,
                        diff_name,
                        rank_name,
                        "Full Combo" if full_combo else "—",
                        str(high_score),
                        str(play_count),
                        observed_at,
                    ),
                    is_pale=False,
                    is_new_pc=is_new_pc,
                    is_new_quest=is_new_quest,
                )
            )
        return headers, rows

    def _score_compare(self, *, difficulty: int | None, search: str) -> tuple[list[str], list[ScoreTableRow]]:
        headers = [
            "Song",
            "Pack",
            "Diff",
            "PC / Quest",
            "PC / Quest Full Combo",
            "PC / Quest Score",
            "Verdict",
        ]
        latest_by_source = self.latest_sync_run_ids_by_source()
        diffs = STANDARD_DIFFICULTIES if difficulty is None else (difficulty,)
        needle = search.strip().casefold()
        songs = self._load_official_songs()
        with sqlite3.connect(self.db_path) as conn:
            clears = conn.execute(
                """
                SELECT level_id, difficulty, source, full_combo, rank_name, max_rank,
                       high_score, sync_run_id
                FROM clears_current
                WHERE characteristic = 'Standard' AND level_id NOT LIKE 'custom_level_%'
                """
            ).fetchall()

        lookup: dict[tuple[str, int, str], tuple[str, int, int, int, int | None]] = {}
        for level_id, diff, src, full_combo, rank_name, max_rank, high_score, sync_run_id in clears:
            lookup[(str(level_id), int(diff), str(src))] = (
                str(rank_name),
                int(full_combo),
                int(max_rank),
                int(high_score),
                int(sync_run_id) if sync_run_id is not None else None,
            )

        rows: list[ScoreTableRow] = []
        for level_id, title, pack in songs:
            if needle and needle not in title.casefold() and needle not in pack.casefold():
                continue
            for diff in diffs:
                pc = lookup.get((level_id, int(diff), "pc"))
                quest = lookup.get((level_id, int(diff), "quest"))
                pale = pc is None and quest is None
                pc_rank = pc[0] if pc else "—"
                quest_rank = quest[0] if quest else "—"
                pc_fc = "Full Combo" if pc and pc[1] else "—"
                quest_fc = "Full Combo" if quest and quest[1] else "—"
                pc_score = str(pc[3]) if pc else "—"
                quest_score = str(quest[3]) if quest else "—"
                verdict = _compare_verdict(
                    (pc[0], pc[1], pc[2]) if pc else None,
                    (quest[0], quest[1], quest[2]) if quest else None,
                )
                is_new_pc = pc is not None and _is_new_for_source("pc", pc[4], latest_by_source)
                is_new_quest = quest is not None and _is_new_for_source("quest", quest[4], latest_by_source)
                rows.append(
                    ScoreTableRow(
                        level_id=level_id,
                        cells=(
                            title,
                            pack,
                            DIFFICULTY_NAMES[diff],
                            f"{pc_rank}/{quest_rank}",
                            f"{pc_fc}/{quest_fc}",
                            f"{pc_score}/{quest_score}",
                            verdict,
                        ),
                        is_pale=pale,
                        is_new_pc=is_new_pc,
                        is_new_quest=is_new_quest,
                    )
                )
        return headers, rows

    def _score_history(self, *, search: str, limit: int = 500) -> tuple[list[str], list[ScoreTableRow]]:
        headers = ["Observed", "Song", "Pack", "Source", "Mode", "Diff", "Rank", "Full Combo", "Score"]
        latest_by_source = self.latest_sync_run_ids_by_source()
        needle = search.strip().casefold()
        with sqlite3.connect(self.db_path) as conn:
            raw = conn.execute(
                """
                SELECT COALESCE(s.title, h.level_id) AS title,
                       COALESCE(s.pack, ''),
                       h.source,
                       h.characteristic,
                       h.difficulty,
                       h.rank_name,
                       h.full_combo,
                       h.high_score,
                       h.observed_at,
                       h.level_id,
                       h.sync_run_id
                FROM clears_history h
                LEFT JOIN songs s ON s.level_id = h.level_id
                WHERE h.level_id NOT LIKE 'custom_level_%'
                ORDER BY h.observed_at DESC, h._id DESC
                LIMIT ?
                """,
                (limit,),
            ).fetchall()
        rows: list[ScoreTableRow] = []
        for (
            title,
            pack,
            src,
            characteristic,
            difficulty,
            rank_name,
            full_combo,
            high_score,
            observed,
            level_id,
            sync_run_id,
        ) in raw:
            if needle and needle not in str(title).casefold() and needle not in str(pack).casefold():
                continue
            diff_name = (
                DIFFICULTY_NAMES[int(difficulty)] if 0 <= int(difficulty) < len(DIFFICULTY_NAMES) else str(difficulty)
            )
            sync_i = int(sync_run_id) if sync_run_id is not None else None
            source = str(src)
            is_new_pc, is_new_quest = _new_flags_for_source(source, sync_i, latest_by_source)
            rows.append(
                ScoreTableRow(
                    level_id=str(level_id),
                    cells=(
                        str(observed),
                        str(title),
                        str(pack),
                        source,
                        characteristic_display_name(str(characteristic)) or str(characteristic),
                        diff_name,
                        str(rank_name),
                        "Full Combo" if int(full_combo) else "—",
                        str(high_score),
                    ),
                    is_pale=False,
                    is_new_pc=is_new_pc,
                    is_new_quest=is_new_quest,
                )
            )
        return headers, rows

    def _score_missing(
        self,
        *,
        source: str,
        difficulty: int | None,
        require_fc: bool,
        search: str,
    ) -> tuple[list[str], list[ScoreTableRow]]:
        headers = ["Song", "Pack", "Difficulty", "Status"]
        latest_by_source = self.latest_sync_run_ids_by_source()
        diffs = STANDARD_DIFFICULTIES if difficulty is None else (difficulty,)
        needle = search.strip().casefold()
        songs = self._load_official_songs()
        with sqlite3.connect(self.db_path) as conn:
            clears = conn.execute(
                """
                SELECT level_id, difficulty, source, full_combo, rank_name, sync_run_id
                FROM clears_current
                WHERE characteristic = 'Standard' AND level_id NOT LIKE 'custom_level_%'
                """
            ).fetchall()

        by_key: dict[tuple[str, int], list[tuple[str, int, str, int | None]]] = {}
        for level_id, diff, src, full_combo, rank_name, sync_run_id in clears:
            by_key.setdefault((str(level_id), int(diff)), []).append(
                (
                    str(src),
                    int(full_combo),
                    str(rank_name),
                    int(sync_run_id) if sync_run_id is not None else None,
                )
            )

        rows: list[ScoreTableRow] = []
        for level_id, title, pack in songs:
            if needle and needle not in title.casefold() and needle not in pack.casefold():
                continue
            for diff in diffs:
                entries = by_key.get((level_id, int(diff)), [])
                status = _missing_status_text(entries, source=source, require_fc=require_fc)
                is_target = status != "cleared"
                is_new_pc = any(
                    entry[0] == "pc" and _is_new_for_source("pc", entry[3], latest_by_source) for entry in entries
                )
                is_new_quest = any(
                    entry[0] == "quest" and _is_new_for_source("quest", entry[3], latest_by_source) for entry in entries
                )
                rows.append(
                    ScoreTableRow(
                        level_id=level_id,
                        cells=(title, pack, DIFFICULTY_NAMES[diff], status),
                        is_pale=not is_target,
                        is_new_pc=is_new_pc,
                        is_new_quest=is_new_quest,
                    )
                )
        return headers, rows


@dataclass(frozen=True, slots=True)
class PackSongSummary:
    """One song card inside an album panel."""

    level_id: str
    title: str
    pack: str
    is_new: bool
    is_new_pc: bool
    is_new_quest: bool
    charts: tuple[ChartProgressRow, ...]

    @property
    def summary(self) -> str:
        """Return a plain-text progress summary for tooltips and legacy lists."""
        lines: list[str] = []
        for chart in self.charts:
            pc = _format_source_summary(chart.pc)
            quest = _format_source_summary(chart.quest)
            if pc == "—" and quest == "—":
                lines.append(f"{chart.label}: —")
            else:
                lines.append(f"{chart.label}: PC {pc} · Quest {quest}")
        return "\n".join(lines) if lines else "No charts yet"


@dataclass(frozen=True, slots=True)
class PackSummary:
    """Album grid card for one pack."""

    pack: str
    song_count: int
    clears_count: int
    total_charts: int
    is_new: bool
    song_level_ids: tuple[str, ...]


@dataclass(frozen=True, slots=True)
class ScoreTableRow:
    """One unified Scores table row with pale/New metadata."""

    level_id: str
    cells: tuple[str, ...]
    is_pale: bool
    is_new_pc: bool = False
    is_new_quest: bool = False

    @property
    def is_new(self) -> bool:
        """Return `True` when the row is new on PC, Quest, or both."""
        return self.is_new_pc or self.is_new_quest


@dataclass(frozen=True, slots=True)
class SongDetail:
    """Full song detail payload for the detail dialog."""

    level_id: str
    title: str
    pack: str
    is_official: bool
    is_new: bool
    clears: tuple[ClearDetail, ...]
    charts: tuple[ChartProgressRow, ...]
    history: tuple[ClearDetail, ...]


@dataclass(frozen=True, slots=True)
class SourceClearState:
    """Best clear on one source for a chart."""

    rank_name: str
    full_combo: bool
    high_score: int
    is_new: bool

    @property
    def is_ss(self) -> bool:
        """Return `True` when the rank is SS or SSS."""
        return is_ss_rank(self.rank_name)


@dataclass(frozen=True, slots=True)
class SummaryStats:
    """Header counts for the tracker window."""

    official_songs: int
    clears_pc: int
    clears_quest: int
    fc_pc: int
    fc_quest: int
    missing_standard: int
    sync_runs: int


def _chart_progress_row(
    characteristic: str,
    difficulty: int,
    clears_map: dict[tuple[str, int, str], tuple[str, bool, int, bool]],
) -> ChartProgressRow:
    """Build one PC/Quest progress row for a catalog chart."""
    return ChartProgressRow(
        characteristic=characteristic,
        difficulty=difficulty,
        difficulty_name=difficulty_display_name(difficulty),
        label=chart_label(characteristic, difficulty),
        pc=_source_clear_state(clears_map.get((characteristic, difficulty, "pc"))),
        quest=_source_clear_state(clears_map.get((characteristic, difficulty, "quest"))),
    )


def _clear_detail_rows(
    raw: list[tuple],
    *,
    latest: int | None = None,
    latest_by_source: dict[str, int] | None = None,
) -> list[ClearDetail]:
    """Map SQLite clear tuples into `ClearDetail` rows."""
    out: list[ClearDetail] = []
    for (
        characteristic,
        difficulty,
        source,
        rank_name,
        full_combo,
        high_score,
        play_count,
        observed_at,
        sync_run_id,
    ) in raw:
        diff_i = int(difficulty)
        diff_name = DIFFICULTY_NAMES[diff_i] if 0 <= diff_i < len(DIFFICULTY_NAMES) else str(diff_i)
        sync_i = int(sync_run_id) if sync_run_id is not None else None
        src = str(source)
        if latest_by_source is not None:
            is_new = _is_new_for_source(src, sync_i, latest_by_source)
        else:
            is_new = latest is not None and sync_i == latest
        out.append(
            ClearDetail(
                characteristic=str(characteristic),
                difficulty=diff_i,
                difficulty_name=diff_name,
                source=src,
                rank_name=str(rank_name),
                full_combo=bool(int(full_combo)),
                high_score=int(high_score),
                play_count=int(play_count),
                observed_at=str(observed_at),
                is_new=is_new,
            )
        )
    return out


def _compare_verdict(
    pc: tuple[str, int, int] | None,
    quest: tuple[str, int, int] | None,
) -> str:
    if pc is None and quest is None:
        return "missing"
    if pc is None:
        return "Quest only"
    if quest is None:
        return "PC only"
    if pc[2] == quest[2] and pc[1] == quest[1]:
        return "equal"
    if pc[2] > quest[2] or (pc[2] == quest[2] and pc[1] > quest[1]):
        return "PC better"
    if quest[2] > pc[2] or (quest[2] == pc[2] and quest[1] > pc[1]):
        return "Quest better"
    return "different"


def _format_source_summary(state: SourceClearState | None) -> str:
    if state is None:
        return "—"
    fc = " Full Combo" if state.full_combo else ""
    return f"{state.rank_name}{fc}"


def _is_new_for_source(source: str, sync_run_id: int | None, latest_by_source: dict[str, int]) -> bool:
    """Return whether `sync_run_id` is the newest sync for `source`."""
    if sync_run_id is None:
        return False
    latest = latest_by_source.get(source)
    return latest is not None and sync_run_id == latest


def _missing_status_text(
    entries: list[tuple[str, int, str, int | None]],
    *,
    source: str,
    require_fc: bool,
) -> str:
    """Return status for Missing mode, including `cleared` when not a target."""
    if source == "pc":
        relevant = [e for e in entries if e[0] == "pc"]
    elif source == "quest":
        relevant = [e for e in entries if e[0] == "quest"]
    else:
        relevant = entries

    if not relevant:
        return "not played"

    if require_fc and not any(e[1] for e in relevant):
        ranks = ", ".join(sorted({f"{e[0]}:{e[2]}" for e in relevant}))
        return f"no Full Combo ({ranks})"
    if require_fc:
        return "cleared"
    return "cleared"


def _new_flags_for_source(
    source: str,
    sync_run_id: int | None,
    latest_by_source: dict[str, int],
) -> tuple[bool, bool]:
    """Return `(is_new_pc, is_new_quest)` for a single-source clear row."""
    if not _is_new_for_source(source, sync_run_id, latest_by_source):
        return False, False
    if source == "pc":
        return True, False
    if source == "quest":
        return False, True
    return False, False


def _source_clear_state(raw: tuple[str, bool, int, bool] | None) -> SourceClearState | None:
    if raw is None:
        return None
    rank_name, full_combo, high_score, is_new = raw
    return SourceClearState(
        rank_name=rank_name,
        full_combo=full_combo,
        high_score=high_score,
        is_new=is_new,
    )
