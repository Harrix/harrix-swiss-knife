//! Beat Saber tracker SQLite queries — Python `apps/beat_saber/database_manager.py`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection};
use serde_json::Value;

pub const DIFFICULTY_NAMES: [&str; 5] = ["Easy", "Normal", "Hard", "Expert", "Expert+"];
const STANDARD_DIFFICULTIES: [i32; 5] = [0, 1, 2, 3, 4];
const PACK_ORDER: &[&str] = &[
    "Original Soundtrack 1",
    "Original Soundtrack 2",
    "Original Soundtrack 3",
    "Original Soundtrack 4",
    "Original Soundtrack 5",
    "Original Soundtrack 6",
    "Original Soundtrack 7",
    "Original Soundtrack 8",
    "Original Soundtrack 9",
    "Extras",
    "Shock Drops",
    "Camellia",
    "Monstercat vol. 1",
    "Imagine Dragons",
    "Panic! At The Disco",
    "Rocket League x Monstercat",
    "Green Day",
    "Timbaland",
    "Linkin Park",
    "BTS",
    "Interscope Mixtape",
    "Skrillex",
    "Billie Eilish",
    "Lady Gaga",
    "Fall Out Boy",
    "Electronic Mixtape",
    "Lizzo",
    "Rock Mixtape",
    "Queen",
    "The Weeknd",
    "Linkin Park x Mike Shinoda",
    "The Rolling Stones",
    "Daft Punk",
    "Hip Hop Mixtape",
    "Britney Spears",
    "Monstercat Mixtape 2",
    "Metallica",
    "Coldplay",
    "The Prodigy",
    "Hip Hop Mixtape 2",
    "Rock Mixtape 2",
];
const UNASSIGNED_SONGS_PACK: &str = "Unassigned songs";
const CHARACTERISTIC_ORDER: &[&str] = &[
    "Standard",
    "OneSaber",
    "NoArrows",
    "90Degree",
    "360Degree",
    "Lightshow",
    "Lawless",
    "Legacy",
];

#[derive(Clone)]
pub struct PackSummary {
    pub pack: String,
    pub song_count: usize,
    pub clears_count: usize,
    pub total_charts: usize,
    pub is_new: bool,
    pub song_level_ids: Vec<String>,
}

#[derive(Clone)]
pub struct ScoreRow {
    pub level_id: String,
    pub cells: Vec<String>,
    pub is_pale: bool,
    pub is_new: bool,
    pub screenshot_relpath: String,
}

#[derive(Clone)]
pub struct SummaryStats {
    pub official_songs: i64,
    pub clears_pc: i64,
    pub clears_quest: i64,
    pub fc_pc: i64,
    pub fc_quest: i64,
    pub missing_standard: usize,
    pub sync_runs: i64,
}

#[derive(Clone)]
pub struct SourceClear {
    pub rank_name: String,
    pub full_combo: bool,
    pub high_score: i32,
    pub is_new: bool,
    pub has_screenshot: bool,
}

#[derive(Clone)]
pub struct ChartProgress {
    pub characteristic: String,
    pub label: String,
    pub difficulty: i32,
    pub pc: Option<SourceClear>,
    pub quest: Option<SourceClear>,
    pub pc_place: Option<i32>,
    pub quest_place: Option<i32>,
    pub pc_screenshot: Option<PathBuf>,
    pub quest_screenshot: Option<PathBuf>,
}

#[derive(Clone)]
pub struct PackSong {
    pub level_id: String,
    pub title: String,
    pub is_new: bool,
    pub charts: Vec<ChartProgress>,
}

#[derive(Clone, Copy, Default)]
pub struct SourceStat {
    pub done: i64,
    pub total: i64,
}

impl SourceStat {
    pub fn percent(self) -> f64 {
        if self.total <= 0 {
            0.0
        } else {
            100.0 * self.done as f64 / self.total as f64
        }
    }
}

#[derive(Clone)]
pub struct ClearGoalReport {
    pub songs: [SourceStat; 3],
    pub standard_charts: [SourceStat; 3],
    pub full_combo: [SourceStat; 3],
    pub ss_full_combo: [SourceStat; 3],
    pub by_difficulty: Vec<(String, [SourceStat; 3])>,
    pub by_characteristic: Vec<(String, [SourceStat; 3])>,
}

/// One sync snapshot of a chart.
#[derive(Clone)]
pub struct ClearSnapshot {
    pub characteristic: String,
    pub difficulty: i32,
    pub source: String,
    pub rank_name: String,
    pub full_combo: bool,
    pub high_score: i64,
    pub play_count: i64,
    pub observed_at: String,
}

/// One leaderboard place from a screenshot.
#[derive(Clone)]
pub struct PlaceSnapshot {
    pub characteristic: String,
    pub difficulty: i32,
    pub source: String,
    pub place: i64,
    pub score: i64,
    pub observed_at: String,
    pub screenshot_relpath: String,
    pub parse_mode: String,
}

#[derive(Clone)]
pub struct BeatSaberDb {
    pub path: PathBuf,
    pub new_clear_sync_window: i64,
}

impl BeatSaberDb {
    pub fn open(path: PathBuf, window: i64) -> Self {
        Self {
            path,
            new_clear_sync_window: window.max(1),
        }
    }

    fn conn(&self) -> rusqlite::Result<Connection> {
        Connection::open(&self.path)
    }

    pub fn summary_stats(&self, clear_goal: &str, require_screenshot: bool) -> SummaryStats {
        let conn = match self.conn() {
            Ok(conn) => conn,
            Err(_) => {
                return SummaryStats {
                    official_songs: 0,
                    clears_pc: 0,
                    clears_quest: 0,
                    fc_pc: 0,
                    fc_quest: 0,
                    missing_standard: 0,
                    sync_runs: 0,
                };
            }
        };
        let count = |sql: &str| -> i64 { conn.query_row(sql, [], |row| row.get(0)).unwrap_or(0) };
        let missing = self
            .score_rows(
                "missing",
                "best",
                None,
                false,
                "",
                clear_goal,
                require_screenshot,
            )
            .1
            .into_iter()
            .filter(|row| !row.is_pale)
            .count();
        SummaryStats {
            official_songs: count("SELECT COUNT(*) FROM songs WHERE is_official = 1"),
            clears_pc: count(
                "SELECT COUNT(*) FROM clears_current WHERE source = 'pc' AND level_id NOT LIKE 'custom_level_%'",
            ),
            clears_quest: count(
                "SELECT COUNT(*) FROM clears_current WHERE source = 'quest' AND level_id NOT LIKE 'custom_level_%'",
            ),
            fc_pc: count(
                "SELECT COUNT(*) FROM clears_current WHERE source = 'pc' AND full_combo = 1 AND level_id NOT LIKE 'custom_level_%'",
            ),
            fc_quest: count(
                "SELECT COUNT(*) FROM clears_current WHERE source = 'quest' AND full_combo = 1 AND level_id NOT LIKE 'custom_level_%'",
            ),
            missing_standard: missing,
            sync_runs: count("SELECT COUNT(*) FROM sync_runs"),
        }
    }

