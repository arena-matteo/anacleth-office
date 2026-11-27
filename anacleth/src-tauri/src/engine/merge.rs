//! Merged cells (GRD-FMT-009): Merge & Center, Merge Across, Merge Cells, Unmerge.
//!
//! A merged area shows as one cell: its top-left cell (the anchor) holds the content and the
//! formatting. Merging keeps only the anchor's content (the others are cleared, after the
//! user agreed) and gives every cell of the area the anchor's formatting, so that unmerging
//! leaves the area looking the same. The areas live with the layout (widths and heights),
//! so files and undo carry them the same way.

use super::address::{CellRef, Range};
use super::sheet::{CellView, Sheet};
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum MergeMode {
    /// Merge & Center: one area, content centered
    Center,
    /// Merge Across: one area per row of the selection
    Across,
    /// Merge Cells: one area, alignment unchanged
    Cells,
}

pub fn overlaps(a: &Range, b: &Range) -> bool {
    a.start.row <= b.end.row && b.start.row <= a.end.row && a.start.col <= b.end.col && b.start.col <= a.end.col
}

fn range(r1: u32, c1: u32, r2: u32, c2: u32) -> Range {
    Range::new(CellRef::new(r1, c1), CellRef::new(r2, c2))
}

impl Sheet {
    #[cfg(test)]
    pub fn merges(&self) -> &[Range] {
        &self.dims.merges
    }

    /// The merged area that contains this cell, if any.
    #[cfg(test)]
    pub fn merge_at(&self, row: u32, col: u32) -> Option<Range> {
        self.dims.merges.iter().find(|g| g.contains(row, col)).copied()
    }

    /// The range grown until it holds every merged area it touches whole (as the reference
    /// selects: a selection never cuts a merged cell).
    pub fn grow_to_merges(&self, mut g: Range) -> Range {
        loop {
            let mut grown = g;
            for m in self.dims.merges.iter().filter(|m| overlaps(m, &g)) {
                grown = range(
                    grown.start.row.min(m.start.row),
                    grown.start.col.min(m.start.col),
                    grown.end.row.max(m.end.row),
                    grown.end.col.max(m.end.col),
                );
            }
            if grown == g {
                return g;
            }
            g = grown;
        }
    }

    /// The areas a merge of `g` would create.
    pub(super) fn pieces(&self, g: Range, mode: MergeMode) -> Vec<Range> {
        let all = if mode == MergeMode::Across {
            (g.start.row..=g.end.row).map(|r| range(r, g.start.col, r, g.end.col)).collect()
        } else {
            vec![g]
        };
        all.into_iter().filter(|p| p.rows() * p.cols() > 1).collect()
    }

    /// True when merging would discard content: cells other than the anchors hold some.
    pub fn merge_loses_data(&self, g: Range, mode: MergeMode) -> bool {
        let g = self.grow_to_merges(g);
        self.pieces(g, mode).iter().any(|p| {
            p.cells().any(|(r, c)| (r, c) != (p.start.row, p.start.col) && self.cells.get(&(r, c)).is_some_and(|x| !x.input.is_empty()))
        })
    }

    /// Merges the given areas of `g` without recording (the caller records one undo step).
    pub(super) fn merge_pieces(&mut self, g: Range, pieces: &[Range], mode: MergeMode) {
        self.dims.merges.retain(|m| !overlaps(m, &g));
        for p in pieces {
            let anchor = (p.start.row, p.start.col);
            let format = self.formats.get(&anchor).cloned();
            let mut style = self.styles.get(&anchor).cloned().unwrap_or_default();
            if mode == MergeMode::Center {
                style.h_align = Some("center".into());
            }
            for k in p.cells() {
                if k != anchor {
                    self.place(k, None);
                }
                match &format {
                    Some(f) => self.formats.insert(k, f.clone()),
                    None => self.formats.remove(&k),
                };
                if style.is_default() {
                    self.styles.remove(&k);
                } else {
                    self.styles.insert(k, style.clone());
                }
            }
            self.dims.merges.push(*p);
        }
        self.dims.merges.sort_by_key(|m| (m.start.row, m.start.col));
    }

