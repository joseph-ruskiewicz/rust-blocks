//! Drag dimensions to group records, aggregate values and inspect subtotals.
pub const JS: &str = include_str!("../assets/pivot.js");
pub const CSS: &str = include_str!("../assets/pivot.css");
use std::collections::BTreeMap;
#[derive(Clone, Debug)]
pub struct Record {
    pub row: String,
    pub column: String,
    pub amount: i64,
}
impl Record {
    pub fn new(row: &str, column: &str, amount: i64) -> Self {
        Self {
            row: row.into(),
            column: column.into(),
            amount,
        }
    }
}
pub struct Pivot {
    pub rows: String,
    pub columns: String,
    pub records: Vec<Record>,
}
#[derive(Clone, Copy, Debug)]
pub enum Aggregate {
    Sum,
    Count,
    Mean,
}
impl Pivot {
    pub fn new(rows: &str, columns: &str, records: Vec<Record>) -> Self {
        Self {
            rows: rows.into(),
            columns: columns.into(),
            records,
        }
    }
    /// Omit empty groups. Pass None for either subtotal axis.
    pub fn value(&self, row: Option<&str>, column: Option<&str>, op: Aggregate) -> Option<f64> {
        let mut count = 0usize;
        let mut total = 0i128;
        for r in &self.records {
            if row.is_none_or(|v| v == r.row) && column.is_none_or(|v| v == r.column) {
                count += 1;
                total += i128::from(r.amount)
            }
        }
        (count > 0).then(|| match op {
            Aggregate::Sum => total as f64,
            Aggregate::Mean => total as f64 / count as f64,
            Aggregate::Count => count as f64,
        })
    }
    pub fn groups(&self) -> BTreeMap<(&str, &str), Vec<&Record>> {
        let mut groups = BTreeMap::new();
        for r in &self.records {
            groups
                .entry((r.row.as_str(), r.column.as_str()))
                .or_insert_with(Vec::new)
                .push(r)
        }
        groups
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weighted() {
        let p = Pivot::new(
            "A",
            "B",
            vec![
                Record::new("x", "y", 10),
                Record::new("x", "y", -2),
                Record::new("x", "z", 7),
            ],
        );
        assert_eq!(p.value(Some("x"), None, Aggregate::Mean), Some(5.));
        assert_eq!(p.value(None, Some("y"), Aggregate::Sum), Some(8.));
        assert_eq!(p.groups().len(), 2);
        assert_eq!(p.value(None, None, Aggregate::Count), Some(3.));
    }
    #[test]
    fn empty() {
        assert_eq!(
            Pivot::new("", "", vec![]).value(None, None, Aggregate::Sum),
            None
        )
    }
}
