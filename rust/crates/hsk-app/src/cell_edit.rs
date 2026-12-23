//! Inline table cell editing: double-click starts, Enter saves, Esc cancels.
//! Tracker tables start using this editor in the app stages.

#![allow(dead_code)]

/// One cell being edited. `draft` is what the user typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellEdit {
    pub row: usize,
    pub col: usize,
    pub original: String,
    pub draft: String,
}

/// What a key press does to the open editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditKey {
    Commit,
    Cancel,
    Ignore,
}

impl CellEdit {
    /// Start editing `original` in `row`/`col`.
    pub fn begin(row: usize, col: usize, original: impl Into<String>) -> Self {
        let original = original.into();
        Self {
            row,
            col,
            draft: original.clone(),
            original,
        }
    }

    /// Saved text when it differs from the value that was opened.
    pub fn committed(&self) -> Option<String> {
        let text = self.draft.trim().to_string();
        if text == self.original.trim() {
            None
        } else {
            Some(text)
        }
    }
}

/// Map a key name to commit or cancel. Other keys stay in the editor.
pub fn edit_key(key: &str) -> EditKey {
    match key {
        "enter" => EditKey::Commit,
        "escape" => EditKey::Cancel,
        _ => EditKey::Ignore,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enter_saves_changed_text_and_escape_cancels() {
        let mut edit = CellEdit::begin(2, 1, "12");
        edit.draft = "15".into();
        assert_eq!(edit_key("enter"), EditKey::Commit);
        assert_eq!(edit.committed().as_deref(), Some("15"));
        edit.draft = "12".into();
        assert_eq!(edit.committed(), None);
        assert_eq!(edit_key("escape"), EditKey::Cancel);
    }
}
