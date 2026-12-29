//! Album and song cover cache next to the database — Python `apps/beat_saber/covers.py`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::LazyLock;
use std::time::Duration;

use parking_lot::{Condvar, Mutex};
use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use regex::Regex;
use rusqlite::{params, Connection};
use serde_json::Value;

use super::db::{covers_root, pack_cover_path, song_cover_path};
use super::ingest::data_file;
use super::matching::{norm_text, ratio};
use crate::job_cancel::Token;

const USER_AGENT: &str =
    "HarrixSwissKnife/1.0 (Beat Saber tracker; +https://github.com/Harrix/harrix-swiss-knife)";
/// BeatLeader leaderboard ID is `{levelId}{difficulty}{mode}`.
const DIFFICULTY_SUFFIXES: [&str; 5] = ["71", "31", "51", "91", "11"];
/// Stored instead of an address when a song has no cover anywhere.
const COVER_MISS: &str = "-";
const API_TIMEOUT: Duration = Duration::from_secs(6);
const MUSIC_TIMEOUT: Duration = Duration::from_secs(8);
const FALLBACK_TIMEOUT: Duration = Duration::from_secs(4);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(12);
const FETCH_WORKERS: usize = 8;
const MUSIC_API_WORKERS: usize = 3;
const FUZZY_MIN_RATIO: f64 = 0.84;
/// The same characters as Python `urllib.parse.quote`.
const QUERY: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~')
    .remove(b'/');
const NON_ARTIST_PACK_FRAGMENTS: [&str; 7] = [
    "original soundtrack",
    "from saves",
    "monstercat",
    "mixtape",
    "ost",
    "shock drops",
    "extras",
];
/// Shock Drop singles use the anthology pack name, not the recording artist.
const LEVEL_ARTISTS: [(&str, &str); 12] = [
    ("Abracadabra", "Lady Gaga"),
    ("APT", "ROSÉ"),
    ("BirdsOfAFeather", "Billie Eilish"),
    ("Espresso", "Sabrina Carpenter"),
    ("Gabriela", "KATSEYE"),
    ("Ghostbusters", "Ray Parker Jr."),
    ("Houdini", "Eminem"),
    ("MePortoBonito", "Bad Bunny"),
    ("NotLikeUs", "Kendrick Lamar"),
    ("SpookyScarySkeletons", "Andrew Gold"),
    ("StressedOut", "twenty one pilots"),
    ("Zombie", "The Cranberries"),
];
/// Covers of songs that pack and title matching cannot find.
const LEVEL_COVERS: [(&str, &str); 8] = [
    (
        "100BillsCamelliaS215StepRemixRelease5May2022",
        "https://image-cdn-fa.spotifycdn.com/image/ab67616d0000b273b344c91a073358142c2c0df7",
    ),
    (
        "BurningUp",
        "https://image-cdn-fa.spotifycdn.com/image/ab67616d0000b273ad7586bf7c4cccada24a36ce",
    ),
    (
        "DnaLamar",
        "https://image-cdn-ak.spotifycdn.com/image/ab67616d0000b2738b52c6b9bc4e43d873869699",
    ),
    (
        "GhostsNStuff",
        "https://image-cdn-fa.spotifycdn.com/image/ab67616d0000b273d49d976721f4dc6b3c6225ad",
    ),
    (
        "MySongsKnow",
        "https://image-cdn-ak.spotifycdn.com/image/ab67616d0000b273483a98632e23f6d2623ab75c",
    ),
    (
        "PrimeTimeLive",
        "https://image-cdn-fa.spotifycdn.com/image/ab67616d0000b273673288fb985e5c194536ae27",
    ),
    (
        "PrimeTimeOfYourLifeBrainwasherRollinAliveLive2007",
        "https://image-cdn-fa.spotifycdn.com/image/ab67616d0000b273673288fb985e5c194536ae27",
    ),
    (
        "ScaryMonstersAndNiceSprites",
        "https://image-cdn-fa.spotifycdn.com/image/ab67616d0000b2730d9a6a2a68b4010c5b21a38c",
    ),
];

