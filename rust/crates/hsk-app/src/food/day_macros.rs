//! Day and period macros helpers shared with the Python Food tracker.

use sha2::{Digest, Sha256};

/// One food-log row used for hashing and the AI day menu.
#[derive(Clone, Debug)]
pub struct DayLogLine {
    pub name: String,
    pub name_en: String,
    pub weight: Option<f64>,
    pub calories_per_100g: Option<f64>,
    pub is_drink: bool,
}

/// Parsed AI day analysis.
#[derive(Clone, Debug)]
pub struct DayMacrosResult {
    pub protein_g: f64,
    pub fat_g: f64,
    pub carb_g: f64,
    pub fiber_g: f64,
    pub kcal: f64,
    pub norm_protein_g: f64,
    pub norm_fat_g: f64,
    pub norm_carb_g: f64,
    pub norm_fiber_g: f64,
    pub norm_kcal: f64,
    pub verdict: String,
    pub notes: String,
    pub verdict_en: String,
    pub notes_en: String,
}

/// Parsed bilingual period advice.
#[derive(Clone, Debug)]
pub struct RangeMacrosResult {
    pub verdict: String,
    pub notes: String,
    pub verdict_en: String,
    pub notes_en: String,
}

/// Whether a saved analysis matches the current food log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayMacrosStatus {
    Missing,
    Ok,
    Stale,
}

impl DayMacrosStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Ok => "ok",
            Self::Stale => "stale",
        }
    }
}

/// Context-menu commands for a set of calendar days.
#[derive(Clone, Debug, Default)]
pub struct MacrosContextActions {
    #[allow(dead_code)]
    pub day_label: String,
    pub fill_count: usize,
    pub recalculate_count: usize,
    pub period_from: String,
    pub period_to: String,
}

/// SHA-256 of the day's log lines, matching Python `food_day_input_hash`.
pub fn food_day_input_hash(lines: &[DayLogLine]) -> String {
    let mut ordered = lines.to_vec();
    ordered.sort_by(|left, right| sort_key(left).cmp(&sort_key(right)));
    let payload = ordered
        .iter()
        .map(canonical_line)
        .collect::<Vec<_>>()
        .join("\n");
    hex_sha256(payload.as_bytes())
}

/// SHA-256 of `(date, token)` pairs for a period summary.
pub fn food_range_input_hash(day_hashes: &[(String, String)]) -> String {
    let mut ordered = day_hashes.to_vec();
    ordered.sort();
    let payload = ordered
        .iter()
        .map(|(day, digest)| format!("{day}\t{digest}"))
        .collect::<Vec<_>>()
        .join("\n");
    hex_sha256(payload.as_bytes())
}

/// Bind a day food-log hash to its fiber estimate.
pub fn range_day_hash_token(
    food_hash: &str,
    fiber_g: Option<f64>,
    norm_fiber_g: Option<f64>,
) -> String {
    match (fiber_g, norm_fiber_g) {
        (Some(fiber), Some(norm)) => format!("{food_hash}|{fiber:.1}|{norm:.1}"),
        _ => format!("{food_hash}|fiber-missing"),
    }
}

/// Compare a saved analysis with the current day hash.
pub fn resolve_day_macros_status(
    input_hash: Option<&str>,
    fiber_g: Option<f64>,
    norm_fiber_g: Option<f64>,
    current_hash: &str,
) -> DayMacrosStatus {
    let Some(saved) = input_hash else {
        return DayMacrosStatus::Missing;
    };
    if saved != current_hash || fiber_g.is_none() || norm_fiber_g.is_none() {
        DayMacrosStatus::Stale
    } else {
        DayMacrosStatus::Ok
    }
}

/// Food-log total button / context label for `status`.
pub fn day_macros_menu_label(status: DayMacrosStatus) -> &'static str {
    match status {
        DayMacrosStatus::Ok => "View macros",
        DayMacrosStatus::Stale => "Recalculate macros",
        DayMacrosStatus::Missing => "Analyze macros",
    }
}

/// Dates that still need analysis, in the same order.
pub fn days_needing_macros(days: &[String], statuses: &[(String, DayMacrosStatus)]) -> Vec<String> {
    days.iter()
        .filter(|day| {
            statuses
                .iter()
                .find(|(item, _)| item == *day)
                .map(|(_, status)| *status)
                .unwrap_or(DayMacrosStatus::Missing)
                != DayMacrosStatus::Ok
        })
        .cloned()
        .collect()
}

