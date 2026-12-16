//! Collapse long breadcrumb trails and navigate to ancestors.
pub const JS: &str = include_str!("../assets/breadcrumbs.js");
pub const CSS: &str = include_str!("../assets/breadcrumbs.css");
#[derive(Debug)]
pub struct Trail {
    pub labels: Vec<String>,
}
impl Trail {
    pub fn new(labels: &[&str]) -> Option<Self> {
        (!labels.is_empty() && labels.iter().all(|s| !s.trim().is_empty())).then(|| Self {
            labels: labels.iter().map(|s| s.to_string()).collect(),
        })
    }
    pub fn ancestors(&self) -> impl Iterator<Item = &String> {
        self.labels.iter().take(self.labels.len().saturating_sub(1))
    }
}
#[test]
fn parents() {
    assert!(Trail::new(&[""]).is_none());
    assert_eq!(Trail::new(&["a", "b"]).unwrap().ancestors().count(), 1)
}