/// Live state of a cover download.
#[derive(Clone, Debug, Default)]
pub struct CoverProgress {
    pub total: usize,
    pub cached: usize,
    pub work_done: usize,
    pub work_total: usize,
    pub downloaded: usize,
    pub failed: usize,
    pub unavailable: usize,
    pub detail: String,
}

/// Outcome of a cover download.
#[derive(Clone, Debug)]
pub struct CoverResult {
    pub cached: usize,
    pub total: usize,
    pub cancelled: bool,
    pub message: String,
}

/// Official song without a cached cover file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingCover {
    pub title: String,
    pub pack: String,
    pub status: &'static str,
}

#[derive(Clone, Debug)]
struct SongMeta {
    level_id: String,
    cover_url: String,
    title: String,
    pack: String,
}

/// Why a cover was not found, and whether another try may help.
struct Miss {
    error: String,
    /// The service answered, but it has no such song.
    empty: bool,
}

type SpotifyIndex = HashMap<String, HashMap<String, String>>;

/// Strip the `Release: …` tail of an official catalog title.
pub fn clean_song_title(title: &str) -> String {
    static RELEASE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\s*Release:\s*.*$").expect("release suffix"));
    let cleaned = RELEASE.replace(title, "").trim().to_string();
    if cleaned.is_empty() {
        title.trim().to_string()
    } else {
        cleaned
    }
}

pub fn has_dedicated_pack_cover(db_path: &Path, pack: &str) -> bool {
    pack_cover_path(db_path, pack).is_file()
}

/// Remove the dedicated album cover, so the album shows a song cover again.
pub fn clear_pack_cover(db_path: &Path, pack: &str) -> bool {
    let path = pack_cover_path(db_path, pack);
    path.is_file() && fs::remove_file(path).is_ok()
}

/// Store a local picture as the album cover, encoded as JPEG.
pub fn set_pack_cover_from_file(db_path: &Path, pack: &str, source: &Path) -> Result<(), String> {
    let unreadable = || format!("Could not read image:\n{}", source.display());
    let bytes = fs::read(source).map_err(|_| unreadable())?;
    let picture = crate::image_decode::decode(&bytes).map_err(|_| unreadable())?;
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 92)
        .encode_image(&picture.to_rgb8())
        .map_err(|err| err.to_string())?;
    ensure_cover_dirs(db_path);
    write_through_part(&pack_cover_path(db_path, pack), &jpeg).map_err(|err| err.to_string())
}

/// Official songs that still have no cover file.
pub fn list_songs_without_covers(db_path: &Path) -> Vec<MissingCover> {
    load_songs(db_path)
        .into_iter()
        .filter(|song| !song_cover_path(db_path, &song.level_id).is_file())
        .map(|song| MissingCover {
            status: if song.cover_url == COVER_MISS {
                "Unavailable"
            } else if song.cover_url.trim().is_empty() {
                "Lookup failed"
            } else {
                "Download failed"
            },
            title: clean_song_title(&song.title),
            pack: song.pack,
        })
        .collect()
}

/// Download missing song covers into `beat_saber_img/songs`.
pub fn fetch_missing_song_covers(
    project_root: &Path,
    db_path: &Path,
    retry_misses: bool,
    cancel: &Token,
    on_progress: &(dyn Fn(&CoverProgress) + Sync),
) -> CoverResult {
    let spotify = load_spotify_index(project_root);
    prepare_cache(db_path, !spotify.is_empty());
    if retry_misses {
        clear_cover_misses(db_path);
    }
    let songs = load_songs(db_path);
    let work = work_queue(db_path, &songs, retry_misses);
    let state = Mutex::new(CoverProgress {
        total: songs.len(),
        cached: count_cached(db_path, &songs),
        work_total: work.len().max(1),
        ..CoverProgress::default()
    });
    let report = |change: &dyn Fn(&mut CoverProgress)| {
        let snapshot = {
            let mut state = state.lock();
            change(&mut state);
            state.clone()
        };
        on_progress(&snapshot);
    };
    report(&|_| {});

    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..FETCH_WORKERS.min(work.len()) {
            scope.spawn(|| {
                while !cancel.is_cancelled() {
                    let Some(song) = work.get(next.fetch_add(1, Ordering::SeqCst)) else {
                        break;
                    };
                    let id = &song.level_id;
                    report(&|state| state.detail = format!("Looking up {id}…"));
                    let outcome = fetch_one(db_path, song, &spotify, &|| {
                        report(&|state| state.detail = format!("Downloading {id}…"));
                    });
                    report(&|state| {
                        state.work_done += 1;
                        match &outcome {
                            Ok(()) => {
                                state.downloaded += 1;
                                state.cached += 1;
                                state.detail = format!("Saved {id}");
                            }
                            Err(error) => {
                                state.failed += 1;
                                state.detail.clone_from(error);
                            }
                        }
                    });
                }
            });
        }
    });

    let state = state.into_inner();
    let cancelled = cancel.is_cancelled();
    let cached = count_cached(db_path, &songs);
    let mut message = format!(
        "Song covers: {cached}/{} (downloaded {}, failed {}, unavailable {})",
        songs.len(),
        state.downloaded,
        state.failed,
        state.unavailable
    );
    if cancelled {
        message = format!("Cover download cancelled. {message}");
    }
    CoverResult {
        cached,
        total: songs.len(),
        cancelled,
        message,
    }
}

