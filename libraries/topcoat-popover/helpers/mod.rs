//! Reveal contextual actions in a dismissible nonmodal popup.
pub const JS: &str = include_str!("../assets/popover.js");
pub const CSS: &str = include_str!("../assets/popover.css");
#[derive(Debug)]
pub struct Popover {
    pub trigger: String,
    pub title: String,
    pub body: String,
    pub action: String,
}
impl Popover {
    pub fn new(trigger: &str, title: &str, body: &str, action: &str) -> Option<Self> {
        [trigger, title, action]
            .iter()
            .all(|s| !s.trim().is_empty())
            .then(|| Self {
                trigger: trigger.into(),
                title: title.into(),
                body: body.into(),
                action: action.into(),
            })
    }
}
#[test]
fn labels() {
    assert!(Popover::new("Open", "Info", "", "OK").is_some());
    assert!(Popover::new("", "Info", "", "OK").is_none());
    assert!(Popover::new("Open", "  ", "", "OK").is_none())
}
