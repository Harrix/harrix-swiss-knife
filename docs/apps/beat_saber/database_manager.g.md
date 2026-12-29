---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `database_manager.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `ChartProgressRow`](#%EF%B8%8F-class-chartprogressrow)
- [🏛️ Class `ClearDetail`](#%EF%B8%8F-class-cleardetail)
- [🏛️ Class `ClearGoalReport`](#%EF%B8%8F-class-cleargoalreport)
- [🏛️ Class `ClearHistorySnapshot`](#%EF%B8%8F-class-clearhistorysnapshot)
  - [⚙️ Method `chart_label (property)`](#%EF%B8%8F-method-chart_label-property)
- [🏛️ Class `DatabaseManager`](#%EF%B8%8F-class-databasemanager)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `clear_activity_by_day`](#%EF%B8%8F-method-clear_activity_by_day)
  - [⚙️ Method `clear_goal_report`](#%EF%B8%8F-method-clear_goal_report)
  - [⚙️ Method `db_path (property)`](#%EF%B8%8F-method-db_path-property)
  - [⚙️ Method `ensure_schema`](#%EF%B8%8F-method-ensure_schema)
  - [⚙️ Method `find_duplicate_leaderboard_place`](#%EF%B8%8F-method-find_duplicate_leaderboard_place)
  - [⚙️ Method `insert_leaderboard_place`](#%EF%B8%8F-method-insert_leaderboard_place)
  - [⚙️ Method `is_empty_tracker`](#%EF%B8%8F-method-is_empty_tracker)
  - [⚙️ Method `latest_sync_run_id`](#%EF%B8%8F-method-latest_sync_run_id)
  - [⚙️ Method `latest_sync_run_ids_by_source`](#%EF%B8%8F-method-latest_sync_run_ids_by_source)
  - [⚙️ Method `list_compare`](#%EF%B8%8F-method-list_compare)
  - [⚙️ Method `list_history`](#%EF%B8%8F-method-list_history)
  - [⚙️ Method `list_latest_leaderboard_places`](#%EF%B8%8F-method-list_latest_leaderboard_places)
  - [⚙️ Method `list_missing`](#%EF%B8%8F-method-list_missing)
  - [⚙️ Method `list_pack_songs`](#%EF%B8%8F-method-list_pack_songs)
  - [⚙️ Method `list_packs`](#%EF%B8%8F-method-list_packs)
  - [⚙️ Method `list_place_rows`](#%EF%B8%8F-method-list_place_rows)
  - [⚙️ Method `list_score_rows`](#%EF%B8%8F-method-list_score_rows)
  - [⚙️ Method `list_song_clear_history`](#%EF%B8%8F-method-list_song_clear_history)
  - [⚙️ Method `list_song_place_history`](#%EF%B8%8F-method-list_song_place_history)
  - [⚙️ Method `mark_place_screenshot_seen`](#%EF%B8%8F-method-mark_place_screenshot_seen)
  - [⚙️ Method `needs_first_run_seed`](#%EF%B8%8F-method-needs_first_run_seed)
  - [⚙️ Method `official_level_ids`](#%EF%B8%8F-method-official_level_ids)
  - [⚙️ Method `official_song_catalog`](#%EF%B8%8F-method-official_song_catalog)
  - [⚙️ Method `recent_sync_run_ids_by_source`](#%EF%B8%8F-method-recent_sync_run_ids_by_source)
  - [⚙️ Method `seen_place_screenshot_names`](#%EF%B8%8F-method-seen_place_screenshot_names)
  - [⚙️ Method `song_detail`](#%EF%B8%8F-method-song_detail)
  - [⚙️ Method `summary_stats`](#%EF%B8%8F-method-summary_stats)
- [🏛️ Class `LeaderboardPlaceSnapshot`](#%EF%B8%8F-class-leaderboardplacesnapshot)
  - [⚙️ Method `chart_label (property)`](#%EF%B8%8F-method-chart_label-property-1)
- [🏛️ Class `LeaderboardPlaceSummary`](#%EF%B8%8F-class-leaderboardplacesummary)
  - [⚙️ Method `chart_label (property)`](#%EF%B8%8F-method-chart_label-property-2)
  - [⚙️ Method `status (property)`](#%EF%B8%8F-method-status-property)
- [🏛️ Class `PackSongSummary`](#%EF%B8%8F-class-packsongsummary)
  - [⚙️ Method `summary (property)`](#%EF%B8%8F-method-summary-property)
- [🏛️ Class `PackSummary`](#%EF%B8%8F-class-packsummary)
- [🏛️ Class `ScoreTableRow`](#%EF%B8%8F-class-scoretablerow)
  - [⚙️ Method `is_new (property)`](#%EF%B8%8F-method-is_new-property)
- [🏛️ Class `SongDetail`](#%EF%B8%8F-class-songdetail)
- [🏛️ Class `SourceClearState`](#%EF%B8%8F-class-sourceclearstate)
  - [⚙️ Method `is_ss (property)`](#%EF%B8%8F-method-is_ss-property)
- [🏛️ Class `SourceStat`](#%EF%B8%8F-class-sourcestat)
  - [⚙️ Method `percent (property)`](#%EF%B8%8F-method-percent-property)
- [🏛️ Class `SummaryStats`](#%EF%B8%8F-class-summarystats)
- [🔧 Function `append_place_suffix`](#-function-append_place_suffix)
- [🔧 Function `format_card_source`](#-function-format_card_source)
- [🔧 Function `format_place_mark`](#-function-format_place_mark)

</details>

## 🏛️ Class `ChartProgressRow`

```python
class ChartProgressRow
```

One catalog chart with optional PC and Quest clears.

<details>
<summary>Code:</summary>

```python
class ChartProgressRow:

    characteristic: str
    difficulty: int
    difficulty_name: str
    label: str
    pc: SourceClearState | None
    quest: SourceClearState | None
    pc_place: int | None = None
    quest_place: int | None = None
    pc_screenshot: Path | None = None
    quest_screenshot: Path | None = None
```

</details>

## 🏛️ Class `ClearDetail`

```python
class ClearDetail
```

One clear row for the song detail dialog.

<details>
<summary>Code:</summary>

```python
class ClearDetail:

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
```

</details>

## 🏛️ Class `ClearGoalReport`

```python
class ClearGoalReport
```

Charts-tab clear-goal report with PC / Quest / PC+Quest columns.

<details>
<summary>Code:</summary>

```python
class ClearGoalReport:

    goal: str
    songs: dict[str, SourceStat]
    standard_charts: dict[str, SourceStat]
    full_combo: dict[str, SourceStat]
    ss_full_combo: dict[str, SourceStat]
    by_difficulty: tuple[tuple[str, dict[str, SourceStat]], ...]
    by_characteristic: tuple[tuple[str, dict[str, SourceStat]], ...]
```

</details>

## 🏛️ Class `ClearHistorySnapshot`

```python
class ClearHistorySnapshot
```

One sync snapshot of a chart clear for song score history.

<details>
<summary>Code:</summary>

```python
class ClearHistorySnapshot:

    characteristic: str
    difficulty: int
    source: str
    rank_name: str
    full_combo: bool
    high_score: int
    play_count: int
    observed_at: str

    @property
    def chart_label(self) -> str:
        """Return Mode + difficulty label for tables."""
        return chart_label(self.characteristic, self.difficulty)
```

</details>

### ⚙️ Method `chart_label (property)`

```python
def chart_label(self) -> str
```

Return Mode + difficulty label for tables.

<details>
<summary>Code:</summary>

```python
def chart_label(self) -> str:
        return chart_label(self.characteristic, self.difficulty)
