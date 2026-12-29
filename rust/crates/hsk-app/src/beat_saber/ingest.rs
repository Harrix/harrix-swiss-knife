//! Beat Saber save ingest and catalog seed — Python `beat_saber_saves/ingest.py`.

use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use rusqlite::{params, Connection, OptionalExtension as _};
use serde_json::Value;

use crate::android::adb::adb_pull;
use crate::android::backup::beat_saber_backup_root;
use crate::android::saves::{load_level_clears, local_stamp, quest_remote_files_dir, LevelClear};
use crate::vscode_actions::editors::{iso_from_time, iso_now};

const STANDARD_DIFFICULTIES: [i32; 5] = [0, 1, 2, 3, 4];
const CUSTOM_LEVEL_PREFIX: &str = "custom_level_";
const PLAYER_DATA: &str = "PlayerData.dat";
const UNASSIGNED_SONGS_PACK: &str = "Unassigned songs";

/// Outcome of one ingest or seed operation.
#[derive(Clone, Debug, Default)]
pub struct IngestResult {
    pub ok: bool,
    pub message: String,
    pub lines: Vec<String>,
}

impl IngestResult {
    fn fail(message: impl Into<String>) -> Self {
        Self {
            ok: false,
            message: message.into(),
            lines: Vec::new(),
        }
    }

    fn done(message: impl Into<String>) -> Self {
        Self {
            ok: true,
            message: message.into(),
            lines: Vec::new(),
        }
    }
}

/// One song of the bundled catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogSong {
    pub level_id: String,
    pub title: String,
    pub pack: String,
}

/// What to store with one sync: where the clears come from and when.
pub struct SyncInfo<'a> {
    pub source: &'a str,
    pub note: String,
    pub backup_path: Option<String>,
    pub observed_at: Option<String>,
}

pub fn data_file(project_root: &Path, name: &str) -> PathBuf {
    project_root
        .join("src/harrix_swiss_knife/beat_saber_saves/data")
        .join(name)
}

/// Official songs of the bundled catalog.
pub fn load_official_songs(project_root: &Path) -> Vec<CatalogSong> {
    let Ok(raw) = fs::read_to_string(data_file(project_root, "official_songs.json")) else {
        return Vec::new();
    };
    let Ok(Value::Array(items)) = serde_json::from_str::<Value>(&raw) else {
        return Vec::new();
    };
    let text = |item: &Value, key: &str| {
        item.get(key)
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string()
    };
    items
        .iter()
        .filter_map(|item| {
            let level_id = text(item, "level_id");
            if level_id.is_empty() || level_id.starts_with(CUSTOM_LEVEL_PREFIX) {
                return None;
            }
            let title = text(item, "title");
            Some(CatalogSong {
                title: if title.is_empty() {
                    level_id.clone()
                } else {
                    title
                },
                pack: text(item, "pack"),
                level_id,
            })
        })
        .collect()
}

/// Upsert official songs and their Standard Easy — Expert+ modes.
pub fn seed_official_catalog(project_root: &Path, db_path: &Path) -> IngestResult {
    let songs = load_official_songs(project_root);
    if songs.is_empty() {
        return IngestResult::fail("Official catalog is empty.");
    }
    match seed_songs(db_path, &songs) {
        Ok((modes, merged)) => IngestResult::done(format!(
            "Catalog: {} songs, {modes} Standard modes ensured, {merged} duplicates merged.",
            songs.len()
        )),
        Err(err) => IngestResult::fail(format!("Could not update song catalog: {err}")),
    }
}

fn seed_songs(db_path: &Path, songs: &[CatalogSong]) -> rusqlite::Result<(usize, usize)> {
    let mut conn = Connection::open(db_path)?;
    let tx = conn.transaction()?;
    let merged = reconcile_official_songs(&tx, songs)?;
    let mut modes = 0;
    for song in songs {
        tx.execute(
            "INSERT INTO songs (level_id, title, pack, is_official) VALUES (?1, ?2, ?3, 1)
             ON CONFLICT(level_id) DO UPDATE SET
                title = excluded.title, pack = excluded.pack, is_official = 1",
            params![song.level_id, song.title, song.pack],
        )?;
        modes += ensure_standard_modes(&tx, &song.level_id)?;
    }
    tx.commit()?;
    Ok((modes, merged))
}

