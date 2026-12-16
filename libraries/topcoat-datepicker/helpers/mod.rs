//! Pick a single date or range with local times and presets.
pub const JS: &str = include_str!("../assets/datepicker.js");
pub const CSS: &str = include_str!("../assets/datepicker.css");
#[derive(Default, Clone)]
pub struct Picker {
    pub label: String,
    pub blocked: Vec<String>,
}
impl Picker {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }
    pub fn block(&mut self, date: &str) {
        if valid(date) {
            self.blocked.push(date.into())
        }
    }
    pub fn allows(&self, start: &str, end: &str) -> bool {
        valid(start)
            && valid(end)
            && start <= end
            && !self
                .blocked
                .iter()
                .any(|d| start <= d.as_str() && d.as_str() <= end)
    }
}
fn valid(s: &str) -> bool {
    if s.len() != 10
        || !s.is_ascii()
        || s.as_bytes()[4] != b'-'
        || s.as_bytes()[7] != b'-'
        || !s
            .bytes()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    {
        return false;
    }
    let y = s[..4].parse::<u32>().unwrap();
    let m = s[5..7].parse::<usize>().unwrap();
    let d = s[8..].parse::<u8>().unwrap();
    let leap = y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
    y > 0
        && m > 0
        && m <= 12
        && d > 0
        && d <= [
            0,
            31,
            28 + u8::from(leap),
            31,
            30,
            31,
            30,
            31,
            31,
            30,
            31,
            30,
            31,
        ][m]
}
#[test]
fn dates() {
    let mut p = Picker::new("Date");
    p.block("2028-02-29");
    assert!(!p.allows("2028-02-28", "2028-03-01"));
    assert!(!valid("2027-02-29"));
    assert!(valid("2000-02-29"));
    assert!(!valid("1900-02-29"))
}
