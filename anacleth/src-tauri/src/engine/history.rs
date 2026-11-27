//! Multi-level undo and redo (XCT-UND-001). Every edit records the state of the cells it
//! touched before and after; undo puts the "before" states back, redo the "after" ones.
//! Recalculated values are not recorded: they follow from the restored inputs.

use super::address::Range;
use super::sheet::{Cell, CellView, Sheet};
use super::dims::Dims;
use super::condfmt::Rule;
use super::style::Style;
use std::collections::HashSet;

/// The reference default; the oldest entries are dropped first.
pub const LIMIT: usize = 100;

type Key = (u32, u32);

/// What a cell holds that an edit can change: content, number format and style.
#[derive(Clone, Debug, PartialEq)]
pub struct CellState {
    pub cell: Option<Cell>,
    pub format: Option<String>,
    pub style: Option<Style>,
}

#[derive(Debug)]
pub struct Entry {
    /// Short description for the buttons' tooltips ("Typing in B2", "Paste").
    pub label: String,
    /// Where the edit happened: selected again after undo or redo.
    pub range: Range,
    before: Vec<(Key, CellState)>,
    after: Vec<(Key, CellState)>,
    /// Column widths / row heights before and after (only for edits that change them)
    dims: Option<Box<(Dims, Dims)>>,
    /// Conditional formatting rules before and after (only for edits that change them)
    cf: Option<Box<(Vec<Rule>, Vec<Rule>)>>,
}

#[derive(Default, Debug)]
pub struct History {
    undo: Vec<Entry>,
    redo: Vec<Entry>,
    /// Entries recorded so far: the workbook sees which sheets an edit touched.
    pub(super) pushes: u64,
}

impl History {
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
    /// A new edit on another sheet clears what could be redone here.
    pub(super) fn clear_redo(&mut self) {
        self.redo.clear();
    }
    /// Applies `f` to every recorded cell (sheet renamed: formulas are rewritten).
    pub(super) fn map_cells(&mut self, f: &dyn Fn(&mut Cell)) {
        for e in self.undo.iter_mut().chain(self.redo.iter_mut()) {
            for (_, st) in e.before.iter_mut().chain(e.after.iter_mut()) {
                if let Some(c) = st.cell.as_mut() {
                    f(c);
                }
            }
        }
    }
    pub fn undo_label(&self) -> Option<&str> {
        self.undo.last().map(|e| e.label.as_str())
    }
    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|e| e.label.as_str())
    }
}

/// The result of an undo or redo.
pub struct Applied {
    pub label: String,
    pub range: Range,
    pub cells: Vec<CellView>,
    /// Column widths or row heights changed
    #[allow(dead_code)]
    pub dims: bool,
}

impl Sheet {
    /// The current state of these cells, to be passed to [`Sheet::record`] after the edit.
    pub(super) fn capture(&self, keys: &[Key]) -> Vec<(Key, CellState)> {
        keys.iter()
            .map(|&k| (k, CellState { cell: self.cells.get(&k).cloned(), format: self.formats.get(&k).cloned(), style: self.styles.get(&k).cloned() }))
            .collect()
    }

    /// Records an edit: `before` from [`Sheet::capture`]. Cells that did not change are left
    /// out; an edit that changed nothing leaves no entry. A new edit clears the redo stack.
    pub(super) fn record(&mut self, label: String, range: Range, before: Vec<(Key, CellState)>) {
        self.record_with_dims(label, range, before, None);
    }

    /// Records an edit of cells that may also have changed the layout (merged areas, widths):
    /// `dims_before` is the layout before the edit. One undo step covers both.
    pub(super) fn record_with_dims(&mut self, label: String, range: Range, before: Vec<(Key, CellState)>, dims_before: Option<Dims>) {
        self.record_edit(label, range, before, dims_before, None);
    }

    /// The same, for an edit that may also have changed the conditional formatting rules
    /// (`cf_before` = the rules before): pasting cells brings their rules along.
    pub(super) fn record_edit(&mut self, label: String, range: Range, before: Vec<(Key, CellState)>, dims_before: Option<Dims>, cf_before: Option<Vec<Rule>>) {
        let keys: Vec<Key> = before.iter().map(|(k, _)| *k).collect();
        let after = self.capture(&keys);
        let (before, after): (Vec<_>, Vec<_>) = before.into_iter().zip(after).filter(|(b, a)| b.1 != a.1).unzip();
        let dims = dims_before.filter(|d| *d != self.dims).map(|d| Box::new((d, self.dims.clone())));
        let cf = cf_before.filter(|c| *c != self.cf).map(|c| Box::new((c, self.cf.clone())));
        if before.is_empty() && dims.is_none() && cf.is_none() {
            return;
        }
        log::debug!("undo entry {label:?}: {} cell(s){}{}", before.len(), if dims.is_some() { " + layout" } else { "" }, if cf.is_some() { " + rules" } else { "" });
        self.push_entry(Entry { label, range, before, after, dims, cf });
    }

