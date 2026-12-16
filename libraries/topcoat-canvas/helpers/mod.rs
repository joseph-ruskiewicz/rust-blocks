//! Draw freehand paths and shapes with undo, redo and PNG export.
pub const JS: &str = include_str!("../assets/canvas.js");
pub const CSS: &str = include_str!("../assets/canvas.css");
pub struct Surface {
    pub width: u32,
    pub height: u32,
}
impl Surface {
    pub fn new(width: u32, height: u32) -> Option<Self> {
        ((1..=4096).contains(&width) && (1..=4096).contains(&height))
            .then_some(Self { width, height })
    }
    pub fn project(&self, x: f64, y: f64) -> Option<(f64, f64)> {
        ((0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y))
            .then_some((x * self.width as f64, y * self.height as f64))
    }
}
#[test]
fn pixels() {
    assert!(Surface::new(0, 2).is_none());
    let c = Surface::new(200, 100).unwrap();
    assert_eq!(c.project(0.5, 0.2), Some((100., 20.)));
    assert!(c.project(1.2, 0.).is_none())
}
