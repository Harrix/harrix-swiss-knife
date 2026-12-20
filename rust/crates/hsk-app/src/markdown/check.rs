//! Check MD — Python `OnCheckMd` parity.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use gpui_kit::*;

use crate::dev::dialogs::{self, CheckItem, DialogResult};

use super::{is_g_md, rglob_md, show_bg};

const RULES: &[(&str, &str)] = &[
    ("H001", "Presence of a space in the Markdown file name"),
    (
        "H002",
        "Presence of a space in the path to the Markdown file",
    ),
    ("H003", "YAML is missing"),
    ("H004", "The lang field is missing in YAML"),
    ("H005", "In YAML, lang is not set to en or ru"),
    ("H006", "Incorrect word form used"),
    ("H007", "Incorrect code block language identifier"),
    ("H008", "Trailing whitespace at end of line"),
    ("H009", "Double spaces in line"),
    ("H010", "Tab character found"),
    ("H011", "No empty line at end of file"),
    ("H012", "Two consecutive empty lines"),
    ("H013", "Missing colon before code block"),
    ("H014", "Missing colon before image"),
    ("H015", "Space before punctuation mark"),
    ("H016", "Incorrect dash/hyphen usage"),
    ("H017", "Three dots instead of ellipsis character"),
    ("H018", "Curly/straight quotes instead of angle quotes"),
    ("H019", "HTML tags in markdown content"),
    ("H020", "Image caption starts with lowercase letter"),
    ("H021", "Lowercase letter after sentence-ending punctuation"),
    ("H022", "Non-breaking space character found"),
    (
        "H023",
        "Capitalized Russian polite pronoun (use lowercase when addressing reader)",
    ),
    (
        "H024",
        "Latin x or Cyrillic x used instead of multiplication sign ×",
    ),
    ("H025", "Image markdown ![ found not at start of line"),
    (
        "H026",
        "Horizontal bar ― (dialogue dash) should not be used",
    ),
    ("H027", "Space required after №"),
    (
        "H028",
        "Incorrect ?./!. / ?.../!... / ?…/!… (use ?.. / !..)",
    ),
    ("H029", "Space required after colon in inline emphasis"),
    ("H030", "Colon outside inline emphasis (should be inside)"),
    ("H031", "Invalid or placeholder image alt text"),
    ("H032", "Two consecutive dots"),
    ("H033", "Unclosed fenced code block"),
    ("H034", "Code fence without language identifier"),
    ("H035", "Missing figure caption after image"),
    ("H036", "Missing space after # in ATX heading"),
    ("H037", "Skipped heading level"),
    ("H038", "Multiple H1 headings in one file"),
    ("H039", "Backslash in local Markdown path"),
    ("H040", "lang field does not match document language"),
    ("H041", "Bare URL in text"),
    ("H042", "Invisible Unicode character found"),
    ("H043", "Unmatched guillemet"),
    ("H044", "Missing space before % or °"),
    ("H045", "Broken relative Markdown link"),
    ("H046", "Wrong line endings"),
    ("H047", "BOM at start of file"),
    ("H048", "Unicode replacement character found"),
    ("H049", "Mixed Latin and Cyrillic letters in one word"),
    ("H050", "Missing space after punctuation mark"),
    ("H051", "Malformed punctuation sequence"),
    ("H052", "Heading level deeper than H6"),
    ("H053", "Unbalanced details or summary HTML tags"),
    ("H054", "Repeated adjacent word"),
    ("H055", "Broken internal fragment link"),
    ("H056", "Unbalanced inline code in table cell"),
    ("H057", "Trailing period at end of ATX heading"),
    ("H058", "Punctuation before closing guillemet"),
    ("H059", "Missing colon before list"),
    ("H060", "Asset file not referenced in Markdown"),
    ("H061", "Misplaced note asset file"),
    ("H062", "Wrong decimal separator"),
    ("H063", "Bare filename or path not in inline code"),
    ("H064", "Missing blank line after list"),
    ("H065", "Missing blank line after table"),
    ("H066", "Blank line inside YAML front matter"),
    ("H067", "Unclosed or empty wiki link"),
    ("H068", "Figure caption format does not match lang"),
    ("H069", "Undefined or unused reference-style link"),
    ("H071", "Mixed bullet markers in one list"),
    ("H072", "Setext heading used (prefer ATX)"),
    ("H073", "Unbalanced math delimiters"),
    ("H074", "Table row has wrong column count"),
    ("H075", "Mixed hard-break styles in one file"),
    ("H076", "Invalid or incomplete TOC details block"),
    ("H077", "Featured image convention violation"),
    ("H078", "Local asset link outside sibling img/ or files/"),
    ("H079", "Empty link or image label or destination"),
    ("H080", "Reversed link syntax"),
    ("H081", "Spaces inside emphasis, inline code, or link text"),
    ("H082", "Missing blank line around ATX heading"),
    ("H083", "Missing blank line around fenced code block"),
    ("H084", "ATX heading not at column 0"),
    ("H085", "Non-descriptive link text"),
    ("H086", "Ordered list marker style is inconsistent"),
    ("H087", "Inconsistent list indentation"),
    ("H088", "Wrong number of spaces after list marker"),
    ("H089", "Emphasis used as heading"),
    ("H090", "Blockquote spacing or blank-line quirk"),
    ("H091", "Mixed horizontal-rule styles in one file"),
    ("H092", "First content heading is not H1"),
    ("H093", "Dollar prompt in shell fence without output"),
];

const INCLUDE_G_MD: &str = "Include .g.md files";

