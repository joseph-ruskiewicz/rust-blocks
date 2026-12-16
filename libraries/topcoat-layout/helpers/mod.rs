//! Resizable, collapsible and reorderable panels.
#![forbid(unsafe_code)]
pub const CSS: &str = include_str!("../assets/layout.css");
pub const JS: &str = include_str!("../assets/layout.js");
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Panel {
    pub id: String,
    pub title: String,
    pub weight: u16,
    pub collapsed: bool,
}
impl Panel {
    pub fn new(id: &str, title: &str, weight: u16) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            weight,
            collapsed: false,
        }
    }
}
#[derive(Debug, PartialEq, Eq)]
pub enum LayoutError {
    InvalidPanel,
    Duplicate,
    NoVisiblePanel,
    InvalidIndex,
    InvalidSplit,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout(Vec<Panel>);
impl Layout {
    pub fn new(panels: Vec<Panel>) -> Result<Self, LayoutError> {
        let mut ids = std::collections::HashSet::new();
        for p in &panels {
            if p.id.trim().is_empty() || p.title.trim().is_empty() || p.weight == 0 {
                return Err(LayoutError::InvalidPanel);
            }
            if !ids.insert(&p.id) {
                return Err(LayoutError::Duplicate);
            }
        }
        if panels.iter().all(|p| p.collapsed) {
            return Err(LayoutError::NoVisiblePanel);
        }
        Ok(Self(panels))
    }
    pub fn panels(&self) -> &[Panel] {
        &self.0
    }
    pub fn toggle(&mut self, i: usize) -> Result<(), LayoutError> {
        let mut next = self.0.clone();
        let p = next.get_mut(i).ok_or(LayoutError::InvalidIndex)?;
        p.collapsed = !p.collapsed;
        *self = Self::new(next)?;
        Ok(())
    }
    pub fn move_to(&mut self, from: usize, to: usize) -> Result<(), LayoutError> {
        if from >= self.0.len() || to >= self.0.len() {
            return Err(LayoutError::InvalidIndex);
        }
        let p = self.0.remove(from);
        self.0.insert(to, p);
        Ok(())
    }
    /// Resize two visible neighbors, preserving their combined weight.
    pub fn resize(&mut self, i: usize, first: u16) -> Result<(), LayoutError> {
        let Some(p) = self.0.get(i) else {
            return Err(LayoutError::InvalidIndex);
        };
        if p.collapsed || first == 0 {
            return Err(LayoutError::InvalidSplit);
        }
        let j = (i + 1..self.0.len())
            .find(|&j| !self.0[j].collapsed)
            .ok_or(LayoutError::InvalidIndex)?;
        let second = i32::from(p.weight) + i32::from(self.0[j].weight) - i32::from(first);
        if !(1..=65535).contains(&second) {
            return Err(LayoutError::InvalidSplit);
        }
        self.0[i].weight = first;
        self.0[j].weight = second as u16;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Layout {
        Layout::new(vec![
            Panel::new("a", "A", 25),
            Panel::new("b", "B", 50),
            Panel::new("c", "C", 25),
        ])
        .unwrap()
    }
    #[test]
    fn hidden() {
        let mut l = sample();
        l.toggle(1).unwrap();
        l.resize(0, 40).unwrap();
        assert_eq!(l.panels()[2].weight, 10);
        l.toggle(0).unwrap();
        assert_eq!(l.toggle(2), Err(LayoutError::NoVisiblePanel))
    }
    #[test]
    fn atomic() {
        let mut l = sample();
        assert!(l.resize(0, 75).is_err());
        assert!(l.move_to(3, 2).is_err());
        assert_eq!(l, sample());
        l.move_to(2, 0).unwrap();
        assert_eq!(l.panels()[0].id, "c")
    }
    #[test]
    fn validation() {
        let p = Panel::new("a", "A", 1);
        assert_eq!(Layout::new(vec![p.clone(), p]), Err(LayoutError::Duplicate));
        assert!(Layout::new(vec![]).is_err())
    }
}