/// Unique calendar dates, skipping blanks and keeping first-seen order.
pub fn unique_calendar_days(values: &[String]) -> Vec<String> {
    let mut days = Vec::new();
    for raw in values {
        let day = raw.trim().chars().take(10).collect::<String>();
        if day.is_empty() || days.iter().any(|item| item == &day) {
            continue;
        }
        days.push(day);
    }
    days
}

/// Choose macros menu commands for `days`, plus an optional single-date command.
pub fn macros_context_actions(
    days: &[String],
    statuses: &[(String, DayMacrosStatus)],
    focused_day: &str,
) -> MacrosContextActions {
    let shown = unique_calendar_days(days);
    let needing = days_needing_macros(&shown, statuses);
    let focused = focused_day.trim().chars().take(10).collect::<String>();
    let day_label = if focused.is_empty() {
        String::new()
    } else {
        let status = statuses
            .iter()
            .find(|(item, _)| item == &focused)
            .map(|(_, status)| *status)
            .unwrap_or(DayMacrosStatus::Missing);
        day_macros_menu_label(status).to_string()
    };
    let (period_from, period_to) = if shown.len() > 1 {
        (
            shown.iter().min().cloned().unwrap_or_default(),
            shown.iter().max().cloned().unwrap_or_default(),
        )
    } else {
        (String::new(), String::new())
    };
    MacrosContextActions {
        day_label,
        fill_count: needing.len(),
        recalculate_count: shown.len(),
        period_from,
        period_to,
    }
}

/// Monday…Sunday ISO dates for the week containing `today`.
pub fn calendar_week_bounds(today: crate::soft_calendar::CivilDate) -> (String, String) {
    let monday = today.add_days(-(crate::soft_calendar::weekday_mon0(today) as i32));
    (monday.format(), monday.add_days(6).format())
}

/// Plain-text menu block for the day macros prompt.
pub fn format_day_menu_for_prompt(lines: &[DayLogLine], total_kcal: f64) -> String {
    let mut rows = Vec::new();
    for line in lines {
        let kcal = row_kcal(line.weight, line.calories_per_100g);
        let name = {
            let trimmed = line.name.trim();
            if trimmed.is_empty() {
                "(unnamed)"
            } else {
                trimmed
            }
        };
        let name_en = line.name_en.trim();
        let label = if name_en.is_empty() {
            name.to_string()
        } else {
            format!("{name} / {name_en}")
        };
        let weight = line
            .weight
            .map(|value| format!("{value} g"))
            .unwrap_or_else(|| "— g".into());
        let drink = if line.is_drink { "drink" } else { "food" };
        rows.push(format!("- {label}: {weight}, {kcal:.1} kcal ({drink})"));
    }
    let body = if rows.is_empty() {
        "(no food log rows)".into()
    } else {
        rows.join("\n")
    };
    format!("{body}\n\nTotal kcal (from log): {total_kcal:.1}")
}

