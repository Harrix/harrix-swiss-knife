//! Text for the AI prompts of sets and workouts, and the answers read back.

use std::collections::{HashMap, HashSet};

use super::db::{Exercise, ExerciseType, ProcessRow, WorkoutItem};
use super::stopwatch::{is_minutes_unit, is_seconds_unit};

/// Exercises with their types.
#[derive(Clone, Default)]
pub struct Catalog {
    pub exercises: Vec<Exercise>,
    pub types: Vec<ExerciseType>,
}

/// One set as it is typed: exercise, type, and value.
pub type SetCells = [String; 3];

/// One set found in the catalog.
#[derive(Clone, Debug)]
pub struct PlannedSet {
    pub exercise: Exercise,
    pub type_id: i64,
    pub type_name: String,
    pub value: String,
}

impl Catalog {
    pub fn exercise(&self, name: &str) -> Option<&Exercise> {
        let wanted = name.trim().to_lowercase();
        if wanted.is_empty() {
            return None;
        }
        let same = |text: &str| text.trim().to_lowercase() == wanted;
        self.exercises
            .iter()
            .find(|row| same(&row.name))
            .or_else(|| self.exercises.iter().find(|row| same(&row.name_local)))
    }

    pub fn types_of(&self, exercise_id: i64) -> impl Iterator<Item = &ExerciseType> {
        self.types
            .iter()
            .filter(move |row| row.exercise_id == exercise_id)
    }

    fn resolve(&self, cells: &SetCells) -> Result<PlannedSet, String> {
        let [name, type_name, value] = cells;
        let exercise = self
            .exercise(name)
            .ok_or_else(|| format!("{}: exercise not found in catalog", name.trim()))?;
        let wanted = type_name.trim().to_lowercase();
        let found = self.types_of(exercise.id).find(|row| {
            [&row.name, &row.name_local]
                .into_iter()
                .any(|text| text.trim().to_lowercase() == wanted)
        });
        let found = match found {
            _ if wanted.is_empty() && exercise.is_type_required => {
                return Err(format!("{}: exercise type is required", exercise.name));
            }
            _ if wanted.is_empty() => None,
            None => {
                return Err(format!(
                    "{}: type '{}' not found",
                    exercise.name,
                    type_name.trim()
                ));
            }
            found => found,
        };
        let value = clean_value(value).ok_or_else(|| {
            format!(
                "{}: value '{}' is not a number",
                exercise.name,
                value.trim()
            )
        })?;
        Ok(PlannedSet {
            exercise: exercise.clone(),
            type_id: found.map_or(-1, |row| row.id),
            type_name: found.map_or_else(String::new, |row| row.name.clone()),
            value,
        })
    }

    /// Sets ready to save, and what is wrong with the other rows. Empty rows are skipped.
    pub fn read(&self, rows: &[SetCells]) -> (Vec<PlannedSet>, Vec<String>) {
        let (mut sets, mut errors) = (Vec::new(), Vec::new());
        for (index, cells) in rows.iter().enumerate() {
            if cells.iter().all(|cell| cell.trim().is_empty()) {
                continue;
            }
            match self.resolve(cells) {
                Ok(set) => sets.push(set),
                Err(error) => errors.push(format!("Row {}: {error}", index + 1)),
            }
        }
        (sets, errors)
    }

    fn type_list(&self, exercise_id: i64, with_modifier: bool) -> String {
        let types: Vec<String> = self
            .types_of(exercise_id)
            .map(|row| {
                let name = with_local(&row.name, &row.name_local);
                if with_modifier {
                    format!("{name} x{}", number(row.calories_modifier))
                } else {
                    name
                }
            })
            .collect();
        if types.is_empty() {
            "(none)".into()
        } else {
            types.join(", ")
        }
    }

    /// Catalog lines for the prompts that read sets.
    pub fn for_sets(&self) -> String {
        self.lines(|row| {
            format!(
                "{} | {} | types: {}",
                with_local(&row.name, &row.name_local),
                required(row),
                self.type_list(row.id, false)
            )
        })
    }

    /// Catalog lines for the prompt that makes a workout.
    pub fn for_workout(&self) -> String {
        self.lines(|row| {
            format!(
                "{} | unit {} | {} kcal/unit | {} | types: {}",
                with_local(&row.name, &row.name_local),
                unit_or_times(&row.unit),
                number(row.calories_per_unit),
                required(row),
                self.type_list(row.id, true)
            )
        })
    }

    fn lines(&self, line: impl Fn(&Exercise) -> String) -> String {
        if self.exercises.is_empty() {
            return "(none)".into();
        }
        self.exercises
            .iter()
            .map(line)
            .collect::<Vec<_>>()
            .join("\n")
    }
}

pub fn unit_or_times(unit: &str) -> &str {
    let unit = unit.trim();
    if unit.is_empty() {
        "times"
    } else {
        unit
    }
}

fn required(row: &Exercise) -> &'static str {
    if row.is_type_required {
        "type required"
    } else {
        "type optional"
    }
}

