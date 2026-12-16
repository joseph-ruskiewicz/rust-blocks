//! Searchable, editable trees with drag and drop.
#![forbid(unsafe_code)]
pub const CSS: &str = include_str!("../assets/tree.css");
pub const JS: &str = include_str!("../assets/tree.js");
use std::collections::{HashMap, HashSet};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub id: u32,
    pub parent: Option<u32>,
    pub name: String,
    pub folder: bool,
}
impl Node {
    pub fn file(id: u32, parent: Option<u32>, name: &str) -> Self {
        Self {
            id,
            parent,
            name: name.into(),
            folder: false,
        }
    }
    pub fn folder(id: u32, parent: Option<u32>, name: &str) -> Self {
        Self {
            folder: true,
            ..Self::file(id, parent, name)
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree(Vec<Node>);
#[derive(Debug, PartialEq, Eq)]
pub enum TreeError {
    Duplicate,
    InvalidName,
    Missing,
    NotFolder,
    Cycle,
    InvalidPosition,
}
impl Tree {
    pub fn new(nodes: Vec<Node>) -> Result<Self, TreeError> {
        let mut ids = HashMap::new();
        let mut names = HashSet::new();
        for n in &nodes {
            if n.name.trim().is_empty()
                || n.name.contains(['/', '\\'])
                || matches!(n.name.as_str(), "." | "..")
            {
                return Err(TreeError::InvalidName);
            }
            if ids.insert(n.id, n).is_some() || !names.insert((n.parent, n.name.trim())) {
                return Err(TreeError::Duplicate);
            }
        }
        let mut verified = HashSet::new();
        for n in &nodes {
            let mut path = HashSet::new();
            let mut parent = n.parent;
            while let Some(p) = parent {
                if !path.insert(p) {
                    return Err(TreeError::Cycle);
                }
                let ancestor = ids.get(&p).ok_or(TreeError::Missing)?;
                if !ancestor.folder {
                    return Err(TreeError::NotFolder);
                }
                if verified.contains(&p) {
                    break;
                }
                parent = ancestor.parent;
            }
            verified.extend(path);
        }
        Ok(Self(nodes))
    }
    pub fn nodes(&self) -> &[Node] {
        &self.0
    }
    pub fn rename(&mut self, id: u32, name: &str) -> Result<(), TreeError> {
        let mut next = self.0.clone();
        next.iter_mut()
            .find(|n| n.id == id)
            .ok_or(TreeError::Missing)?
            .name = name.trim().into();
        *self = Self::new(next)?;
        Ok(())
    }
    /// Move a subtree to the given zero-based position among its new siblings.
    pub fn move_to(
        &mut self,
        id: u32,
        parent: Option<u32>,
        position: usize,
    ) -> Result<(), TreeError> {
        let mut next = self.0.clone();
        let i = next
            .iter()
            .position(|n| n.id == id)
            .ok_or(TreeError::Missing)?;
        let mut node = next.remove(i);
        node.parent = parent;
        let siblings: Vec<_> = next
            .iter()
            .enumerate()
            .filter_map(|(i, n)| (n.parent == parent).then_some(i))
            .collect();
        if position > siblings.len() {
            return Err(TreeError::InvalidPosition);
        }
        next.insert(siblings.get(position).copied().unwrap_or(next.len()), node);
        *self = Self::new(next)?;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Tree {
        Tree::new(vec![
            Node::folder(1, None, "src"),
            Node::folder(2, Some(1), "bin"),
            Node::file(3, Some(2), "x"),
        ])
        .unwrap()
    }
    #[test]
    fn atomic() {
        let mut t = sample();
        assert_eq!(t.move_to(1, Some(2), 0), Err(TreeError::Cycle));
        assert_eq!(t.move_to(2, Some(3), 0), Err(TreeError::NotFolder));
        assert_eq!(t, sample())
    }
    #[test]
    fn reorder() {
        let mut t = sample();
        t.move_to(3, None, 0).unwrap();
        assert_eq!(t.nodes()[0].id, 3);
        assert_eq!(t.rename(3, "src"), Err(TreeError::Duplicate));
        t.rename(3, "test").unwrap()
    }
    #[test]
    fn missing() {
        assert_eq!(
            Tree::new(vec![Node::file(1, Some(7), "x")]),
            Err(TreeError::Missing)
        );
        assert_eq!(sample().rename(3, "../x"), Err(TreeError::InvalidName))
    }
}
