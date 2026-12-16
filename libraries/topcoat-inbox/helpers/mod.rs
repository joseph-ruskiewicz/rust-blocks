//! Search messages, filter unread conversations and archive threads.
pub const JS: &str = include_str!("../assets/inbox.js");
pub const CSS: &str = include_str!("../assets/inbox.css");
#[derive(Debug)]
pub struct Inbox {
    pub messages: Vec<(String, String, bool)>,
}
impl Inbox {
    pub fn unread(&self) -> usize {
        self.messages.iter().filter(|m| m.2).count()
    }
    pub fn read(&mut self, index: usize) -> Option<&str> {
        let m = self.messages.get_mut(index)?;
        m.2 = false;
        Some(&m.1)
    }
}
#[test]
fn flag() {
    let mut m = Inbox {
        messages: vec![("A".into(), "Hi".into(), true)],
    };
    assert_eq!(m.unread(), 1);
    assert_eq!(m.read(0), Some("Hi"));
    assert_eq!(m.unread(), 0);
    assert!(m.read(1).is_none())
}
