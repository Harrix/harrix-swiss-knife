//! New quotes: a form with an author and a book, and saving into a book note.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::LazyLock;

use gpui_kit::*;
use harrix_rslib::md;
use regex::Regex;

use super::template::{TemplateField, Values};
use super::template_form::{self, FormRequest};
use crate::files::{cfg_list, pick_listed_folder, start_folder};
use crate::text_result::show_result;

const TITLE: &str = "New quotes";
const EXAMPLE: &str = "They can get a big bang out of buying a blanket.\n\n\nI just mean that I used to think about old Spencer quite a lot";

/// Books by author.
pub type Library = BTreeMap<String, Vec<String>>;

pub fn open(cx: &mut App, root: PathBuf, dark: bool) {
    let library = load_library(&start_folder(&root, "path_quotes"));
    let mut author = TemplateField::new("Author", "combobox");
    author.options = library.keys().cloned().collect();
    let mut quotes = TemplateField::new("Quotes", "multiline");
    quotes.default = Some(EXAMPLE.into());
    let request = FormRequest {
        title: "Enter Book, Author and Quotes".into(),
        root: root.clone(),
        fields: vec![author, TemplateField::new("Book Title", "combobox"), quotes],
        library: Some(library),
        check: Some(Rc::new(|answer| {
            let filled = |name: &str| !value(&answer.values, name).is_empty();
            if filled("Author") && filled("Book Title") && filled("Quotes") {
                Ok(())
            } else {
                Err("❌ Book title, author and quotes are required.".into())
            }
        })),
        ..Default::default()
    };
    template_form::open(cx, dark, request, move |cx, answer| {
        let folders = cfg_list(&root, "paths_quotes");
        let start = start_folder(&root, "path_quotes");
        pick_listed_folder(cx, dark, folders, start, move |cx, folder| {
            let book = value(&answer.values, "Book Title");
            let author = value(&answer.values, "Author");
            let quotes = format_quotes(author, book, value(&answer.values, "Quotes"));
            let beginning = super::new_note::beginning_of_md(&root);
            match save(&folder, author, book, &quotes, &beginning) {
                Ok(path) => {
                    let text = format!(
                        "✅ Quotes saved to file successfully!\n\n{}\n\n{quotes}",
                        path.display()
                    );
                    show_result(cx, dark, TITLE, &text, path.parent().map(Into::into));
                }
                Err(err) => {
                    let text = format!("❌ Failed to save quotes to file: {err}\n\n{quotes}");
                    show_result(cx, dark, TITLE, &text, None);
                }
            }
        });
    });
}

fn value<'a>(values: &'a Values, name: &str) -> &'a str {
    values.get(name).map_or("", |text| text.trim())
}

/// Authors and books of the collected note, or of all notes when there is none.
fn load_library(folder: &Path) -> Library {
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    let collected = folder.join(format!("_{name}.g.md"));
    let mut files = Vec::new();
    if collected.is_file() {
        files.push(collected);
    } else {
        super::rglob_md(folder, true, &mut files);
    }
    let mut library: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for file in files {
        if let Ok((text, _)) = md::read_note(&file) {
            collect_books(&text, &mut library);
        }
    }
    library
        .into_iter()
        .map(|(author, books)| (author, books.into_iter().collect()))
        .collect()
}

fn collect_books(text: &str, library: &mut BTreeMap<String, BTreeSet<String>>) {
    static SOURCE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r">\s*--\s*_([^_]+?),\s*([^_]+?)_").expect("source"));
    for caps in SOURCE.captures_iter(text) {
        let (author, book) = (caps[1].trim(), caps[2].trim());
        if author.is_empty() || author.starts_with('[') {
            continue;
        }
        let books = library.entry(author.to_string()).or_default();
        if !book.is_empty() {
            books.insert(book.to_string());
        }
    }
}

