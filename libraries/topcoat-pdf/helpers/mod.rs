//! Read, search and annotate PDFs in your browser.
pub const JS: &str = include_str!("../assets/pdf.js");
pub const CSS: &str = include_str!("../assets/pdf.css");
pub const PDFJS: &str = include_str!("../assets/reader.mjs");
pub const WORKER: &str = include_str!("../assets/worker.mjs");
pub const WRITER: &str = include_str!("../assets/writer.mjs");
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    pub title: String,
    pub url: String,
}
impl Document {
    pub fn new(title: &str, url: &str) -> Self {
        Self {
            title: title.into(),
            url: url.into(),
        }
    }
}
/// A note anchored to a point in the displayed page, measured from the top left.
#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub page: usize,
    pub x: f64,
    pub y: f64,
    pub text: String,
}
impl Note {
    pub fn new(page: usize, x: f64, y: f64, text: &str) -> Option<Self> {
        (page > 0
            && (0.0..=1.0).contains(&x)
            && (0.0..=1.0).contains(&y)
            && !text.trim().is_empty())
        .then(|| Self {
            page,
            x,
            y,
            text: text.into(),
        })
    }
    pub fn position(&self, width: f64, height: f64) -> (f64, f64) {
        (self.x * width, self.y * height)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resize() {
        assert_eq!(
            Note::new(1, 0.5, 0.25, "Ok").unwrap().position(600., 800.),
            (300., 200.)
        )
    }
    #[test]
    fn invalid() {
        assert!(Note::new(0, 0., 1., "a").is_none());
        assert!(Note::new(1, f64::NAN, 0., "a").is_none());
        assert!(Note::new(1, 1., 1., " ").is_none())
    }
}
