//! Compare monthly and annual plan prices with a billing toggle.
pub const JS: &str = include_str!("../assets/pricing.js");
pub const CSS: &str = include_str!("../assets/pricing.css");
#[derive(Debug)]
pub struct Pricing {
    pub plans: Vec<(String, u32, u32)>,
}
impl Pricing {
    pub fn price(&self, i: usize, annual: bool) -> Option<u32> {
        self.plans.get(i).map(|p| if annual { p.2 } else { p.1 })
    }
}
#[test]
fn prices() {
    let plans = Pricing {
        plans: vec![("Basic".into(), 100, 900)],
    };
    assert_eq!(plans.price(0, true), Some(900));
    assert_eq!(plans.price(1, false), None)
}
