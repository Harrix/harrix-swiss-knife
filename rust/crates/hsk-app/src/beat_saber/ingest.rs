//! Beat Saber save ingest, backups, catalog seed, covers, and place screenshots.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection};
use serde_json::Value;

use super::db::{
    covers_root, pack_cover_path, safe_cover_stem, song_cover_path, song_cover_stats, BeatSaberDb,
};

const RANK_NAMES: [&str; 8] = ["E", "D", "C", "B", "A", "S", "SS", "SSS"];
const SAVE_FILE_NAMES: [&str; 5] = [
    "PlayerData.dat",
    "LocalLeaderboards.dat",
    "LocalDailyLeaderboards.dat",
    "AvatarData.dat",
    "settings.cfg",
];

pub struct IngestResult {
    pub ok: bool,
    pub message: String,
}

struct LevelClear {
    level_id: String,
    display_name: String,
    difficulty: i32,
    characteristic: String,
    max_rank: i32,
    rank_name: String,
    full_combo: bool,
    high_score: i32,
    play_count: i32,
}

pub fn pc_saves_dir() -> PathBuf {
    dirs_home()
        .join("AppData")
        .join("LocalLow")
        .join("Hyperbolic Magnetism")
        .join("Beat Saber")
}

pub fn backup_root(config: &Value) -> PathBuf {
    let root = config
        .get("path_backups")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir)
                .join("HarrixSwissKnife")
                .join("Backups")
        });
    let dest = root.join("BeatSaber");
    let _ = fs::create_dir_all(&dest);
    dest
}

pub fn seed_official_catalog(project_root: &Path, db_path: &Path) -> IngestResult {
    let path = project_root
        .join("src")
        .join("harrix_swiss_knife")
        .join("beat_saber_saves")
        .join("data")
        .join("official_songs.json");
    let Ok(raw) = fs::read_to_string(&path) else {
        return IngestResult {
            ok: false,
            message: format!("Official catalog missing: {}", path.display()),
        };
    };
    let Ok(Value::Array(items)) = serde_json::from_str::<Value>(&raw) else {
        return IngestResult {
            ok: false,
            message: "Official catalog is empty.".into(),
        };
    };
    let Ok(mut conn) = Connection::open(db_path) else {
        return IngestResult {
            ok: false,
            message: "Could not open Beat Saber database.".into(),
        };
    };
    // One SQLite transaction, as Python seed_official_catalog does.
    let Ok(tx) = conn.transaction() else {
        return IngestResult {
            ok: false,
            message: "Could not start catalog update.".into(),
        };
    };
    let mut songs = 0;
    let mut modes = 0;
    for item in items {
        let level_id = item
            .get("level_id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        if level_id.is_empty() || level_id.starts_with("custom_level_") {
            continue;
        }
        let title = item
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or(level_id)
            .trim();
        let pack = item
            .get("pack")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        upsert_song(&tx, level_id, title, pack, 1);
        songs += 1;
        modes += ensure_standard_modes(&tx, level_id);
    }
    if tx.commit().is_err() {
        return IngestResult {
            ok: false,
            message: "Could not save official catalog.".into(),
        };
    }
    IngestResult {
        ok: true,
        message: format!("Catalog: {songs} songs, {modes} Standard modes ensured."),
    }
}

