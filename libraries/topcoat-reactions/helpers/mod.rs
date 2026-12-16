//! Toggle named reactions and update counts for one viewer.
pub const JS: &str = include_str!("../assets/reactions.js");
pub const CSS: &str = include_str!("../assets/reactions.css");
#[derive(Debug)]
pub struct Reactions {
    pub counts: Vec<(String, u32, bool)>,
}
impl Reactions {
    pub fn toggle(&mut self, i: usize) -> Option<u32> {
        let (_, n, on) = self.counts.get_mut(i)?;
        *n = if *on {
            n.checked_sub(1)?
        } else {
            n.checked_add(1)?
        };
        *on = !*on;
        Some(*n)
    }
}
#[test]
fn twice() {
    let mut r = Reactions {
        counts: vec![("Yes".into(), 0, false)],
    };
    assert_eq!(r.toggle(0), Some(1));
    assert_eq!(r.toggle(0), Some(0));
    assert!(r.toggle(1).is_none())
}
