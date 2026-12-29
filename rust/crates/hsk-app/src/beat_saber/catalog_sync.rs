//! Official Beat Saber song catalog — Python `beat_saber_saves/catalog_sync.py`.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;
use std::time::Duration;

use regex::{Captures, Regex};
use rusqlite::Connection;

use super::ingest::{data_file, load_official_songs, CatalogSong};

const OFFICIAL_URL: &str = "https://beatsaber.com/documentation/level-mappers/index.html";
const WIKI_URL: &str = "https://en.wikipedia.org/wiki/List_of_songs_in_Beat_Saber";
const USER_AGENT: &str = "HarrixSwissKnife/1.0 (Beat Saber catalog sync)";
const MIN_PREFIX_MATCH_LEN: usize = 6;

const PACK_ALIASES: &[(&str, &str)] = &[
    ("original soundtrack vol. 1", "Original Soundtrack 1"),
    ("original soundtrack vol. 2", "Original Soundtrack 2"),
    ("original soundtrack vol. 3", "Original Soundtrack 3"),
    ("original soundtrack vol. 4", "Original Soundtrack 4"),
    ("original soundtrack vol. 5", "Original Soundtrack 5"),
    ("original soundtrack vol. 6", "Original Soundtrack 6"),
    ("original soundtrack vol. 7", "Original Soundtrack 7"),
    ("original soundtrack vol. 8", "Original Soundtrack 8"),
    ("original soundtrack vol. 9", "Original Soundtrack 9"),
    ("original soundtrack 1", "Original Soundtrack 1"),
    ("original soundtrack 2", "Original Soundtrack 2"),
    ("original soundtrack 3", "Original Soundtrack 3"),
    ("original soundtrack 4", "Original Soundtrack 4"),
    ("original soundtrack 5", "Original Soundtrack 5"),
    ("original soundtrack 6", "Original Soundtrack 6"),
    ("original soundtrack 7", "Original Soundtrack 7"),
    ("original soundtrack 8", "Original Soundtrack 8"),
    ("original soundtrack 9", "Original Soundtrack 9"),
    ("monstercat x rocket league", "Rocket League x Monstercat"),
    ("rocket league x monstercat", "Rocket League x Monstercat"),
    ("rock mixtape 2", "Rock Mixtape 2"),
    ("rock mixtape 2: heavy hitters", "Rock Mixtape 2"),
];

const PACKS: &[&str] = &[
    "Extras",
    "Camellia",
    "Monstercat vol. 1",
    "Imagine Dragons",
    "Panic! At The Disco",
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
    "The Weeknd",
    "Rock Mixtape",
    "Rock Mixtape 2",
    "Queen",
    "Linkin Park x Mike Shinoda",
    "The Rolling Stones",
    "Daft Punk",
    "Hip Hop Mixtape",
    "Shock Drops",
    "Britney Spears",
    "Monstercat Mixtape 2",
    "Metallica",
    "Coldplay",
    "The Prodigy",
    "Hip Hop Mixtape 2",
];