/// Download album covers from the Spotify playlists of the packs.
pub fn fetch_pack_covers(
    project_root: &Path,
    db_path: &Path,
    cancel: &Token,
    on_progress: &(dyn Fn(&CoverProgress) + Sync),
) -> CoverResult {
    ensure_cover_dirs(db_path);
    reset_song_copied_pack_covers(db_path);
    let playlists = load_pack_playlists(project_root);
    let mut packs: Vec<String> = load_songs(db_path)
        .into_iter()
        .map(|song| song.pack)
        .filter(|pack| !pack.is_empty())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    packs.sort_by_key(|pack| pack.to_lowercase());
    let (mut downloaded, mut failed, mut unmatched, mut done) = (0, 0, 0, 0);
    let report = |done: usize, detail: String| {
        on_progress(&CoverProgress {
            total: packs.len(),
            work_done: done,
            work_total: packs.len().max(1),
            detail,
            ..CoverProgress::default()
        });
    };
    for pack in &packs {
        if cancel.is_cancelled() {
            break;
        }
        let detail = if pack == "Unassigned songs" {
            format!("Keep Beat Saber logo: {pack}")
        } else if let Some(playlist) = playlists.get(pack) {
            report(done, format!("Looking up {pack}…"));
            match playlist_cover_url(playlist) {
                None => {
                    failed += 1;
                    format!("oEmbed failed: {pack}")
                }
                Some(url) => {
                    report(done, format!("Downloading {pack}…"));
                    if download_cover_file(&url, &pack_cover_path(db_path, pack)) {
                        downloaded += 1;
                        format!("Saved {pack}")
                    } else {
                        failed += 1;
                        format!("Download failed: {pack}")
                    }
                }
            }
        } else {
            unmatched += 1;
            format!("No Spotify mapping: {pack}")
        };
        done += 1;
        report(done, detail);
    }
    let cached = count_pack_covers(db_path);
    let cancelled = cancel.is_cancelled();
    let mut message = format!(
        "Album covers: {cached}/{} (downloaded {downloaded}, failed {failed}, skipped 0, unmatched {unmatched})",
        packs.len()
    );
    if cancelled {
        message = format!("Album cover download cancelled. {message}");
    }
    CoverResult {
        cached,
        total: packs.len(),
        cancelled,
        message,
    }
}

/// Songs without a file. One song of every pack without any picture goes first,
/// so the Albums grid fills up early.
fn work_queue(db_path: &Path, songs: &[SongMeta], retry_misses: bool) -> Vec<SongMeta> {
    let mut packs: BTreeMap<&str, Vec<&SongMeta>> = BTreeMap::new();
    for song in songs.iter().filter(|song| !song.pack.is_empty()) {
        packs.entry(&song.pack).or_default().push(song);
    }
    let first: HashSet<&str> = packs
        .iter()
        .filter(|(pack, list)| {
            !pack_cover_path(db_path, pack).is_file()
                && !list
                    .iter()
                    .any(|song| song_cover_path(db_path, &song.level_id).is_file())
        })
        .map(|(_, list)| list[0].level_id.as_str())
        .collect();
    let (head, tail): (Vec<_>, Vec<_>) = songs
        .iter()
        .filter(|song| {
            !song_cover_path(db_path, &song.level_id).is_file()
                && (retry_misses || song.cover_url != COVER_MISS)
        })
        .partition(|song| first.contains(song.level_id.as_str()));
    head.into_iter().chain(tail).cloned().collect()
}

