//! Song packs from the Wikipedia song list — Python `beat_saber_saves/catalog_sync.py`.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::LazyLock;
use std::time::Duration;

use regex::{Captures, Regex};

use super::ingest::{data_file, load_official_songs, CatalogSong};

const WIKI_URL: &str = "https://en.wikipedia.org/wiki/List_of_songs_in_Beat_Saber";
const USER_AGENT: &str = "HarrixSwissKnife/1.0 (Beat Saber catalog sync)";
const MIN_PREFIX_MATCH_LEN: usize = 6;

/// Wikipedia album label in lower case, then the pack name in the tracker.
///
/// Other labels are the pack names themselves.
const PACK_ALIASES: [(&str, &str); 10] = [
    ("original soundtrack vol. 1", "Original Soundtrack 1"),
    ("original soundtrack vol. 2", "Original Soundtrack 2"),
    ("original soundtrack vol. 3", "Original Soundtrack 3"),
    ("original soundtrack vol. 4", "Original Soundtrack 4"),
    ("original soundtrack vol. 5", "Original Soundtrack 5"),
    ("original soundtrack vol. 6", "Original Soundtrack 6"),
    ("original soundtrack vol. 7", "Original Soundtrack 7"),
    ("original soundtrack vol. 8", "Original Soundtrack 8"),
    ("original soundtrack vol. 9", "Original Soundtrack 9"),
    ("monstercat x rocket league", "Rocket League x Monstercat"),
];

const PACKS: [&str; 30] = [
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

/// Normalized catalog title, then the normalized Wikipedia title.
const TITLE_ALIASES: &[(&str, &str)] = &[
    ("100billsremix", "100billscamellias215stepremix"),
    ("popstarskdarelease21december2018", "popstars"),
    ("dollarseventyeight", "178"),
    ("curtains", "curtainsallnightlong"),
    ("finalboss", "finalbosschan"),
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
        "theprimetimeofyourlifelive2007",
    ),
    ("primetimelive", "theprimetimeofyourlifelive2007"),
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
    ("burningup", "burningupfire"),
    ("fire", "burningupfire"),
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
    ("lightemup", "mysongsknowwhatyoudidinthedarklightemup"),
    ("mysongsknow", "mysongsknowwhatyoudidinthedarklightemup"),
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
];

static REF_MARK: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?i)\[[a-z0-9]+\]"));
static RELEASE_SUFFIX: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"(?i)(?:\s*Release:\s*.+$|Release\d*.*$)"));
static BY_RELEASE: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?i)By.+Release.+$"));
static FT_SUFFIX: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"(?i)\s*\((?:ft\.?|feat\.?|with)[^)]*\)\s*"));
static LIVE_SUFFIX: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?i)Live\d*$"));
static CAMEL_BORDER: LazyLock<Regex> = LazyLock::new(|| pattern(r"([a-z0-9])([A-Z])"));

fn pattern(text: &str) -> Regex {
    Regex::new(text).expect("catalog pattern")
}

/// Counts for the report of the catalog refresh.
pub struct SyncReport {
    pub songs: usize,
    pub matched: usize,
    pub packs: usize,
    pub unmatched: Vec<String>,
}

/// Song titles of the wiki page with their packs, in page order.
struct WikiIndex {
    order: Vec<String>,
    songs: HashMap<String, (String, String)>,
}

