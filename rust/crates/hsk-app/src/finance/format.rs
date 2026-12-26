//! Finance amount formatting matching Python `apps/finance/number_utils.py`.

use harrix_rslib::text::{clean_number_text, try_evaluate_arithmetic_expression};

const SUBSCRIPT: [char; 10] = ['₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'];
const NBSP: char = '\u{00a0}';

/// Format amount with space thousands and subscript decimals.
pub fn format_amount(value: f64, always_decimals: bool, decimals: usize) -> String {
    let negative = value.is_sign_negative() && value != 0.0;
    let num = value.abs();
    let places = decimals.clamp(2, 6);
    let num_str = format!("{num:.places$}");
    let (integer_part, decimal_part) = num_str.split_once('.').unwrap_or((num_str.as_str(), ""));
    let mut formatted_integer = String::new();
    for (i, digit) in integer_part.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            formatted_integer.insert(0, ' ');
        }
        formatted_integer.insert(0, digit);
    }
    let formatted = if !always_decimals && (num - num.round()).abs() < 10f64.powi(-(places as i32))
    {
        formatted_integer
    } else {
        let sub: String = decimal_part
            .chars()
            .map(|ch| {
                ch.to_digit(10)
                    .and_then(|d| SUBSCRIPT.get(d as usize).copied())
                    .unwrap_or(ch)
            })
            .collect();
        format!("{formatted_integer}.{sub}")
    };
    if negative {
        format!("-{formatted}")
    } else {
        formatted
    }
}

/// `amount` + NBSP + symbol.
pub fn with_currency(amount_text: &str, currency_symbol: &str) -> String {
    let amount = amount_text.trim_end();
    let symbol = currency_symbol.trim();
    if symbol.is_empty() {
        amount.to_string()
    } else {
        format!("{amount}{NBSP}{symbol}")
    }
}

/// Formatted amount with currency.
pub fn format_amount_with_currency(value: f64, currency_symbol: &str) -> String {
    with_currency(&format_amount(value, true, 2), currency_symbol)
}

/// Parse a typed amount, accepting expressions via `harrix-rslib`.
pub fn parse_amount(text: &str) -> Option<f64> {
    let cleaned = clean_number_text(text).replace(',', ".");
    if cleaned.is_empty() {
        return None;
    }
    if let Ok(value) = cleaned.parse::<f64>() {
        return Some(value);
    }
    try_evaluate_arithmetic_expression(&cleaned).0
}

/// Round major units to minor units.
pub fn major_to_minor(amount_major: f64, subdivision: i64) -> i64 {
    let scale = if subdivision > 0 { subdivision } else { 1 };
    (amount_major * scale as f64).round() as i64
}

/// Convert minor units to major units.
pub fn minor_to_major(amount_minor: i64, subdivision: i64) -> f64 {
    let scale = if subdivision > 0 { subdivision } else { 1 };
    amount_minor as f64 / scale as f64
}

/// Stored rates are currency→USD; tables and charts show USD per 1 currency inverted to currency per USD.
pub fn display_rate(stored: f64) -> f64 {
    if stored == 0.0 {
        0.0
    } else {
        1.0 / stored
    }
}

/// Comma thousands with two decimals, matching Python account balance labels.
pub fn format_comma_amount(value: f64) -> String {
    let negative = value.is_sign_negative() && value != 0.0;
    let num = value.abs();
    let num_str = format!("{num:.2}");
    let (integer_part, decimal_part) = num_str.split_once('.').unwrap_or((num_str.as_str(), "00"));
    let mut formatted_integer = String::new();
    for (i, digit) in integer_part.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            formatted_integer.insert(0, ',');
        }
        formatted_integer.insert(0, digit);
    }
    let formatted = format!("{formatted_integer}.{decimal_part}");
    if negative {
        format!("-{formatted}")
    } else {
        formatted
    }
}

/// Rounded value with comma thousands and no decimals.
pub fn format_comma_whole(value: f64) -> String {
    let text = format_comma_amount(value.round());
    text.trim_end_matches(".00").to_string()
}
