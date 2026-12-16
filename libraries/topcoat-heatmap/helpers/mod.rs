//! Explore values in a labeled heatmap with a shared color scale.
pub const JS: &str = include_str!("../assets/heatmap.js");
pub const CSS: &str = include_str!("../assets/heatmap.css");
pub struct Matrix {
    pub rows: Vec<String>,
    pub columns: Vec<String>,
    pub values: Vec<Vec<i32>>,
}
impl Matrix {
    pub fn new(rows: &[&str], columns: &[&str], values: Vec<Vec<i32>>) -> Option<Self> {
        if rows.is_empty()
            || columns.is_empty()
            || values.len() != rows.len()
            || values.iter().any(|r| r.len() != columns.len())
        {
            return None;
        }
        Some(Self {
            rows: rows.iter().map(|x| x.to_string()).collect(),
            columns: columns.iter().map(|x| x.to_string()).collect(),
            values,
        })
    }
    pub fn range(&self) -> Option<(i32, i32)> {
        let v = self.values.iter().flatten();
        Some((*v.clone().min()?, *v.max()?))
    }
}
#[test]
fn shape() {
    assert!(Matrix::new(&["One"], &["A"], vec![vec![]]).is_none());
    assert_eq!(
        Matrix::new(&["One"], &["A", "B"], vec![vec![-1, 2]])
            .unwrap()
            .range(),
        Some((-1, 2))
    )
}
