//! Interactive maps with clustered geographic markers.
#![forbid(unsafe_code)]
pub const CSS: &str = include_str!("../assets/map.css");
pub const JS: &str = include_str!("../assets/map.js");
/// Natural Earth 1:110m land projected onto a 1080 by 540 canvas.
pub const LAND: &str = include_str!("../assets/land.txt");
#[derive(Debug, Clone)]
pub struct Marker {
    pub label: String,
    pub detail: String,
    lat: f64,
    lon: f64,
}
impl Marker {
    pub fn new(label: &str, detail: &str, lat: f64, lon: f64) -> Result<Self, &'static str> {
        if label.trim().is_empty()
            || !(-90.0..=90.0).contains(&lat)
            || !(-180.0..=180.0).contains(&lon)
        {
            return Err("Expected a label and valid latitude and longitude");
        }
        Ok(Self {
            label: label.into(),
            detail: detail.into(),
            lat,
            lon,
        })
    }
    pub fn project(&self) -> (f64, f64) {
        ((self.lon + 180.) * 3., (90. - self.lat) * 3.)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projection() {
        for (lat, lon, p) in [
            (90., -180., (0., 0.)),
            (0., 0., (540., 270.)),
            (-90., 180., (1080., 540.)),
        ] {
            assert_eq!(Marker::new("A", "", lat, lon).unwrap().project(), p)
        }
    }
    #[test]
    fn invalid() {
        for (lat, lon) in [(91., 0.), (0., -181.), (f64::NAN, 0.), (0., f64::INFINITY)] {
            assert!(Marker::new("A", "", lat, lon).is_err())
        }
    }
}
