//! Render Markdown with a generated outline and downloadable source.
pub const JS: &str = include_str!("../assets/markdown.js");
pub const CSS: &str = include_str!("../assets/markdown.css");
pub struct Article {
    pub source: String,
}
impl Article {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.into(),
        }
    }
    pub fn render(&self) -> String {
        super::topcoat_editor::render(&self.source)
    }
}
#[test]
fn markdown() {
    let html =
        Article::new("## Header\n\n**Hello** <script>alert(1)</script> [bad](javascript:alert)")
            .render();
    assert!(html.contains("<strong>Hello</strong>"));
    assert!(!html.contains("<script>"));
    assert!(!html.contains("javascript:"))
}
