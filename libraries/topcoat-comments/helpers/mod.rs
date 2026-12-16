//! Anchor discussions to tasks with replies, mentions, reactions and resolution.
pub const JS: &str = include_str!("../assets/comments.js");
pub const CSS: &str = include_str!("../assets/comments.css");
#[derive(Clone, Debug, PartialEq)]
pub struct Comment {
    pub id: u64,
    pub parent: Option<u64>,
    pub author: String,
    pub text: String,
}
impl Comment {
    pub fn mentions(&self) -> Vec<&str> {
        self.text
            .split_whitespace()
            .filter_map(|s| s.strip_prefix('@'))
            .map(|s| {
                s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '-')
                    .next()
                    .unwrap_or("")
            })
            .filter(|s| !s.is_empty())
            .collect()
    }
}
#[derive(Clone, Debug)]
pub struct Thread {
    pub anchor: String,
    comments: Vec<Comment>,
    pub resolved: bool,
}
impl Thread {
    pub fn new(anchor: &str) -> Self {
        Self {
            anchor: anchor.into(),
            comments: vec![],
            resolved: false,
        }
    }
    pub fn comments(&self) -> &[Comment] {
        &self.comments
    }
    pub fn post(&mut self, parent: Option<u64>, author: &str, text: &str) -> Option<u64> {
        if self.resolved
            || author.trim().is_empty()
            || text.trim().is_empty()
            || text.encode_utf16().count() > 2000
            || parent.is_some_and(|p| !self.comments.iter().any(|c| c.id == p))
        {
            return None;
        }
        let id = self.comments.len() as u64 + 1;
        self.comments.push(Comment {
            id,
            parent,
            author: author.trim().into(),
            text: text.trim().into(),
        });
        Some(id)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replies() {
        let mut t = Thread::new("cover");
        assert_eq!(t.post(Some(1), "A", "Hi"), None);
        let p = t.post(None, "A", "@Sam, check @Jo!");
        assert_eq!(t.post(p, "Sam", "Done"), Some(2));
        assert_eq!(t.comments()[0].mentions(), ["Sam", "Jo"]);
    }
    #[test]
    fn closed() {
        let mut t = Thread::new("art");
        assert!(t.post(None, "A", " ").is_none());
        t.resolved = true;
        assert!(t.post(None, "A", "Note").is_none());
    }
}