/// Read Wikipedia, assign packs again and write `official_songs.json`.
pub fn sync_catalog(project_root: &Path) -> Result<SyncReport, String> {
    let mut response = ureq::get(WIKI_URL)
        .header("User-Agent", USER_AGENT)
        .config()
        .timeout_global(Some(Duration::from_secs(45)))
        .build()
        .call()
        .map_err(|err| err.to_string())?;
    let html = response
        .body_mut()
        .read_to_string()
        .map_err(|err| err.to_string())?;
    let (songs, report) = assign_packs(load_official_songs(project_root), &parse_rows(&html));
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

fn assign_packs(
    mut songs: Vec<CatalogSong>,
    rows: &[(String, String)],
) -> (Vec<CatalogSong>, SyncReport) {
    let index = build_index(rows);
    let mut matched = 0;
    let mut unmatched = Vec::new();
    for song in &mut songs {
        song.title = clean_display_title(&song.title);
        let Some((pack, wiki_title)) = lookup(&index, &[&song.title, &song.level_id]) else {
            unmatched.push(song.level_id.clone());
            continue;
        };
        matched += 1;
        song.pack.clone_from(pack);
        // The wiki title is better than an ID or a title with a release date.
        if song.title == song.level_id
            || song.title.to_lowercase().contains("release")
            || song.level_id.contains("By")
        {
            song.title.clone_from(wiki_title);
        }
    }
    let mut songs = dedupe(songs, &index);
    songs.sort_by_cached_key(|song| (song.pack.to_lowercase(), song.title.to_lowercase()));
    let packs: BTreeSet<&str> = songs
        .iter()
        .map(|song| song.pack.as_str())
        .filter(|pack| !pack.is_empty())
        .collect();
    let report = SyncReport {
        songs: songs.len(),
        matched,
        packs: packs.len(),
        unmatched,
    };
    (songs, report)
}

/// Keep one catalog row per wiki song. A short ID without release text wins.
fn dedupe(songs: Vec<CatalogSong>, index: &WikiIndex) -> Vec<CatalogSong> {
    let score = |song: &CatalogSong| {
        let clean = !(song.level_id.contains("Release")
            || song.level_id.contains("By")
            || song.title.to_lowercase().contains("release:"));
        (
            clean,
            std::cmp::Reverse(song.level_id.chars().count()),
            std::cmp::Reverse(song.title.chars().count()),
        )
    };
    let mut best: Vec<(String, CatalogSong)> = Vec::new();
    let mut leftovers = Vec::new();
    for song in songs {
        let Some((pack, wiki_title)) = lookup(index, &[&song.title, &song.level_id]) else {
            leftovers.push(song);
            continue;
        };
        let key = format!("{pack}::{}", normalize_song_key(wiki_title));
        match best.iter_mut().find(|(known, _)| *known == key) {
            None => best.push((key, song)),
            Some((_, previous)) if score(&song) > score(previous) => *previous = song,
            Some(_) => {}
        }
    }
    best.into_iter()
        .map(|(_, song)| song)
        .chain(leftovers)
        .collect()
}

fn build_index(rows: &[(String, String)]) -> WikiIndex {
    let mut index = WikiIndex {
        order: Vec::new(),
        songs: HashMap::new(),
    };
    let mut add = |key: String, value: (String, String)| {
        if let std::collections::hash_map::Entry::Vacant(slot) = index.songs.entry(key.clone()) {
            slot.insert(value);
            index.order.push(key);
        }
    };
    for (album, song) in rows {
        let Some(pack) = pack_of_album(album) else {
            continue;
        };
        let display = clean_display_title(REF_MARK.replace_all(song, "").trim());
        let key = normalize_song_key(&display);
        if key.is_empty() {
            continue;
        }
        let value = (pack.to_string(), display);
        if let Some(short) = key.strip_prefix("the").filter(|short| !short.is_empty()) {
            let short = short.to_string();
            add(key, value.clone());
            add(short, value);
        } else {
            add(key, value);
        }
    }
    for (alias, target) in TITLE_ALIASES {
        if let Some(value) = index.songs.get(*target).cloned() {
            if index.songs.insert((*alias).to_string(), value).is_none() {
                index.order.push((*alias).to_string());
            }
        }
    }
    index
}

/// Pack and wiki title of the first candidate that the wiki knows.
fn lookup<'a>(index: &'a WikiIndex, candidates: &[&str]) -> Option<&'a (String, String)> {
    for raw in candidates.iter().filter(|raw| !raw.is_empty()) {
        let cleaned = clean_display_title(raw);
        let spaced =
            CAMEL_BORDER.replace_all(raw, |caps: &Captures| format!("{} {}", &caps[1], &caps[2]));
        let keys = [
            normalize_song_key(&cleaned),
            normalize_song_key(&FT_SUFFIX.replace_all(&cleaned, "")),
            normalize_song_key(&spaced),
            normalize_song_key(&LIVE_SUFFIX.replace(&cleaned, "")),
            normalize_song_key(&RELEASE_SUFFIX.replace(raw, "")),
        ];
        for key in keys.iter().filter(|key| !key.is_empty()) {
            let alias = TITLE_ALIASES
                .iter()
                .find(|(alias, _)| alias == key)
                .and_then(|(_, target)| index.songs.get(*target));
            if let Some(hit) = index.songs.get(key).or(alias) {
                return Some(hit);
            }
            // Long wiki titles carry "feat." and remix tails.
            if key.len() >= MIN_PREFIX_MATCH_LEN {
                let near = index
                    .order
                    .iter()
                    .find(|wiki| wiki.starts_with(key.as_str()) || key.starts_with(wiki.as_str()));
                if let Some(wiki) = near {
                    return index.songs.get(wiki);
                }
            }
        }
    }
    None
}

