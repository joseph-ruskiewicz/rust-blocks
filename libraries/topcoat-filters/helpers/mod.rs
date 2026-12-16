//! Nested AND and OR conditions for filtering records.
#![forbid(unsafe_code)]
pub const CSS: &str = include_str!("../assets/filters.css");
pub const JS: &str = include_str!("../assets/filters.js");
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Op {
    Equals,
    Contains,
    Above,
    Below,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Filter {
    All {
        items: Vec<Filter>,
    },
    Any {
        items: Vec<Filter>,
    },
    Rule {
        column: usize,
        op: Op,
        value: String,
    },
}
impl Filter {
    pub fn rule(column: usize, op: Op, value: &str) -> Self {
        Self::Rule {
            column,
            op,
            value: value.into(),
        }
    }
    pub fn all(items: Vec<Self>) -> Self {
        Self::All { items }
    }
    pub fn any(items: Vec<Self>) -> Self {
        Self::Any { items }
    }
    pub fn json(&self) -> String {
        serde_json::to_string(self).expect("finite filter tree")
    }
    pub fn parse(input: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(input)
    }
    pub fn matches(&self, record: &[String]) -> bool {
        match self {
            Self::All { items } => items.iter().all(|q| q.matches(record)),
            Self::Any { items } => items.iter().any(|q| q.matches(record)),
            Self::Rule { column, op, value } => {
                let Some(cell) = record.get(*column) else {
                    return false;
                };
                match op {
                    Op::Equals => cell.to_lowercase() == value.to_lowercase(),
                    Op::Contains => cell.to_lowercase().contains(&value.to_lowercase()),
                    Op::Above | Op::Below => {
                        let (Ok(n), Ok(limit)) =
                            (cell.trim().parse::<f64>(), value.trim().parse::<f64>())
                        else {
                            return false;
                        };
                        n.is_finite()
                            && limit.is_finite()
                            && if matches!(op, Op::Above) {
                                n > limit
                            } else {
                                n < limit
                            }
                    }
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested() {
        let q = Filter::all(vec![
            Filter::rule(0, Op::Contains, "Mi"),
            Filter::any(vec![
                Filter::rule(1, Op::Above, "4"),
                Filter::rule(1, Op::Equals, "Free"),
            ]),
        ]);
        let q = Filter::parse(&q.json()).unwrap();
        for (n, expected) in [("Free", true), ("4", false), ("4.5", true), ("NaN", false)] {
            assert_eq!(q.matches(&["mina".into(), n.into()]), expected)
        }
        assert!(!q.matches(&[]))
    }
    #[test]
    fn empty() {
        assert!(Filter::all(vec![]).matches(&[]));
        assert!(!Filter::any(vec![]).matches(&[]));
        assert!(Filter::parse("{}").is_err())
    }
}