```

</details>

## 🏛️ Class `DatabaseManager`

```python
class DatabaseManager(QtSqliteDatabaseManagerBase)
```

Beat Saber tracker database (Qt connection + sqlite3 query helpers).

<details>
<summary>Code:</summary>

```python
class DatabaseManager(QtSqliteDatabaseManagerBase):

    def __init__(self, db_filename: str) -> None:
        """Open the tracker database at `db_filename`."""
        super().__init__(prefix="beat_saber_db", db_filename=db_filename)
        self.new_clear_sync_window = 3
        self.ensure_schema()

    def clear_activity_by_day(self, *, source: str | None = None) -> dict[date, int]:
        """Return `{day: new clear count}` by first observation of each chart.

        Counts the day a chart (level + characteristic + difficulty + source) was
        first seen as cleared — not later score/play-count updates, and not a
        bulk re-stamp of every clear already in the save.

        """
        counts: dict[date, int] = {}
        source_filter = "AND source = ?" if source in {"pc", "quest"} else ""
        params: tuple[str, ...] = (source,) if source in {"pc", "quest"} else ()
        query = f"""
            SELECT MIN(observed_at) AS first_at
            FROM (
                SELECT level_id, characteristic, difficulty, source, observed_at
                FROM clears_history
                WHERE level_id NOT LIKE 'custom_level_%' {source_filter}
                UNION ALL
                SELECT level_id, characteristic, difficulty, source, observed_at
                FROM clears_current
                WHERE level_id NOT LIKE 'custom_level_%' {source_filter}
            )
            GROUP BY level_id, characteristic, difficulty, source
            """
        with sqlite3.connect(self.db_path) as conn:
            rows = conn.execute(query, (*params, *params)).fetchall()
        for (first_at,) in rows:
            day = _observed_day(str(first_at or ""))
            if day is None:
                continue
            counts[day] = counts.get(day, 0) + 1
        return counts

    def clear_goal_report(
        self,
        *,
        clear_goal: str = CLEAR_GOAL_DEFAULT,
        require_screenshot: bool = False,
    ) -> ClearGoalReport:
        """Build Clear-goal progress for Charts (PC / Quest / PC+Quest sum)."""
        goal = clear_goal
        screenshots = self._screenshot_chart_keys() if require_screenshot else set()
        songs = self._load_official_songs()
        level_ids = [level_id for level_id, _title, _pack in songs]
        with sqlite3.connect(self.db_path) as conn:
            clears = conn.execute(
                """
                SELECT level_id, characteristic, difficulty, source, rank_name, full_combo
                FROM clears_current
                WHERE level_id NOT LIKE 'custom_level_%'
                """
            ).fetchall()
            mode_rows = conn.execute(
                """
                SELECT level_id, characteristic, difficulty
                FROM song_modes
                WHERE level_id NOT LIKE 'custom_level_%'
                """
            ).fetchall()

        clear_lookup: dict[tuple[str, str, int, str], tuple[str, bool]] = {}
        for level_id, characteristic, difficulty, source, rank_name, full_combo in clears:
            clear_lookup[(str(level_id), str(characteristic), int(difficulty), str(source))] = (
                str(rank_name),
                bool(full_combo),
            )

        standard_modes: list[tuple[str, int]] = []
        modes_by_char: dict[str, set[tuple[str, int]]] = {}
        for level_id, characteristic, difficulty in mode_rows:
            key = (str(level_id), int(difficulty))
            char = str(characteristic)
            modes_by_char.setdefault(char, set()).add(key)
            if char == "Standard":
                standard_modes.append((str(level_id), int(difficulty)))
        if not standard_modes:
            standard_modes = [(level_id, diff) for level_id in level_ids for diff in STANDARD_DIFFICULTIES]
            modes_by_char["Standard"] = set(standard_modes)

        # Non-Standard charts appear when played (not always in song_modes).
        for level_id, characteristic, difficulty, _source, _rank, _fc in clears:
            char = str(characteristic)
            if char == "Standard":
                continue
            modes_by_char.setdefault(char, set()).add((str(level_id), int(difficulty)))

        songs_stats = _source_stats_for_songs(
            level_ids,
            clear_lookup,
            goal=goal,
            require_screenshot=require_screenshot,
            screenshots=screenshots,
        )
        standard_stats = _source_stats_for_charts(
            standard_modes,
            "Standard",
            clear_lookup,
            goal=goal,
            require_screenshot=require_screenshot,
            screenshots=screenshots,
        )
        fc_stats = _source_stats_for_flags(
            standard_modes,
            "Standard",
            clear_lookup,
            predicate=lambda _rank, full_combo: full_combo,
        )
        ss_fc_stats = _source_stats_for_flags(
            standard_modes,
            "Standard",
            clear_lookup,
            predicate=lambda rank, full_combo: is_ss_rank(rank) and full_combo,
        )

        by_difficulty: list[tuple[str, dict[str, SourceStat]]] = []
        for difficulty in STANDARD_DIFFICULTIES:
            charts = [(level_id, difficulty) for level_id in level_ids]
            by_difficulty.append(
                (
                    difficulty_display_name(difficulty),
                    _source_stats_for_charts(
                        charts,
                        "Standard",
                        clear_lookup,
                        goal=goal,
                        require_screenshot=require_screenshot,
                        screenshots=screenshots,
                    ),
                )
            )

        by_characteristic: list[tuple[str, dict[str, SourceStat]]] = []
        seen_chars: set[str] = set()
        for char in (*CHARACTERISTIC_ORDER, *sorted(modes_by_char)):
            if char in seen_chars or char not in modes_by_char:
                continue
            seen_chars.add(char)
            charts = sorted(modes_by_char[char])
            label = characteristic_display_name(char) or "Standard"
            by_characteristic.append(
                (
                    label,
                    _source_stats_for_charts(
                        charts,
                        char,
                        clear_lookup,
                        goal=goal,
                        require_screenshot=require_screenshot,
                        screenshots=screenshots,
                    ),
                )
            )

        return ClearGoalReport(
            goal=goal,
            songs=songs_stats,
            standard_charts=standard_stats,
            full_combo=fc_stats,
            ss_full_combo=ss_fc_stats,
            by_difficulty=tuple(by_difficulty),
            by_characteristic=tuple(by_characteristic),
        )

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
            if not conn.execute(
                "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'leaderboard_places'"
            ).fetchone():
                conn.execute(
                    """
                    CREATE TABLE leaderboard_places (
                        _id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
                        level_id TEXT NOT NULL,
                        characteristic TEXT NOT NULL DEFAULT 'Standard',
                        difficulty INTEGER NOT NULL,
                        source TEXT NOT NULL,
                        place INTEGER NOT NULL,
                        score INTEGER NOT NULL DEFAULT 0,
                        observed_at TEXT NOT NULL,
                        screenshot_relpath TEXT NOT NULL DEFAULT '',
                        parse_mode TEXT NOT NULL DEFAULT 'ai'
                    )
                    """
                )
            if not conn.execute(
                "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'place_screenshot_seen'"
            ).fetchone():
                conn.execute(
                    """
                    CREATE TABLE place_screenshot_seen (
                        remote_name TEXT NOT NULL PRIMARY KEY,
                        remote_size INTEGER NOT NULL DEFAULT 0,
                        imported_at TEXT NOT NULL,
                        place_id INTEGER
                    )
                    """
                )
            conn.execute(
                """
                CREATE INDEX IF NOT EXISTS idx_leaderboard_places_chart
                ON leaderboard_places (level_id, characteristic, difficulty, source, observed_at)
                """
            )
            _repair_clears_current_sync_run_ids(conn)
            conn.commit()

    def find_duplicate_leaderboard_place(
        self,
        *,
        level_id: str,
        characteristic: str,
        difficulty: int,
        place: int,
        score: int,
    ) -> LeaderboardPlaceSnapshot | None:
        """Return an existing place row with the same chart/place/score (date ignored)."""
        with sqlite3.connect(self.db_path) as conn:
            row = conn.execute(
                """
                SELECT level_id, characteristic, difficulty, source, place, score,
                       observed_at, screenshot_relpath, parse_mode
                FROM leaderboard_places
                WHERE level_id = ?
                  AND characteristic = ?
                  AND difficulty = ?
                  AND place = ?
                  AND score = ?
                ORDER BY observed_at DESC, _id DESC
                LIMIT 1
                """,
                (level_id, characteristic, int(difficulty), int(place), int(score)),
            ).fetchone()
        if row is None:
            return None
        (
            raw_level_id,
            raw_characteristic,
            raw_difficulty,
            raw_source,
            raw_place,
            raw_score,
            observed_at,
            screenshot_relpath,
            parse_mode,
        ) = row
        return LeaderboardPlaceSnapshot(
            level_id=str(raw_level_id),
            characteristic=str(raw_characteristic),
            difficulty=int(raw_difficulty),
            source=str(raw_source),
            place=int(raw_place),
            score=int(raw_score),
            observed_at=str(observed_at),
            screenshot_relpath=str(screenshot_relpath),
            parse_mode=str(parse_mode),
        )

    def insert_leaderboard_place(
        self,
        *,
        level_id: str,
        characteristic: str,
        difficulty: int,
        source: str,
        place: int,
        score: int,
        observed_at: str,
        screenshot_relpath: str,
        parse_mode: str,
    ) -> int:
        """Insert one screenshot-derived leaderboard-place snapshot and return its row ID."""
        with sqlite3.connect(self.db_path) as conn:
            cur = conn.execute(
                """
                INSERT INTO leaderboard_places (
                    level_id, characteristic, difficulty, source, place, score,
                    observed_at, screenshot_relpath, parse_mode
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
                """,
                (
                    level_id,
                    characteristic,
                    int(difficulty),
                    source,
                    int(place),
                    int(score),
                    observed_at,
                    screenshot_relpath,
                    parse_mode,
                ),
            )
            conn.commit()
        lastrowid = cur.lastrowid
        return int(lastrowid) if lastrowid is not None else 0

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

    def list_compare(self, *, difficulty: int | None, search: str) -> list[tuple[str, ...]]:
        """Return compare rows that have at least one clear (legacy helper)."""
        _headers, rows = self._score_compare(difficulty=difficulty, search=search)
        return [row.cells for row in rows if not row.is_pale]

    def list_history(self, *, search: str, limit: int = 500) -> list[tuple[str, ...]]:
        """Return recent history rows (legacy helper)."""
        _headers, rows = self._score_history(search=search, limit=limit)
        return [row.cells for row in rows]

    def list_latest_leaderboard_places(
        self,
        *,
        source: str = "best",
        difficulty: int | None = None,
        search: str = "",
        sort_by: str = "best_place",
    ) -> list[LeaderboardPlaceSummary]:
        """Return one latest row per chart/source from screenshot-imported places."""
        needle = search.strip().casefold()
        with sqlite3.connect(self.db_path) as conn:
            raw = conn.execute(
                """
                WITH ranked AS (
                    SELECT
                        lp._id,
                        lp.level_id,
                        lp.characteristic,
                        lp.difficulty,
                        lp.source,
                        lp.place,
                        lp.score,
                        lp.observed_at,
                        lp.screenshot_relpath,
                        lp.parse_mode,
                        COALESCE(s.title, lp.level_id) AS title,
                        COALESCE(s.pack, '') AS pack,
                        COALESCE(c.high_score, 0) AS dat_score,
                        ROW_NUMBER() OVER (
                            PARTITION BY lp.level_id, lp.characteristic, lp.difficulty, lp.source
                            ORDER BY lp.observed_at DESC, lp._id DESC
                        ) AS latest_rank,
                        MIN(lp.place) OVER (
                            PARTITION BY lp.level_id, lp.characteristic, lp.difficulty, lp.source
                        ) AS best_place
                    FROM leaderboard_places lp
                    LEFT JOIN songs s ON s.level_id = lp.level_id
                    LEFT JOIN clears_current c
                      ON c.level_id = lp.level_id
                     AND c.characteristic = lp.characteristic
                     AND c.difficulty = lp.difficulty
                     AND c.source = lp.source
                )
                SELECT
                    level_id, title, pack, characteristic, difficulty, source,
                    place, best_place, score, dat_score, observed_at, screenshot_relpath, parse_mode
                FROM ranked
                WHERE latest_rank = 1
                """
            ).fetchall()

        rows: list[LeaderboardPlaceSummary] = []
        for (
            level_id,
            title,
            pack,
            characteristic,
            difficulty_value,
            row_source,
            place,
            best_place,
            score,
            dat_score,
            observed_at,
            screenshot_relpath,
            parse_mode,
        ) in raw:
            title_s = str(title)
            pack_s = str(pack)
            source_s = str(row_source)
            if source in {"pc", "quest"} and source_s != source:
                continue
            diff_i = int(difficulty_value)
            if difficulty is not None and diff_i != int(difficulty):
                continue
            if needle and needle not in title_s.casefold() and needle not in pack_s.casefold():
                continue
            rows.append(
                LeaderboardPlaceSummary(
                    level_id=str(level_id),
                    title=title_s,
                    pack=pack_s,
                    characteristic=str(characteristic),
                    difficulty=diff_i,
                    source=source_s,
                    latest_place=int(place),
                    best_place=int(best_place),
                    latest_score=int(score),
                    dat_score=int(dat_score),
                    observed_at=str(observed_at),
                    screenshot_relpath=str(screenshot_relpath),
                    parse_mode=str(parse_mode),
                )
            )

        if sort_by == "newest":
            rows.sort(key=lambda row: (row.observed_at, -row.latest_score), reverse=True)
        elif sort_by == "stale_first":
            rows.sort(
                key=lambda row: (
                    0 if row.status == "Stale (Dat higher)" else 1,
                    row.latest_place,
                    -row.latest_score,
                    row.observed_at,
                )
            )
        else:
            rows.sort(key=lambda row: (row.best_place, row.latest_place, -row.latest_score, row.observed_at))
        return rows

    def list_missing(
        self,
        *,
        source: str,
        difficulty: int | None,
        require_fc: bool,
        search: str,
        clear_goal: str = CLEAR_GOAL_DEFAULT,
        require_screenshot: bool = False,
    ) -> list[tuple[str, str, str, str, str]]:
        """Return missing official Standard rows (legacy helper)."""
        _headers, rows = self._score_missing(
            source=source,
            difficulty=difficulty,
            require_fc=require_fc,
            search=search,
            clear_goal=clear_goal,
            require_screenshot=require_screenshot,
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
        latest_by_source = self.recent_sync_run_ids_by_source()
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

        screenshot_keys = self._screenshot_chart_keys()
        latest_places = self._latest_leaderboard_places(pack=pack)
        clears_by_level: dict[str, dict[tuple[str, int, str], tuple[str, bool, int, bool, bool]]] = {}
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
                (level_key, str(characteristic), int(difficulty), str(source)) in screenshot_keys,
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
                _chart_progress_row(
                    characteristic,
                    difficulty,
                    level_clears,
                    places=latest_places,
                    level_id=level_id,
                )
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
        latest_by_source = self.recent_sync_run_ids_by_source()
        with sqlite3.connect(self.db_path) as conn:
            songs = conn.execute(
                """
                SELECT pack, level_id, title
                FROM songs
                WHERE is_official = 1 AND pack != ''
                ORDER BY pack COLLATE NOCASE, title COLLATE NOCASE
                """
            ).fetchall()
            # Progress stays Standard-only; New badges match album detail (all modes).
            clears = conn.execute(
                """
                SELECT level_id, difficulty, source, sync_run_id, characteristic
                FROM clears_current
                WHERE level_id NOT LIKE 'custom_level_%'
                """
            ).fetchall()

        cleared_keys: set[tuple[str, int]] = set()
        new_levels: set[str] = set()
        for level_id, difficulty, source, sync_run_id, characteristic in clears:
            if str(characteristic) == "Standard":
                cleared_keys.add((str(level_id), int(difficulty)))
            sync_i = int(sync_run_id) if sync_run_id is not None else None
            if _is_new_for_source(str(source), sync_i, latest_by_source):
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

    def list_place_rows(
        self,
        *,
        source: str,
        difficulty: int | None,
        search: str,
        sort_by: str = "best_place",
    ) -> tuple[list[str], list[ScoreTableRow]]:
        """Return rows for the screenshot-derived Places mode."""
        headers = ["Song", "Pack", "Diff", "Source", "Place", "Best place", "LB Score", "Dat Score", "Date", "Status"]
        rows = self.list_latest_leaderboard_places(
            source=source,
            difficulty=difficulty,
            search=search,
            sort_by=sort_by,
        )
        return headers, [
            ScoreTableRow(
                level_id=row.level_id,
                cells=(
                    row.title,
                    row.pack,
                    row.chart_label,
                    row.source,
                    f"#{row.latest_place}",
                    f"#{row.best_place}",
                    str(row.latest_score),
                    str(row.dat_score) if row.dat_score > 0 else "—",
                    _format_observed_at(row.observed_at),
                    row.status,
                ),
                is_pale=False,
                screenshot_relpath=row.screenshot_relpath,
            )
            for row in rows
        ]

    def list_score_rows(
        self,
        *,
        mode: str,
        source: str,
        difficulty: int | None,
        require_fc: bool,
        search: str,
        clear_goal: str = CLEAR_GOAL_DEFAULT,
        require_screenshot: bool = False,
    ) -> tuple[list[str], list[ScoreTableRow]]:
        """Return headers and rows for the unified Scores table `mode`."""
        if mode == "history":
            return self._score_history(search=search)
        if mode == "compare":
            return self._score_compare(difficulty=difficulty, search=search)
        if mode == "places":
            return self.list_place_rows(source=source, difficulty=difficulty, search=search)
        return self._score_missing(
            source=source,
            difficulty=difficulty,
            require_fc=require_fc,
            search=search,
            clear_goal=clear_goal,
            require_screenshot=require_screenshot,
        )

    def list_song_clear_history(self, level_id: str) -> list[ClearHistorySnapshot]:
        """Return sync snapshots for `level_id` from newest change to oldest."""
        with sqlite3.connect(self.db_path) as conn:
            rows = conn.execute(
                """
                SELECT characteristic, difficulty, source, rank_name, full_combo,
                       high_score, play_count, observed_at
                FROM clears_history
                WHERE level_id = ?
                ORDER BY observed_at DESC, _id DESC
                """,
                (level_id,),
            ).fetchall()
        return [
            ClearHistorySnapshot(
                characteristic=str(characteristic),
                difficulty=int(difficulty),
                source=str(source),
                rank_name=str(rank_name),
                full_combo=bool(int(full_combo)),
                high_score=int(high_score),
                play_count=int(play_count),
                observed_at=str(observed_at),
            )
            for (
                characteristic,
                difficulty,
                source,
                rank_name,
                full_combo,
                high_score,
                play_count,
                observed_at,
            ) in rows
        ]

    def list_song_place_history(self, level_id: str) -> list[LeaderboardPlaceSnapshot]:
        """Return screenshot-derived leaderboard-place history for `level_id`."""
        with sqlite3.connect(self.db_path) as conn:
            rows = conn.execute(
                """
                SELECT level_id, characteristic, difficulty, source, place, score,
                       observed_at, screenshot_relpath, parse_mode
                FROM leaderboard_places
                WHERE level_id = ?
                ORDER BY observed_at DESC, _id DESC
                """,
                (level_id,),
            ).fetchall()
        return [
            LeaderboardPlaceSnapshot(
                level_id=str(raw_level_id),
                characteristic=str(characteristic),
                difficulty=int(difficulty),
                source=str(source),
                place=int(place),
                score=int(score),
                observed_at=str(observed_at),
                screenshot_relpath=str(screenshot_relpath),
                parse_mode=str(parse_mode),
            )
            for (
                raw_level_id,
                characteristic,
                difficulty,
                source,
                place,
                score,
                observed_at,
                screenshot_relpath,
                parse_mode,
            ) in rows
        ]

    def mark_place_screenshot_seen(
        self,
        *,
        remote_name: str,
        remote_size: int,
        imported_at: str,
        place_id: int | None,
    ) -> None:
        """Remember that a Quest screenshot has already been processed."""
        with sqlite3.connect(self.db_path) as conn:
            conn.execute(
                """
                INSERT INTO place_screenshot_seen (remote_name, remote_size, imported_at, place_id)
                VALUES (?, ?, ?, ?)
                ON CONFLICT(remote_name) DO UPDATE SET
                    remote_size = excluded.remote_size,
                    imported_at = excluded.imported_at,
                    place_id = excluded.place_id
                """,
                (remote_name, int(remote_size), imported_at, place_id),
            )
            conn.commit()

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

    def official_song_catalog(self) -> list[tuple[str, str, str]]:
        """Return official `(level_id, title, pack)` rows in album order."""
        return self._load_official_songs()

    def recent_sync_run_ids_by_source(self) -> dict[str, frozenset[int]]:
        """Return `{source: last N sync_runs._id}` for New badges (PC and Quest)."""
        window = max(1, int(self.new_clear_sync_window))
        with sqlite3.connect(self.db_path) as conn:
            rows = conn.execute("SELECT source, _id FROM sync_runs ORDER BY source ASC, _id DESC").fetchall()
        by_source: dict[str, list[int]] = {}
        for source, sync_id in rows:
            key = str(source)
            bucket = by_source.setdefault(key, [])
            if len(bucket) >= window:
                continue
            bucket.append(int(sync_id))
        return {source: frozenset(ids) for source, ids in by_source.items()}

    def seen_place_screenshot_names(self) -> set[str]:
        """Return Quest screenshot basenames already processed."""
        with sqlite3.connect(self.db_path) as conn:
            rows = conn.execute("SELECT remote_name FROM place_screenshot_seen").fetchall()
        return {str(name) for (name,) in rows}

    def song_detail(self, level_id: str) -> SongDetail | None:
        """Return song metadata and current PC/Quest clears for `level_id`."""
        latest_by_source = self.recent_sync_run_ids_by_source()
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

        current = _clear_detail_rows(list(clears), latest_by_source=latest_by_source)
        current.sort(key=lambda row: (*chart_sort_key(row.characteristic, row.difficulty), row.source))
        chart_keys = {(str(characteristic), int(difficulty)) for characteristic, difficulty in modes}
        if not chart_keys:
            chart_keys = {("Standard", diff) for diff in STANDARD_DIFFICULTIES}
        for row in current:
            chart_keys.add((row.characteristic, row.difficulty))
        screenshot_keys = self._screenshot_chart_keys()
        latest_places = self._latest_leaderboard_places(level_id=str(level_id))
        clears_map: dict[tuple[str, int, str], tuple[str, bool, int, bool, bool]] = {
            (row.characteristic, row.difficulty, row.source): (
                row.rank_name,
                row.full_combo,
                row.high_score,
                row.is_new,
                (str(level_id), row.characteristic, row.difficulty, row.source) in screenshot_keys,
            )
            for row in current
        }
        charts = tuple(
            _chart_progress_row(
                characteristic,
                difficulty,
                clears_map,
                places=latest_places,
                level_id=str(level_id),
            )
            for characteristic, difficulty in sorted(chart_keys, key=lambda item: chart_sort_key(*item))
        )
        return SongDetail(
            level_id=str(song[0]),
            title=str(song[1]),
            pack=str(song[2]),
            is_official=bool(int(song[3])),
            is_new=any(row.is_new for row in current),
            charts=charts,
        )

    def summary_stats(
        self,
        *,
        clear_goal: str = CLEAR_GOAL_DEFAULT,
        require_screenshot: bool = False,
    ) -> SummaryStats:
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
            missing = len(
                self.list_missing(
                    source="best",
                    difficulty=None,
                    require_fc=False,
                    search="",
                    clear_goal=clear_goal,
                    require_screenshot=require_screenshot,
                )
            )
        return SummaryStats(
            official_songs=int(official[0] if official else 0),
            clears_pc=int(clears_pc[0] if clears_pc else 0),
            clears_quest=int(clears_quest[0] if clears_quest else 0),
            fc_pc=int(fc_pc[0] if fc_pc else 0),
            fc_quest=int(fc_quest[0] if fc_quest else 0),
            missing_standard=missing,
            sync_runs=int(sync_runs[0] if sync_runs else 0),
        )

    def _latest_leaderboard_places(
        self,
        *,
        pack: str | None = None,
        level_id: str | None = None,
    ) -> dict[tuple[str, str, int, str], tuple[int, Path | None]]:
        """Return the latest place and existing screenshot for each chart and source."""
        clauses: list[str] = []
        params_list: list[str] = []
        if pack is not None:
            clauses.append("lp.level_id IN (SELECT level_id FROM songs WHERE pack = ?)")
            params_list.append(pack)
        if level_id is not None:
            clauses.append("lp.level_id = ?")
            params_list.append(level_id)
        pack_filter = f"WHERE {' AND '.join(clauses)}" if clauses else ""
        params = tuple(params_list)
        try:
            with sqlite3.connect(self.db_path) as conn:
                rows = conn.execute(
                    f"""
                    WITH ranked AS (
                        SELECT
                            lp.level_id,
                            lp.characteristic,
                            lp.difficulty,
                            lp.source,
                            lp.place,
                            lp.screenshot_relpath,
                            ROW_NUMBER() OVER (
                                PARTITION BY lp.level_id, lp.characteristic, lp.difficulty, lp.source
                                ORDER BY lp.observed_at DESC, lp._id DESC
                            ) AS latest_rank
                        FROM leaderboard_places lp
                        {pack_filter}
                    )
                    SELECT level_id, characteristic, difficulty, source, place, screenshot_relpath
                    FROM ranked
                    WHERE latest_rank = 1 AND place > 0
                    """,
                    params,
                ).fetchall()
        except sqlite3.Error:
            return {}
        found: dict[tuple[str, str, int, str], tuple[int, Path | None]] = {}
        for row_level_id, characteristic, difficulty, source, place, screenshot_relpath in rows:
            found[(str(row_level_id), str(characteristic), int(difficulty), str(source))] = (
                int(place),
                _place_screenshot_path(self.db_path, str(screenshot_relpath or "")),
            )
        return found

    def _load_official_songs(self) -> list[tuple[str, str, str]]:
        """Return official songs in Albums pack ribbon order, then title."""
        with sqlite3.connect(self.db_path) as conn:
            rows = [
                (str(level_id), str(title), str(pack))
                for level_id, title, pack in conn.execute(
                    "SELECT level_id, title, pack FROM songs WHERE is_official = 1"
                ).fetchall()
            ]
        rows.sort(key=lambda item: (*pack_sort_key(item[2]), item[1].casefold()))
        return rows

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
        latest_by_source = self.recent_sync_run_ids_by_source()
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
        latest_by_source = self.recent_sync_run_ids_by_source()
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
                        _format_observed_at(str(observed)),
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
        clear_goal: str = CLEAR_GOAL_DEFAULT,
        require_screenshot: bool = False,
    ) -> tuple[list[str], list[ScoreTableRow]]:
        headers = ["Song", "Pack", "Difficulty", "Status"]
        latest_by_source = self.recent_sync_run_ids_by_source()
        diffs = STANDARD_DIFFICULTIES if difficulty is None else (difficulty,)
        needle = search.strip().casefold()
        songs = self._load_official_songs()
        goal = CLEAR_GOAL_SS_FULL_COMBO if require_fc else clear_goal
        screenshots = self._screenshot_chart_keys() if require_screenshot else set()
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
                status = _missing_status_text(
                    entries,
                    source=source,
                    difficulty=int(diff),
                    clear_goal=goal,
                    level_id=level_id,
                    require_screenshot=require_screenshot,
                    screenshots=screenshots,
                )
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

    def _screenshot_chart_keys(self) -> set[tuple[str, str, int, str]]:
        """Return chart/source keys whose leaderboard screenshot file exists."""
        try:
            with sqlite3.connect(self.db_path) as conn:
                rows = conn.execute(
                    """
                    SELECT level_id, characteristic, difficulty, source, screenshot_relpath
                    FROM leaderboard_places
                    WHERE TRIM(screenshot_relpath) != ''
                    """
                ).fetchall()
        except sqlite3.Error:
            return set()
        found: set[tuple[str, str, int, str]] = set()
        exists_by_path: dict[str, bool] = {}
        for level_id, characteristic, difficulty, source, relpath in rows:
            rel = str(relpath or "").strip()
            if rel not in exists_by_path:
                exists_by_path[rel] = _place_screenshot_file_exists(self.db_path, rel)
            if exists_by_path[rel]:
                found.add((str(level_id), str(characteristic), int(difficulty), str(source)))
        return found
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, db_filename: str) -> None
```

Open the tracker database at `db_filename`.

<details>
<summary>Code:</summary>

```python
def __init__(self, db_filename: str) -> None:
        super().__init__(prefix="beat_saber_db", db_filename=db_filename)
        self.new_clear_sync_window = 3
        self.ensure_schema()
