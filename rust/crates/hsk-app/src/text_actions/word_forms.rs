//! Lemma normalization and AI word-form parsing for Russian and English.

use std::sync::OnceLock;

use regex::Regex;

/// Parsed AI reply about one word.
#[derive(Debug, Default, PartialEq)]
pub struct WordFormsReply {
    /// Forms of the word as the user typed it.
    pub forms: Vec<String>,
    /// The AI thinks there is no such word.
    pub unknown: bool,
    /// Forms of the corrected word, the word itself first.
    pub suggestion: Vec<String>,
}

/// Split an AI reply into typed-word forms, the unknown-word flag, and a correction.
///
/// A suggestion that only repeats the typed word is dropped together with the flag.
pub fn parse_word_forms_reply(text: &str, lemma: &str) -> WordFormsReply {
    let mut own = String::new();
    let mut corrected = String::new();
    let mut in_suggestion = false;
    let mut unknown = false;
    for line in text.lines() {
        if line.trim().starts_with("```") {
            continue;
        }
        let mut rest = line;
        if let Some(marker) = marker_re().captures(line) {
            unknown = true;
            if !marker[1].eq_ignore_ascii_case("SUGGESTION") {
                continue;
            }
            in_suggestion = true;
            rest = marker.get(2).map_or("", |found| found.as_str());
        }
        let target = if in_suggestion {
            &mut corrected
        } else {
            &mut own
        };
        target.push_str(rest);
        target.push('\n');
    }
    let suggestion = parse_russian_word_forms(&corrected, "");
    let repeats_input = suggestion
        .first()
        .is_some_and(|word| word.to_lowercase() == lemma.trim().to_lowercase());
    if repeats_input {
        return WordFormsReply {
            forms: suggestion,
            ..WordFormsReply::default()
        };
    }
    WordFormsReply {
        forms: parse_russian_word_forms(&own, lemma),
        unknown,
        suggestion,
    }
}

/// Lemma used when the AI left it out: ALL-CAPS becomes lowercase, other casing is kept.
fn normalize_russian_lemma_input(word: &str) -> String {
    let cleaned = word.trim().to_string();
    let letters: Vec<char> = cleaned.chars().filter(|ch| ch.is_alphabetic()).collect();
    if !letters.is_empty() && letters.iter().all(|ch| ch.is_uppercase()) {
        return cleaned.to_lowercase();
    }
    cleaned
}

/// Lemmas from a column of words. Blank lines are skipped; repeats keep the first casing.
pub fn split_lemmas(text: &str) -> Vec<String> {
    let mut lemmas = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for line in text.lines() {
        let word = line.trim();
        if word.is_empty() {
            continue;
        }
        if seen.insert(word.to_lowercase()) {
            lemmas.push(word.to_string());
        }
    }
    lemmas
}

/// Unique word forms from an AI response, first-seen order.
pub fn parse_russian_word_forms(text: &str, lemma: &str) -> Vec<String> {
    let mut forms = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut add = |candidate: &str| {
        let cleaned = candidate
            .trim()
            .trim_matches(|ch: char| ".,;:!?\"'`«»()[]{}".contains(ch))
            .to_string();
        if cleaned.is_empty() {
            return;
        }
        let key = cleaned.to_lowercase();
        if seen.contains(&key) {
            return;
        }
        if !word_token_re().is_match(&cleaned) {
            return;
        }
        seen.insert(key);
        forms.push(cleaned);
    };

    let mut cleaned = text.trim().to_string();
    if cleaned.starts_with("```") {
        cleaned = cleaned
            .lines()
            .filter(|line| !line.trim().starts_with("```"))
            .collect::<Vec<_>>()
            .join("\n");
    }
    for raw in cleaned.lines() {
        let line = bullet_re().replace(raw, "").trim().to_string();
        if line.is_empty() || line.starts_with('#') || line.ends_with(':') {
            continue;
        }
        for part in split_re().split(&line) {
            let token = part.trim();
            if token.is_empty() {
                continue;
            }
            if let Some(found) = word_token_re().find(token) {
                add(found.as_str());
            }
        }
    }
    let lemma_normalized = normalize_russian_lemma_input(lemma);
    if !lemma_normalized.is_empty() {
        add(&lemma_normalized);
    }
    forms
}

fn word_token_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[A-Za-zА-Яа-яЁё][A-Za-zА-Яа-яЁё\-']*$").expect("word token"))
}

fn bullet_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[\s]*(?:[-*•]|\d+[.)])\s+").expect("bullet"))
}

fn marker_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)^\s*`?#+\s*(UNKNOWN|SUGGESTION)\b`?\s*:?(.*)$").expect("marker")
    })
}

