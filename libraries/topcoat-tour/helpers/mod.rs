//! Accessible page tours with spotlighted targets and step navigation.
#![forbid(unsafe_code)]
pub const CSS: &str = include_str!("../assets/tour.css");
pub const JS: &str = include_str!("../assets/tour.js");
#[derive(Debug, Clone)]
pub struct Step {
    pub target: String,
    pub title: String,
    pub description: String,
}
impl Step {
    pub fn new(target: &str, title: &str, description: &str) -> Self {
        Self {
            target: target.into(),
            title: title.into(),
            description: description.into(),
        }
    }
}
#[derive(Debug, Clone)]
pub struct Tour(Vec<Step>);
impl Tour {
    pub fn new(steps: Vec<Step>) -> Result<Self, &'static str> {
        if steps.is_empty() {
            return Err("The tour needs a step");
        }
        if steps.iter().any(|s| {
            s.target.is_empty()
                || s.target.chars().any(char::is_whitespace)
                || s.title.trim().is_empty()
        }) {
            return Err("Supply an element ID and a title for every step");
        }
        Ok(Self(steps))
    }
    pub fn steps(&self) -> &[Step] {
        &self.0
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validate() {
        assert!(Tour::new(vec![]).is_err());
        assert!(Tour::new(vec![Step::new("bad id", "Help", "")]).is_err());
        assert!(Tour::new(vec![Step::new("x", "", "")]).is_err())
    }
    #[test]
    fn order() {
        let tour = Tour::new(vec![Step::new("a", "A", ""), Step::new("b", "B", "")]).unwrap();
        assert_eq!(tour.steps()[1].target, "b")
    }
}
