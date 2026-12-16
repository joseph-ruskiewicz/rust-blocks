//! Present slides with keyboard controls, speaker notes and fullscreen mode.
pub const JS: &str = include_str!("../assets/slides.js");
pub const CSS: &str = include_str!("../assets/slides.css");
pub struct Slide {
    pub title: String,
    pub body: String,
    pub notes: String,
}
#[derive(Default)]
pub struct Deck {
    pub slides: Vec<Slide>,
}
impl Deck {
    pub fn add(&mut self, title: &str, body: &str, notes: &str) -> bool {
        if title.trim().is_empty() {
            return false;
        }
        self.slides.push(Slide {
            title: title.into(),
            body: body.into(),
            notes: notes.into(),
        });
        true
    }
}
#[test]
fn deck() {
    let mut d = Deck::default();
    assert!(!d.add("", "", ""));
    assert!(d.add("Intro", "Hello", "Pause"));
    assert_eq!(d.slides.len(), 1)
}
