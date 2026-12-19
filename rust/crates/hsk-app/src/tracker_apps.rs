//! Native Habits, Beat Saber, Quick paste, Git commit, Maintenance, and Settings windows.

use std::path::{Path, PathBuf};

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{v_flex, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rusqlite::Connection;

fn apply_theme(dark: bool, cx: &mut App) {
    Theme::change(
        if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        None,
        cx,
    );
}

fn config_str(root: &Path, key: &str) -> String {
    crate::config::load_app_config(root)
        .and_then(|cfg| cfg.get(key).and_then(|v| v.as_str()).map(ToOwned::to_owned))
        .unwrap_or_default()
}

fn open_simple(
    cx: &mut App,
    dark: bool,
    title: &'static str,
    view: impl FnOnce(&mut Window, &mut App) -> Entity<ListView> + 'static,
) {
    let bounds = Bounds::centered(None, size(px(980.), px(680.)), cx);
    let _ = gpui_kit::open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitleBar::title_bar_options()),
            ..Default::default()
        },
        cx,
        move |window, cx| {
            apply_theme(dark, cx);
            view(window, cx)
        },
    );
    let _ = title;
}

struct ListView {
    title: String,
    rows: Vec<String>,
    status: String,
    on_row: Option<fn(&mut Self, usize, &mut Context<Self>)>,
    db_path: PathBuf,
    extra: String,
    input: Option<Entity<InputState>>,
}

impl Render for ListView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut list = v_flex().gap_1().id("tracker-rows").overflow_y_scroll().flex_1();
        for (ix, row) in self.rows.iter().enumerate() {
            let label = row.clone();
            list = list.child(
                Button::new(("tracker-row", ix))
                    .ghost()
                    .label(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(handler) = this.on_row {
                            handler(this, ix, cx);
                        }
                    })),
            );
        }
        v_flex()
            .size_full()
            .child(TitleBar::new().child(self.title.clone()))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap_2()
                    .when_some(self.input.clone(), |el, input| el.child(Input::new(&input)))
                    .child(div().text_sm().child(self.status.clone()))
                    .child(list)
                    .when(!self.extra.is_empty(), |el| {
                        el.child(div().text_sm().child(self.extra.clone()))
                    }),
            )
    }
}

fn habit_toggle(view: &mut ListView, ix: usize, cx: &mut Context<ListView>) {
    let Some(line) = view.rows.get(ix).cloned() else {
        return;
    };
    let id = line
        .split_whitespace()
        .next()
        .and_then(|s| s.trim_start_matches('#').parse::<i64>().ok());
    let Some(id) = id else {
        return;
    };
    let today = crate::soft_calendar::CivilDate::today().format();
    if let Ok(conn) = Connection::open(&view.db_path) {
        let existing: Option<i64> = conn
            .query_row(
                "SELECT value FROM process_habits WHERE _id_habit = ?1 AND date = ?2",
                rusqlite::params![id, today],
                |row| row.get(0),
            )
            .ok();
        if existing.is_some() {
            let _ = conn.execute(
                "DELETE FROM process_habits WHERE _id_habit = ?1 AND date = ?2",
                rusqlite::params![id, today],
            );
        } else {
            let _ = conn.execute(
                "INSERT INTO process_habits (_id_habit, value, date) VALUES (?1, 1, ?2)",
                rusqlite::params![id, today],
            );
        }
    }
    view.rows = load_habits(&view.db_path);
    view.status = format!("Updated habit #{id} for {today}");
    cx.notify();
}

fn load_habits(path: &Path) -> Vec<String> {
    let Ok(conn) = Connection::open(path) else {
        return vec![format!("Cannot open {}", path.display())];
    };
    let today = crate::soft_calendar::CivilDate::today().format();
    let mut stmt = match conn.prepare(
        "SELECT h._id, h.emoji, h.name, COALESCE((SELECT value FROM process_habits p WHERE p._id_habit = h._id AND p.date = ?1), 0)
         FROM habits h WHERE h.is_archived = 0 ORDER BY h.sort_order, h._id",
    ) {
        Ok(stmt) => stmt,
        Err(err) => return vec![err.to_string()],
    };
    let rows = stmt.query_map([&today], |row| {
        let id: i64 = row.get(0)?;
        let emoji: String = row.get(1)?;
        let name: String = row.get(2)?;
        let value: i64 = row.get(3)?;
        let mark = if value > 0 { "✓" } else { "·" };
        Ok(format!("#{id} {mark} {emoji} {name}"))
    });
    match rows {
        Ok(iter) => iter.filter_map(Result::ok).collect(),
        Err(err) => vec![err.to_string()],
    }
}

