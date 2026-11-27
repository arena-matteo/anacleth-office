//! Column widths and row heights, hidden rows and columns (GRD-FMT-011/012).
//!
//! Widths are kept in the file's unit (characters of the default font's maximum digit width,
//! padding included: the standard 8.43-character column is 9.140625), heights in points, so
//! files round-trip exactly; the interface converts to pixels. `None` means the default
//! (the sheet's default width, or a row that fits its content).

use super::address::Range;
use super::sheet::Sheet;
use serde::Serialize;
use std::collections::BTreeMap;

/// The reference's limits (GRD-FMT-011).
pub const MAX_COL_WIDTH: f64 = 255.0;
pub const MAX_ROW_HEIGHT: f64 = 409.0;
/// 8.43 characters with Calibri 11 (64 pixels)
pub const STANDARD_COL_WIDTH: f64 = 9.140625;
pub const STANDARD_ROW_HEIGHT: f64 = 15.0;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Dim {
    pub size: Option<f64>,
    /// Hidden by the user (GRD-FMT-012)
    pub hidden: bool,
    /// Hidden by the AutoFilter (GRD-DAT-004): rows only
    #[serde(skip)]
    pub filtered: bool,
}

impl Dim {
    fn is_default(&self) -> bool {
        self.size.is_none() && !self.hidden && !self.filtered
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dims {
    pub cols: BTreeMap<u32, Dim>,
    pub rows: BTreeMap<u32, Dim>,
    pub default_col_width: Option<f64>,
    pub default_row_height: Option<f64>,
    /// Merged areas (GRD-FMT-009): never overlapping, each at least two cells.
    pub merges: Vec<Range>,
    /// The AutoFilter (GRD-DAT-004): with the layout, so that its changes undo like it.
    pub filter: Option<super::data::AutoFilter>,
    /// Data validation rules (GRD-DAT-011), also undone with the layout.
    pub validations: Vec<super::validation::Validation>,
    /// Tables (GRD-TBL-001)
    pub tables: Vec<super::tables::Table>,
    /// Charts floating over the sheet (GRD-CHT-001)
    pub charts: Vec<super::charts::Chart>,
}

/// For the interface: [index, size or null, hidden].
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DimsView {
    pub default_col_width: f64,
    pub default_row_height: f64,
    pub cols: Vec<(u32, Option<f64>, bool)>,
    pub rows: Vec<(u32, Option<f64>, bool)>,
    /// [r1, c1, r2, c2] of each merged area
    pub merges: Vec<[u32; 4]>,
}

impl Dims {
    pub fn view(&self) -> DimsView {
        let list = |m: &BTreeMap<u32, Dim>| m.iter().map(|(i, d)| (*i, d.size, d.hidden || d.filtered)).collect();
        DimsView {
            default_col_width: self.default_col_width.unwrap_or(STANDARD_COL_WIDTH),
            default_row_height: self.default_row_height.unwrap_or(STANDARD_ROW_HEIGHT),
            cols: list(&self.cols),
            rows: list(&self.rows),
            merges: self.merges.iter().map(|g| [g.start.row, g.start.col, g.end.row, g.end.col]).collect(),
        }
    }
}

fn update(map: &mut BTreeMap<u32, Dim>, from: u32, to: u32, f: impl Fn(&mut Dim)) {
    for i in from..=to {
        let mut d = map.get(&i).cloned().unwrap_or_default();
        f(&mut d);
        if d.is_default() {
            map.remove(&i);
        } else {
            map.insert(i, d);
        }
    }
}

impl Sheet {
    pub fn dims(&self) -> &Dims {
        &self.dims
    }

    /// Dimensions read from a file.
    pub fn load_dims(&mut self, dims: Dims) {
        self.dims = dims;
    }

    /// Sets the width of columns `c1..=c2` (file units); None = default. 0 hides them.
    pub fn set_col_width(&mut self, range: Range, width: Option<f64>) -> Result<(), String> {
        if let Some(w) = width {
            if !(0.0..=MAX_COL_WIDTH + 1.0).contains(&w) {
                return Err(format!("column width out of range: {w}"));
            }
        }
        let before = self.dims.clone();
        update(&mut self.dims.cols, range.start.col, range.end.col, |d| match width {
            Some(w) if w == 0.0 => d.hidden = true,
            _ => {
                d.size = width;
                d.hidden = false;
            }
        });
        self.record_dims("width".into(), range, before);
        Ok(())
    }

    /// Sets the height of rows `r1..=r2` in points; None = fit the content. 0 hides them.
    pub fn set_row_height(&mut self, range: Range, height: Option<f64>) -> Result<(), String> {
        if let Some(h) = height {
            if !(0.0..=MAX_ROW_HEIGHT).contains(&h) {
                return Err(format!("row height out of range: {h}"));
            }
        }
        let before = self.dims.clone();
        update(&mut self.dims.rows, range.start.row, range.end.row, |d| match height {
            Some(h) if h == 0.0 => d.hidden = true,
            _ => {
                d.size = height;
                d.hidden = false;
            }
        });
        self.record_dims("height".into(), range, before);
        Ok(())
    }

    /// Hides or shows the columns (`cols`) or rows of the range (GRD-FMT-012).
    pub fn set_hidden(&mut self, range: Range, cols: bool, hidden: bool) {
        let before = self.dims.clone();
        let (map, from, to) = if cols {
            (&mut self.dims.cols, range.start.col, range.end.col)
        } else {
            (&mut self.dims.rows, range.start.row, range.end.row)
        };
        update(map, from, to, |d| d.hidden = hidden);
        let what = match (cols, hidden) {
            (true, true) => "hide_cols",
            (true, false) => "unhide_cols",
            (false, true) => "hide_rows",
            (false, false) => "unhide_rows",
        };
        self.record_dims(what.into(), range, before);
    }

    /// The sheet's default column width (file units); None = standard.
    pub fn set_default_col_width(&mut self, width: Option<f64>, range: Range) -> Result<(), String> {
        if let Some(w) = width {
            if !(0.0..=MAX_COL_WIDTH + 1.0).contains(&w) {
                return Err(format!("column width out of range: {w}"));
            }
        }
        let before = self.dims.clone();
        self.dims.default_col_width = width.filter(|w| *w != STANDARD_COL_WIDTH);
        self.record_dims("default_width".into(), range, before);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::address::{CellRef, Range};
    use super::super::sheet::Sheet;
    use super::*;

    fn cols(a: u32, b: u32) -> Range {
        Range::new(CellRef::new(0, a), CellRef::new(0, b))
    }
    fn rows(a: u32, b: u32) -> Range {
        Range::new(CellRef::new(a, 0), CellRef::new(b, 0))
    }

    #[test]
    fn widths_heights_hiding_and_undo() {
        let mut s = Sheet::new("x");
        s.set_col_width(cols(1, 2), Some(20.0)).unwrap();
        assert_eq!(s.dims().cols[&2].size, Some(20.0));
        s.set_row_height(rows(4, 4), Some(30.0)).unwrap();
        s.set_col_width(cols(2, 2), Some(0.0)).unwrap();
        assert!(s.dims().cols[&2].hidden && s.dims().cols[&2].size == Some(20.0), "hiding keeps the width");
        s.set_hidden(cols(0, 3), true, false);
        assert!(!s.dims().cols[&2].hidden);
        assert!(!s.dims().cols.contains_key(&0), "nothing stored for default columns");
        assert!(s.set_col_width(cols(0, 0), Some(300.0)).is_err());
        assert!(s.set_row_height(rows(0, 0), Some(-1.0)).is_err());
        s.undo(); // unhide
        assert!(s.dims().cols[&2].hidden);
        s.undo(); // hide
        s.undo(); // row height
        assert!(s.dims().rows.is_empty());
        s.redo();
        assert_eq!(s.dims().rows[&4].size, Some(30.0));
        assert_eq!(s.history.undo_label(), Some("height"));
        s.set_row_height(rows(4, 4), None).unwrap();
        assert!(s.dims().rows.is_empty());
        s.set_default_col_width(Some(12.0), cols(0, 0)).unwrap();
        assert_eq!(s.dims().view().default_col_width, 12.0);
        s.set_default_col_width(Some(STANDARD_COL_WIDTH), cols(0, 0)).unwrap();
        assert_eq!(s.dims().default_col_width, None);
    }
}