/// Find and save the cover of one song. An `Err` is the line for the progress text.
fn fetch_one(
    db_path: &Path,
    song: &SongMeta,
    spotify: &SpotifyIndex,
    on_download: &dyn Fn(),
) -> Result<(), String> {
    let id = &song.level_id;
    let dest = song_cover_path(db_path, id);
    let stored = song.cover_url.trim();
    let stored = (!stored.is_empty() && stored != COVER_MISS).then(|| stored.to_string());
    let url = match &stored {
        Some(url) => url.clone(),
        None => {
            let url = find_cover_url(song, spotify)
                .map_err(|miss| format!("Lookup failed for {id}: {}", miss.error))?;
            store_cover_url(db_path, id, &url);
            url
        }
    };
    on_download();
    if download_cover_file(&url, &dest) {
        return Ok(());
    }
    // A stored address can be dead: forget it and look once more.
    if stored.is_some() {
        store_cover_url(db_path, id, "");
        if let Ok(fresh) = find_cover_url(song, spotify) {
            store_cover_url(db_path, id, &fresh);
            if fresh != url && download_cover_file(&fresh, &dest) {
                return Ok(());
            }
        }
    }
    Err(format!("Download failed for {id}"))
}

/// Ask Spotify pack tracks, BeatLeader, iTunes and Deezer, in this order.
///
/// BeatSaver and a loose BeatLeader title search are left out: they give covers of other maps.
fn find_cover_url(song: &SongMeta, spotify: &SpotifyIndex) -> Result<String, Miss> {
    if let Some((_, url)) = LEVEL_COVERS.iter().find(|(id, _)| *id == song.level_id) {
        return Ok((*url).to_string());
    }
    if let Some(url) = spotify_track_cover(spotify, &song.title, &song.pack) {
        return Ok(url);
    }
    if let Some(url) = beatleader_cover_url(&song.level_id) {
        return Ok(url);
    }
    itunes_cover_url(song).or_else(|_| deezer_cover_url(song))
}

/// Cover of the playlist track with the same or nearly the same title.
fn spotify_track_cover(index: &SpotifyIndex, title: &str, pack: &str) -> Option<String> {
    let tracks = index.get(pack.trim())?;
    let want = norm_text(&clean_song_title(title));
    if want.is_empty() {
        return None;
    }
    if let Some(url) = tracks.get(&want) {
        return Some(url.clone());
    }
    let contained = tracks
        .iter()
        .filter(|(key, _)| !key.is_empty() && (key.contains(&want) || want.contains(key.as_str())))
        .max_by_key(|(key, _)| (key.len(), std::cmp::Reverse(key.as_str())));
    if let Some((_, url)) = contained {
        return Some(url.clone());
    }
    // Playlist titles have typos, for example Camellia "Atomosphere".
    tracks
        .iter()
        .map(|(key, url)| (ratio(&want, key), url))
        .filter(|(score, _)| *score >= FUZZY_MIN_RATIO)
        .max_by(|left, right| left.0.total_cmp(&right.0))
        .map(|(_, url)| url.clone())
}

fn beatleader_cover_url(level_id: &str) -> Option<String> {
    for suffix in DIFFICULTY_SUFFIXES {
        let url = format!("https://api.beatleader.com/leaderboard/{level_id}{suffix}");
        match get_json(&url, API_TIMEOUT) {
            Ok(payload) => {
                let song = &payload["song"];
                let cover = [&song["coverImage"], &song["fullCoverImage"]]
                    .into_iter()
                    .find_map(web_address);
                if cover.is_some() {
                    return cover;
                }
            }
            Err(HttpError::Status(400 | 404)) => {}
            Err(_) => return None,
        }
    }
    None
}

