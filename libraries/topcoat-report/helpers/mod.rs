//! Build paginated reports with page headers, footers and print layouts.
pub const JS: &str = include_str!("../assets/report.js");
pub const CSS: &str = include_str!("../assets/report.css");
use std::num::NonZeroUsize;
pub struct Report {
    pub title: String,
    pub footer: String,
    pub rows: Vec<(String, String)>,
    pub per_page: NonZeroUsize,
}
impl Report {
    pub fn new(title: &str, footer: &str) -> Self {
        Self {
            title: title.into(),
            footer: footer.into(),
            rows: vec![],
            per_page: NonZeroUsize::new(12).unwrap(),
        }
    }
    pub fn line(mut self, label: &str, value: &str) -> Self {
        self.rows.push((label.into(), value.into()));
        self
    }
    pub fn pages(&self) -> std::slice::Chunks<'_, (String, String)> {
        self.rows.chunks(self.per_page.get())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pages() {
        let mut r = Report::new("", "");
        assert_eq!(r.pages().len(), 0);
        for i in 0..13 {
            r = r.line("Item", &i.to_string())
        }
        assert_eq!(r.pages().len(), 2);
        assert_eq!(r.pages().last().unwrap()[0].1, "12");
    }
    #[test]
    fn exact() {
        let mut r = Report::new("A", "B").line("West", "10").line("East", "20");
        r.per_page = NonZeroUsize::MIN;
        assert_eq!(r.pages().len(), 2)
    }
}
