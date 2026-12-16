//! Streaming ANSI output and command history for browser terminals.
#![forbid(unsafe_code)]
pub const CSS: &str = include_str!("../assets/terminal.css");
pub const JS: &str = include_str!("../assets/terminal.js");
/// Bounded scrollback for pre-rendered transcripts.
#[derive(Clone, Debug)]
pub struct Terminal {
    limit: usize,
    lines: std::collections::VecDeque<String>,
}
impl Terminal {
    pub fn new(limit: usize) -> Self {
        Self {
            limit: limit.clamp(1, 5000),
            lines: Default::default(),
        }
    }
    pub fn push(&mut self, line: &str) {
        for s in line.split('\n') {
            if self.lines.len() == self.limit {
                self.lines.pop_front();
            }
            self.lines.push_back(s.trim_end_matches('\r').into());
        }
    }
    pub fn transcript(&self) -> String {
        self.lines.iter().cloned().collect::<Vec<_>>().join("\n")
    }
    pub fn limit(&self) -> usize {
        self.limit
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scrollback() {
        let mut t = Terminal::new(2);
        t.push("old\none\r\ntwo");
        assert_eq!(t.transcript(), "one\ntwo")
    }
    #[test]
    fn limits() {
        assert_eq!(Terminal::new(0).limit(), 1);
        assert_eq!(Terminal::new(10000).limit(), 5000)
    }
}
