//! Drag and drop uploads with previews and progress.
#![forbid(unsafe_code)]
pub const CSS: &str = include_str!("../assets/upload.css");
pub const JS: &str = include_str!("../assets/upload.js");
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Png,
    Jpeg,
    Pdf,
    Text,
}
impl Format {
    pub fn mime(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Pdf => "application/pdf",
            Self::Text => "text/plain",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Png => "PNG",
            Self::Jpeg => "JPEG",
            Self::Pdf => "PDF",
            Self::Text => "TXT",
        }
    }
    /// Identify common signatures for the demo. This is not a full file parser.
    pub fn detect(bytes: &[u8]) -> Option<Self> {
        if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            Some(Self::Png)
        } else if bytes.starts_with(&[255, 216, 255]) {
            Some(Self::Jpeg)
        } else if bytes.starts_with(b"%PDF-") {
            Some(Self::Pdf)
        } else if !bytes.is_empty() && !bytes.contains(&0) && std::str::from_utf8(bytes).is_ok() {
            Some(Self::Text)
        } else {
            None
        }
    }
}
#[derive(Clone, Debug)]
pub struct Policy {
    max_bytes: usize,
    max_files: usize,
    allowed: Vec<Format>,
}
#[derive(Debug, PartialEq, Eq)]
pub enum UploadError {
    Empty,
    TooLarge,
    Unsupported,
    InvalidPolicy,
}
impl Policy {
    pub fn new(
        max_bytes: usize,
        max_files: usize,
        allowed: Vec<Format>,
    ) -> Result<Self, UploadError> {
        if max_bytes == 0 || max_files == 0 || allowed.is_empty() {
            return Err(UploadError::InvalidPolicy);
        }
        Ok(Self {
            max_bytes,
            max_files,
            allowed,
        })
    }
    pub fn max_bytes(&self) -> usize {
        self.max_bytes
    }
    pub fn max_files(&self) -> usize {
        self.max_files
    }
    pub fn accept(&self) -> String {
        self.allowed
            .iter()
            .map(|f| f.mime())
            .collect::<Vec<_>>()
            .join(",")
    }
    pub fn labels(&self) -> String {
        self.allowed
            .iter()
            .map(|f| f.label())
            .collect::<Vec<_>>()
            .join(", ")
    }
    pub fn check(&self, bytes: &[u8]) -> Result<Format, UploadError> {
        if bytes.is_empty() {
            return Err(UploadError::Empty);
        }
        if bytes.len() > self.max_bytes {
            return Err(UploadError::TooLarge);
        }
        Format::detect(bytes)
            .filter(|f| self.allowed.contains(f))
            .ok_or(UploadError::Unsupported)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limits() {
        let p = Policy::new(3, 1, vec![Format::Text]).unwrap();
        assert_eq!(p.check(b"abc"), Ok(Format::Text));
        assert_eq!(p.check(b""), Err(UploadError::Empty));
        assert_eq!(p.check(b"abcd"), Err(UploadError::TooLarge));
        assert_eq!(p.check(b"\0"), Err(UploadError::Unsupported))
    }
    #[test]
    fn signatures() {
        let p = Policy::new(100, 2, vec![Format::Jpeg, Format::Png]).unwrap();
        assert_eq!(p.check(b"%PDF-1.4"), Err(UploadError::Unsupported));
        assert_eq!(p.check(b"\x89PNG\r\n\x1a\n"), Ok(Format::Png));
        assert_eq!(p.check(&[255, 216, 255]), Ok(Format::Jpeg))
    }
    #[test]
    fn config() {
        assert!(Policy::new(0, 1, vec![Format::Text]).is_err());
        assert!(Policy::new(10, 1, vec![]).is_err())
    }
}