const TITLE_ALIASES: &[(&str, &str)] = &[
    ("100billsremix", "100billscamellias215stepremix"),
    ("popstarskdarelease21december2018", "popstars"),
    ("dollarseventyeight", "178"),
    ("curtainsallnightlong", "curtains"),
    ("finalboss", "finalbosschan"),
    ("irresistable", "irresistible"),
    ("ludicrousplus", "ludicrous"),
    ("exitthisearthsatmosphere", "exitthisearthsatomosphere"),
    ("exittheearthsatmosphere", "exitthisearthsatomosphere"),
    (
        "exittheearthsatmosphererelease29january2020",
        "exitthisearthsatomosphere",
    ),
    ("dafankdaftendirekt", "dafunkdaftendirekt"),
    ("dafankdaftendirektlive", "dafunkdaftendirekt"),
    ("dafunkdaftendirektlive", "dafunkdaftendirekt"),
    ("themaster2", "themasteriibladesofchaos"),
    ("ginnjuice", "ginandjuice"),
    ("dnalamar", "dna"),
    (
        "primetimeofyourlifebrainwasherrollinalivelive2007",
        "primetimelive",
    ),
    ("primetimelive", "primetimelive"),
    ("primetime", "primetimelive"),
    (
        "aroundtheworldhbfslive",
        "aroundtheworldharderbetterfasterstrongerlive2007",
    ),
    (
        "aroundtheworldharderbetterfasterstronger",
        "aroundtheworldharderbetterfasterstrongerlive2007",
    ),
    ("iwasmadelovingyou", "iwasmadeforlovinyou"),
    (
        "spookyscaryskeletons",
        "spookyscaryskeletonsundeadtombstoneremix",
    ),
    ("countryrounds", "countryroundssqeeporemix"),
    ("escape", "escapefetsummerhaze"),
    ("legend", "legendftbackchat"),
    ("turnmeon", "turnmeonfttinyc"),
    ("onehope", "onehopeftdavidbinney"),
    ("badly", "badlyftvivizena"),
    ("dragonsmashgoblin", "dragonsmashgoblinftnekrogoblikon"),
    ("6foot7foot", "6foot7footfeatcorygunz"),
    ("alleyezonme", "alleyezonmefeatbigsyke"),
    ("boywithluv", "boywithluvfeathalsey"),
    ("burningup", "fire"),
    ("burningupfire", "fire"),
    ("micdrop", "micdropsteveaokiremix"),
    ("dieforyou", "dieforyouremixfeatarianagrande"),
    ("starboy", "starboyfeatdaftpunk"),
    ("ifeelitcoming", "ifeelitcomingfeatdaftpunk"),
    ("getlucky", "getluckyfeatpharrellwilliamsandnilerodgers"),
    (
        "loseyourselftodance",
        "loseyourselftodancefeatpharrellwilliams",
    ),
    ("bangarang", "bangarangfeatsirah"),
    ("rocknroll", "rocknrollwilltakeyoutothemountain"),
    ("firstoftheyear", "firstoftheyearequinox"),
    ("bitemyheadoff", "bitemyheadofffeatpaulmccartney"),
    ("livebythesword", "livebytheswordfeateltonjohn"),
    ("famous", "famousftjakedavis"),
    ("rainonme", "rainonmewitharianagrande"),
    ("justdance", "justdancefeatcolbyodonis"),
    ("telephone", "telephonefeatbeyonce"),
    ("2beloved", "2belovedamiready"),
    ("ghostsnstuff", "ghostsnstufffeatrobswire"),
    ("ghostnstuff", "ghostsnstufffeatrobswire"),
    ("staythenight", "staythenightfeathayleywiliams"),
    ("waitingallnight", "waitingallnightfeatellaeyre"),
    ("wewontbealone", "wewontbealonefeatlaurabrehm"),
    ("lightemup", "mysongsknow"),
    ("mysongsknowwhatyoudidinthedarklightemup", "mysongsknow"),
    ("thisaintascene", "thisaintasceneitsanarmsrace"),
    ("sayamen", "sayamensaturdaynight"),
    ("thewoo", "thewoofeat50centroddyricch"),
    ("godzilla", "godzillafeatjuicewrld"),
    ("kissmemore", "kissmemorefeatsza"),
    ("surroundsound", "surroundsoundfeat21savagebabytate"),
    ("ilikeit", "ilikeitwithbadbunnyjbalvin"),
    ("rollin", "rollinairraidvehicle"),
    ("thesweetescape", "thesweetescapeftakon"),
    ("luxaeterna", "luxaterna"),
    ("tempo", "tempofeatmissyelliott"),
    ("vivalasvengence", "vivalasvengeance"),
    ("meagainstthemusic", "meagainstthemusicfeatmadonna"),
    ("scarymonstersandnicesprites", "scarymonstersnicesprites"),
];

