//! Convert colors, build gradients and measure text contrast.
pub const JS: &str = include_str!("../assets/color.js");
pub const CSS: &str = include_str!("../assets/color.css");
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb(pub u8, pub u8, pub u8);
impl Rgb {
    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.strip_prefix('#')?;
        if s.len() != 6 || !s.bytes().all(|x| x.is_ascii_hexdigit()) {
            return None;
        }
        Some(Self(
            u8::from_str_radix(&s[..2], 16).ok()?,
            u8::from_str_radix(&s[2..4], 16).ok()?,
            u8::from_str_radix(&s[4..], 16).ok()?,
        ))
    }
    fn luminance(self) -> f64 {
        let lin = |x: u8| {
            let c = x as f64 / 255.;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(self.0) + 0.7152 * lin(self.1) + 0.0722 * lin(self.2)
    }
    pub fn contrast(self, b: Self) -> f64 {
        let x = self.luminance();
        let y = b.luminance();
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }
}
pub struct Palette {
    pub ink: Rgb,
    pub paper: Rgb,
}
#[test]
fn ratio() {
    assert_eq!(Rgb::parse("#ffffff").unwrap().contrast(Rgb(0, 0, 0)), 21.);
    assert_eq!(Rgb::parse("#xyzfff"), None)
}
