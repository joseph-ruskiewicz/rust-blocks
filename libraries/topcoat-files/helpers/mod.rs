//! Virtual file explorer with breadcrumbs, previews and drag and drop.
#![forbid(unsafe_code)]
pub const CSS: &str = include_str!("../assets/files.css");
pub const JS: &str = include_str!("../assets/files.js");
/// A virtual file or directory, relative to the workspace root.
#[derive(Clone, Debug)]
pub struct Entry {
    pub path: String,
    pub text: Option<String>,
}
impl Entry {
    pub fn folder(path: &str) -> Self {
        Self {
            path: path.into(),
            text: None,
        }
    }
    pub fn file(path: &str, text: &str) -> Self {
        Self {
            path: path.into(),
            text: Some(text.into()),
        }
    }
}
#[derive(Debug)]
pub struct Explorer(Vec<Entry>);
impl Explorer {
    pub fn new(entries: Vec<Entry>) -> Result<Self, &'static str> {
        let mut paths = std::collections::HashMap::new();
        for e in &entries {
            if e.path
                .split('/')
                .any(|s| s.trim().is_empty() || s == "." || s == ".." || s.contains('\\'))
                || paths.insert(&e.path[..], e.text.is_none()).is_some()
            {
                return Err("Invalid or duplicate relative path");
            }
        }
        for e in &entries {
            if let Some((parent, _)) = e.path.rsplit_once('/')
                && paths.get(parent) != Some(&true)
            {
                return Err("Missing parent directory");
            }
        }
        Ok(Self(entries))
    }
    pub fn entries(&self) -> &[Entry] {
        &self.0
    }
    pub fn move_to(&mut self, path: &str, folder: &str) -> Result<(), &'static str> {
        if !self.0.iter().any(|e| e.path == path) {
            return Err("Unknown entry");
        }
        let prefix = format!("{path}/");
        if folder == path || folder.starts_with(&prefix) {
            return Err("Cannot move a folder inside itself");
        }
        let leaf = path.rsplit('/').next().unwrap_or_default();
        let dest = if folder.is_empty() {
            leaf.to_owned()
        } else {
            format!("{folder}/{leaf}")
        };
        let mut next = self.0.clone();
        for e in &mut next {
            if e.path == path || e.path.starts_with(&prefix) {
                e.path.replace_range(..path.len(), &dest)
            }
        }
        *self = Self::new(next)?;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moves() {
        let mut f = Explorer::new(vec![
            Entry::folder("src"),
            Entry::file("src/a", ""),
            Entry::folder("lib"),
            Entry::file("a", ""),
        ])
        .unwrap();
        assert!(f.move_to("src/a", "").is_err());
        assert!(f.move_to("src", "src").is_err());
        f.move_to("src", "lib").unwrap();
        assert_eq!(f.entries()[1].path, "lib/src/a")
    }
    #[test]
    fn invalid() {
        for path in ["", "/a", "a/b", "..", "a//b"] {
            assert!(Explorer::new(vec![Entry::file(path, "")]).is_err())
        }
    }
}