    pub fn list_packs(&self) -> Vec<PackSummary> {
        let Ok(conn) = self.conn() else {
            return Vec::new();
        };
        let latest = self.recent_sync_ids(&conn);
        let mut songs_stmt = match conn.prepare(
            "SELECT pack, level_id, title FROM songs WHERE is_official = 1 AND pack != '' ORDER BY pack COLLATE NOCASE, title COLLATE NOCASE",
        ) {
            Ok(stmt) => stmt,
            Err(_) => return Vec::new(),
        };
        let songs: Vec<(String, String, String)> = songs_stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .collect();
        let clears: Vec<(String, i32, String, Option<i64>, String)> = conn
            .prepare(
                "SELECT level_id, difficulty, source, sync_run_id, characteristic FROM clears_current WHERE level_id NOT LIKE 'custom_level_%'",
            )
            .ok()
            .and_then(|mut stmt| {
                stmt.query_map([], |row| {
                    Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?))
                })
                .ok()
                .map(|rows| rows.flatten().collect())
            })
            .unwrap_or_default();

        let mut cleared = HashSet::new();
        let mut new_levels = HashSet::new();
        for (level_id, difficulty, source, sync_run_id, characteristic) in clears {
            if characteristic == "Standard" {
                cleared.insert((level_id.clone(), difficulty));
            }
            if is_new_for_source(&source, sync_run_id, &latest) {
                new_levels.insert(level_id);
            }
        }

        let mut by_pack: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (pack, level_id, _title) in songs {
            if is_hidden_pack(&pack) {
                continue;
            }
            by_pack.entry(pack).or_default().push(level_id);
        }
        let mut rows: Vec<PackSummary> = by_pack
            .into_iter()
            .map(|(pack, level_ids)| {
                let total_charts = level_ids.len() * STANDARD_DIFFICULTIES.len();
                let clears_count = level_ids
                    .iter()
                    .flat_map(|level_id| {
                        STANDARD_DIFFICULTIES
                            .iter()
                            .map(move |diff| (level_id.clone(), *diff))
                    })
                    .filter(|key| cleared.contains(key))
                    .count();
                let is_new = level_ids
                    .iter()
                    .any(|level_id| new_levels.contains(level_id));
                PackSummary {
                    song_count: level_ids.len(),
                    pack,
                    clears_count,
                    total_charts,
                    is_new,
                    song_level_ids: level_ids,
                }
            })
            .collect();
        rows.sort_by(|a, b| pack_sort_key(&a.pack).cmp(&pack_sort_key(&b.pack)));
        rows
    }

    pub fn list_pack_songs(&self, pack: &str) -> Vec<PackSong> {
        let Ok(conn) = self.conn() else {
            return Vec::new();
        };
        let latest = self.recent_sync_ids(&conn);
        let songs: Vec<(String, String)> = conn
            .prepare("SELECT level_id, title FROM songs WHERE is_official = 1 AND pack = ? ORDER BY title COLLATE NOCASE")
            .ok()
            .and_then(|mut stmt| {
                stmt.query_map([pack], |row| Ok((row.get(0)?, row.get(1)?)))
                    .ok()
                    .map(|rows| rows.flatten().collect())
            })
            .unwrap_or_default();
        let modes: Vec<(String, String, i32)> = conn
            .prepare(
                "SELECT level_id, characteristic, difficulty FROM song_modes WHERE level_id IN (SELECT level_id FROM songs WHERE pack = ?)",
            )
            .ok()
            .and_then(|mut stmt| {
                stmt.query_map([pack], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
                    .ok()
                    .map(|rows| rows.flatten().collect())
            })
            .unwrap_or_default();
        let clears: Vec<(String, String, i32, String, String, i32, i32, Option<i64>)> = conn
            .prepare(
                "SELECT level_id, characteristic, difficulty, source, rank_name, full_combo, high_score, sync_run_id
                 FROM clears_current
                 WHERE level_id NOT LIKE 'custom_level_%'
                   AND level_id IN (SELECT level_id FROM songs WHERE pack = ?)",
            )
            .ok()
            .and_then(|mut stmt| {
                stmt.query_map([pack], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                        row.get(7)?,
                    ))
                })
                .ok()
                .map(|rows| rows.flatten().collect())
            })
            .unwrap_or_default();

        let mut modes_by_level: HashMap<String, HashSet<(String, i32)>> = HashMap::new();
        for (level_id, characteristic, difficulty) in modes {
            modes_by_level
                .entry(level_id)
                .or_default()
                .insert((characteristic, difficulty));
        }
        let screenshots = screenshot_chart_keys(&conn, &self.path);
        let latest_places = latest_leaderboard_places(&conn, &self.path, pack);
        let mut clears_by_level: HashMap<String, HashMap<(String, i32, String), SourceClear>> =
            HashMap::new();
        for (
            level_id,
            characteristic,
            difficulty,
            source,
            rank_name,
            full_combo,
            high_score,
            sync_run_id,
        ) in clears
        {
            let is_new = is_new_for_source(&source, sync_run_id, &latest);
            let has_screenshot = screenshots.contains(&(
                level_id.clone(),
                characteristic.clone(),
                difficulty,
                source.clone(),
            ));
            clears_by_level.entry(level_id).or_default().insert(
                (characteristic, difficulty, source),
                SourceClear {
                    rank_name,
                    full_combo: full_combo != 0,
                    high_score,
                    is_new,
                    has_screenshot,
                },
            );
        }

        songs
            .into_iter()
            .map(|(level_id, title)| {
                let level_clears = clears_by_level.get(&level_id).cloned().unwrap_or_default();
                let mut chart_keys = modes_by_level.get(&level_id).cloned().unwrap_or_default();
                if chart_keys.is_empty() {
                    for diff in STANDARD_DIFFICULTIES {
                        chart_keys.insert(("Standard".into(), diff));
                    }
                }
                for (characteristic, difficulty, _) in level_clears.keys() {
                    chart_keys.insert((characteristic.clone(), *difficulty));
                }
                let mut keys: Vec<(String, i32)> = chart_keys.into_iter().collect();
                keys.sort_by(|a, b| chart_sort_key(&a.0, a.1).cmp(&chart_sort_key(&b.0, b.1)));
                let charts: Vec<ChartProgress> = keys
                    .into_iter()
                    .map(|(characteristic, difficulty)| {
                        let pc = level_clears
                            .get(&(characteristic.clone(), difficulty, "pc".into()))
                            .cloned();
                        let quest = level_clears
                            .get(&(characteristic.clone(), difficulty, "quest".into()))
                            .cloned();
                        let pc_latest = latest_places.get(&(
                            level_id.clone(),
                            characteristic.clone(),
                            difficulty,
                            "pc".into(),
                        ));
                        let quest_latest = latest_places.get(&(
                            level_id.clone(),
                            characteristic.clone(),
                            difficulty,
                            "quest".into(),
                        ));
                        ChartProgress {
                            label: chart_label(&characteristic, difficulty),
                            characteristic,
                            difficulty,
                            pc,
                            quest,
                            pc_place: pc_latest.map(|row| row.place),
                            quest_place: quest_latest.map(|row| row.place),
                            pc_screenshot: pc_latest.and_then(|row| row.screenshot.clone()),
                            quest_screenshot: quest_latest.and_then(|row| row.screenshot.clone()),
                        }
                    })
                    .collect();
                let is_new = charts.iter().any(|row| {
                    row.pc.as_ref().is_some_and(|state| state.is_new)
                        || row.quest.as_ref().is_some_and(|state| state.is_new)
                });
                PackSong {
                    level_id,
                    title,
                    is_new,
                    charts,
                }
            })
            .collect()
    }

    /// Song title, pack, and current charts for the detail dialog.
    pub fn song_detail(&self, level_id: &str) -> Option<(String, String, Vec<ChartProgress>)> {
        let conn = self.conn().ok()?;
        let (title, pack): (String, String) = conn
            .query_row(
                "SELECT COALESCE(title, level_id), COALESCE(pack, '') FROM songs WHERE level_id = ?1",
                [level_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap_or_else(|_| (level_id.to_string(), String::new()));
        let latest = self.recent_sync_ids(&conn);
        let modes: Vec<(String, i32)> = conn
            .prepare("SELECT characteristic, difficulty FROM song_modes WHERE level_id = ?1")
            .ok()
            .and_then(|mut stmt| {
                stmt.query_map([level_id], |row| Ok((row.get(0)?, row.get(1)?)))
                    .ok()
                    .map(|rows| rows.flatten().collect())
            })
            .unwrap_or_default();
        let clears: Vec<(String, i32, String, String, i32, i32, Option<i64>)> = conn
            .prepare(
                "SELECT characteristic, difficulty, source, rank_name, full_combo, high_score, sync_run_id
                 FROM clears_current WHERE level_id = ?1",
            )
            .ok()
            .and_then(|mut stmt| {
                stmt.query_map([level_id], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                    ))
                })
                .ok()
                .map(|rows| rows.flatten().collect())
            })
            .unwrap_or_default();
        let mut chart_keys: HashSet<(String, i32)> = modes.into_iter().collect();
        if chart_keys.is_empty() {
            for diff in STANDARD_DIFFICULTIES {
                chart_keys.insert(("Standard".into(), diff));
            }
        }
        let screenshots = screenshot_chart_keys(&conn, &self.path);
        let latest_places = latest_chart_places_for_level(&conn, &self.path, level_id);
        let mut level_clears: HashMap<(String, i32, String), SourceClear> = HashMap::new();
        for (characteristic, difficulty, source, rank_name, full_combo, high_score, sync_run_id) in
            clears
        {
            chart_keys.insert((characteristic.clone(), difficulty));
            let is_new = is_new_for_source(&source, sync_run_id, &latest);
            let has_screenshot = screenshots.contains(&(
                level_id.to_string(),
                characteristic.clone(),
                difficulty,
                source.clone(),
            ));
            level_clears.insert(
                (characteristic, difficulty, source),
                SourceClear {
                    rank_name,
                    full_combo: full_combo != 0,
                    high_score,
                    is_new,
                    has_screenshot,
                },
            );
        }
        let mut keys: Vec<(String, i32)> = chart_keys.into_iter().collect();
        keys.sort_by(|a, b| chart_sort_key(&a.0, a.1).cmp(&chart_sort_key(&b.0, b.1)));
        let charts = keys
            .into_iter()
            .map(|(characteristic, difficulty)| {
                let pc = level_clears
                    .get(&(characteristic.clone(), difficulty, "pc".into()))
                    .cloned();
                let quest = level_clears
                    .get(&(characteristic.clone(), difficulty, "quest".into()))
                    .cloned();
                let pc_latest = latest_places.get(&(
                    level_id.to_string(),
                    characteristic.clone(),
                    difficulty,
                    "pc".into(),
                ));
                let quest_latest = latest_places.get(&(
                    level_id.to_string(),
                    characteristic.clone(),
                    difficulty,
                    "quest".into(),
                ));
                ChartProgress {
                    label: chart_label(&characteristic, difficulty),
                    characteristic,
                    difficulty,
                    pc,
                    quest,
                    pc_place: pc_latest.map(|row| row.place),
                    quest_place: quest_latest.map(|row| row.place),
                    pc_screenshot: pc_latest.and_then(|row| row.screenshot.clone()),
                    quest_screenshot: quest_latest.and_then(|row| row.screenshot.clone()),
                }
            })
            .collect();
        Some((title, pack, charts))
    }

    /// Every sync snapshot of a song, newest first.
    pub fn song_clear_history(&self, level_id: &str) -> Vec<ClearSnapshot> {
        let read = || -> rusqlite::Result<Vec<ClearSnapshot>> {
            let conn = self.conn()?;
            let mut stmt = conn.prepare(
                "SELECT characteristic, difficulty, source, rank_name, full_combo,
                        high_score, play_count, observed_at
                 FROM clears_history WHERE level_id = ?1
                 ORDER BY observed_at DESC, _id DESC",
            )?;
            let rows = stmt.query_map([level_id], |row| {
                Ok(ClearSnapshot {
                    characteristic: row.get(0)?,
                    difficulty: row.get(1)?,
                    source: row.get(2)?,
                    rank_name: row.get(3)?,
                    full_combo: row.get(4)?,
                    high_score: row.get(5)?,
                    play_count: row.get(6)?,
                    observed_at: row.get(7)?,
                })
            })?;
            rows.collect()
        };
        read().unwrap_or_default()
    }

    /// Every leaderboard place of a song, newest first.
    pub fn song_place_history(&self, level_id: &str) -> Vec<PlaceSnapshot> {
        self.places(
            "level_id = ?1 ORDER BY observed_at DESC, _id DESC",
            &[&level_id],
        )
    }

    /// Saved place with the same chart, place and score. The date does not matter.
    pub fn find_duplicate_place(
        &self,
        level_id: &str,
        characteristic: &str,
        difficulty: i32,
        place: i64,
        score: i64,
    ) -> Option<PlaceSnapshot> {
        self.places(
            "level_id = ?1 AND characteristic = ?2 AND difficulty = ?3 AND place = ?4 AND score = ?5
             ORDER BY observed_at DESC, _id DESC LIMIT 1",
            &[&level_id, &characteristic, &difficulty, &place, &score],
        )
        .into_iter()
        .next()
    }

    fn places(&self, filter: &str, values: &[&dyn rusqlite::ToSql]) -> Vec<PlaceSnapshot> {
        let read = || -> rusqlite::Result<Vec<PlaceSnapshot>> {
            let conn = self.conn()?;
            let mut stmt = conn.prepare(&format!(
                "SELECT characteristic, difficulty, source, place, score, observed_at,
                        screenshot_relpath, parse_mode
                 FROM leaderboard_places WHERE {filter}"
            ))?;
            let rows = stmt.query_map(values, |row| {
                Ok(PlaceSnapshot {
                    characteristic: row.get(0)?,
                    difficulty: row.get(1)?,
                    source: row.get(2)?,
                    place: row.get(3)?,
                    score: row.get(4)?,
                    observed_at: row.get(5)?,
                    screenshot_relpath: row.get(6)?,
                    parse_mode: row.get(7)?,
                })
            })?;
            rows.collect()
        };
        read().unwrap_or_default()
    }
    /// True when no sync has completed yet, so backups can seed an empty tracker.
    pub fn needs_first_run_seed(&self) -> bool {
        let Ok(conn) = self.conn() else {
            return false;
        };
        conn.query_row("SELECT COUNT(*) FROM sync_runs", [], |row| {
            row.get::<_, i64>(0)
        })
        .map(|count| count == 0)
        .unwrap_or(false)
    }

    pub fn score_rows(
        &self,
        mode: &str,
        source: &str,
        difficulty: Option<i32>,
        require_fc: bool,
        search: &str,
        clear_goal: &str,
        require_screenshot: bool,
    ) -> (Vec<String>, Vec<ScoreRow>) {
        match mode {
            "history" => self.score_history(search),
            "compare" => self.score_compare(difficulty, search),
            "places" => self.score_places(source, difficulty, search, "best_place"),
            _ => self.score_missing(
                source,
                difficulty,
                require_fc,
                search,
                clear_goal,
                require_screenshot,
            ),
        }
    }

    pub fn score_places(
        &self,
        source: &str,
        difficulty: Option<i32>,
        search: &str,
        sort_by: &str,
    ) -> (Vec<String>, Vec<ScoreRow>) {
        let headers = vec![
            "Song".into(),
            "Pack".into(),
            "Diff".into(),
            "Source".into(),
            "Place".into(),
            "Best place".into(),
            "LB Score".into(),
            "Dat Score".into(),
            "Date".into(),
            "Status".into(),
        ];
        let Ok(conn) = self.conn() else {
            return (headers, Vec::new());
        };
        let raw: Vec<(
            String,
            String,
            String,
            String,
            i32,
            String,
            i32,
            i32,
            i32,
            i32,
            String,
            String,
        )> = conn
            .prepare(
                "WITH ranked AS (
                    SELECT
                        lp.level_id,
                        lp.characteristic,
                        lp.difficulty,
                        lp.source,
                        lp.place,
                        lp.score,
                        lp.observed_at,
                        lp.screenshot_relpath,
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
                SELECT level_id, title, pack, characteristic, difficulty, source,
                       place, best_place, score, dat_score, observed_at, screenshot_relpath
                FROM ranked
                WHERE latest_rank = 1",
            )
            .ok()
            .and_then(|mut stmt| {
                stmt.query_map([], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                        row.get(7)?,
                        row.get(8)?,
                        row.get(9)?,
                        row.get(10)?,
                        row.get(11)?,
                    ))
                })
                .ok()
                .map(|rows| rows.flatten().collect())
            })
            .unwrap_or_default();
        let needle = search.trim().to_lowercase();
        let mut items: Vec<(i32, i32, i32, String, ScoreRow)> = Vec::new();
        for (
            level_id,
            title,
            pack,
            characteristic,
            diff,
            row_source,
            place,
            best_place,
            score,
            dat_score,
            observed_at,
            screenshot_relpath,
        ) in raw
        {
            if (source == "pc" || source == "quest") && row_source != source {
                continue;
            }
            if difficulty.is_some_and(|wanted| wanted != diff) {
                continue;
            }
            if !needle.is_empty()
                && !title.to_lowercase().contains(&needle)
                && !pack.to_lowercase().contains(&needle)
            {
                continue;
            }
            let status = if dat_score == score {
                "Actual"
            } else if dat_score > score {
                "Stale (Dat higher)"
            } else {
                "LB higher than Dat"
            };
            items.push((
                best_place,
                place,
                score,
                observed_at.clone(),
                ScoreRow {
                    level_id,
                    cells: vec![
                        title,
                        pack,
                        chart_label(&characteristic, diff),
                        row_source,
                        format!("#{place}"),
                        format!("#{best_place}"),
                        score.to_string(),
                        if dat_score > 0 {
                            dat_score.to_string()
                        } else {
                            "—".into()
                        },
                        format_observed_at(&observed_at),
                        status.into(),
                    ],
                    is_pale: false,
                    is_new: false,
                    screenshot_relpath,
                },
            ));
        }
        items.sort_by(|a, b| match sort_by {
            "newest" => b.3.cmp(&a.3).then(b.2.cmp(&a.2)),
            "stale_first" => {
                let stale_a =
                    a.4.cells
                        .get(9)
                        .is_some_and(|text| text == "Stale (Dat higher)");
                let stale_b =
                    b.4.cells
                        .get(9)
                        .is_some_and(|text| text == "Stale (Dat higher)");
                (!stale_a)
                    .cmp(&(!stale_b))
                    .then(a.1.cmp(&b.1))
                    .then(b.2.cmp(&a.2))
                    .then(a.3.cmp(&b.3))
            }
            _ => {
                a.0.cmp(&b.0)
                    .then(a.1.cmp(&b.1))
                    .then(b.2.cmp(&a.2))
                    .then(a.3.cmp(&b.3))
            }
        });
        (headers, items.into_iter().map(|item| item.4).collect())
    }

    fn score_history(&self, search: &str) -> (Vec<String>, Vec<ScoreRow>) {
        let headers = vec![
            "Observed".into(),
            "Song".into(),
            "Pack".into(),
            "Source".into(),
            "Mode".into(),
            "Diff".into(),
            "Rank".into(),
            "Full Combo".into(),
            "Score".into(),
        ];
        let Ok(conn) = self.conn() else {
            return (headers, Vec::new());
        };
        let latest = self.recent_sync_ids(&conn);
        let needle = search.trim().to_lowercase();
        let raw: Vec<(
            String,
            String,
            String,
            String,
            i32,
            String,
            i32,
            i32,
            String,
            String,
            Option<i64>,
        )> = conn
            .prepare(
                "SELECT COALESCE(s.title, h.level_id), COALESCE(s.pack, ''), h.source, h.characteristic,
                        h.difficulty, h.rank_name, h.full_combo, h.high_score, h.observed_at, h.level_id, h.sync_run_id
                 FROM clears_history h
                 LEFT JOIN songs s ON s.level_id = h.level_id
                 WHERE h.level_id NOT LIKE 'custom_level_%'
                 ORDER BY h.observed_at DESC, h._id DESC
                 LIMIT 500",
            )
            .ok()
            .and_then(|mut stmt| {
                stmt.query_map([], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                        row.get(7)?,
                        row.get(8)?,
                        row.get(9)?,
                        row.get(10)?,
                    ))
                })
                .ok()
                .map(|rows| rows.flatten().collect())
            })
            .unwrap_or_default();
        let rows = raw
            .into_iter()
            .filter(|(title, pack, ..)| {
                needle.is_empty()
                    || title.to_lowercase().contains(&needle)
                    || pack.to_lowercase().contains(&needle)
            })
            .map(
                |(
                    title,
                    pack,
                    source,
                    characteristic,
                    difficulty,
                    rank_name,
                    full_combo,
                    high_score,
                    observed,
                    level_id,
                    sync_run_id,
                )| {
                    ScoreRow {
                        is_new: is_new_for_source(&source, sync_run_id, &latest),
                        level_id,
                        cells: vec![
                            format_observed_at(&observed),
                            title,
                            pack,
                            source,
                            match characteristic_display(&characteristic) {
                                mode if mode.is_empty() => characteristic,
                                mode => mode,
                            },
                            difficulty_name(difficulty),
                            rank_name,
                            if full_combo != 0 {
                                "Full Combo".into()
                            } else {
                                "—".into()
                            },
                            high_score.to_string(),
                        ],
                        is_pale: false,
                        screenshot_relpath: String::new(),
                    }
                },
            )
            .collect();
        (headers, rows)
    }

    fn score_compare(&self, difficulty: Option<i32>, search: &str) -> (Vec<String>, Vec<ScoreRow>) {
        let headers = vec![
            "Song".into(),
            "Pack".into(),
            "Diff".into(),
            "PC / Quest".into(),
            "PC / Quest Full Combo".into(),
            "PC / Quest Score".into(),
            "Verdict".into(),
        ];
        let Ok(conn) = self.conn() else {
            return (headers, Vec::new());
        };
        let latest = self.recent_sync_ids(&conn);
        let songs = load_official_songs(&conn);
        let clears: Vec<(String, i32, String, i32, String, i32, i32, Option<i64>)> = conn
            .prepare(
                "SELECT level_id, difficulty, source, full_combo, rank_name, max_rank, high_score, sync_run_id
                 FROM clears_current
                 WHERE characteristic = 'Standard' AND level_id NOT LIKE 'custom_level_%'",
            )
            .ok()
            .and_then(|mut stmt| {
                stmt.query_map([], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                        row.get(7)?,
                    ))
                })
                .ok()
                .map(|rows| rows.flatten().collect())
            })
            .unwrap_or_default();
        let mut lookup = HashMap::new();
        for (level_id, diff, source, full_combo, rank_name, max_rank, high_score, sync_run_id) in
            clears
        {
            lookup.insert(
                (level_id, diff, source),
                (rank_name, full_combo, max_rank, high_score, sync_run_id),
            );
        }
        let diffs: Vec<i32> = difficulty
            .map(|d| vec![d])
            .unwrap_or_else(|| STANDARD_DIFFICULTIES.to_vec());
        let needle = search.trim().to_lowercase();
        let mut rows = Vec::new();
        for (level_id, title, pack) in songs {
            if !needle.is_empty()
                && !title.to_lowercase().contains(&needle)
                && !pack.to_lowercase().contains(&needle)
            {
                continue;
            }
            for diff in &diffs {
                let pc = lookup.get(&(level_id.clone(), *diff, "pc".into()));
                let quest = lookup.get(&(level_id.clone(), *diff, "quest".into()));
                let pale = pc.is_none() && quest.is_none();
                let pc_rank = pc.map(|row| row.0.clone()).unwrap_or_else(|| "—".into());
                let quest_rank = quest.map(|row| row.0.clone()).unwrap_or_else(|| "—".into());
                let pc_fc = if pc.is_some_and(|row| row.1 != 0) {
                    "Full Combo"
                } else {
                    "—"
                };
                let quest_fc = if quest.is_some_and(|row| row.1 != 0) {
                    "Full Combo"
                } else {
                    "—"
                };
                let pc_score = pc
                    .map(|row| row.3.to_string())
                    .unwrap_or_else(|| "—".into());
                let quest_score = quest
                    .map(|row| row.3.to_string())
                    .unwrap_or_else(|| "—".into());
                let verdict = compare_verdict(
                    pc.map(|row| (row.0.as_str(), row.1, row.2)),
                    quest.map(|row| (row.0.as_str(), row.1, row.2)),
                );
                let is_new = pc.is_some_and(|row| is_new_for_source("pc", row.4, &latest))
                    || quest.is_some_and(|row| is_new_for_source("quest", row.4, &latest));
                rows.push(ScoreRow {
                    level_id: level_id.clone(),
                    cells: vec![
                        title.clone(),
                        pack.clone(),
                        difficulty_name(*diff),
                        format!("{pc_rank}/{quest_rank}"),
                        format!("{pc_fc}/{quest_fc}"),
                        format!("{pc_score}/{quest_score}"),
                        verdict,
                    ],
                    is_pale: pale,
                    is_new,
                    screenshot_relpath: String::new(),
                });
            }
        }
        (headers, rows)
    }

    fn score_missing(
        &self,
        source: &str,
        difficulty: Option<i32>,
        require_fc: bool,
        search: &str,
        clear_goal: &str,
        require_screenshot: bool,
    ) -> (Vec<String>, Vec<ScoreRow>) {
        let headers = vec![
            "Song".into(),
            "Pack".into(),
            "Difficulty".into(),
            "Status".into(),
        ];
        let Ok(conn) = self.conn() else {
            return (headers, Vec::new());
        };
        let latest = self.recent_sync_ids(&conn);
        let songs = load_official_songs(&conn);
        let goal = if require_fc {
            "ss_full_combo"
        } else {
            clear_goal
        };
        let screenshots = if require_screenshot {
            screenshot_chart_keys(&conn, &self.path)
        } else {
            HashSet::new()
        };
        let clears: Vec<(String, i32, String, i32, String, Option<i64>)> = conn
            .prepare(
                "SELECT level_id, difficulty, source, full_combo, rank_name, sync_run_id
                 FROM clears_current
                 WHERE characteristic = 'Standard' AND level_id NOT LIKE 'custom_level_%'",
            )
            .ok()
            .and_then(|mut stmt| {
                stmt.query_map([], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                    ))
                })
                .ok()
                .map(|rows| rows.flatten().collect())
            })
            .unwrap_or_default();
        let mut by_key: HashMap<(String, i32), Vec<(String, i32, String, Option<i64>)>> =
            HashMap::new();
        for (level_id, diff, src, full_combo, rank_name, sync_run_id) in clears {
            by_key.entry((level_id, diff)).or_default().push((
                src,
                full_combo,
                rank_name,
                sync_run_id,
            ));
        }
        let diffs: Vec<i32> = difficulty
            .map(|d| vec![d])
            .unwrap_or_else(|| STANDARD_DIFFICULTIES.to_vec());
        let needle = search.trim().to_lowercase();
        let mut rows = Vec::new();
        for (level_id, title, pack) in songs {
            if !needle.is_empty()
                && !title.to_lowercase().contains(&needle)
                && !pack.to_lowercase().contains(&needle)
            {
                continue;
            }
            for diff in &diffs {
                let entries = by_key
                    .get(&(level_id.clone(), *diff))
                    .cloned()
                    .unwrap_or_default();
                let status = missing_status(
                    &entries,
                    source,
                    *diff,
                    goal,
                    &level_id,
                    require_screenshot,
                    &screenshots,
                );
                let is_new = entries
                    .iter()
                    .any(|entry| is_new_for_source(&entry.0, entry.3, &latest));
                rows.push(ScoreRow {
                    level_id: level_id.clone(),
                    cells: vec![
                        title.clone(),
                        pack.clone(),
                        difficulty_name(*diff),
                        status.clone(),
                    ],
                    is_pale: status == "cleared",
                    is_new,
                    screenshot_relpath: String::new(),
                });
            }
        }
        (headers, rows)
    }

    pub fn clear_goal_report(&self, clear_goal: &str, require_screenshot: bool) -> ClearGoalReport {
        let empty = ClearGoalReport {
            songs: [SourceStat::default(); 3],
            standard_charts: [SourceStat::default(); 3],
            full_combo: [SourceStat::default(); 3],
            ss_full_combo: [SourceStat::default(); 3],
            by_difficulty: Vec::new(),
            by_characteristic: Vec::new(),
        };
        let Ok(conn) = self.conn() else {
            return empty;
        };
        let songs = load_official_songs(&conn);
        let level_ids: Vec<String> = songs.iter().map(|row| row.0.clone()).collect();
        let clears: Vec<(String, String, i32, String, String, i32)> = conn
            .prepare(
                "SELECT level_id, characteristic, difficulty, source, rank_name, full_combo
                 FROM clears_current WHERE level_id NOT LIKE 'custom_level_%'",
            )
            .ok()
            .and_then(|mut stmt| {
                stmt.query_map([], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                    ))
                })
                .ok()
                .map(|rows| rows.flatten().collect())
            })
            .unwrap_or_default();
        let mut clear_lookup = HashMap::new();
        for (level_id, characteristic, difficulty, source, rank_name, full_combo) in &clears {
            clear_lookup.insert(
                (
                    level_id.clone(),
                    characteristic.clone(),
                    *difficulty,
                    source.clone(),
                ),
                (rank_name.clone(), *full_combo != 0),
            );
        }
        let mode_rows: Vec<(String, String, i32)> = conn
            .prepare(
                "SELECT level_id, characteristic, difficulty FROM song_modes WHERE level_id NOT LIKE 'custom_level_%'",
            )
            .ok()
            .and_then(|mut stmt| {
                stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
                    .ok()
                    .map(|rows| rows.flatten().collect())
            })
            .unwrap_or_default();
        let mut standard_modes = Vec::new();
        let mut modes_by_char: HashMap<String, HashSet<(String, i32)>> = HashMap::new();
        for (level_id, characteristic, difficulty) in mode_rows {
            modes_by_char
                .entry(characteristic.clone())
                .or_default()
                .insert((level_id.clone(), difficulty));
            if characteristic == "Standard" {
                standard_modes.push((level_id, difficulty));
            }
        }
        if standard_modes.is_empty() {
            for level_id in &level_ids {
                for diff in STANDARD_DIFFICULTIES {
                    standard_modes.push((level_id.clone(), diff));
                }
            }
            modes_by_char.insert("Standard".into(), standard_modes.iter().cloned().collect());
        }
        for (level_id, characteristic, difficulty, _, _, _) in &clears {
            if characteristic != "Standard" {
                modes_by_char
                    .entry(characteristic.clone())
                    .or_default()
                    .insert((level_id.clone(), *difficulty));
            }
        }
        let screenshots = if require_screenshot {
            screenshot_chart_keys(&conn, &self.path)
        } else {
            HashSet::new()
        };
        let songs_stats = song_stats(
            &level_ids,
            &clear_lookup,
            clear_goal,
            require_screenshot,
            &screenshots,
        );
        let standard_stats = chart_stats(
            &standard_modes,
            "Standard",
            &clear_lookup,
            clear_goal,
            require_screenshot,
            &screenshots,
        );
        let fc_stats = flag_stats(&standard_modes, "Standard", &clear_lookup, |_, fc| fc);
        let ss_stats = flag_stats(&standard_modes, "Standard", &clear_lookup, |rank, fc| {
            is_ss_rank(rank) && fc
        });
        let mut by_difficulty = Vec::new();
        for diff in STANDARD_DIFFICULTIES {
            let charts: Vec<(String, i32)> =
                level_ids.iter().map(|id| (id.clone(), diff)).collect();
            by_difficulty.push((
                difficulty_name(diff),
                chart_stats(
                    &charts,
                    "Standard",
                    &clear_lookup,
                    clear_goal,
                    require_screenshot,
                    &screenshots,
                ),
            ));
        }
        let mut by_characteristic = Vec::new();
        let mut seen = HashSet::new();
        let mut names: Vec<String> = CHARACTERISTIC_ORDER
            .iter()
            .map(|name| (*name).to_string())
            .collect();
        let mut extra: Vec<String> = modes_by_char.keys().cloned().collect();
        extra.sort();
        names.extend(extra);
        for char_name in names {
            if !seen.insert(char_name.clone()) {
                continue;
            }
            let Some(charts) = modes_by_char.get(&char_name) else {
                continue;
            };
            let mut charts: Vec<(String, i32)> = charts.iter().cloned().collect();
            charts.sort();
            let label = {
                let display = characteristic_display(&char_name);
                if display.is_empty() {
                    "Standard".into()
                } else {
                    display
                }
            };
            by_characteristic.push((
                label,
                chart_stats(
                    &charts,
                    &char_name,
                    &clear_lookup,
                    clear_goal,
                    require_screenshot,
                    &screenshots,
                ),
            ));
        }
        ClearGoalReport {
            songs: songs_stats,
            standard_charts: standard_stats,
            full_combo: fc_stats,
            ss_full_combo: ss_stats,
            by_difficulty,
            by_characteristic,
        }
    }

    pub fn clear_activity_by_day(&self) -> BTreeMap<String, i64> {
        let Ok(conn) = self.conn() else {
            return BTreeMap::new();
        };
        let rows: Vec<String> = conn
            .prepare(
                "SELECT MIN(observed_at) FROM (
                    SELECT level_id, characteristic, difficulty, source, observed_at FROM clears_history
                    WHERE level_id NOT LIKE 'custom_level_%'
                    UNION ALL
                    SELECT level_id, characteristic, difficulty, source, observed_at FROM clears_current
                    WHERE level_id NOT LIKE 'custom_level_%'
                 )
                 GROUP BY level_id, characteristic, difficulty, source",
            )
            .ok()
            .and_then(|mut stmt| {
                stmt.query_map([], |row| row.get::<_, String>(0))
                    .ok()
                    .map(|rows| rows.flatten().collect())
            })
            .unwrap_or_default();
        let mut counts = BTreeMap::new();
        for observed in rows {
            if let Some(day) = observed.get(..10) {
                *counts.entry(day.to_string()).or_insert(0) += 1;
            }
        }
        counts
    }

    pub fn kcal_by_day(fitness_db: &Path) -> BTreeMap<String, i64> {
        let Ok(conn) = Connection::open(fitness_db) else {
            return BTreeMap::new();
        };
        let rows: Vec<(String, f64)> = conn
            .prepare(
                "SELECT p.date, SUM(p.value * e.calories_per_unit * COALESCE(t.calories_modifier, 1.0))
                 FROM process p
                 JOIN exercises e ON p._id_exercises = e._id
                 LEFT JOIN types t ON p._id_types = t._id AND t._id_exercises = e._id
                 WHERE LOWER(e.name) = LOWER('Oculus Move')
                   AND e.calories_per_unit > 0
                   AND p.date IS NOT NULL
                 GROUP BY p.date
                 ORDER BY p.date ASC",
            )
            .ok()
            .and_then(|mut stmt| {
                stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                    .ok()
                    .map(|rows| rows.flatten().collect())
            })
            .unwrap_or_default();
        rows.into_iter()
            .filter_map(|(day, kcal)| {
                let rounded = kcal.round() as i64;
                if rounded > 0 {
                    Some((day.chars().take(10).collect(), rounded))
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn official_catalog(&self) -> Vec<(String, String, String)> {
        let Ok(conn) = self.conn() else {
            return Vec::new();
        };
        load_official_songs(&conn)
    }

    pub fn insert_place(
        &self,
        place: &super::places::ParsedPlace,
        screenshot_relpath: &str,
    ) -> rusqlite::Result<i64> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO leaderboard_places (
                level_id, characteristic, difficulty, source, place, score,
                observed_at, screenshot_relpath, parse_mode
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                place.level_id,
                place.characteristic,
                place.difficulty,
                place.source,
                place.place,
                place.score,
                place.observed_at,
                screenshot_relpath,
                place.parse_mode
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }
    pub fn seen_place_names(&self) -> HashSet<String> {
        let Ok(conn) = self.conn() else {
            return HashSet::new();
        };
        conn.prepare("SELECT remote_name FROM place_screenshot_seen")
            .ok()
            .and_then(|mut stmt| {
                stmt.query_map([], |row| row.get::<_, String>(0))
                    .ok()
                    .map(|rows| rows.flatten().collect())
            })
            .unwrap_or_default()
    }

    /// Do not offer this headset screenshot again.
    pub fn mark_place_seen(&self, remote_name: &str, place_id: Option<i64>) {
        if remote_name.is_empty() {
            return;
        }
        if let Ok(conn) = self.conn() {
            let _ = conn.execute(
                "INSERT INTO place_screenshot_seen (remote_name, remote_size, imported_at, place_id)
                 VALUES (?1, 0, ?2, ?3)
                 ON CONFLICT(remote_name) DO UPDATE SET
                    remote_size = excluded.remote_size,
                    imported_at = excluded.imported_at,
                    place_id = excluded.place_id",
                params![remote_name, crate::vscode_actions::editors::iso_now(), place_id],
            );
        }
    }

    fn recent_sync_ids(&self, conn: &Connection) -> HashMap<String, HashSet<i64>> {
        let window = self.new_clear_sync_window.max(1) as usize;
        let rows: Vec<(String, i64)> = conn
            .prepare("SELECT source, _id FROM sync_runs ORDER BY source ASC, _id DESC")
            .ok()
            .and_then(|mut stmt| {
                stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                    .ok()
                    .map(|rows| rows.flatten().collect())
            })
            .unwrap_or_default();
        let mut by_source: HashMap<String, HashSet<i64>> = HashMap::new();
        for (source, id) in rows {
            let bucket = by_source.entry(source).or_default();
            if bucket.len() >= window {
                continue;
            }
            bucket.insert(id);
        }
        by_source
    }
}

pub fn resolve_db_path(config: &Value) -> PathBuf {
    if let Ok(override_path) = std::env::var("HSK_BEAT_SABER_DB") {
        let trimmed = override_path.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    config
        .get("sqlite_beat_saber")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            // Next to the habits database, else in the usual Dropbox folder.
            config
                .get("sqlite_habits")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .map(|habits| Path::new(habits).with_file_name("beat_saber.db"))
                .unwrap_or_else(|| {
                    PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default())
                        .join("Dropbox/Databases/beat_saber.db")
                })
        })
}

/// Create the database when it is missing and add tables of later versions.
pub fn prepare_database(project_root: &Path, path: &Path) -> rusqlite::Result<()> {
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    let conn = Connection::open(path)?;
    let exists = |name: &str| -> rusqlite::Result<bool> {
        conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
            [name],
            |row| row.get::<_, i64>(0),
        )
        .map(|count| count > 0)
    };
    if !exists("songs")? {
        let recover = project_root.join("src/harrix_swiss_knife/apps/beat_saber/recover.sql");
        return match std::fs::read_to_string(recover) {
            Ok(sql) => conn.execute_batch(&sql),
            Err(_) => Ok(()),
        };
    }
    if conn.prepare("SELECT cover_url FROM songs LIMIT 1").is_err() {
        conn.execute(
            "ALTER TABLE songs ADD COLUMN cover_url TEXT NOT NULL DEFAULT ''",
            [],
        )?;
    }
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS leaderboard_places (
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
        );
        CREATE TABLE IF NOT EXISTS place_screenshot_seen (
            remote_name TEXT NOT NULL PRIMARY KEY,
            remote_size INTEGER NOT NULL DEFAULT 0,
            imported_at TEXT NOT NULL,
            place_id INTEGER
        );
        CREATE INDEX IF NOT EXISTS idx_leaderboard_places_chart
            ON leaderboard_places (level_id, characteristic, difficulty, source, observed_at);",
    )?;
    if exists("clears_current")? && exists("clears_history")? {
        // Old syncs stamped every clear with the latest run. "New" badges need the last real change.
        const LAST_RUN: &str = "SELECT h.sync_run_id FROM clears_history AS h
             WHERE h.level_id = clears_current.level_id
               AND h.characteristic = clears_current.characteristic
               AND h.difficulty = clears_current.difficulty
               AND h.source = clears_current.source
             ORDER BY h._id DESC LIMIT 1";
        conn.execute(
            &format!(
                "UPDATE clears_current SET sync_run_id = ({LAST_RUN})
                 WHERE EXISTS ({LAST_RUN}) AND sync_run_id IS NOT ({LAST_RUN})"
            ),
            [],
        )?;
    }
    Ok(())
}

