//! Resizable workspaces with draggable tabs and custom panels.
#![forbid(unsafe_code)]
pub const CSS: &str = include_str!("../assets/dock.css");
pub const JS: &str = include_str!("../assets/dock.js");
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tab {
    pub id: String,
    pub title: String,
}
impl Tab {
    pub fn new(id: &str, title: &str) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
        }
    }
}
#[derive(Debug, Clone)]
pub struct Workspace {
    groups: [Vec<Tab>; 2],
    split: u8,
}
impl Workspace {
    pub fn new(left: Vec<Tab>, right: Vec<Tab>, split: u8) -> Result<Self, &'static str> {
        let mut keys = std::collections::HashSet::new();
        for t in left.iter().chain(&right) {
            if t.id.trim().is_empty() || t.title.trim().is_empty() || !keys.insert(&t.id) {
                return Err("Expected unique nonempty ids and nonempty titles");
            }
        }
        if keys.is_empty() {
            return Err("Expected at least one tab");
        }
        Ok(Self {
            groups: [left, right],
            split: split.clamp(20, 80),
        })
    }
    pub fn split(&self) -> u8 {
        self.split
    }
    pub fn groups(&self) -> &[Vec<Tab>; 2] {
        &self.groups
    }
    /// Move a tab to the specified zero-based group and position.
    pub fn dock(&mut self, id: &str, group: usize, index: usize) -> bool {
        if group >= 2 {
            return false;
        }
        for source in &mut self.groups {
            if let Some(i) = source.iter().position(|t| t.id == id) {
                let tab = source.remove(i);
                let to = &mut self.groups[group];
                to.insert(index.min(to.len()), tab);
                return true;
            }
        }
        false
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moves() {
        let mut w = Workspace::new(vec![Tab::new("x", "X")], vec![Tab::new("y", "Y")], 95).unwrap();
        assert_eq!(w.split(), 80);
        assert!(!w.dock("x", 2, 0));
        assert!(w.dock("x", 1, 0));
        assert_eq!(w.groups()[1][0].id, "x");
        assert!(w.dock("x", 1, 5));
        assert_eq!(w.groups()[1][1].id, "x")
    }
    #[test]
    fn rejects() {
        let t = Tab::new("x", "X");
        assert!(Workspace::new(vec![t.clone()], vec![t], 50).is_err());
        assert!(Workspace::new(vec![], vec![], 50).is_err())
    }
}