pub fn ingest_player_data(
    project_root: &Path,
    db_path: &Path,
    player_path: &Path,
    source: &str,
    note: &str,
    backup_path: Option<&str>,
    observed_at: Option<&str>,
) -> IngestResult {
    let seed = seed_official_catalog(project_root, db_path);
    if !seed.ok {
        return seed;
    }
    let (clears, error) = load_level_clears(player_path);
    if !error.is_empty() {
        return IngestResult {
            ok: false,
            message: error,
        };
    }
    let observed = observed_at.map(str::to_string).unwrap_or_else(iso_now);
    let Ok(conn) = Connection::open(db_path) else {
        return IngestResult {
            ok: false,
            message: "Could not open Beat Saber database.".into(),
        };
    };
    let catalog = catalog_map(project_root);
    let sync_run_id = insert_sync_run(&conn, source, &observed, backup_path, note);
    let mut inserted = 0;
    let mut updated = 0;
    let mut history = 0;
    for clear in &clears {
        if clear.level_id.starts_with("custom_level_") {
            upsert_song(&conn, &clear.level_id, &clear.display_name, "Custom", 0);
        } else {
            let (title, pack) = catalog
                .get(&clear.level_id)
                .cloned()
                .unwrap_or_else(|| (clear.display_name.clone(), "Unassigned".into()));
            upsert_song(
                &conn,
                &clear.level_id,
                if title.is_empty() {
                    &clear.display_name
                } else {
                    &title
                },
                if pack.is_empty() { "Unassigned" } else { &pack },
                1,
            );
            ensure_standard_modes(&conn, &clear.level_id);
        }
        let previous: Option<(i32, i32, i32, i32)> = conn
            .query_row(
                "SELECT max_rank, full_combo, high_score, play_count FROM clears_current
                 WHERE level_id = ?1 AND characteristic = ?2 AND difficulty = ?3 AND source = ?4",
                params![
                    clear.level_id,
                    clear.characteristic,
                    clear.difficulty,
                    source
                ],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .ok();
        let changed = previous.is_none_or(|prev| {
            prev.0 != clear.max_rank
                || (prev.1 != 0) != clear.full_combo
                || prev.2 != clear.high_score
                || prev.3 != clear.play_count
        });
        if !changed {
            continue;
        }
        let _ = conn.execute(
            "INSERT INTO clears_history (
                level_id, characteristic, difficulty, source,
                max_rank, rank_name, full_combo, high_score, play_count,
                observed_at, sync_run_id
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                clear.level_id,
                clear.characteristic,
                clear.difficulty,
                source,
                clear.max_rank,
                clear.rank_name,
                i32::from(clear.full_combo),
                clear.high_score,
                clear.play_count,
                observed,
                sync_run_id
            ],
        );
        history += 1;
        let _ = conn.execute(
            "INSERT INTO clears_current (
                level_id, characteristic, difficulty, source,
                max_rank, rank_name, full_combo, high_score, play_count,
                observed_at, sync_run_id
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(level_id, characteristic, difficulty, source) DO UPDATE SET
                max_rank = excluded.max_rank,
                rank_name = excluded.rank_name,
                full_combo = excluded.full_combo,
                high_score = excluded.high_score,
                play_count = excluded.play_count,
                observed_at = excluded.observed_at,
                sync_run_id = excluded.sync_run_id",
            params![
                clear.level_id,
                clear.characteristic,
                clear.difficulty,
                source,
                clear.max_rank,
                clear.rank_name,
                i32::from(clear.full_combo),
                clear.high_score,
                clear.play_count,
                observed,
                sync_run_id
            ],
        );
        if previous.is_none() {
            inserted += 1;
        } else {
            updated += 1;
        }
    }
    IngestResult {
        ok: true,
        message: format!(
            "Ingested {} clears from `{source}` (+{inserted} / ~{updated}, history {history}).",
            clears.len()
        ),
    }
}

pub fn ingest_backup_folder(project_root: &Path, db_path: &Path, folder: &Path) -> IngestResult {
    if !folder.is_dir() {
        return IngestResult {
            ok: false,
            message: format!("Backup folder not found: `{}`", folder.display()),
        };
    }
    let mut zips: Vec<PathBuf> = fs::read_dir(folder)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("beat-saber-") && name.ends_with(".zip"))
        })
        .collect();
    zips.sort_by_key(|path| fs::metadata(path).and_then(|meta| meta.modified()).ok());
    if zips.is_empty() {
        return IngestResult {
            ok: false,
            message: format!("No beat-saber-*.zip in `{}`", folder.display()),
        };
    }
    let _ = seed_official_catalog(project_root, db_path);
    let mut lines = Vec::new();
    let mut ok = true;
    for zip in &zips {
        let one = ingest_backup_zip(project_root, db_path, zip);
        lines.push(format!(
            "{}: {}",
            zip.file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("zip"),
            one.message
        ));
        if !one.ok {
            ok = false;
        }
    }
    IngestResult {
        ok,
        message: format!(
            "Imported {} backup ZIP(s).\n{}",
            zips.len(),
            lines.join("\n")
        ),
    }
}

