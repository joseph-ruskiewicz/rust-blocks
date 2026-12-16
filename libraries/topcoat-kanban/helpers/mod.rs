//! Project boards with card ordering and work limits.
#![forbid(unsafe_code)]
pub const CSS: &str = include_str!("../assets/kanban.css");
pub const JS: &str = include_str!("../assets/kanban.js");
use std::collections::BTreeSet;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub id: u64,
    pub title: String,
    pub label: String,
    pub owner: String,
}
impl Card {
    pub fn new(id: u64, title: &str, label: &str, owner: &str) -> Self {
        Self {
            id,
            title: title.into(),
            label: label.into(),
            owner: owner.into(),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    pub name: String,
    pub limit: Option<usize>,
    pub cards: Vec<Card>,
}
impl Column {
    pub fn new(name: &str, cards: Vec<Card>) -> Self {
        Self {
            name: name.into(),
            cards,
            limit: None,
        }
    }
    pub fn limit(mut self, n: usize) -> Self {
        self.limit = Some(n);
        self
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board(Vec<Column>);
#[derive(Debug, PartialEq, Eq)]
pub enum BoardError {
    Empty,
    Duplicate,
    Full,
    Missing,
    InvalidIndex,
}
impl Board {
    pub fn new(cols: Vec<Column>) -> Result<Self, BoardError> {
        if cols.is_empty() {
            return Err(BoardError::Empty);
        }
        let mut ids = BTreeSet::new();
        let mut names = BTreeSet::new();
        for col in &cols {
            if col.name.trim().is_empty() || col.cards.iter().any(|c| c.title.trim().is_empty()) {
                return Err(BoardError::Empty);
            }
            if !names.insert(&col.name) || col.cards.iter().any(|c| !ids.insert(c.id)) {
                return Err(BoardError::Duplicate);
            }
            if col.limit.is_some_and(|max| col.cards.len() > max) {
                return Err(BoardError::Full);
            }
        }
        Ok(Self(cols))
    }
    pub fn columns(&self) -> &[Column] {
        &self.0
    }
    /// The index is the final zero-based position after removing the source card.
    pub fn move_card(&mut self, id: u64, column: usize, index: usize) -> Result<(), BoardError> {
        let (from, pos) = self
            .0
            .iter()
            .enumerate()
            .find_map(|(i, c)| c.cards.iter().position(|a| a.id == id).map(|j| (i, j)))
            .ok_or(BoardError::Missing)?;
        let target = self.0.get(column).ok_or(BoardError::InvalidIndex)?;
        let len = target.cards.len() - usize::from(from == column);
        if target.limit.is_some_and(|max| len >= max) {
            return Err(BoardError::Full);
        }
        if index > len {
            return Err(BoardError::InvalidIndex);
        }
        let card = self.0[from].cards.remove(pos);
        self.0[column].cards.insert(index, card);
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn card(i: u64) -> Card {
        Card::new(i, "Task", "Test", "A")
    }
    fn board() -> Board {
        Board::new(vec![
            Column::new("Todo", vec![card(1), card(2)]).limit(2),
            Column::new("Done", vec![card(3)]),
        ])
        .unwrap()
    }
    #[test]
    fn reorder() {
        let mut b = board();
        b.move_card(2, 0, 0).unwrap();
        assert_eq!(b.columns()[0].cards[0].id, 2);
        b.move_card(1, 1, 1).unwrap();
        assert_eq!(b.columns()[1].cards.len(), 2)
    }
    #[test]
    fn atomic() {
        let mut b = board();
        assert_eq!(b.move_card(3, 0, 0), Err(BoardError::Full));
        assert_eq!(b.move_card(1, 1, 5), Err(BoardError::InvalidIndex));
        assert_eq!(b.move_card(0, 1, 0), Err(BoardError::Missing));
        assert_eq!(b, board())
    }
    #[test]
    fn duplicate() {
        assert_eq!(
            Board::new(vec![Column::new("Tasks", vec![card(1), card(1)])]),
            Err(BoardError::Duplicate)
        )
    }
}