fn split_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[,;/|]+").expect("split"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEMMA: &str = "коммит";
    const GEN: &str = "коммита";
    const DAT: &str = "коммиту";
    const PL: &str = "коммиты";
    const GEN_PL: &str = "коммитов";
    const PIROG: &str = "пирог";
    const PIROG_TITLE: &str = "Пирог";
    const PIROG_UPPER: &str = "ПИРОГ";
    const ANTON: &str = "Антон";
    const ANTON_LOWER: &str = "антон";
    const ANTON_UPPER: &str = "АНТОН";
    const ANTON_GEN: &str = "Антона";

    #[test]
    fn normalize_lowers_all_caps() {
        assert_eq!(normalize_russian_lemma_input(PIROG_UPPER), PIROG);
        assert_eq!(normalize_russian_lemma_input(ANTON_UPPER), ANTON_LOWER);
        assert_eq!(normalize_russian_lemma_input(PIROG_TITLE), PIROG_TITLE);
        assert_eq!(normalize_russian_lemma_input(ANTON), ANTON);
        assert_eq!(
            normalize_russian_lemma_input(&format!("  {PIROG}  ")),
            PIROG
        );
    }

    #[test]
    fn parse_keeps_proper_name_capitalization_from_ai() {
        let forms = parse_russian_word_forms(&format!("{ANTON}\n{ANTON_GEN}\n"), ANTON_LOWER);
        assert_eq!(forms[0], ANTON);
        assert!(!forms.iter().any(|item| item == ANTON_LOWER));
        assert!(forms.iter().any(|item| item == ANTON_GEN));
    }

    #[test]
    fn parse_prefers_ai_casing_over_typed_lemma() {
        let pirog_gen = format!("{PIROG}а");
        let forms = parse_russian_word_forms(&format!("{PIROG}\n{pirog_gen}\n"), PIROG_TITLE);
        assert_eq!(forms[0], PIROG);
        assert!(!forms.iter().any(|item| item == PIROG_TITLE));
        assert!(forms.iter().any(|item| item == &pirog_gen));
    }

    #[test]
    fn parse_ignores_noise_and_strips_bullets() {
        let noisy = format!("Forms:\n{LEMMA}!\n# note\n123\n");
        assert_eq!(parse_russian_word_forms(&noisy, LEMMA), vec![LEMMA]);
        let text = format!("```text\n- {LEMMA}\n1. {GEN}\n{DAT}, {PL}\n{GEN_PL}\n```\n");
        assert_eq!(
            parse_russian_word_forms(&text, LEMMA),
            vec![LEMMA, GEN, DAT, PL, GEN_PL]
        );
    }

    #[test]
    fn parse_keeps_english_forms() {
        let forms = parse_russian_word_forms("Photoshop\nPhotoshops\n", "photoshop");
        assert_eq!(forms, vec!["Photoshop", "Photoshops"]);
    }

    #[test]
    fn parse_keeps_abbreviation_case_from_ai() {
        assert_eq!(
            parse_russian_word_forms("API\nAPIs\n", "api"),
            vec!["API", "APIs"]
        );
    }

    #[test]
    fn reply_for_a_known_word_has_no_warning() {
        let reply = parse_word_forms_reply("AI\n", "ai");
        assert_eq!(reply.forms, vec!["AI"]);
        assert!(!reply.unknown && reply.suggestion.is_empty());
        let reply =
            parse_word_forms_reply("photoshop\n#UNKNOWN\n#SUGGESTION\nPhotoshop", "photoshop");
        assert_eq!(reply.forms, vec!["Photoshop"]);
        assert!(!reply.unknown && reply.suggestion.is_empty());
    }

    #[test]
    fn reply_reads_unknown_word_and_correction() {
        let text = "```\ncomit\ncomits\n#UNKNOWN\n#SUGGESTION\ncommit\ncommits\n```";
        let reply = parse_word_forms_reply(text, "comit");
        assert_eq!(reply.forms, vec!["comit", "comits"]);
        assert!(reply.unknown);
        assert_eq!(reply.suggestion, vec!["commit", "commits"]);
        let inline = parse_word_forms_reply("comit\n# Suggestion: commit\ncommits", "comit");
        assert_eq!(inline.suggestion, vec!["commit", "commits"]);
        let hopeless = parse_word_forms_reply("qzxv\n#UNKNOWN\n", "qzxv");
        assert_eq!(hopeless.forms, vec!["qzxv"]);
        assert!(hopeless.unknown && hopeless.suggestion.is_empty());
    }

    #[test]
    fn parse_skips_colon_headings() {
        assert_eq!(
            parse_russian_word_forms("Forms:\nPhotoshop\n", "Photoshop"),
            vec!["Photoshop"]
        );
    }

    #[test]
    fn split_lemmas_keeps_a_column_and_drops_repeats() {
        assert_eq!(
            split_lemmas("ибупрофен\n\nбольновато\nИбупрофен\n"),
            vec!["ибупрофен", "больновато"]
        );
        assert!(split_lemmas("  \n").is_empty());
    }
}