```

</details>

### ⚙️ Method `clear_activity_by_day`

```python
def clear_activity_by_day(self, *, source: str | None = None) -> dict[date, int]
```

Return `{day: new clear count}` by first observation of each chart.

Counts the day a chart (level + characteristic + difficulty + source) was
first seen as cleared — not later score/play-count updates, and not a
bulk re-stamp of every clear already in the save.

<details>
<summary>Code:</summary>

```python
def clear_activity_by_day(self, *, source: str | None = None) -> dict[date, int]:
        counts: dict[date, int] = {}
        source_filter = "AND source = ?" if source in {"pc", "quest"} else ""
        params: tuple[str, ...] = (source,) if source in {"pc", "quest"} else ()
        query = f"""
            SELECT MIN(observed_at) AS first_at
            FROM (
                SELECT level_id, characteristic, difficulty, source, observed_at
                FROM clears_history
                WHERE level_id NOT LIKE 'custom_level_%' {source_filter}
                UNION ALL
                SELECT level_id, characteristic, difficulty, source, observed_at
                FROM clears_current
                WHERE level_id NOT LIKE 'custom_level_%' {source_filter}
            )
            GROUP BY level_id, characteristic, difficulty, source
            """
        with sqlite3.connect(self.db_path) as conn:
            rows = conn.execute(query, (*params, *params)).fetchall()
        for (first_at,) in rows:
            day = _observed_day(str(first_at or ""))
            if day is None:
                continue
            counts[day] = counts.get(day, 0) + 1
        return counts