fn pack_of_album(album: &str) -> Option<&'static str> {
    let key = album.trim().to_lowercase();
    PACK_ALIASES
        .iter()
        .find(|(alias, _)| *alias == key)
        .map(|(_, pack)| *pack)
        .or_else(|| PACKS.into_iter().find(|pack| pack.to_lowercase() == key))
}

/// Title without a release date and a "Live" tail.
fn clean_display_title(title: &str) -> String {
    let cleaned = BY_RELEASE.replace(title, "");
    let cleaned = RELEASE_SUFFIX.replace(&cleaned, "");
    let mut cleaned = cleaned.trim();
    cleaned = cleaned.strip_suffix("Live").unwrap_or(cleaned);
    cleaned = cleaned.strip_suffix("live").unwrap_or(cleaned).trim();
    if cleaned.is_empty() {
        title.trim().to_string()
    } else {
        cleaned.to_string()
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

/// `(album, song)` rows of the first-level cells in every `wikitable`.
///
/// An album cell spans several rows, so the next rows start with the song.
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

/// Replace the HTML entities that Wikipedia writes.
fn unescape(text: &str) -> String {
    static ENTITY: LazyLock<Regex> =
        LazyLock::new(|| pattern(r"&(#x[0-9a-fA-F]+|#[0-9]+|amp|lt|gt|quot|apos|nbsp);"));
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

    fn song(level_id: &str, title: &str, pack: &str) -> CatalogSong {
        CatalogSong {
            level_id: level_id.into(),
            title: title.into(),
            pack: pack.into(),
        }
    }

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
    fn songs_get_packs_and_clean_titles() {
        let (songs, report) = assign_packs(
            vec![
                song("Escape", "Escape", "Unassigned"),
                song("Unknown", "Unknown", "Extras"),
                song(
                    "BeatSaberByJaroslavBeckRelease1May2018",
                    "BeatSaberByJaroslavBeckRelease1May2018",
                    "",
                ),
                song("BeatSaber", "Beat Saber", "Old"),
            ],
            &parse_rows(PAGE),
        );
        assert_eq!(report.matched, 3);
        assert_eq!(report.unmatched, ["Unknown"]);
        assert_eq!(
            songs,
            [
                song("Unknown", "Unknown", "Extras"),
                song("BeatSaber", "Beat Saber", "Original Soundtrack 1"),
                song(
                    "Escape",
                    "Escape (ft. Summer Haze)",
                    "Original Soundtrack 1"
                ),
            ]
        );
    }
}
