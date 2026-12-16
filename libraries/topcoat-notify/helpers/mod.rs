//! Toasts, progress updates and a notification center.
#![forbid(unsafe_code)]
pub const CSS: &str = include_str!("../assets/notify.css");
pub const JS: &str = include_str!("../assets/notify.js");
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Info,
    Success,
    Warning,
    Error,
}
impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}
#[derive(Debug, Clone)]
pub struct Notice {
    pub id: String,
    pub title: String,
    pub message: String,
    pub kind: Kind,
    pub read: bool,
}
impl Notice {
    pub fn new(id: &str, title: &str, message: &str, kind: Kind) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            message: message.into(),
            kind,
            read: false,
        }
    }
}
#[derive(Default, Debug)]
pub struct Center(Vec<Notice>);
impl Center {
    pub fn items(&self) -> &[Notice] {
        &self.0
    }
    pub fn push(&mut self, item: Notice) -> Result<(), &'static str> {
        if item.id.trim().is_empty() || item.title.trim().is_empty() {
            return Err("Missing id or title");
        }
        self.dismiss(&item.id);
        self.0.insert(0, item);
        self.0.truncate(50);
        Ok(())
    }
    pub fn dismiss(&mut self, id: &str) {
        self.0.retain(|item| item.id != id)
    }
    pub fn mark_all_read(&mut self) {
        for n in &mut self.0 {
            n.read = true
        }
    }
    pub fn unread(&self) -> usize {
        self.0.iter().filter(|n| !n.read).count()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replace() {
        let mut c = Center::default();
        for t in ["First", "Updated"] {
            c.push(Notice::new("a", t, "", Kind::Success)).unwrap()
        }
        assert_eq!(c.unread(), 1);
        assert_eq!(c.items()[0].title, "Updated");
        c.mark_all_read();
        assert_eq!(c.unread(), 0);
        c.dismiss("a");
        assert!(c.items().is_empty())
    }
    #[test]
    fn bounded() {
        let mut c = Center::default();
        assert!(c.push(Notice::new("", "Event", "", Kind::Info)).is_err());
        for i in 0..55 {
            c.push(Notice::new(&i.to_string(), "Event", "", Kind::Info))
                .unwrap()
        }
        assert_eq!(c.unread(), 50);
        assert_eq!(c.items().last().unwrap().id, "5")
    }
}