    /// Merges the selection (grown to whole merged areas). Content outside the anchors is
    /// discarded only with `discard`, otherwise the error is "DATA_LOSS" (the interface asks
    /// first). "SINGLE" when there is nothing to merge. Returns the range merged and the
    /// cells to redraw.
    pub fn merge(&mut self, sel: Range, mode: MergeMode, discard: bool) -> Result<(Range, Vec<CellView>), String> {
        let g = self.grow_to_merges(sel);
        let pieces = self.pieces(g, mode);
        if pieces.is_empty() {
            return Err("SINGLE".into());
        }
        if !discard && self.merge_loses_data(g, mode) {
            return Err("DATA_LOSS".into());
        }
        let keys: Vec<_> = g.cells().collect();
        let before = self.capture(&keys);
        let dims_before = self.dims.clone();
        self.merge_pieces(g, &pieces, mode);
        let label = match mode {
            MergeMode::Center => "merge_center",
            MergeMode::Across => "merge_across",
            MergeMode::Cells => "merge",
        };
        let dirty = self.dirty_with_volatile(&keys);
        self.recalc(&dirty);
        self.record_with_dims(label.into(), g, before, Some(dims_before));
        let mut shown: BTreeSet<_> = keys.into_iter().collect();
        shown.extend(dirty);
        Ok((g, shown.into_iter().map(|(r, c)| self.view(r, c)).collect()))
    }

    /// Splits every merged area the selection touches; the content stays in the top-left
    /// cell. Returns the range of the areas split (None when there were none).
    pub fn unmerge(&mut self, sel: Range) -> Option<Range> {
        let g = self.grow_to_merges(sel);
        if !self.dims.merges.iter().any(|m| overlaps(m, &g)) {
            return None;
        }
        let before = self.dims.clone();
        self.dims.merges.retain(|m| !overlaps(m, &g));
        self.record_dims("unmerge".into(), g, before);
        Some(g)
    }

    /// The merged areas inside `g`, relative to its top-left (for copying).
    pub(super) fn merges_inside(&self, g: &Range) -> Vec<[u32; 4]> {
        self.dims
            .merges
            .iter()
            .filter(|m| g.contains(m.start.row, m.start.col) && g.contains(m.end.row, m.end.col))
            .map(|m| [m.start.row - g.start.row, m.start.col - g.start.col, m.end.row - g.start.row, m.end.col - g.start.col])
            .collect()
    }

    /// Replaces the merged areas touching `target` by `areas` (absolute, already clipped
    /// to the sheet): pasting cells brings their merges along.
    pub(super) fn put_merges(&mut self, target: &Range, areas: Vec<Range>) {
        self.dims.merges.retain(|m| !overlaps(m, target));
        self.dims.merges.extend(areas.into_iter().filter(|a| a.rows() * a.cols() > 1));
        self.dims.merges.sort_by_key(|m| (m.start.row, m.start.col));
    }
}

#[cfg(test)]
mod tests {
    use super::super::sheet::{Sheet, a1};
    use super::*;

    fn r(a: &str, b: &str) -> Range {
        let (x, y) = (a1(a), a1(b));
        range(x.0, x.1, y.0, y.1)
    }
    fn sheet(entries: &[(&str, &str)]) -> Sheet {
        let mut s = Sheet::new("x");
        for (k, v) in entries {
            let (row, col) = a1(k);
            s.set(row, col, v).unwrap();
        }
        s
    }
    fn show(s: &Sheet, k: &str) -> String {
        let (row, col) = a1(k);
        s.view(row, col).display
    }

