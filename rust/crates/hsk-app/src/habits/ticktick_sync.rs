//! TickTick habit sync: native Open API, local SQLite, and HSK writes.

use std::path::Path;

use super::db::HabitsDb;
use super::ticktick_api::{
    iso_to_ticktick_stamp, resolve_ticktick_api_token, HabitsClient, TickTickHabitsClient,
};
use super::ticktick_local::export_ticktick_habits;
use super::ticktick_plan::{
    build_preview, format_preview, format_result, from_stamp_for_api_export, merge_payloads,
    needs_apply, AppliedCounts, ApplyResult, HskHabit, HskPayload, SyncReport, TickTickPayload,
    ERROR_LIMIT,
};
use crate::soft_calendar::CivilDate;

const DONE_MIN: i64 = 1;

/// Preview plan from HSK SQLite and TickTick.
pub struct SyncPlan {
    pub summary: String,
    pub needs_apply: bool,
}

/// Build a dry-run TickTick sync plan.
pub fn analyze(project_root: &Path, db_path: &Path) -> Result<SyncPlan, String> {
    let report = build_live_report(project_root, db_path)?;
    Ok(SyncPlan {
        summary: format_preview(
            &report,
            Some("TickTick sync plan (will write to HSK and TickTick)"),
        ),
        needs_apply: needs_apply(&report),
    })
}

/// Apply the TickTick sync plan.
pub fn apply(project_root: &Path, db_path: &Path) -> Result<String, String> {
    let token = resolve_ticktick_api_token(project_root);
    if token.is_empty() {
        return Err("TickTick API token not found.".into());
    }
    let client = TickTickHabitsClient::new(&token)?;
    let db = HabitsDb::open(db_path).map_err(|err| err.to_string())?;
    let (report, _) = build_report_with(&db, db_path, Some(&client), None)?;
    let result = apply_report(&db, &report, Some(&client))?;
    Ok(format_result(&result))
}

fn build_live_report(project_root: &Path, db_path: &Path) -> Result<SyncReport, String> {
    let token = resolve_ticktick_api_token(project_root);
    if token.is_empty() {
        return Err("TickTick API token not found.".into());
    }
    let client = TickTickHabitsClient::new(&token)?;
    let db = HabitsDb::open(db_path).map_err(|err| err.to_string())?;
    let (report, _) = build_report_with(&db, db_path, Some(&client), None)?;
    Ok(report)
}

fn build_report_with(
    db: &HabitsDb,
    db_path: &Path,
    client: Option<&dyn HabitsClient>,
    ticktick_db_path: Option<&Path>,
) -> Result<(SyncReport, TickTickPayload), String> {
    if crate::job_cancel::cancelled() {
        return Err("Cancelled".into());
    }
    let today = CivilDate::today();
    let hsk_payload = export_hsk_habits(db, db_path)?;
    let to_stamp = iso_to_ticktick_stamp(&today.format())?;
    let ticktick_payload =
        load_ticktick_sync_payload(&hsk_payload, to_stamp, client, ticktick_db_path)?;
    Ok((
        build_preview(&hsk_payload, &ticktick_payload, today),
        ticktick_payload,
    ))
}

fn export_hsk_habits(db: &HabitsDb, db_path: &Path) -> Result<HskPayload, String> {
    let habits = db.habits(true).map_err(|err| err.to_string())?;
    let mut payload = Vec::new();
    for habit in habits {
        let values = db.calendar_values(habit.id).unwrap_or_default();
        payload.push(HskHabit {
            id: habit.id,
            name: habit.name,
            is_bool: habit.is_bool,
            values: values.into_iter().collect(),
        });
    }
    Ok(HskPayload {
        database: db_path.to_string_lossy().into_owned(),
        habits: payload,
    })
}

/// Load TickTick habits from Open API and local desktop SQLite.
pub fn load_ticktick_sync_payload(
    hsk_payload: &HskPayload,
    to_stamp: i32,
    client: Option<&dyn HabitsClient>,
    ticktick_db_path: Option<&Path>,
) -> Result<TickTickPayload, String> {
    let mut local_payload = None;
    let mut local_error = None;
    match export_ticktick_habits(ticktick_db_path) {
        Ok(mut payload) => {
            payload.source = "local-sqlite".into();
            local_payload = Some(payload);
        }
        Err(err) => local_error = Some(err),
    }

    let Some(client) = client else {
        if let Some(payload) = local_payload {
            return Ok(payload);
        }
        return Err(local_error.unwrap_or_else(|| "TickTick data not available".into()));
    };

    let from_stamp = from_stamp_for_api_export(hsk_payload, local_payload.as_ref());
    let mut api_payload = client.export_habits_payload(to_stamp, from_stamp)?;
    api_payload.source = "open-api".into();
    match local_payload {
        Some(local) => Ok(merge_payloads(&[local, api_payload])),
        None => Ok(api_payload),
    }
}

