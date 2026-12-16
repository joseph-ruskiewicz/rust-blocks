//! Build a sign-in and account menu around your identity provider.
pub const JS: &str = include_str!("../assets/auth.js");
pub const CSS: &str = include_str!("../assets/auth.css");
#[derive(Default)]
pub struct Providers {
    pub names: Vec<String>,
    pub preview: bool,
}
impl Providers {
    pub fn new(names: &[&str]) -> Self {
        let mut out = Self::default();
        for s in names {
            let s = s.trim().to_string();
            if !s.is_empty() && !out.names.contains(&s) {
                out.names.push(s)
            }
        }
        out
    }
    pub fn demo(mut self) -> Self {
        self.preview = true;
        self
    }
}
#[test]
fn explicit() {
    let p = Providers::new(&["Team", "Team", ""]);
    assert!(!p.preview);
    assert_eq!(p.names.len(), 1)
}
