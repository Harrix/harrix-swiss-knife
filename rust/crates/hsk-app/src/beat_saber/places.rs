//! Leaderboard screenshots from Quest and PC — Python `apps/beat_saber/places.py`.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::db::{chart_label, covers_root, group_digits, safe_cover_stem, DIFFICULTY_NAMES};
use super::ingest::file_name;
use super::matching::ratio;
use crate::android::adb::{adb_pull, run_adb};
use crate::soft_calendar::days_in_month;
use crate::vscode_actions::editors::{iso_from_time, iso_text};

const QUEST_FOLDER: &str = "/sdcard/Oculus/Screenshots";
const MAX_CATALOG_LINES: usize = 220;
const MIN_SONG_SCORE: f64 = 0.72;
const PROMPT_KEY: &str = "beat_saber_leaderboard_place";
/// Used when `config.json` has no prompt with `PROMPT_KEY`.
const DEFAULT_PROMPT: &str = r#"You analyze one Beat Saber leaderboard screenshot.

Return JSON only. No markdown fences, comments, or extra text.

Use this schema:

{
  "level_id": "official Beat Saber level id from catalog, or empty string",
  "song_title": "song title as shown, or empty string",
  "characteristic": "Standard|OneSaber|NoArrows|90Degree|360Degree or empty string",
  "difficulty": "Easy|Normal|Hard|Expert|Expert+ or empty string",
  "place": 0,
  "score": 0,
  "confident": false
}

Rules:

- Use only one JSON object.
- Pick `level_id` only from this catalog:
{{CATALOG}}
- `song_title` should be the visible song title, not the pack name.
- `place` is the user's leaderboard place. Return digits only, no `#`, no spaces.
- `score` is the score shown for the user's row. Return digits only, no separators.
- If any key detail is unreadable or uncertain, keep what you can but set `confident` to false.
- Do not invent a song outside the catalog.
- If the screenshot is not a Beat Saber leaderboard, or the row cannot be identified,
  return empty strings, zeros, and `confident: false`.
"#;

/// `(level_id, title, pack)` of official songs.
pub type Catalog = Vec<(String, String, String)>;

/// Place that was read from a screenshot, or typed in the review window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedPlace {
    pub level_id: String,
    pub song_title: String,
    pub pack: String,
    pub characteristic: String,
    pub difficulty: i32,
    pub source: String,
    pub place: i64,
    pub score: i64,
    pub observed_at: String,
    pub confident: bool,
    pub parse_mode: &'static str,
}

/// A sure read with a place, a score and no warning can be saved without the review window.
pub fn needs_review(place: Option<&ParsedPlace>, duplicate: bool) -> bool {
    place.is_none_or(|place| {
        !place.confident
            || place.level_id.is_empty()
            || place.place <= 0
            || place.score <= 0
            || duplicate
    })
}

/// Screenshot that waits in the inbox.
#[derive(Clone, Debug)]
pub struct Staged {
    pub path: PathBuf,
    pub source: &'static str,
    pub observed_at: String,
    /// Name on the headset. Empty for PC files.
    pub remote_name: String,
}

impl Staged {
    pub fn name(&self) -> String {
        if self.remote_name.is_empty() {
            file_name(&self.path)
        } else {
            self.remote_name.clone()
        }
    }
}

/// One line of the import result table.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResultRow {
    pub status: &'static str,
    pub cells: [String; 9],
}

/// Table line: Song, Pack, Chart, Place, Score, Source, Parse, Observed, File.
pub fn result_row(
    status: &'static str,
    parsed: Option<&ParsedPlace>,
    staged: &Staged,
) -> ResultRow {
    let Some(parsed) = parsed else {
        let mut cells: [String; 9] = Default::default();
        cells[5] = staged.source.to_uppercase();
        cells[7].clone_from(&staged.observed_at);
        cells[8] = staged.name();
        return ResultRow { status, cells };
    };
    ResultRow {
        status,
        cells: [
            parsed.song_title.clone(),
            parsed.pack.clone(),
            chart_label(&parsed.characteristic, parsed.difficulty),
            if parsed.place > 0 {
                format!("#{}", parsed.place)
            } else {
                String::new()
            },
            if parsed.score > 0 {
                group_digits(parsed.score)
            } else {
                String::new()
            },
            parsed.source.to_uppercase(),
            parsed.parse_mode.to_string(),
            parsed.observed_at.clone(),
            staged.name(),
        ],
    }
}

