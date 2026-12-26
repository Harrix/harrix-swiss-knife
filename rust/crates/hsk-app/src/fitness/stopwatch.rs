//! Exercise timer of the lightbox: countdown, then the time of the exercise.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Countdown,
    Running,
    Finished,
}

/// Milliseconds are added by `advance`, so the logic does not depend on a clock.
#[derive(Clone, Debug, PartialEq)]
pub struct Stopwatch {
    countdown_ms: u64,
    limit_ms: Option<u64>,
    /// Finish at the limit; otherwise the time goes on and turns red.
    stop_at_limit: bool,
    pub phase: Phase,
    pub running: bool,
    elapsed_ms: u64,
}

impl Stopwatch {
    pub fn new(countdown_seconds: u32, limit_seconds: Option<u32>, stop_at_limit: bool) -> Self {
        Self {
            countdown_ms: u64::from(countdown_seconds) * 1000,
            limit_ms: limit_seconds
                .filter(|limit| *limit > 0)
                .map(|limit| u64::from(limit) * 1000),
            stop_at_limit,
            phase: Phase::Idle,
            running: false,
            elapsed_ms: 0,
        }
    }

    pub fn limit_seconds(&self) -> Option<u32> {
        self.limit_ms.map(|limit| (limit / 1000) as u32)
    }

    pub fn stops_at_limit(&self) -> bool {
        self.stop_at_limit
    }

    pub fn start(&mut self) {
        if matches!(self.phase, Phase::Idle | Phase::Finished) {
            self.elapsed_ms = 0;
            self.phase = if self.countdown_ms > 0 {
                Phase::Countdown
            } else {
                Phase::Running
            };
        }
        self.running = true;
    }

    pub fn pause(&mut self) {
        self.running = false;
    }

    pub fn stop(&mut self) {
        match self.phase {
            Phase::Idle => return,
            Phase::Countdown => self.elapsed_ms = 0,
            Phase::Running | Phase::Finished => {}
        }
        self.phase = Phase::Finished;
        self.running = false;
    }

    pub fn advance(&mut self, ms: u64) {
        if !self.running {
            return;
        }
        self.elapsed_ms += ms;
        if self.phase == Phase::Countdown && self.elapsed_ms >= self.countdown_ms {
            self.elapsed_ms -= self.countdown_ms;
            self.phase = Phase::Running;
        }
        if let Some(limit) = self.limit_ms.filter(|_| self.stop_at_limit) {
            if self.phase == Phase::Running && self.elapsed_ms >= limit {
                self.elapsed_ms = limit;
                self.phase = Phase::Finished;
                self.running = false;
            }
        }
    }

    /// Seconds on the clock: those left in the countdown, or those of the exercise.
    pub fn seconds(&self) -> u32 {
        match self.phase {
            Phase::Idle => 0,
            Phase::Countdown => {
                let left = self.countdown_ms.saturating_sub(self.elapsed_ms);
                left.div_ceil(1000).max(1) as u32
            }
            Phase::Running | Phase::Finished => (self.elapsed_ms / 1000) as u32,
        }
    }

    pub fn overtime(&self) -> bool {
        match self.phase {
            Phase::Finished => true,
            Phase::Running => self.limit_ms.is_some_and(|limit| self.elapsed_ms >= limit),
            _ => false,
        }
    }
}

/// `M:SS`, or `H:MM:SS` from one hour.
pub fn clock(seconds: u32) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

fn normalized(unit: &str) -> String {
    unit.trim().to_lowercase().trim_end_matches('.').to_string()
}

pub fn is_seconds_unit(unit: &str) -> bool {
    matches!(
        normalized(unit).as_str(),
        "s" | "sec" | "secs" | "second" | "seconds"
    )
}

/// A bare "m" stands for metres.
pub fn is_minutes_unit(unit: &str) -> bool {
    matches!(
        normalized(unit).as_str(),
        "min" | "mins" | "minute" | "minutes"
    )
}

/// Length of an exercise measured in time.
pub fn target_seconds(unit: &str, value: f64) -> Option<u32> {
    let factor = if is_seconds_unit(unit) {
        1.
    } else if is_minutes_unit(unit) {
        60.
    } else {
        return None;
    };
    let seconds = (value * factor).round();
    (seconds >= 1.).then_some(seconds as u32)
}

/// Part of the workout for one exercise.
pub fn allocated_seconds(duration_min: i64, count: usize) -> Option<u32> {
    if duration_min <= 0 || count == 0 {
        return None;
    }
    let seconds = (duration_min as f64 * 60. / count as f64).round();
    Some(seconds.max(1.) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown_turns_into_the_exercise_and_keeps_the_overflow() {
        let mut watch = Stopwatch::new(5, Some(10), true);
        watch.start();
        assert_eq!((watch.phase, watch.seconds()), (Phase::Countdown, 5));
        watch.advance(4_100);
        assert_eq!(watch.seconds(), 1);
        watch.advance(2_000);
        assert_eq!((watch.phase, watch.seconds()), (Phase::Running, 1));
        watch.advance(60_000);
        assert_eq!((watch.phase, watch.seconds()), (Phase::Finished, 10));
        assert!(watch.overtime() && !watch.running);
    }

    #[test]
    fn time_goes_past_a_slot_that_does_not_stop() {
        let mut watch = Stopwatch::new(0, Some(10), false);
        watch.start();
        watch.advance(12_000);
        assert_eq!((watch.phase, watch.seconds()), (Phase::Running, 12));
        assert!(watch.overtime());
    }

    #[test]
    fn stop_in_the_countdown_gives_zero_and_start_begins_again() {
        let mut watch = Stopwatch::new(5, None, false);
        watch.stop();
        assert_eq!(watch.phase, Phase::Idle);
        watch.start();
        watch.advance(1_000);
        watch.stop();
        assert_eq!((watch.phase, watch.seconds()), (Phase::Finished, 0));
        watch.start();
        assert_eq!(watch.phase, Phase::Countdown);
        watch.pause();
        watch.advance(9_000);
        assert_eq!(watch.phase, Phase::Countdown);
    }

    #[test]
    fn units_give_targets() {
        assert_eq!(target_seconds("Sec.", 30.), Some(30));
        assert_eq!(target_seconds("min", 1.5), Some(90));
        assert_eq!(target_seconds("m", 100.), None);
        assert_eq!(target_seconds("", 10.), None);
        assert_eq!(allocated_seconds(28, 8), Some(210));
        assert_eq!(allocated_seconds(28, 0), None);
        assert_eq!((clock(65), clock(3_661)), ("1:05".into(), "1:01:01".into()));
    }
}
