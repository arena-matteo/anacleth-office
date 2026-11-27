//! AutoFill and Fill Down/Right/Up/Left (GRD-CEL-008, GRD-CEL-010): the cells of a source
//! block repeated or continued over a larger block in one direction. Numbers continue their
//! trend, dates step by day and times by hour, text ending in a number counts on, days and
//! months continue in their list; anything else is copied over again, formulas with their
//! relative references moved (GRD-FX-010). Formats come along.

use super::address::{CellRef, Range};
use super::clipboard::{Pasted, cell_from_input, with_formula};
use super::numfmt::{self, Shows};
use super::parser;
use super::sheet::{Sheet, invariant_input};
use super::value::Value;
use serde::Deserialize;
use std::collections::BTreeSet;

type Key = (u32, u32);

/// Auto: series where the source suggests one (a single plain number is copied); Copy: never
/// a series; Series: also a single number counts on (Ctrl while dragging).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum FillMode {
    Auto,
    Copy,
    Series,
}

// Lists that continue (GRD-CEL-008): English and Italian, short and long.
const LISTS: &[&[&str]] = &[
    &["sun", "mon", "tue", "wed", "thu", "fri", "sat"],
    &["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"],
    &["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"],
    &["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"],
    &["dom", "lun", "mar", "mer", "gio", "ven", "sab"],
    &["domenica", "lunedì", "martedì", "mercoledì", "giovedì", "venerdì", "sabato"],
    &["gen", "feb", "mar", "apr", "mag", "giu", "lug", "ago", "set", "ott", "nov", "dic"],
    &["gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno", "luglio", "agosto", "settembre", "ottobre", "novembre", "dicembre"],
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Case {
    Lower,
    Upper,
    Title,
}

fn case_of(s: &str) -> Case {
    if s.chars().any(char::is_alphabetic) && s.chars().filter(|c| c.is_alphabetic()).all(char::is_uppercase) && s.chars().count() > 1 {
        Case::Upper
    } else if s.chars().next().is_some_and(char::is_uppercase) {
        Case::Title
    } else {
        Case::Lower
    }
}

fn with_case(s: &str, case: Case) -> String {
    match case {
        Case::Lower => s.to_string(),
        Case::Upper => s.to_uppercase(),
        Case::Title => {
            let mut c = s.chars();
            c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
        }
    }
}

/// What a source cell is, for finding a series.
#[derive(Clone, Debug)]
enum Item {
    /// A plain number (not a formula); what its format shows
    Number(f64, Shows),
    /// Text ending in a whole number: prefix, number, digits (for leading zeros)
    Counted(String, i64, usize),
    /// An entry of a list: list, position, case
    Listed(usize, usize, Case),
    Other,
}

fn item(sheet: &Sheet, k: Key) -> Item {
    let Some(cell) = sheet.cells.get(&k) else { return Item::Other };
    if cell.formula.is_some() {
        return Item::Other;
    }
    match &cell.value {
        Value::Number(n) => Item::Number(*n, numfmt::shows(sheet.format_of(k.0, k.1), sheet.locale)),
        Value::Text(t) => {
            let low = t.to_lowercase();
            if let Some((l, i)) = LISTS.iter().enumerate().find_map(|(l, list)| list.iter().position(|x| *x == low).map(|i| (l, i))) {
                return Item::Listed(l, i, case_of(t));
            }
            let digits: String = t.chars().rev().take_while(char::is_ascii_digit).collect::<Vec<_>>().into_iter().rev().collect();
            if digits.is_empty() || digits.len() == t.len() || digits.len() > 15 {
                return Item::Other;
            }
            Item::Counted(t[..t.len() - digits.len()].to_string(), digits.parse().unwrap_or(0), digits.len())
        }
        _ => Item::Other,
    }
}

/// The straight line through the values (least squares, as the reference fits a trend):
/// value at position i = a + b·i.
fn trend(values: &[f64]) -> (f64, f64) {
    let n = values.len() as f64;
    if values.len() < 2 {
        return (values.first().copied().unwrap_or(0.0), 0.0);
    }
    let mean_x = (n - 1.0) / 2.0;
    let mean_y = values.iter().sum::<f64>() / n;
    let (mut sxy, mut sxx) = (0.0, 0.0);
    for (i, y) in values.iter().enumerate() {
        let dx = i as f64 - mean_x;
        sxy += dx * (y - mean_y);
        sxx += dx * dx;
    }
    let b = sxy / sxx;
    (mean_y - b * mean_x, b)
}

/// Removes binary noise (0.1+0.2) from a computed value.
fn tidy(x: f64) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let digits = 15 - x.abs().log10().ceil() as i32;
    if digits <= 0 {
        return x;
    }
    let f = 10f64.powi(digits.min(15));
    (x * f).round() / f
}