pub fn clear_goal_from_config(config: &Value) -> String {
    let raw = config
        .get("beat_saber_clear_goal")
        .and_then(Value::as_str)
        .unwrap_or("relaxed_expert");
    normalize_goal(raw)
}

pub fn clear_goal_require_screenshot_from_config(config: &Value) -> bool {
    match config.get("beat_saber_clear_goal_require_screenshot") {
        Some(Value::Bool(value)) => *value,
        Some(Value::String(text)) => matches!(
            text.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        ),
        Some(Value::Number(number)) => number.as_i64().is_some_and(|value| value != 0),
        _ => false,
    }
}

pub fn ensure_clear_goal_require_screenshot_setting(project_root: &Path) {
    let path = crate::config::config_file_path(project_root);
    let Ok(config) = harrix_rslib::dev::config_load(&path, false, false) else {
        return;
    };
    if config
        .get("beat_saber_clear_goal_require_screenshot")
        .is_some()
    {
        return;
    }
    let _ = harrix_rslib::dev::config_update_value(
        "beat_saber_clear_goal_require_screenshot",
        serde_json::json!(false),
        &path,
        false,
    );
}

pub fn new_clear_window(config: &Value) -> i64 {
    config
        .get("beat_saber_new_clear_sync_window")
        .and_then(|value| {
            value
                .as_i64()
                .or_else(|| value.as_str().and_then(|text| text.parse().ok()))
        })
        .unwrap_or(3)
        .clamp(1, 30)
}