/// Apply a sync preview plan to HSK SQLite and TickTick Open API.
pub fn apply_report(
    db: &HabitsDb,
    report: &SyncReport,
    client: Option<&dyn HabitsClient>,
) -> Result<ApplyResult, String> {
    let mut applied = AppliedCounts::default();
    let mut errors = Vec::new();
    let mut hsk_writes: Vec<(i64, String, i64)> = Vec::new();

    for item in &report.only_ticktick {
        check_cancelled()?;
        let name = item.name.trim();
        match db.add_habit(name, true, "") {
            Ok(_) => {}
            Err(_) => {
                errors.push(format!("{name}: failed to create habit in HSK"));
                continue;
            }
        }
        let Some(habit_id) = db
            .latest_habit_id_by_name(name)
            .map_err(|err| err.to_string())?
        else {
            errors.push(format!("{name}: created in HSK but id not found"));
            continue;
        };
        applied.created_in_hsk += 1;
        hsk_writes.extend(item.done_dates.iter().map(|day| (habit_id, day.clone(), 1)));
        hsk_writes.extend(
            item.gap_not_done_dates
                .iter()
                .map(|day| (habit_id, day.clone(), 0)),
        );
    }

    for item in &report.matched {
        let Some(habit_id) = item.hsk_id else {
            errors.push(format!("{}: missing HSK habit id", item.name));
            continue;
        };
        hsk_writes.extend(
            item.to_hsk_done_dates
                .iter()
                .map(|day| (habit_id, day.clone(), 1)),
        );
        hsk_writes.extend(
            item.gap_not_done_to_hsk_dates
                .iter()
                .map(|day| (habit_id, day.clone(), 0)),
        );
    }

    if !hsk_writes.is_empty() {
        check_cancelled()?;
        let done_count = hsk_writes
            .iter()
            .filter(|(_, _, value)| *value >= DONE_MIN)
            .count();
        let zero_count = hsk_writes.len() - done_count;
        match db.upsert_habit_checkins(&hsk_writes) {
            Ok(_) => {
                applied.to_hsk_done += done_count;
                applied.gap_not_done_to_hsk += zero_count;
            }
            Err(err) => errors.push(format!("HSK batch write failed: {err}")),
        }
    }

    for item in &report.missing_icons {
        check_cancelled()?;
        let name = item.name.trim();
        let Some(client) = client else {
            errors.push(format!(
                "{name}: set TickTick icon: API client is not available"
            ));
            continue;
        };
        if item.ticktick_id.trim().is_empty() {
            errors.push(format!("{name}: missing TickTick habit id for icon"));
            continue;
        }
        match client.ensure_habit_icon(&item.ticktick_id) {
            Ok(()) => applied.fixed_icons += 1,
            Err(err) => errors.push(format!("{name}: set TickTick icon: {err}")),
        }
    }

    for item in &report.matched {
        if item.ticktick_id.trim().is_empty() {
            errors.push(format!("{}: missing TickTick habit id", item.name));
            continue;
        }
        for day in &item.to_ticktick_done_dates {
            check_cancelled()?;
            let Some(client) = client else {
                errors.push(format!(
                    "{}: TickTick Done {day}: API client is not available",
                    item.name
                ));
                continue;
            };
            match iso_to_ticktick_stamp(day)
                .and_then(|stamp| client.checkin_done(&item.ticktick_id, stamp))
            {
                Ok(()) => applied.to_ticktick_done += 1,
                Err(err) => errors.push(format!("{}: TickTick Done {day}: {err}", item.name)),
            }
        }
    }

    for item in &report.only_hsk {
        check_cancelled()?;
        let name = item.name.trim();
        let Some(client) = client else {
            errors.push(format!(
                "{name}: create in TickTick: API client is not available"
            ));
            continue;
        };
        let tt_id = match client.create_boolean_habit(name) {
            Ok(id) if !id.is_empty() => {
                applied.created_in_ticktick += 1;
                id
            }
            Ok(_) => {
                errors.push(format!("{name}: TickTick create returned no id"));
                continue;
            }
            Err(err) => {
                errors.push(format!("{name}: create in TickTick: {err}"));
                continue;
            }
        };
        for day in &item.done_dates {
            check_cancelled()?;
            match iso_to_ticktick_stamp(day).and_then(|stamp| client.checkin_done(&tt_id, stamp)) {
                Ok(()) => applied.to_ticktick_done += 1,
                Err(err) => errors.push(format!("{name}: TickTick Done {day}: {err}")),
            }
        }
    }

    let error_count = errors.len();
    errors.truncate(ERROR_LIMIT);
    Ok(ApplyResult {
        applied,
        errors,
        error_count,
    })
}

