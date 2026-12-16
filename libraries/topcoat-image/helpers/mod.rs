//! Crop, rotate, resize and filter images locally.
pub const JS: &str = include_str!("../assets/image.js");
pub const CSS: &str = include_str!("../assets/image.css");
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub title: String,
    pub source: String,
}
impl Picture {
    pub fn new(title: &str, source: &str) -> Self {
        Self {
            title: title.into(),
            source: source.into(),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Crop {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}
impl Crop {
    pub fn fits(self, width: u32, height: u32) -> bool {
        self.width > 0
            && self.height > 0
            && self.x.checked_add(self.width).is_some_and(|n| n <= width)
            && self.y.checked_add(self.height).is_some_and(|n| n <= height)
    }
    /// Preserve the aspect ratio after clockwise quarter turns.
    pub fn resized(self, turns: u8, width: u32) -> Option<(u32, u32)> {
        if self.width == 0 || self.height == 0 || width == 0 {
            return None;
        }
        let (w, h) = if turns % 2 == 1 {
            (self.height, self.width)
        } else {
            (self.width, self.height)
        };
        let out = (u64::from(width) * u64::from(h) + u64::from(w) / 2) / u64::from(w);
        Some((width, u32::try_from(out.max(1)).ok()?))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const C: Crop = Crop {
        x: 10,
        y: 10,
        width: 160,
        height: 90,
    };
    #[test]
    fn bounds() {
        assert!(C.fits(170, 100));
        assert!(!C.fits(160, 90));
        assert!(!Crop { x: u32::MAX, ..C }.fits(u32::MAX, 200))
    }
    #[test]
    fn resize() {
        assert_eq!(C.resized(1, 90), Some((90, 160)));
        assert_eq!(C.resized(2, 80), Some((80, 45)));
        assert_eq!(C.resized(0, 0), None)
    }
}
