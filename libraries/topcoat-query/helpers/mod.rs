//! Filter and sort local data with a visual query builder.
pub const JS: &str = include_str!("../assets/query.js");
pub const CSS: &str = include_str!("../assets/query.css");
pub struct Table {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}
impl Table {
    pub fn new(columns: &[&str]) -> Self {
        Self {
            columns: columns.iter().map(|s| s.to_string()).collect(),
            rows: vec![],
        }
    }
    pub fn push(&mut self, row: &[&str]) -> bool {
        if row.len() != self.columns.len() {
            return false;
        }
        self.rows.push(row.iter().map(|s| s.to_string()).collect());
        true
    }
    pub fn matching(&self, index: usize, needle: &str) -> Vec<&[String]> {
        self.rows
            .iter()
            .filter(|row| {
                row.get(index)
                    .is_some_and(|v| v.to_lowercase().contains(&needle.to_lowercase()))
            })
            .map(Vec::as_slice)
            .collect()
    }
}
#[test]
fn filter() {
    let mut t = Table::new(&["Team"]);
    assert!(!t.push(&[]));
    t.push(&["North"]);
    assert_eq!(t.matching(0, "no").len(), 1);
    assert!(t.matching(1, "").is_empty())
}
