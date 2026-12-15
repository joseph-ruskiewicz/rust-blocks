//! Inclusive calendar ranges. The caller supplies "today" in the user's time zone.
#![forbid(unsafe_code)]
use time::Duration;
pub use time::{Date, Month, Weekday};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateRange {
    start: Date,
    end: Date,
}

impl DateRange {
    pub fn new(start: Date, end: Date) -> Option<Self> {
        (start <= end).then_some(Self { start, end })
    }
    pub fn start(self) -> Date {
        self.start
    }
    pub fn end(self) -> Date {
        self.end
    }
    pub fn days(self) -> i64 {
        (self.end - self.start).whole_days() + 1
    }
    pub fn contains(self, day: Date) -> bool {
        (self.start..=self.end).contains(&day)
    }
    pub fn previous(self) -> Option<Self> {
        Self::new(
            self.start.checked_sub(Duration::days(self.days()))?,
            self.start.previous_day()?,
        )
    }
    pub fn ending_on(end: Date, days: u32) -> Option<Self> {
        Self::new(
            end.checked_sub(Duration::days(i64::from(days.checked_sub(1)?)))?,
            end,
        )
    }
    pub fn parse(start: &str, end: &str) -> Option<Self> {
        Self::new(parse_date(start)?, parse_date(end)?)
    }
}

