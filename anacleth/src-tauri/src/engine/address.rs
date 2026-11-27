//! A1 references (GRD-FX-009/010). Rows and columns are 0-based internally.

pub const MAX_ROWS: u32 = 1_048_576;
pub const MAX_COLS: u32 = 16_384;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CellRef {
    pub row: u32,
    pub col: u32,
    pub row_abs: bool,
    pub col_abs: bool,
}

impl CellRef {
    pub fn new(row: u32, col: u32) -> Self {
        CellRef { row, col, row_abs: false, col_abs: false }
    }

    /// Parses "A1", "$B$3", "xfd1048576" (case-insensitive).
    pub fn parse(s: &str) -> Option<CellRef> {
        let b = s.as_bytes();
        let mut i = 0;
        let col_abs = b.first() == Some(&b'$');
        if col_abs {
            i += 1;
        }
        let col_start = i;
        while i < b.len() && b[i].is_ascii_alphabetic() {
            i += 1;
        }
        if i == col_start || i - col_start > 3 {
            return None;
        }
        let col = col_from_letters(&s[col_start..i])?;
        let row_abs = b.get(i) == Some(&b'$');
        if row_abs {
            i += 1;
        }
        let digits = &s[i..];
        if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) || digits.starts_with('0') {
            return None;
        }
        let row: u32 = digits.parse().ok()?;
        if row == 0 || row > MAX_ROWS {
            return None;
        }
        Some(CellRef { row: row - 1, col, row_abs, col_abs })
    }

    pub fn to_a1(&self) -> String {
        format!(
            "{}{}{}{}",
            if self.col_abs { "$" } else { "" },
            col_to_letters(self.col),
            if self.row_abs { "$" } else { "" },
            self.row + 1
        )
    }
}

pub fn col_from_letters(s: &str) -> Option<u32> {
    let mut n: u32 = 0;
    for c in s.bytes() {
        if !c.is_ascii_alphabetic() {
            return None;
        }
        n = n * 26 + (c.to_ascii_uppercase() - b'A' + 1) as u32;
    }
    if n == 0 || n > MAX_COLS { None } else { Some(n - 1) }
}

pub fn col_to_letters(col: u32) -> String {
    let mut n = col + 1;
    let mut out = Vec::new();
    while n > 0 {
        let r = (n - 1) % 26;
        out.push(b'A' + r as u8);
        n = (n - 1) / 26;
    }
    out.reverse();
    String::from_utf8(out).unwrap()
}

/// A rectangular range, normalized so that `start` is the top-left corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    pub start: CellRef,
    pub end: CellRef,
}

impl Range {
    pub fn new(a: CellRef, b: CellRef) -> Self {
        let start = CellRef { row: a.row.min(b.row), col: a.col.min(b.col), ..a };
        let end = CellRef { row: a.row.max(b.row), col: a.col.max(b.col), ..b };
        Range { start, end }
    }
    pub fn rows(&self) -> u32 {
        self.end.row - self.start.row + 1
    }
    pub fn cols(&self) -> u32 {
        self.end.col - self.start.col + 1
    }
    pub fn cells(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        (self.start.row..=self.end.row).flat_map(move |r| (self.start.col..=self.end.col).map(move |c| (r, c)))
    }
    pub fn contains(&self, row: u32, col: u32) -> bool {
        (self.start.row..=self.end.row).contains(&row) && (self.start.col..=self.end.col).contains(&col)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters() {
        assert_eq!(col_to_letters(0), "A");
        assert_eq!(col_to_letters(25), "Z");
        assert_eq!(col_to_letters(26), "AA");
        assert_eq!(col_to_letters(16383), "XFD");
        assert_eq!(col_from_letters("xfd"), Some(16383));
        assert_eq!(col_from_letters("XFE"), None);
    }

    #[test]
    fn parse_refs() {
        let r = CellRef::parse("$B$3").unwrap();
        assert_eq!((r.row, r.col, r.row_abs, r.col_abs), (2, 1, true, true));
        assert_eq!(CellRef::parse("a1").unwrap().to_a1(), "A1");
        assert!(CellRef::parse("A0").is_none());
        assert!(CellRef::parse("A01").is_none());
        assert!(CellRef::parse("A1048577").is_none());
        assert!(CellRef::parse("ABCD1").is_none());
    }
}