/// Parse `PlayerData.dat` and store its clears for one source (`pc`, `quest` or `zip`).
pub fn ingest_player_data(
    project_root: &Path,
    db_path: &Path,
    player_path: &Path,
    info: &SyncInfo,
    seed_catalog: bool,
) -> IngestResult {
    if seed_catalog {
        let _ = seed_official_catalog(project_root, db_path);
    }
    let (clears, error) = load_level_clears(player_path);
    if !error.is_empty() {
        return IngestResult::fail(error);
    }
    match store_clears(project_root, db_path, &clears, info) {
        Ok((inserted, updated)) => IngestResult::done(format!(
            "Ingested {} clears from `{}` (+{inserted} / ~{updated}, history {}).",
            clears.len(),
            info.source,
            inserted + updated
        )),
        Err(err) => IngestResult::fail(format!("Could not save clears: {err}")),
    }
}

/// Write one sync in one transaction. Returns inserted and updated charts.
fn store_clears(
    project_root: &Path,
    db_path: &Path,
    clears: &[LevelClear],
    info: &SyncInfo,
) -> rusqlite::Result<(usize, usize)> {
    let observed = info.observed_at.clone().unwrap_or_else(iso_now);
    let catalog = load_official_songs(project_root);
    let mut conn = Connection::open(db_path)?;
    let tx = conn.transaction()?;
    tx.execute(
        "INSERT INTO sync_runs (source, observed_at, backup_path, note) VALUES (?1, ?2, ?3, ?4)",
        params![info.source, observed, info.backup_path, info.note],
    )?;
    let sync_run_id = tx.last_insert_rowid();
    let mut inserted = 0;
    let mut updated = 0;
    for clear in clears {
        let mut canonical_id = clear.level_id.clone();
        if clear.level_id.starts_with(CUSTOM_LEVEL_PREFIX) {
            upsert_song(&tx, &clear.level_id, &clear.display_name, "Custom", 0)?;
        } else {
            let known = super::catalog_sync::match_catalog_song(
                &catalog,
                &clear.level_id,
                &clear.display_name,
                "",
            );
            let level_id = known.map_or(clear.level_id.as_str(), |song| song.level_id.as_str());
            let title = known.map_or(clear.display_name.as_str(), |song| song.title.as_str());
            let pack = known
                .map(|song| song.pack.as_str())
                .filter(|pack| !pack.is_empty())
                .unwrap_or(UNASSIGNED_SONGS_PACK);
            upsert_song(&tx, level_id, title, pack, 1)?;
            ensure_standard_modes(&tx, level_id)?;
            canonical_id = level_id.to_string();
        }
        let previous: Option<(i32, bool, i32, i32)> = tx
            .query_row(
                "SELECT max_rank, full_combo, high_score, play_count FROM clears_current
                 WHERE level_id = ?1 AND characteristic = ?2 AND difficulty = ?3 AND source = ?4",
                params![
                    canonical_id,
                    clear.characteristic,
                    clear.difficulty,
                    info.source
                ],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()?;
        let now = (
            clear.max_rank,
            clear.full_combo,
            clear.high_score,
            clear.play_count,
        );
        // An unchanged clear keeps its sync run, so the "new" badge marks real changes only.
        if previous == Some(now) {
            continue;
        }
        for (table, tail) in [
            ("clears_history", ""),
            (
                "clears_current",
                " ON CONFLICT(level_id, characteristic, difficulty, source) DO UPDATE SET
                    max_rank = excluded.max_rank,
                    rank_name = excluded.rank_name,
                    full_combo = excluded.full_combo,
                    high_score = excluded.high_score,
                    play_count = excluded.play_count,
                    observed_at = excluded.observed_at,
                    sync_run_id = excluded.sync_run_id",
            ),
        ] {
            tx.execute(
                &format!(
                    "INSERT INTO {table} (
                        level_id, characteristic, difficulty, source,
                        max_rank, rank_name, full_combo, high_score, play_count,
                        observed_at, sync_run_id
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11){tail}"
                ),
                params![
                    canonical_id,
                    clear.characteristic,
                    clear.difficulty,
                    info.source,
                    clear.max_rank,
                    clear.rank_name,
                    clear.full_combo,
                    clear.high_score,
                    clear.play_count,
                    observed,
                    sync_run_id
                ],
            )?;
        }
        if previous.is_none() {
            inserted += 1;
        } else {
            updated += 1;
        }
    }
    tx.commit()?;
    Ok((inserted, updated))
}