    /// Records a change of column widths or row heights (`before` = the dimensions before).
    pub(super) fn record_dims(&mut self, label: String, range: Range, before: Dims) {
        if before == self.dims {
            return;
        }
        log::debug!("undo entry {label:?}: dimensions");
        let after = self.dims.clone();
        self.push_entry(Entry { label, range, before: Vec::new(), after: Vec::new(), dims: Some(Box::new((before, after))), cf: None });
    }

    /// Records a change of the conditional formatting rules (`before` = the rules before).
    pub(super) fn record_cf(&mut self, label: String, range: Range, before: Vec<Rule>) {
        if before == self.cf {
            return;
        }
        log::debug!("undo entry {label:?}: conditional formatting");
        let after = self.cf.clone();
        self.push_entry(Entry { label, range, before: Vec::new(), after: Vec::new(), dims: None, cf: Some(Box::new((before, after))) });
    }

    fn push_entry(&mut self, e: Entry) {
        self.history.pushes += 1;
        self.history.redo.clear();
        self.history.undo.push(e);
        if self.history.undo.len() > LIMIT {
            self.history.undo.remove(0);
        }
    }

    /// Puts cells back to recorded states and recalculates what depends on them.
    fn restore(&mut self, states: &[(Key, CellState)]) -> Vec<CellView> {
        let keys: Vec<Key> = states.iter().map(|(k, _)| *k).collect();
        for (k, s) in states {
            match &s.format {
                Some(f) => self.formats.insert(*k, f.clone()),
                None => self.formats.remove(k),
            };
            match &s.style {
                Some(st) => self.styles.insert(*k, st.clone()),
                None => self.styles.remove(k),
            };
            self.place(*k, s.cell.clone());
        }
        let dirty = self.dirty_with_volatile(&keys);
        self.recalc(&dirty);
        let mut shown: HashSet<Key> = dirty.iter().copied().collect();
        shown.extend(keys);
        let mut v: Vec<_> = shown.into_iter().collect();
        v.sort();
        v.into_iter().map(|(r, c)| self.view(r, c)).collect()
    }

    pub fn undo(&mut self) -> Option<Applied> {
        let e = self.history.undo.pop()?;
        let cells = self.restore(&e.before);
        if let Some(d) = &e.dims {
            self.dims = d.0.clone();
        }
        if let Some(c) = &e.cf {
            self.cf = c.0.clone();
        }
        let out = Applied { label: e.label.clone(), range: e.range, cells, dims: e.dims.is_some() };
        self.history.redo.push(e);
        Some(out)
    }

    pub fn redo(&mut self) -> Option<Applied> {
        let e = self.history.redo.pop()?;
        let cells = self.restore(&e.after);
        if let Some(d) = &e.dims {
            self.dims = d.1.clone();
        }
        if let Some(c) = &e.cf {
            self.cf = c.1.clone();
        }
        let out = Applied { label: e.label.clone(), range: e.range, cells, dims: e.dims.is_some() };
        self.history.undo.push(e);
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::super::address::{CellRef, Range};
    use super::super::sheet::Sheet;

    fn one(r: u32, c: u32) -> Range {
        Range::new(CellRef::new(r, c), CellRef::new(r, c))
    }

    #[test]
    fn undo_and_redo_restore_contents_formats_and_dependents() {
        let mut s = Sheet::new("x");
        s.set(0, 0, "2").unwrap();
        s.set(0, 1, "=A1*10").unwrap();
        s.set(0, 0, "5").unwrap();
        assert_eq!(s.view(0, 1).display, "50");
        let back = s.undo().unwrap();
        assert_eq!(s.view(0, 0).display, "2");
        assert_eq!(s.view(0, 1).display, "20");
        assert!(back.cells.iter().any(|v| v.col == 1 && v.display == "20"), "dependents are redrawn");
        s.redo().unwrap();
        assert_eq!(s.view(0, 1).display, "50");

        s.set_format(one(0, 0), "0.00");
        assert_eq!(s.view(0, 0).display, "5.00");
        s.undo();
        assert_eq!(s.view(0, 0).display, "5");

        // Undo of the first entry empties the cell again
        s.undo();
        s.undo();
        s.undo();
        assert_eq!(s.view(0, 0).display, "");
        assert!(s.undo().is_none());
        // A new edit clears the redo stack
        s.set(5, 5, "x").unwrap();
        assert!(s.redo().is_none());
    }

    #[test]
    fn clear_is_one_entry_and_noop_edits_leave_none() {
        let mut s = Sheet::new("x");
        s.set(0, 0, "1").unwrap();
        s.set(1, 0, "2").unwrap();
        s.clear(Range::new(CellRef::new(0, 0), CellRef::new(1, 0)));
        assert_eq!(s.history.undo_label(), Some("clear"));
        s.undo();
        assert_eq!((s.view(0, 0).display.as_str(), s.view(1, 0).display.as_str()), ("1", "2"));
        s.clear(one(9, 9)); // empty: nothing to undo
        assert_ne!(s.history.undo_label(), Some("clear"));
    }

    #[test]
    fn stack_is_capped() {
        let mut s = Sheet::new("x");
        for i in 0..(super::LIMIT + 20) {
            s.set(0, 0, &i.to_string()).unwrap();
        }
        let mut n = 0;
        while s.undo().is_some() {
            n += 1;
        }
        assert_eq!(n, super::LIMIT);
    }
}