/// Per-day macros block for the range prompt.
pub fn format_days_summary_for_range_prompt(analyses: &[super::db::DayMacros]) -> String {
    if analyses.is_empty() {
        return "(no day analyses)".into();
    }
    analyses
        .iter()
        .map(|row| {
            format!(
                "{}: P {:.0}/{:.0} g, F {:.0}/{:.0} g, C {:.0}/{:.0} g, {}, kcal {:.0}/{:.0}",
                row.date,
                row.protein_g,
                row.norm_protein_g,
                row.fat_g,
                row.norm_fat_g,
                row.carb_g,
                row.norm_carb_g,
                format_fiber_pair(row.fiber_g, row.norm_fiber_g),
                row.kcal,
                row.norm_kcal
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Parse AI day output: intake TSV, norms TSV, bilingual verdict/notes.
pub fn parse_day_macros_response(text: &str) -> Option<DayMacrosResult> {
    let lines = normalize_response_lines(text);
    let mut tsv_indices = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if line.is_empty() || line.starts_with("```") {
            continue;
        }
        if parse_tsv_floats(line).is_none() {
            continue;
        }
        tsv_indices.push(index);
        if tsv_indices.len() == 2 {
            break;
        }
    }
    if tsv_indices.len() < 2 {
        return None;
    }
    let intake = parse_tsv_floats(&lines[tsv_indices[0]])?;
    let norms = parse_tsv_floats(&lines[tsv_indices[1]])?;
    if intake.iter().chain(norms.iter()).any(|value| *value < 0.0) {
        return None;
    }
    let tail = lines[tsv_indices[1] + 1..]
        .iter()
        .filter(|line| !line.starts_with("```"))
        .cloned()
        .collect::<Vec<_>>();
    let bilingual = parse_bilingual_tail(&tail);
    Some(DayMacrosResult {
        protein_g: intake[0],
        fat_g: intake[1],
        carb_g: intake[2],
        fiber_g: intake[3],
        kcal: intake[4],
        norm_protein_g: norms[0],
        norm_fat_g: norms[1],
        norm_carb_g: norms[2],
        norm_fiber_g: norms[3],
        norm_kcal: norms[4],
        verdict: bilingual.verdict,
        notes: bilingual.notes,
        verdict_en: bilingual.verdict_en,
        notes_en: bilingual.notes_en,
    })
}

/// Parse bilingual period advice with no TSV lines.
pub fn parse_range_macros_response(text: &str) -> Option<RangeMacrosResult> {
    let lines = normalize_response_lines(text);
    let data_lines = lines
        .into_iter()
        .filter(|line| !line.starts_with("```"))
        .collect::<Vec<_>>();
    if data_lines.iter().all(|line| line.is_empty()) {
        return None;
    }
    let bilingual = parse_bilingual_tail(&data_lines);
    if bilingual.verdict.is_empty()
        && bilingual.verdict_en.is_empty()
        && bilingual.notes.is_empty()
        && bilingual.notes_en.is_empty()
    {
        return None;
    }
    Some(bilingual)
}

fn row_kcal(weight: Option<f64>, calories_per_100g: Option<f64>) -> f64 {
    match (weight, calories_per_100g) {
        (Some(weight), Some(kcal)) if kcal > 0.0 && weight > 0.0 => kcal * weight / 100.0,
        _ => 0.0,
    }
}

fn format_fiber_pair(fiber_g: Option<f64>, norm_fiber_g: Option<f64>) -> String {
    match (fiber_g, norm_fiber_g) {
        (Some(fiber), Some(norm)) => format!("Fi {fiber:.0}/{norm:.0} g"),
        _ => "Fi —".into(),
    }
}

fn canonical_line(line: &DayLogLine) -> String {
    [
        line.name.trim().to_string(),
        line.name_en.trim().to_string(),
        format_num(line.weight),
        format_num(line.calories_per_100g),
        if line.is_drink { "1" } else { "0" }.into(),
    ]
    .join("\t")
}

fn sort_key(line: &DayLogLine) -> (String, String, String, String, String) {
    (
        line.name.to_lowercase(),
        line.name_en.to_lowercase(),
        format_num(line.weight),
        format_num(line.calories_per_100g),
        if line.is_drink { "1" } else { "0" }.into(),
    )
}

fn format_num(value: Option<f64>) -> String {
    let Some(value) = value else {
        return String::new();
    };
    let text = format!("{value:.6}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn hex_sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn normalize_response_lines(text: &str) -> Vec<String> {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .split('\n')
        .map(|line| line.trim().to_string())
        .collect()
}

fn parse_tsv_floats(line: &str) -> Option<[f64; 5]> {
    let parts: Vec<&str> = line.split('\t').collect();
    if parts.len() < 5 {
        return None;
    }
    let mut values = [0.0; 5];
    for (index, part) in parts.iter().take(5).enumerate() {
        let raw = part.trim().replace(',', ".");
        if !is_float_token(&raw) {
            return None;
        }
        values[index] = raw.parse().ok()?;
    }
    Some(values)
}

fn is_float_token(raw: &str) -> bool {
    let mut chars = raw.chars();
    if matches!(chars.clone().next(), Some('-')) {
        chars.next();
    }
    let mut saw_digit = false;
    let mut saw_dot = false;
    for ch in chars {
        if ch.is_ascii_digit() {
            saw_digit = true;
            continue;
        }
        if ch == '.' && !saw_dot {
            saw_dot = true;
            continue;
        }
        return false;
    }
    saw_digit
}

fn parse_bilingual_tail(lines: &[String]) -> RangeMacrosResult {
    let mut verdict = String::new();
    let mut verdict_en = String::new();
    let mut section = "";
    let mut en_parts = Vec::new();
    let mut local_parts = Vec::new();
    let mut legacy_notes = Vec::new();
    for line in lines {
        let upper = line.to_uppercase();
        if upper.starts_with("VERDICT_EN:") {
            verdict_en = line["VERDICT_EN:".len()..].trim().to_string();
            continue;
        }
        if upper.starts_with("VERDICT:") && !upper.starts_with("VERDICT_EN:") {
            verdict = line["VERDICT:".len()..].trim().to_string();
            continue;
        }
        if upper == "EN:" || upper.starts_with("EN: ") {
            section = "en";
            let rest = line.get(3..).unwrap_or("").trim();
            if !rest.is_empty() {
                en_parts.push(rest.to_string());
            }
            continue;
        }
        if upper == "LOCAL:" || upper.starts_with("LOCAL: ") {
            section = "local";
            let rest = line.get(6..).unwrap_or("").trim();
            if !rest.is_empty() {
                local_parts.push(rest.to_string());
            }
            continue;
        }
        match section {
            "en" => en_parts.push(line.clone()),
            "local" => local_parts.push(line.clone()),
            _ => legacy_notes.push(line.clone()),
        }
    }
    let mut notes_en = en_parts.join("\n").trim().to_string();
    let mut notes = local_parts.join("\n").trim().to_string();
    if notes.is_empty() && notes_en.is_empty() && !legacy_notes.is_empty() {
        notes = legacy_notes.join("\n").trim().to_string();
        notes_en = notes.clone();
    }
    if verdict_en.is_empty() && !verdict.is_empty() {
        verdict_en = verdict.clone();
    }
    if verdict.is_empty() && !verdict_en.is_empty() {
        verdict = verdict_en.clone();
    }
    if notes_en.is_empty() && !notes.is_empty() {
        notes_en = notes.clone();
    }
    if notes.is_empty() && !notes_en.is_empty() {
        notes = notes_en.clone();
    }
    RangeMacrosResult {
        verdict,
        notes,
        verdict_en,
        notes_en,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        food_day_input_hash, food_range_input_hash, parse_day_macros_response,
        parse_range_macros_response, range_day_hash_token, resolve_day_macros_status, DayLogLine,
        DayMacrosStatus,
    };

    fn sample_lines() -> Vec<DayLogLine> {
        vec![
            DayLogLine {
                name: "Avocado".into(),
                name_en: "Avocado".into(),
                weight: Some(100.0),
                calories_per_100g: Some(160.0),
                is_drink: false,
            },
            DayLogLine {
                name: "Tea".into(),
                name_en: "Tea".into(),
                weight: Some(200.0),
                calories_per_100g: Some(1.0),
                is_drink: true,
            },
        ]
    }

    #[test]
    fn day_hash_matches_python() {
        assert_eq!(
            food_day_input_hash(&sample_lines()),
            "ecaa1f660f57244fd12e642fdf9b63915f7b36630fd02c6c74257b9acf804242"
        );
        assert_eq!(
            food_day_input_hash(&[]),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn range_hash_matches_python() {
        let food = food_day_input_hash(&sample_lines());
        assert_eq!(
            range_day_hash_token(&food, Some(12.0), Some(25.0)),
            format!("{food}|12.0|25.0")
        );
        assert_eq!(
            food_range_input_hash(&[
                (
                    "2026-12-01".into(),
                    range_day_hash_token("abc", Some(1.0), Some(2.0))
                ),
                ("2026-12-02".into(), range_day_hash_token("def", None, None)),
            ]),
            "6ff62f8082d6c6f90a8d1fe646a81bee62e757b17bd73c01c139330c383cb25b"
        );
    }

    #[test]
    fn stale_when_fiber_missing() {
        assert_eq!(
            resolve_day_macros_status(Some("abc"), None, Some(20.0), "abc"),
            DayMacrosStatus::Stale
        );
        assert_eq!(
            resolve_day_macros_status(Some("abc"), Some(10.0), Some(20.0), "abc"),
            DayMacrosStatus::Ok
        );
        assert_eq!(
            resolve_day_macros_status(None, None, None, "abc"),
            DayMacrosStatus::Missing
        );
    }

    #[test]
    fn parse_day_and_range_responses() {
        let parsed = parse_day_macros_response(
            "52.0\t65.5\t124.5\t18.0\t2196.7\n120\t70\t250\t30\t2200\nVERDICT: Good day\nVERDICT_EN: Good day EN\nLOCAL:\nEat more fiber\nEN:\nEat more vegetables",
        )
        .unwrap();
        assert_eq!(parsed.protein_g, 52.0);
        assert_eq!(parsed.fiber_g, 18.0);
        assert_eq!(parsed.verdict, "Good day");
        assert_eq!(parsed.notes_en, "Eat more vegetables");
        let range =
            parse_range_macros_response("VERDICT: Week ok\nLOCAL:\nKeep going\nEN:\nKeep going EN")
                .unwrap();
        assert_eq!(range.verdict, "Week ok");
        assert_eq!(range.notes_en, "Keep going EN");
    }
}