/// Ingest every `beat-saber-*.zip` of a folder, oldest first.
pub fn ingest_backup_folder(
    project_root: &Path,
    db_path: &Path,
    folder: &Path,
    seed_catalog: bool,
) -> IngestResult {
    if !folder.is_dir() {
        return IngestResult::fail(format!("Backup folder not found: `{}`", folder.display()));
    }
    let mut zips: Vec<PathBuf> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            let name = file_name(path).to_lowercase();
            name.starts_with("beat-saber-") && name.ends_with(".zip")
        })
        .collect();
    zips.sort_by_key(|path| fs::metadata(path).and_then(|meta| meta.modified()).ok());
    if zips.is_empty() {
        return IngestResult::fail(format!("No beat-saber-*.zip in `{}`", folder.display()));
    }
    if seed_catalog {
        let _ = seed_official_catalog(project_root, db_path);
    }
    let mut total = IngestResult::done(format!("Imported {} backup ZIP(s).", zips.len()));
    for zip in &zips {
        let one = ingest_backup_zip(project_root, db_path, zip, None, false);
        total
            .lines
            .push(format!("{}: {}", file_name(zip), one.message));
        total.ok &= one.ok;
    }
    total
}

/// Ingest `PlayerData.dat` from one backup ZIP.
pub fn ingest_backup_zip(
    project_root: &Path,
    db_path: &Path,
    zip_path: &Path,
    source_override: Option<&str>,
    seed_catalog: bool,
) -> IngestResult {
    if !zip_path.is_file() {
        return IngestResult::fail(format!("ZIP not found: `{}`", zip_path.display()));
    }
    let (payload, manifest_source) = match read_backup(zip_path) {
        Ok(found) => found,
        Err(err) => return IngestResult::fail(format!("Could not read ZIP: {err}")),
    };
    let Some(payload) = payload else {
        return IngestResult::fail(format!("No PlayerData.dat in `{}`", file_name(zip_path)));
    };
    let source = source_override
        .map(str::to_string)
        .or(manifest_source)
        .unwrap_or_else(|| "zip".into());
    let folder = temp_folder("ingest");
    let player = folder.join(PLAYER_DATA);
    if let Err(err) = fs::create_dir_all(&folder).and_then(|()| fs::write(&player, payload)) {
        return IngestResult::fail(format!("Could not read ZIP: {err}"));
    }
    let observed = fs::metadata(zip_path)
        .and_then(|meta| meta.modified())
        .map(iso_from_time)
        .unwrap_or_else(|_| iso_now());
    let result = ingest_player_data(
        project_root,
        db_path,
        &player,
        &SyncInfo {
            source: &source,
            note: format!("from {}", file_name(zip_path)),
            backup_path: Some(zip_path.display().to_string()),
            observed_at: Some(observed),
        },
        seed_catalog,
    );
    let _ = fs::remove_dir_all(&folder);
    result
}

/// `PlayerData.dat` bytes and the source from `manifest.json`.
fn read_backup(zip_path: &Path) -> Result<(Option<Vec<u8>>, Option<String>), String> {
    let file = fs::File::open(zip_path).map_err(|err| err.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|err| err.to_string())?;
    let names: Vec<String> = archive
        .file_names()
        .flatten()
        .map(|name| name.into_owned())
        .collect();
    let source = read_member(&mut archive, "manifest.json")
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|manifest| Some(manifest.get("source")?.as_str()?.trim().to_lowercase()))
        .filter(|source| matches!(source.as_str(), "pc" | "quest" | "zip"));
    let member = ["saves/PlayerData.dat", PLAYER_DATA, "./PlayerData.dat"]
        .into_iter()
        .find(|name| names.iter().any(|item| item == name))
        .map(str::to_string)
        .or_else(|| {
            names
                .iter()
                .find(|name| name.rsplit(['/', '\\']).next() == Some(PLAYER_DATA))
                .cloned()
        });
    let payload = match member {
        Some(member) => Some(read_member(&mut archive, &member)?),
        None => None,
    };
    Ok((payload, source))
}