pub fn goal_label(goal: &str) -> &'static str {
    match normalize_goal(goal).as_str() {
        "ss_full_combo" => "All charts: SS Full Combo",
        "any_clear" => "All charts: any clear",
        _ => "Easy-Hard: SS Full Combo · Expert / Expert+: any clear",
    }
}

pub fn covers_root(db_path: &Path) -> PathBuf {
    db_path.parent().unwrap_or(db_path).join("beat_saber_img")
}

pub fn safe_cover_stem(value: &str) -> String {
    // A run of other characters gives one `_`, so names are the same as in the Python app.
    let mut cleaned = String::new();
    let mut in_run = false;
    for ch in value.trim().chars() {
        let keep = ch.is_alphanumeric() || matches!(ch, '.' | '-' | '_');
        if keep {
            cleaned.push(ch);
        } else if !in_run {
            cleaned.push('_');
        }
        in_run = !keep;
    }
    let trimmed = cleaned.trim_matches(|ch| ch == '.' || ch == '_');
    let stem = if trimmed.is_empty() {
        "unknown"
    } else {
        trimmed
    };
    stem.chars().take(160).collect()
}

pub fn song_cover_path(db_path: &Path, level_id: &str) -> PathBuf {
    covers_root(db_path)
        .join("songs")
        .join(format!("{}.jpg", safe_cover_stem(level_id)))
}