/// Open the Habits tracker.
pub fn open_habits(cx: &mut App, root: PathBuf, dark: bool) {
    let db = PathBuf::from(config_str(&root, "sqlite_habits"));
    let rows = load_habits(&db);
    open_simple(cx, dark, "Habit tracker", move |_window, cx| {
        cx.new(|_| ListView {
            title: "Habit tracker".into(),
            rows,
            status: format!("{}  ·  click a habit to toggle today", db.display()),
            on_row: Some(habit_toggle),
            db_path: db,
            extra: String::new(),
            input: None,
        })
    });
}

fn load_beat_saber(path: &Path) -> Vec<String> {
    let Ok(conn) = Connection::open(path) else {
        return vec![format!("Cannot open {}", path.display())];
    };
    let mut stmt = match conn.prepare(
        "SELECT s.title, s.pack, COALESCE(MAX(c.rank_name), ''), COALESCE(MAX(c.high_score), 0)
         FROM songs s
         LEFT JOIN clears_current c ON c.level_id = s.level_id
         GROUP BY s.level_id
         ORDER BY s.pack, s.title",
    ) {
        Ok(stmt) => stmt,
        Err(err) => return vec![err.to_string()],
    };
    let rows = stmt.query_map([], |row| {
        let title: String = row.get(0)?;
        let pack: String = row.get(1)?;
        let rank: String = row.get(2)?;
        let score: i64 = row.get(3)?;
        Ok(format!("{pack}  ·  {title}  ·  {rank}  ·  {score}"))
    });
    match rows {
        Ok(iter) => iter.filter_map(Result::ok).collect(),
        Err(err) => vec![err.to_string()],
    }
}

/// Open the Beat Saber tracker.
pub fn open_beat_saber(cx: &mut App, root: PathBuf, dark: bool) {
    let db = PathBuf::from(config_str(&root, "sqlite_beat_saber"));
    let rows = load_beat_saber(&db);
    let count = rows.len();
    open_simple(cx, dark, "Beat Saber tracker", move |_window, cx| {
        cx.new(|_| ListView {
            title: "Beat Saber tracker".into(),
            rows,
            status: format!("{count} songs  ·  {}", db.display()),
            on_row: None,
            db_path: db,
            extra: String::new(),
            input: None,
        })
    });
}

fn snippet_copy(view: &mut ListView, ix: usize, cx: &mut Context<ListView>) {
    let Some(line) = view.rows.get(ix).cloned() else {
        return;
    };
    let value = line.splitn(2, "  ·  ").nth(1).unwrap_or(&line).to_string();
    cx.write_to_clipboard(ClipboardItem::new_string(value.clone()));
    view.status = format!("Copied: {value}");
    cx.notify();
}

fn load_snippets(path: &Path) -> Vec<String> {
    let Ok(conn) = Connection::open(path) else {
        return vec![format!("Cannot open {}", path.display())];
    };
    let mut stmt = match conn.prepare("SELECT zone, value, hint FROM items ORDER BY zone, sort_index, _id") {
        Ok(stmt) => stmt,
        Err(err) => return vec![err.to_string()],
    };
    let rows = stmt.query_map([], |row| {
        let zone: String = row.get(0)?;
        let value: String = row.get(1)?;
        let hint: String = row.get(2)?;
        if hint.is_empty() {
            Ok(format!("{zone}  ·  {value}"))
        } else {
            Ok(format!("{zone}  ·  {value}  ({hint})"))
        }
    });
    match rows {
        Ok(iter) => iter.filter_map(Result::ok).collect(),
        Err(err) => vec![err.to_string()],
    }
}

/// Open Quick paste.
pub fn open_snippets(cx: &mut App, root: PathBuf, dark: bool) {
    let db = PathBuf::from(config_str(&root, "sqlite_snippets"));
    let rows = load_snippets(&db);
    open_simple(cx, dark, "Quick paste", move |_window, cx| {
        cx.new(|_| ListView {
            title: "Quick paste".into(),
            rows,
            status: "Click a row to copy".into(),
            on_row: Some(snippet_copy),
            db_path: db,
            extra: String::new(),
            input: None,
        })
    });
}

fn git_roots(root: &Path) -> Vec<PathBuf> {
    crate::config::load_app_config(root)
        .and_then(|cfg| cfg.get("paths_git_roots").cloned())
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|v| v.as_str().map(PathBuf::from))
        .collect()
}