static REF_MARK: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?i)\[[a-z0-9]+\]"));
static RELEASE_SUFFIX: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"(?i)(?:\s*Release:\s*.+$|Release\d*.*$)"));
static BY_RELEASE: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?i)By.+Release.+$"));
static BY_ARTIST: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?i)\s+by\s+.+$"));
static FT_SUFFIX: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"(?i)\s*\((?:ft\.?|feat\.?|with)[^)]*\)\s*"));
static LIVE_SUFFIX: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?:Live\d*|\s+live\d*)$"));
static LIVE_WORD: LazyLock<Regex> = LazyLock::new(|| pattern(r"\s+[Ll]ive$"));
static CAMEL_BORDER: LazyLock<Regex> = LazyLock::new(|| pattern(r"([a-z0-9])([A-Z])"));
static TAG: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?is)<[^>]+>"));
static PACK_SPLIT: LazyLock<Regex> = LazyLock::new(|| pattern(r#"(?i)<div class="music-pack">"#));
static PACK_NAME: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?is)<strong>(.*?)</strong>"));
static SONG_BUTTON: LazyLock<Regex> = LazyLock::new(|| {
    pattern(r#"(?is)<div class="song">\s*<button class="toggle-btn">(.*?)</button>"#)
});

fn pattern(text: &str) -> Regex {
    Regex::new(text).expect("catalog pattern")
}

/// Counts for the report of the catalog refresh.
pub struct SyncReport {
    pub source: String,
    pub songs: usize,
    pub matched: usize,
    pub packs: usize,
    pub unmatched: Vec<String>,
}

/// Read the official song list, rebuild the catalog and write `official_songs.json`.
pub fn sync_catalog(project_root: &Path, db_path: &Path) -> Result<SyncReport, String> {
    let (rows, source) = load_song_rows()?;
    let (extra, cleared) = database_hints(db_path);
    let (songs, report) = rebuild_catalog(
        load_official_songs(project_root),
        &rows,
        &extra,
        &cleared,
        source,
    );
    let payload: Vec<serde_json::Value> = songs
        .iter()
        .map(|song| {
            serde_json::json!({
                "level_id": song.level_id, "title": song.title, "pack": song.pack
            })
        })
        .collect();
    let text = serde_json::to_string_pretty(&payload).map_err(|err| err.to_string())?;
    std::fs::write(
        data_file(project_root, "official_songs.json"),
        format!("{text}\n"),
    )
    .map_err(|err| err.to_string())?;
    Ok(report)
}

/// Catalog song for a save id, matching case, title and aliases.
pub fn match_catalog_song<'a>(
    songs: &'a [CatalogSong],
    level_id: &str,
    title: &str,
    pack: &str,
) -> Option<&'a CatalogSong> {
    let folded = level_id.to_lowercase();
    let id_hit = songs
        .iter()
        .find(|song| song.level_id == level_id)
        .or_else(|| {
            let case_hits: Vec<&CatalogSong> = songs
                .iter()
                .filter(|song| song.level_id.to_lowercase() == folded)
                .collect();
            (case_hits.len() == 1).then(|| case_hits[0])
        });
    let title_hit = match_song_by_title(songs, level_id, title, pack);
    if let Some(id_hit) = id_hit {
        let pack_hint = if weak_pack(pack) { "" } else { pack };
        if let Some(title_hit) = title_hit {
            if title_hit.level_id != id_hit.level_id
                && !pack_hint.is_empty()
                && id_hit.pack != pack_hint
                && title_hit.pack == pack_hint
            {
                return Some(title_hit);
            }
            if title_hit.level_id == id_hit.level_id || title_fits_song(id_hit, title, level_id) {
                return Some(id_hit);
            }
            return Some(title_hit);
        }
        return Some(id_hit);
    }
    title_hit
}

fn match_song_by_title<'a>(
    songs: &'a [CatalogSong],
    level_id: &str,
    title: &str,
    pack: &str,
) -> Option<&'a CatalogSong> {
    let index = build_song_index(songs);
    let pack_hint = if weak_pack(pack) { "" } else { pack };
    let folded = level_id.to_lowercase();
    let mut fallback = Vec::new();
    for expand_aliases in [false, true] {
        let hits = lookup_hits(songs, &index, &[level_id, title], expand_aliases);
        if !hits.is_empty() {
            fallback = hits.clone();
        }
        if let Some(picked) = pick_song_hit(&hits, pack_hint, &folded, !pack_hint.is_empty()) {
            return Some(picked);
        }
    }
    pick_song_hit(&fallback, "", &folded, false)
}

fn pick_song_hit<'a>(
    hits: &[&'a CatalogSong],
    pack_hint: &str,
    folded: &str,
    require_pack: bool,
) -> Option<&'a CatalogSong> {
    if hits.is_empty() {
        return None;
    }
    let mut chosen = hits.to_vec();
    if !pack_hint.is_empty() {
        let packed: Vec<&CatalogSong> = hits
            .iter()
            .copied()
            .filter(|song| song.pack == pack_hint)
            .collect();
        if packed.len() == 1 {
            return Some(packed[0]);
        }
        if !packed.is_empty() {
            chosen = packed;
        } else if require_pack {
            return None;
        }
    }
    if chosen.len() == 1 {
        return Some(chosen[0]);
    }
    if chosen.len() > 1 && !folded.is_empty() {
        let prefixed: Vec<&CatalogSong> = chosen
            .iter()
            .copied()
            .filter(|song| {
                let id = song.level_id.to_lowercase();
                folded.starts_with(&id) || id.starts_with(&folded)
            })
            .collect();
        if prefixed.len() == 1 {
            return Some(prefixed[0]);
        }
    }
    None
}

