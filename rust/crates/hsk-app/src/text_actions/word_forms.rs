//! Lemma normalization and AI word-form parsing for Russian and English.

use std::sync::OnceLock;

use regex::Regex;

/// ALL-CAPS input becomes lowercase; other casing is kept.
pub fn normalize_russian_lemma_input(word: &str) -> String {
    let cleaned = word.trim().to_string();
    let letters: Vec<char> = cleaned.chars().filter(|ch| ch.is_alphabetic()).collect();
    if !letters.is_empty() && letters.iter().all(|ch| ch.is_uppercase()) {
        return cleaned.to_lowercase();
    }
    cleaned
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
    fn parse_skips_colon_headings() {
        assert_eq!(
            parse_russian_word_forms("Forms:\nPhotoshop\n", "Photoshop"),
            vec!["Photoshop"]
        );
    }
}
