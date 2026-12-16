//! Generate repeatable datasets with typed columns and JSON export.
pub const JS: &str = include_str!("../assets/databuilder.js");
pub const CSS: &str = include_str!("../assets/databuilder.css");
#[derive(Clone, Copy, Debug)]
pub enum FieldType {
    Text,
    Number,
    Boolean,
}
impl FieldType {
    pub fn label(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Number => "number",
            Self::Boolean => "boolean",
        }
    }
}
#[derive(Default)]
pub struct Dataset {
    pub fields: Vec<(String, FieldType)>,
}
impl Dataset {
    pub fn add(&mut self, key: &str, kind: FieldType) -> bool {
        let key = key.trim();
        if key.is_empty() || self.fields.len() >= 12 || self.fields.iter().any(|f| f.0 == key) {
            return false;
        }
        self.fields.push((key.into(), kind));
        true
    }
    pub fn sample(&self, seed: u32, row: u32) -> Vec<String> {
        self.fields
            .iter()
            .enumerate()
            .map(|(i, (name, t))| {
                let v = (u64::from(seed) * 31 + u64::from(row) * 137 + i as u64 * 73) % 1000;
                match t {
                    FieldType::Text => format!("{name} {}", v + 1),
                    FieldType::Number => v.to_string(),
                    FieldType::Boolean => (v.is_multiple_of(2)).to_string(),
                }
            })
            .collect()
    }
}
#[test]
fn repeat() {
    let mut d = Dataset::default();
    assert!(d.add("x", FieldType::Number));
    assert!(!d.add("x", FieldType::Text));
    assert_eq!(d.sample(1, 0), ["31"])
}
