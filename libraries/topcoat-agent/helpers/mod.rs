//! Track task progress with pause, resume and cancellation controls.
pub const JS: &str = include_str!("../assets/agent.js");
pub const CSS: &str = include_str!("../assets/agent.css");
#[derive(Debug)]
pub struct AgentRun {
    pub steps: Vec<String>,
    done: usize,
}
impl AgentRun {
    pub fn new(steps: &[&str]) -> Self {
        Self {
            steps: steps.iter().map(|x| x.to_string()).collect(),
            done: 0,
        }
    }
    pub fn advance(&mut self) -> bool {
        if self.done >= self.steps.len() {
            return false;
        }
        self.done += 1;
        true
    }
    pub fn completed(&self) -> usize {
        self.done
    }
}
#[test]
fn end() {
    let mut r = AgentRun::new(&["read"]);
    assert!(r.advance());
    assert!(!r.advance());
    assert_eq!(r.completed(), 1)
}