pub fn ingest_backup_zip(project_root: &Path, db_path: &Path, zip_path: &Path) -> IngestResult {
    let Some(bytes) = extract_zip_member(zip_path, "PlayerData.dat") else {
        return IngestResult {
            ok: false,
            message: format!("No PlayerData.dat in `{}`", zip_path.display()),
        };
    };
    let source = zip_source(zip_path).unwrap_or_else(|| "zip".into());
    let tmp = std::env::temp_dir().join(format!("hsk-bs-ingest-{}.dat", stamp()));
    if fs::write(&tmp, bytes).is_err() {
        return IngestResult {
            ok: false,
            message: "Could not stage PlayerData.dat.".into(),
        };
    }
    let observed = file_mtime_iso(zip_path);
    let result = ingest_player_data(
        project_root,
        db_path,
        &tmp,
        &source,
        &format!(
            "from {}",
            zip_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("zip")
        ),
        Some(&zip_path.display().to_string()),
        Some(&observed),
    );
    let _ = fs::remove_file(&tmp);
    result
}

pub fn export_pc_saves(project_root: &Path, db_path: &Path, config: &Value) -> IngestResult {
    let folder = pc_saves_dir();
    if !folder.join("PlayerData.dat").is_file() {
        return IngestResult {
            ok: false,
            message: format!("PlayerData.dat not found: {}", folder.display()),
        };
    }
    let zip_path = backup_root(config).join(format!("beat-saber-{}.zip", stamp_compact()));
    let files: Vec<PathBuf> = SAVE_FILE_NAMES
        .iter()
        .map(|name| folder.join(name))
        .filter(|path| path.is_file())
        .collect();
    if let Err(err) = write_zip(&zip_path, &files) {
        return IngestResult {
            ok: false,
            message: err,
        };
    }
    let ingest = ingest_player_data(
        project_root,
        db_path,
        &folder.join("PlayerData.dat"),
        "pc",
        "export from PC",
        Some(&zip_path.display().to_string()),
        None,
    );
    IngestResult {
        ok: ingest.ok,
        message: format!("Wrote {}\n{}", zip_path.display(), ingest.message),
    }
}

pub fn import_pc_saves(zip_path: &Path) -> IngestResult {
    let dest = pc_saves_dir();
    let _ = fs::create_dir_all(&dest);
    let tmp = std::env::temp_dir().join(format!("hsk-bs-import-{}", stamp()));
    let _ = fs::create_dir_all(&tmp);
    if !extract_zip(zip_path, &tmp) {
        return IngestResult {
            ok: false,
            message: format!("Could not read ZIP: {}", zip_path.display()),
        };
    }
    let mut written = Vec::new();
    for name in SAVE_FILE_NAMES {
        if let Some(src) = find_named(&tmp, name) {
            let target = dest.join(name);
            if fs::copy(&src, &target).is_ok() {
                written.push(name.to_string());
            }
        }
    }
    let _ = fs::remove_dir_all(&tmp);
    if written.is_empty() {
        return IngestResult {
            ok: false,
            message: "ZIP contains no Beat Saber save files.".into(),
        };
    }
    IngestResult {
        ok: true,
        message: format!("Imported {} file(s) to PC.", written.len()),
    }
}

pub fn resolve_adb() -> Option<PathBuf> {
    if let Ok(home) = std::env::var("ANDROID_HOME").or_else(|_| std::env::var("ANDROID_SDK_ROOT")) {
        let candidate = PathBuf::from(home).join("platform-tools").join("adb.exe");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    let local = dirs_home()
        .join("AppData")
        .join("Local")
        .join("Android")
        .join("Sdk")
        .join("platform-tools")
        .join("adb.exe");
    if local.is_file() {
        return Some(local);
    }
    let output = harrix_rslib::dev::run_command(&["where", "adb"], false, None, None, None);
    output.lines().find_map(|line| {
        let path = PathBuf::from(line.trim().trim_matches('"'));
        path.is_file().then_some(path)
    })
}

pub fn adb_devices(adb: &Path) -> Vec<String> {
    let output = harrix_rslib::dev::run_command(
        &[adb.to_str().unwrap_or("adb"), "devices"],
        false,
        None,
        None,
        None,
    );
    output
        .lines()
        .skip(1)
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let serial = parts.next()?;
            let state = parts.next()?;
            (state == "device").then(|| serial.to_string())
        })
        .collect()
}

