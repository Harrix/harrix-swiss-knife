//! Placeholders of a Markdown template: `{{Name:type@Link#1024:Default}}`.
//!
//! Python counterpart: `template_parser.py`.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;

use crate::soft_calendar::CivilDate;

pub type Values = HashMap<String, String>;

/// Link that fills a combobox with the folders of `path_target`.
pub const LINK_SUBFOLDERS: &str = "subfolders";
/// Link that marks the name of a note folder.
pub const LINK_NOTE_NAME: &str = "note_name";
/// Link that adds the button which appends a short address to the note name.
pub const LINK_APPEND_TO_NOTE_NAME: &str = "append_to_note_name";

static PLACEHOLDER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\{\{([^:{}]+):([^:{}@]+)(?:@([^:{}]+))?(?::([^{}]+))?\}\}").expect("placeholder")
});
static IMAGE_LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"!\[[^\]]*\]\(([^)]+)\)").expect("image link"));
static ENTRY_HEADING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^(#{2,3})[ \t]+").expect("entry heading"));

/// One field of a template form.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TemplateField {
    pub name: String,
    pub kind: String,
    pub default: Option<String>,
    pub options: Vec<String>,
    pub link: Option<String>,
    /// The template asks to optimize the images of this field.
    pub optimize: bool,
    pub max_size: Option<i32>,
    /// Image field whose file names give the date.
    pub date_from: Option<String>,
    /// Every new image changes the date, not only an empty one.
    pub date_overwrite: bool,
}

impl TemplateField {
    pub fn new(name: &str, kind: &str) -> Self {
        Self {
            name: name.into(),
            kind: kind.into(),
            ..Default::default()
        }
    }

    pub fn is_images(&self) -> bool {
        matches!(self.kind.as_str(), "image" | "images")
    }

    pub fn has_link(&self, link: &str) -> bool {
        self.link.as_deref() == Some(link)
    }

    /// Text of a new form.
    pub fn default_text(&self) -> String {
        match (self.kind.as_str(), &self.default) {
            ("date", Some(text)) if CivilDate::parse(text).is_some() => text.clone(),
            // The date comes from the images later, so nothing is assumed.
            ("date", _) if self.date_from.is_some() => String::new(),
            ("date", _) => CivilDate::today().format(),
            ("int" | "float", None) => "0".into(),
            (_, Some(text)) => text.clone(),
            (_, None) => String::new(),
        }
    }

    fn from_placeholder(caps: &regex::Captures) -> Self {
        let part = |index: usize| {
            caps.get(index)
                .map(|found| found.as_str().trim().to_string())
                .filter(|text| !text.is_empty())
        };
        let mut kind = part(2).unwrap_or_default().to_lowercase();
        let mut link = part(3);
        if let Some((base, size)) = kind.clone().split_once('#') {
            if matches!(base, "image" | "images") {
                kind = base.to_string();
                link = link.or_else(|| Some(format!("#{}", size.trim())));
            }
        }
        let mut field = Self {
            name: part(1).unwrap_or_default(),
            kind,
            default: part(4),
            ..Default::default()
        };
        match field.kind.as_str() {
            "date" => {
                let raw = link.unwrap_or_default();
                field.date_overwrite = raw.ends_with('!');
                let name = raw.trim_end_matches('!').trim();
                field.date_from = (!name.is_empty()).then(|| name.to_string());
            }
            "image" | "images" => {
                let raw = link.unwrap_or_default();
                let (name, size) = raw.split_once('#').unwrap_or((&raw, ""));
                field.max_size = size.trim().parse().ok();
                field.optimize = field.max_size.is_some();
                field.link = (!name.trim().is_empty()).then(|| name.trim().to_string());
            }
            _ => field.link = link,
        }
        field
    }
}

/// Fields of a template in the order of their first use.
pub fn parse_template(template: &str) -> Vec<TemplateField> {
    let mut seen = HashSet::new();
    PLACEHOLDER
        .captures_iter(template)
        .map(|caps| TemplateField::from_placeholder(&caps))
        .filter(|field| !field.name.is_empty() && seen.insert(field.name.clone()))
        .collect()
}

