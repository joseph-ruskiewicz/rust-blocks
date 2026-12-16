//! Editable spreadsheets with formulas and CSV import and export.
#![forbid(unsafe_code)]
pub const CSS: &str = include_str!("../assets/sheet.css");
pub const JS: &str = include_str!("../assets/sheet.js");
pub const MAX_ROWS: usize = 500;
pub const MAX_COLS: usize = 26;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    rows: Vec<Vec<String>>,
}
#[derive(Debug, PartialEq, Eq)]
pub enum SheetError {
    Size,
    Address,
}
impl Sheet {
    pub fn new(mut rows: Vec<Vec<String>>) -> Result<Self, SheetError> {
        let width = rows.iter().map(Vec::len).max().unwrap_or(0);
        if !(1..=MAX_COLS).contains(&width) || rows.len() > MAX_ROWS {
            return Err(SheetError::Size);
        }
        for row in &mut rows {
            row.resize(width, String::new())
        }
        Ok(Self { rows })
    }
    pub fn rows(&self) -> &[Vec<String>] {
        &self.rows
    }
    pub fn columns(&self) -> usize {
        self.rows[0].len()
    }
    pub fn get(&self, address: &str) -> Option<&str> {
        let (r, c) = position(address)?;
        self.rows.get(r)?.get(c).map(String::as_str)
    }
    pub fn set(&mut self, address: &str, value: impl Into<String>) -> Result<(), SheetError> {
        let (r, c) = position(address).ok_or(SheetError::Address)?;
        *self
            .rows
            .get_mut(r)
            .and_then(|row| row.get_mut(c))
            .ok_or(SheetError::Address)? = value.into();
        Ok(())
    }
}
pub fn position(address: &str) -> Option<(usize, usize)> {
    let (&letter, digits) = address.as_bytes().split_first()?;
    if !letter.is_ascii_alphabetic()
        || digits.first() == Some(&b'0')
        || !digits.iter().all(u8::is_ascii_digit)
    {
        return None;
    }
    let row = address[1..].parse::<usize>().ok()?;
    (1..=MAX_ROWS)
        .contains(&row)
        .then(|| (row - 1, (letter.to_ascii_uppercase() - b'A') as usize))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn addresses() {
        assert_eq!(position("z500"), Some((499, 25)));
        for a in ["é1", "A0", "A01", "AA1", "A501", "!", ""] {
            assert_eq!(position(a), None)
        }
    }
    #[test]
    fn edit() {
        let mut s = Sheet::new(vec![vec!["Hi".into()], vec!["".into(), "".into()]]).unwrap();
        assert_eq!(s.get("B1"), Some(""));
        s.set("B2", "=B1").unwrap();
        assert_eq!(s.get("b2"), Some("=B1"));
        assert!(s.set("C1", "bad").is_err())
    }
    #[test]
    fn bounds() {
        assert_eq!(Sheet::new(vec![]), Err(SheetError::Size));
        assert!(Sheet::new(vec![vec![String::new(); 27]]).is_err())
    }
}