    #[test]
    fn merge_and_center_keeps_the_top_left_and_asks_first() {
        let mut s = sheet(&[("A1", "Title"), ("B1", "x"), ("D1", "=B1&\"!\"")]);
        assert_eq!(s.merge(r("A1", "C1"), MergeMode::Center, false).err().as_deref(), Some("DATA_LOSS"));
        assert!(s.merges().is_empty());
        let (g, _) = s.merge(r("A1", "C1"), MergeMode::Center, true).unwrap();
        assert_eq!(g, r("A1", "C1"));
        assert_eq!(s.merges(), &[r("A1", "C1")]);
        assert_eq!(show(&s, "A1"), "Title");
        assert_eq!(show(&s, "B1"), "");
        assert_eq!(show(&s, "D1"), "!"); // dependents recalculated
        assert_eq!(s.style_of(0, 0).unwrap().h_align.as_deref(), Some("center"));
        assert_eq!(s.style_of(0, 2).unwrap().h_align.as_deref(), Some("center"));
        // One undo step brings back the content and splits the area
        s.undo();
        assert!(s.merges().is_empty());
        assert_eq!(show(&s, "B1"), "x");
        assert!(s.style_of(0, 0).is_none());
        s.redo();
        assert_eq!(s.merges(), &[r("A1", "C1")]);
    }

    #[test]
    fn merge_across_makes_one_area_per_row_and_cells_keep_alignment() {
        let mut s = Sheet::new("x");
        s.merge(r("A1", "C3"), MergeMode::Across, false).unwrap();
        assert_eq!(s.merges(), &[r("A1", "C1"), r("A2", "C2"), r("A3", "C3")]);
        let mut s = Sheet::new("x");
        s.merge(r("B2", "C3"), MergeMode::Cells, false).unwrap();
        assert_eq!(s.merges(), &[r("B2", "C3")]);
        assert!(s.style_of(1, 1).is_none());
        assert_eq!(s.merge(r("A1", "A1"), MergeMode::Cells, false).err().as_deref(), Some("SINGLE"));
    }

    #[test]
    fn selections_grow_to_whole_areas_and_unmerge_keeps_content() {
        let mut s = sheet(&[("B2", "v")]);
        s.merge(r("B2", "C3"), MergeMode::Cells, false).unwrap();
        assert_eq!(s.grow_to_merges(r("C3", "D4")), r("B2", "D4"));
        assert_eq!(s.merge_at(2, 2), Some(r("B2", "C3")));
        // Merging over an existing area replaces it
        s.merge(r("C3", "D3"), MergeMode::Cells, false).unwrap();
        assert_eq!(s.merges(), &[r("B2", "D3")]);
        assert_eq!(s.unmerge(r("D3", "D3")), Some(r("B2", "D3")));
        assert!(s.merges().is_empty());
        assert_eq!(show(&s, "B2"), "v");
        assert_eq!(s.history.undo_label(), Some("unmerge"));
        assert!(s.unmerge(r("A1", "A1")).is_none());
    }

    #[test]
    fn copy_paste_and_cut_bring_merges_along() {
        let mut s = sheet(&[("A1", "t")]);
        s.merge(r("A1", "B1"), MergeMode::Center, false).unwrap();
        let clip = s.copy(r("A1", "B2"), false);
        s.paste(&clip, r("D1", "E4")).unwrap(); // tiled twice
        assert_eq!(s.merges(), &[r("A1", "B1"), r("D1", "E1"), r("D3", "E3")]);
        s.undo();
        assert_eq!(s.merges(), &[r("A1", "B1")]);
        // Values only: no merges
        s.paste_special(&clip, r("D1", "D1"), super::super::clipboard::PasteSpecial { what: super::super::clipboard::PasteWhat::Values, ..Default::default() }).unwrap();
        assert_eq!(s.merges(), &[r("A1", "B1")]);
        // Format Painter brings it
        s.paint_formats(&clip, r("G5", "G5")).unwrap();
        assert!(s.merges().contains(&r("G5", "H5")));
        // A cut moves it
        let mut s = sheet(&[("A1", "t")]);
        s.merge(r("A1", "B1"), MergeMode::Center, false).unwrap();
        let clip = s.copy(r("A1", "B1"), true);
        s.paste(&clip, r("C4", "C4")).unwrap();
        assert_eq!(s.merges(), &[r("C4", "D4")]);
        assert_eq!(show(&s, "C4"), "t");
        s.undo();
        assert_eq!(s.merges(), &[r("A1", "B1")]);
    }
}
