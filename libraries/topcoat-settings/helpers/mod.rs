//! Edit grouped preferences and review unsaved changes.
pub const JS: &str = include_str!("../assets/settings.js");
pub const CSS: &str = include_str!("../assets/settings.css");
#[derive(Clone, Debug, PartialEq)]
pub struct Preferences {
    pub name: String,
    pub theme: String,
    pub digest: bool,
}
impl Preferences {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(),
            theme: "System".into(),
            digest: true,
        }
    }
    pub fn valid(&self) -> bool {
        !self.name.trim().is_empty()
            && self.name.encode_utf16().count() <= 50
            && matches!(self.theme.as_str(), "Light" | "Dark" | "System")
    }
}
#[test]
fn checks() {
    let mut p = Preferences::new("Studio");
    assert!(p.valid());
    p.theme = "other".into();
    assert!(!p.valid());
    assert!(!Preferences::new("  ").valid())
}
