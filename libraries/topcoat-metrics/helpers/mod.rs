//! Compare KPI trends, targets and changes across reporting periods.
pub const JS: &str = include_str!("../assets/metrics.js");
pub const CSS: &str = include_str!("../assets/metrics.css");
#[derive(Clone, Debug)]
pub struct Metric {
    pub name: String,
    pub values: Vec<i64>,
    pub target: i64,
}
pub struct Metrics(pub Vec<Metric>);
#[derive(Debug, PartialEq)]
pub struct Comparison {
    pub current: i128,
    pub previous: i128,
    pub target: i128,
}
impl Comparison {
    pub fn change(&self) -> Option<f64> {
        (self.previous != 0).then(|| {
            100. * (self.current as f64 - self.previous as f64) / (self.previous as f64).abs()
        })
    }
}
impl Metric {
    pub fn new(name: &str, values: Vec<i64>, target: i64) -> Self {
        Self {
            name: name.into(),
            values,
            target,
        }
    }
    /// Compare the two most recent non-overlapping windows of n values.
    pub fn compare(&self, n: usize) -> Option<Comparison> {
        if n == 0 || n > self.values.len() / 2 {
            return None;
        }
        let (before, after) = self.values.split_at(self.values.len() - n);
        let sum = |v: &[i64]| v.iter().copied().map(i128::from).sum();
        Some(Comparison {
            current: sum(after),
            previous: sum(&before[before.len() - n..]),
            target: i128::from(self.target) * n as i128,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn change() {
        let m = Metric::new("Sales", vec![1, 3, 2, 4], 4);
        let c = m.compare(2).unwrap();
        assert_eq!(c.change(), Some(50.));
        assert_eq!(c.target, 8);
        assert!(m.compare(3).is_none());
        assert!(m.compare(0).is_none());
    }
    #[test]
    fn zero() {
        assert!(
            Metric::new("", vec![0, 2], 1)
                .compare(1)
                .unwrap()
                .change()
                .is_none()
        )
    }
}
