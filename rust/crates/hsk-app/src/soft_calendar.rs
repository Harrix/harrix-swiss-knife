//! SoftCalendar chrome matching Python `SoftCalendarWidget`.

/// Civil date used by the gallery SoftCalendar and date field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CivilDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

/// Visible panel inside the SoftCalendar chrome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoftCalPanel {
    Day,
    Month,
    Year,
}

/// Visible month plus the selected day.
#[derive(Clone, Copy, Debug)]
pub struct SoftCalendarModel {
    pub selected: CivilDate,
    pub view_year: i32,
    pub view_month: u32,
    pub panel: SoftCalPanel,
    pub decade_start: i32,
    pub month_pick_year: i32,
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
pub const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
pub const POPUP_WIDTH: f32 = 294.;
const DECADE_LENGTH: i32 = 10;

impl CivilDate {
    pub fn new(year: i32, month: u32, day: u32) -> Self {
        Self { year, month, day }
    }

    pub fn today() -> Self {
        today_local()
    }

    pub fn format(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// Parse a `yyyy-MM-dd` field value.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.trim().split('-');
        let year = parts.next()?.parse().ok()?;
        let month = parts.next()?.parse().ok()?;
        let day = parts.next()?.parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        if !(1..=12).contains(&month) {
            return None;
        }
        if day < 1 || day > days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }

    pub fn add_days(self, delta: i32) -> Self {
        civil_from_days(days_from_civil(self) + delta)
    }

    /// Days since 1970-01-01, for differences and positions on a time axis.
    pub fn day_number(self) -> i32 {
        days_from_civil(self)
    }

    pub fn from_day_number(days: i32) -> Self {
        civil_from_days(days)
    }

    pub fn add_months(self, delta: i32) -> Self {
        let mut month0 = self.month as i32 - 1 + delta;
        let year = self.year + month0.div_euclid(12);
        month0 = month0.rem_euclid(12);
        let month = (month0 + 1) as u32;
        let day = self.day.min(days_in_month(year, month));
        Self { year, month, day }
    }
}

impl SoftCalendarModel {
    pub fn today() -> Self {
        Self::from_date(CivilDate::today())
    }

    pub fn from_date(date: CivilDate) -> Self {
        Self {
            selected: date,
            view_year: date.year,
            view_month: date.month,
            panel: SoftCalPanel::Day,
            decade_start: decade_start(date.year),
            month_pick_year: date.year,
        }
    }

    pub fn month_label(self) -> &'static str {
        MONTHS[(self.view_month as usize).saturating_sub(1)]
    }

    pub fn title_month(self) -> String {
        match self.panel {
            SoftCalPanel::Day => self.month_label().to_string(),
            SoftCalPanel::Month | SoftCalPanel::Year => String::new(),
        }
    }

    pub fn title_year(self) -> String {
        match self.panel {
            SoftCalPanel::Day => self.view_year.to_string(),
            SoftCalPanel::Month => self.month_pick_year.to_string(),
            SoftCalPanel::Year => {
                format!(
                    "{}-{}",
                    self.decade_start,
                    self.decade_start + DECADE_LENGTH - 1
                )
            }
        }
    }

    pub fn shift_months(&mut self, delta: i32) {
        let shifted = CivilDate::new(self.view_year, self.view_month, 1).add_months(delta);
        self.view_year = shifted.year;
        self.view_month = shifted.month;
        self.month_pick_year = shifted.year;
        self.decade_start = decade_start(shifted.year);
    }

    pub fn shift_years(&mut self, delta: i32) {
        self.shift_months(delta * 12);
    }

    pub fn shift_decade(&mut self, delta: i32) {
        self.decade_start += delta * DECADE_LENGTH;
    }

    pub fn shift_month_pick_year(&mut self, delta: i32) {
        self.month_pick_year += delta;
    }

    pub fn prev_jump(&mut self) {
        match self.panel {
            SoftCalPanel::Year => self.shift_decade(-1),
            SoftCalPanel::Month => self.shift_month_pick_year(-1),
            SoftCalPanel::Day => self.shift_years(-1),
        }
    }

