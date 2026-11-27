//! Inserting and deleting cells, rows and columns (GRD-CEL-017) and the reference adjustment
//! it needs (GRD-FX-011): cells, formats, styles, sizes, merged areas and conditional
//! formatting move; references to the moved cells follow, ranges spanning the edit grow or
//! shrink, references to deleted cells become #REF!.
//!
//! Every edit is one shift along an axis: rows (insert/delete rows, shift cells down/up) or
//! columns. Whole rows or columns move everything; shifting cells moves only the band of
//! columns (or rows) of the selection, and a range is adjusted only when it lies inside that
//! band, as in the reference.

use super::address::{CellRef, MAX_COLS, MAX_ROWS, Range};
use super::clipboard::{Pasted, with_formula};
use super::condfmt::Rule;
use super::parser::{self, Expr};
use super::sheet::Sheet;
use super::value::ErrorKind;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

type Key = (u32, u32);

/// What the user asked for, on the selection.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum StructKind {
    InsertRows,
    InsertCols,
    ShiftDown,
    ShiftRight,
    DeleteRows,
    DeleteCols,
    ShiftUp,
    ShiftLeft,
}

/// One shift: along rows (`rows`) or columns, inserting or deleting `n` lines from `at`;
/// `band` limits it to some columns (rows) of the other axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shift {
    pub rows: bool,
    pub insert: bool,
    pub at: u32,
    pub n: u32,
    pub band: Option<(u32, u32)>,
}

/// Where a cell goes.
#[derive(Debug, PartialEq)]
pub enum Moved {
    Same,
    To(Key),
    Gone,
}

impl Shift {
    pub fn of(kind: StructKind, sel: Range) -> Shift {
        use StructKind::*;
        let (r1, c1, r2, c2) = (sel.start.row, sel.start.col, sel.end.row, sel.end.col);
        let rows = matches!(kind, InsertRows | ShiftDown | DeleteRows | ShiftUp);
        let insert = matches!(kind, InsertRows | InsertCols | ShiftDown | ShiftRight);
        let band = match kind {
            ShiftDown | ShiftUp => Some((c1, c2)),
            ShiftRight | ShiftLeft => Some((r1, r2)),
            _ => None,
        };
        let (at, n) = if rows { (r1, r2 - r1 + 1) } else { (c1, c2 - c1 + 1) };
        Shift { rows, insert, at, n, band }
    }

    fn max(&self) -> u32 {
        if self.rows { MAX_ROWS } else { MAX_COLS }
    }

    /// (index along the axis, index across it)
    fn split(&self, (r, c): Key) -> (u32, u32) {
        if self.rows { (r, c) } else { (c, r) }
    }

    fn join(&self, along: u32, across: u32) -> Key {
        if self.rows { (along, across) } else { (across, along) }
    }

    fn in_band(&self, lo: u32, hi: u32) -> bool {
        self.band.is_none_or(|(a, b)| lo >= a && hi <= b)
    }

    /// The new place of a cell.
    pub fn cell(&self, k: Key) -> Moved {
        let (i, x) = self.split(k);
        if !self.in_band(x, x) || i < self.at {
            return Moved::Same;
        }
        if self.insert {
            let j = i as u64 + self.n as u64;
            if j >= self.max() as u64 { Moved::Gone } else { Moved::To(self.join(j as u32, x)) }
        } else if i < self.at + self.n {
            Moved::Gone
        } else {
            Moved::To(self.join(i - self.n, x))
        }
    }

    /// The new extent of [s, e] along the axis; None when every line of it is deleted.
    fn span(&self, s: u32, e: u32) -> Option<(u32, u32)> {
        let (at, n) = (self.at, self.n);
        if self.insert {
            let mv = |i: u32| (i as u64 + n as u64).min(self.max() as u64 - 1) as u32;
            return Some(if s >= at { (mv(s), mv(e)) } else if e >= at { (s, mv(e)) } else { (s, e) });
        }
        let last = at + n - 1;
        if s > last {
            Some((s - n, e - n))
        } else if e < at {
            Some((s, e))
        } else if s >= at && e <= last {
            None
        } else {
            Some((s.min(at), if e <= last { at - 1 } else { e - n }))
        }
    }

