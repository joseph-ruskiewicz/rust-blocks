//! Confirm or cancel an action in a native modal dialog.
pub const JS: &str = include_str!("../assets/modal.js");
pub const CSS: &str = include_str!("../assets/modal.css");
#[derive(Debug)]
pub struct Modal {
    pub trigger: String,
    pub title: String,
    pub body: String,
    pub action: String,
}
impl Modal {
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
    assert!(Modal::new("Open", "Info", "", "OK").is_some());
    assert!(Modal::new("", "Info", "", "OK").is_none());
    assert!(Modal::new("Open", "  ", "", "OK").is_none())
}