/// An empty line separates quotes.
fn format_quotes(author: &str, book: &str, quotes: &str) -> String {
    quotes
        .split("\n\n")
        .map(str::trim)
        .filter(|quote| !quote.is_empty())
        .map(|quote| {
            let text = quote.replace('\n', "\n>\n> ");
            format!("> {text}\n>\n> -- _{author}, {book}_")
        })
        .collect::<Vec<_>>()
        .join("\n\n---\n\n")
}

fn save(
    folder: &Path,
    author: &str,
    book: &str,
    quotes: &str,
    beginning: &str,
) -> std::io::Result<PathBuf> {
    let title = book.replace(['«', '»', '"', '\''], "");
    let path = md::note_md_path(folder.join(file_name(author)), &file_name(&title));
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    if path.is_file() {
        let (text, crlf) = md::read_note(&path)?;
        md::write_note(&path, &add_quotes(&text, book, quotes), crlf)?;
    } else {
        let start = beginning.trim_end();
        md::write_note(&path, &format!("{start}\n\n# {book}\n\n{quotes}\n"), false)?;
    }
    Ok(path)
}

/// Words joined by `-`, without symbols that Windows forbids.
fn file_name(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    words
        .join("-")
        .replace(['<', '>', ':', '"', '/', '\\', '|', '?', '*'], "_")
        .trim_end_matches('.')
        .to_string()
}

/// New quotes go first under the title of the book, or to the end without it.
fn add_quotes(text: &str, book: &str, quotes: &str) -> String {
    let text = text.trim_end();
    let header = format!("# {book}");
    let mut end = 0;
    for line in text.split_inclusive('\n') {
        end += line.len();
        if line.trim() == header {
            let rest = text[end..].trim_start();
            let head = text[..end].trim_end();
            return if rest.is_empty() {
                format!("{head}\n\n{quotes}\n")
            } else {
                format!("{head}\n\n{quotes}\n\n---\n\n{rest}\n")
            };
        }
    }
    let separator = if text.ends_with("---") { "" } else { "\n\n---" };
    format!("{text}{separator}\n\n{quotes}\n")
}

#[cfg(test)]
mod tests {
    use super::{add_quotes, collect_books, file_name, format_quotes, save};
    use core::prelude::v1::test;
    use std::collections::BTreeMap;

    #[test]
    fn quotes_get_their_source() {
        assert_eq!(
            format_quotes("Salinger", "Catcher", "Hello\nthere\n\n\nSecond"),
            "> Hello\n>\n> there\n>\n> -- _Salinger, Catcher_\n\n---\n\n> Second\n>\n> -- _Salinger, Catcher_"
        );
    }

    #[test]
    fn library_skips_unknown_authors() {
        let mut library = BTreeMap::new();
        collect_books(
            "> a\n>\n> -- _Salinger, Catcher_\n\n> -- _[No name], Book_\n\n> -- _Salinger, Nine, stories_",
            &mut library,
        );
        assert_eq!(library.len(), 1);
        assert!(library["Salinger"].contains("Nine, stories"));
    }

    #[test]
    fn new_book_gets_its_note() {
        let folder = std::env::temp_dir().join(format!("hsk-quotes-{}", std::process::id()));
        let path = save(&folder, "A B", "«Book»", "> new", "---\na: b\n---\n").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(text, "---\na: b\n---\n\n# «Book»\n\n> new\n");
        assert_eq!(path, folder.join("A-B").join("Book").join("Book.md"));
    }

    #[test]
    fn new_quotes_go_first() {
        assert_eq!(
            add_quotes("---\na: b\n---\n# Book\n\n> old\n", "Book", "> new"),
            "---\na: b\n---\n# Book\n\n> new\n\n---\n\n> old\n"
        );
        assert_eq!(
            add_quotes("# Other\n\n> old\n", "Book", "> new"),
            "# Other\n\n> old\n\n---\n\n> new\n"
        );
        assert_eq!(file_name("Кто  я: и?"), "Кто-я_-и_");
    }
}
