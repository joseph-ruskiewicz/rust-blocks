//! Track setup steps, prerequisites and completion progress.
pub const JS: &str = include_str!("../assets/onboarding.js");
pub const CSS: &str = include_str!("../assets/onboarding.css");
pub struct Checklist {
    pub steps: Vec<String>,
    done: usize,
}
impl Checklist {
    pub fn new(steps: &[&str]) -> Self {
        Self {
            steps: steps
                .iter()
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.to_string())
                .collect(),
            done: 0,
        }
    }
    pub fn complete(&mut self, n: usize) -> bool {
        if n > self.steps.len() {
            return false;
        }
        self.done = n;
        true
    }
    pub fn done(&self) -> usize {
        self.done
    }
}
#[test]
fn bounds() {
    let mut c = Checklist::new(&["First", "Last"]);
    assert!(c.complete(1));
    assert!(!c.complete(3));
    assert_eq!(c.done(), 1)
}
