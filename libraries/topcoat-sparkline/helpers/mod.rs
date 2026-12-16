//! Draw compact line and area charts with accessible point values.
pub const JS: &str = include_str!("../assets/sparkline.js");
pub const CSS: &str = include_str!("../assets/sparkline.css");
pub struct Series {
    pub label: String,
    pub values: Vec<f64>,
}
impl Series {
    pub fn new(label: &str, values: Vec<f64>) -> Option<Self> {
        (values.len() >= 2 && values.iter().all(|v| v.is_finite())).then(|| Self {
            label: label.into(),
            values,
        })
    }
    pub fn change(&self) -> Option<f64> {
        Some(self.values.last()? - self.values.first()?)
    }
}
#[test]
fn trends() {
    assert_eq!(Series::new("x", vec![-1., 4.]).unwrap().change(), Some(5.));
    assert!(Series::new("x", vec![1.]).is_none())
}
