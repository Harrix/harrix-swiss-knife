//! Monthly goals: what is left to reach the last month and the best one.

use crate::soft_calendar::{days_in_month, CivilDate};

/// Totals of the compared months, the current one first.
#[derive(Clone, Debug, PartialEq)]
pub struct Goal {
    pub current: f64,
    pub last: f64,
    pub max: f64,
    /// Place of the best month: 0 is the current one.
    pub max_index: usize,
    pub today: f64,
    /// Days after today till the end of the month.
    pub days_left: u32,
}

impl Goal {
    pub fn new(totals: &[f64], today: f64, date: CivilDate) -> Self {
        let mut best = (0, 0.);
        for (index, total) in totals.iter().enumerate() {
            if *total > best.1 {
                best = (index, *total);
            }
        }
        Self {
            current: totals.first().copied().unwrap_or(0.),
            last: totals.get(1).copied().unwrap_or(0.),
            max: best.1,
            max_index: best.0,
            today,
            days_left: days_in_month(date.year, date.month).saturating_sub(date.day),
        }
    }

    pub fn to_last(&self) -> f64 {
        (self.last - self.current).max(0.)
    }

    pub fn to_max(&self) -> f64 {
        (self.max - self.current).max(0.)
    }

    /// Whole units for each of the days that are left after today.
    pub fn per_day(&self, remaining: f64) -> f64 {
        if self.days_left == 0 {
            0.
        } else {
            (remaining / f64::from(self.days_left)).ceil()
        }
    }

    /// Whole units for each day, today included.
    fn per_day_with_today(&self) -> f64 {
        (self.to_max() / f64::from(self.days_left + 1)).ceil()
    }

    /// Two lines under the chart of an exercise. The first one is bold.
    pub fn exercise_text(&self, months: i64, unit: &str) -> (String, String) {
        let unit = suffix(unit);
        let show = |value: f64| format!("{}{unit}", value as i64);
        let with_last = self.last > 0. && self.max_index != 1;
        let mut primary = format!(
            "Exercise goals · Current: {} · Max ({months} mo): {}",
            show(self.current),
            show(self.max)
        );
        let mut details = Vec::new();
        if with_last {
            primary.push_str(&format!(" · Last month: {}", show(self.last)));
            if self.to_last() > 0. {
                details.push(format!("To last month: {}", show(self.to_last())));
                if self.days_left > 0 {
                    details.push(format!(
                        "Per day (last month, {} left): {}",
                        self.days_left,
                        show(self.per_day(self.to_last()))
                    ));
                }
            } else {
                details.push("Last month goal reached".into());
            }
        }
        if self.to_max() > 0. {
            let daily = self.per_day_with_today();
            details.push(format!("To max: {}", show(self.to_max())));
            details.push(format!(
                "Per day incl. today ({}d): {}",
                self.days_left + 1,
                show(daily)
            ));
            details.push(if daily > self.today {
                format!("Still today: {}", show(daily - self.today))
            } else {
                format!("Today done ({})", show(self.today))
            });
            details.push(if self.days_left > 0 {
                format!(
                    "Per day for max ({} left): {}",
                    self.days_left,
                    show(self.per_day(self.to_max()))
                )
            } else {
                "Month ending — reach max today".into()
            });
        } else if self.max > 0. {
            details.push("Max goal reached".into());
        }
        (primary, details.join(" · "))
    }

    /// Lines for sets, calories, and the same months of different years.
    pub fn recommendations(&self, words: &GoalWords) -> String {
        let show = |value: f64| {
            let unit = suffix(words.unit);
            if words.decimals == 0 {
                format!("{}{unit}", value.round() as i64)
            } else {
                format!("{value:.*}{unit}", words.decimals)
            }
        };
        let mut lines = vec![
            format!("📊 {} Goal Recommendations", words.title),
            format!("📈 Current: {} {}", show(self.current), words.current),
        ];
        if self.last > 0. && self.max_index != 1 {
            lines.push(format!("📅 {}: {}", words.last, show(self.last)));
            if self.to_last() > 0. {
                lines.push(format!(
                    "📊 Remaining to {}: {}",
                    words.last.to_lowercase(),
                    show(self.to_last())
                ));
                if self.days_left > 0 {
                    lines.push(format!(
                        "📅 Needed per day for {} ({} left): {}",
                        words.last.to_lowercase(),
                        self.days_left,
                        show(self.per_day(self.to_last()))
                    ));
                }
            } else {
                lines.push(format!("🎉 {} goal already achieved!", words.last));
            }
        }
        lines.push(format!("🎯 Max: {} {}", show(self.max), words.range));
        if self.to_max() > 0. {
            let daily = self.per_day_with_today();
            lines.push(format!("⬆️ Remaining to max: {}", show(self.to_max())));
            lines.push(format!(
                "📊 Needed per day including today ({} days total): {}",
                self.days_left + 1,
                show(daily)
            ));
            lines.push(if daily > self.today {
                format!("🔥 Still needed today: {}", show(daily - self.today))
            } else {
                "✅ Today's goal achieved!".into()
            });
            if self.days_left > 0 {
                lines.push(format!(
                    "📅 Needed per day for max ({} left): {}",
                    self.days_left,
                    show(self.per_day(self.to_max()))
                ));
            }
        } else if self.max > 0. {
            lines.push("🎉 Max goal already achieved!".into());
        }
        lines.join("\n")
    }
}

pub struct GoalWords<'a> {
    pub title: &'a str,
    pub unit: &'a str,
    pub decimals: usize,
    /// "this month", or the current year.
    pub current: &'a str,
    pub last: &'a str,
    /// "over last N months".
    pub range: &'a str,
}

fn suffix(unit: &str) -> String {
    if unit.trim().is_empty() {
        String::new()
    } else {
        format!(" {}", unit.trim())
    }
}

/// True when a set of `added` units on this day brought the month to its best total.
pub fn reached_now(max: f64, after: f64, added: f64) -> bool {
    max > 0. && max - (after - added) > 0. && max - after <= 0.
}

/// The months to compare as `YYYY-MM`, the current one first.
pub fn month_keys(today: CivilDate, count: i64) -> Vec<String> {
    (0..count.max(1) as i32)
        .map(|back| today.add_months(-back).format()[..7].to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exercise_text_has_all_parts() {
        let day = CivilDate::new(2026, 12, 21);
        let goal = Goal::new(&[100., 150., 300.], 5., day);
        assert_eq!((goal.days_left, goal.max_index), (10, 2));
        let (primary, details) = goal.exercise_text(12, "kg");
        assert_eq!(
            primary,
            "Exercise goals · Current: 100 kg · Max (12 mo): 300 kg · Last month: 150 kg"
        );
        assert_eq!(
            details,
            "To last month: 50 kg · Per day (last month, 10 left): 5 kg · To max: 200 kg · \
             Per day incl. today (11d): 19 kg · Still today: 14 kg · Per day for max (10 left): 20 kg"
        );
    }

    #[test]
    fn best_current_month_is_reached() {
        let goal = Goal::new(&[300., 150.], 5., CivilDate::new(2026, 12, 31));
        assert!(goal.exercise_text(2, "").1.ends_with("Max goal reached"));
        assert!(reached_now(300., 305., 10.));
        assert!(!reached_now(300., 320., 10.));
        assert!(!reached_now(0., 5., 5.));
    }

    #[test]
    fn keys_go_back_from_the_current_month() {
        assert_eq!(
            month_keys(CivilDate::new(2026, 1, 31), 3),
            ["2026-01", "2025-12", "2025-11"]
        );
    }
}