fn places_root(db_path: &Path) -> PathBuf {
    covers_root(db_path).join("places")
}

fn inbox(db_path: &Path) -> Result<PathBuf, String> {
    let folder = places_root(db_path).join("_inbox");
    std::fs::create_dir_all(&folder).map_err(|err| err.to_string())?;
    Ok(folder)
}

/// Copy PC screenshots into the inbox.
pub fn stage_pc_files(db_path: &Path, files: &[PathBuf]) -> Result<Vec<Staged>, String> {
    let inbox = inbox(db_path)?;
    files
        .iter()
        .map(|file| {
            let path = free_path(&inbox, &file_name(file));
            std::fs::copy(file, &path).map_err(|err| format!("{}: {err}", file.display()))?;
            Ok(Staged {
                source: "pc",
                observed_at: observed_at_from_path(file),
                remote_name: String::new(),
                path,
            })
        })
        .collect()
}

/// Pull Beat Saber screenshots that the tracker has not seen yet, newest first.
pub fn stage_quest_files(
    db_path: &Path,
    adb: &Path,
    serial: &str,
    seen: &HashSet<String>,
) -> Result<Vec<Staged>, String> {
    let listing = run_adb(adb, &["-s", serial, "shell", "ls", "-1", QUEST_FOLDER]);
    if !listing.ok {
        let detail = listing.text();
        return Err(if detail.is_empty() {
            format!("adb ls failed with exit code {}", listing.code)
        } else {
            detail
        });
    }
    let inbox = inbox(db_path)?;
    let mut staged = Vec::new();
    for (name, observed_at) in new_quest_names(&listing.stdout, seen) {
        if crate::job_cancel::cancelled() {
            break;
        }
        let path = free_path(&inbox, &name);
        let pulled = adb_pull(adb, serial, &format!("{QUEST_FOLDER}/{name}"), &path);
        if !pulled.ok || !path.is_file() {
            let detail = pulled.text();
            return Err(if detail.is_empty() {
                format!("adb pull failed for `{name}`")
            } else {
                detail
            });
        }
        staged.push(Staged {
            path,
            source: "quest",
            observed_at,
            remote_name: name,
        });
    }
    Ok(staged)
}

fn new_quest_names(listing: &str, seen: &HashSet<String>) -> Vec<(String, String)> {
    let mut names: Vec<(String, String)> = listing
        .lines()
        .map(str::trim)
        .filter(|name| !seen.contains(*name))
        .filter_map(|name| Some((name.to_string(), quest_stamp(name)?)))
        .collect();
    names.sort_by(|left, right| (&right.1, &right.0).cmp(&(&left.1, &left.0)));
    names
}

/// Date and time of a headset screenshot, as a caption.
pub fn gallery_caption(name: &str) -> String {
    match quest_stamp(name) {
        Some(stamp) => stamp[..19].replace('T', " "),
        None => Path::new(name)
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default(),
    }
}

fn quest_stamp(name: &str) -> Option<String> {
    static QUEST: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)^com\.beatgames\.beatsaber-(\d{4})(\d{2})(\d{2})-(\d{2})(\d{2})(\d{2})\.(?:jpg|jpeg|png)$",
        )
        .expect("quest name")
    });
    stamp_from(&QUEST, name)
}