pub fn sync_quest(project_root: &Path, db_path: &Path, adb: &Path, serial: &str) -> IngestResult {
    let remote = "/sdcard/Android/data/com.beatgames.beatsaber/files/PlayerData.dat";
    let tmp = std::env::temp_dir().join(format!("hsk-bs-quest-{}.dat", stamp()));
    let output = harrix_rslib::dev::run_command(
        &[
            adb.to_str().unwrap_or("adb"),
            "-s",
            serial,
            "pull",
            remote,
            tmp.to_str().unwrap_or("PlayerData.dat"),
        ],
        false,
        None,
        None,
        None,
    );
    if !tmp.is_file() {
        return IngestResult {
            ok: false,
            message: format!("adb pull failed.\n{output}"),
        };
    }
    let result = ingest_player_data(
        project_root,
        db_path,
        &tmp,
        "quest",
        &format!("sync from Quest {serial}"),
        None,
        None,
    );
    let _ = fs::remove_file(tmp);
    result
}

pub fn export_quest_saves(adb: &Path, serial: &str, config: &Value) -> IngestResult {
    let tmp = std::env::temp_dir().join(format!("hsk-bs-quest-export-{}", stamp()));
    let _ = fs::create_dir_all(&tmp);
    let mut files = Vec::new();
    for name in SAVE_FILE_NAMES {
        let remote = format!("/sdcard/Android/data/com.beatgames.beatsaber/files/{name}");
        let local = tmp.join(name);
        let _ = harrix_rslib::dev::run_command(
            &[
                adb.to_str().unwrap_or("adb"),
                "-s",
                serial,
                "pull",
                &remote,
                local.to_str().unwrap_or(name),
            ],
            false,
            None,
            None,
            None,
        );
        if local.is_file() {
            files.push(local);
        }
    }
    if !tmp.join("PlayerData.dat").is_file() {
        let _ = fs::remove_dir_all(&tmp);
        return IngestResult {
            ok: false,
            message: "Quest PlayerData.dat was not pulled.".into(),
        };
    }
    let zip_path = backup_root(config).join(format!("beat-saber-{}.zip", stamp_compact()));
    let result = write_zip(&zip_path, &files);
    let _ = fs::remove_dir_all(&tmp);
    match result {
        Ok(()) => IngestResult {
            ok: true,
            message: format!("Wrote {}", zip_path.display()),
        },
        Err(err) => IngestResult {
            ok: false,
            message: err,
        },
    }
}

pub fn backup_database(db_path: &Path, config: &Value) -> IngestResult {
    let dest_dir = backup_root(config)
        .join("db")
        .join(format!("beat-saber-db-{}", stamp_compact()));
    if fs::create_dir_all(&dest_dir).is_err() {
        return IngestResult {
            ok: false,
            message: "Could not create backup folder.".into(),
        };
    }
    let dest = dest_dir.join("beat_saber.db");
    match fs::copy(db_path, &dest) {
        Ok(_) => IngestResult {
            ok: true,
            message: format!("Copied database to:\n{}", dest.display()),
        },
        Err(err) => IngestResult {
            ok: false,
            message: err.to_string(),
        },
    }
}

/// Copy a local image into the dedicated pack-cover slot.
pub fn set_pack_cover_from_file(db_path: &Path, pack: &str, source: &Path) -> bool {
    if !source.is_file() {
        return false;
    }
    let dest = pack_cover_path(db_path, pack);
    if let Some(parent) = dest.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::copy(source, &dest).is_ok()
}

/// Remove a dedicated pack cover so the album falls back to a song cover.
pub fn clear_pack_cover(db_path: &Path, pack: &str) -> bool {
    let dest = pack_cover_path(db_path, pack);
    dest.is_file() && fs::remove_file(dest).is_ok()
}