fn title_fits_song(song: &CatalogSong, title: &str, level_id: &str) -> bool {
    if title.is_empty() && level_id.is_empty() {
        return true;
    }
    let mut song_keys_set: HashSet<String> =
        song_keys(&song.title, &song.level_id).into_iter().collect();
    for (alias, target) in TITLE_ALIASES {
        let alias_key = normalize_song_key(alias);
        let target_key = normalize_song_key(target);
        if song_keys_set.contains(&alias_key) || song_keys_set.contains(&target_key) {
            song_keys_set.insert(alias_key);
            song_keys_set.insert(target_key);
        }
    }
    song_keys(title, level_id)
        .into_iter()
        .any(|key| song_keys_set.contains(&key))
}

fn load_song_rows() -> Result<(Vec<(String, String)>, String), String> {
    if let Ok(html) = download(OFFICIAL_URL) {
        let rows = parse_official_rows(&html);
        if !rows.is_empty() {
            return Ok((rows, "official".into()));
        }
    }
    let html = download(WIKI_URL)?;
    Ok((parse_rows(&html), "wikipedia".into()))
}

fn download(url: &str) -> Result<String, String> {
    match download_ureq(url) {
        Ok(text) if !text.trim().is_empty() => Ok(text),
        Ok(_) => download_curl(url),
        Err(ureq_err) => download_curl(url).map_err(|curl_err| format!("{ureq_err}; {curl_err}")),
    }
}

fn download_ureq(url: &str) -> Result<String, String> {
    let mut response = ureq::get(url)
        .header("User-Agent", USER_AGENT)
        .config()
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .call()
        .map_err(|err| err.to_string())?;
    response
        .body_mut()
        .read_to_string()
        .map_err(|err| err.to_string())
}

fn download_curl(url: &str) -> Result<String, String> {
    let curl = if cfg!(windows) { "curl.exe" } else { "curl" };
    let output = Command::new(curl)
        .args(["-fsSL", "--max-time", "45", "-A", USER_AGENT, url])
        .output()
        .map_err(|err| err.to_string())?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        return Err(if detail.trim().is_empty() {
            format!("curl exit {}", output.status)
        } else {
            detail.trim().to_string()
        });
    }
    String::from_utf8(output.stdout).map_err(|err| err.to_string())
}