/// Time from the file name, or else the time of the file.
pub fn observed_at_from_path(path: &Path) -> String {
    static COMMON: LazyLock<[Regex; 2]> = LazyLock::new(|| {
        [
            r"(\d{4})[-_](\d{2})[-_](\d{2})[-_ ](\d{2})[-_:](\d{2})[-_:](\d{2})",
            r"(\d{4})(\d{2})(\d{2})[-_](\d{2})(\d{2})(\d{2})",
        ]
        .map(|text| Regex::new(text).expect("date pattern"))
    });
    let name = file_name(path);
    quest_stamp(&name)
        .or_else(|| COMMON.iter().find_map(|pattern| stamp_from(pattern, &name)))
        .unwrap_or_else(|| {
            iso_from_time(
                std::fs::metadata(path)
                    .and_then(|meta| meta.modified())
                    .unwrap_or_else(|_| std::time::SystemTime::now()),
            )
        })
}

fn stamp_from(pattern: &Regex, name: &str) -> Option<String> {
    let found = pattern.captures(name)?;
    let part = |index: usize| found[index].parse::<u16>().ok();
    let parts = (part(1)?, part(2)?, part(3)?, part(4)?, part(5)?, part(6)?);
    let (year, month, day, hour, minute, second) = parts;
    let valid = year > 0
        && (1..=12).contains(&month)
        && day > 0
        && u32::from(day) <= days_in_month(i32::from(year), u32::from(month))
        && hour < 24
        && minute < 60
        && second < 60;
    valid.then(|| iso_text(parts))
}

/// Ask AI what the screenshot shows.
pub fn recognize(
    project_root: &Path,
    staged: &Staged,
    catalog: &Catalog,
) -> Result<ParsedPlace, String> {
    let catalog_text = catalog_text(catalog);
    let vars = [("CATALOG", catalog_text.as_str())];
    let prompt = crate::ai::build_prompt(project_root, PROMPT_KEY, &vars)
        .unwrap_or_else(|_| DEFAULT_PROMPT.replace("{{CATALOG}}", &catalog_text));
    let conn = crate::ai::connection(project_root, false).map_err(|err| format!("{err:#}"))?;
    let bytes = std::fs::read(&staged.path).map_err(|err| err.to_string())?;
    let image =
        crate::ai::prepare_image(&bytes, conn.max_image_side).map_err(|err| format!("{err:#}"))?;
    let answer =
        crate::ai::chat(&conn, &prompt, &[image], None, None).map_err(|err| format!("{err:#}"))?;
    parse_answer(&answer, catalog, staged)
}

fn catalog_text(catalog: &Catalog) -> String {
    let mut lines: Vec<String> = catalog
        .iter()
        .take(MAX_CATALOG_LINES)
        .map(|(id, title, pack)| format!("{id} | {title} | {pack}"))
        .collect();
    if catalog.len() > MAX_CATALOG_LINES {
        lines.push(format!(
            "... {} more songs omitted ...",
            catalog.len() - MAX_CATALOG_LINES
        ));
    }
    lines.join("\n")
}

fn parse_answer(answer: &str, catalog: &Catalog, staged: &Staged) -> Result<ParsedPlace, String> {
    let payload = answer
        .find('{')
        .zip(answer.rfind('}'))
        .and_then(|(start, end)| answer.get(start..=end))
        .and_then(|text| serde_json::from_str::<Value>(text).ok())
        .filter(Value::is_object)
        .ok_or("Invalid JSON from AI.")?;
    let text = |key: &str| match &payload[key] {
        Value::String(text) => text.trim().to_string(),
        Value::Null => String::new(),
        other => other.to_string(),
    };
    let mut song_title = text("song_title");
    let song = resolve_song(catalog, &text("level_id"), &song_title);
    if let Some((_, title, _)) = song {
        if song_title.is_empty() {
            song_title.clone_from(title);
        }
    }
    let characteristic = normalize_characteristic(&text("characteristic"));
    let difficulty = normalize_difficulty(&text("difficulty"));
    let place = parse_int_like(&text("place"));
    let complete = song.is_some() && characteristic.is_some() && difficulty.is_some() && place > 0;
    Ok(ParsedPlace {
        level_id: song.map(|song| song.0.clone()).unwrap_or_default(),
        song_title,
        pack: song.map(|song| song.2.clone()).unwrap_or_default(),
        characteristic: characteristic.unwrap_or("Standard").to_string(),
        difficulty: difficulty.unwrap_or(0),
        source: staged.source.to_string(),
        place,
        score: parse_int_like(&text("score")),
        observed_at: staged.observed_at.clone(),
        confident: complete && payload["confident"].as_bool().unwrap_or(false),
        parse_mode: "ai",
    })
}

