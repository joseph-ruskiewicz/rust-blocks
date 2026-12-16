//! Open a side panel for contextual details and actions.
pub const JS: &str = include_str!("../assets/drawer.js");
pub const CSS: &str = include_str!("../assets/drawer.css");
#[derive(Debug)]
pub struct Drawer {
    pub trigger: String,
    pub title: String,
    pub body: String,
    pub action: String,
}
impl Drawer {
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
    assert!(Drawer::new("Open", "Info", "", "OK").is_some());
    assert!(Drawer::new("", "Info", "", "OK").is_none());
    assert!(Drawer::new("Open", "  ", "", "OK").is_none())
}
