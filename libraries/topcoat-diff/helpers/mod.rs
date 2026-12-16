//! Side-by-side and unified code comparisons.
#![forbid(unsafe_code)]
pub const CSS: &str = include_str!("../assets/diff.css");
pub const JS: &str = include_str!("../assets/diff.js");
pub const MAX_LINES: usize = 1500;
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Change {
    Equal,
    Removed,
    Added,
}
impl Change {
    pub fn label(self) -> &'static str {
        match self {
            Self::Equal => "same",
            Self::Removed => "removed",
            Self::Added => "added",
        }
    }
}
#[derive(Debug, PartialEq, Eq)]
pub struct Line {
    pub old: Option<usize>,
    pub new: Option<usize>,
    pub text: String,
    pub change: Change,
}
#[derive(Debug)]
pub struct Diff {
    lines: Vec<Line>,
    added: usize,
    removed: usize,
}
impl Diff {
    /// Compute a shortest line edit script. Normalize CRLF and preserve final newline changes.
    pub fn new(before: &str, after: &str) -> Result<Self, &'static str> {
        let before = before.replace("\r\n", "\n");
        let after = after.replace("\r\n", "\n");
        let a: Vec<_> = if before.is_empty() {
            vec![]
        } else {
            before.split('\n').take(MAX_LINES + 1).collect()
        };
        let b: Vec<_> = if after.is_empty() {
            vec![]
        } else {
            after.split('\n').take(MAX_LINES + 1).collect()
        };
        let (n, m) = (a.len(), b.len());
        if n > MAX_LINES || m > MAX_LINES {
            return Err("Maximum 1500 lines per side");
        }
        let w = m + 1;
        let mut lengths = vec![0u16; (n + 1) * w];
        for i in (0..n).rev() {
            for j in (0..m).rev() {
                let k = i * w + j;
                lengths[k] = if a[i] == b[j] {
                    1 + lengths[k + w + 1]
                } else {
                    lengths[k + w].max(lengths[k + 1])
                }
            }
        }
        let (mut i, mut j) = (0, 0);
        let mut lines = Vec::new();
        let (mut added, mut removed) = (0, 0);
        while i < n || j < m {
            let k = i * w + j;
            let line = if i < n && j < m && a[i] == b[j] {
                i += 1;
                j += 1;
                Line {
                    old: Some(i),
                    new: Some(j),
                    change: Change::Equal,
                    text: a[i - 1].into(),
                }
            } else if i < n && (j == m || lengths[k + w] >= lengths[k + 1]) {
                i += 1;
                removed += 1;
                Line {
                    old: Some(i),
                    new: None,
                    change: Change::Removed,
                    text: a[i - 1].into(),
                }
            } else {
                j += 1;
                added += 1;
                Line {
                    old: None,
                    new: Some(j),
                    change: Change::Added,
                    text: b[j - 1].into(),
                }
            };
            lines.push(line)
        }
        Ok(Self {
            lines,
            added,
            removed,
        })
    }
    pub fn lines(&self) -> &[Line] {
        &self.lines
    }
    pub fn added(&self) -> usize {
        self.added
    }
    pub fn removed(&self) -> usize {
        self.removed
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swap() {
        let d = Diff::new("one\ntwo\nthree", "one\n2\nthree").unwrap();
        assert_eq!((d.added(), d.removed()), (1, 1));
        assert_eq!(d.lines()[1].change, Change::Removed);
        assert_eq!(d.lines()[3].new, Some(3))
    }
    #[test]
    fn endings() {
        assert_eq!(Diff::new("a\r\nb", "a\nb").unwrap().added(), 0);
        assert_eq!(Diff::new("a", "a\n").unwrap().added(), 1);
        assert!(Diff::new("", "").unwrap().lines().is_empty())
    }
    #[test]
    fn bounded() {
        assert!(Diff::new(&"a\n".repeat(MAX_LINES), "").is_err());
        let d = Diff::new("", "λ\nλ").unwrap();
        assert_eq!(d.added(), 2)
    }
}