/// Put values into a template. A line without any value is dropped.
pub fn fill_template(template: &str, values: &Values) -> String {
    let value = |name: &str| values.get(name).map_or("", String::as_str);
    let mut lines = Vec::new();
    for line in template.trim_end().split('\n') {
        let fields: Vec<TemplateField> = PLACEHOLDER
            .captures_iter(line)
            .map(|caps| TemplateField::from_placeholder(&caps))
            .collect();
        let filled =
            |field: &TemplateField| field.kind == "bool" || !value(&field.name).trim().is_empty();
        if !fields.is_empty() && !fields.iter().any(filled) {
            continue;
        }
        let text = PLACEHOLDER.replace_all(line, |caps: &regex::Captures| {
            let field = TemplateField::from_placeholder(caps);
            let text = value(&field.name);
            let start = caps.get(0).map_or(0, |found| found.start());
            match field.kind.as_str() {
                "multiline" => format_multiline(text, &line[..start]),
                "images" => split_paths(text)
                    .map(|path| format!("![{}]({path})", value("Title").trim()))
                    .collect::<Vec<_>>()
                    .join("\n"),
                _ => text.to_string(),
            }
        });
        lines.push(text.into_owned());
    }
    lines.join("\n")
}

/// Paths of an `images` or `files` value.
pub fn split_paths(value: &str) -> impl Iterator<Item = &str> {
    value
        .split(',')
        .map(str::trim)
        .filter(|path| !path.is_empty())
}

/// Every line becomes a paragraph; in a list item the paragraphs get its indent.
fn format_multiline(value: &str, prefix: &str) -> String {
    let marker = prefix.trim_start();
    let indent = if marker.starts_with("- ") || marker.starts_with("-\t") {
        "  "
    } else {
        ""
    };
    let mut lines = value
        .trim()
        .lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty());
    let mut text = lines.next().unwrap_or_default().to_string();
    for line in lines {
        text.push_str("\n\n");
        text.push_str(indent);
        text.push_str(line);
    }
    text
}

/// Entry of a file with several filled templates.
#[derive(Clone, Debug, PartialEq)]
pub struct TemplateBlock {
    pub title: String,
    pub text: String,
    pub start: usize,
    pub end: usize,
}

/// Split a note into blocks that start with the heading level of the template.
pub fn split_entries(content: &str, template: &str) -> Vec<TemplateBlock> {
    let level = if template.starts_with("### ") {
        3
    } else if template.starts_with("## ") {
        2
    } else {
        return Vec::new();
    };
    let headings: Vec<(usize, usize)> = ENTRY_HEADING
        .captures_iter(content)
        .filter_map(|caps| Some((caps.get(0)?.start(), caps.get(1)?.len())))
        .collect();
    let mut blocks = Vec::new();
    for (index, &(start, own_level)) in headings.iter().enumerate() {
        if own_level != level {
            continue;
        }
        let end = headings[index + 1..]
            .iter()
            .find(|(_, next)| *next <= level)
            .map_or(content.len(), |(at, _)| *at);
        let text = content[start..end].trim_end().to_string();
        let title = text.lines().next().unwrap_or_default();
        let title = title.trim_start_matches('#').trim().to_string();
        // The table of contents has a heading of the same level.
        if title == "Содержание" || title == "Contents" {
            continue;
        }
        blocks.push(TemplateBlock {
            title,
            text,
            start,
            end,
        });
    }
    blocks
}

/// Line of a template for the way back, from a note to values.
enum Pattern {
    Blank,
    Text(String),
    /// A single line. The names belong to the groups in their order.
    Line(Regex, Vec<String>),
    /// A text of several paragraphs after a prefix.
    Multiline(String, String),
    Images(String),
}

/// Read the values back from a filled template. `None` when the text has another structure.
///
/// Lines without values may be missing, and the number of blank lines does not matter,
/// so notes stay readable after "Beautify MD".
pub fn parse_block(template: &str, block: &str) -> Option<Values> {
    let fields = parse_template(template);
    let patterns: Vec<Pattern> = template
        .trim_end()
        .split('\n')
        .map(line_pattern)
        .collect::<Option<_>>()?;
    let lines: Vec<&str> = block.trim().lines().collect();
    let mut found = match_lines(&patterns, &lines, &Values::new())?;
    if found.is_empty() {
        return None;
    }
    for field in fields {
        found.entry(field.name).or_default();
    }
    Some(found)
}