/// How a line of the source continues: the invariant input of the cell at position `j`
/// (0 = first source cell, negative = before it), or None to repeat the source.
enum Series {
    Linear(f64, f64),
    Counted(String, f64, f64, usize),
    Listed(usize, i64, i64, Case),
}

fn series_of(items: &[Item], mode: FillMode) -> Option<Series> {
    if mode == FillMode::Copy || items.is_empty() {
        return None;
    }
    let k = items.len();
    if items.iter().all(|i| matches!(i, Item::Number(..))) {
        let nums: Vec<f64> = items.iter().map(|i| if let Item::Number(n, _) = i { *n } else { 0.0 }).collect();
        if k >= 2 {
            let (a, b) = trend(&nums);
            return Some(Series::Linear(a, b));
        }
        let Item::Number(n, shows) = items[0] else { return None };
        return match (shows, mode) {
            (Shows::Date, _) => Some(Series::Linear(n, 1.0)),
            (Shows::Time, _) => Some(Series::Linear(n, 1.0 / 24.0)),
            (_, FillMode::Series) => Some(Series::Linear(n, 1.0)),
            _ => None,
        };
    }
    if let Item::Counted(prefix, _, width) = &items[0] {
        let same = items.iter().all(|i| matches!(i, Item::Counted(p, _, _) if p == prefix));
        if same {
            let nums: Vec<f64> = items.iter().map(|i| if let Item::Counted(_, n, _) = i { *n as f64 } else { 0.0 }).collect();
            let (a, b) = if k == 1 { (nums[0], 1.0) } else { trend(&nums) };
            return Some(Series::Counted(prefix.clone(), a, b, *width));
        }
    }
    if let Item::Listed(list, first, case) = items[0] {
        let positions: Option<Vec<usize>> = items.iter().map(|i| if let Item::Listed(l, p, _) = i { (*l == list).then_some(*p) } else { None }).collect();
        if let Some(p) = positions {
            let len = LISTS[list].len() as i64;
            let step = if k == 1 { 1 } else { (p[1] as i64 - p[0] as i64).rem_euclid(len) };
            // Only a constant step continues; otherwise the entries repeat
            let constant = p.windows(2).all(|w| (w[1] as i64 - w[0] as i64).rem_euclid(len) == step);
            return constant.then_some(Series::Listed(list, first as i64, step, case));
        }
    }
    None
}

fn series_input(s: &Series, j: i64) -> String {
    match s {
        Series::Linear(a, b) => invariant_input(&Value::Number(tidy(a + b * j as f64))),
        Series::Counted(prefix, a, b, width) => {
            let n = (a + b * j as f64).round().abs() as i64;
            format!("{prefix}{n:0width$}")
        }
        Series::Listed(list, first, step, case) => {
            let len = LISTS[*list].len() as i64;
            with_case(LISTS[*list][(first + step * j).rem_euclid(len) as usize], *case)
        }
    }
}

impl Sheet {
    /// Fills `target` from `src` (a block at one end of it, same width or height). Errors:
    /// "BAD" (not an extension of the source), "MERGE" (a merged area in the way).
    pub fn fill(&mut self, src: Range, target: Range, mode: FillMode) -> Result<Pasted, String> {
        let vertical = target.cols() == src.cols() && target.start.col == src.start.col && target.rows() > src.rows();
        let horizontal = target.rows() == src.rows() && target.start.row == src.start.row && target.cols() > src.cols();
        if !(vertical || horizontal) || !(target.contains(src.start.row, src.start.col) && target.contains(src.end.row, src.end.col)) {
            return Err("BAD".into());
        }
        let forward = if vertical { target.start.row == src.start.row } else { target.start.col == src.start.col };
        let new_cells: Vec<Key> = target.cells().filter(|&(r, c)| !src.contains(r, c)).collect();
        if self.dims.merges.iter().any(|m| new_cells.iter().any(|&(r, c)| m.contains(r, c))) {
            return Err("MERGE".into());
        }
        let before = self.capture(&new_cells);
        let k = if vertical { src.rows() } else { src.cols() } as i64;
        let lines = if vertical { src.cols() } else { src.rows() };
        for line in 0..lines {
            // The source cells of this line, in order, and how they continue
            let at = |i: i64| -> Key {
                if vertical { ((src.start.row as i64 + i) as u32, src.start.col + line) } else { (src.start.row + line, (src.start.col as i64 + i) as u32) }
            };
            let items: Vec<Item> = (0..k).map(|i| item(self, at(i))).collect();
            let series = series_of(&items, mode);
            let positions: Vec<i64> = if forward { (k..k + (if vertical { target.rows() } else { target.cols() }) as i64 - k).collect() } else { (1..=(if vertical { target.rows() } else { target.cols() }) as i64 - k).map(|d| -d).collect() };
            for j in positions {
                let dest = at(j);
                let from = at(j.rem_euclid(k));
                let cell = match &series {
                    Some(s) => cell_from_input(series_input(s, j)),
                    None => self.cells.get(&from).cloned().map(|c| match &c.formula {
                        Some(f) => with_formula(&c, parser::shift(f, dest.0 as i64 - from.0 as i64, dest.1 as i64 - from.1 as i64)),
                        None => c,
                    }),
                };
                match self.formats.get(&from).cloned() {
                    Some(f) => self.formats.insert(dest, f),
                    None => self.formats.remove(&dest),
                };
                match self.styles.get(&from).cloned() {
                    Some(st) => self.styles.insert(dest, st),
                    None => self.styles.remove(&dest),
                };
                self.place(dest, cell);
            }
        }
        let dirty = self.dirty_with_volatile(&new_cells);
        self.recalc(&dirty);
        self.record("fill".into(), target, before);
        let mut shown: BTreeSet<Key> = new_cells.into_iter().collect();
        shown.extend(dirty);
        Ok(Pasted { range: target, cells: shown.into_iter().map(|(r, c)| self.view(r, c)).collect() })
    }

