//! Select a value, open an action dropdown or search grouped options.
pub const JS: &str = include_str!("../assets/select.js");
pub const CSS: &str = include_str!("../assets/select.css");
#[derive(Clone, Default)]
pub struct Choices {
    pub multiple: bool,
    pub items: Vec<(String, String)>,
}
impl Choices {
    pub fn new(multiple: bool) -> Self {
        Self {
            multiple,
            ..Self::default()
        }
    }
    pub fn add(&mut self, group: &str, label: &str) -> bool {
        if label.trim().is_empty() || self.items.iter().any(|(_, l)| l == label) {
            return false;
        }
        self.items.push((group.into(), label.into()));
        true
    }
    pub fn search(&self, q: &str) -> Vec<&str> {
        self.items
            .iter()
            .filter(|(_, l)| l.to_lowercase().contains(&q.to_lowercase()))
            .map(|(_, l)| l.as_str())
            .collect()
    }
}
#[test]
fn find() {
    let mut c = Choices::new(true);
    assert!(c.add("A", "Georgia"));
    assert!(!c.add("B", "Georgia"));
    assert_eq!(c.search("geo"), ["Georgia"])
}