pub fn pack_cover_path(db_path: &Path, pack: &str) -> PathBuf {
    covers_root(db_path)
        .join("packs")
        .join(format!("{}.jpg", safe_cover_stem(pack)))
}

pub fn resolve_pack_cover_with_root(
    db_path: &Path,
    pack: &str,
    song_level_ids: &[String],
    project_root: Option<&Path>,
) -> Option<PathBuf> {
    let pack_path = pack_cover_path(db_path, pack);
    if pack_path.is_file() {
        return Some(pack_path);
    }
    if pack.trim() == UNASSIGNED_SONGS_PACK {
        let logo = project_root
            .map(|root| super::ingest::data_file(root, "beat_saber_logo.jpg"))
            .filter(|path| path.is_file())?;
        return Some(logo);
    }
    song_level_ids.iter().find_map(|level_id| {
        let path = song_cover_path(db_path, level_id);
        path.is_file().then_some(path)
    })
}

pub fn resolve_song_cover(db_path: &Path, level_id: &str) -> Option<PathBuf> {
    let path = song_cover_path(db_path, level_id);
    path.is_file().then_some(path)
}

/// Cached / total official song covers (Python `cached_song_cover_count` + catalog size).
pub fn song_cover_stats(db: &BeatSaberDb) -> (usize, usize) {
    let songs = db.official_catalog();
    let total = songs.len();
    let cached = songs
        .iter()
        .filter(|(level_id, _, _)| song_cover_path(&db.path, level_id).is_file())
        .count();
    (cached, total)
}