pub fn has_dedicated_pack_cover(db_path: &Path, pack: &str) -> bool {
    pack_cover_path(db_path, pack).is_file()
}

pub fn download_missing_covers(db: &BeatSaberDb) -> IngestResult {
    let songs = db.official_catalog();
    let _ = fs::create_dir_all(covers_root(&db.path).join("songs"));
    for (level_id, _title, _pack) in songs {
        let dest = song_cover_path(&db.path, &level_id);
        if dest.is_file() {
            continue;
        }
        if let Some(bytes) =
            beatleader_cover_url(&level_id).and_then(|url| download_bytes(&url).ok())
        {
            if !bytes.is_empty() {
                let _ = fs::write(&dest, bytes);
            }
        }
    }
    let (cached, total) = song_cover_stats(db);
    IngestResult {
        ok: true,
        message: format!("Song covers: {cached}/{total}"),
    }
}

pub fn archive_place_screenshot(
    project_root: &Path,
    db_path: &Path,
    source_path: &Path,
    pack: &str,
    title: &str,
    source: &str,
    difficulty: i32,
    observed_at: &str,
) -> Result<PathBuf, String> {
    let root = covers_root(db_path).join("places");
    fs::create_dir_all(&root).map_err(|err| err.to_string())?;
    let diff = match difficulty {
        0 => "Easy",
        1 => "Normal",
        2 => "Hard",
        3 => "Expert",
        4 => "ExPlus",
        _ => "Diff",
    };
    let stamp = observed_at
        .chars()
        .filter(|ch| ch.is_ascii_digit())
        .take(14)
        .collect::<String>();
    let name = format!(
        "{}__{}__{}__{}__{}.avif",
        safe_cover_stem(if pack.is_empty() { "NoPack" } else { pack }),
        safe_cover_stem(if title.is_empty() {
            "UnknownSong"
        } else {
            title
        }),
        safe_cover_stem(source),
        diff,
        if stamp.is_empty() {
            "unknown".into()
        } else {
            stamp
        }
    );
    let dest = unique_path(&root, &name);
    let rslib_root = harrix_rslib::dev::get_project_root_from(project_root);
    harrix_rslib::img::optimize_image_with_tools(source_path, &dest, &rslib_root, true, None)
        .map_err(|err| err.to_string())?;
    if dest.is_file() {
        Ok(dest)
    } else {
        Err(format!("Could not write AVIF `{}`", dest.display()))
    }
}

fn load_level_clears(path: &Path) -> (Vec<LevelClear>, String) {
    let Ok(raw) = fs::read_to_string(path) else {
        return (Vec::new(), "Could not read PlayerData.dat".into());
    };
    let Ok(data) = serde_json::from_str::<Value>(&raw) else {
        return (Vec::new(), "PlayerData.dat is not JSON".into());
    };
    let Some(players) = data.get("localPlayers").and_then(Value::as_array) else {
        return (Vec::new(), "`localPlayers` missing or empty".into());
    };
    let Some(player) = players.first() else {
        return (Vec::new(), "`localPlayers` missing or empty".into());
    };
    let Some(stats) = player.get("levelsStatsData").and_then(Value::as_array) else {
        return (Vec::new(), "`levelsStatsData` missing".into());
    };
    let mut clears = Vec::new();
    for entry in stats {
        if let Some(clear) = parse_stat(entry) {
            clears.push(clear);
        }
    }
    (clears, String::new())
}