fn itunes_cover_url(song: &SongMeta) -> Result<String, Miss> {
    let title = clean_song_title(&song.title);
    let artists = artist_candidates(&song.pack, &song.level_id);
    let queries = if artists.is_empty() {
        vec![title.clone(), format!("Beat Saber {title}")]
    } else {
        artists
            .iter()
            .take(2)
            .map(|artist| format!("{artist} {title}"))
            .collect()
    };
    first_answer(&queries, |query| {
        let url = format!(
            "https://itunes.apple.com/search?term={}&entity=song&limit=8",
            quote(query)
        );
        let payload = music_json(&url, MUSIC_TIMEOUT)?;
        find_track(&payload["results"], &title, &artists, |row| {
            (
                row["trackName"].as_str().unwrap_or(""),
                row["artistName"].as_str().unwrap_or(""),
                web_address(&row["artworkUrl100"]).map(|url| url.replace("100x100bb", "600x600bb")),
            )
        })
    })
}

fn deezer_cover_url(song: &SongMeta) -> Result<String, Miss> {
    let title = clean_song_title(&song.title);
    let artists = artist_candidates(&song.pack, &song.level_id);
    let queries = if artists.is_empty() {
        vec![format!("Beat Saber {title}"), title.clone()]
    } else {
        artists
            .iter()
            .take(2)
            .flat_map(|artist| {
                [
                    format!("artist:\"{artist}\" track:\"{title}\""),
                    format!("{artist} {title}"),
                ]
            })
            .collect()
    };
    first_answer(&queries, |query| {
        let url = format!("https://api.deezer.com/search?q={}&limit=8", quote(query));
        let payload = music_json(&url, FALLBACK_TIMEOUT)?;
        find_track(&payload["data"], &title, &artists, |row| {
            let album = &row["album"];
            (
                row["title"].as_str().unwrap_or(""),
                row["artist"]["name"].as_str().unwrap_or(""),
                ["cover_xl", "cover_big", "cover_medium"]
                    .into_iter()
                    .find_map(|key| web_address(&album[key])),
            )
        })
    })
}

/// Try the queries in turn. A network error ends the search, an empty answer does not.
fn first_answer(
    queries: &[String],
    ask: impl Fn(&str) -> Result<String, Miss>,
) -> Result<String, Miss> {
    let mut last = Miss {
        error: "no results".into(),
        empty: true,
    };
    for query in queries {
        match ask(query) {
            Ok(url) => return Ok(url),
            Err(miss) if miss.empty => last = miss,
            Err(miss) => return Err(miss),
        }
    }
    Err(last)
}

/// First row with the wanted title and artist that has a picture.
fn find_track<'a>(
    rows: &'a Value,
    title: &str,
    artists: &[String],
    read: impl Fn(&'a Value) -> (&'a str, &'a str, Option<String>),
) -> Result<String, Miss> {
    let miss = |error: &str| Miss {
        error: error.into(),
        empty: true,
    };
    let rows = rows
        .as_array()
        .filter(|rows| !rows.is_empty())
        .ok_or_else(|| miss("no results"))?;
    let want = norm_text(title);
    let tokens: Vec<String> = artists.iter().map(|artist| norm_text(artist)).collect();
    rows.iter()
        .find_map(|row| {
            let (name, artist, cover) = read(row);
            let name = norm_text(name);
            let same_title = want.is_empty() || name.contains(&want) || want.contains(&name);
            (same_title && same_artist(&tokens, &norm_text(artist)))
                .then_some(cover)
                .flatten()
        })
        .ok_or_else(|| miss("no match"))
}

fn same_artist(tokens: &[String], artist: &str) -> bool {
    tokens.is_empty()
        || tokens
            .iter()
            .any(|token| !token.is_empty() && (artist.contains(token) || token.contains(artist)))
}

/// Artist names that the pack name stands for. Empty for anthology packs.
fn artist_candidates(pack: &str, level_id: &str) -> Vec<String> {
    static JOINER: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\s+x\s+|\s*/\s*|\s+&\s+").expect("artist joiner"));
    if let Some((_, artist)) = LEVEL_ARTISTS.iter().find(|(id, _)| *id == level_id.trim()) {
        return vec![(*artist).to_string()];
    }
    let pack = pack.trim();
    let lowered = pack.to_lowercase();
    if pack.is_empty()
        || NON_ARTIST_PACK_FRAGMENTS
            .iter()
            .any(|fragment| lowered.contains(fragment))
    {
        return Vec::new();
    }
    let mut artists = vec![pack.to_string()];
    for part in JOINER.split(pack).map(str::trim) {
        if !part.is_empty() && !artists.iter().any(|artist| artist == part) {
            artists.push(part.to_string());
        }
    }
    artists
}