    /// The new extent of a range (cells or rule areas); None when it is deleted. A range
    /// across the band's edge is left as it is.
    pub fn range(&self, g: &Range) -> Option<Range> {
        let (s, x1) = self.split((g.start.row, g.start.col));
        let (e, x2) = self.split((g.end.row, g.end.col));
        if !self.in_band(x1, x2) {
            return Some(*g);
        }
        let (s2, e2) = self.span(s, e)?;
        let (a, b) = (self.join(s2, x1), self.join(e2, x2));
        Some(Range { start: CellRef { row: a.0, col: a.1, ..g.start }, end: CellRef { row: b.0, col: b.1, ..g.end } })
    }

    /// A reference (`Ref` or `Range`) of the edited sheet, adjusted; #REF! when deleted.
    pub fn reference(&self, e: &Expr) -> Option<Expr> {
        match e {
            Expr::Ref(r) => Some(match self.cell((r.row, r.col)) {
                Moved::Same => return None,
                Moved::To((row, col)) => Expr::Ref(CellRef { row, col, ..*r }),
                Moved::Gone => Expr::Error(ErrorKind::Ref),
            }),
            Expr::Range(g) => {
                let moved = self.range(g);
                if moved.as_ref() == Some(g) {
                    return None;
                }
                Some(moved.map(Expr::Range).unwrap_or(Expr::Error(ErrorKind::Ref)))
            }
            _ => None,
        }
    }

    /// A formula of the edited sheet (`own` = its name: qualified references to it count too).
    pub fn formula(&self, f: &Expr, own: &str) -> Expr {
        parser::map_refs(f, &|q, e| match q {
            None => self.reference(e),
            Some(n) if parser::same_sheet(n, own) => self.reference(e).map(|x| match x {
                Expr::Error(k) => Expr::Error(k),
                moved => Expr::OnSheet(n.to_string(), Box::new(moved)),
            }),
            _ => None,
        })
    }

    /// A formula of another sheet: only references naming the edited sheet change.
    pub fn formula_elsewhere(&self, q: Option<&str>, e: &Expr, edited: &str) -> Option<Expr> {
        let n = q.filter(|n| parser::same_sheet(n, edited))?;
        Some(match self.reference(e)? {
            Expr::Error(k) => Expr::Error(k),
            moved => Expr::OnSheet(n.to_string(), Box::new(moved)),
        })
    }
}

impl Sheet {
    /// Refusals: "FULL" (inserting would push content off the sheet), "MERGE" (the edit would
    /// split a merged area).
    fn check_shift(&self, s: &Shift) -> Result<(), String> {
        if s.insert {
            let limit = s.max() - s.n;
            let keys = self.cells.keys().chain(self.formats.keys()).chain(self.styles.keys());
            for k in keys {
                let (i, x) = s.split(*k);
                if i >= limit && s.in_band(x, x) {
                    return Err("FULL".into());
                }
            }
        }
        for m in &self.dims.merges {
            let (i1, x1) = s.split((m.start.row, m.start.col));
            let (i2, x2) = s.split((m.end.row, m.end.col));
            if let Some((lo, hi)) = s.band {
                // A merged area reached by the shift must lie inside the band
                let crosses = x1 <= hi && x2 >= lo && !(x1 >= lo && x2 <= hi);
                if crosses && i2 >= s.at {
                    return Err("MERGE".into());
                }
                // Deleting part of a merged area inside the band
                if !s.insert && s.in_band(x1, x2) {
                    let last = s.at + s.n - 1;
                    let touches = i1 <= last && i2 >= s.at;
                    let inside = i1 >= s.at && i2 <= last;
                    if touches && !inside {
                        return Err("MERGE".into());
                    }
                }
                // Inserting inside a merged area in a band would split it
                if s.insert && s.in_band(x1, x2) && i1 < s.at && i2 >= s.at {
                    return Err("MERGE".into());
                }
            }
        }
        Ok(())
    }

