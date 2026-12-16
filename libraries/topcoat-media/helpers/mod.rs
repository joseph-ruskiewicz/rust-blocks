//! Browse images, audio and video with captions and keyboard navigation.
pub const JS: &str = include_str!("../assets/media.js");
pub const CSS: &str = include_str!("../assets/media.css");
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Image,
    Audio,
    Video,
}
impl Kind {
    pub fn tag(self) -> &'static str {
        match self {
            Self::Image => "img",
            Self::Audio => "audio",
            Self::Video => "video",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub kind: Kind,
    pub title: String,
    pub source: String,
    pub description: String,
    pub captions: Option<String>,
}
impl Item {
    pub fn new(kind: Kind, title: &str, source: &str, description: &str) -> Self {
        Self {
            kind,
            title: title.into(),
            source: source.into(),
            description: description.into(),
            captions: None,
        }
    }
    pub fn captions(mut self, url: &str) -> Self {
        self.captions = Some(url.into());
        self
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Gallery {
    items: Vec<Item>,
    index: usize,
}
impl Gallery {
    pub fn new(items: Vec<Item>) -> Self {
        Self { items, index: 0 }
    }
    pub fn items(&self) -> &[Item] {
        &self.items
    }
    pub fn index(&self) -> usize {
        self.index
    }
    pub fn current(&self) -> Option<&Item> {
        self.items.get(self.index)
    }
    pub fn select(&mut self, index: usize) -> bool {
        if index >= self.items.len() {
            return false;
        }
        self.index = index;
        true
    }
    pub fn step(&mut self, forward: bool) {
        let n = self.items.len();
        if n > 0 {
            self.index = if forward {
                (self.index + 1) % n
            } else if self.index == 0 {
                n - 1
            } else {
                self.index - 1
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty() {
        let mut g = Gallery::new(vec![]);
        g.step(false);
        assert_eq!(g.current(), None);
        assert!(!g.select(0))
    }
    #[test]
    fn navigation() {
        let mut g = Gallery::new(vec![
            Item::new(Kind::Image, "one", "a", ""),
            Item::new(Kind::Video, "two", "b", "").captions("en.vtt"),
        ]);
        g.step(false);
        assert_eq!(g.current().unwrap().captions.as_deref(), Some("en.vtt"));
        assert!(!g.select(7));
        assert_eq!(g.index(), 1);
        g.step(true);
        assert_eq!(g.index(), 0)
    }
}