/// Official song by ID, else by the same or nearly the same title.
fn resolve_song<'a>(
    catalog: &'a Catalog,
    level_id: &str,
    title: &str,
) -> Option<&'a (String, String, String)> {
    if let Some(song) = catalog.iter().find(|song| song.0 == level_id) {
        return Some(song);
    }
    let wanted = letters(title);
    if wanted.is_empty() {
        return None;
    }
    let mut best: Option<(f64, &(String, String, String))> = None;
    for song in catalog {
        let known = letters(&song.1);
        if known == wanted {
            return Some(song);
        }
        let score = if known.is_empty() {
            0.0
        } else if known.contains(&wanted) || wanted.contains(&known) {
            0.95
        } else {
            ratio(&wanted, &known)
        };
        if best.is_none_or(|(top, _)| score > top) {
            best = Some((score, song));
        }
    }
    best.filter(|(score, _)| *score >= MIN_SONG_SCORE)
        .map(|(_, song)| song)
}

fn letters(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .collect()
}

fn normalize_characteristic(text: &str) -> Option<&'static str> {
    match letters(text).as_str() {
        "standard" => Some("Standard"),
        "onesaber" => Some("OneSaber"),
        "noarrows" => Some("NoArrows"),
        "90degree" => Some("90Degree"),
        "360degree" => Some("360Degree"),
        _ => None,
    }
}

fn normalize_difficulty(text: &str) -> Option<i32> {
    let key = text.to_lowercase().replace(' ', "");
    match key.as_str() {
        "" => None,
        "easy" => Some(0),
        "normal" => Some(1),
        "hard" => Some(2),
        "expert" => Some(3),
        "expert+" | "expertplus" | "ex+" => Some(4),
        _ => i32::try_from(parse_int_like(&key))
            .ok()
            .filter(|value| *value < DIFFICULTY_NAMES.len() as i32)
            .filter(|_| key.contains(|ch: char| ch.is_ascii_digit())),
    }
}

/// `1,234`, `#1234` or `1234 pts` as a number, else 0.
pub fn parse_int_like(text: &str) -> i64 {
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    digits.parse().unwrap_or(0)
}

/// Move the screenshot into the archive as AVIF. Returns the archive file.
pub fn archive(
    project_root: &Path,
    db_path: &Path,
    staged: &Path,
    parsed: &ParsedPlace,
) -> Result<PathBuf, String> {
    let root = places_root(db_path);
    std::fs::create_dir_all(&root).map_err(|err| err.to_string())?;
    let dest = free_path(&root, &archive_name(parsed));
    let is_avif = staged
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("avif"));
    if is_avif {
        std::fs::rename(staged, &dest).map_err(|err| err.to_string())?;
        return Ok(dest);
    }
    convert_place_screenshot_to_avif(project_root, staged, &dest)?;
    if !dest.is_file() {
        return Err(format!("Could not convert `{}` to AVIF", file_name(staged)));
    }
    let _ = std::fs::remove_file(staged);
    Ok(dest)
}

fn archive_name(parsed: &ParsedPlace) -> String {
    let or = |text: &str, empty: &str| safe_cover_stem(if text.is_empty() { empty } else { text });
    let difficulty = match parsed.difficulty {
        0 => "Easy".into(),
        1 => "Normal".into(),
        2 => "Hard".into(),
        3 => "Expert".into(),
        4 => "ExPlus".into(),
        other => format!("Diff{other}"),
    };
    // `2026-01-02T03:04:05+03:00` → `2026-01-02_030405`
    let stamp = match parsed.observed_at.trim().get(..19) {
        Some(text) if text.as_bytes()[10] == b'T' => text.replace('T', "_").replace(':', ""),
        _ => safe_cover_stem(&parsed.observed_at).replace("__", "_"),
    };
    format!(
        "{}__{}__{}__{difficulty}__{stamp}.avif",
        or(&parsed.pack, "NoPack"),
        or(&parsed.song_title, "UnknownSong"),
        or(&parsed.source, "unknown"),
    )
}