```

</details>

### ⚙️ Method `clear_goal_report`

```python
def clear_goal_report(self, *, clear_goal: str = CLEAR_GOAL_DEFAULT, require_screenshot: bool = False) -> ClearGoalReport
```

Build Clear-goal progress for Charts (PC / Quest / PC+Quest sum).

<details>
<summary>Code:</summary>

```python
def clear_goal_report(
        self,
        *,
        clear_goal: str = CLEAR_GOAL_DEFAULT,
        require_screenshot: bool = False,
    ) -> ClearGoalReport:
        goal = clear_goal
        screenshots = self._screenshot_chart_keys() if require_screenshot else set()
        songs = self._load_official_songs()
        level_ids = [level_id for level_id, _title, _pack in songs]
        with sqlite3.connect(self.db_path) as conn:
            clears = conn.execute(
                """
                SELECT level_id, characteristic, difficulty, source, rank_name, full_combo
                FROM clears_current
                WHERE level_id NOT LIKE 'custom_level_%'
                """
            ).fetchall()
            mode_rows = conn.execute(
                """
                SELECT level_id, characteristic, difficulty
                FROM song_modes
                WHERE level_id NOT LIKE 'custom_level_%'
                """
            ).fetchall()

        clear_lookup: dict[tuple[str, str, int, str], tuple[str, bool]] = {}
        for level_id, characteristic, difficulty, source, rank_name, full_combo in clears:
            clear_lookup[(str(level_id), str(characteristic), int(difficulty), str(source))] = (
                str(rank_name),
                bool(full_combo),
            )

        standard_modes: list[tuple[str, int]] = []
        modes_by_char: dict[str, set[tuple[str, int]]] = {}
        for level_id, characteristic, difficulty in mode_rows:
            key = (str(level_id), int(difficulty))
            char = str(characteristic)
            modes_by_char.setdefault(char, set()).add(key)
            if char == "Standard":
                standard_modes.append((str(level_id), int(difficulty)))
        if not standard_modes:
            standard_modes = [(level_id, diff) for level_id in level_ids for diff in STANDARD_DIFFICULTIES]
            modes_by_char["Standard"] = set(standard_modes)

        # Non-Standard charts appear when played (not always in song_modes).
        for level_id, characteristic, difficulty, _source, _rank, _fc in clears:
            char = str(characteristic)
            if char == "Standard":
                continue
            modes_by_char.setdefault(char, set()).add((str(level_id), int(difficulty)))

        songs_stats = _source_stats_for_songs(
            level_ids,
            clear_lookup,
            goal=goal,
            require_screenshot=require_screenshot,
            screenshots=screenshots,
        )
        standard_stats = _source_stats_for_charts(
            standard_modes,
            "Standard",
            clear_lookup,
            goal=goal,
            require_screenshot=require_screenshot,
            screenshots=screenshots,
        )
        fc_stats = _source_stats_for_flags(
            standard_modes,
            "Standard",
            clear_lookup,
            predicate=lambda _rank, full_combo: full_combo,
        )
        ss_fc_stats = _source_stats_for_flags(
            standard_modes,
            "Standard",
            clear_lookup,
            predicate=lambda rank, full_combo: is_ss_rank(rank) and full_combo,
        )

        by_difficulty: list[tuple[str, dict[str, SourceStat]]] = []
        for difficulty in STANDARD_DIFFICULTIES:
            charts = [(level_id, difficulty) for level_id in level_ids]
            by_difficulty.append(
                (
                    difficulty_display_name(difficulty),
                    _source_stats_for_charts(
                        charts,
                        "Standard",
                        clear_lookup,
                        goal=goal,
                        require_screenshot=require_screenshot,
                        screenshots=screenshots,
                    ),
                )
            )

        by_characteristic: list[tuple[str, dict[str, SourceStat]]] = []
        seen_chars: set[str] = set()
        for char in (*CHARACTERISTIC_ORDER, *sorted(modes_by_char)):
            if char in seen_chars or char not in modes_by_char:
                continue
            seen_chars.add(char)
            charts = sorted(modes_by_char[char])
            label = characteristic_display_name(char) or "Standard"
            by_characteristic.append(
                (
                    label,
                    _source_stats_for_charts(
                        charts,
                        char,
                        clear_lookup,
                        goal=goal,
                        require_screenshot=require_screenshot,
                        screenshots=screenshots,
                    ),
                )
            )

        return ClearGoalReport(
            goal=goal,
            songs=songs_stats,
            standard_charts=standard_stats,
            full_combo=fc_stats,
            ss_full_combo=ss_fc_stats,
            by_difficulty=tuple(by_difficulty),
            by_characteristic=tuple(by_characteristic),
        )