pub fn resolve_place_screenshot(db_path: &Path, relpath: &str) -> Option<PathBuf> {
    let rel = relpath.trim();
    if rel.is_empty() {
        return None;
    }
    let path = db_path.parent().unwrap_or(db_path).join(rel);
    path.is_file().then_some(path)
}

pub fn clear_status_kind(
    rank_name: Option<&str>,
    full_combo: bool,
    difficulty: i32,
    goal: &str,
    require_screenshot: bool,
    has_screenshot: bool,
) -> &'static str {
    let Some(rank) = rank_name else {
        return "missing";
    };
    if !clear_meets_goal(difficulty, rank, full_combo, goal) {
        return "short";
    }
    if require_screenshot && !has_screenshot {
        return "short";
    }
    if is_ss_rank(rank) && full_combo {
        "perfect"
    } else {
        "done"
    }
}

/// A played chart with no visible screenshot, when the clear goal requires one.
pub fn needs_screenshot_mark(
    require_screenshot: bool,
    has_clear: bool,
    screenshot_visible: bool,
) -> bool {
    require_screenshot && has_clear && !screenshot_visible
}

/// Song-card source label, with `#place` when a leaderboard place is marked.
pub fn format_card_source(state: Option<&SourceClear>, place: Option<i32>) -> String {
    let text = match state {
        None => "—".into(),
        Some(state) if state.full_combo => format!("{} Full Combo", state.rank_name),
        Some(state) => state.rank_name.clone(),
    };
    append_place_suffix(text, place)
}

