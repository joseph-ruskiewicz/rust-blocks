//! Sketch, annotate and arrange notes on a zoomable canvas.
pub const JS: &str = include_str!("../assets/whiteboard.js");
pub const CSS: &str = include_str!("../assets/whiteboard.css");
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub x: i32,
    pub y: i32,
    pub text: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    pub notes: Vec<Note>,
}
impl Board {
    pub fn note(mut self, x: i32, y: i32, text: &str) -> Self {
        self.notes.push(Note {
            x,
            y,
            text: text.into(),
        });
        self
    }
    /// Translate all notes or leave the board unchanged on coordinate overflow.
    pub fn translate(&mut self, dx: i32, dy: i32) -> bool {
        if self
            .notes
            .iter()
            .any(|n| n.x.checked_add(dx).is_none() || n.y.checked_add(dy).is_none())
        {
            return false;
        }
        for note in &mut self.notes {
            note.x += dx;
            note.y += dy
        }
        true
    }
    pub fn bounds(&self) -> Option<(i32, i32, i32, i32)> {
        let n = self.notes.first()?;
        Some(
            self.notes
                .iter()
                .fold((n.x, n.y, n.x, n.y), |(l, t, r, b), p| {
                    (l.min(p.x), t.min(p.y), r.max(p.x), b.max(p.y))
                }),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extent() {
        assert_eq!(Board::default().bounds(), None);
        let mut b = Board::default().note(-1, 7, "test").note(3, 0, "second");
        assert!(b.translate(2, 5));
        assert_eq!(b.bounds(), Some((1, 5, 5, 12)))
    }
    #[test]
    fn overflow() {
        let mut b = Board::default().note(1, 2, "a").note(0, i32::MAX, "b");
        let before = b.clone();
        assert!(!b.translate(5, 1));
        assert_eq!(b, before)
    }
}