    /// Clear (GRD-CEL-019): "contents", "formats" (number formats, styles, merged areas and
    /// conditional formatting of the cells) or "all". One undo step.
    pub fn clear_parts(&mut self, range: Range, what: &str) -> Vec<super::sheet::CellView> {
        if what == "contents" {
            return self.clear(range);
        }
        let mut keys: BTreeSet<Key> = self.formats.keys().chain(self.styles.keys()).copied().filter(|&(r, c)| range.contains(r, c)).collect();
        if what == "all" {
            keys.extend(self.cells.keys().copied().filter(|&(r, c)| range.contains(r, c)));
        }
        let keys: Vec<Key> = keys.into_iter().collect();
        let before = self.capture(&keys);
        let dims_before = self.dims.clone();
        let cf_before = self.cf.clone();
        for k in &keys {
            self.formats.remove(k);
            self.styles.remove(k);
            if what == "all" {
                self.place(*k, None);
            }
        }
        self.dims.merges.retain(|m| !super::merge::overlaps(m, &range));
        self.cf = super::condfmt::trim_rules(&self.cf, &range);
        let dirty = self.dirty_with_volatile(&keys);
        self.recalc(&dirty);
        self.record_edit(format!("clear_{what}"), range, before, Some(dims_before), Some(cf_before));
        let mut shown: BTreeSet<Key> = keys.into_iter().collect();
        shown.extend(dirty);
        shown.into_iter().map(|(r, c)| self.view(r, c)).collect()
    }
}

