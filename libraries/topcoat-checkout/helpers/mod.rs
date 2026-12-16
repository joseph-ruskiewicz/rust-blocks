//! Review delivery options and preview an order total without processing payments.
pub const JS: &str = include_str!("../assets/checkout.js");
pub const CSS: &str = include_str!("../assets/checkout.css");
#[derive(Debug)]
pub struct Order {
    pub subtotal: u32,
    pub shipping: Vec<(String, u32)>,
}
impl Order {
    pub fn total(&self, choice: usize) -> Option<u32> {
        self.subtotal.checked_add(self.shipping.get(choice)?.1)
    }
}
#[test]
fn overflow() {
    let o = Order {
        subtotal: u32::MAX,
        shipping: vec![("Air".into(), 1)],
    };
    assert!(o.total(0).is_none());
    assert!(o.total(1).is_none())
}