    /// Inserts or deletes on this sheet as one undo step. Returns the cells to redraw (the
    /// caller redraws the whole sheet) and the selection afterwards.
    pub fn restructure(&mut self, kind: StructKind, sel: Range) -> Result<Pasted, String> {
        let s = Shift::of(kind, sel);
        self.check_shift(&s)?;
        let own = self.name.clone();

        let all: BTreeSet<Key> = self.cells.keys().chain(self.formats.keys()).chain(self.styles.keys()).copied().collect();
        let moves: Vec<(Key, Moved)> = all.iter().map(|k| (*k, s.cell(*k))).filter(|(_, m)| *m != Moved::Same).collect();
        // Formulas whose text changes (by their key before the edit)
        let rewritten: Vec<(Key, Expr)> = self
            .cells
            .iter()
            .filter_map(|(k, c)| {
                let f = c.formula.as_ref()?;
                let g = s.formula(f, &own);
                (&g != f).then_some((*k, g))
            })
            .collect();
        // Inserted whole rows or columns take the formats of the line before (as the reference's
        // "Format Same As Above")
        let mut inherited: Vec<(Key, Option<String>, Option<super::style::Style>)> = Vec::new();
        if s.insert && s.band.is_none() && s.at > 0 {
            let from = s.at - 1;
            let line: Vec<u32> = all.iter().filter(|k| s.split(**k).0 == from).map(|k| s.split(*k).1).collect();
            for x in line {
                let src = s.join(from, x);
                let (f, st) = (self.formats.get(&src).cloned(), self.styles.get(&src).cloned());
                if f.is_some() || st.is_some() {
                    for i in s.at..s.at + s.n {
                        inherited.push((s.join(i, x), f.clone(), st.clone()));
                    }
                }
            }
        }

        let mut keys: BTreeSet<Key> = BTreeSet::new();
        for (k, m) in &moves {
            keys.insert(*k);
            if let Moved::To(t) = m {
                keys.insert(*t);
            }
        }
        for (k, _) in &rewritten {
            keys.insert(*k);
            if let Some(Moved::To(t)) = moves.iter().find(|(m, _)| m == k).map(|x| &x.1) {
                keys.insert(*t);
            }
        }
        keys.extend(inherited.iter().map(|x| x.0));
        let keys: Vec<Key> = keys.into_iter().collect();
        let before = self.capture(&keys);
        let dims_before = self.dims.clone();
        let cf_before = self.cf.clone();

        // Take out what moves, put it back at its new place
        let new_text: BTreeMap<Key, Expr> = rewritten.into_iter().collect();
        let mut taken = Vec::new();
        for (k, m) in &moves {
            let cell = self.cells.get(k).cloned();
            let fmt = self.formats.remove(k);
            let st = self.styles.remove(k);
            self.place(*k, None);
            taken.push((*k, m, cell, fmt, st));
        }
        for (k, m, cell, fmt, st) in taken {
            let Moved::To(t) = m else { continue };
            let cell = cell.map(|c| match new_text.get(&k) {
                Some(f) => with_formula(&c, f.clone()),
                None => c,
            });
            if let Some(f) = fmt {
                self.formats.insert(*t, f);
            }
            if let Some(st) = st {
                self.styles.insert(*t, st);
            }
            self.place(*t, cell);
        }
        // Formulas that stay where they are but read moved cells
        for (k, f) in &new_text {
            if moves.iter().any(|(m, _)| m == k) {
                continue;
            }
            if let Some(c) = self.cells.get(k).cloned() {
                self.place(*k, Some(with_formula(&c, f.clone())));
            }
        }
        for (k, f, st) in inherited {
            if let Some(f) = f {
                self.formats.insert(k, f);
            }
            if let Some(st) = st {
                self.styles.insert(k, st);
            }
        }

        // Sizes of whole rows or columns, merged areas, conditional formatting
        if s.band.is_none() {
            let map = if s.rows { &mut self.dims.rows } else { &mut self.dims.cols };
            let old = std::mem::take(map);
            for (i, d) in old {
                match s.cell(s.join(i, 0)) {
                    Moved::Same => {
                        map.insert(i, d);
                    }
                    Moved::To(t) => {
                        map.insert(s.split(t).0, d);
                    }
                    Moved::Gone => {}
                }
            }
        }
        let merges = std::mem::take(&mut self.dims.merges);
        self.dims.merges = merges.iter().filter_map(|m| s.range(m)).filter(|m| m.rows() * m.cols() > 1).collect();
        self.shift_filter(&s);
        self.shift_validations(&s, &own);
        self.shift_tables(&s);
        self.shift_charts(&s, &own);
        self.cf = self
            .cf
            .iter()
            .filter_map(|r| {
                let ranges: Vec<Range> = r.ranges.iter().filter_map(|g| s.range(g)).collect();
                if ranges.is_empty() {
                    return None;
                }
                let mut rule = Rule { ranges, ..r.clone() };
                for f in rule.formulas_mut() {
                    if let Ok(e) = parser::parse(f) {
                        *f = parser::to_text(&s.formula(&e, &own));
                    }
                }
                Some(rule)
            })
            .collect();

        // Everything reading this sheet is recalculated
        let mut dirty: Vec<Key> = self.precedents.keys().copied().collect();
        dirty.extend(keys.iter().copied());
        let dirty = self.dirty_with_volatile(&dirty);
        self.recalc(&dirty);
        let label = match kind {
            StructKind::InsertRows | StructKind::InsertCols | StructKind::ShiftDown | StructKind::ShiftRight => "insert",
            _ => "delete",
        };
        self.record_edit(label.into(), sel, before, Some(dims_before), Some(cf_before));
        let mut shown: BTreeSet<Key> = keys.into_iter().collect();
        shown.extend(dirty);
        Ok(Pasted { range: sel, cells: shown.into_iter().map(|(r, c)| self.view(r, c)).collect() })
    }
}