/// Encode a PC or Quest screenshot as high-quality AVIF. Python uses the same ffmpeg quality.
fn convert_place_screenshot_to_avif(
    project_root: &Path,
    source: &Path,
    dest: &Path,
) -> Result<(), String> {
    let ext = source
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .unwrap_or_default();
    if !matches!(ext.as_str(), "jpg" | "jpeg" | "webp" | "png") {
        return Err(format!(
            "File {} is not a supported screenshot.",
            file_name(source)
        ));
    }
    let root = harrix_rslib::dev::get_project_root_from(project_root);
    crate::images::optimize::convert_to_avif(source, dest, &root, true, None, "yuv420p")
}

/// Path of the archive file relative to the database folder, with `/`.
pub fn relative_path(db_path: &Path, file: &Path) -> String {
    let folder = db_path.parent().unwrap_or(db_path);
    file.strip_prefix(folder)
        .unwrap_or(file)
        .to_string_lossy()
        .replace('\\', "/")
}

fn free_path(folder: &Path, name: &str) -> PathBuf {
    let first = folder.join(name);
    if !first.exists() {
        return first;
    }
    let part = |text: Option<&std::ffi::OsStr>| {
        text.map(|text| text.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let (stem, ext) = (part(first.file_stem()), part(first.extension()));
    (2..)
        .map(|index| folder.join(format!("{stem}-{index}.{ext}")))
        .find(|path| !path.exists())
        .unwrap_or(first)
}

/// Text of the summary line under the result table.
pub fn result_summary(rows: &[ResultRow]) -> String {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for row in rows {
        *counts.entry(row.status).or_default() += 1;
    }
    let count = |status: &str| counts.get(status).copied().unwrap_or(0);
    let mut text = format!(
        "Imported: {} · Skipped: {} · Rejected: {}",
        count("Imported"),
        count("Skipped"),
        count("Rejected")
    );
    if count("Cancelled") > 0 {
        text.push_str(" · Batch cancelled before all screenshots were processed.");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn staged() -> Staged {
        Staged {
            path: PathBuf::from("shot.jpg"),
            source: "quest",
            observed_at: "2026-01-02T03:04:05+03:00".into(),
            remote_name: String::new(),
        }
    }

    fn catalog() -> Catalog {
        vec![
            (
                "BeatSaber".into(),
                "Beat Saber".into(),
                "Original Soundtrack 1".into(),
            ),
            ("PopStars".into(), "POP/STARS".into(), "Extras".into()),
        ]
    }

    #[test]
    fn new_quest_screenshots_come_newest_first() {
        let listing = "com.beatgames.beatsaber-20260101-101112.jpg\r\n\
                       com.beatgames.beatsaber-20260301-101112.jpg\r\n\
                       com.beatgames.beatsaber-20260201-101112.jpg\r\n\
                       com.other-20260201-101112.jpg\r\n\
                       com.beatgames.beatsaber-20261341-101112.jpg\r\n";
        let seen = HashSet::from(["com.beatgames.beatsaber-20260201-101112.jpg".to_string()]);
        let names: Vec<String> = new_quest_names(listing, &seen)
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        assert_eq!(
            names,
            [
                "com.beatgames.beatsaber-20260301-101112.jpg",
                "com.beatgames.beatsaber-20260101-101112.jpg"
            ]
        );
        assert_eq!(gallery_caption(&names[0]), "2026-03-01 10:11:12");
    }

    #[test]
    fn time_comes_from_common_file_names() {
        for name in [
            "Screenshot 2026-02-03 04-05-06.png",
            "shot_20260203-040506.jpg",
        ] {
            assert!(
                observed_at_from_path(Path::new(name)).starts_with("2026-02-03T04:05:06"),
                "{name}"
            );
        }
    }

    #[test]
    fn a_sure_answer_is_confident() {
        let answer = "```json\n{\"level_id\":\"\",\"song_title\":\"Pop Stars\",\"characteristic\":\"standard\",\
                      \"difficulty\":\"Expert +\",\"place\":\"#1,234\",\"score\":987654,\"confident\":true}\n```";
        let parsed = parse_answer(answer, &catalog(), &staged()).unwrap();
        assert_eq!(parsed.level_id, "PopStars");
        assert_eq!(parsed.pack, "Extras");
        assert_eq!(
            (parsed.difficulty, parsed.place, parsed.score),
            (4, 1234, 987_654)
        );
        assert!(parsed.confident);
    }

    #[test]
    fn a_sure_place_with_a_score_skips_review() {
        let place = ParsedPlace {
            level_id: "PopStars".into(),
            song_title: "POP/STARS".into(),
            pack: "Extras".into(),
            characteristic: "Standard".into(),
            difficulty: 4,
            source: "pc".into(),
            place: 12,
            score: 987_654,
            observed_at: "2026-12-27T20:16:20+03:00".into(),
            confident: true,
            parse_mode: "ai",
        };
        assert!(!needs_review(Some(&place), false));
        assert!(needs_review(Some(&place), true));
        let mut zero_score = place.clone();
        zero_score.score = 0;
        assert!(needs_review(Some(&zero_score), false));
        let mut zero_place = place.clone();
        zero_place.place = 0;
        assert!(needs_review(Some(&zero_place), false));
        let mut unsure = place;
        unsure.confident = false;
        assert!(needs_review(Some(&unsure), false));
        assert!(needs_review(None, false));
    }

    #[test]
    fn an_answer_without_a_known_song_needs_a_review() {
        let answer = r#"{"song_title":"Something Else","difficulty":"Hard","characteristic":"Standard","place":5,"confident":true}"#;
        let parsed = parse_answer(answer, &catalog(), &staged()).unwrap();
        assert!(parsed.level_id.is_empty() && !parsed.confident);
        assert!(parse_answer("no json", &catalog(), &staged()).is_err());
    }

    #[test]
    fn jpeg_screenshot_is_stored_as_avif() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let root = root.canonicalize().unwrap_or(root);
        if !root.join("ffmpeg.exe").is_file() {
            return;
        }
        let folder = std::env::temp_dir().join(format!(
            "hsk_place_avif_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&folder).unwrap();
        let shot = folder.join("com.beatgames.beatsaber-20261227-201620.jpg");
        image::RgbImage::from_pixel(32, 32, image::Rgb([20, 40, 80]))
            .save(&shot)
            .unwrap();
        let parsed = ParsedPlace {
            level_id: "PopStars".into(),
            song_title: "POP/STARS".into(),
            pack: "Extras".into(),
            characteristic: "standard".into(),
            difficulty: 4,
            source: "quest".into(),
            place: 171,
            score: 235_879,
            observed_at: "2026-12-27T20:16:20+03:00".into(),
            confident: true,
            parse_mode: "ai",
        };
        let stored = archive(&root, &folder.join("beat_saber.db"), &shot, &parsed).unwrap();
        assert_eq!(
            stored.extension().and_then(|ext| ext.to_str()),
            Some("avif")
        );
        assert!(stored.is_file());
        assert!(!shot.is_file());
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn archive_name_has_the_song_and_the_time() {
        let answer =
            r#"{"level_id":"PopStars","difficulty":4,"characteristic":"Standard","place":5}"#;
        let parsed = parse_answer(answer, &catalog(), &staged()).unwrap();
        assert_eq!(
            archive_name(&parsed),
            "Extras__POP_STARS__quest__ExPlus__2026-01-02_030405.avif"
        );
    }
}