fn scan_dirty(root: &Path) -> Vec<String> {
    let mut rows = Vec::new();
    for git_root in git_roots(root) {
        collect_dirty(&git_root, &mut rows);
    }
    if rows.is_empty() {
        rows.push("All scanned repositories are clean.".into());
    }
    rows
}

fn collect_dirty(folder: &Path, rows: &mut Vec<String>) {
    if folder.join(".git").exists() {
        let output = std::process::Command::new("git")
            .args(["-C", &folder.to_string_lossy(), "status", "--porcelain"])
            .output();
        if let Ok(out) = output {
            let text = String::from_utf8_lossy(&out.stdout);
            let changed = text.lines().filter(|l| !l.trim().is_empty()).count();
            if changed > 0 {
                rows.push(format!("{}  ·  {changed} change(s)", folder.display()));
            }
        }
        return;
    }
    if let Ok(entries) = std::fs::read_dir(folder) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_dirty(&path, rows);
            }
        }
    }
}

fn git_commit_row(view: &mut ListView, ix: usize, cx: &mut Context<ListView>) {
    let Some(line) = view.rows.get(ix).cloned() else {
        return;
    };
    let path = line.split("  ·  ").next().unwrap_or("").trim();
    if path.is_empty() || path.starts_with("All scanned") {
        return;
    }
    let message = view
        .input
        .as_ref()
        .map(|input| input.read(cx).value().to_string())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "⬆️ Update".into());
    let add = std::process::Command::new("git")
        .args(["-C", path, "add", "-A"])
        .output();
    let commit = std::process::Command::new("git")
        .args(["-C", path, "commit", "-m", &message])
        .output();
    view.status = match (add, commit) {
        (_, Ok(out)) => String::from_utf8_lossy(&out.stdout).trim().to_string()
            + &String::from_utf8_lossy(&out.stderr),
        (Err(err), _) | (_, Err(err)) => err.to_string(),
    };
    view.rows = scan_dirty(&view.db_path);
    cx.notify();
}

/// Open the Git commit app.
pub fn open_git_commit(cx: &mut App, root: PathBuf, dark: bool) {
    let rows = scan_dirty(&root);
    open_simple(cx, dark, "Git commit", move |window, cx| {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Commit message"));
        cx.new(|_| ListView {
            title: "Git commit".into(),
            rows,
            status: "Click a dirty repository to commit all files".into(),
            on_row: Some(git_commit_row),
            db_path: root,
            extra: String::new(),
            input: Some(input),
        })
    });
}

const MAINTENANCE: &[(&str, &str)] = &[
    ("OnUpdateUv", "Update uv"),
    ("OnUpdateNode", "Update Node.js"),
    ("OnNpmManagePackages", "Update npm packages"),
    ("OnUpdateLucideIcons", "Update Lucide icons"),
    ("OnBeautifyMdAndRegenerateGMd", "Beautify MD and regenerate .g.md"),
    ("OnBeautifyMd", "Beautify MD"),
    ("OnRegenerateGMd", "Regenerate .g.md"),
    ("OnCheckMd", "Check MD"),
    ("OnCheckPythonProjects", "Full PY check"),
    ("OnGitCommit", "Git commit"),
    ("OnVscodeCheck", "Check VS Code extension"),
];

fn maintenance_run(view: &mut ListView, ix: usize, cx: &mut Context<ListView>) {
    let Some((id, _)) = MAINTENANCE.get(ix) else {
        return;
    };
    let id = (*id).to_string();
    view.status = format!("Running {id}…");
    cx.notify();
    cx.spawn(async move |_this, cx| {
        let _ = cx.update(|cx| crate::run_action_id(cx, &id));
    })
    .detach();
}

/// Open the maintenance checklist.
pub fn open_maintenance(cx: &mut App, root: PathBuf, dark: bool) {
    let rows = MAINTENANCE
        .iter()
        .map(|(id, title)| {
            let last = crate::native_prefs::usage_last(&root, id);
            format!("{title}  ·  {id}  ·  last {last}")
        })
        .collect();
    open_simple(cx, dark, "Maintenance checklist", move |_window, cx| {
        cx.new(|_| ListView {
            title: "Maintenance checklist".into(),
            rows,
            status: "Click a step to run it".into(),
            on_row: Some(maintenance_run),
            db_path: root,
            extra: String::new(),
            input: None,
        })
    });
}

/// Open config.json in a native editor window.
pub fn open_settings(cx: &mut App, root: PathBuf, dark: bool) {
    let path = root.join("config").join("config.json");
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    crate::text_result::prompt_text(cx, dark, "Settings · config.json", &text, move |_cx, body| {
        let _ = std::fs::write(&path, body);
    });
}