/// `#place` when a leaderboard place is marked.
pub fn format_place_mark(place: Option<i32>) -> Option<String> {
    place
        .filter(|value| *value > 0)
        .map(|value| format!("#{value}"))
}

fn append_place_suffix(text: String, place: Option<i32>) -> String {
    match format_place_mark(place) {
        Some(mark) if text == "—" => mark,
        Some(mark) => format!("{text} · {mark}"),
        None => text,
    }
}

pub fn source_summary(state: Option<&SourceClear>) -> String {
    let Some(state) = state else {
        return "—".into();
    };
    let result = if state.full_combo {
        format!("{} Full Combo", state.rank_name)
    } else {
        state.rank_name.clone()
    };
    if state.high_score > 0 {
        format!("{result} · {}", group_digits(i64::from(state.high_score)))
    } else {
        result
    }
}

/// `1234567` as `1,234,567`.
pub fn group_digits(score: i64) -> String {
    let digits = score.to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn load_official_songs(conn: &Connection) -> Vec<(String, String, String)> {
    let mut rows: Vec<(String, String, String)> = conn
        .prepare("SELECT level_id, title, pack FROM songs WHERE is_official = 1")
        .ok()
        .and_then(|mut stmt| {
            stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
                .ok()
                .map(|rows| rows.flatten().collect())
        })
        .unwrap_or_default();
    rows.sort_by(|a, b| {
        pack_sort_key(&a.2)
            .cmp(&pack_sort_key(&b.2))
            .then(a.1.to_lowercase().cmp(&b.1.to_lowercase()))
    });
    rows
}

fn is_hidden_pack(pack: &str) -> bool {
    matches!(pack.trim(), "Official (from saves)" | "Unassigned" | "")
}

fn pack_sort_key(pack: &str) -> (usize, String) {
    let name = pack.trim();
    if name == UNASSIGNED_SONGS_PACK {
        return (PACK_ORDER.len() + 1, String::new());
    }
    PACK_ORDER
        .iter()
        .position(|known| *known == name)
        .map(|index| (index, String::new()))
        .unwrap_or((PACK_ORDER.len(), name.to_lowercase()))
}

fn is_new_for_source(
    source: &str,
    sync_run_id: Option<i64>,
    recent: &HashMap<String, HashSet<i64>>,
) -> bool {
    let Some(id) = sync_run_id else {
        return false;
    };
    recent.get(source).is_some_and(|ids| ids.contains(&id))
}

pub fn difficulty_name(difficulty: i32) -> String {
    DIFFICULTY_NAMES
        .get(difficulty as usize)
        .map(|name| (*name).to_string())
        .unwrap_or_else(|| format!("Diff{difficulty}"))
}

pub fn characteristic_display(characteristic: &str) -> String {
    match characteristic {
        "Standard" => String::new(),
        "OneSaber" => "One Saber".into(),
        "NoArrows" => "No Arrows".into(),
        "90Degree" => "90 Degree".into(),
        "360Degree" => "360 Degree".into(),
        other => other.to_string(),
    }
}

pub fn chart_label(characteristic: &str, difficulty: i32) -> String {
    let diff = difficulty_name(difficulty);
    let mode = characteristic_display(characteristic);
    if mode.is_empty() {
        diff
    } else {
        format!("{mode} {diff}")
    }
}

fn chart_sort_key(characteristic: &str, difficulty: i32) -> (usize, String, i32) {
    let index = CHARACTERISTIC_ORDER
        .iter()
        .position(|name| *name == characteristic)
        .unwrap_or(CHARACTERISTIC_ORDER.len());
    let fallback = if index == CHARACTERISTIC_ORDER.len() {
        characteristic.to_lowercase()
    } else {
        String::new()
    };
    (index, fallback, difficulty)
}

fn is_ss_rank(rank_name: &str) -> bool {
    matches!(rank_name, "SS" | "SSS")
}

fn normalize_goal(goal: &str) -> String {
    let text = goal.trim().to_lowercase().replace('-', "_");
    match text.as_str() {
        "ss_full_combo" | "any_clear" | "relaxed_expert" => text,
        _ => "relaxed_expert".into(),
    }
}

fn clear_meets_goal(difficulty: i32, rank_name: &str, full_combo: bool, goal: &str) -> bool {
    let goal = normalize_goal(goal);
    if goal == "any_clear" {
        return true;
    }
    let needs_ss = if goal == "relaxed_expert" {
        difficulty < 3
    } else {
        true
    };
    if needs_ss {
        is_ss_rank(rank_name) && full_combo
    } else {
        true
    }
}

fn missing_status(
    entries: &[(String, i32, String, Option<i64>)],
    source: &str,
    difficulty: i32,
    goal: &str,
    level_id: &str,
    require_screenshot: bool,
    screenshots: &HashSet<(String, String, i32, String)>,
) -> String {
    let relevant: Vec<&(String, i32, String, Option<i64>)> = if source == "pc" || source == "quest"
    {
        entries.iter().filter(|entry| entry.0 == source).collect()
    } else {
        entries.iter().collect()
    };
    if relevant.is_empty() {
        return "not played".into();
    }
    let met: Vec<&&(String, i32, String, Option<i64>)> = relevant
        .iter()
        .filter(|entry| clear_meets_goal(difficulty, &entry.2, entry.1 != 0, goal))
        .collect();
    if !met.is_empty() && !require_screenshot {
        return "cleared".into();
    }
    if !met.is_empty()
        && met.iter().any(|entry| {
            screenshots.contains(&(
                level_id.to_string(),
                "Standard".into(),
                difficulty,
                entry.0.clone(),
            ))
        })
    {
        return "cleared".into();
    }
    if !met.is_empty() {
        return "goal not met (no screenshot)".into();
    }
    let mut ranks: Vec<String> = relevant
        .iter()
        .map(|entry| format!("{}:{}", entry.0, entry.2))
        .collect();
    ranks.sort();
    ranks.dedup();
    format!("goal not met ({})", ranks.join(", "))
}

#[derive(Clone)]
struct LatestChartPlace {
    place: i32,
    screenshot: Option<PathBuf>,
}

fn latest_leaderboard_places(
    conn: &Connection,
    db_path: &Path,
    pack: &str,
) -> HashMap<(String, String, i32, String), LatestChartPlace> {
    latest_chart_places(
        conn,
        db_path,
        "lp.level_id IN (SELECT level_id FROM songs WHERE pack = ?1)",
        pack,
    )
}

fn latest_chart_places_for_level(
    conn: &Connection,
    db_path: &Path,
    level_id: &str,
) -> HashMap<(String, String, i32, String), LatestChartPlace> {
    latest_chart_places(conn, db_path, "lp.level_id = ?1", level_id)
}

fn latest_chart_places(
    conn: &Connection,
    db_path: &Path,
    filter: &str,
    value: &str,
) -> HashMap<(String, String, i32, String), LatestChartPlace> {
    let sql = format!(
        "WITH ranked AS (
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
                WHERE {filter}
            )
            SELECT level_id, characteristic, difficulty, source, place, screenshot_relpath
            FROM ranked
            WHERE latest_rank = 1 AND place > 0"
    );
    let rows: Vec<(String, String, i32, String, i32, String)> = conn
        .prepare(&sql)
        .ok()
        .and_then(|mut stmt| {
            stmt.query_map([value], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            })
            .ok()
            .map(|rows| rows.flatten().collect())
        })
        .unwrap_or_default();
    rows.into_iter()
        .map(
            |(level_id, characteristic, difficulty, source, place, screenshot_relpath)| {
                (
                    (level_id, characteristic, difficulty, source),
                    LatestChartPlace {
                        place,
                        screenshot: resolve_place_screenshot(db_path, &screenshot_relpath),
                    },
                )
            },
        )
        .collect()
}