fn playlist_cover_url(playlist_id: &str) -> Option<String> {
    let target = format!("https://open.spotify.com/playlist/{}", playlist_id.trim());
    let url = format!("https://open.spotify.com/oembed?url={}", quote(&target));
    get_json(&url, MUSIC_TIMEOUT)
        .ok()
        .and_then(|payload| web_address(&payload["thumbnail_url"]))
}

fn load_pack_playlists(project_root: &Path) -> HashMap<String, String> {
    read_packs(project_root, "spotify_pack_playlists.json")
        .into_iter()
        .filter_map(|(pack, id)| Some((pack, id.as_str().filter(|id| !id.is_empty())?.into())))
        .collect()
}

fn load_spotify_index(project_root: &Path) -> SpotifyIndex {
    read_packs(project_root, "spotify_song_covers.json")
        .into_iter()
        .filter_map(|(pack, rows)| {
            let tracks: HashMap<String, String> = rows
                .as_array()?
                .iter()
                .filter_map(|row| {
                    let title = row["title"].as_str()?.trim();
                    let cover = spotify_cdn_url(row["cover_url"].as_str()?);
                    (!title.is_empty() && cover.starts_with("http"))
                        .then(|| (norm_text(title), cover))
                })
                .collect();
            (!tracks.is_empty()).then_some((pack, tracks))
        })
        .collect()
}

fn read_packs(project_root: &Path, name: &str) -> serde_json::Map<String, Value> {
    fs::read_to_string(data_file(project_root, name))
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .and_then(|payload| payload.get("packs")?.as_object().cloned())
        .unwrap_or_default()
}

/// Large picture on the CDN that allows plain downloads. `i.scdn.co` often blocks them.
fn spotify_cdn_url(url: &str) -> String {
    url.trim()
        .replace("ab67616d00004851", "ab67616d0000b273")
        .replace("ab67616d00001e02", "ab67616d0000b273")
        .replace(
            "https://i.scdn.co/image/",
            "https://image-cdn-ak.spotifycdn.com/image/",
        )
}

fn quote(text: &str) -> String {
    utf8_percent_encode(text, QUERY).to_string()
}

fn web_address(value: &Value) -> Option<String> {
    value
        .as_str()
        .filter(|url| url.starts_with("http"))
        .map(str::to_string)
}

#[derive(Debug)]
enum HttpError {
    Status(u16),
    Other(String),
}

fn http_get(url: &str, accept: &str, timeout: Duration) -> Result<Vec<u8>, HttpError> {
    let mut response = ureq::get(url)
        .header("User-Agent", USER_AGENT)
        .header("Accept", accept)
        .config()
        .timeout_global(Some(timeout))
        .build()
        .call()
        .map_err(|err| match err {
            ureq::Error::StatusCode(code) => HttpError::Status(code),
            other => HttpError::Other(other.to_string()),
        })?;
    response
        .body_mut()
        .read_to_vec()
        .map_err(|err| HttpError::Other(err.to_string()))
}

fn get_json(url: &str, timeout: Duration) -> Result<Value, HttpError> {
    let bytes = http_get(url, "application/json", timeout)?;
    serde_json::from_slice(&bytes).map_err(|err| HttpError::Other(err.to_string()))
}

/// JSON of a music service. These services allow few requests at a time.
fn music_json(url: &str, timeout: Duration) -> Result<Value, Miss> {
    static BUSY: Mutex<usize> = Mutex::new(0);
    static FREED: Condvar = Condvar::new();
    let mut busy = BUSY.lock();
    while *busy >= MUSIC_API_WORKERS {
        FREED.wait(&mut busy);
    }
    *busy += 1;
    drop(busy);
    std::thread::sleep(Duration::from_millis(50));
    let answer = get_json(url, timeout);
    *BUSY.lock() -= 1;
    FREED.notify_one();
    answer.map_err(|err| match err {
        HttpError::Status(code) => Miss {
            error: format!("HTTP {code}"),
            empty: code == 404,
        },
        HttpError::Other(error) => Miss {
            error,
            empty: false,
        },
    })
}