fn rebuild_catalog(
    previous: Vec<CatalogSong>,
    rows: &[(String, String)],
    extra: &[CatalogSong],
    cleared: &HashSet<String>,
    source: String,
) -> (Vec<CatalogSong>, SyncReport) {
    let official = official_rows(rows);
    let catalog_ids: HashSet<String> = previous.iter().map(|song| song.level_id.clone()).collect();
    let mut pool = previous.clone();
    pool.extend(extra.iter().cloned());
    let title_index: Vec<CatalogSong> = official
        .iter()
        .enumerate()
        .map(|(index, (pack, title))| CatalogSong {
            level_id: format!("official:{index}"),
            title: title.clone(),
            pack: pack.clone(),
        })
        .collect();
    let mut matches: HashMap<(String, String), Vec<CatalogSong>> = HashMap::new();
    for candidate in &pool {
        let hit = match_catalog_song(
            &title_index,
            &candidate.level_id,
            &candidate.title,
            &candidate.pack,
        )
        .or_else(|| match_ambiguous_save_id(&title_index, &previous, candidate));
        if let Some(hit) = hit {
            matches
                .entry((hit.pack.clone(), hit.title.clone()))
                .or_default()
                .push(candidate.clone());
        }
    }
    let mut used = HashSet::new();
    let mut used_folded: HashSet<String> = pool
        .iter()
        .map(|song| song.level_id.to_lowercase())
        .filter(|level_id| !level_id.is_empty())
        .collect();
    let mut owners: HashMap<String, (String, String)> = HashMap::new();
    for candidate in &pool {
        if let Some(hit) = match_catalog_song(
            &title_index,
            &candidate.level_id,
            &candidate.title,
            &candidate.pack,
        )
        .or_else(|| match_ambiguous_save_id(&title_index, &previous, candidate))
        {
            owners
                .entry(candidate.level_id.clone())
                .or_insert((hit.pack.clone(), hit.title.clone()));
        }
    }
    let mut chosen: HashMap<(String, String), String> = HashMap::new();
    for (pack, title) in &official {
        let song_key = (pack.clone(), title.clone());
        let mut candidates = matches.get(&song_key).cloned().unwrap_or_default();
        candidates.retain(|song| {
            !used.contains(&song.level_id)
                && owners
                    .get(&song.level_id)
                    .is_none_or(|owner| owner == &song_key)
        });
        if candidates.is_empty() {
            continue;
        }
        candidates.sort_by_key(|song| candidate_score(song, &catalog_ids, cleared));
        let best = candidates.pop().expect("candidate");
        used.insert(best.level_id.clone());
        used_folded.insert(best.level_id.to_lowercase());
        chosen.insert(song_key, best.level_id);
    }
    let mut songs = Vec::new();
    let mut generated = Vec::new();
    for (pack, title) in official {
        let level_id = if let Some(level_id) = chosen.get(&(pack.clone(), title.clone())) {
            level_id.clone()
        } else {
            let level_id = guess_level_id(&title, &pack, &used_folded);
            generated.push(level_id.clone());
            used_folded.insert(level_id.to_lowercase());
            level_id
        };
        songs.push(CatalogSong {
            level_id,
            title,
            pack,
        });
    }
    songs.sort_by_cached_key(|song| (song.pack.to_lowercase(), song.title.to_lowercase()));
    let packs: BTreeSet<&str> = songs
        .iter()
        .map(|song| song.pack.as_str())
        .filter(|pack| !pack.is_empty())
        .collect();
    let matched = songs.len().saturating_sub(generated.len());
    let report = SyncReport {
        source,
        songs: songs.len(),
        matched,
        packs: packs.len(),
        unmatched: generated,
    };
    (songs, report)
}

fn candidate_score(
    song: &CatalogSong,
    catalog_ids: &HashSet<String>,
    cleared: &HashSet<String>,
) -> (u8, u8, u8, u8, isize) {
    let junk = u8::from(!(song.level_id.contains("Release") || song.level_id.contains("By")));
    let has_clears = u8::from(cleared.contains(&song.level_id));
    let from_catalog = u8::from(catalog_ids.contains(&song.level_id));
    let catalog_clears = u8::from(from_catalog == 1 && has_clears == 1);
    (
        junk,
        catalog_clears,
        has_clears,
        from_catalog,
        -(song.level_id.chars().count() as isize),
    )
}

fn match_ambiguous_save_id<'a>(
    official: &'a [CatalogSong],
    previous: &[CatalogSong],
    candidate: &CatalogSong,
) -> Option<&'a CatalogSong> {
    let folded = candidate.level_id.to_lowercase();
    let hits: Vec<&CatalogSong> = previous
        .iter()
        .filter(|song| {
            let id = song.level_id.to_lowercase();
            folded.starts_with(&id) || id.starts_with(&folded)
        })
        .collect();
    if hits.len() != 1 {
        return None;
    }
    match_catalog_song(official, &hits[0].level_id, &hits[0].title, &hits[0].pack)
}

fn official_rows(rows: &[(String, String)]) -> Vec<(String, String)> {
    let mut official = Vec::new();
    let mut seen = HashSet::new();
    for (album, song) in rows {
        let Some(pack) = pack_of_album(album) else {
            continue;
        };
        let mut title = clean_display_title(song);
        if pack == "Shock Drops" {
            let stripped = BY_ARTIST.replace(&title, "").trim().to_string();
            if !stripped.is_empty() {
                title = stripped;
            }
        }
        let key = format!("{pack}::{}", normalize_song_key(&title));
        if title.is_empty() || !seen.insert(key) {
            continue;
        }
        official.push((pack.to_string(), title));
    }
    official
}

fn parse_official_rows(html: &str) -> Vec<(String, String)> {
    let mut rows = Vec::new();
    for chunk in PACK_SPLIT.split(html).skip(1) {
        let Some(pack_caps) = PACK_NAME.captures(chunk) else {
            continue;
        };
        let Some(pack) = pack_of_album(&plain_html(&pack_caps[1])) else {
            continue;
        };
        for song_caps in SONG_BUTTON.captures_iter(chunk) {
            let title = clean_display_title(&plain_html(&song_caps[1]));
            if !title.is_empty() {
                rows.push((pack.to_string(), title));
            }
        }
    }
    rows
}

