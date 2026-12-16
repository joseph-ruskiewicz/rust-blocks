//! Browse nested JSON, search values and copy JSON Pointer paths.
pub const JS: &str = include_str!("../assets/inspector.js");
pub const CSS: &str = include_str!("../assets/inspector.css");
pub struct Document {
    pub source: String,
}
impl Document {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.into(),
        }
    }
    pub fn pointer(parts: &[&str]) -> String {
        parts
            .iter()
            .map(|p| format!("/{}", p.replace('~', "~0").replace('/', "~1")))
            .collect()
    }
}
#[test]
fn escaped() {
    assert_eq!(Document::pointer(&["a/b", "~"]), "/a~1b/~0");
    assert_eq!(Document::pointer(&[]), "")
}