fn check_cancelled() -> Result<(), String> {
    if crate::job_cancel::cancelled() {
        Err("Cancelled".into())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::habits::ticktick_local::create_ticktick_db;
    use crate::habits::ticktick_plan::{hsk_habit, tt_habit};
    use std::cell::RefCell;
    use std::path::PathBuf;

    struct FakeClient {
        payload: TickTickPayload,
        created: RefCell<Vec<String>>,
        checkins: RefCell<Vec<(String, i32)>>,
        icons: RefCell<Vec<String>>,
        last_from: RefCell<Option<i32>>,
    }

    impl HabitsClient for FakeClient {
        fn export_habits_payload(
            &self,
            _to_stamp: i32,
            from_stamp: i32,
        ) -> Result<TickTickPayload, String> {
            *self.last_from.borrow_mut() = Some(from_stamp);
            Ok(self.payload.clone())
        }

        fn checkin_done(&self, habit_id: &str, stamp: i32) -> Result<(), String> {
            self.checkins
                .borrow_mut()
                .push((habit_id.to_string(), stamp));
            Ok(())
        }

        fn create_boolean_habit(&self, name: &str) -> Result<String, String> {
            self.created.borrow_mut().push(name.to_string());
            Ok("new-tt".into())
        }

        fn ensure_habit_icon(&self, habit_id: &str) -> Result<(), String> {
            self.icons.borrow_mut().push(habit_id.to_string());
            Ok(())
        }
    }

    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "hsk-tt-sync-{}-{}-{name}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|item| item.as_nanos())
                .unwrap_or(0)
        ))
    }

    fn fake_client(payload: TickTickPayload) -> FakeClient {
        FakeClient {
            payload,
            created: RefCell::new(Vec::new()),
            checkins: RefCell::new(Vec::new()),
            icons: RefCell::new(Vec::new()),
            last_from: RefCell::new(None),
        }
    }

    #[test]
    fn load_uses_local_without_client() {
        let db_path = temp_path("TickTick.db");
        create_ticktick_db(&db_path);
        let payload = load_ticktick_sync_payload(
            &HskPayload::default(),
            iso_to_ticktick_stamp("2026-08-22").unwrap(),
            None,
            Some(&db_path),
        )
        .unwrap();
        assert_eq!(payload.source, "local-sqlite");
        assert_eq!(payload.habits[0].name, "English");
        let _ = std::fs::remove_file(db_path);
    }

    #[test]
    fn load_merges_api_and_local() {
        let db_path = temp_path("merge.db");
        create_ticktick_db(&db_path);
        let client = fake_client(TickTickPayload {
            database: "ticktick-open-api".into(),
            habits: vec![tt_habit(
                "api-h1",
                "English",
                &["2016-02-11", "2024-08-21"],
                None,
            )],
            ..TickTickPayload::default()
        });
        let payload = load_ticktick_sync_payload(
            &HskPayload {
                habits: vec![hsk_habit(1, "English", &[("2016-02-11", 1)], true)],
                ..HskPayload::default()
            },
            iso_to_ticktick_stamp("2026-08-22").unwrap(),
            Some(&client),
            Some(&db_path),
        )
        .unwrap();
        let english = payload
            .habits
            .iter()
            .find(|habit| habit.name == "English")
            .unwrap();
        assert_eq!(payload.source, "local-sqlite+open-api");
        assert_eq!(english.id, "api-h1");
        assert!(english.dates.iter().any(|day| day == "2016-02-11"));
        assert!(english.dates.iter().any(|day| day == "2024-08-22"));
        assert_eq!(
            *client.last_from.borrow(),
            Some(iso_to_ticktick_stamp("2016-02-11").unwrap())
        );
        let _ = std::fs::remove_file(db_path);
    }

    #[test]
    fn load_falls_back_to_api() {
        let client = fake_client(TickTickPayload {
            database: "ticktick-open-api".into(),
            habits: Vec::new(),
            ..TickTickPayload::default()
        });
        let payload = load_ticktick_sync_payload(
            &HskPayload {
                habits: vec![hsk_habit(1, "English", &[("2017-05-09", 1)], true)],
                ..HskPayload::default()
            },
            iso_to_ticktick_stamp("2026-08-22").unwrap(),
            Some(&client),
            Some(Path::new("missing-ticktick.db")),
        )
        .unwrap();
        assert_eq!(payload.source, "open-api");
        assert_eq!(
            *client.last_from.borrow(),
            Some(iso_to_ticktick_stamp("2017-05-09").unwrap())
        );
    }

    #[test]
    fn apply_writes_hsk_and_calls_ticktick() {
        let path = temp_path("apply.db");
        let db = HabitsDb::open(&path).unwrap();
        let habit_id = db.add_habit("English", true, "").unwrap();
        db.set_checkin(habit_id, "2026-08-01", Some(1)).unwrap();
        db.set_checkin(habit_id, "2026-08-02", Some(0)).unwrap();
        let report = build_preview(
            &HskPayload {
                habits: vec![hsk_habit(
                    habit_id,
                    "English",
                    &[("2026-08-01", 1), ("2026-08-02", 0)],
                    true,
                )],
                ..HskPayload::default()
            },
            &TickTickPayload {
                habits: vec![tt_habit(
                    "t1",
                    "English",
                    &["2026-08-02", "2026-08-03"],
                    None,
                )],
                ..TickTickPayload::default()
            },
            CivilDate::parse("2026-08-05").unwrap(),
        );
        let client = fake_client(TickTickPayload::default());
        let result = apply_report(&db, &report, Some(&client)).unwrap();
        assert_eq!(result.error_count, 0);
        assert_eq!(result.applied.to_hsk_done, 2);
        assert_eq!(result.applied.to_ticktick_done, 1);
        assert_eq!(db.value_on(habit_id, "2026-08-02").unwrap(), Some(1));
        assert_eq!(db.value_on(habit_id, "2026-08-03").unwrap(), Some(1));
        assert_eq!(client.checkins.borrow().len(), 1);
        assert!(client.icons.borrow().is_empty());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn apply_creates_missing_habits() {
        let path = temp_path("create.db");
        let db = HabitsDb::open(&path).unwrap();
        let habit_id = db.add_habit("SoloHSK", true, "").unwrap();
        db.set_checkin(habit_id, "2026-08-01", Some(1)).unwrap();
        let report = build_preview(
            &HskPayload {
                habits: vec![hsk_habit(habit_id, "SoloHSK", &[("2026-08-01", 1)], true)],
                ..HskPayload::default()
            },
            &TickTickPayload {
                habits: vec![tt_habit("t4", "SoloTT", &["2026-08-01"], None)],
                ..TickTickPayload::default()
            },
            CivilDate::parse("2026-08-01").unwrap(),
        );
        let client = fake_client(TickTickPayload::default());
        let result = apply_report(&db, &report, Some(&client)).unwrap();
        assert_eq!(result.applied.created_in_ticktick, 1);
        assert_eq!(result.applied.created_in_hsk, 1);
        assert_eq!(client.created.borrow().as_slice(), ["SoloHSK"]);
        assert!(db.latest_habit_id_by_name("SoloTT").unwrap().is_some());
        assert!(!client.checkins.borrow().is_empty());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn apply_sets_missing_ticktick_icons() {
        let path = temp_path("icons.db");
        let db = HabitsDb::open(&path).unwrap();
        let habit_id = db.add_habit("English", true, "").unwrap();
        let report = build_preview(
            &HskPayload {
                habits: vec![hsk_habit(habit_id, "English", &[], true)],
                ..HskPayload::default()
            },
            &TickTickPayload {
                habits: vec![tt_habit("t1", "English", &[], Some(""))],
                ..TickTickPayload::default()
            },
            CivilDate::parse("2026-08-01").unwrap(),
        );
        let client = fake_client(TickTickPayload::default());
        let result = apply_report(&db, &report, Some(&client)).unwrap();
        assert_eq!(result.error_count, 0);
        assert_eq!(result.applied.fixed_icons, 1);
        assert_eq!(client.icons.borrow().as_slice(), ["t1"]);
        let _ = std::fs::remove_file(path);
    }
}