fn build_song_index(songs: &[CatalogSong]) -> HashMap<String, Vec<usize>> {
    let mut index: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, song) in songs.iter().enumerate() {
        for key in song_keys(&song.title, &song.level_id) {
            let bucket = index.entry(key).or_default();
            if !bucket.contains(&i) {
                bucket.push(i);
            }
        }
    }
    for (alias, target) in TITLE_ALIASES {
        let alias_key = normalize_song_key(alias);
        let target_key = normalize_song_key(target);
        let left = index.get(&alias_key).cloned().unwrap_or_default();
        let right = index.get(&target_key).cloned().unwrap_or_default();
        if !left.is_empty() && right.is_empty() {
            index.insert(target_key, left);
        } else if !right.is_empty() && left.is_empty() {
            index.insert(alias_key, right);
        }
    }
    index
}

fn lookup_hits<'a>(
    songs: &'a [CatalogSong],
    index: &HashMap<String, Vec<usize>>,
    candidates: &[&str],
    expand_aliases: bool,
) -> Vec<&'a CatalogSong> {
    let mut found = Vec::new();
    for raw in candidates.iter().copied().filter(|raw| !raw.is_empty()) {
        for key in song_keys(raw, raw) {
            push_index_hits(songs, index, &key, &mut found);
            if !expand_aliases {
                continue;
            }
            if let Some((_, target)) = TITLE_ALIASES.iter().find(|(alias, _)| *alias == key) {
                push_index_hits(songs, index, &normalize_song_key(target), &mut found);
            }
            for (alias, target) in TITLE_ALIASES {
                if normalize_song_key(target) == key {
                    push_index_hits(songs, index, &normalize_song_key(alias), &mut found);
                }
            }
        }
        if !found.is_empty() {
            return found;
        }
        let prefix = unique_prefix_hits(songs, index, raw);
        if !prefix.is_empty() {
            return prefix;
        }
    }
    found
}

fn push_index_hits<'a>(
    songs: &'a [CatalogSong],
    index: &HashMap<String, Vec<usize>>,
    key: &str,
    found: &mut Vec<&'a CatalogSong>,
) {
    if let Some(ids) = index.get(key) {
        for i in ids {
            if let Some(song) = songs.get(*i) {
                if !found
                    .iter()
                    .any(|known| known.level_id == song.level_id && known.pack == song.pack)
                {
                    found.push(song);
                }
            }
        }
    }
}

fn unique_prefix_hits<'a>(
    songs: &'a [CatalogSong],
    index: &HashMap<String, Vec<usize>>,
    raw: &str,
) -> Vec<&'a CatalogSong> {
    let key = normalize_song_key(&clean_display_title(raw));
    if key.len() < MIN_PREFIX_MATCH_LEN {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for (wiki_key, ids) in index {
        if wiki_key.starts_with(&key) || key.starts_with(wiki_key) {
            for i in ids {
                if let Some(song) = songs.get(*i) {
                    if !hits
                        .iter()
                        .any(|known: &&CatalogSong| known.level_id == song.level_id)
                    {
                        hits.push(song);
                    }
                }
            }
        }
    }
    if hits.len() == 1 {
        hits
    } else {
        Vec::new()
    }
}

fn song_keys(title: &str, level_id: &str) -> Vec<String> {
    let mut keys = Vec::new();
    for raw in [title, level_id] {
        if raw.is_empty() {
            continue;
        }
        let cleaned = clean_display_title(raw);
        let spaced =
            CAMEL_BORDER.replace_all(raw, |caps: &Captures| format!("{} {}", &caps[1], &caps[2]));
        let variants = [
            cleaned.clone(),
            FT_SUFFIX.replace_all(&cleaned, "").into_owned(),
            BY_ARTIST.replace(&cleaned, "").into_owned(),
            spaced.into_owned(),
            LIVE_SUFFIX.replace(&cleaned, "").into_owned(),
            RELEASE_SUFFIX.replace(raw, "").into_owned(),
        ];
        for variant in variants {
            let key = normalize_song_key(&variant);
            if !key.is_empty() && !keys.contains(&key) {
                keys.push(key.clone());
            }
            if let Some(short) = key.strip_prefix("the").filter(|short| !short.is_empty()) {
                let short = short.to_string();
                if !keys.contains(&short) {
                    keys.push(short);
                }
            }
        }
    }
    keys
}