/// Accept the YYYY-MM-DD dates submitted by native HTML date controls.
pub fn parse_date(text: &str) -> Option<Date> {
    let (year, rest) = text.split_once('-')?;
    let (month, day) = rest.split_once('-')?;
    if year.len() != 4
        || year == "0000"
        || month.len() != 2
        || day.len() != 2
        || ![year, month, day]
            .iter()
            .all(|part| part.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    Date::from_calendar_date(
        year.parse().ok()?,
        Month::try_from(month.parse::<u8>().ok()?).ok()?,
        day.parse().ok()?,
    )
    .ok()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    Last7,
    Last30,
    MonthToDate,
    LastMonth,
}
impl Preset {
    pub const ALL: [Self; 4] = [
        Self::Last7,
        Self::Last30,
        Self::MonthToDate,
        Self::LastMonth,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Self::Last7 => "7d",
            Self::Last30 => "30d",
            Self::MonthToDate => "mtd",
            Self::LastMonth => "last-month",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Last7 => "Last 7 days",
            Self::Last30 => "Last 30 days",
            Self::MonthToDate => "Month to date",
            Self::LastMonth => "Last month",
        }
    }
    pub fn range(self, today: Date) -> Option<DateRange> {
        match self {
            Self::Last7 => DateRange::ending_on(today, 7),
            Self::Last30 => DateRange::ending_on(today, 30),
            Self::MonthToDate => DateRange::new(today.replace_day(1).ok()?, today),
            Self::LastMonth => Self::MonthToDate.range(today.replace_day(1).ok()?.previous_day()?),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn date(s: &str) -> Date {
        parse_date(s).unwrap()
    }
    #[test]
    fn leap_month() {
        let feb = Preset::LastMonth.range(date("2024-03-21")).unwrap();
        assert_eq!(feb.days(), 29);
        assert!(feb.contains(date("2024-02-29")));
        assert_eq!(feb.previous().unwrap().end(), date("2024-01-31"));
    }
    #[test]
    fn endpoints() {
        let week = Preset::Last7.range(date("2026-01-02")).unwrap();
        assert_eq!(week.start(), date("2025-12-27"));
        assert_eq!(week.previous().unwrap().start(), date("2025-12-20"));
        assert_eq!(week.previous().unwrap().days(), week.days());
        assert_eq!(DateRange::ending_on(week.end(), 1).unwrap().days(), 1);
    }
    #[test]
    fn invalid_inputs() {
        for s in [
            "2025-02-29",
            "2025-2-04",
            "2025-13-01",
            "0000-01-01",
            "2025-01-01x",
        ] {
            assert_eq!(parse_date(s), None)
        }
        assert!(DateRange::parse("2026-05-02", "2026-05-01").is_none());
        assert!(DateRange::ending_on(Date::MIN, 0).is_none());
        assert!(
            DateRange::ending_on(Date::MIN, 1)
                .unwrap()
                .previous()
                .is_none()
        );
    }
}

use std::collections::HashMap;

/// Two-month picker state. Keep the last applied range while the second
/// endpoint is pending, so reports do not change during month navigation.
#[derive(Debug)]
pub struct Picker {
    pub range: DateRange,
    pub compare: bool,
    pub pending: Option<Date>,
    pub first_month: Date,
    pub error: Option<&'static str>,
    pub today: Date,
}

fn first(day: Date) -> Date {
    day.replace_day(1).unwrap()
}
fn previous(day: Date) -> Option<Date> {
    first(day).previous_day().map(first)
}
fn next(day: Date) -> Option<Date> {
    first(day).checked_add(Duration::days(32)).map(first)
}

impl Picker {
    /// HTML controls use years 0001 through 9999. max_days limits report work.
    pub fn from_query(today: Date, params: &HashMap<String, String>, max_days: u32) -> Self {
        assert!((1..=9999).contains(&today.year()) && max_days > 0);
        let get = |k: &str| params.get(k).map(String::as_str).unwrap_or_default();
        let first_day = Date::from_calendar_date(1, Month::January, 1).unwrap();
        let default = DateRange::ending_on(today, max_days.min(30))
            .filter(|r| r.start >= first_day)
            .unwrap_or(DateRange {
                start: first_day,
                end: today,
            });
        let preset = Preset::ALL.into_iter().find(|p| p.key() == get("preset"));
        let mut pending = parse_date(get("pending"));
        let mut requested = if params.contains_key("start") || params.contains_key("end") {
            DateRange::parse(get("start"), get("end"))
        } else {
            Some(default)
        };
        if let Some(p) = preset {
            requested = p.range(today);
            pending = None;
        } else if let Some(day) = parse_date(get("pick")) {
            if let Some(start) = pending.take() {
                requested = DateRange::new(start.min(day), start.max(day));
            } else {
                pending = Some(day);
            }
        } else if !params.contains_key("move") {
            pending = None;
        }
        let (range, error) = match requested {
            Some(r) if r.days() > i64::from(max_days) => (
                default,
                Some("That range is too long. Showing the default range."),
            ),
            Some(r) if r.start >= first_day => (r, None),
            _ => (
                default,
                Some("Choose a valid start and end date in order. Showing the default range."),
            ),
        };
        let focus = range.end;
        let base = previous(focus).unwrap_or(first(focus));
        let mut first_month = parse_date(get("move"))
            .map(first)
            .or_else(|| parse_date(get("pick")).and_then(|_| parse_date(get("month")).map(first)))
            .unwrap_or(base);
        if first_month < first_day {
            first_month = first_day;
        }
        if next(first_month).is_none() {
            first_month = previous(first_month).unwrap();
        }
        Self {
            range,
            compare: get("compare") != "0"
                && range.previous().is_some_and(|r| r.start >= first_day),
            pending,
            first_month,
            error,
            today,
        }
    }
    pub fn months(&self) -> [Date; 2] {
        [self.first_month, next(self.first_month).unwrap()]
    }
    pub fn back(&self) -> Option<Date> {
        previous(self.first_month).filter(|d| d.year() > 0)
    }
    pub fn forward(&self) -> Option<Date> {
        next(self.first_month).filter(|d| next(*d).is_some())
    }
}

/// A Monday-first month, padded with blank cells to complete the final week.
pub fn month_cells(month: Date) -> Vec<Option<Date>> {
    let mut cells = vec![None; first(month).weekday().number_days_from_monday() as usize];
    cells.extend((1..=31).map_while(|n| month.replace_day(n).ok()).map(Some));
    cells.resize(cells.len().div_ceil(7) * 7, None);
    cells
}

#[cfg(test)]
mod picker_tests {
    use super::*;
    fn pick(p: &[(&str, &str)]) -> Picker {
        Picker::from_query(
            parse_date("2026-12-14").unwrap(),
            &p.iter()
                .map(|&(k, v)| (k.to_owned(), v.to_owned()))
                .collect(),
            366,
        )
    }
    #[test]
    fn reverse_clicks() {
        let a = pick(&[("pick", "2026-01-03")]);
        assert!(a.pending.is_some());
        let b = pick(&[("pending", "2026-01-03"), ("pick", "2025-12-30")]);
        assert_eq!(b.range.days(), 5);
        assert!(b.pending.is_none());
    }
    #[test]
    fn leap_grid() {
        let cells = month_cells(parse_date("2024-02-15").unwrap());
        assert_eq!(cells.len(), 35);
        assert_eq!(cells[3].unwrap().day(), 1);
        assert_eq!(cells.iter().flatten().count(), 29);
    }
    #[test]
    fn bounds() {
        assert!(pick(&[("move", "0001-01-01")]).back().is_none());
        assert!(pick(&[("move", "9999-12-31")]).forward().is_none());
        assert!(
            pick(&[("start", "0001-01-01"), ("end", "9999-12-31")])
                .error
                .is_some()
        );
        assert!(!pick(&[("compare", "0")]).compare);
    }
}