```

</details>

### ⚙️ Method `db_path (property)`

```python
def db_path(self) -> Path
```

Return the SQLite file path.

<details>
<summary>Code:</summary>

```python
def db_path(self) -> Path:
        return Path(self._db_filename)
```

</details>

### ⚙️ Method `ensure_schema`

```python
def ensure_schema(self) -> None
```

Add optional columns used by the redesigned tracker UI.

<details>
<summary>Code:</summary>

```python
def ensure_schema(self) -> None:
        with sqlite3.connect(self.db_path) as conn:
            if not conn.execute("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'songs'").fetchone():
                return
            cols = {str(row[1]) for row in conn.execute("PRAGMA table_info(songs)")}
            if "cover_url" not in cols:
                conn.execute("ALTER TABLE songs ADD COLUMN cover_url TEXT NOT NULL DEFAULT ''")
            if not conn.execute(
                "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'leaderboard_places'"
            ).fetchone():
                conn.execute(
                    """
                    CREATE TABLE leaderboard_places (
                        _id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
                        level_id TEXT NOT NULL,
                        characteristic TEXT NOT NULL DEFAULT 'Standard',
                        difficulty INTEGER NOT NULL,
                        source TEXT NOT NULL,
                        place INTEGER NOT NULL,
                        score INTEGER NOT NULL DEFAULT 0,
                        observed_at TEXT NOT NULL,
                        screenshot_relpath TEXT NOT NULL DEFAULT '',
                        parse_mode TEXT NOT NULL DEFAULT 'ai'
                    )
                    """
                )
            if not conn.execute(
                "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'place_screenshot_seen'"
            ).fetchone():
                conn.execute(
                    """
                    CREATE TABLE place_screenshot_seen (
                        remote_name TEXT NOT NULL PRIMARY KEY,
                        remote_size INTEGER NOT NULL DEFAULT 0,
                        imported_at TEXT NOT NULL,
                        place_id INTEGER
                    )
                    """
                )
            conn.execute(
                """
                CREATE INDEX IF NOT EXISTS idx_leaderboard_places_chart
                ON leaderboard_places (level_id, characteristic, difficulty, source, observed_at)
                """
            )
            _repair_clears_current_sync_run_ids(conn)
            conn.commit()
```

</details>

### ⚙️ Method `find_duplicate_leaderboard_place`

```python
def find_duplicate_leaderboard_place(self, *, level_id: str, characteristic: str, difficulty: int, place: int, score: int) -> LeaderboardPlaceSnapshot | None
```

Return an existing place row with the same chart/place/score (date ignored).

<details>
<summary>Code:</summary>

```python
def find_duplicate_leaderboard_place(
        self,
        *,
        level_id: str,
        characteristic: str,
        difficulty: int,
        place: int,
        score: int,
    ) -> LeaderboardPlaceSnapshot | None:
        with sqlite3.connect(self.db_path) as conn:
            row = conn.execute(
                """
                SELECT level_id, characteristic, difficulty, source, place, score,
                       observed_at, screenshot_relpath, parse_mode
                FROM leaderboard_places
                WHERE level_id = ?
                  AND characteristic = ?
                  AND difficulty = ?
                  AND place = ?
                  AND score = ?
                ORDER BY observed_at DESC, _id DESC
                LIMIT 1
                """,
                (level_id, characteristic, int(difficulty), int(place), int(score)),
            ).fetchone()
        if row is None:
            return None
        (
            raw_level_id,
            raw_characteristic,
            raw_difficulty,
            raw_source,
            raw_place,
            raw_score,
            observed_at,
            screenshot_relpath,
            parse_mode,
        ) = row
        return LeaderboardPlaceSnapshot(
            level_id=str(raw_level_id),
            characteristic=str(raw_characteristic),
            difficulty=int(raw_difficulty),
            source=str(raw_source),
            place=int(raw_place),
            score=int(raw_score),
            observed_at=str(observed_at),
            screenshot_relpath=str(screenshot_relpath),
            parse_mode=str(parse_mode),
        )
```

</details>

### ⚙️ Method `insert_leaderboard_place`

```python
def insert_leaderboard_place(self, *, level_id: str, characteristic: str, difficulty: int, source: str, place: int, score: int, observed_at: str, screenshot_relpath: str, parse_mode: str) -> int
```

Insert one screenshot-derived leaderboard-place snapshot and return its row ID.

<details>
<summary>Code:</summary>

```python
def insert_leaderboard_place(
        self,
        *,
        level_id: str,
        characteristic: str,
        difficulty: int,
        source: str,
        place: int,
        score: int,
        observed_at: str,
        screenshot_relpath: str,
        parse_mode: str,
    ) -> int:
        with sqlite3.connect(self.db_path) as conn:
            cur = conn.execute(
                """
                INSERT INTO leaderboard_places (
                    level_id, characteristic, difficulty, source, place, score,
                    observed_at, screenshot_relpath, parse_mode
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
                """,
                (
                    level_id,
                    characteristic,
                    int(difficulty),
                    source,
                    int(place),
                    int(score),
                    observed_at,
                    screenshot_relpath,
                    parse_mode,
                ),
            )
            conn.commit()
        lastrowid = cur.lastrowid
        return int(lastrowid) if lastrowid is not None else 0
```

</details>

### ⚙️ Method `is_empty_tracker`

```python
def is_empty_tracker(self) -> bool
```

Return `True` when catalog and clears are empty (first-run seed needed).

<details>
<summary>Code:</summary>

```python
def is_empty_tracker(self) -> bool:
        with sqlite3.connect(self.db_path) as conn:
            songs = conn.execute("SELECT COUNT(*) FROM songs").fetchone()
            clears = conn.execute("SELECT COUNT(*) FROM clears_current").fetchone()
        return int(songs[0] if songs else 0) == 0 and int(clears[0] if clears else 0) == 0