fn pack_of_album(album: &str) -> Option<&'static str> {
    let key = RELEASE_SUFFIX.replace(album, "").trim().to_lowercase();
    PACK_ALIASES
        .iter()
        .find(|(alias, _)| *alias == key)
        .map(|(_, pack)| *pack)
        .or_else(|| {
            PACKS
                .iter()
                .copied()
                .find(|pack| pack.to_lowercase() == key)
        })
}

fn weak_pack(pack: &str) -> bool {
    matches!(
        pack.trim(),
        "" | "Official (from saves)" | "Unassigned" | "Unassigned songs"
    )
}

fn guess_level_id(title: &str, pack: &str, used_folded: &HashSet<String>) -> String {
    let base = camel_id(title);
    let base = if base.is_empty() { "Song".into() } else { base };
    if !used_folded.contains(&base.to_lowercase()) {
        return base;
    }
    let prefixed = format!("{}{base}", camel_id(pack));
    if !used_folded.contains(&prefixed.to_lowercase()) {
        return prefixed;
    }
    let mut suffix = 2;
    while used_folded.contains(&format!("{prefixed}{suffix}").to_lowercase()) {
        suffix += 1;
    }
    format!("{prefixed}{suffix}")
}

fn camel_id(text: &str) -> String {
    text.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

fn clean_display_title(title: &str) -> String {
    let cleaned = plain_html(title).replace('•', " ");
    let cleaned = BY_RELEASE.replace(cleaned.trim(), "");
    let cleaned = RELEASE_SUFFIX.replace(&cleaned, "");
    let cleaned = LIVE_WORD.replace(cleaned.trim(), "").trim().to_string();
    if cleaned.is_empty() {
        title.trim().to_string()
    } else {
        cleaned
    }
}

fn normalize_song_key(title: &str) -> String {
    let text = BY_RELEASE.replace(title, "");
    let text = RELEASE_SUFFIX.replace(&text, "");
    REF_MARK
        .replace_all(&text, "")
        .to_lowercase()
        .replace('&', "and")
        .replace('æ', "ae")
        .replace('œ', "oe")
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect()
}

fn plain_html(fragment: &str) -> String {
    unescape(&TAG.replace_all(fragment, ""))
        .replace('\u{a0}', " ")
        .trim()
        .to_string()
}

fn database_hints(db_path: &Path) -> (Vec<CatalogSong>, HashSet<String>) {
    let Ok(conn) = Connection::open(db_path) else {
        return (Vec::new(), HashSet::new());
    };
    let songs = conn
        .prepare("SELECT level_id, title, pack FROM songs WHERE is_official = 1")
        .ok()
        .and_then(|mut stmt| {
            stmt.query_map([], |row| {
                Ok(CatalogSong {
                    level_id: row.get(0)?,
                    title: row.get(1)?,
                    pack: row.get(2)?,
                })
            })
            .ok()
            .map(|rows| rows.flatten().collect())
        })
        .unwrap_or_default();
    let cleared = conn
        .prepare("SELECT DISTINCT level_id FROM clears_current")
        .ok()
        .and_then(|mut stmt| {
            stmt.query_map([], |row| row.get::<_, String>(0))
                .ok()
                .map(|rows| rows.flatten().collect())
        })
        .unwrap_or_default();
    (songs, cleared)
}

/// `(album, song)` rows of the first-level cells in every `wikitable`.
fn parse_rows(html: &str) -> Vec<(String, String)> {
    static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
        pattern(
            r"(?is)<!--.*?-->|<style\b.*?</style>|<script\b.*?</script>|<(/?)([a-z][a-z0-9]*)([^>]*)>",
        )
    });
    let mut rows = Vec::new();
    let mut album = String::new();
    let mut depth = 0;
    let mut cells: Vec<String> = Vec::new();
    let mut cell: Option<String> = None;
    let mut position = 0;
    for token in TOKEN.captures_iter(html) {
        let whole = token.get(0).expect("token");
        if let Some(text) = cell.as_mut() {
            text.push_str(&html[position..whole.start()]);
        }
        position = whole.end();
        let Some(tag) = token.get(2).map(|tag| tag.as_str().to_lowercase()) else {
            continue;
        };
        let closing = !token[1].is_empty();
        match (tag.as_str(), closing) {
            ("table", false) if depth > 0 => depth += 1,
            ("table", false) if token[3].contains("wikitable") => depth = 1,
            ("table", true) if depth > 0 => depth -= 1,
            _ if depth == 0 => {}
            ("tr", false) if depth == 1 => cells.clear(),
            ("td", false) if depth == 1 => cell = Some(String::new()),
            ("td", true) => {
                if let Some(text) = cell.take() {
                    cells.push(cell_text(&text));
                }
            }
            ("br", false) => {
                if let Some(text) = cell.as_mut() {
                    text.push(' ');
                }
            }
            ("tr", true) if depth == 1 => finish_row(&mut cells, &mut album, &mut rows),
            _ => {}
        }
    }
    rows
}