#[cfg(test)]
mod tests {
    use super::super::condfmt::{CfFormat, Kind, Rule, applies_text, parse_applies};
    use super::super::locale::EN;
    use super::super::sheet::{Sheet, a1};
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
    fn input(s: &Sheet, at: &str) -> String {
        let (row, col) = a1(at);
        s.view(row, col).input
    }
    fn show(s: &Sheet, at: &str) -> String {
        let (row, col) = a1(at);
        s.view(row, col).display
    }

    #[test]
    fn inserting_rows_moves_cells_and_references() {
        let mut s = sheet(&[("A1", "1"), ("A2", "2"), ("A3", "3"), ("B1", "=SUM(A1:A3)"), ("B5", "=A2*$A$3"), ("C1", "=A1")]);
        s.restructure(StructKind::InsertRows, r("A2", "Z3")).unwrap();
        assert_eq!(input(&s, "A4"), "2");
        assert_eq!(input(&s, "A2"), "");
        assert_eq!(input(&s, "B1"), "=SUM(A1:A5)", "a range across the insertion grows");
        assert_eq!(input(&s, "B7"), "=A4*$A$5", "absolute references move too");
        assert_eq!(input(&s, "C1"), "=A1", "above the insertion: unchanged");
        assert_eq!(show(&s, "B1"), "6");
        // One undo step
        s.undo();
        assert_eq!(input(&s, "A2"), "2");
        assert_eq!(input(&s, "B5"), "=A2*$A$3");
        assert_eq!(input(&s, "B1"), "=SUM(A1:A3)");
    }

    #[test]
    fn deleting_rows_shrinks_ranges_and_breaks_references_to_deleted_cells() {
        let mut s = sheet(&[("A1", "1"), ("A2", "2"), ("A3", "3"), ("A4", "4"), ("B1", "=SUM(A1:A4)"), ("B6", "=A2+A4"), ("C1", "=SUM(A2:A3)")]);
        s.restructure(StructKind::DeleteRows, r("A2", "Z3")).unwrap();
        assert_eq!(input(&s, "B1"), "=SUM(A1:A2)");
        assert_eq!(show(&s, "B1"), "5");
        assert_eq!(input(&s, "B4"), "=#REF!+A2");
        assert_eq!(show(&s, "B4"), "#REF!");
        assert_eq!(input(&s, "C1"), "=SUM(#REF!)", "a range entirely deleted");
    }

