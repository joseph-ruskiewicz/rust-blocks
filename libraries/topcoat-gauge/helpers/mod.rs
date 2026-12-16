//! Compare a live reading against a target and warning threshold.
pub const JS: &str = include_str!("../assets/gauge.js");
pub const CSS: &str = include_str!("../assets/gauge.css");
#[derive(Clone, Copy, Debug)]
pub struct Gauge {
    pub min: f64,
    pub max: f64,
    pub value: f64,
    pub target: f64,
}
impl Gauge {
    pub fn new(min: f64, max: f64, value: f64, target: f64) -> Option<Self> {
        let r = min..=max;
        (min < max && (max - min).is_finite() && r.contains(&value) && r.contains(&target))
            .then_some(Self {
                min,
                max,
                value,
                target,
            })
    }
    pub fn ratio(&self) -> f64 {
        (self.value - self.min) / (self.max - self.min)
    }
}
#[test]
fn limits() {
    assert_eq!(Gauge::new(-10., 10., 0., 5.).unwrap().ratio(), 0.5);
    assert!(Gauge::new(2., 2., 2., 2.).is_none());
    assert!(Gauge::new(0., 10., f64::NAN, 1.).is_none())
}