    pub fn next_jump(&mut self) {
        match self.panel {
            SoftCalPanel::Year => self.shift_decade(1),
            SoftCalPanel::Month => self.shift_month_pick_year(1),
            SoftCalPanel::Day => self.shift_years(1),
        }
    }

    pub fn open_month_pick(&mut self) {
        if self.panel == SoftCalPanel::Day {
            self.month_pick_year = self.view_year;
            self.panel = SoftCalPanel::Month;
        }
    }

    pub fn open_year_pick(&mut self) {
        if self.panel == SoftCalPanel::Year {
            self.panel = SoftCalPanel::Day;
            return;
        }
        let year = if self.panel == SoftCalPanel::Month {
            self.month_pick_year
        } else {
            self.view_year
        };
        self.decade_start = decade_start(year);
        self.panel = SoftCalPanel::Year;
    }

    pub fn pick_month(&mut self, month: u32) {
        self.view_year = self.month_pick_year;
        self.view_month = month;
        self.panel = SoftCalPanel::Day;
    }

    pub fn pick_year(&mut self, year: i32) {
        self.month_pick_year = year;
        self.view_year = year;
        self.panel = SoftCalPanel::Month;
    }

    pub fn select(&mut self, date: CivilDate) {
        self.selected = date;
        self.view_year = date.year;
        self.view_month = date.month;
        self.month_pick_year = date.year;
        self.decade_start = decade_start(date.year);
        self.panel = SoftCalPanel::Day;
    }

    pub fn select_today(&mut self) {
        self.select(CivilDate::today());
    }

    pub fn select_yesterday(&mut self) {
        self.select(CivilDate::today().add_days(-1));
    }

    pub fn shift_selected(&mut self, delta: i32) {
        self.select(self.selected.add_days(delta));
    }

    /// Six Monday-first weeks covering the visible month.
    pub fn weeks(self) -> [[CivilDate; 7]; 6] {
        let first = CivilDate::new(self.view_year, self.view_month, 1);
        let start = first.add_days(-(weekday_mon0(first) as i32));
        let mut weeks = [[first; 7]; 6];
        let mut cursor = start;
        for week in &mut weeks {
            for day in week {
                *day = cursor;
                cursor = cursor.add_days(1);
            }
        }
        weeks
    }

    /// Twelve years on the Ant-like year panel: previous, decade, next.
    pub fn year_panel_years(self) -> [i32; 12] {
        let start = self.decade_start;
        let mut years = [0; 12];
        years[0] = start - 1;
        for offset in 0..DECADE_LENGTH {
            years[(offset + 1) as usize] = start + offset;
        }
        years[11] = start + DECADE_LENGTH;
        years
    }
}

pub fn month_labels() -> &'static [&'static str; 12] {
    &MONTHS
}

pub fn decade_start(year: i32) -> i32 {
    year - year.rem_euclid(DECADE_LENGTH)
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 30,
    }
}

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub(crate) fn weekday_mon0(date: CivilDate) -> u32 {
    (days_from_civil(date) + 3).rem_euclid(7) as u32
}

fn days_from_civil(date: CivilDate) -> i32 {
    let mut year = date.year;
    let month = date.month as i32;
    if month <= 2 {
        year -= 1;
    }
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = (year - era * 400) as u32;
    let mp = if month > 2 { month - 3 } else { month + 9 } as u32;
    let doy = (153 * mp + 2) / 5 + date.day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe as i32 - 719468
}

fn civil_from_days(days: i32) -> CivilDate {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let year = yoe as i32 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    CivilDate {
        year: if month <= 2 { year + 1 } else { year },
        month,
        day,
    }
}

fn today_local() -> CivilDate {
    #[repr(C)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLocalTime(time: *mut SystemTime);
    }
    let mut time = SystemTime {
        year: 2026,
        month: 1,
        day_of_week: 0,
        day: 1,
        hour: 0,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    unsafe {
        GetLocalTime(&mut time);
    }
    CivilDate::new(
        i32::from(time.year),
        u32::from(time.month),
        u32::from(time.day),
    )
}
