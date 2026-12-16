//! Syntax highlighting, line numbers and find and replace for source files.
#![forbid(unsafe_code)]
pub const CSS: &str = include_str!("../assets/code.css");
pub const JS: &str = include_str!("../assets/code.js");
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Rust,
    JavaScript,
    Plain,
}
impl Language {
    pub fn detect(name: &str) -> Self {
        match name
            .rsplit_once('.')
            .map(|(_, ext)| ext.to_ascii_lowercase())
            .as_deref()
        {
            Some("rs") => Self::Rust,
            Some("js" | "mjs" | "cjs") => Self::JavaScript,
            _ => Self::Plain,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::JavaScript => "JavaScript",
            Self::Plain => "Plain text",
        }
    }
}
#[derive(Debug, Clone)]
pub struct Document {
    pub name: String,
    pub text: String,
    pub language: Language,
}
impl Document {
    pub fn new(name: &str, text: &str) -> Self {
        Self {
            name: name.into(),
            text: text.replace("\r\n", "\n"),
            language: Language::detect(name),
        }
    }
    pub fn line_count(&self) -> usize {
        self.text.split('\n').count()
    }
    pub fn replace_all(&mut self, find: &str, replacement: &str) -> usize {
        if find.is_empty() {
            return 0;
        }
        let count = self.text.matches(find).count();
        self.text = self.text.replace(find, replacement);
        count
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lines() {
        let doc = Document::new("lib.RS", "abc\r\n");
        assert_eq!(doc.language, Language::Rust);
        assert_eq!(doc.line_count(), 2);
        assert_eq!(doc.text, "abc\n")
    }
    #[test]
    fn literal() {
        let mut d = Document::new("test.js", "a+a");
        assert_eq!(d.replace_all("", "123"), 0);
        assert_eq!(d.replace_all("a", "$1"), 2);
        assert_eq!(d.text, "$1+$1")
    }
}