fn line_pattern(line: &str) -> Option<Pattern> {
    if line.trim().is_empty() {
        return Some(Pattern::Blank);
    }
    let placeholders: Vec<_> = PLACEHOLDER
        .captures_iter(line)
        .filter_map(|caps| Some((caps.get(0)?.range(), TemplateField::from_placeholder(&caps))))
        .collect();
    let Some((first, field)) = placeholders.first() else {
        return Some(Pattern::Text(line.trim_end().to_string()));
    };
    if placeholders.len() == 1 && line[first.end..].trim().is_empty() {
        let prefix = line[..first.start].to_string();
        match field.kind.as_str() {
            "multiline" => return Some(Pattern::Multiline(prefix, field.name.clone())),
            "images" if prefix.trim().is_empty() => {
                return Some(Pattern::Images(field.name.clone()));
            }
            _ => {}
        }
    }
    let mut pattern = String::from("^");
    let mut names = Vec::new();
    let mut last = 0;
    for (range, field) in &placeholders {
        pattern.push_str(&regex::escape(&line[last..range.start]));
        pattern.push_str(match field.kind.as_str() {
            "image" => r"([^)]*)",
            "float" | "int" => r"([\d.,]*)",
            "date" => r"((?:\d{4}-\d{2}-\d{2})?)",
            "bool" => r"((?i:true|false))",
            "coordinates" => r"((?:[+-]?\d+(?:\.\d+)?,\s*[+-]?\d+(?:\.\d+)?)?)",
            _ if line[range.end..].starts_with('>') => r"([^>]*)",
            _ => r"(.*)",
        });
        names.push(field.name.clone());
        last = range.end;
    }
    pattern.push_str(&regex::escape(line[last..].trim_end()));
    pattern.push_str(r"\s*$");
    Some(Pattern::Line(Regex::new(&pattern).ok()?, names))
}

/// Match all `lines`. Lines of the template with fields are optional.
fn match_lines(patterns: &[Pattern], lines: &[&str], known: &Values) -> Option<Values> {
    let blank = lines
        .iter()
        .take_while(|line| line.trim().is_empty())
        .count();
    let lines = &lines[blank..];
    let Some((pattern, rest)) = patterns.split_first() else {
        return lines.is_empty().then(|| known.clone());
    };
    let present = match pattern {
        Pattern::Blank => None,
        Pattern::Text(text) => {
            // A fixed line has no value, so it must be there.
            return (lines.first()?.trim_end() == text)
                .then(|| match_lines(rest, &lines[1..], known))?;
        }
        Pattern::Line(regex, names) => lines
            .first()
            .and_then(|line| with_groups(regex, names, line, known))
            .and_then(|values| match_lines(rest, &lines[1..], &values)),
        Pattern::Images(name) => {
            let count = lines
                .iter()
                .take_while(|line| line.trim().is_empty() || is_image_line(line))
                .count();
            let paths: Vec<&str> = lines[..count]
                .iter()
                .flat_map(|line| IMAGE_LINK.captures_iter(line))
                .filter_map(|caps| caps.get(1))
                .map(|path| path.as_str().trim())
                .collect();
            if paths.is_empty() {
                None
            } else {
                let values = with_value(known, name, paths.join(","));
                match_lines(rest, &lines[count..], &values)
            }
        }
        Pattern::Multiline(prefix, name) => lines
            .first()
            .and_then(|line| line.strip_prefix(prefix.trim_end()))
            .and_then(|first| {
                // The shortest text after which the rest of the template fits.
                (1..=lines.len()).find_map(|count| {
                    let mut text = vec![first.trim()];
                    text.extend(lines[1..count].iter().map(|line| line.trim()));
                    text.retain(|line| !line.is_empty());
                    let values = with_value(known, name, text.join("\n"));
                    match_lines(rest, &lines[count..], &values)
                })
            }),
    };
    present.or_else(|| match_lines(rest, lines, known))
}

fn is_image_line(line: &str) -> bool {
    IMAGE_LINK.is_match(line) && IMAGE_LINK.replace_all(line, "").trim().is_empty()
}

fn with_value(known: &Values, name: &str, value: String) -> Values {
    let mut values = known.clone();
    values.insert(name.to_string(), value);
    values
}

/// Values of one line. A repeated field must have the same value everywhere.
fn with_groups(regex: &Regex, names: &[String], line: &str, known: &Values) -> Option<Values> {
    let caps = regex.captures(line)?;
    let mut values = known.clone();
    for (index, name) in names.iter().enumerate() {
        let value = caps.get(index + 1)?.as_str().trim().to_string();
        let old = values.entry(name.clone()).or_insert_with(|| value.clone());
        if *old != value {
            return None;
        }
    }
    Some(values)
}

