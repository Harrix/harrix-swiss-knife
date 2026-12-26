//! Earlier entries that fill a new form: watched movies, series, and authors of books.

use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;

use harrix_rslib::md;
use regex::Regex;

use super::template_save::TemplateSpec;

/// Last record about a movie or a series.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Watched {
    pub season: Option<u32>,
    pub score: String,
    pub original: String,
    pub date: String,
    pub kinopoisk: String,
    pub imdb: String,
}

/// What the form does when its title or author changes.
#[derive(Clone, Default)]
pub enum Autofill {
    #[default]
    None,
    Movies(HashMap<String, Watched>),
    Series(HashMap<String, Watched>),
    /// English name by author.
    Authors(HashMap<String, String>),
}

impl Autofill {
    /// Field that starts the filling.
    pub fn key_field(&self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Movies(_) | Self::Series(_) => Some("Title"),
            Self::Authors(_) => Some("Author"),
        }
    }

    /// Fields to change for `key` as `(name, value)`.
    pub fn values(&self, key: &str, today: &str) -> Vec<(&'static str, String)> {
        let key = key.trim();
        if key.is_empty() {
            return Vec::new();
        }
        match self {
            Self::None => Vec::new(),
            Self::Authors(authors) => authors
                .get(key)
                .map(|english| ("Author's name in English", english.clone()))
                .into_iter()
                .collect(),
            Self::Movies(records) | Self::Series(records) => {
                let Some(record) = records.get(key) else {
                    return Vec::new();
                };
                let mut values = vec![
                    ("Score", record.score.replace(',', ".")),
                    ("Original or English title", record.original.clone()),
                    ("Kinopoisk", record.kinopoisk.clone()),
                ];
                if let Self::Series(_) = self {
                    let season = record.season.unwrap_or(0) + 1;
                    values.push(("Season", season.to_string()));
                    values.push(("IMDb", with_season(&record.imdb, season)));
                    let date = if record.date.is_empty() {
                        today
                    } else {
                        &record.date
                    };
                    values.push(("Date watching", date.to_string()));
                } else {
                    values.push(("IMDb", record.imdb.clone()));
                    values.push(("Date watching", today.to_string()));
                }
                values
            }
        }
    }
}

fn with_season(url: &str, season: u32) -> String {
    static SEASON: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([?&]season=)\d+").expect("season"));
    SEASON.replace(url, format!("${{1}}{season}")).into_owned()
}

/// Turn the key field into a list of known names and return the rules of filling.
pub fn prepare(spec: &mut TemplateSpec) -> Autofill {
    let Some(target) = spec.target() else {
        return Autofill::None;
    };
    let (field, mut names, autofill) = match spec.name.as_str() {
        "🎬 Movie" | "📺 Movie: series" => {
            let folder = if target.extension().is_some() {
                target.parent().unwrap_or(&target).to_path_buf()
            } else {
                target
            };
            let name = folder.file_name().unwrap_or_default().to_string_lossy();
            let file = folder.join(format!("_{name}.g.md"));
            let Ok((text, _)) = md::read_note(&file) else {
                return Autofill::None;
            };
            let series = spec.name != "🎬 Movie";
            let records = parse_watched(&text, series);
            let names: Vec<String> = records.keys().cloned().collect();
            let autofill = if series {
                Autofill::Series(records)
            } else {
                Autofill::Movies(records)
            };
            ("Title", names, autofill)
        }
        "📖 Book" => {
            let authors = read_authors(&target);
            let names = authors.keys().cloned().collect();
            ("Author", names, Autofill::Authors(authors))
        }
        _ => return Autofill::None,
    };
    names.sort_by_key(|name| name.to_lowercase());
    if let Some(field) = spec.fields.iter_mut().find(|item| item.name == field) {
        field.kind = "combobox".into();
        field.options = names;
    }
    autofill
}

