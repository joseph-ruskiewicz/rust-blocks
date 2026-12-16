//! Draw or type a signature and export SVG or PNG.
pub const JS: &str = include_str!("../assets/signature.js");
pub const CSS: &str = include_str!("../assets/signature.css");
#[derive(Clone, Debug, PartialEq)]
pub struct Signature {
    pub label: String,
    pub name: String,
}
impl Signature {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.into(),
            name: String::new(),
        }
    }
    pub fn typed(mut self, name: &str) -> Self {
        self.name = name.trim().chars().take(80).collect();
        self
    }
}
/// A point in normalized pad coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}
impl Point {
    pub fn new(x: f64, y: f64) -> Option<Self> {
        ((0.0..=1.).contains(&x) && (0.0..=1.).contains(&y)).then_some(Self { x, y })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limits() {
        assert_eq!(
            Signature::new("Name")
                .typed(&"é".repeat(100))
                .name
                .chars()
                .count(),
            80
        );
        assert_eq!(Signature::new("Name").typed("  Lin  ").name, "Lin")
    }
    #[test]
    fn coordinates() {
        assert!(Point::new(0., 1.).is_some());
        assert!(Point::new(-1., 1.).is_none());
        assert!(Point::new(f64::NAN, 1.).is_none())
    }
}