pub fn prompt_rules(cx: &mut App, dark: bool, folder: PathBuf) {
    let mut items = vec![CheckItem {
        label: INCLUDE_G_MD.into(),
        checked: false,
        disabled: false,
    }];
    items.extend(RULES.iter().map(|(id, description)| CheckItem {
        label: format!("{id}: {description}"),
        checked: true,
        disabled: false,
    }));
    dialogs::open_checks(
        cx,
        dark,
        "Select Rules for Markdown Check",
        "Choose which rules to check:",
        items,
        Vec::new(),
        move |cx, result| {
            let DialogResult::Checks(flags) = result else {
                return;
            };
            let include_g_md = flags.first().copied().unwrap_or(false);
            let mut selected = HashSet::new();
            for (index, (id, _)) in RULES.iter().enumerate() {
                if flags.get(index + 1).copied().unwrap_or(false) {
                    selected.insert((*id).to_string());
                }
            }
            if selected.is_empty() && !include_g_md {
                return;
            }
            show_bg(cx, dark, "Check MD in …", move || {
                check_folder(&folder, &selected, include_g_md)
            });
        },
    );
}

fn check_folder(folder: &Path, selected: &HashSet<String>, include_g_md: bool) -> String {
    let checker = harrix_rslib::md_check::MdChecker::new(Some(folder));
    let mut md_files = Vec::new();
    rglob_md(folder, true, &mut md_files);
    md_files.sort();
    let mut errors_dict = BTreeMap::new();
    for md_file in md_files {
        if !include_g_md && is_g_md(&md_file) {
            continue;
        }
        let errors = checker.check(&md_file, Some(selected), None);
        if !errors.is_empty() {
            errors_dict.insert(md_file.to_string_lossy().into_owned(), errors);
        }
    }
    let all_errors: Vec<String> = errors_dict
        .iter()
        .flat_map(|(file_path, file_errors)| {
            file_errors
                .iter()
                .map(|error| absolutize_checker_error(error, file_path))
        })
        .collect();
    if all_errors.is_empty() {
        return format!("✅ There are no errors in {}.", folder.display());
    }
    let mut lines = Vec::new();
    for (index, error) in all_errors.iter().enumerate() {
        if index > 0 {
            lines.push(String::new());
        }
        lines.push(error.clone());
    }
    lines.push(String::new());
    lines.push(format!("🔢 Count errors = {}", all_errors.len()));
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for error in &all_errors {
        if let Some(description) = error_type_description(error) {
            *counts.entry(description).or_insert(0) += 1;
        }
    }
    let mut sorted: Vec<(String, usize)> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let stats = sorted
        .iter()
        .map(|(desc, count)| format!("  {count}: {desc}"))
        .collect::<Vec<_>>()
        .join("\n");
    lines.push(format!("📊 Stats by error type:\n{stats}"));
    if let Some(first_rule_id) = sorted.iter().find_map(|(desc, _)| rule_id(desc)) {
        lines.push(format!(
            "💡 Check a single rule — put the rule id in place of <>:\n  hsk md check \"{}\" --rule <>\n  Example: hsk md check \"{}\" --rule {first_rule_id}",
            folder.display(),
            folder.display()
        ));
    }
    lines.join("\n")
}

fn absolutize_checker_error(error: &str, file_path: &str) -> String {
    let Some((location, code, rest)) = split_error(error) else {
        return error.to_string();
    };
    format!("{file_path}{}: {code}{rest}", line_col_suffix(&location))
}

fn error_type_description(error: &str) -> Option<String> {
    let (_, code, rest) = split_error(error)?;
    let rest = rest.trim();
    if rest.is_empty() {
        return Some(code);
    }
    let summary = rest.split(": ").next().unwrap_or(rest).trim();
    if summary.is_empty() {
        Some(code)
    } else {
        Some(format!("{code} {summary}"))
    }
}

fn split_error(error: &str) -> Option<(String, String, String)> {
    let bytes = error.as_bytes();
    let mut found = None;
    for (index, window) in error.as_bytes().windows(3).enumerate() {
        if window[0] == b':' && window[1] == b' ' && window[2].is_ascii_uppercase() {
            let rest = &error[index + 2..];
            let code: String = rest
                .chars()
                .take_while(|ch| ch.is_ascii_alphanumeric())
                .collect();
            if code.len() >= 2 && code.chars().any(|ch| ch.is_ascii_digit()) {
                found = Some((index, code));
            }
        }
    }
    let (index, code) = found?;
    let location = error[..index].to_string();
    let rest = error[index + 2 + code.len()..].to_string();
    let _ = bytes;
    Some((location, code, rest))
}

fn line_col_suffix(location: &str) -> String {
    let parts: Vec<&str> = location.split(':').collect();
    if parts.is_empty() {
        return String::new();
    }
    if parts
        .last()
        .is_some_and(|part| part.chars().all(|ch| ch.is_ascii_digit()))
    {
        if parts.len() >= 2 && parts[parts.len() - 2].chars().all(|ch| ch.is_ascii_digit()) {
            return format!(":{}:{}", parts[parts.len() - 2], parts[parts.len() - 1]);
        }
        return format!(":{}", parts[parts.len() - 1]);
    }
    String::new()
}

fn rule_id(description: &str) -> Option<String> {
    let trimmed = description.trim();
    let mut chars = trimmed.chars();
    if chars.next() != Some('H') {
        return None;
    }
    let digits: String = chars.take_while(|ch| ch.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        Some(format!("H{digits}"))
    }
}