/// The block the fill handle's double-click fills: down from `src` as far as the column
/// next to it (left, else right) has data, without crossing data under the source.
pub fn double_click_target(sheet: &Sheet, src: Range) -> Option<Range> {
    let filled = |r: u32, c: u32| sheet.cells.get(&(r, c)).is_some_and(|x| !x.input.is_empty());
    let next_to = [src.start.col.checked_sub(1), Some(src.end.col + 1)];
    for c in next_to.into_iter().flatten() {
        if !filled(src.end.row + 1, c) && !filled(src.end.row, c) {
            continue;
        }
        let mut end = src.end.row;
        while filled(end + 1, c) && end + 1 < super::address::MAX_ROWS {
            end += 1;
        }
        if end > src.end.row {
            return Some(Range::new(src.start, CellRef::new(end, src.end.col)));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::super::sheet::a1;
    use super::*;

    fn r(a: &str, b: &str) -> Range {
        let (x, y) = (a1(a), a1(b));
        Range::new(CellRef::new(x.0, x.1), CellRef::new(y.0, y.1))
    }
    fn sheet(entries: &[(&str, &str)]) -> Sheet {
        let mut s = Sheet::new("S");
        for (at, v) in entries {
            let (row, col) = a1(at);
            s.set(row, col, v).unwrap();
        }
        s
    }
    fn shown(s: &Sheet, a: &str, b: &str) -> Vec<String> {
        r(a, b).cells().map(|(row, col)| s.view(row, col).display).collect()
    }

    #[test]
    fn numbers_copy_alone_and_continue_in_twos() {
        let mut s = sheet(&[("A1", "5"), ("B1", "1"), ("B2", "3"), ("C1", "0.1"), ("C2", "0.2")]);
        s.fill(r("A1", "A1"), r("A1", "A4"), FillMode::Auto).unwrap();
        assert_eq!(shown(&s, "A1", "A4"), ["5", "5", "5", "5"]);
        s.fill(r("A1", "A1"), r("A1", "A4"), FillMode::Series).unwrap();
        assert_eq!(shown(&s, "A1", "A4"), ["5", "6", "7", "8"]);
        s.fill(r("B1", "B2"), r("B1", "B5"), FillMode::Auto).unwrap();
        assert_eq!(shown(&s, "B1", "B5"), ["1", "3", "5", "7", "9"]);
        s.fill(r("C1", "C2"), r("C1", "C5"), FillMode::Auto).unwrap();
        assert_eq!(shown(&s, "C1", "C5"), ["0.1", "0.2", "0.3", "0.4", "0.5"], "no binary noise");
        assert_eq!(s.fill(r("B1", "B2"), r("B1", "B2"), FillMode::Auto).err().as_deref(), Some("BAD"));
        // Upwards: the series goes back
        let mut u = sheet(&[("A5", "10"), ("A6", "20")]);
        u.fill(r("A5", "A6"), r("A3", "A6"), FillMode::Auto).unwrap();
        assert_eq!(shown(&u, "A3", "A6"), ["-10", "0", "10", "20"]);
        assert_eq!(u.history.undo_label(), Some("fill"));
    }

    #[test]
    fn dates_text_with_numbers_and_lists() {
        let mut s = sheet(&[("A1", "2026-11-20"), ("B1", "Item 1"), ("C1", "lunedì"), ("D1", "JAN"), ("E1", "Lot 007"), ("F1", "x"), ("F2", "y")]);
        s.fill(r("A1", "E1"), r("A1", "E4"), FillMode::Auto).unwrap();
        s.fill(r("F1", "F2"), r("F1", "F4"), FillMode::Auto).unwrap();
        let col = |c: &str| shown(&s, &format!("{c}1"), &format!("{c}4"));
        let (Value::Number(d0), Value::Number(d3)) = (s.cells[&(0, 0)].value.clone(), s.cells[&(3, 0)].value.clone()) else { panic!("not dates") };
        assert_eq!(d3 - d0, 3.0, "dates step by day");
        assert_eq!(s.format_of(3, 0), s.format_of(0, 0), "and keep their format");
        assert_eq!(col("B"), ["Item 1", "Item 2", "Item 3", "Item 4"]);
        assert_eq!(col("C"), ["lunedì", "martedì", "mercoledì", "giovedì"]);
        assert_eq!(col("D"), ["JAN", "FEB", "MAR", "APR"]);
        assert_eq!(col("E"), ["Lot 007", "Lot 008", "Lot 009", "Lot 010"]);
        assert_eq!(col("F"), ["x", "y", "x", "y"], "other text repeats");
        // Months wrap around
        let mut m = sheet(&[("A1", "Novembre")]);
        m.fill(r("A1", "A1"), r("A1", "A4"), FillMode::Auto).unwrap();
        assert_eq!(shown(&m, "A1", "A4"), ["Novembre", "Dicembre", "Gennaio", "Febbraio"]);
    }

    #[test]
    fn formulas_and_formats_are_copied_with_relative_references() {
        let mut s = sheet(&[("A1", "1"), ("A2", "2"), ("A3", "3"), ("B1", "=A1*2")]);
        s.set_format(r("B1", "B1"), "0.00");
        s.fill(r("B1", "B1"), r("B1", "B3"), FillMode::Auto).unwrap();
        assert_eq!(s.view(2, 1).input, "=A3*2");
        assert_eq!(shown(&s, "B1", "B3"), ["2.00", "4.00", "6.00"]);
        // Right, with Copy: numbers do not count on
        let mut h = sheet(&[("A1", "1"), ("B1", "2")]);
        h.fill(r("A1", "B1"), r("A1", "E1"), FillMode::Copy).unwrap();
        assert_eq!(shown(&h, "A1", "E1"), ["1", "2", "1", "2", "1"]);
    }

    #[test]
    fn clear_parts_and_double_click() {
        let mut s = sheet(&[("A1", "1"), ("A2", "2"), ("A3", "3"), ("B1", "x")]);
        s.set_format(r("A1", "A3"), "0.00");
        s.clear_parts(r("A1", "A2"), "formats");
        assert_eq!(shown(&s, "A1", "A3"), ["1", "2", "3.00"]);
        s.clear_parts(r("A3", "A3"), "all");
        assert_eq!(shown(&s, "A3", "A3"), [""]);
        s.undo();
        assert_eq!(shown(&s, "A3", "A3"), ["3.00"]);
        assert_eq!(double_click_target(&s, r("B1", "B1")), Some(r("B1", "B3")), "down as far as column A goes");
        assert_eq!(double_click_target(&s, r("D1", "D1")), None);
    }
}