pub fn with_local(name: &str, local: &str) -> String {
    let local = local.trim();
    if local.is_empty() || local == name {
        name.to_string()
    } else {
        format!("{name} ({local})")
    }
}

/// Number without extra zeros.
pub fn number(value: f64) -> String {
    let text = format!("{value:.4}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// A number, or the number at the start of the text: `12,5 kg` is `12.5`.
pub fn clean_value(text: &str) -> Option<String> {
    let text = text.trim().replace(',', ".");
    let end = text
        .find(|ch: char| !ch.is_ascii_digit() && ch != '.')
        .unwrap_or(text.len());
    let value: f64 = text[..end].parse().ok()?;
    value.is_finite().then(|| number(value))
}

/// Rows of the answer; the title of a workout is separate.
pub fn parse_rows(text: &str) -> (Option<String>, Vec<SetCells>) {
    let mut title = None;
    let mut rows = Vec::new();
    for line in text.lines() {
        let line = line.trim_matches(['\r', ' ']);
        if line.trim().is_empty() || line.trim_start().starts_with("```") {
            continue;
        }
        let cells: Vec<&str> = line.split('\t').map(str::trim).collect();
        let first = cells[0].to_lowercase();
        if first == "title" && cells.len() > 1 {
            title = Some(cells[1].to_string()).filter(|title| !title.is_empty());
            continue;
        }
        if first == "exercise" {
            continue;
        }
        let row = match cells.as_slice() {
            [name] => [*name, "", ""],
            [name, value] => [*name, "", *value],
            [name, kind, value, ..] => [*name, *kind, *value],
            [] => continue,
        };
        rows.push(row.map(str::to_string));
    }
    (title, rows)
}

/// Recent sets as a table for the prompt.
pub fn recent_sets(rows: &[ProcessRow]) -> String {
    if rows.is_empty() {
        return "(none)".into();
    }
    let mut lines = vec!["Exercise\tType\tValue\tUnit\tDate".to_string()];
    lines.extend(rows.iter().map(|row| {
        [
            row.exercise_name.as_str(),
            &row.type_name,
            &row.value,
            unit_or_times(&row.unit),
            row.day(),
        ]
        .join("\t")
    }));
    lines.join("\n")
}

/// Answers of the "New workout" dialog.
#[derive(Clone, Debug, Default)]
pub struct Preferences {
    pub gender: String,
    pub duration_min: i64,
    /// Dumbbells, cardio, stretching, yoga, strength, something new.
    pub flags: [bool; 6],
    pub notes: String,
}

pub const PREFERENCE_NAMES: [&str; 6] = [
    "Dumbbells",
    "Cardio",
    "Stretching",
    "Yoga",
    "Strength",
    "Something new",
];
const PREFERENCE_LINES: [&str; 6] = [
    "- Prefer dumbbell exercises where they fit the catalog.",
    "- Include cardio exercises.",
    "- Include stretching / mobility exercises.",
    "- Include yoga-style exercises.",
    "- Emphasize strength / resistance exercises.",
    "- Include several catalog exercises that do NOT appear in recent sets. Prefer exercises the athlete has rarely or never logged.",
];

impl Preferences {
    /// `unused` are exercises that are not in the recent sets.
    pub fn text(&self, unused: &[String]) -> String {
        let mut lines: Vec<String> = PREFERENCE_LINES
            .iter()
            .zip(self.flags)
            .filter(|(_, on)| *on)
            .map(|(line, _)| line.to_string())
            .collect();
        if self.flags[5] && !unused.is_empty() {
            lines.push(format!(
                "- Exercises not in recent sets (pick from these when possible): {}",
                unused.join(", ")
            ));
        }
        let notes = self.notes.trim();
        if !notes.is_empty() {
            lines.push(format!("- Additional notes: {notes}"));
        }
        if lines.is_empty() {
            "No specific preferences.".into()
        } else {
            lines.join("\n")
        }
    }

    /// Title of the workout with the preferences it does not mention yet.
    pub fn title(&self, base: &str) -> String {
        let base = base.trim();
        let known = base.to_lowercase();
        let notes = self.notes.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut tags: Vec<&str> = PREFERENCE_NAMES
            .iter()
            .zip(self.flags)
            .filter(|(_, on)| *on)
            .map(|(name, _)| *name)
            .collect();
        if !notes.is_empty() {
            tags.push(&notes);
        }
        tags.retain(|tag| !known.contains(&tag.to_lowercase()));
        match (base.is_empty(), tags.is_empty()) {
            (_, true) => base.to_string(),
            (true, false) => tags.join(" · "),
            (false, false) => format!("{base} — {}", tags.join(" · ")),
        }
    }
}

/// Names from the catalog that are not in the recent sets.
pub fn unused_exercises(catalog: &Catalog, recent: &[ProcessRow]) -> Vec<String> {
    let used: HashSet<&str> = recent
        .iter()
        .map(|row| row.exercise_name.as_str())
        .collect();
    catalog
        .exercises
        .iter()
        .filter(|row| !used.contains(row.name.as_str()))
        .map(|row| row.name.clone())
        .collect()
}

/// Minutes for the exercises with 45 seconds of rest between them.
pub fn estimate_minutes(items: &[WorkoutItem]) -> i64 {
    if items.is_empty() {
        return 1;
    }
    let work: f64 = items
        .iter()
        .map(|item| {
            let value = item
                .target_value
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .unwrap_or(0.);
            if is_minutes_unit(&item.unit) {
                value * 60.
            } else if is_seconds_unit(&item.unit) {
                value
            } else {
                value * 5.
            }
        })
        .sum();
    let rest = 45. * (items.len() - 1) as f64;
    (((work + rest) / 60.).round() as i64).clamp(1, 240)
}

/// Names by how often they are in `recent`, most frequent first. Equal ones keep the
/// order they are met in, and the exercises without sets go last.
pub fn by_frequency(recent: &[String], all: &[String]) -> Vec<String> {
    let mut counts: HashMap<&str, (usize, usize)> = HashMap::new();
    for (index, name) in recent.iter().enumerate() {
        counts.entry(name).or_insert((0, index)).0 += 1;
    }
    let mut met: Vec<(&str, (usize, usize))> = counts.into_iter().collect();
    met.sort_by_key(|(_, (count, index))| (std::cmp::Reverse(*count), *index));
    let known: HashSet<&str> = all.iter().map(String::as_str).collect();
    let mut names: Vec<String> = met
        .iter()
        .filter(|(name, _)| known.contains(name))
        .map(|(name, _)| name.to_string())
        .collect();
    let listed: HashSet<String> = names.iter().cloned().collect();
    names.extend(all.iter().filter(|name| !listed.contains(*name)).cloned());
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> Catalog {
        let exercise = |id, name: &str, local: &str, required| Exercise {
            id,
            name: name.into(),
            unit: String::new(),
            is_type_required: required,
            calories_per_unit: 0.5,
            name_local: local.into(),
            is_favorite: false,
        };
        Catalog {
            exercises: vec![
                exercise(1, "Push-ups", "Отжимания", false),
                exercise(2, "Curl", "", true),
            ],
            types: vec![ExerciseType {
                id: 7,
                exercise_id: 2,
                exercise_name: "Curl".into(),
                name: "10 kg".into(),
                calories_modifier: 1.2,
                name_local: "10 кг".into(),
            }],
        }
    }

    fn cells(row: [&str; 3]) -> SetCells {
        row.map(str::to_string)
    }

    #[test]
    fn rows_are_found_by_both_names() {
        let (sets, errors) = catalog().read(&[
            cells(["отжимания", "", "12,50"]),
            cells(["CURL", "10 КГ", "8 times"]),
            cells(["", "", ""]),
            cells(["Curl", "", "8"]),
            cells(["Curl", "15 kg", "8"]),
            cells(["Run", "", "8"]),
            cells(["Push-ups", "", "many"]),
        ]);
        assert_eq!(sets.len(), 2);
        assert_eq!((sets[0].type_id, sets[0].value.as_str()), (-1, "12.5"));
        assert_eq!((sets[1].type_id, sets[1].type_name.as_str()), (7, "10 kg"));
        assert_eq!(
            errors,
            [
                "Row 4: Curl: exercise type is required",
                "Row 5: Curl: type '15 kg' not found",
                "Row 6: Run: exercise not found in catalog",
                "Row 7: Push-ups: value 'many' is not a number",
            ]
        );
    }

    #[test]
    fn answer_has_a_title_and_rows() {
        let text = "```tsv\nTitle\tLegs\nExercise\tType\tValue\nSquats\t\t20\nRun\t5\n```";
        let (title, rows) = parse_rows(text);
        assert_eq!(title.as_deref(), Some("Legs"));
        assert_eq!(rows, [cells(["Squats", "", "20"]), cells(["Run", "", "5"])]);
    }

    #[test]
    fn catalog_lines_match_python() {
        let lines = catalog().for_workout();
        assert_eq!(
            lines,
            "Push-ups (Отжимания) | unit times | 0.5 kcal/unit | type optional | types: (none)\n\
             Curl | unit times | 0.5 kcal/unit | type required | types: 10 kg (10 кг) x1.2"
        );
    }

    #[test]
    fn preferences_make_text_and_title() {
        let mut prefs = Preferences::default();
        assert_eq!(prefs.text(&[]), "No specific preferences.");
        assert_eq!(prefs.title("Legs"), "Legs");
        prefs.flags[1] = true;
        prefs.flags[4] = true;
        prefs.notes = "no  jumping".into();
        assert_eq!(
            prefs.title("Strength day"),
            "Strength day — Cardio · no jumping"
        );
        assert!(prefs.text(&[]).ends_with("- Additional notes: no  jumping"));
    }

    #[test]
    fn frequency_keeps_the_order_of_equal_names() {
        let list =
            |names: &[&str]| -> Vec<String> { names.iter().map(|n| n.to_string()).collect() };
        assert_eq!(
            by_frequency(
                &list(&["b", "a", "a", "c", "gone"]),
                &list(&["d", "a", "b", "c"])
            ),
            list(&["a", "b", "c", "d"])
        );
    }
}