```

</details>

### ⚙️ Method `latest_sync_run_id`

```python
def latest_sync_run_id(self) -> int | None
```

Return the newest `sync_runs._id`, or `None` when none exist.

<details>
<summary>Code:</summary>

```python
def latest_sync_run_id(self) -> int | None:
        with sqlite3.connect(self.db_path) as conn:
            row = conn.execute("SELECT MAX(_id) FROM sync_runs").fetchone()
        if row is None or row[0] is None:
            return None
        return int(row[0])
```

</details>

### ⚙️ Method `latest_sync_run_ids_by_source`

```python
def latest_sync_run_ids_by_source(self) -> dict[str, int]
```

Return `{source: max sync_runs._id}` for PC and Quest syncs.

<details>
<summary>Code:</summary>

```python
def latest_sync_run_ids_by_source(self) -> dict[str, int]:
        with sqlite3.connect(self.db_path) as conn:
            rows = conn.execute("SELECT source, MAX(_id) FROM sync_runs GROUP BY source").fetchall()
        return {str(source): int(max_id) for source, max_id in rows if max_id is not None}
```

</details>

### ⚙️ Method `list_compare`

```python
def list_compare(self, *, difficulty: int | None, search: str) -> list[tuple[str, ...]]
```

Return compare rows that have at least one clear (legacy helper).

<details>
<summary>Code:</summary>

```python
def list_compare(self, *, difficulty: int | None, search: str) -> list[tuple[str, ...]]:
        _headers, rows = self._score_compare(difficulty=difficulty, search=search)
        return [row.cells for row in rows if not row.is_pale]
```

</details>

### ⚙️ Method `list_history`

```python
def list_history(self, *, search: str, limit: int = 500) -> list[tuple[str, ...]]
```

Return recent history rows (legacy helper).

<details>
<summary>Code:</summary>

```python
def list_history(self, *, search: str, limit: int = 500) -> list[tuple[str, ...]]:
        _headers, rows = self._score_history(search=search, limit=limit)
        return [row.cells for row in rows]
```

</details>

### ⚙️ Method `list_latest_leaderboard_places`

```python
def list_latest_leaderboard_places(self, *, source: str = 'best', difficulty: int | None = None, search: str = '', sort_by: str = 'best_place') -> list[LeaderboardPlaceSummary]
```

Return one latest row per chart/source from screenshot-imported places.

<details>
<summary>Code:</summary>

```python
def list_latest_leaderboard_places(
        self,
        *,
        source: str = "best",
        difficulty: int | None = None,
        search: str = "",
        sort_by: str = "best_place",
    ) -> list[LeaderboardPlaceSummary]:
        needle = search.strip().casefold()
        with sqlite3.connect(self.db_path) as conn:
            raw = conn.execute(
                """
                WITH ranked AS (
                    SELECT
                        lp._id,
                        lp.level_id,
                        lp.characteristic,
                        lp.difficulty,
                        lp.source,
                        lp.place,
                        lp.score,
                        lp.observed_at,
                        lp.screenshot_relpath,
                        lp.parse_mode,
                        COALESCE(s.title, lp.level_id) AS title,
                        COALESCE(s.pack, '') AS pack,
                        COALESCE(c.high_score, 0) AS dat_score,
                        ROW_NUMBER() OVER (
                            PARTITION BY lp.level_id, lp.characteristic, lp.difficulty, lp.source
                            ORDER BY lp.observed_at DESC, lp._id DESC
                        ) AS latest_rank,
                        MIN(lp.place) OVER (
                            PARTITION BY lp.level_id, lp.characteristic, lp.difficulty, lp.source
                        ) AS best_place
                    FROM leaderboard_places lp
                    LEFT JOIN songs s ON s.level_id = lp.level_id
                    LEFT JOIN clears_current c
                      ON c.level_id = lp.level_id
                     AND c.characteristic = lp.characteristic
                     AND c.difficulty = lp.difficulty
                     AND c.source = lp.source
                )
                SELECT
                    level_id, title, pack, characteristic, difficulty, source,
                    place, best_place, score, dat_score, observed_at, screenshot_relpath, parse_mode
                FROM ranked
                WHERE latest_rank = 1
                """
            ).fetchall()

        rows: list[LeaderboardPlaceSummary] = []
        for (
            level_id,
            title,
            pack,
            characteristic,
            difficulty_value,
            row_source,
            place,
            best_place,
            score,
            dat_score,
            observed_at,
            screenshot_relpath,
            parse_mode,
        ) in raw:
            title_s = str(title)
            pack_s = str(pack)
            source_s = str(row_source)
            if source in {"pc", "quest"} and source_s != source:
                continue
            diff_i = int(difficulty_value)
            if difficulty is not None and diff_i != int(difficulty):
                continue
            if needle and needle not in title_s.casefold() and needle not in pack_s.casefold():
                continue
            rows.append(
                LeaderboardPlaceSummary(
                    level_id=str(level_id),
                    title=title_s,
                    pack=pack_s,
                    characteristic=str(characteristic),
                    difficulty=diff_i,
                    source=source_s,
                    latest_place=int(place),
                    best_place=int(best_place),
                    latest_score=int(score),
                    dat_score=int(dat_score),
                    observed_at=str(observed_at),
                    screenshot_relpath=str(screenshot_relpath),
                    parse_mode=str(parse_mode),
                )
            )

        if sort_by == "newest":
            rows.sort(key=lambda row: (row.observed_at, -row.latest_score), reverse=True)
        elif sort_by == "stale_first":
            rows.sort(
                key=lambda row: (
                    0 if row.status == "Stale (Dat higher)" else 1,
                    row.latest_place,
                    -row.latest_score,
                    row.observed_at,
                )
            )
        else:
            rows.sort(key=lambda row: (row.best_place, row.latest_place, -row.latest_score, row.observed_at))
        return rows
```

</details>

### ⚙️ Method `list_missing`

```python
def list_missing(self, *, source: str, difficulty: int | None, require_fc: bool, search: str, clear_goal: str = CLEAR_GOAL_DEFAULT, require_screenshot: bool = False) -> list[tuple[str, str, str, str, str]]
```

Return missing official Standard rows (legacy helper).

<details>
<summary>Code:</summary>

```python
def list_missing(
        self,
        *,
        source: str,
        difficulty: int | None,
        require_fc: bool,
        search: str,
        clear_goal: str = CLEAR_GOAL_DEFAULT,
        require_screenshot: bool = False,
    ) -> list[tuple[str, str, str, str, str]]:
        _headers, rows = self._score_missing(
            source=source,
            difficulty=difficulty,
            require_fc=require_fc,
            search=search,
            clear_goal=clear_goal,
            require_screenshot=require_screenshot,
        )
        out: list[tuple[str, str, str, str, str]] = []
        for row in rows:
            if row.is_pale:
                continue
            cells = row.cells
            out.append((cells[0], cells[1], cells[2], cells[3], row.level_id))
        return out
```

</details>

### ⚙️ Method `list_pack_songs`

```python
def list_pack_songs(self, pack: str) -> list[PackSongSummary]
```

Return songs in `pack` with PC/Quest chart progress rows.

<details>
<summary>Code:</summary>

```python
def list_pack_songs(self, pack: str) -> list[PackSongSummary]:
        latest_by_source = self.recent_sync_run_ids_by_source()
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

        screenshot_keys = self._screenshot_chart_keys()
        latest_places = self._latest_leaderboard_places(pack=pack)
        clears_by_level: dict[str, dict[tuple[str, int, str], tuple[str, bool, int, bool, bool]]] = {}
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
                (level_key, str(characteristic), int(difficulty), str(source)) in screenshot_keys,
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
                _chart_progress_row(
                    characteristic,
                    difficulty,
                    level_clears,
                    places=latest_places,
                    level_id=level_id,
                )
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
```

</details>

### ⚙️ Method `list_packs`

```python
def list_packs(self) -> list[PackSummary]
```

Return official packs with clear progress and New badge state.

<details>
<summary>Code:</summary>

```python
def list_packs(self) -> list[PackSummary]:
        latest_by_source = self.recent_sync_run_ids_by_source()
        with sqlite3.connect(self.db_path) as conn:
            songs = conn.execute(
                """
                SELECT pack, level_id, title
                FROM songs
                WHERE is_official = 1 AND pack != ''
                ORDER BY pack COLLATE NOCASE, title COLLATE NOCASE
                """
            ).fetchall()
            # Progress stays Standard-only; New badges match album detail (all modes).
            clears = conn.execute(
                """
                SELECT level_id, difficulty, source, sync_run_id, characteristic
                FROM clears_current
                WHERE level_id NOT LIKE 'custom_level_%'
                """
            ).fetchall()

        cleared_keys: set[tuple[str, int]] = set()
        new_levels: set[str] = set()
        for level_id, difficulty, source, sync_run_id, characteristic in clears:
            if str(characteristic) == "Standard":
                cleared_keys.add((str(level_id), int(difficulty)))
            sync_i = int(sync_run_id) if sync_run_id is not None else None
            if _is_new_for_source(str(source), sync_i, latest_by_source):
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
```

</details>

### ⚙️ Method `list_place_rows`

```python
def list_place_rows(self, *, source: str, difficulty: int | None, search: str, sort_by: str = 'best_place') -> tuple[list[str], list[ScoreTableRow]]
```

Return rows for the screenshot-derived Places mode.

<details>
<summary>Code:</summary>

```python
def list_place_rows(
        self,
        *,
        source: str,
        difficulty: int | None,
        search: str,
        sort_by: str = "best_place",
    ) -> tuple[list[str], list[ScoreTableRow]]:
        headers = ["Song", "Pack", "Diff", "Source", "Place", "Best place", "LB Score", "Dat Score", "Date", "Status"]
        rows = self.list_latest_leaderboard_places(
            source=source,
            difficulty=difficulty,
            search=search,
            sort_by=sort_by,
        )
        return headers, [
            ScoreTableRow(
                level_id=row.level_id,
                cells=(
                    row.title,
                    row.pack,
                    row.chart_label,
                    row.source,
                    f"#{row.latest_place}",
                    f"#{row.best_place}",
                    str(row.latest_score),
                    str(row.dat_score) if row.dat_score > 0 else "—",
                    _format_observed_at(row.observed_at),
                    row.status,
                ),
                is_pale=False,
                screenshot_relpath=row.screenshot_relpath,
            )
            for row in rows
        ]