fn read_member(archive: &mut zip::ZipArchive<fs::File>, name: &str) -> Result<Vec<u8>, String> {
    let mut entry = archive.by_name(name).map_err(|err| err.to_string())?;
    let mut bytes = Vec::new();
    entry
        .read_to_end(&mut bytes)
        .map_err(|err| err.to_string())?;
    Ok(bytes)
}

/// Pull `PlayerData.dat` from the headset and store its clears.
///
/// An `Err` is the adb output of a failed pull.
pub fn sync_quest(
    project_root: &Path,
    db_path: &Path,
    adb: &Path,
    serial: &str,
) -> Result<IngestResult, String> {
    let folder = temp_folder("sync");
    fs::create_dir_all(&folder).map_err(|err| err.to_string())?;
    let local = folder.join(PLAYER_DATA);
    let remote = format!("{}/{PLAYER_DATA}", quest_remote_files_dir());
    let pulled = adb_pull(adb, serial, &remote, &local);
    let result = if pulled.ok && local.is_file() {
        Ok(ingest_player_data(
            project_root,
            db_path,
            &local,
            &SyncInfo {
                source: "quest",
                note: format!("sync from Quest {serial}"),
                backup_path: None,
                observed_at: None,
            },
            true,
        ))
    } else {
        Err(pulled.text())
    };
    let _ = fs::remove_dir_all(&folder);
    result
}

/// Copy the tracker database into the backup folder. Returns the copy.
pub fn backup_database(project_root: &Path, db_path: &Path) -> Result<PathBuf, String> {
    let folder = beat_saber_backup_root(project_root)
        .join("db")
        .join(format!("beat-saber-db-{}", local_stamp()));
    fs::create_dir_all(&folder).map_err(|err| err.to_string())?;
    let dest = folder.join("beat_saber.db");
    fs::copy(db_path, &dest).map_err(|err| err.to_string())?;
    Ok(dest)
}

