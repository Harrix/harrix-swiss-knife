//! TickTick habit sync using the Python Open API pipeline.

use std::path::Path;
use std::time::Duration;

const ANALYZE: &str = r#"
import json
import sys
from datetime import UTC, datetime
from pathlib import Path

from PySide6.QtCore import QCoreApplication
from harrix_swiss_knife.apps.habits.database_manager import DatabaseManager
from harrix_swiss_knife.apps.habits.habits_backup import export_hsk_habits_json
from harrix_swiss_knife.apps.habits.habits_ticktick_sync import (
    apply_habits_ticktick_sync,
    build_habits_ticktick_sync_preview,
    format_habits_ticktick_sync_preview,
    format_habits_ticktick_sync_result,
    habits_ticktick_sync_needs_apply,
    load_ticktick_sync_payload,
)
from harrix_swiss_knife.apps.habits.ticktick_api import (
    TickTickHabitsClient,
    iso_to_ticktick_stamp,
    resolve_ticktick_api_token,
)
from harrix_swiss_knife.paths import get_project_root

mode, db_path = sys.argv[1], sys.argv[2]
app = QCoreApplication.instance() or QCoreApplication([])
root = get_project_root()
token = resolve_ticktick_api_token(project_root=root)
if not token:
    raise SystemExit("TickTick API token not found.")
db = DatabaseManager(db_path)
today = datetime.now(UTC).astimezone().date()
hsk_payload = export_hsk_habits_json(db, database_path=db_path)
ticktick_payload = load_ticktick_sync_payload(
    hsk_payload=hsk_payload,
    to_stamp=iso_to_ticktick_stamp(today.isoformat()),
    client=TickTickHabitsClient(token),
)
report = build_habits_ticktick_sync_preview(hsk_payload, ticktick_payload, today=today)
summary = format_habits_ticktick_sync_preview(
    report,
    title="TickTick sync plan (will write to HSK and TickTick)",
)
if mode == "analyze":
    print(json.dumps({"summary": summary, "needs_apply": habits_ticktick_sync_needs_apply(report)}))
else:
    result = apply_habits_ticktick_sync(db, report, TickTickHabitsClient(token))
    print(format_habits_ticktick_sync_result(result))
"#;

/// Preview plan from HSK SQLite and TickTick.
pub struct SyncPlan {
    pub summary: String,
    pub needs_apply: bool,
}

/// Build a dry-run TickTick sync plan.
pub fn analyze(project_root: &Path, db_path: &Path) -> Result<SyncPlan, String> {
    let text = run_python(project_root, "analyze", db_path)?;
    let value: serde_json::Value =
        serde_json::from_str(text.trim()).map_err(|err| format!("{err}\n{text}"))?;
    Ok(SyncPlan {
        summary: value
            .get("summary")
            .and_then(|item| item.as_str())
            .unwrap_or(text.trim())
            .to_string(),
        needs_apply: value
            .get("needs_apply")
            .and_then(|item| item.as_bool())
            .unwrap_or(false),
    })
}

/// Apply the TickTick sync plan.
pub fn apply(project_root: &Path, db_path: &Path) -> Result<String, String> {
    run_python(project_root, "apply", db_path)
}

fn run_python(project_root: &Path, mode: &str, db_path: &Path) -> Result<String, String> {
    let python = crate::python::proc::venv_python(project_root);
    if !python.is_file() {
        return Err(format!("Missing {}", python.display()));
    }
    let src = project_root.join("src");
    let out = crate::python::proc::run_argv(
        &python,
        &[
            "-c".into(),
            ANALYZE.into(),
            mode.into(),
            db_path.display().to_string(),
        ],
        Some(project_root),
        &[
            ("PYTHONPATH", src.to_string_lossy().as_ref()),
            ("QT_QPA_PLATFORM", "offscreen"),
        ],
        &[],
        Duration::from_secs(180),
    );
    if out.ok {
        Ok(out.text)
    } else {
        Err(if out.text.trim().is_empty() {
            format!("TickTick sync failed with code {}", out.code)
        } else {
            out.text
        })
    }
}