fn download_cover_file(url: &str, dest: &Path) -> bool {
    url.starts_with("http")
        && http_get(url, "image/*", DOWNLOAD_TIMEOUT)
            .ok()
            .filter(|bytes| !bytes.is_empty())
            .is_some_and(|bytes| write_through_part(dest, &bytes).is_ok())
}

/// Write next to the target first, so a broken write never leaves half a picture.
fn write_through_part(dest: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let part = PathBuf::from(format!("{}.part", dest.display()));
    let written = fs::write(&part, bytes).and_then(|()| fs::rename(&part, dest));
    if written.is_err() {
        let _ = fs::remove_file(&part);
    }
    written
}

fn load_songs(db_path: &Path) -> Vec<SongMeta> {
    let read = || -> rusqlite::Result<Vec<SongMeta>> {
        let conn = Connection::open(db_path)?;
        let mut stmt = conn.prepare(
            "SELECT level_id, cover_url, title, pack FROM songs
             WHERE is_official = 1 ORDER BY title COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(SongMeta {
                level_id: row.get(0)?,
                cover_url: row.get(1)?,
                title: row.get(2)?,
                pack: row.get(3)?,
            })
        })?;
        rows.collect()
    };
    read().unwrap_or_default()
}

fn count_cached(db_path: &Path, songs: &[SongMeta]) -> usize {
    songs
        .iter()
        .filter(|song| song_cover_path(db_path, &song.level_id).is_file())
        .count()
}

fn count_pack_covers(db_path: &Path) -> usize {
    files_in(&covers_root(db_path).join("packs"))
        .iter()
        .filter(|path| {
            path.extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| {
                    matches!(ext.to_lowercase().as_str(), "jpg" | "jpeg" | "png" | "webp")
                })
        })
        .count()
}

fn store_cover_url(db_path: &Path, level_id: &str, url: &str) {
    static STORE: Mutex<()> = Mutex::new(());
    let _guard = STORE.lock();
    if let Ok(conn) = Connection::open(db_path) {
        let _ = conn.execute(
            "UPDATE songs SET cover_url = ?1 WHERE level_id = ?2",
            params![url, level_id],
        );
    }
}

fn clear_cover_misses(db_path: &Path) {
    if let Ok(conn) = Connection::open(db_path) {
        let _ = conn.execute(
            "UPDATE songs SET cover_url = '' WHERE is_official = 1 AND cover_url = ?1",
            [COVER_MISS],
        );
    }
}

fn ensure_cover_dirs(db_path: &Path) {
    let root = covers_root(db_path);
    let _ = fs::create_dir_all(root.join("songs"));
    let _ = fs::create_dir_all(root.join("packs"));
}

/// Visible files of a folder. Markers start with a dot.
fn files_in(folder: &Path) -> Vec<PathBuf> {
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && !super::ingest::file_name(path).starts_with('.'))
        .collect()
}

/// One-time clean-ups after changes of the cover sources. The Python app shares the markers.
fn prepare_cache(db_path: &Path, has_spotify: bool) {
    ensure_cover_dirs(db_path);
    once(db_path, ".cover_source_v2", "2\n", || {
        clear_cover_misses(db_path);
    });
    reset_song_copied_pack_covers(db_path);
    once(db_path, ".cover_artist_override_v1", "1\n", || {
        for (level_id, _) in LEVEL_ARTISTS {
            let _ = fs::remove_file(song_cover_path(db_path, level_id));
            store_cover_url(db_path, level_id, "");
        }
    });
    if has_spotify {
        once(db_path, ".cover_spotify_tracks_v1", "1\n", || {
            for path in files_in(&covers_root(db_path).join("songs")) {
                let _ = fs::remove_file(path);
            }
            if let Ok(conn) = Connection::open(db_path) {
                let _ = conn.execute("UPDATE songs SET cover_url = '' WHERE is_official = 1", []);
            }
        });
    }
    once(db_path, ".cover_filename_case_v1", "1\n", || {
        fix_file_name_case(db_path);
    });
}

