//! Complete handles inside a message with keyboard suggestions.
pub const JS: &str = include_str!("../assets/mentions.js");
pub const CSS: &str = include_str!("../assets/mentions.css");
#[derive(Debug)]
pub struct Directory {
    pub handles: Vec<String>,
}
impl Directory {
    pub fn new(handles: &[&str]) -> Self {
        let mut v = Vec::new();
        for h in handles {
            if !h.is_empty() && h.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                let s = h.to_lowercase();
                if !v.contains(&s) {
                    v.push(s)
                }
            }
        }
        Self { handles: v }
    }
    pub fn find(&self, prefix: &str) -> Vec<&String> {
        self.handles
            .iter()
            .filter(|s| s.starts_with(&prefix.to_lowercase()))
            .collect()
    }
}
#[test]
fn lookup() {
    let d = Directory::new(&["Ali", "ali", "bad name", "Amy"]);
    assert_eq!(d.find("A").len(), 2);
    assert_eq!(d.find("al").len(), 1)
}
