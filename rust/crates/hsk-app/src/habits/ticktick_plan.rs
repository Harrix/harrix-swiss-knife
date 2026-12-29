//! Habit sync plan between HSK and TickTick (preview, merge, format).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::soft_calendar::CivilDate;

use super::ticktick_api::{
    iso_to_ticktick_stamp, ticktick_habit_icon_is_missing, FALLBACK_FROM_STAMP,
};

const DONE_MIN: i64 = 1;
const SUMMARY_LIST_LIMIT: usize = 20;
pub const ERROR_LIMIT: usize = 30;

/// One HSK habit with check-in values.
#[derive(Clone, Debug)]
pub struct HskHabit {
    pub id: i64,
    pub name: String,
    #[allow(dead_code)]
    pub is_bool: bool,
    pub values: BTreeMap<String, i64>,
}

/// HSK habits export used by the sync preview.
#[derive(Clone, Debug, Default)]
pub struct HskPayload {
    #[allow(dead_code)]
    pub database: String,
    pub habits: Vec<HskHabit>,
}

/// One TickTick habit with Done dates.
#[derive(Clone, Debug)]
pub struct TickTickHabit {
    pub id: String,
    pub name: String,
    /// `None` when the source did not include `icon_res` (local SQLite).
    pub icon_res: Option<String>,
    #[allow(dead_code)]
    pub habit_type: String,
    #[allow(dead_code)]
    pub archived: bool,
    #[allow(dead_code)]
    pub archived_time: Option<String>,
    #[allow(dead_code)]
    pub created_time: Option<String>,
    pub total_check_ins: i64,
    pub dates: Vec<String>,
    pub date_count: usize,
}

/// TickTick habits export from local SQLite and/or Open API.
#[derive(Clone, Debug, Default)]
pub struct TickTickPayload {
    pub database: String,
    pub source: String,
    pub habit_count: usize,
    pub habits: Vec<TickTickHabit>,
}

#[derive(Clone, Debug)]
pub struct NameConflict {
    pub source: String,
    pub name: String,
    pub count: usize,
}

