//! Adjust quantities, remove items and calculate a subtotal.
pub const JS: &str = include_str!("../assets/cart.js");
pub const CSS: &str = include_str!("../assets/cart.css");
#[derive(Debug)]
pub struct Cart {
    pub items: Vec<(String, u32, u8)>,
}
impl Cart {
    pub fn subtotal(&self) -> Option<u64> {
        self.items.iter().try_fold(0u64, |sum, (_, p, n)| {
            if *n > 99 {
                None
            } else {
                sum.checked_add(u64::from(*p) * u64::from(*n))
            }
        })
    }
}
#[test]
fn total() {
    let mut c = Cart {
        items: vec![("Book".into(), 105, 2)],
    };
    assert_eq!(c.subtotal(), Some(210));
    c.items[0].2 = 100;
    assert_eq!(c.subtotal(), None)
}
