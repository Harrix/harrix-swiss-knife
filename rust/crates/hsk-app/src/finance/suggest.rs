//! Category and description hints for the Finance entry form.

/// Up to three category names for `description`.
///
/// Past descriptions that contain the typed text win. Category names that share
/// a word with the text come next.
pub fn suggest_categories(
    description: &str,
    history: &[(String, String, i64)],
    category_names: &[String],
) -> Vec<String> {
    let query = normalize(description);
    if query.chars().count() < 3 {
        return Vec::new();
    }
    let mut scored: Vec<(String, f64)> = Vec::new();
    for (past, category, count) in history {
        if !category_names.iter().any(|name| name == category) {
            continue;
        }
        let score = text_score(&query, &normalize(past));
        if score < 0.45 {
            continue;
        }
        let weighted = score + (*count as f64).min(20.0) * 0.01;
        match scored.iter_mut().find(|(name, _)| name == category) {
            Some(slot) if weighted > slot.1 => slot.1 = weighted,
            Some(_) => {}
            None => scored.push((category.clone(), weighted)),
        }
    }
    for name in category_names {
        let score = text_score(&query, &normalize(name));
        if score < 0.7 {
            continue;
        }
        match scored.iter_mut().find(|(existing, _)| existing == name) {
            Some(slot) if score > slot.1 => slot.1 = score,
            Some(_) => {}
            None => scored.push((name.clone(), score)),
        }
    }
    scored.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    scored.into_iter().take(3).map(|(name, _)| name).collect()
}

/// Past descriptions that start with or contain `query`, starts-with first.
pub fn suggest_descriptions(query: &str, descriptions: &[String]) -> Vec<String> {
    let needle = normalize(query);
    if needle.is_empty() {
        return Vec::new();
    }
    // The text may be typed in the other keyboard layout.
    let swapped = crate::catalog::swap_keyboard_layout(&needle);
    let mut starts = Vec::new();
    let mut contains = Vec::new();
    for description in descriptions {
        let hay = normalize(description);
        if hay == needle {
            continue;
        }
        if hay.starts_with(&needle) || hay.starts_with(&swapped) {
            starts.push(description.clone());
        } else if hay.contains(&needle) || hay.contains(&swapped) {
            contains.push(description.clone());
        }
        if starts.len() + contains.len() >= 8 {
            break;
        }
    }
    starts.extend(contains);
    starts.truncate(6);
    starts
}

fn normalize(text: &str) -> String {
    text.trim().to_lowercase()
}

fn text_score(query: &str, past: &str) -> f64 {
    if past.is_empty() || query.is_empty() {
        return 0.0;
    }
    if past == query {
        return 1.0;
    }
    if past.starts_with(query) || query.starts_with(past) {
        return 0.86;
    }
    if past.contains(query) || query.contains(past) {
        return 0.7;
    }
    let query_tokens: Vec<&str> = query.split_whitespace().filter(|t| t.len() >= 3).collect();
    let past_tokens: Vec<&str> = past.split_whitespace().filter(|t| t.len() >= 3).collect();
    if query_tokens.is_empty() || past_tokens.is_empty() {
        return 0.0;
    }
    let hits = query_tokens
        .iter()
        .filter(|token| {
            past_tokens
                .iter()
                .any(|past| past.starts_with(*token) || token.starts_with(*past))
        })
        .count();
    hits as f64 / query_tokens.len() as f64
}

#[cfg(test)]
mod tests {
    use super::{suggest_categories, suggest_descriptions};

    #[test]
    fn history_and_names_suggest_categories() {
        let history = vec![
            ("Пятёрочка молоко".into(), "Food".into(), 4),
            ("Такси домой".into(), "Transport".into(), 2),
        ];
        let names = vec!["Food".into(), "Transport".into(), "Cafe".into()];
        let found = suggest_categories("пятёрочка", &history, &names);
        assert_eq!(found.first().map(String::as_str), Some("Food"));
        assert!(suggest_categories("ка", &history, &names).is_empty());
    }

    #[test]
    fn descriptions_prefer_prefix_matches() {
        let rows = vec!["Coffee beans".into(), "Iced coffee".into(), "Tea".into()];
        let found = suggest_descriptions("cof", &rows);
        assert_eq!(
            found,
            vec!["Coffee beans".to_string(), "Iced coffee".to_string()]
        );
        let found = suggest_descriptions("coffee", &rows);
        assert_eq!(found.first().map(String::as_str), Some("Coffee beans"));
        assert!(found.iter().any(|row| row == "Iced coffee"));
    }
}