#[derive(Clone, Debug, Default)]
pub struct DateRange {
    pub hsk_earliest: Option<String>,
    pub ticktick_earliest: Option<String>,
    pub from: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct HabitCounts {
    pub hsk: usize,
    pub ticktick: usize,
    pub matched: usize,
    pub only_hsk: usize,
    pub only_ticktick: usize,
    pub name_conflicts: usize,
}

#[derive(Clone, Debug, Default)]
pub struct TransferTotals {
    pub to_ticktick_done: usize,
    pub to_hsk_done: usize,
    pub gap_not_done_to_hsk: usize,
    pub protected_numeric: usize,
    pub hsk_not_done_after_last_done: usize,
}

#[derive(Clone, Debug)]
pub struct MatchedHabit {
    pub name: String,
    pub hsk_id: Option<i64>,
    pub ticktick_id: String,
    pub last_done: Option<String>,
    pub to_ticktick_done_dates: Vec<String>,
    pub to_hsk_done_dates: Vec<String>,
    pub gap_not_done_to_hsk_dates: Vec<String>,
    pub protected_numeric_dates: Vec<String>,
    pub hsk_not_done_after_last_done_dates: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct CreateInTickTick {
    pub name: String,
    pub done_dates: Vec<String>,
    pub done_dates_count: usize,
}

#[derive(Clone, Debug)]
pub struct CreateInHsk {
    pub name: String,
    pub done_dates: Vec<String>,
    pub done_dates_count: usize,
    pub gap_not_done_dates: Vec<String>,
    pub gap_not_done_count: usize,
}

#[derive(Clone, Debug)]
pub struct MissingIcon {
    pub name: String,
    pub ticktick_id: String,
}

/// Dry-run comparison of HSK and TickTick habits.
#[derive(Clone, Debug)]
pub struct SyncReport {
    pub today: String,
    pub ticktick_source: String,
    pub date_range: DateRange,
    pub habit_counts: HabitCounts,
    pub transfer_totals: TransferTotals,
    pub matched: Vec<MatchedHabit>,
    pub only_hsk: Vec<CreateInTickTick>,
    pub only_ticktick: Vec<CreateInHsk>,
    pub missing_icons: Vec<MissingIcon>,
    pub name_conflicts: Vec<NameConflict>,
}

#[derive(Clone, Debug, Default)]
pub struct AppliedCounts {
    pub created_in_ticktick: usize,
    pub created_in_hsk: usize,
    pub to_ticktick_done: usize,
    pub to_hsk_done: usize,
    pub gap_not_done_to_hsk: usize,
    pub fixed_icons: usize,
}

#[derive(Clone, Debug, Default)]
pub struct ApplyResult {
    pub applied: AppliedCounts,
    pub errors: Vec<String>,
    pub error_count: usize,
}

/// Compare HSK and TickTick habits and return a transfer plan without writing.
pub fn build_preview(hsk: &HskPayload, ticktick: &TickTickPayload, today: CivilDate) -> SyncReport {
    let as_of = today.format();
    let date_range = earliest_iso_dates(hsk, Some(ticktick));
    let (hsk_by_name, hsk_dupes) = index_hsk_habits(&hsk.habits);
    let (tt_by_name, tt_dupes) = index_ticktick_habits(&ticktick.habits);

    let mut name_conflicts = hsk_dupes;
    name_conflicts.extend(tt_dupes);
    let conflicted: BTreeSet<String> = name_conflicts
        .iter()
        .map(|item| item.name.clone())
        .collect();

    let hsk_names: BTreeSet<String> = hsk_by_name.keys().cloned().collect();
    let tt_names: BTreeSet<String> = tt_by_name.keys().cloned().collect();
    let matched_names: Vec<String> = hsk_names
        .intersection(&tt_names)
        .filter(|name| !conflicted.contains(*name))
        .cloned()
        .collect();
    let only_hsk_names: Vec<String> = hsk_names
        .difference(&tt_names)
        .filter(|name| !conflicted.contains(*name))
        .cloned()
        .collect();
    let only_tt_names: Vec<String> = tt_names
        .difference(&hsk_names)
        .filter(|name| !conflicted.contains(*name))
        .cloned()
        .collect();

    let mut totals = TransferTotals::default();
    let mut matched = Vec::new();
    for name in &matched_names {
        let detail = preview_matched_habit(&hsk_by_name[name], &tt_by_name[name], &as_of);
        totals.to_ticktick_done += detail.to_ticktick_done_dates.len();
        totals.to_hsk_done += detail.to_hsk_done_dates.len();
        totals.gap_not_done_to_hsk += detail.gap_not_done_to_hsk_dates.len();
        totals.protected_numeric += detail.protected_numeric_dates.len();
        totals.hsk_not_done_after_last_done += detail.hsk_not_done_after_last_done_dates.len();
        matched.push(detail);
    }

    let mut create_in_ticktick = Vec::new();
    for name in &only_hsk_names {
        let detail = preview_create_in_ticktick(&hsk_by_name[name], &as_of);
        totals.to_ticktick_done += detail.done_dates_count;
        create_in_ticktick.push(detail);
    }

    let mut create_in_hsk = Vec::new();
    for name in &only_tt_names {
        let detail = preview_create_in_hsk(&tt_by_name[name], &as_of);
        totals.to_hsk_done += detail.done_dates_count;
        totals.gap_not_done_to_hsk += detail.gap_not_done_count;
        create_in_hsk.push(detail);
    }

    SyncReport {
        today: as_of,
        ticktick_source: ticktick_source_label(ticktick),
        date_range,
        habit_counts: HabitCounts {
            hsk: hsk.habits.len(),
            ticktick: ticktick.habits.len(),
            matched: matched_names.len(),
            only_hsk: only_hsk_names.len(),
            only_ticktick: only_tt_names.len(),
            name_conflicts: name_conflicts.len(),
        },
        transfer_totals: totals,
        matched,
        only_hsk: create_in_ticktick,
        only_ticktick: create_in_hsk,
        missing_icons: missing_ticktick_icons(ticktick),
        name_conflicts,
    }
}

/// Earliest check-in ISO dates from HSK and TickTick payloads.
pub fn earliest_iso_dates(hsk: &HskPayload, ticktick: Option<&TickTickPayload>) -> DateRange {
    let hsk_earliest = earliest_iso_from_hsk(hsk);
    let tt_earliest = earliest_iso_from_ticktick(ticktick);
    let from = match (&hsk_earliest, &tt_earliest) {
        (Some(left), Some(right)) => Some(left.min(right).clone()),
        (Some(left), None) => Some(left.clone()),
        (None, Some(right)) => Some(right.clone()),
        (None, None) => None,
    };
    DateRange {
        hsk_earliest,
        ticktick_earliest: tt_earliest,
        from,
    }
}

/// TickTick `YYYYMMDD` lower bound from the earliest known dates.
pub fn from_stamp_for_api_export(hsk: &HskPayload, ticktick: Option<&TickTickPayload>) -> i32 {
    match earliest_iso_dates(hsk, ticktick).from {
        Some(day) => iso_to_ticktick_stamp(&day).unwrap_or(FALLBACK_FROM_STAMP),
        None => FALLBACK_FROM_STAMP,
    }
}

/// Whether the plan should be offered for apply.
pub fn needs_apply(report: &SyncReport) -> bool {
    let totals = &report.transfer_totals;
    let counts = &report.habit_counts;
    let work = totals.to_ticktick_done
        + totals.to_hsk_done
        + totals.gap_not_done_to_hsk
        + counts.only_hsk
        + counts.only_ticktick
        + report.missing_icons.len();
    work > 0 || counts.name_conflicts > 0
}

/// Short human-readable summary of a sync preview report.
pub fn format_preview(report: &SyncReport, title: Option<&str>) -> String {
    let counts = &report.habit_counts;
    let totals = &report.transfer_totals;
    let mut lines = vec![
        title
            .unwrap_or("TickTick sync preview (dry-run, no writes)")
            .to_string(),
        format!("Today: {}", report.today),
    ];
    if !report.ticktick_source.trim().is_empty() {
        lines.push(format!("TickTick source: {}", report.ticktick_source));
    }
    if report.date_range.hsk_earliest.is_some() || report.date_range.ticktick_earliest.is_some() {
        lines.push(format!(
            "  Earliest HSK: {}",
            report.date_range.hsk_earliest.as_deref().unwrap_or("—")
        ));
        lines.push(format!(
            "  Earliest TickTick: {}",
            report
                .date_range
                .ticktick_earliest
                .as_deref()
                .unwrap_or("—")
        ));
    }
    lines.extend([
        String::new(),
        "Habits:".into(),
        format!("  HSK total: {}", counts.hsk),
        format!("  TickTick total: {}", counts.ticktick),
        format!("  Matched by name: {}", counts.matched),
        format!(
            "  Only in HSK (would create in TickTick): {}",
            counts.only_hsk
        ),
        format!(
            "  Only in TickTick (would create in HSK): {}",
            counts.only_ticktick
        ),
        format!("  Name conflicts: {}", counts.name_conflicts),
        format!(
            "  TickTick habits missing icon: {}",
            report.missing_icons.len()
        ),
        String::new(),
        "Values that would transfer:".into(),
        format!("  → TickTick Done: {}", totals.to_ticktick_done),
        format!("  → HSK Done (write 1): {}", totals.to_hsk_done),
        format!(
            "  → HSK Not done gap fill (write 0): {}",
            totals.gap_not_done_to_hsk
        ),
        format!(
            "  Protected numeric (HSK > 0 kept): {}",
            totals.protected_numeric
        ),
        format!(
            "  HSK Not done after last Done (left as-is): {}",
            totals.hsk_not_done_after_last_done
        ),
    ]);
    if !report.name_conflicts.is_empty() {
        lines.push(String::new());
        lines.push("Name conflicts:".into());
        for item in &report.name_conflicts {
            lines.push(format!(
                "  - {}: {} ({} habits)",
                item.source, item.name, item.count
            ));
        }
    }
    if !report.only_hsk.is_empty() {
        lines.push(String::new());
        lines.push("Only in HSK:".into());
        for item in report.only_hsk.iter().take(SUMMARY_LIST_LIMIT) {
            lines.push(format!(
                "  - {}: {} Done → TickTick",
                item.name, item.done_dates_count
            ));
        }
        let leftover = report.only_hsk.len().saturating_sub(SUMMARY_LIST_LIMIT);
        if leftover > 0 {
            lines.push(format!("  … and {leftover} more"));
        }
    }
    if !report.only_ticktick.is_empty() {
        lines.push(String::new());
        lines.push("Only in TickTick:".into());
        for item in report.only_ticktick.iter().take(SUMMARY_LIST_LIMIT) {
            lines.push(format!(
                "  - {}: {} Done + {} gap 0 → HSK",
                item.name, item.done_dates_count, item.gap_not_done_count
            ));
        }
        let leftover = report
            .only_ticktick
            .len()
            .saturating_sub(SUMMARY_LIST_LIMIT);
        if leftover > 0 {
            lines.push(format!("  … and {leftover} more"));
        }
    }
    if !report.missing_icons.is_empty() {
        lines.push(String::new());
        lines.push("TickTick habits missing icon (set default reading icon):".into());
        for item in report.missing_icons.iter().take(SUMMARY_LIST_LIMIT) {
            lines.push(format!("  - {}", item.name));
        }
        let leftover = report
            .missing_icons
            .len()
            .saturating_sub(SUMMARY_LIST_LIMIT);
        if leftover > 0 {
            lines.push(format!("  … and {leftover} more"));
        }
    }
    lines.join("\n")
}

/// Format apply-sync result for a dialog.
pub fn format_result(result: &ApplyResult) -> String {
    let applied = &result.applied;
    let hsk_values_changed = applied.to_hsk_done + applied.gap_not_done_to_hsk;
    let tt_values_changed = applied.to_ticktick_done;
    let mut lines = vec![
        "TickTick sync finished".into(),
        String::new(),
        "HSK ← from TickTick:".into(),
        format!("  Habits created: {}", applied.created_in_hsk),
        format!("  Values changed: {hsk_values_changed}"),
        format!("    Done (wrote 1): {}", applied.to_hsk_done),
        format!("    Not done (wrote 0): {}", applied.gap_not_done_to_hsk),
        String::new(),
        "TickTick ← from HSK:".into(),
        format!("  Habits created: {}", applied.created_in_ticktick),
        format!("  Default icons set: {}", applied.fixed_icons),
        format!("  Values transferred (Done): {tt_values_changed}"),
        String::new(),
        format!(
            "Total values changed: {}",
            hsk_values_changed + tt_values_changed
        ),
        format!("Errors: {}", result.error_count),
    ];
    if !result.errors.is_empty() {
        lines.push(String::new());
        lines.push("First errors:".into());
        for err in &result.errors {
            lines.push(format!("  - {err}"));
        }
    }
    lines.join("\n")
}

/// Union TickTick habit dates from local SQLite and Open API by name.
pub fn merge_payloads(payloads: &[TickTickPayload]) -> TickTickPayload {
    let mut habits_by_name: HashMap<String, TickTickHabit> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    let mut sources: Vec<String> = Vec::new();
    let mut databases: Vec<String> = Vec::new();
    for payload in payloads {
        let source = payload.source.trim();
        if !source.is_empty() && !sources.iter().any(|item| item == source) {
            sources.push(source.to_string());
        }
        let database = payload.database.trim();
        if !database.is_empty() && !databases.iter().any(|item| item == database) {
            databases.push(database.to_string());
        }
        let prefer_ids = source == "open-api" || database == "ticktick-open-api";
        for habit in &payload.habits {
            let name = habit.name.trim().to_string();
            if name.is_empty() {
                continue;
            }
            let incoming_dates: BTreeSet<String> = habit
                .dates
                .iter()
                .filter(|day| !day.is_empty())
                .cloned()
                .collect();
            if let Some(current) = habits_by_name.get_mut(&name) {
                let mut dates: BTreeSet<String> = current.dates.iter().cloned().collect();
                dates.extend(incoming_dates);
                current.dates = dates.into_iter().collect();
                current.date_count = current.dates.len();
                if prefer_ids && !habit.id.is_empty() {
                    current.id = habit.id.clone();
                }
                if habit.icon_res.is_some() {
                    current.icon_res = habit.icon_res.clone();
                }
                current.total_check_ins = current.total_check_ins.max(habit.total_check_ins);
            } else {
                let mut merged = habit.clone();
                merged.name = name.clone();
                merged.dates = incoming_dates.into_iter().collect();
                merged.date_count = merged.dates.len();
                habits_by_name.insert(name.clone(), merged);
                order.push(name);
            }
        }
    }
    let habits: Vec<TickTickHabit> = order
        .into_iter()
        .filter_map(|name| habits_by_name.remove(&name))
        .collect();
    TickTickPayload {
        database: databases.join(" + "),
        source: sources.join("+"),
        habit_count: habits.len(),
        habits,
    }
}

fn index_hsk_habits(habits: &[HskHabit]) -> (BTreeMap<String, HskHabit>, Vec<NameConflict>) {
    let mut buckets: BTreeMap<String, Vec<HskHabit>> = BTreeMap::new();
    for habit in habits {
        let name = habit.name.trim().to_string();
        if name.is_empty() {
            continue;
        }
        buckets.entry(name).or_default().push(habit.clone());
    }
    unique_or_conflicts(buckets, "hsk")
}

fn index_ticktick_habits(
    habits: &[TickTickHabit],
) -> (BTreeMap<String, TickTickHabit>, Vec<NameConflict>) {
    let mut buckets: BTreeMap<String, Vec<TickTickHabit>> = BTreeMap::new();
    for habit in habits {
        let name = habit.name.trim().to_string();
        if name.is_empty() {
            continue;
        }
        buckets.entry(name).or_default().push(habit.clone());
    }
    unique_or_conflicts(buckets, "ticktick")
}

fn unique_or_conflicts<T: Clone>(
    buckets: BTreeMap<String, Vec<T>>,
    source: &str,
) -> (BTreeMap<String, T>, Vec<NameConflict>) {
    let mut unique = BTreeMap::new();
    let mut conflicts = Vec::new();
    for (name, group) in buckets {
        if group.len() == 1 {
            if let Some(habit) = group.into_iter().next() {
                unique.insert(name, habit);
            }
        } else {
            conflicts.push(NameConflict {
                source: source.to_string(),
                name,
                count: group.len(),
            });
        }
    }
    (unique, conflicts)
}

fn preview_matched_habit(hsk: &HskHabit, tt: &TickTickHabit, as_of: &str) -> MatchedHabit {
    let values: BTreeMap<String, i64> = hsk
        .values
        .iter()
        .filter(|(day, _)| day.as_str() <= as_of)
        .map(|(day, value)| (day.clone(), *value))
        .collect();
    let hsk_done: BTreeSet<String> = values
        .iter()
        .filter(|(_, value)| **value >= DONE_MIN)
        .map(|(day, _)| day.clone())
        .collect();
    let tt_done: BTreeSet<String> = tt
        .dates
        .iter()
        .filter(|day| !day.is_empty() && day.as_str() <= as_of)
        .cloned()
        .collect();
    let all_done: BTreeSet<String> = hsk_done.union(&tt_done).cloned().collect();
    let last_done = all_done.iter().next_back().cloned();

    let mut to_ticktick = Vec::new();
    let mut to_hsk_done = Vec::new();
    let mut gap_not_done = Vec::new();
    let mut protected_numeric = Vec::new();
    let mut hsk_not_done_after = Vec::new();

    let mut recorded: BTreeSet<String> = values.keys().cloned().collect();
    recorded.extend(tt_done.iter().cloned());
    if let (Some(last_done_iso), Some(first_recorded)) = (&last_done, recorded.iter().next()) {
        if let (Some(first_day), Some(last_day)) = (
            CivilDate::parse(first_recorded),
            CivilDate::parse(last_done_iso),
        ) {
            for day in dates_between(first_day, last_day) {
                let iso = day.format();
                let hsk_value = values.get(&iso).copied();
                let tt_is_done = tt_done.contains(&iso);
                let hsk_is_done = hsk_value.is_some_and(|value| value >= DONE_MIN);
                if hsk_is_done && !tt_is_done {
                    to_ticktick.push(iso);
                } else if tt_is_done && (hsk_value.is_none() || hsk_value == Some(0)) {
                    to_hsk_done.push(iso);
                } else if tt_is_done && hsk_value.is_some_and(|value| value > DONE_MIN) {
                    protected_numeric.push(iso);
                } else if hsk_value.is_none() && !tt_is_done {
                    gap_not_done.push(iso);
                }
            }
            let after_start = last_day.add_days(1);
            if let Some(as_of_day) = CivilDate::parse(as_of) {
                for day in dates_between(after_start, as_of_day) {
                    let iso = day.format();
                    let hsk_value = values.get(&iso).copied();
                    let tt_is_done = tt_done.contains(&iso);
                    if hsk_value == Some(0) && !tt_is_done {
                        hsk_not_done_after.push(iso);
                    }
                }
            }
        }
    }

    MatchedHabit {
        name: hsk.name.trim().to_string(),
        hsk_id: Some(hsk.id),
        ticktick_id: tt.id.clone(),
        last_done,
        to_ticktick_done_dates: to_ticktick,
        to_hsk_done_dates: to_hsk_done,
        gap_not_done_to_hsk_dates: gap_not_done,
        protected_numeric_dates: protected_numeric,
        hsk_not_done_after_last_done_dates: hsk_not_done_after,
    }
}

fn preview_create_in_ticktick(hsk: &HskHabit, as_of: &str) -> CreateInTickTick {
    let done_dates: Vec<String> = hsk
        .values
        .iter()
        .filter(|(day, value)| day.as_str() <= as_of && **value >= DONE_MIN)
        .map(|(day, _)| day.clone())
        .collect();
    CreateInTickTick {
        name: hsk.name.trim().to_string(),
        done_dates_count: done_dates.len(),
        done_dates,
    }
}

fn preview_create_in_hsk(tt: &TickTickHabit, as_of: &str) -> CreateInHsk {
    let done_dates: Vec<String> = tt
        .dates
        .iter()
        .filter(|day| !day.is_empty() && day.as_str() <= as_of)
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let last_done = done_dates.last().cloned();
    let mut gap_days = Vec::new();
    if let (Some(first), Some(last)) = (
        done_dates.first().and_then(|day| CivilDate::parse(day)),
        last_done.as_deref().and_then(CivilDate::parse),
    ) {
        let done_set: BTreeSet<&str> = done_dates.iter().map(String::as_str).collect();
        for day in dates_between(first, last) {
            let iso = day.format();
            if !done_set.contains(iso.as_str()) {
                gap_days.push(iso);
            }
        }
    }
    CreateInHsk {
        name: tt.name.trim().to_string(),
        done_dates_count: done_dates.len(),
        gap_not_done_count: gap_days.len(),
        done_dates,
        gap_not_done_dates: gap_days,
    }
}

fn missing_ticktick_icons(ticktick: &TickTickPayload) -> Vec<MissingIcon> {
    let mut missing = Vec::new();
    for habit in &ticktick.habits {
        let Some(icon_res) = habit.icon_res.as_deref() else {
            continue;
        };
        let habit_id = habit.id.trim();
        if habit_id.is_empty() || !ticktick_habit_icon_is_missing(Some(icon_res)) {
            continue;
        }
        missing.push(MissingIcon {
            name: habit.name.trim().to_string(),
            ticktick_id: habit_id.to_string(),
        });
    }
    missing
}

fn ticktick_source_label(payload: &TickTickPayload) -> String {
    let source = payload.source.trim();
    if source.contains("open-api") && source.contains("local-sqlite") {
        return "TickTick Open API + local SQLite".into();
    }
    if source == "open-api" {
        return "TickTick Open API".into();
    }
    if source == "local-sqlite" {
        return "local TickTick SQLite".into();
    }
    let database = payload.database.trim();
    if database.contains("ticktick-open-api") && database.contains("TickTick.db") {
        return "TickTick Open API + local SQLite".into();
    }
    if database == "ticktick-open-api" {
        return "TickTick Open API".into();
    }
    if !database.is_empty() {
        return "local TickTick SQLite".into();
    }
    String::new()
}

fn earliest_iso_from_hsk(payload: &HskPayload) -> Option<String> {
    let mut earliest: Option<String> = None;
    for habit in &payload.habits {
        for day in habit.values.keys() {
            earliest = consider_iso(day, earliest);
        }
    }
    earliest
}

fn earliest_iso_from_ticktick(payload: Option<&TickTickPayload>) -> Option<String> {
    let payload = payload?;
    let mut earliest: Option<String> = None;
    for habit in &payload.habits {
        for day in &habit.dates {
            earliest = consider_iso(day, earliest);
        }
    }
    earliest
}

fn consider_iso(day: &str, earliest: Option<String>) -> Option<String> {
    let text = day.trim();
    if CivilDate::parse(text).is_none() {
        return earliest;
    }
    match earliest {
        Some(current) if text >= current.as_str() => Some(current),
        _ => Some(text.to_string()),
    }
}

fn dates_between(start: CivilDate, end: CivilDate) -> Vec<CivilDate> {
    if end.day_number() < start.day_number() {
        return Vec::new();
    }
    let mut days = Vec::new();
    let mut current = start;
    loop {
        days.push(current);
        if current == end {
            break;
        }
        current = current.add_days(1);
    }
    days
}

#[cfg(test)]
pub(crate) fn hsk_habit(id: i64, name: &str, values: &[(&str, i64)], is_bool: bool) -> HskHabit {
    HskHabit {
        id,
        name: name.into(),
        is_bool,
        values: values
            .iter()
            .map(|(day, value)| ((*day).to_string(), *value))
            .collect(),
    }
}

#[cfg(test)]
pub(crate) fn tt_habit(
    id: &str,
    name: &str,
    dates: &[&str],
    icon_res: Option<&str>,
) -> TickTickHabit {
    TickTickHabit {
        id: id.into(),
        name: name.into(),
        icon_res: icon_res.map(str::to_string),
        habit_type: "Boolean".into(),
        archived: false,
        archived_time: None,
        created_time: None,
        total_check_ins: dates.len() as i64,
        dates: dates.iter().map(|day| (*day).to_string()).collect(),
        date_count: dates.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn today(text: &str) -> CivilDate {
        CivilDate::parse(text).unwrap()
    }

    #[test]
    fn match_by_exact_name_and_done_wins_zero() {
        let report = build_preview(
            &HskPayload {
                database: "hsk.db".into(),
                habits: vec![hsk_habit(
                    1,
                    " English ",
                    &[("2026-08-01", 1), ("2026-08-02", 0)],
                    true,
                )],
            },
            &TickTickPayload {
                database: "tt.db".into(),
                habits: vec![tt_habit(
                    "t1",
                    "English",
                    &["2026-08-02", "2026-08-03"],
                    None,
                )],
                ..TickTickPayload::default()
            },
            today("2026-08-05"),
        );
        assert_eq!(report.habit_counts.matched, 1);
        let matched = &report.matched[0];
        assert_eq!(matched.name, "English");
        assert_eq!(matched.to_ticktick_done_dates, vec!["2026-08-01"]);
        assert_eq!(matched.to_hsk_done_dates, vec!["2026-08-02", "2026-08-03"]);
        assert_eq!(report.transfer_totals.to_ticktick_done, 1);
        assert_eq!(report.transfer_totals.to_hsk_done, 2);
    }

    #[test]
    fn numeric_value_not_overwritten() {
        let report = build_preview(
            &HskPayload {
                habits: vec![hsk_habit(2, "Pages", &[("2026-08-01", 100)], false)],
                ..HskPayload::default()
            },
            &TickTickPayload {
                habits: vec![tt_habit("t2", "Pages", &["2026-08-01"], None)],
                ..TickTickPayload::default()
            },
            today("2026-08-02"),
        );
        let matched = &report.matched[0];
        assert_eq!(matched.protected_numeric_dates, vec!["2026-08-01"]);
        assert!(matched.to_hsk_done_dates.is_empty());
        assert_eq!(report.transfer_totals.protected_numeric, 1);
    }

    #[test]
    fn gap_fill_only_until_last_done() {
        let report = build_preview(
            &HskPayload {
                habits: vec![hsk_habit(
                    3,
                    "Walk",
                    &[("2026-08-01", 1), ("2026-08-04", 0)],
                    true,
                )],
                ..HskPayload::default()
            },
            &TickTickPayload {
                habits: vec![tt_habit("t3", "Walk", &["2026-08-03"], None)],
                ..TickTickPayload::default()
            },
            today("2026-08-05"),
        );
        let matched = &report.matched[0];
        assert_eq!(matched.last_done.as_deref(), Some("2026-08-03"));
        assert_eq!(matched.gap_not_done_to_hsk_dates, vec!["2026-08-02"]);
        assert_eq!(
            matched.hsk_not_done_after_last_done_dates,
            vec!["2026-08-04"]
        );
        assert!(!matched
            .gap_not_done_to_hsk_dates
            .iter()
            .any(|day| day == "2026-08-05"));
        assert_eq!(matched.to_ticktick_done_dates, vec!["2026-08-01"]);
        assert_eq!(matched.to_hsk_done_dates, vec!["2026-08-03"]);
    }

    #[test]
    fn only_one_side_counts_as_create_and_transfer() {
        let report = build_preview(
            &HskPayload {
                habits: vec![hsk_habit(
                    4,
                    "SoloHSK",
                    &[("2026-08-01", 1), ("2026-08-02", 0)],
                    true,
                )],
                ..HskPayload::default()
            },
            &TickTickPayload {
                habits: vec![tt_habit(
                    "t4",
                    "SoloTT",
                    &["2026-08-01", "2026-08-03"],
                    None,
                )],
                ..TickTickPayload::default()
            },
            today("2026-08-03"),
        );
        assert_eq!(report.habit_counts.only_hsk, 1);
        assert_eq!(report.habit_counts.only_ticktick, 1);
        assert_eq!(report.only_hsk[0].done_dates, vec!["2026-08-01"]);
        assert_eq!(report.only_ticktick[0].done_dates_count, 2);
        assert_eq!(report.only_ticktick[0].gap_not_done_count, 1);
        assert_eq!(report.transfer_totals.to_ticktick_done, 1);
        assert_eq!(report.transfer_totals.to_hsk_done, 2);
        assert_eq!(report.transfer_totals.gap_not_done_to_hsk, 1);
    }

    #[test]
    fn duplicate_names_are_conflicts() {
        let report = build_preview(
            &HskPayload {
                habits: vec![
                    hsk_habit(1, "English", &[("2026-08-01", 1)], true),
                    hsk_habit(2, "English", &[("2026-08-02", 1)], true),
                ],
                ..HskPayload::default()
            },
            &TickTickPayload {
                habits: vec![tt_habit("t1", "English", &["2026-08-01"], None)],
                ..TickTickPayload::default()
            },
            today("2026-08-02"),
        );
        assert_eq!(report.habit_counts.matched, 0);
        assert_eq!(report.habit_counts.name_conflicts, 1);
        assert_eq!(report.name_conflicts[0].source, "hsk");
        assert_eq!(report.name_conflicts[0].count, 2);
    }

    #[test]
    fn format_preview_mentions_dry_run() {
        let report = build_preview(
            &HskPayload::default(),
            &TickTickPayload::default(),
            today("2026-08-01"),
        );
        let text = format_preview(&report, None);
        assert!(text.contains("dry-run"));
        assert!(text.contains("Matched by name: 0"));
        assert!(text.contains("TickTick habits missing icon: 0"));
        assert!(!needs_apply(&report));
    }

    #[test]
    fn preview_lists_empty_icon_res_and_skips_absent_key() {
        let missing = build_preview(
            &HskPayload {
                habits: vec![hsk_habit(1, "English", &[], true)],
                ..HskPayload::default()
            },
            &TickTickPayload {
                habits: vec![tt_habit("t1", "English", &[], Some(""))],
                ..TickTickPayload::default()
            },
            today("2026-08-01"),
        );
        assert_eq!(missing.missing_icons.len(), 1);
        assert_eq!(missing.missing_icons[0].name, "English");
        assert_eq!(missing.missing_icons[0].ticktick_id, "t1");
        assert!(needs_apply(&missing));
        let text = format_preview(&missing, None);
        assert!(text.contains("TickTick habits missing icon: 1"));
        assert!(text.contains("TickTick habits missing icon (set default reading icon):"));

        let present = build_preview(
            &HskPayload {
                habits: vec![hsk_habit(1, "English", &[], true)],
                ..HskPayload::default()
            },
            &TickTickPayload {
                habits: vec![tt_habit("t1", "English", &[], Some("habit_reading"))],
                ..TickTickPayload::default()
            },
            today("2026-08-01"),
        );
        assert!(present.missing_icons.is_empty());

        let local_only = build_preview(
            &HskPayload {
                habits: vec![hsk_habit(1, "English", &[], true)],
                ..HskPayload::default()
            },
            &TickTickPayload {
                habits: vec![tt_habit("t1", "English", &[], None)],
                ..TickTickPayload::default()
            },
            today("2026-08-01"),
        );
        assert!(local_only.missing_icons.is_empty());
    }

    #[test]
    fn pre_2020_dates_already_in_ticktick_do_not_transfer() {
        let report = build_preview(
            &HskPayload {
                habits: vec![hsk_habit(1, "English", &[("2017-05-09", 1)], true)],
                ..HskPayload::default()
            },
            &TickTickPayload {
                habits: vec![tt_habit("t1", "English", &["2017-05-09"], None)],
                ..TickTickPayload::default()
            },
            today("2026-08-22"),
        );
        assert!(report.matched[0].to_ticktick_done_dates.is_empty());
        assert_eq!(report.date_range.from.as_deref(), Some("2017-05-09"));
        assert_eq!(
            report.date_range.hsk_earliest.as_deref(),
            Some("2017-05-09")
        );
        assert_eq!(
            report.date_range.ticktick_earliest.as_deref(),
            Some("2017-05-09")
        );
    }

    #[test]
    fn from_stamp_uses_earliest_of_both_sides() {
        let stamp = from_stamp_for_api_export(
            &HskPayload {
                habits: vec![hsk_habit(1, "English", &[("2018-01-01", 1)], true)],
                ..HskPayload::default()
            },
            Some(&TickTickPayload {
                habits: vec![tt_habit("t1", "English", &["2017-05-09"], None)],
                ..TickTickPayload::default()
            }),
        );
        assert_eq!(stamp, iso_to_ticktick_stamp("2017-05-09").unwrap());
    }

    #[test]
    fn from_stamp_falls_back_when_empty() {
        assert_eq!(
            from_stamp_for_api_export(&HskPayload::default(), None),
            FALLBACK_FROM_STAMP
        );
    }

    #[test]
    fn merge_unions_dates_and_prefers_api_id() {
        let merged = merge_payloads(&[
            TickTickPayload {
                source: "local-sqlite".into(),
                database: "C:/TickTick.db".into(),
                habits: vec![tt_habit("local-1", "English", &["2024-08-21"], None)],
                ..TickTickPayload::default()
            },
            TickTickPayload {
                source: "open-api".into(),
                database: "ticktick-open-api".into(),
                habits: vec![tt_habit("api-1", "English", &["2016-02-11"], None)],
                ..TickTickPayload::default()
            },
        ]);
        let english = &merged.habits[0];
        assert_eq!(english.id, "api-1");
        assert_eq!(english.dates, vec!["2016-02-11", "2024-08-21"]);
        assert_eq!(merged.source, "local-sqlite+open-api");
    }

    #[test]
    fn merge_copies_icon_res_from_api() {
        let merged = merge_payloads(&[
            TickTickPayload {
                source: "local-sqlite".into(),
                database: "C:/TickTick.db".into(),
                habits: vec![tt_habit("local-1", "English", &["2024-08-21"], None)],
                ..TickTickPayload::default()
            },
            TickTickPayload {
                source: "open-api".into(),
                database: "ticktick-open-api".into(),
                habits: vec![tt_habit("api-1", "English", &["2016-02-11"], Some(""))],
                ..TickTickPayload::default()
            },
        ]);
        assert_eq!(merged.habits[0].icon_res.as_deref(), Some(""));
    }

    #[test]
    fn format_result_shows_per_side_counts() {
        let text = format_result(&ApplyResult {
            applied: AppliedCounts {
                created_in_ticktick: 1,
                created_in_hsk: 2,
                to_ticktick_done: 10,
                to_hsk_done: 7,
                gap_not_done_to_hsk: 3,
                fixed_icons: 4,
            },
            error_count: 0,
            errors: Vec::new(),
        });
        assert!(text.contains("HSK ← from TickTick:"));
        assert!(text.contains("Values changed: 10"));
        assert!(text.contains("Done (wrote 1): 7"));
        assert!(text.contains("Not done (wrote 0): 3"));
        assert!(text.contains("TickTick ← from HSK:"));
        assert!(text.contains("Values transferred (Done): 10"));
        assert!(text.contains("Habits created: 1"));
        assert!(text.contains("Habits created: 2"));
        assert!(text.contains("Default icons set: 4"));
        assert!(text.contains("Total values changed: 20"));
    }
}
