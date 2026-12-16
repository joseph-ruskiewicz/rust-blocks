//! Show a reviewable decision summary with evidence and assumptions.
pub const JS: &str = include_str!("../assets/reasoning.js");
pub const CSS: &str = include_str!("../assets/reasoning.css");
#[derive(Debug)]
pub struct DecisionLog {
    pub entries: Vec<(String, String)>,
}
impl DecisionLog {
    pub fn new(entries: &[(&str, &str)]) -> Self {
        Self {
            entries: entries
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }
    pub fn matches(&self, q: &str) -> usize {
        self.entries
            .iter()
            .filter(|(a, b)| {
                format!("{a} {b}")
                    .to_lowercase()
                    .contains(&q.to_lowercase())
            })
            .count()
    }
}
#[test]
fn find() {
    let m = DecisionLog::new(&[("Source", "Sales report")]);
    assert_eq!(m.matches("sales"), 1);
    assert_eq!(m.matches("x"), 0)
}