```

</details>

### ⚙️ Method `list_score_rows`

```python
def list_score_rows(self, *, mode: str, source: str, difficulty: int | None, require_fc: bool, search: str, clear_goal: str = CLEAR_GOAL_DEFAULT, require_screenshot: bool = False) -> tuple[list[str], list[ScoreTableRow]]
```

Return headers and rows for the unified Scores table `mode`.

<details>
<summary>Code:</summary>

```python
def list_score_rows(
        self,
        *,
        mode: str,
        source: str,
        difficulty: int | None,
        require_fc: bool,
        search: str,
        clear_goal: str = CLEAR_GOAL_DEFAULT,
        require_screenshot: bool = False,
    ) -> tuple[list[str], list[ScoreTableRow]]:
        if mode == "history":
            return self._score_history(search=search)
        if mode == "compare":
            return self._score_compare(difficulty=difficulty, search=search)
        if mode == "places":
            return self.list_place_rows(source=source, difficulty=difficulty, search=search)
        return self._score_missing(
            source=source,
            difficulty=difficulty,
            require_fc=require_fc,
            search=search,
            clear_goal=clear_goal,
            require_screenshot=require_screenshot,
        )
```

</details>

### ⚙️ Method `list_song_clear_history`

```python
def list_song_clear_history(self, level_id: str) -> list[ClearHistorySnapshot]
```

Return sync snapshots for `level_id` from newest change to oldest.

<details>
<summary>Code:</summary>

```python
def list_song_clear_history(self, level_id: str) -> list[ClearHistorySnapshot]:
        with sqlite3.connect(self.db_path) as conn:
            rows = conn.execute(
                """
                SELECT characteristic, difficulty, source, rank_name, full_combo,
                       high_score, play_count, observed_at
                FROM clears_history
                WHERE level_id = ?
                ORDER BY observed_at DESC, _id DESC
                """,
                (level_id,),
            ).fetchall()
        return [
            ClearHistorySnapshot(
                characteristic=str(characteristic),
                difficulty=int(difficulty),
                source=str(source),
                rank_name=str(rank_name),
                full_combo=bool(int(full_combo)),
                high_score=int(high_score),
                play_count=int(play_count),
                observed_at=str(observed_at),
            )
            for (
                characteristic,
                difficulty,
                source,
                rank_name,
                full_combo,
                high_score,
                play_count,
                observed_at,
            ) in rows
        ]
```

</details>

### ⚙️ Method `list_song_place_history`

```python
def list_song_place_history(self, level_id: str) -> list[LeaderboardPlaceSnapshot]
```

Return screenshot-derived leaderboard-place history for `level_id`.

<details>
<summary>Code:</summary>

```python
def list_song_place_history(self, level_id: str) -> list[LeaderboardPlaceSnapshot]:
        with sqlite3.connect(self.db_path) as conn:
            rows = conn.execute(
                """
                SELECT level_id, characteristic, difficulty, source, place, score,
                       observed_at, screenshot_relpath, parse_mode
                FROM leaderboard_places
                WHERE level_id = ?
                ORDER BY observed_at DESC, _id DESC
                """,
                (level_id,),
            ).fetchall()
        return [
            LeaderboardPlaceSnapshot(
                level_id=str(raw_level_id),
                characteristic=str(characteristic),
                difficulty=int(difficulty),
                source=str(source),
                place=int(place),
                score=int(score),
                observed_at=str(observed_at),
                screenshot_relpath=str(screenshot_relpath),
                parse_mode=str(parse_mode),
            )
            for (
                raw_level_id,
                characteristic,
                difficulty,
                source,
                place,
                score,
                observed_at,
                screenshot_relpath,
                parse_mode,
            ) in rows
        ]
```

</details>

### ⚙️ Method `mark_place_screenshot_seen`

```python
def mark_place_screenshot_seen(self, *, remote_name: str, remote_size: int, imported_at: str, place_id: int | None) -> None
```

Remember that a Quest screenshot has already been processed.

<details>
<summary>Code:</summary>

```python
def mark_place_screenshot_seen(
        self,
        *,
        remote_name: str,
        remote_size: int,
        imported_at: str,
        place_id: int | None,
    ) -> None:
        with sqlite3.connect(self.db_path) as conn:
            conn.execute(
                """
                INSERT INTO place_screenshot_seen (remote_name, remote_size, imported_at, place_id)
                VALUES (?, ?, ?, ?)
                ON CONFLICT(remote_name) DO UPDATE SET
                    remote_size = excluded.remote_size,
                    imported_at = excluded.imported_at,
                    place_id = excluded.place_id
                """,
                (remote_name, int(remote_size), imported_at, place_id),
            )
            conn.commit()
```

</details>

### ⚙️ Method `needs_first_run_seed`

```python
def needs_first_run_seed(self) -> bool
```

Return `True` when no sync has completed yet (retry seed after a failed first open).

<details>
<summary>Code:</summary>

```python
def needs_first_run_seed(self) -> bool:
        with sqlite3.connect(self.db_path) as conn:
            sync_runs = conn.execute("SELECT COUNT(*) FROM sync_runs").fetchone()
        return int(sync_runs[0] if sync_runs else 0) == 0
```

</details>

### ⚙️ Method `official_level_ids`

```python
def official_level_ids(self) -> list[str]
```

Return official catalog `level_id` values.

<details>
<summary>Code:</summary>

```python
def official_level_ids(self) -> list[str]:
        with sqlite3.connect(self.db_path) as conn:
            rows = conn.execute(
                "SELECT level_id FROM songs WHERE is_official = 1 ORDER BY title COLLATE NOCASE"
            ).fetchall()
        return [str(level_id) for (level_id,) in rows]
```

</details>

### ⚙️ Method `official_song_catalog`

```python
def official_song_catalog(self) -> list[tuple[str, str, str]]
```

Return official `(level_id, title, pack)` rows in album order.

<details>
<summary>Code:</summary>

```python
def official_song_catalog(self) -> list[tuple[str, str, str]]:
        return self._load_official_songs()
```

</details>

### ⚙️ Method `recent_sync_run_ids_by_source`

```python
def recent_sync_run_ids_by_source(self) -> dict[str, frozenset[int]]
```

Return `{source: last N sync_runs._id}` for New badges (PC and Quest).

<details>
<summary>Code:</summary>

```python
def recent_sync_run_ids_by_source(self) -> dict[str, frozenset[int]]:
        window = max(1, int(self.new_clear_sync_window))
        with sqlite3.connect(self.db_path) as conn:
            rows = conn.execute("SELECT source, _id FROM sync_runs ORDER BY source ASC, _id DESC").fetchall()
        by_source: dict[str, list[int]] = {}
        for source, sync_id in rows:
            key = str(source)
            bucket = by_source.setdefault(key, [])
            if len(bucket) >= window:
                continue
            bucket.append(int(sync_id))
        return {source: frozenset(ids) for source, ids in by_source.items()}
```

</details>

### ⚙️ Method `seen_place_screenshot_names`

```python
def seen_place_screenshot_names(self) -> set[str]
```

Return Quest screenshot basenames already processed.

<details>
<summary>Code:</summary>

```python
def seen_place_screenshot_names(self) -> set[str]:
        with sqlite3.connect(self.db_path) as conn:
            rows = conn.execute("SELECT remote_name FROM place_screenshot_seen").fetchall()
        return {str(name) for (name,) in rows}
```

</details>

### ⚙️ Method `song_detail`

```python
def song_detail(self, level_id: str) -> SongDetail | None
```

Return song metadata and current PC/Quest clears for `level_id`.

<details>
<summary>Code:</summary>

```python
def song_detail(self, level_id: str) -> SongDetail | None:
        latest_by_source = self.recent_sync_run_ids_by_source()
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

        current = _clear_detail_rows(list(clears), latest_by_source=latest_by_source)
        current.sort(key=lambda row: (*chart_sort_key(row.characteristic, row.difficulty), row.source))
        chart_keys = {(str(characteristic), int(difficulty)) for characteristic, difficulty in modes}
        if not chart_keys:
            chart_keys = {("Standard", diff) for diff in STANDARD_DIFFICULTIES}
        for row in current:
            chart_keys.add((row.characteristic, row.difficulty))
        screenshot_keys = self._screenshot_chart_keys()
        latest_places = self._latest_leaderboard_places(level_id=str(level_id))
        clears_map: dict[tuple[str, int, str], tuple[str, bool, int, bool, bool]] = {
            (row.characteristic, row.difficulty, row.source): (
                row.rank_name,
                row.full_combo,
                row.high_score,
                row.is_new,
                (str(level_id), row.characteristic, row.difficulty, row.source) in screenshot_keys,
            )
            for row in current
        }
        charts = tuple(
            _chart_progress_row(
                characteristic,
                difficulty,
                clears_map,
                places=latest_places,
                level_id=str(level_id),
            )
            for characteristic, difficulty in sorted(chart_keys, key=lambda item: chart_sort_key(*item))
        )
        return SongDetail(
            level_id=str(song[0]),
            title=str(song[1]),
            pack=str(song[2]),
            is_official=bool(int(song[3])),
            is_new=any(row.is_new for row in current),
            charts=charts,
        )
