//! Inspect, compare and download versioned text artifacts.
pub const JS: &str = include_str!("../assets/artifacts.js");
pub const CSS: &str = include_str!("../assets/artifacts.css");
#[derive(Clone, Debug)]
pub struct Artifacts {
    pub items: Vec<(String, String)>,
    pub active: usize,
}
impl Artifacts {
    pub fn new(items: &[(&str, &str)], active: usize) -> Option<Self> {
        (active < items.len() && items.iter().all(|(label, _)| !label.trim().is_empty())).then(
            || Self {
                items: items
                    .iter()
                    .map(|(a, b)| (a.to_string(), b.to_string()))
                    .collect(),
                active,
            },
        )
    }
    pub fn select(&mut self, index: usize) -> bool {
        if index >= self.items.len() {
            return false;
        }
        self.active = index;
        true
    }
}
#[test]
fn selection() {
    assert!(Artifacts::new(&[], 0).is_none());
    let mut m = Artifacts::new(&[("One", "A"), ("Two", "B")], 0).unwrap();
    assert!(m.select(1));
    assert!(!m.select(3));
    assert_eq!(m.active, 1);
}