fn parse_stat(entry: &Value) -> Option<LevelClear> {
    let play_count = entry.get("playCount").and_then(Value::as_i64).unwrap_or(0) as i32;
    let high_score = entry.get("highScore").and_then(Value::as_i64).unwrap_or(0) as i32;
    let full_combo = entry
        .get("fullCombo")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let valid_score = entry
        .get("validScore")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if play_count <= 0 && !valid_score && high_score <= 0 && !full_combo {
        return None;
    }
    if !valid_score && high_score <= 0 && !full_combo {
        return None;
    }
    let level_id = entry
        .get("levelId")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if level_id.is_empty() {
        return None;
    }
    let difficulty = entry.get("difficulty").and_then(Value::as_i64).unwrap_or(0) as i32;
    let characteristic = entry
        .get("beatmapCharacteristicName")
        .and_then(Value::as_str)
        .unwrap_or("Standard")
        .trim();
    let characteristic = if characteristic.is_empty() {
        "Standard".into()
    } else {
        characteristic.to_string()
    };
    let max_rank = entry.get("maxRank").and_then(Value::as_i64).unwrap_or(0) as i32;
    let rank_name = RANK_NAMES
        .get(max_rank as usize)
        .map(|name| (*name).to_string())
        .unwrap_or_else(|| format!("?{max_rank}"));
    Some(LevelClear {
        display_name: display_level_name(&level_id),
        level_id,
        difficulty,
        characteristic,
        max_rank,
        rank_name,
        full_combo,
        high_score,
        play_count,
    })
}

fn display_level_name(level_id: &str) -> String {
    if let Some(digest) = level_id.strip_prefix("custom_level_") {
        let preview: String = digest.chars().take(8).collect();
        return format!("Custom ({preview})");
    }
    level_id.replace('_', " ")
}

fn upsert_song(conn: &Connection, level_id: &str, title: &str, pack: &str, is_official: i32) {
    let existing: Option<(String, String, i32)> = conn
        .query_row(
            "SELECT title, pack, is_official FROM songs WHERE level_id = ?1",
            [level_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .ok();
    if existing.is_none() {
        let _ = conn.execute(
            "INSERT INTO songs (level_id, title, pack, is_official) VALUES (?1, ?2, ?3, ?4)",
            params![level_id, title, pack, is_official],
        );
        return;
    }
    let (old_title, old_pack, old_official) = existing.unwrap();
    let weak =
        old_pack.is_empty() || old_pack == "Official (from saves)" || old_pack == "Unassigned";
    let new_title = if old_official != 0 && !weak {
        old_title
    } else {
        title.to_string()
    };
    let new_pack = if old_official != 0 && !weak {
        old_pack
    } else {
        pack.to_string()
    };
    let new_official = old_official.max(is_official);
    let _ = conn.execute(
        "UPDATE songs SET title = ?1, pack = ?2, is_official = ?3 WHERE level_id = ?4",
        params![new_title, new_pack, new_official, level_id],
    );
}

fn ensure_standard_modes(conn: &Connection, level_id: &str) -> i32 {
    let mut count = 0;
    for difficulty in 0..5 {
        if conn
            .execute(
                "INSERT OR IGNORE INTO song_modes (level_id, characteristic, difficulty) VALUES (?1, 'Standard', ?2)",
                params![level_id, difficulty],
            )
            .unwrap_or(0)
            > 0
        {
            count += 1;
        }
    }
    count
}

fn insert_sync_run(
    conn: &Connection,
    source: &str,
    observed_at: &str,
    backup_path: Option<&str>,
    note: &str,
) -> i64 {
    let _ = conn.execute(
        "INSERT INTO sync_runs (source, observed_at, backup_path, note) VALUES (?1, ?2, ?3, ?4)",
        params![source, observed_at, backup_path, note],
    );
    conn.last_insert_rowid()
}

fn catalog_map(project_root: &Path) -> HashMap<String, (String, String)> {
    let path =
        project_root.join("src/harrix_swiss_knife/beat_saber_saves/data/official_songs.json");
    let Ok(raw) = fs::read_to_string(path) else {
        return HashMap::new();
    };
    let Ok(Value::Array(items)) = serde_json::from_str::<Value>(&raw) else {
        return HashMap::new();
    };
    items
        .into_iter()
        .filter_map(|item| {
            let level_id = item.get("level_id")?.as_str()?.to_string();
            let title = item
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let pack = item
                .get("pack")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            Some((level_id, (title, pack)))
        })
        .collect()
}

fn extract_zip(zip_path: &Path, dest: &Path) -> bool {
    let _ = fs::create_dir_all(dest);
    let status = std::process::Command::new("tar")
        .args([
            "-xf",
            &zip_path.display().to_string(),
            "-C",
            &dest.display().to_string(),
        ])
        .status();
    status.map(|code| code.success()).unwrap_or(false)
}

fn extract_zip_member(zip_path: &Path, file_name: &str) -> Option<Vec<u8>> {
    let tmp = std::env::temp_dir().join(format!("hsk-bs-zip-{}", stamp()));
    if !extract_zip(zip_path, &tmp) {
        return None;
    }
    let found = find_named(&tmp, file_name).and_then(|path| fs::read(path).ok());
    let _ = fs::remove_dir_all(&tmp);
    found
}

fn find_named(root: &Path, file_name: &str) -> Option<PathBuf> {
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.file_name().and_then(|name| name.to_str()) == Some(file_name) {
                return Some(path);
            }
        }
    }
    None
}

