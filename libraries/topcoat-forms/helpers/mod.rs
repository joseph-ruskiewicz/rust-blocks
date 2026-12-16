//! Multi-step forms with shared browser and Rust validation.
#![forbid(unsafe_code)]
pub const CSS: &str = include_str!("../assets/forms.css");
pub const JS: &str = include_str!("../assets/forms.js");
use std::collections::{BTreeMap, BTreeSet};
pub type Values = BTreeMap<String, Vec<String>>;
pub type Errors = BTreeMap<String, String>;
#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Text,
    Email,
    Date,
    Choice(Vec<String>),
}
impl Kind {
    pub fn input_type(&self) -> &str {
        match self {
            Self::Email => "email",
            Self::Date => "date",
            _ => "text",
        }
    }
    fn valid(&self, v: &str) -> bool {
        match self {
            Self::Text => true,
            Self::Email => v.split_once('@').is_some_and(|(a, b)| {
                !a.is_empty()
                    && b.contains('.')
                    && !b.contains('@')
                    && b.split('.').all(|s| !s.is_empty())
                    && !v.contains(char::is_whitespace)
            }),
            Self::Date => {
                time::Date::parse(v, time::macros::format_description!("[year]-[month]-[day]"))
                    .is_ok_and(|d| d.year() > 0)
            }
            Self::Choice(items) => items.iter().any(|s| s == v),
        }
    }
}
#[derive(Clone, Debug)]
pub struct Field {
    pub key: String,
    pub label: String,
    pub kind: Kind,
    pub required: bool,
    pub limit: usize,
    pub condition: Option<(String, String)>,
}
impl Field {
    pub fn new(key: &str, label: &str, kind: Kind) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            kind,
            required: true,
            limit: 1,
            condition: None,
        }
    }
    pub fn optional(mut self) -> Self {
        self.required = false;
        self
    }
    pub fn repeat(mut self, max: usize) -> Self {
        self.limit = max;
        self
    }
    pub fn when(mut self, key: &str, value: &str) -> Self {
        self.condition = Some((key.into(), value.into()));
        self
    }
}
#[derive(Clone, Debug)]
pub struct Step {
    pub title: String,
    pub fields: Vec<Field>,
}
impl Step {
    pub fn new(title: &str, fields: Vec<Field>) -> Self {
        Self {
            title: title.into(),
            fields,
        }
    }
}
#[derive(Debug)]
pub struct Form(Vec<Step>);
impl Form {
    pub fn new(steps: Vec<Step>) -> Result<Self, &'static str> {
        if steps.is_empty() || steps.iter().any(|s| s.fields.is_empty()) {
            return Err("Each form needs steps with fields");
        }
        let mut known = BTreeSet::new();
        for f in steps.iter().flat_map(|s| &s.fields) {
            if f.key.is_empty()
                || f.limit == 0
                || !f
                    .key
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'_')
            {
                return Err("Invalid field key or limit");
            }
            if let Some((key, value)) = &f.condition
                && (!known.contains(key) || value.is_empty())
            {
                return Err("Conditions require a previous field and a value");
            }
            if !known.insert(f.key.clone()) {
                return Err("Duplicate field key");
            }
        }
        Ok(Self(steps))
    }
    pub fn steps(&self) -> &[Step] {
        &self.0
    }
    /// Return only known, visible fields, with surrounding whitespace removed.
    pub fn validate(&self, input: &Values) -> Result<Values, Errors> {
        let mut clean = Values::new();
        let mut errors = Errors::new();
        for f in self.0.iter().flat_map(|s| &s.fields) {
            if let Some((key, value)) = &f.condition
                && !clean.get(key).is_some_and(|v| v.contains(value))
            {
                continue;
            }
            let raw = input.get(&f.key).map(Vec::as_slice).unwrap_or_default();
            let items: Vec<_> = raw
                .iter()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
                .collect();
            let error = if raw.len() > f.limit {
                Some("Too many values.")
            } else if f.required && items.is_empty() {
                Some("This field is required.")
            } else if items
                .iter()
                .any(|v| v.chars().count() > 160 || !f.kind.valid(v))
            {
                Some("Check this value and try again.")
            } else {
                None
            };
            if let Some(e) = error {
                errors.insert(f.key.clone(), e.into());
            } else {
                clean.insert(f.key.clone(), items);
            }
        }
        if errors.is_empty() {
            Ok(clean)
        } else {
            Err(errors)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn form() -> Form {
        Form::new(vec![Step::new(
            "Profile",
            vec![
                Field::new(
                    "mode",
                    "Mode",
                    Kind::Choice(vec!["Home".into(), "Office".into()]),
                ),
                Field::new("mail", "Email", Kind::Email)
                    .when("mode", "Office")
                    .repeat(2),
            ],
        )])
        .unwrap()
    }
    #[test]
    fn hidden() {
        let v = Values::from([
            ("mode".into(), vec![" Home ".into()]),
            ("mail".into(), vec!["bad".into()]),
        ]);
        assert_eq!(form().validate(&v).unwrap().len(), 1)
    }
    #[test]
    fn required() {
        let mut v = Values::from([("mode".into(), vec!["Office".into()])]);
        assert!(form().validate(&v).is_err());
        v.insert("mail".into(), vec!["a@b.net".into(); 2]);
        assert!(form().validate(&v).is_ok());
        v.get_mut("mail").unwrap().push("c@d.net".into());
        assert!(form().validate(&v).is_err())
    }
    #[test]
    fn invalid() {
        assert!(!Kind::Date.valid("2025-02-29"));
        assert!(Kind::Date.valid("2024-02-29"));
        assert!(!Kind::Email.valid("bad@"));
        assert!(
            form()
                .validate(&Values::from([("mode".into(), vec!["Other".into()])]))
                .is_err()
        );
        assert!(Form::new(vec![]).is_err())
    }
}