/// ISO date in the name of an image file.
pub fn date_from_file_name(stem: &str) -> Option<String> {
    static DATES: LazyLock<[Regex; 4]> = LazyLock::new(|| {
        [
            r"^(\d{4})-(\d{2})-(\d{2})",
            r"(\d{4})-(\d{2})-(\d{2})",
            r"(\d{4})\.(\d{2})\.(\d{2})",
            r"(\d{4})(\d{2})(\d{2})",
        ]
        .map(|pattern| Regex::new(pattern).expect("date"))
    });
    DATES.iter().find_map(|pattern| {
        let caps = pattern.captures(stem)?;
        let date = CivilDate::parse(&format!("{}-{}-{}", &caps[1], &caps[2], &caps[3]))?;
        (1900..=2100).contains(&date.year).then(|| date.format())
    })
}

/// Lowercase file name part: other symbols become `_`.
pub fn slug(text: &str) -> String {
    let words: Vec<String> = text
        .to_lowercase()
        .split(|ch: char| !ch.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(ToOwned::to_owned)
        .collect();
    words.join("_").chars().take(200).collect()
}

/// `base` of files named `base_01`, `base_02`.
pub fn numbered_base(stem: &str) -> &str {
    match stem.rsplit_once('_') {
        Some((base, number))
            if !base.is_empty()
                && number.len() >= 2
                && number.chars().all(|ch| ch.is_ascii_digit()) =>
        {
            base
        }
        _ => stem,
    }
}

/// Whether AI may fill the field: it is empty, zero, or still has the default number.
pub fn is_ai_candidate(field: &TemplateField, value: &str) -> bool {
    let excluded = matches!(
        field.kind.as_str(),
        "image" | "images" | "file" | "files" | "bool" | "date"
    );
    if excluded || field.name == "Review" {
        return false;
    }
    let value = value.trim();
    if value.is_empty() {
        return true;
    }
    if !matches!(field.kind.as_str(), "int" | "float") {
        return false;
    }
    let number = |text: &str| text.trim().replace(',', ".").parse::<f64>().ok();
    match number(value) {
        Some(current) => {
            current == 0. || field.default.as_deref().and_then(number) == Some(current)
        }
        None => false,
    }
}

/// Values from the JSON answer of AI. The review is always written by hand.
pub fn parse_ai_values(answer: &str) -> Result<Values, String> {
    let cleaned = answer.trim();
    let cleaned = match cleaned.strip_prefix("```") {
        Some(rest) => {
            let body = rest.split_once('\n').map_or(rest, |(_, body)| body);
            body.trim_end().trim_end_matches("```").trim()
        }
        None => cleaned,
    };
    if cleaned.is_empty() {
        return Err("Empty response from BotHub.".into());
    }
    let json: serde_json::Value =
        serde_json::from_str(cleaned).map_err(|err| format!("Invalid JSON from BotHub: {err}"))?;
    let object = json
        .as_object()
        .ok_or("BotHub response must be a JSON object.")?;
    Ok(object
        .iter()
        .filter(|(key, value)| *key != "Review" && !value.is_null())
        .map(|(key, value)| {
            let text = value
                .as_str()
                .map_or_else(|| value.to_string(), ToOwned::to_owned);
            (key.clone(), text)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const COFFEE: &str = "# {{Title:line@note_name}}: {{Score:float:5}}\n\n{{Images:images#1024}}\n\n_{{Title:line}}_\n\n- **City:** {{City:line@subfolders}}\n- **Address:** {{Address:line@append_to_note_name}}\n- **Web:** <{{Web:url}}>\n- **Date:** {{Date:date@Images!}}\n- **Review:** {{Review:multiline}}";
    const BOOK: &str = "## {{Title:line}} ({{Author:line}}): {{Score:float:10}}\n\n- **URL:** <{{URL:url}}>\n- **Review:** {{Review:multiline}}\n- **Annotation:** {{Annotation:multiline}}";

    fn values(pairs: &[(&str, &str)]) -> Values {
        pairs
            .iter()
            .map(|(name, value)| ((*name).to_string(), (*value).to_string()))
            .collect()
    }

    #[test]
    fn placeholders_become_fields() {
        let fields = parse_template(COFFEE);
        assert_eq!(fields.len(), 8);
        assert!(fields[0].has_link(LINK_NOTE_NAME));
        assert_eq!(fields[1].default.as_deref(), Some("5"));
        assert!(fields[2].optimize && fields[2].link.is_none());
        assert_eq!(fields[2].max_size, Some(1024));
        assert_eq!(fields[6].date_from.as_deref(), Some("Images"));
        assert!(fields[6].date_overwrite);
        assert_eq!(fields[6].default_text(), "");
        let linked = &parse_template("{{Cover:image@Title#800}}")[0];
        assert_eq!(linked.link.as_deref(), Some("Title"));
        assert_eq!(linked.max_size, Some(800));
    }

    #[test]
    fn filled_note_can_be_read_back() {
        let source = values(&[
            ("Title", "Surf"),
            ("Score", "4.5"),
            ("Images", "img/a.avif,img/b.avif"),
            ("City", "Moscow"),
            ("Review", "One\n\nTwo\n- three"),
        ]);
        let filled = fill_template(COFFEE, &source);
        assert_eq!(
            filled,
            "# Surf: 4.5\n\n![Surf](img/a.avif)\n![Surf](img/b.avif)\n\n_Surf_\n\n- **City:** Moscow\n- **Review:** One\n\n  Two\n\n  - three"
        );
        let parsed = parse_block(COFFEE, &filled).unwrap();
        assert_eq!(parsed["Images"], "img/a.avif,img/b.avif");
        assert_eq!(parsed["Review"], "One\nTwo\n- three");
        assert_eq!(parsed["Web"], "");
        // The next save gives the same note.
        assert_eq!(fill_template(COFFEE, &parsed), filled);
    }

    #[test]
    fn two_long_texts_are_separated() {
        let source = values(&[
            ("Title", "Dune (part 1)"),
            ("Author", "Herbert"),
            ("Score", "9"),
            ("Review", "Good\nLong"),
            ("Annotation", "About\nsand"),
        ]);
        let parsed = parse_block(BOOK, &fill_template(BOOK, &source)).unwrap();
        assert_eq!(parsed["Title"], "Dune (part 1)");
        assert_eq!(parsed["Author"], "Herbert");
        assert_eq!(parsed["Review"], "Good\nLong");
        assert_eq!(parsed["Annotation"], "About\nsand");
    }

    #[test]
    fn other_text_is_not_an_entry() {
        assert!(parse_block(BOOK, "## Notes\n\nSome text").is_none());
        assert!(parse_block(BOOK, "## A (B): 9\n\n- **URL:** <>\n\nExtra text").is_none());
        assert!(parse_block(COFFEE, "# Surf: 5\n\n_Other_\n\n- **City:** Moscow").is_none());
    }

    #[test]
    fn entries_end_at_the_next_heading() {
        let content = "# 2026\n\n## A (B): 9\n\ntext\n\n### Part\n\n## C (D): 8\n";
        let blocks = split_entries(content, BOOK);
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].title, "A (B): 9");
        assert!(blocks[0].text.ends_with("### Part"));
        assert_eq!(blocks[1].end, content.len());
    }

    #[test]
    fn file_names_give_dates_and_bases() {
        assert_eq!(
            date_from_file_name("2026-12-03 cafe").as_deref(),
            Some("2026-12-03")
        );
        assert_eq!(
            date_from_file_name("IMG_20261203_101500").as_deref(),
            Some("2026-12-03")
        );
        assert_eq!(date_from_file_name("photo 99999999"), None);
        assert_eq!(slug("  Кафе «Surf», 2!"), "кафе_surf_2");
        assert_eq!(numbered_base("surf_02"), "surf");
        assert_eq!(numbered_base("2026-12-03"), "2026-12-03");
    }

    #[test]
    fn ai_fills_only_untouched_fields() {
        let fields = parse_template(COFFEE);
        assert!(is_ai_candidate(&fields[0], ""));
        assert!(is_ai_candidate(&fields[1], "5"));
        assert!(!is_ai_candidate(&fields[1], "4,5"));
        assert!(!is_ai_candidate(&fields[7], ""));
        let parsed =
            parse_ai_values("```json\n{\"Title\":\"Cafe\",\"Score\":4,\"Review\":\"no\"}\n```")
                .unwrap();
        assert_eq!(parsed, values(&[("Title", "Cafe"), ("Score", "4")]));
    }
}