/// Records of the collected movies note. The first one about a title is the latest.
fn parse_watched(text: &str, series: bool) -> HashMap<String, Watched> {
    static HEADING: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^#{2,3}\s+(.+?)\s*:\s*([\d.,]+)\s*$").expect("movie heading")
    });
    static SEASON: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(.+?)\s*\(сезон\s+(\d+)\)$").expect("season heading"));
    let mut records: HashMap<String, Watched> = HashMap::new();
    let mut current: Option<(String, Watched)> = None;
    for line in text.lines() {
        if line.starts_with("## ") || line.starts_with("### ") {
            if let Some((title, record)) = current.take() {
                records.entry(title).or_insert(record);
            }
            let Some(caps) = HEADING.captures(line.trim()) else {
                continue;
            };
            let mut title = caps[1].to_string();
            let mut season = None;
            if series {
                let Some(parts) = SEASON.captures(&caps[1]) else {
                    continue;
                };
                season = parts[2].parse().ok();
                title = parts[1].to_string();
            }
            let record = Watched {
                season,
                score: caps[2].to_string(),
                ..Default::default()
            };
            current = Some((title, record));
            continue;
        }
        let Some((_, record)) = &mut current else {
            continue;
        };
        for (name, value) in [
            ("Original or English title", &mut record.original),
            ("Date watching", &mut record.date),
            ("Kinopoisk", &mut record.kinopoisk),
            ("IMDb", &mut record.imdb),
        ] {
            let prefix = format!("- **{name}:**");
            if let Some(rest) = line.strip_prefix(&prefix) {
                *value = rest.trim().trim_matches(['<', '>']).to_string();
            }
        }
    }
    if let Some((title, record)) = current {
        records.entry(title).or_insert(record);
    }
    records
}

/// Authors of the books notes with their English names.
fn read_authors(folder: &Path) -> HashMap<String, String> {
    let mut authors = HashMap::new();
    for note in md::iter_note_md_in_folder(folder, None) {
        if let Ok((text, _)) = md::read_note(note) {
            collect_authors(&text, &mut authors);
        }
    }
    authors
}

fn collect_authors(text: &str, authors: &mut HashMap<String, String>) {
    static HEADING: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^#{2,3}\s+.+\(([^)]+)\):\s*[\d.]+").expect("book heading"));
    let mut author = String::new();
    for line in text.lines() {
        if line.starts_with("## ") || line.starts_with("### ") {
            author = HEADING
                .captures(line)
                .map(|caps| caps[1].trim().to_string())
                .filter(|name| !name.starts_with('['))
                .unwrap_or_default();
            if !author.is_empty() {
                authors.entry(author.clone()).or_default();
            }
        } else if let Some(name) = line
            .trim_start()
            .strip_prefix("- **Author's name in English:**")
        {
            if !author.is_empty() && !name.trim().is_empty() {
                authors.insert(author.clone(), name.trim().to_string());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOVIES: &str = "# Movies\n\n## Dark (сезон 2): 8.5\n\n- **Original or English title:** Dark\n- **Date watching:** 2025-01-02\n- **Kinopoisk:** <https://k.ru/1>\n- **IMDb:** <https://imdb.com/t?season=2>\n- **Review:** ok\n\n## Dark (сезон 1): 9\n\n## Luca: 8\n\n- **IMDb:** <>\n";

    #[test]
    fn next_season_uses_the_latest_record() {
        let series = Autofill::Series(parse_watched(MOVIES, true));
        let values: HashMap<_, _> = series.values("Dark", "2026-12-26").into_iter().collect();
        assert_eq!(values["Season"], "3");
        assert_eq!(values["Score"], "8.5");
        assert_eq!(values["IMDb"], "https://imdb.com/t?season=3");
        assert_eq!(values["Date watching"], "2025-01-02");
        assert!(series.values("Luca", "2026-12-26").is_empty());
    }

    #[test]
    fn movies_are_watched_today() {
        let movies = Autofill::Movies(parse_watched(MOVIES, false));
        let values: HashMap<_, _> = movies.values("Luca", "2026-12-26").into_iter().collect();
        assert_eq!(values["Score"], "8");
        assert_eq!(values["IMDb"], "");
        assert_eq!(values["Date watching"], "2026-12-26");
    }

    #[test]
    fn authors_keep_the_english_name() {
        let mut authors = HashMap::new();
        collect_authors(
            "## Дюна (Герберт): 9\n\n- **Author's name in English:** Frank Herbert\n\n## Б (Герберт): 7\n\n## В ([нет]): 1\n",
            &mut authors,
        );
        assert_eq!(authors.len(), 1);
        assert_eq!(authors["Герберт"], "Frank Herbert");
    }
}
