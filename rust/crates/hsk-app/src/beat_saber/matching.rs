//! Loose text comparison for song titles, packs and artists.

use unicode_normalization::{char::is_combining_mark, UnicodeNormalization as _};

/// Letters and digits only, without case and accents.
///
/// `&` counts as "and", so "Blood Sweat & Tears" matches "Blood, Sweat and Tears".
pub fn norm_text(value: &str) -> String {
    value
        .replace('&', " and ")
        .nfkd()
        .filter(|ch| !is_combining_mark(*ch))
        .flat_map(char::to_lowercase)
        .filter(char::is_ascii_alphanumeric)
        .collect()
}

/// Similarity from 0 to 1, as Python `difflib.SequenceMatcher(None, a, b).ratio()`.
pub fn ratio(left: &str, right: &str) -> f64 {
    let left: Vec<char> = left.chars().collect();
    let right: Vec<char> = right.chars().collect();
    let total = left.len() + right.len();
    if total == 0 {
        return 1.0;
    }
    2.0 * matching_chars(&left, &right) as f64 / total as f64
}

/// Characters in the longest common block, plus the same on both sides of it.
fn matching_chars(left: &[char], right: &[char]) -> usize {
    let (mut best_left, mut best_right, mut size) = (0, 0, 0);
    let mut lengths = vec![0; right.len() + 1];
    for (i, a) in left.iter().enumerate() {
        let mut diagonal = 0;
        for (j, b) in right.iter().enumerate() {
            let above = lengths[j + 1];
            lengths[j + 1] = if a == b { diagonal + 1 } else { 0 };
            diagonal = above;
            if lengths[j + 1] > size {
                size = lengths[j + 1];
                best_left = i + 1 - size;
                best_right = j + 1 - size;
            }
        }
    }
    if size == 0 {
        return 0;
    }
    size + matching_chars(&left[..best_left], &right[..best_right])
        + matching_chars(&left[best_left + size..], &right[best_right + size..])
}

#[cfg(test)]
mod tests {
    use super::{norm_text, ratio};

    #[test]
    fn accents_signs_and_case_do_not_matter() {
        assert_eq!(norm_text("Blood Sweat & Tears"), "bloodsweatandtears");
        assert_eq!(norm_text("ROSÉ — APT."), "roseapt");
        assert_eq!(norm_text("初音ミク"), "");
    }

    #[test]
    fn ratio_equals_difflib() {
        assert!((ratio("atomosphere", "atmosphere") - 20.0 / 21.0).abs() < 1e-9);
        assert!((ratio("abcd", "bcde") - 0.75).abs() < 1e-9);
        assert_eq!(ratio("abc", "xyz"), 0.0);
        assert_eq!(ratio("", ""), 1.0);
    }
}