/// Album files used to be copies of song covers: remove those once.
fn reset_song_copied_pack_covers(db_path: &Path) {
    once(db_path, ".pack_cover_source_v1", "1\n", || {
        for path in files_in(&covers_root(db_path).join("packs")) {
            let _ = fs::remove_file(path);
        }
    });
}

fn once(db_path: &Path, marker: &str, text: &str, work: impl FnOnce()) {
    let marker = covers_root(db_path).join(marker);
    if !marker.is_file() {
        work();
        let _ = fs::write(marker, text);
    }
}

/// Give song covers the exact letter case of the song ID.
fn fix_file_name_case(db_path: &Path) {
    let found: HashMap<String, PathBuf> = files_in(&covers_root(db_path).join("songs"))
        .into_iter()
        .map(|path| (super::ingest::file_name(&path).to_lowercase(), path))
        .collect();
    for song in load_songs(db_path) {
        let want = song_cover_path(db_path, &song.level_id);
        let name = super::ingest::file_name(&want);
        if let Some(path) = found
            .get(&name.to_lowercase())
            .filter(|path| super::ingest::file_name(path) != name)
        {
            let _ = fs::rename(path, &want);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index(tracks: &[(&str, &str)]) -> SpotifyIndex {
        HashMap::from([(
            "Camellia".to_string(),
            tracks
                .iter()
                .map(|(title, url)| (norm_text(title), (*url).to_string()))
                .collect(),
        )])
    }

    #[test]
    fn playlist_track_is_found_by_exact_part_and_similar_title() {
        let index = index(&[
            ("EXiT This Earth's Atomosphere", "u1"),
            ("Light it up", "u2"),
            ("Light it up (Extended)", "u3"),
        ]);
        let find = |title: &str| spotify_track_cover(&index, title, "Camellia");
        assert_eq!(find("Light It Up").as_deref(), Some("u2"));
        assert_eq!(find("Light").as_deref(), Some("u3"));
        assert_eq!(find("EXiT This Earth's Atmosphere").as_deref(), Some("u1"));
        assert_eq!(find("Crystallized"), None);
        assert_eq!(spotify_track_cover(&index, "Light It Up", "Queen"), None);
    }

    #[test]
    fn anthology_packs_have_no_artist() {
        assert!(artist_candidates("Original Soundtrack 1", "BeatSaber").is_empty());
        assert_eq!(artist_candidates("Shock Drops", "APT"), ["ROSÉ"]);
        assert_eq!(
            artist_candidates("Linkin Park x Mike Shinoda", "InTheEnd"),
            ["Linkin Park x Mike Shinoda", "Linkin Park", "Mike Shinoda"]
        );
    }

    #[test]
    fn track_must_have_the_title_and_the_artist() {
        let rows = serde_json::json!([
            {"name": "Zombie", "artist": "Bad Wolves", "url": "http://a"},
            {"name": "Zombie (Remastered)", "artist": "The Cranberries", "url": "http://b"},
        ]);
        let find = |title: &str| {
            find_track(&rows, title, &["The Cranberries".into()], |row| {
                (
                    row["name"].as_str().unwrap_or(""),
                    row["artist"].as_str().unwrap_or(""),
                    web_address(&row["url"]),
                )
            })
        };
        assert_eq!(find("Zombie").ok().as_deref(), Some("http://b"));
        assert_eq!(
            find("Dreams").err().map(|miss| miss.error).as_deref(),
            Some("no match")
        );
    }

    #[test]
    fn small_pictures_become_large_ones_on_the_open_cdn() {
        assert_eq!(
            spotify_cdn_url("https://i.scdn.co/image/ab67616d00004851abc"),
            "https://image-cdn-ak.spotifycdn.com/image/ab67616d0000b273abc"
        );
    }

    #[test]
    fn release_tail_is_cut() {
        assert_eq!(
            clean_song_title("Crab Rave Release: 1 May 2018"),
            "Crab Rave"
        );
        assert_eq!(clean_song_title(" Escape "), "Escape");
    }
}