```

</details>

### ⚙️ Method `summary_stats`

```python
def summary_stats(self, *, clear_goal: str = CLEAR_GOAL_DEFAULT, require_screenshot: bool = False) -> SummaryStats
```

Return aggregate counts for the summary label.

<details>
<summary>Code:</summary>

```python
def summary_stats(
        self,
        *,
        clear_goal: str = CLEAR_GOAL_DEFAULT,
        require_screenshot: bool = False,
    ) -> SummaryStats:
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
            missing = len(
                self.list_missing(
                    source="best",
                    difficulty=None,
                    require_fc=False,
                    search="",
                    clear_goal=clear_goal,
                    require_screenshot=require_screenshot,
                )
            )
        return SummaryStats(
            official_songs=int(official[0] if official else 0),
            clears_pc=int(clears_pc[0] if clears_pc else 0),
            clears_quest=int(clears_quest[0] if clears_quest else 0),
            fc_pc=int(fc_pc[0] if fc_pc else 0),
            fc_quest=int(fc_quest[0] if fc_quest else 0),
            missing_standard=missing,
            sync_runs=int(sync_runs[0] if sync_runs else 0),
        )
```

</details>

## 🏛️ Class `LeaderboardPlaceSnapshot`

```python
class LeaderboardPlaceSnapshot
```

One leaderboard-place observation from a screenshot.

<details>
<summary>Code:</summary>

```python
class LeaderboardPlaceSnapshot:

    level_id: str
    characteristic: str
    difficulty: int
    source: str
    place: int
    score: int
    observed_at: str
    screenshot_relpath: str
    parse_mode: str

    @property
    def chart_label(self) -> str:
        """Return Mode + difficulty label for tables."""
        return chart_label(self.characteristic, self.difficulty)
```

</details>

### ⚙️ Method `chart_label (property)`

```python
def chart_label(self) -> str
```

Return Mode + difficulty label for tables.

<details>
<summary>Code:</summary>

```python
def chart_label(self) -> str:
        return chart_label(self.characteristic, self.difficulty)
```

</details>

## 🏛️ Class `LeaderboardPlaceSummary`

```python
class LeaderboardPlaceSummary
```

Latest and best screenshot-derived place for one chart/source.

<details>
<summary>Code:</summary>

```python
class LeaderboardPlaceSummary:

    level_id: str
    title: str
    pack: str
    characteristic: str
    difficulty: int
    source: str
    latest_place: int
    best_place: int
    latest_score: int
    dat_score: int
    observed_at: str
    screenshot_relpath: str
    parse_mode: str

    @property
    def chart_label(self) -> str:
        """Return Mode + difficulty label for tables."""
        return chart_label(self.characteristic, self.difficulty)

    @property
    def status(self) -> str:
        """Return freshness status versus current `.dat` score."""
        if self.dat_score == self.latest_score:
            return "Actual"
        if self.dat_score > self.latest_score:
            return "Stale (Dat higher)"
        return "LB higher than Dat"
```

</details>

### ⚙️ Method `chart_label (property)`

```python
def chart_label(self) -> str
```

Return Mode + difficulty label for tables.

<details>
<summary>Code:</summary>

```python
def chart_label(self) -> str:
        return chart_label(self.characteristic, self.difficulty)
```

</details>

### ⚙️ Method `status (property)`

```python
def status(self) -> str
```

Return freshness status versus current `.dat` score.

<details>
<summary>Code:</summary>

```python
def status(self) -> str:
        if self.dat_score == self.latest_score:
            return "Actual"
        if self.dat_score > self.latest_score:
            return "Stale (Dat higher)"
        return "LB higher than Dat"
```

</details>

## 🏛️ Class `PackSongSummary`

```python
class PackSongSummary
```

One song card inside an album panel.

<details>
<summary>Code:</summary>

```python
class PackSongSummary:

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
            pc = format_card_source(chart.pc, chart.pc_place)
            quest = format_card_source(chart.quest, chart.quest_place)
            if pc == "—" and quest == "—":
                lines.append(f"{chart.label}: —")
            else:
                lines.append(f"{chart.label}: PC {pc} · Quest {quest}")
        return "\n".join(lines) if lines else "No charts yet"
```

</details>

### ⚙️ Method `summary (property)`

```python
def summary(self) -> str
```

Return a plain-text progress summary for tooltips and legacy lists.

<details>
<summary>Code:</summary>

```python
def summary(self) -> str:
        lines: list[str] = []
        for chart in self.charts:
            pc = format_card_source(chart.pc, chart.pc_place)
            quest = format_card_source(chart.quest, chart.quest_place)
            if pc == "—" and quest == "—":
                lines.append(f"{chart.label}: —")
            else:
                lines.append(f"{chart.label}: PC {pc} · Quest {quest}")
        return "\n".join(lines) if lines else "No charts yet"
```

</details>

## 🏛️ Class `PackSummary`

```python
class PackSummary
```

Album grid card for one pack.

<details>
<summary>Code:</summary>

```python
class PackSummary:

    pack: str
    song_count: int
    clears_count: int
    total_charts: int
    is_new: bool
    song_level_ids: tuple[str, ...]
```

</details>

## 🏛️ Class `ScoreTableRow`

```python
class ScoreTableRow
```

One unified Scores table row with pale/New metadata.

<details>
<summary>Code:</summary>

```python
class ScoreTableRow:

    level_id: str
    cells: tuple[str, ...]
    is_pale: bool
    is_new_pc: bool = False
    is_new_quest: bool = False
    screenshot_relpath: str = ""

    @property
    def is_new(self) -> bool:
        """Return `True` when the row is new on PC, Quest, or both."""
        return self.is_new_pc or self.is_new_quest
```

</details>

### ⚙️ Method `is_new (property)`

```python
def is_new(self) -> bool
```

Return `True` when the row is new on PC, Quest, or both.

<details>
<summary>Code:</summary>

```python
def is_new(self) -> bool:
        return self.is_new_pc or self.is_new_quest
```

</details>

## 🏛️ Class `SongDetail`

```python
class SongDetail
```

Song detail payload for the detail dialog.

<details>
<summary>Code:</summary>

```python
class SongDetail:

    level_id: str
    title: str
    pack: str
    is_official: bool
    is_new: bool
    charts: tuple[ChartProgressRow, ...]
```

</details>

## 🏛️ Class `SourceClearState`

```python
class SourceClearState
```

Best clear on one source for a chart.

<details>
<summary>Code:</summary>

```python
class SourceClearState:

    rank_name: str
    full_combo: bool
    high_score: int
    is_new: bool
    has_screenshot: bool = False

    @property
    def is_ss(self) -> bool:
        """Return `True` when the rank is SS or SSS."""
        return is_ss_rank(self.rank_name)
```

</details>

### ⚙️ Method `is_ss (property)`

```python
def is_ss(self) -> bool
```

Return `True` when the rank is SS or SSS.

<details>
<summary>Code:</summary>

```python
def is_ss(self) -> bool:
        return is_ss_rank(self.rank_name)
```

</details>

## 🏛️ Class `SourceStat`

```python
class SourceStat
```

Done / total for one platform column (PC, Quest, or PC+Quest sum).

<details>
<summary>Code:</summary>

```python
class SourceStat:

    done: int
    total: int

    @property
    def percent(self) -> float:
        """Return completion percent, or `0` when `total` is `0`."""
        if self.total <= 0:
            return 0.0
        return 100.0 * self.done / self.total
```

</details>

### ⚙️ Method `percent (property)`

```python
def percent(self) -> float
```

Return completion percent, or `0` when `total` is `0`.

<details>
<summary>Code:</summary>

```python
def percent(self) -> float:
        if self.total <= 0:
            return 0.0
        return 100.0 * self.done / self.total
```

</details>

## 🏛️ Class `SummaryStats`

```python
class SummaryStats
```

Header counts for the tracker window.

<details>
<summary>Code:</summary>

```python
class SummaryStats:

    official_songs: int
    clears_pc: int
    clears_quest: int
    fc_pc: int
    fc_quest: int
    missing_standard: int
    sync_runs: int
```

</details>

## 🔧 Function `append_place_suffix`

```python
def append_place_suffix(text: str, place: int | None) -> str
```

Append `#place` to a source label when a leaderboard place is marked.

<details>
<summary>Code:</summary>

```python
def append_place_suffix(text: str, place: int | None) -> str:
    mark = format_place_mark(place)
    if mark is None:
        return text
    if text == "—":
        return mark
    return f"{text} · {mark}"
```

</details>

## 🔧 Function `format_card_source`

```python
def format_card_source(state: SourceClearState | None, place: int | None) -> str
```

Return the song-card source label, with `#place` when a place is marked.

<details>
<summary>Code:</summary>

```python
def format_card_source(state: SourceClearState | None, place: int | None) -> str:
    return append_place_suffix(_format_source_summary(state), place)
```

</details>

## 🔧 Function `format_place_mark`

```python
def format_place_mark(place: int | None) -> str | None
```

Return `#place` when a leaderboard place is marked.

<details>
<summary>Code:</summary>

```python
def format_place_mark(place: int | None) -> str | None:
    if place is None or place <= 0:
        return None
    return f"#{place}"
```

</details>
