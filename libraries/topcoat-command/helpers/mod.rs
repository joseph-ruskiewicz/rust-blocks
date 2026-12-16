//! Searchable command palettes with keyboard shortcuts.
#![forbid(unsafe_code)]
pub const CSS: &str = include_str!("../assets/command.css");
pub const JS: &str = include_str!("../assets/command.js");
use std::collections::HashSet;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub id: String,
    pub label: String,
    pub group: String,
    pub keywords: String,
    pub shortcut: Option<char>,
}
impl Command {
    pub fn new(id: &str, label: &str, group: &str) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            group: group.into(),
            keywords: String::new(),
            shortcut: None,
        }
    }
    pub fn keywords(mut self, text: &str) -> Self {
        self.keywords = text.into();
        self
    }
    /// An Alt + Shift shortcut using a single ASCII letter.
    pub fn shortcut(mut self, key: char) -> Self {
        self.shortcut = Some(key.to_ascii_lowercase());
        self
    }
}
#[derive(Debug)]
pub struct Palette(Vec<Command>);
impl Palette {
    pub fn new(commands: Vec<Command>) -> Result<Self, &'static str> {
        let mut ids = HashSet::new();
        let mut keys = HashSet::new();
        for cmd in &commands {
            if cmd.id.trim().is_empty() || cmd.label.trim().is_empty() {
                return Err("Empty command ID or label");
            }
            if !ids.insert(&cmd.id) {
                return Err("Duplicate command ID");
            }
            if let Some(k) = cmd.shortcut
                && (!k.is_ascii_alphabetic() || !keys.insert(k.to_ascii_lowercase()))
            {
                return Err("Invalid or duplicate shortcut");
            }
        }
        Ok(Self(commands))
    }
    pub fn commands(&self) -> &[Command] {
        &self.0
    }
    /// Sort exact matches, prefixes, substrings and ordered subsequences in that order.
    pub fn search(&self, query: &str) -> Vec<&Command> {
        let query = query.trim().to_lowercase();
        let mut matches: Vec<_> = self
            .0
            .iter()
            .filter_map(|cmd| {
                let label = cmd.label.to_lowercase();
                let haystack = format!(
                    "{} {} {}",
                    label,
                    cmd.group.to_lowercase(),
                    cmd.keywords.to_lowercase()
                );
                let mut score = 0;
                for part in query.split_whitespace() {
                    score += if label == part {
                        0
                    } else if label.starts_with(part) {
                        1
                    } else if label.contains(part) {
                        2
                    } else if haystack.contains(part) {
                        3
                    } else {
                        let mut chars = haystack.chars();
                        if !part.chars().all(|c| chars.any(|v| v == c)) {
                            return None;
                        }
                        4
                    };
                }
                Some((score, cmd))
            })
            .collect();
        matches.sort_by_key(|(score, _)| *score);
        matches.into_iter().map(|(_, cmd)| cmd).collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn cmd() -> Command {
        Command::new("new", "New task", "Tasks")
            .shortcut('T')
            .keywords("create")
    }
    #[test]
    fn rank() {
        let p = Palette::new(vec![cmd(), Command::new("task", "Task", "Help")]).unwrap();
        assert_eq!(p.search("task")[0].id, "task");
        assert_eq!(p.search(" nWT ")[0].id, "new");
        assert_eq!(p.search("create tasks").len(), 1);
        assert!(p.search("xyz").is_empty())
    }
    #[test]
    fn duplicates() {
        assert!(Palette::new(vec![cmd(), cmd()]).is_err());
        assert!(
            Palette::new(vec![
                cmd(),
                Command::new("a", "Test", "Actions").shortcut('t')
            ])
            .is_err()
        )
    }
    #[test]
    fn stable() {
        let p = Palette::new(vec![cmd(), Command::new("ok", "Okay", "Actions")]).unwrap();
        assert_eq!(p.search("")[0].id, "new");
        assert_eq!(p.search(" ")[1].id, "ok")
    }
}