fn screenshot_chart_keys(
    conn: &Connection,
    db_path: &Path,
) -> HashSet<(String, String, i32, String)> {
    let rows: Vec<(String, String, i32, String, String)> = conn
        .prepare(
            "SELECT level_id, characteristic, difficulty, source, screenshot_relpath
             FROM leaderboard_places
             WHERE TRIM(screenshot_relpath) != ''",
        )
        .ok()
        .and_then(|mut stmt| {
            stmt.query_map([], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            })
            .ok()
            .map(|rows| rows.flatten().collect())
        })
        .unwrap_or_default();
    let mut found = HashSet::new();
    let mut exists_by_path: HashMap<String, bool> = HashMap::new();
    for (level_id, characteristic, difficulty, source, relpath) in rows {
        let exists = *exists_by_path
            .entry(relpath.clone())
            .or_insert_with(|| resolve_place_screenshot(db_path, &relpath).is_some());
        if exists {
            found.insert((level_id, characteristic, difficulty, source));
        }
    }
    found
}

fn chart_meets_goal(
    lookup: &HashMap<(String, String, i32, String), (String, bool)>,
    level_id: &str,
    characteristic: &str,
    difficulty: i32,
    source: &str,
    goal: &str,
    require_screenshot: bool,
    screenshots: &HashSet<(String, String, i32, String)>,
) -> bool {
    let Some((rank, fc)) = lookup.get(&(
        level_id.to_string(),
        characteristic.to_string(),
        difficulty,
        source.to_string(),
    )) else {
        return false;
    };
    if !clear_meets_goal(difficulty, rank, *fc, goal) {
        return false;
    }
    !require_screenshot
        || screenshots.contains(&(
            level_id.to_string(),
            characteristic.to_string(),
            difficulty,
            source.to_string(),
        ))
}

fn compare_verdict(pc: Option<(&str, i32, i32)>, quest: Option<(&str, i32, i32)>) -> String {
    match (pc, quest) {
        (None, None) => "missing".into(),
        (None, Some(_)) => "Quest only".into(),
        (Some(_), None) => "PC only".into(),
        (Some(pc), Some(quest)) => {
            if pc.2 == quest.2 && pc.1 == quest.1 {
                "equal".into()
            } else if pc.2 > quest.2 || (pc.2 == quest.2 && pc.1 > quest.1) {
                "PC better".into()
            } else if quest.2 > pc.2 || (quest.2 == pc.2 && quest.1 > pc.1) {
                "Quest better".into()
            } else {
                "different".into()
            }
        }
    }
}

pub fn format_observed_at(value: &str) -> String {
    let text = value.trim();
    if text.len() >= 16 && text.as_bytes().get(4) == Some(&b'-') {
        let year = &text[0..4];
        let month = &text[5..7];
        let day = &text[8..10];
        let time = &text[11..16];
        return format!("{day}.{month}.{year} {time}");
    }
    if text.is_empty() {
        "—".into()
    } else {
        text.to_string()
    }
}

fn chart_stats(
    charts: &[(String, i32)],
    characteristic: &str,
    lookup: &HashMap<(String, String, i32, String), (String, bool)>,
    goal: &str,
    require_screenshot: bool,
    screenshots: &HashSet<(String, String, i32, String)>,
) -> [SourceStat; 3] {
    let total = charts.len() as i64;
    let mut out = [SourceStat { done: 0, total }; 3];
    for (index, source) in ["pc", "quest"].iter().enumerate() {
        let done = charts
            .iter()
            .filter(|(level_id, difficulty)| {
                chart_meets_goal(
                    lookup,
                    level_id,
                    characteristic,
                    *difficulty,
                    source,
                    goal,
                    require_screenshot,
                    screenshots,
                )
            })
            .count() as i64;
        out[index] = SourceStat { done, total };
    }
    out[2] = SourceStat {
        done: out[0].done + out[1].done,
        total: out[0].total + out[1].total,
    };
    out
}

fn flag_stats(
    charts: &[(String, i32)],
    characteristic: &str,
    lookup: &HashMap<(String, String, i32, String), (String, bool)>,
    predicate: impl Fn(&str, bool) -> bool,
) -> [SourceStat; 3] {
    let total = charts.len() as i64;
    let mut out = [SourceStat { done: 0, total }; 3];
    for (index, source) in ["pc", "quest"].iter().enumerate() {
        let done = charts
            .iter()
            .filter(|(level_id, difficulty)| {
                lookup
                    .get(&(
                        level_id.clone(),
                        characteristic.to_string(),
                        *difficulty,
                        (*source).into(),
                    ))
                    .is_some_and(|(rank, fc)| predicate(rank, *fc))
            })
            .count() as i64;
        out[index] = SourceStat { done, total };
    }
    out[2] = SourceStat {
        done: out[0].done + out[1].done,
        total: out[0].total + out[1].total,
    };
    out
}

fn song_stats(
    level_ids: &[String],
    lookup: &HashMap<(String, String, i32, String), (String, bool)>,
    goal: &str,
    require_screenshot: bool,
    screenshots: &HashSet<(String, String, i32, String)>,
) -> [SourceStat; 3] {
    let total = level_ids.len() as i64;
    let mut out = [SourceStat { done: 0, total }; 3];
    for (index, source) in ["pc", "quest"].iter().enumerate() {
        let done = level_ids
            .iter()
            .filter(|level_id| {
                STANDARD_DIFFICULTIES.iter().all(|difficulty| {
                    chart_meets_goal(
                        lookup,
                        level_id,
                        "Standard",
                        *difficulty,
                        source,
                        goal,
                        require_screenshot,
                        screenshots,
                    )
                })
            })
            .count() as i64;
        out[index] = SourceStat { done, total };
    }
    out[2] = SourceStat {
        done: out[0].done + out[1].done,
        total: out[0].total + out[1].total,
    };
    out
}

#[cfg(test)]
mod tests {
    use super::{
        clear_status_kind, format_card_source, format_place_mark, group_digits,
        needs_screenshot_mark, prepare_database, safe_cover_stem, SourceClear,
    };

    #[test]
    fn a_run_of_signs_gives_one_underscore() {
        assert_eq!(safe_cover_stem("Panic! At The Disco"), "Panic_At_The_Disco");
        assert_eq!(safe_cover_stem(" *** "), "unknown");
        assert_eq!(group_digits(1_234_567), "1,234,567");
    }

    #[test]
    fn card_source_appends_marked_place() {
        let clear = SourceClear {
            rank_name: "SS".into(),
            full_combo: true,
            high_score: 500_000,
            is_new: false,
            has_screenshot: true,
        };
        assert_eq!(
            format_card_source(Some(&clear), Some(370)),
            "SS Full Combo · #370"
        );
        assert_eq!(format_card_source(Some(&clear), None), "SS Full Combo");
        assert_eq!(format_card_source(None, Some(12)), "#12");
        assert_eq!(format_card_source(None, None), "—");
        assert_eq!(format_place_mark(Some(12)).as_deref(), Some("#12"));
        assert_eq!(format_place_mark(Some(0)), None);
        assert_eq!(format_place_mark(None), None);
    }

    #[test]
    fn an_old_database_gets_new_tables_and_right_sync_runs() {
        let path = std::env::temp_dir().join(format!("hsk-bs-schema-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(
            "CREATE TABLE songs (level_id TEXT);
             CREATE TABLE clears_current (level_id, characteristic, difficulty, source, sync_run_id);
             CREATE TABLE clears_history (_id INTEGER PRIMARY KEY, level_id, characteristic, difficulty, source, sync_run_id);
             INSERT INTO clears_current VALUES ('A', 'Standard', 1, 'pc', 9);
             INSERT INTO clears_history VALUES (1, 'A', 'Standard', 1, 'pc', 2), (2, 'A', 'Standard', 1, 'pc', 5);",
        )
        .unwrap();
        prepare_database(std::path::Path::new("."), &path).unwrap();
        let run: i64 = conn
            .query_row("SELECT sync_run_id FROM clears_current", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(run, 5);
        conn.execute_batch(
            "SELECT cover_url FROM songs; SELECT parse_mode FROM leaderboard_places; SELECT remote_name FROM place_screenshot_seen;",
        )
        .unwrap();
        drop(conn);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn screenshot_requirement_keeps_a_clear_short() {
        assert_eq!(
            clear_status_kind(Some("SS"), true, 4, "any_clear", false, false),
            "perfect"
        );
        assert_eq!(
            clear_status_kind(Some("SS"), true, 4, "any_clear", true, false),
            "short"
        );
        assert_eq!(
            clear_status_kind(Some("SS"), true, 4, "any_clear", true, true),
            "perfect"
        );
    }

    #[test]
    fn screenshot_mark_follows_a_clear_without_an_image() {
        assert!(needs_screenshot_mark(true, true, false));
        assert!(!needs_screenshot_mark(true, true, true));
        assert!(!needs_screenshot_mark(true, false, false));
        assert!(!needs_screenshot_mark(false, true, false));
    }
}