    #[test]
    fn columns_and_shifting_cells() {
        let mut s = sheet(&[("A1", "1"), ("B1", "2"), ("C1", "=A1+B1"), ("A2", "x"), ("B2", "y")]);
        s.restructure(StructKind::InsertCols, r("B1", "B200")).unwrap();
        assert_eq!(input(&s, "D1"), "=A1+C1");
        assert_eq!(input(&s, "C2"), "y");
        // Shift cells right on B1 only: row 2 stays
        let mut s = sheet(&[("A1", "1"), ("B1", "2"), ("D1", "=B1"), ("B2", "y"), ("E5", "=SUM(A1:C1)"), ("E7", "=SUM(B1:C1)"), ("E6", "=SUM(B1:B2)")]);
        s.restructure(StructKind::ShiftRight, r("B1", "B1")).unwrap();
        assert_eq!(input(&s, "C1"), "2");
        assert_eq!(input(&s, "E1"), "=C1");
        assert_eq!(input(&s, "B2"), "y");
        assert_eq!(input(&s, "E5"), "=SUM(A1:D1)", "a range across the insertion, inside the band, grows");
        assert_eq!(input(&s, "E7"), "=SUM(C1:D1)", "a range starting at the insertion moves");
        assert_eq!(input(&s, "E6"), "=SUM(B1:B2)", "a range across the band's edge stays");
        // Shift cells up: the deleted cell's readers get #REF!
        let mut s = sheet(&[("A1", "1"), ("A2", "2"), ("A3", "3"), ("B1", "=A2"), ("B2", "=A3")]);
        s.restructure(StructKind::ShiftUp, r("A2", "A2")).unwrap();
        assert_eq!(input(&s, "A2"), "3");
        assert_eq!(input(&s, "B1"), "=#REF!");
        assert_eq!(input(&s, "B2"), "=A2");
    }

    #[test]
    fn sizes_merges_rules_and_formats_follow() {
        let mut s = sheet(&[("A1", "t")]);
        s.dims.rows.insert(4, super::super::dims::Dim { size: Some(30.0), hidden: false, filtered: false });
        s.merge(r("A5", "B6"), super::super::merge::MergeMode::Center, true).unwrap();
        s.set_style(r("A3", "C3"), serde_json::json!({"bold": true}).as_object().unwrap()).unwrap();
        s.add_cf(Rule { kind: Kind::Blanks { not: true }, format: CfFormat { bold: Some(true), ..Default::default() }, ranges: parse_applies("A4:A8").unwrap(), stop: false });
        s.add_cf(Rule { kind: Kind::Expression { formula: "$B5>0".into() }, format: CfFormat::default(), ranges: parse_applies("A5:C9").unwrap(), stop: false });
        s.restructure(StructKind::InsertRows, r("A4", "Z5")).unwrap();
        assert!(s.dims.rows.contains_key(&6), "the row's height moved with it");
        assert_eq!(s.dims.merges, vec![r("A7", "B8")]);
        let rules: Vec<String> = s.cf_rules().iter().map(|x| applies_text(&x.ranges, EN)).collect();
        assert_eq!(rules, ["$A$7:$C$11", "$A$6:$A$10"]);
        assert_eq!(s.cf_rules()[0].kind, Kind::Expression { formula: "$B7>0".into() });
        assert!(s.styles.get(&a1("B4")).is_some_and(|st| st.bold), "inserted rows take the format of the row above");
        // Deleting rows through a merged area shrinks it; a shift that splits one is refused
        s.restructure(StructKind::DeleteRows, r("A8", "Z8")).unwrap();
        assert_eq!(s.dims.merges, vec![r("A7", "B7")], "shrunk to the row left");
        s.restructure(StructKind::DeleteCols, r("B1", "B200")).unwrap();
        assert!(s.dims.merges.is_empty(), "one cell left: not a merged area any more");
        let mut m = sheet(&[]);
        m.merge(r("B2", "C3"), super::super::merge::MergeMode::Center, true).unwrap();
        assert_eq!(m.restructure(StructKind::ShiftDown, r("B1", "B1")).err().as_deref(), Some("MERGE"));
        assert!(m.restructure(StructKind::ShiftDown, r("B1", "C1")).is_ok());
        assert_eq!(m.dims.merges, vec![r("B3", "C4")]);
    }

    #[test]
    fn the_interface_names_the_edits() {
        let k: Vec<StructKind> = serde_json::from_str(r#"["insertRows","insertCols","shiftDown","shiftRight","deleteRows","deleteCols","shiftUp","shiftLeft"]"#).unwrap();
        assert_eq!(k.len(), 8);
        assert_eq!(Shift::of(StructKind::ShiftLeft, r("B2", "C4")), Shift { rows: false, insert: false, at: 1, n: 2, band: Some((1, 3)) });
    }

    #[test]
    fn content_cannot_be_pushed_off_the_sheet() {
        let mut s = Sheet::new("S");
        s.set(MAX_ROWS - 1, 0, "end").unwrap();
        assert_eq!(s.restructure(StructKind::InsertRows, r("A1", "Z1")).err().as_deref(), Some("FULL"));
        assert!(s.restructure(StructKind::InsertCols, r("B1", "B1")).is_ok());
    }
}