fn upsert_song(
    conn: &Connection,
    level_id: &str,
    title: &str,
    pack: &str,
    is_official: i32,
) -> rusqlite::Result<()> {
    let existing: Option<(String, String, i32)> = conn
        .query_row(
            "SELECT title, pack, is_official FROM songs WHERE level_id = ?1",
            [level_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    let Some((old_title, old_pack, old_official)) = existing else {
        conn.execute(
            "INSERT INTO songs (level_id, title, pack, is_official) VALUES (?1, ?2, ?3, ?4)",
            params![level_id, title, pack, is_official],
        )?;
        return Ok(());
    };
    // A song from the seeded catalog keeps its title and pack.
    let weak = matches!(
        old_pack.as_str(),
        "" | "Official (from saves)" | "Unassigned" | "Unassigned songs"
    );
    let keep = old_official != 0 && !weak;
    let (new_title, new_pack) = if keep {
        (old_title.as_str(), old_pack.as_str())
    } else {
        (title, pack)
    };
    let new_official = old_official.max(is_official);
    if (new_title, new_pack, new_official) == (old_title.as_str(), old_pack.as_str(), old_official)
    {
        return Ok(());
    }
    conn.execute(
        "UPDATE songs SET title = ?1, pack = ?2, is_official = ?3 WHERE level_id = ?4",
        params![new_title, new_pack, new_official, level_id],
    )?;
    Ok(())
}

fn reconcile_official_songs(conn: &Connection, songs: &[CatalogSong]) -> rusqlite::Result<usize> {
    let mut stmt = conn.prepare("SELECT level_id, title, pack FROM songs WHERE is_official = 1")?;
    let rows: Vec<(String, String, String)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .flatten()
        .collect();
    drop(stmt);
    let mut merged = 0;
    for (level_id, title, pack) in rows {
        let by_id = songs.iter().find(|song| {
            song.level_id == level_id || song.level_id.eq_ignore_ascii_case(&level_id)
        });
        let by_meta = super::catalog_sync::match_catalog_song(songs, &level_id, &title, &pack);
        let matched = match (by_id, by_meta) {
            (Some(id_song), Some(meta_song)) if id_song.level_id != meta_song.level_id => {
                Some(meta_song)
            }
            (Some(id_song), _) => Some(id_song),
            (None, meta_song) => meta_song,
        };
        match matched {
            Some(song) if song.level_id != level_id => {
                merge_song_into(conn, &level_id, &song.level_id)?;
                merged += 1;
            }
            Some(_) => {}
            None if pack != UNASSIGNED_SONGS_PACK => {
                conn.execute(
                    "UPDATE songs SET pack = ?1 WHERE level_id = ?2",
                    params![UNASSIGNED_SONGS_PACK, level_id],
                )?;
            }
            None => {}
        }
    }
    Ok(merged)
}

fn merge_song_into(conn: &Connection, source_id: &str, target_id: &str) -> rusqlite::Result<()> {
    if source_id == target_id {
        return Ok(());
    }
    let target_exists: Option<i64> = conn
        .query_row(
            "SELECT 1 FROM songs WHERE level_id = ?1",
            [target_id],
            |row| row.get(0),
        )
        .optional()?;
    if target_exists.is_none() {
        conn.execute(
            "UPDATE songs SET level_id = ?1 WHERE level_id = ?2",
            params![target_id, source_id],
        )?;
        for table in [
            "song_modes",
            "clears_current",
            "clears_history",
            "leaderboard_places",
        ] {
            conn.execute(
                &format!("UPDATE {table} SET level_id = ?1 WHERE level_id = ?2"),
                params![target_id, source_id],
            )?;
        }
        return Ok(());
    }
    let mut stmt = conn.prepare(
        "SELECT characteristic, difficulty, source, max_rank, rank_name, full_combo, high_score, play_count, observed_at, sync_run_id
         FROM clears_current WHERE level_id = ?1",
    )?;
    let clears: Vec<(
        String,
        i32,
        String,
        i32,
        String,
        bool,
        i32,
        i32,
        String,
        Option<i64>,
    )> = stmt
        .query_map([source_id], |row| {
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
            ))
        })?
        .flatten()
        .collect();
    drop(stmt);
    for (
        characteristic,
        difficulty,
        source,
        max_rank,
        rank_name,
        full_combo,
        high_score,
        play_count,
        observed_at,
        sync_run_id,
    ) in clears
    {
        let existing: Option<(i32, bool, i32, i32)> = conn
            .query_row(
                "SELECT max_rank, full_combo, high_score, play_count FROM clears_current
                 WHERE level_id = ?1 AND characteristic = ?2 AND difficulty = ?3 AND source = ?4",
                params![target_id, characteristic, difficulty, source],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()?;
        if existing.is_none() {
            conn.execute(
                "UPDATE clears_current SET level_id = ?1
                 WHERE level_id = ?2 AND characteristic = ?3 AND difficulty = ?4 AND source = ?5",
                params![target_id, source_id, characteristic, difficulty, source],
            )?;
            continue;
        }
        if let Some(current) = existing {
            if clear_is_better((max_rank, full_combo, high_score, play_count), current) {
                conn.execute(
                    "UPDATE clears_current
                     SET max_rank = ?1, rank_name = ?2, full_combo = ?3, high_score = ?4, play_count = ?5, observed_at = ?6, sync_run_id = ?7
                     WHERE level_id = ?8 AND characteristic = ?9 AND difficulty = ?10 AND source = ?11",
                    params![
                        max_rank,
                        rank_name,
                        full_combo,
                        high_score,
                        play_count,
                        observed_at,
                        sync_run_id,
                        target_id,
                        characteristic,
                        difficulty,
                        source
                    ],
                )?;
            }
        }
        conn.execute(
            "DELETE FROM clears_current WHERE level_id = ?1 AND characteristic = ?2 AND difficulty = ?3 AND source = ?4",
            params![source_id, characteristic, difficulty, source],
        )?;
    }
    conn.execute(
        "UPDATE clears_history SET level_id = ?1 WHERE level_id = ?2",
        params![target_id, source_id],
    )?;
    conn.execute(
        "UPDATE leaderboard_places SET level_id = ?1 WHERE level_id = ?2",
        params![target_id, source_id],
    )?;
    let mut mode_stmt =
        conn.prepare("SELECT characteristic, difficulty FROM song_modes WHERE level_id = ?1")?;
    let modes: Vec<(String, i32)> = mode_stmt
        .query_map([source_id], |row| Ok((row.get(0)?, row.get(1)?)))?
        .flatten()
        .collect();
    drop(mode_stmt);
    for (characteristic, difficulty) in modes {
        conn.execute(
            "INSERT OR IGNORE INTO song_modes (level_id, characteristic, difficulty) VALUES (?1, ?2, ?3)",
            params![target_id, characteristic, difficulty],
        )?;
    }
    conn.execute("DELETE FROM song_modes WHERE level_id = ?1", [source_id])?;
    conn.execute("DELETE FROM songs WHERE level_id = ?1", [source_id])?;
    Ok(())
}

fn clear_is_better(candidate: (i32, bool, i32, i32), current: (i32, bool, i32, i32)) -> bool {
    if candidate.0 != current.0 {
        return candidate.0 > current.0;
    }
    if candidate.1 != current.1 {
        return candidate.1;
    }
    if candidate.2 != current.2 {
        return candidate.2 > current.2;
    }
    candidate.3 > current.3
}

fn ensure_standard_modes(conn: &Connection, level_id: &str) -> rusqlite::Result<usize> {
    let mut count = 0;
    for difficulty in STANDARD_DIFFICULTIES {
        count += conn.execute(
            "INSERT OR IGNORE INTO song_modes (level_id, characteristic, difficulty)
             VALUES (?1, 'Standard', ?2)",
            params![level_id, difficulty],
        )?;
    }
    Ok(count)
}

pub fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn temp_folder(kind: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |span| span.as_nanos());
    std::env::temp_dir().join(format!("hsk-bs-{kind}-{stamp}"))
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;

    use super::*;

    struct Sandbox {
        root: PathBuf,
        db: PathBuf,
    }

    impl Sandbox {
        fn new(name: &str) -> Self {
            let root = temp_folder(name);
            let data = root.join("src/harrix_swiss_knife/beat_saber_saves/data");
            fs::create_dir_all(&data).unwrap();
            fs::write(
                data.join("official_songs.json"),
                r#"[{"level_id":"BeatSaber","title":"Beat Saber","pack":"Original Soundtrack 1"}]"#,
            )
            .unwrap();
            let db = root.join("beat_saber.db");
            let conn = Connection::open(&db).unwrap();
            conn.execute_batch(include_str!(
                "../../../../../src/harrix_swiss_knife/apps/beat_saber/recover.sql"
            ))
            .unwrap();
            Self { root, db }
        }

        fn player(&self, score: i32) -> String {
            format!(
                r#"{{"localPlayers":[{{"levelsStatsData":[
                    {{"levelId":"BeatSaber","difficulty":3,"beatmapCharacteristicName":"Standard",
                      "highScore":{score},"maxRank":6,"fullCombo":true,"validScore":true,"playCount":4}},
                    {{"levelId":"NewSongName","difficulty":1,"beatmapCharacteristicName":"OneSaber",
                      "highScore":10,"maxRank":2,"fullCombo":false,"validScore":true,"playCount":1}},
                    {{"levelId":"custom_level_0123456789AB","difficulty":4,
                      "highScore":5,"maxRank":1,"fullCombo":false,"validScore":true,"playCount":1}}
                ]}}]}}"#
            )
        }

        fn zip(&self, name: &str, manifest: Option<&str>) -> PathBuf {
            let path = self.root.join(name);
            let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
            let options = zip::write::SimpleFileOptions::default();
            zip.start_file("saves/PlayerData.dat", options).unwrap();
            zip.write_all(self.player(900).as_bytes()).unwrap();
            if let Some(manifest) = manifest {
                zip.start_file("manifest.json", options).unwrap();
                zip.write_all(manifest.as_bytes()).unwrap();
            }
            zip.finish().unwrap();
            path
        }

        fn text(&self, sql: &str) -> String {
            Connection::open(&self.db)
                .unwrap()
                .query_row(sql, [], |row| row.get(0))
                .unwrap()
        }

        fn count(&self, sql: &str) -> i64 {
            Connection::open(&self.db)
                .unwrap()
                .query_row(sql, [], |row| row.get(0))
                .unwrap()
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn info(source: &str) -> SyncInfo<'_> {
        SyncInfo {
            source,
            note: "test".into(),
            backup_path: None,
            observed_at: None,
        }
    }

    #[test]
    fn a_sync_stores_changes_only_and_iso_dates() {
        let sandbox = Sandbox::new("changes");
        let player = sandbox.root.join(PLAYER_DATA);
        fs::write(&player, sandbox.player(900)).unwrap();
        let first = ingest_player_data(&sandbox.root, &sandbox.db, &player, &info("pc"), true);
        assert_eq!(
            first.message,
            "Ingested 3 clears from `pc` (+3 / ~0, history 3)."
        );
        fs::write(&player, sandbox.player(950)).unwrap();
        let second = ingest_player_data(&sandbox.root, &sandbox.db, &player, &info("pc"), true);
        assert_eq!(
            second.message,
            "Ingested 3 clears from `pc` (+0 / ~1, history 1)."
        );
        let observed = sandbox.text("SELECT observed_at FROM clears_history ORDER BY _id LIMIT 1");
        assert_eq!(observed.as_bytes()[10], b'T');
        assert_eq!(observed.len(), "2026-01-01T00:00:00+03:00".len());
    }

    #[test]
    fn songs_outside_the_catalog_get_readable_names() {
        let sandbox = Sandbox::new("names");
        let player = sandbox.root.join(PLAYER_DATA);
        fs::write(&player, sandbox.player(900)).unwrap();
        let _ = ingest_player_data(&sandbox.root, &sandbox.db, &player, &info("pc"), true);
        assert_eq!(
            sandbox.text("SELECT title || '|' || pack FROM songs WHERE level_id = 'NewSongName'"),
            "New Song Name|Unassigned songs"
        );
        assert_eq!(
            sandbox.text("SELECT title || '|' || pack FROM songs WHERE is_official = 0"),
            "Custom (01234567…)|Custom"
        );
    }

    #[test]
    fn seed_overwrites_an_old_title_and_pack() {
        let sandbox = Sandbox::new("seed");
        Connection::open(&sandbox.db)
            .unwrap()
            .execute(
                "INSERT INTO songs (level_id, title, pack) VALUES ('BeatSaber', 'Old', 'Old pack')",
                [],
            )
            .unwrap();
        let result = seed_official_catalog(&sandbox.root, &sandbox.db);
        assert_eq!(
            result.message,
            "Catalog: 1 songs, 5 Standard modes ensured, 0 duplicates merged."
        );
        assert_eq!(
            sandbox.text("SELECT title || '|' || pack FROM songs"),
            "Beat Saber|Original Soundtrack 1"
        );
    }

    #[test]
    fn backup_source_comes_from_the_manifest_unless_overridden() {
        let sandbox = Sandbox::new("zip");
        let zip = sandbox.zip("beat-saber-1.zip", Some(r#"{"source":"quest"}"#));
        assert!(ingest_backup_zip(&sandbox.root, &sandbox.db, &zip, None, true).ok);
        assert_eq!(
            sandbox.count("SELECT COUNT(*) FROM clears_current WHERE source = 'quest'"),
            3
        );
        assert!(ingest_backup_zip(&sandbox.root, &sandbox.db, &zip, Some("pc"), true).ok);
        assert_eq!(
            sandbox.count("SELECT COUNT(*) FROM clears_current WHERE source = 'pc'"),
            3
        );
        assert_eq!(
            sandbox.text("SELECT note FROM sync_runs LIMIT 1"),
            "from beat-saber-1.zip"
        );
    }

    #[test]
    fn a_folder_reports_every_zip() {
        let sandbox = Sandbox::new("folder");
        sandbox.zip("beat-saber-1.zip", None);
        fs::write(sandbox.root.join("beat-saber-2.zip"), b"not a zip").unwrap();
        let result = ingest_backup_folder(&sandbox.root, &sandbox.db, &sandbox.root, true);
        assert!(!result.ok);
        assert_eq!(result.message, "Imported 2 backup ZIP(s).");
        assert!(result
            .lines
            .iter()
            .any(|line| line.starts_with("beat-saber-1.zip: Ingested 3 clears from `zip`")));
        assert!(result
            .lines
            .iter()
            .any(|line| line.starts_with("beat-saber-2.zip: Could not read ZIP:")));
    }
}
