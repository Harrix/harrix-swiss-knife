//! Check MD — Python `OnCheckMd` parity.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use gpui_kit::*;
use harrix_rslib::md_check::MdChecker;

use crate::dev::dialogs::{self, CheckItem, DialogResult};

use super::is_g_md;
use crate::files::show_bg;

const INCLUDE_G_MD: &str = "Include .g.md files";

pub fn prompt_rules(cx: &mut App, dark: bool, folder: PathBuf) {
    let mut items = vec![CheckItem {
        label: INCLUDE_G_MD.into(),
        checked: false,
        disabled: false,
    }];
    let rules = MdChecker::rules();
    items.extend(rules.iter().map(|(id, description)| CheckItem {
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
        move |cx, result| {
            let DialogResult::Checks(flags) = result else {
                return;
            };
            let include_g_md = flags.first().copied().unwrap_or(false);
            let mut selected = HashSet::new();
            for (index, (id, _)) in rules.iter().enumerate() {
                if flags.get(index + 1).copied().unwrap_or(false) {
                    selected.insert((*id).to_string());
                }
            }
            if selected.is_empty() && !include_g_md {
                return;
            }
            show_bg(cx, dark, "Check MD in …", move || {
                let checker = MdChecker::new(Some(&folder));
                let mut files = checker.find_markdown_files(&folder, None);
                files.retain(|file| include_g_md || !is_g_md(file));
                check_files(&checker, &folder, &files, &selected).0
            });
        },
    );
}

/// Check `files` of `folder` with the `selected` rules: the report and the number of errors.
pub(crate) fn check_files(
    checker: &MdChecker,
    folder: &Path,
    files: &[PathBuf],
    selected: &HashSet<String>,
) -> (String, usize) {
    let mut errors_dict = BTreeMap::new();
    for md_file in files {
        if crate::job_cancel::cancelled() {
            break;
        }
        let errors = checker.check(md_file, Some(selected), None);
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
        let text = format!("✅ There are no errors in {}.", folder.display());
        return (text, 0);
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
    (lines.join("\n"), all_errors.len())
}

fn absolutize_checker_error(error: &str, file_path: &str) -> String {
    let Some((location, code, rest)) = split_error(error) else {
        return error.to_string();
    };
    format!("{file_path}{}: {code}{rest}", line_col_suffix(location))
}

fn error_type_description(error: &str) -> Option<String> {
    let (_, code, rest) = split_error(error)?;
    let rest = rest.trim();
    if rest.is_empty() {
        return Some(code.to_string());
    }
    let summary = rest.split(": ").next().unwrap_or(rest).trim();
    if summary.is_empty() {
        Some(code.to_string())
    } else {
        Some(format!("{code} {summary}"))
    }
}

/// Split `path:1:2: H001 Rest` at the first rule code.
fn split_error(error: &str) -> Option<(&str, &str, &str)> {
    for (index, _) in error.match_indices(": ") {
        let tail = &error[index + 2..];
        let letters = tail.bytes().take_while(u8::is_ascii_uppercase).count();
        let digits = tail[letters..]
            .bytes()
            .take_while(u8::is_ascii_digit)
            .count();
        let (code, rest) = tail.split_at(letters + digits);
        let ends = rest.is_empty() || rest.starts_with(' ') || rest.starts_with("\n  ");
        if letters > 0 && digits > 0 && ends {
            return Some((&error[..index], code, rest));
        }
    }
    None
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

#[cfg(test)]
mod tests {
    use super::{absolutize_checker_error, error_type_description};

    #[test]
    fn first_code_of_the_line_is_the_rule() {
        let error = "a/b.md:3:7: H007 Incorrect code: use PY3: X1 here";
        assert_eq!(
            absolutize_checker_error(error, "D:/n/a/b.md"),
            "D:/n/a/b.md:3:7: H007 Incorrect code: use PY3: X1 here"
        );
        assert_eq!(
            error_type_description(error).as_deref(),
            Some("H007 Incorrect code")
        );
    }
}