fn write_zip(zip_path: &Path, files: &[PathBuf]) -> Result<(), String> {
    if let Some(parent) = zip_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let stage = std::env::temp_dir().join(format!("hsk-bs-zipout-{}", stamp()));
    let saves = stage.join("saves");
    fs::create_dir_all(&saves).map_err(|err| err.to_string())?;
    for file in files {
        if let Some(name) = file.file_name() {
            let _ = fs::copy(file, saves.join(name));
        }
    }
    let status = std::process::Command::new("tar")
        .current_dir(&stage)
        .args(["-a", "-cf", &zip_path.display().to_string(), "saves"])
        .status()
        .map_err(|err| err.to_string())?;
    let _ = fs::remove_dir_all(&stage);
    if status.success() && zip_path.is_file() {
        Ok(())
    } else {
        Err("Could not write ZIP.".into())
    }
}

fn zip_source(zip_path: &Path) -> Option<String> {
    let bytes = extract_zip_member(zip_path, "manifest.json")?;
    let value: Value = serde_json::from_slice(&bytes).ok()?;
    let source = value.get("source")?.as_str()?.trim().to_lowercase();
    matches!(source.as_str(), "pc" | "quest" | "zip").then_some(source)
}

fn beatleader_cover_url(level_id: &str) -> Option<String> {
    for suffix in ["71", "31", "51", "91", "11"] {
        let url = format!("https://api.beatleader.com/leaderboard/{level_id}{suffix}");
        let Ok(mut response) = ureq::get(&url)
            .header("User-Agent", "HarrixSwissKnife/1.0 (Beat Saber tracker)")
            .header("Accept", "application/json")
            .config()
            .timeout_global(Some(std::time::Duration::from_secs(6)))
            .build()
            .call()
        else {
            continue;
        };
        let Ok(text) = response.body_mut().read_to_string() else {
            continue;
        };
        let Ok(payload) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        let cover = payload
            .get("song")
            .and_then(|song| {
                song.get("coverImage")
                    .or_else(|| song.get("fullCoverImage"))
            })
            .and_then(Value::as_str);
        if let Some(cover) = cover.filter(|url| url.starts_with("http")) {
            return Some(cover.to_string());
        }
    }
    None
}

fn download_bytes(url: &str) -> Result<Vec<u8>, String> {
    let mut response = ureq::get(url)
        .header("User-Agent", "HarrixSwissKnife/1.0 (Beat Saber tracker)")
        .config()
        .timeout_global(Some(std::time::Duration::from_secs(12)))
        .build()
        .call()
        .map_err(|err| err.to_string())?;
    response
        .body_mut()
        .read_to_vec()
        .map_err(|err| err.to_string())
}

fn unique_path(folder: &Path, name: &str) -> PathBuf {
    let candidate = folder.join(name);
    if !candidate.exists() {
        return candidate;
    }
    let path = Path::new(name);
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("shot");
    let suffix = path.extension().and_then(|s| s.to_str()).unwrap_or("avif");
    let mut index = 2;
    loop {
        let other = folder.join(format!("{stem}-{index}.{suffix}"));
        if !other.exists() {
            return other;
        }
        index += 1;
    }
}

fn dirs_home() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn stamp() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn stamp_compact() -> String {
    // Local-ish compact stamp from unix seconds; good enough for unique backup names.
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}

fn iso_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}

fn file_mtime_iso(path: &Path) -> String {
    fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(iso_now)
}