fn finish_row(cells: &mut Vec<String>, album: &mut String, rows: &mut Vec<(String, String)>) {
    let mut filled = std::mem::take(cells)
        .into_iter()
        .filter(|cell| !cell.is_empty());
    let Some(first) = filled.next() else {
        return;
    };
    if matches!(first.to_lowercase().as_str(), "album" | "song") {
        return;
    }
    let song = if pack_of_album(&first).is_some() {
        *album = first;
        match filled.next() {
            Some(song) => song,
            None => return,
        }
    } else {
        first
    };
    if !album.is_empty() {
        rows.push((album.clone(), song));
    }
}

fn cell_text(text: &str) -> String {
    let text = unescape(text);
    REF_MARK
        .replace_all(&text, "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn unescape(text: &str) -> String {
    static ENTITY: LazyLock<Regex> =
        LazyLock::new(|| pattern(r"&(#x[0-9a-fA-F]+|#[0-9]+|amp|lt|gt|quot|apos|nbsp|bull);"));
    ENTITY
        .replace_all(text, |caps: &Captures| {
            let name = &caps[1];
            let code = if let Some(hex) = name.strip_prefix("#x") {
                u32::from_str_radix(hex, 16).ok()
            } else {
                name.strip_prefix('#').and_then(|text| text.parse().ok())
            };
            match name {
                "amp" => "&".into(),
                "lt" => "<".into(),
                "gt" => ">".into(),
                "quot" => "\"".into(),
                "apos" => "'".into(),
                "nbsp" => " ".into(),
                "bull" => "•".into(),
                _ => code
                    .and_then(char::from_u32)
                    .map_or_else(|| caps[0].to_string(), String::from),
            }
        })
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<table class="wikitable sortable"><tbody>
        <tr><th>Album</th><th>Song</th></tr>
        <tr><td rowspan="2">Original Soundtrack Vol. 1</td><td>Beat Saber<sup>[a]</sup></td><td>Jaroslav Beck</td></tr>
        <tr><td>Escape (ft. Summer Haze)</td><td>Jaroslav Beck</td></tr>
        <tr><td>Queen</td><td>We Will Rock You &amp; More</td></tr>
        </tbody></table><table><tr><td>Queen</td><td>Other table</td></tr></table>"#;

    const OFFICIAL: &str = r#"
        <div class="music-pack">
          <button class="toggle-btn"><strong>Original Soundtrack 9</strong></button>
          <div class="song"><button class="toggle-btn">&bull;&nbsp;&nbsp;Memory Marker</button></div>
        </div>"#;

    #[test]
    fn an_album_cell_covers_the_next_rows() {
        let rows = parse_rows(PAGE);
        let expected = [
            ("Original Soundtrack Vol. 1", "Beat Saber"),
            ("Original Soundtrack Vol. 1", "Escape (ft. Summer Haze)"),
            ("Queen", "We Will Rock You & More"),
        ];
        assert_eq!(rows.len(), expected.len());
        for (row, (album, song)) in rows.iter().zip(expected) {
            assert_eq!((row.0.as_str(), row.1.as_str()), (album, song));
        }
    }

    #[test]
    fn official_page_adds_memory_marker() {
        let rows = parse_official_rows(OFFICIAL);
        assert_eq!(
            rows,
            [("Original Soundtrack 9".into(), "Memory Marker".into())]
        );
        let (songs, report) = rebuild_catalog(
            Vec::new(),
            &rows,
            &[CatalogSong {
                level_id: "MemoryMarker".into(),
                title: "Memory Marker".into(),
                pack: "Unassigned".into(),
            }],
            &HashSet::from(["MemoryMarker".into()]),
            "official".into(),
        );
        assert_eq!(report.songs, 1);
        assert_eq!(songs[0].level_id, "MemoryMarker");
        assert_eq!(songs[0].pack, "Original Soundtrack 9");
    }
}
