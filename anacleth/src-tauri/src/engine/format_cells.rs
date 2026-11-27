//! The Format Cells dialog (GRD-FMT-014): number format, alignment, font, borders, fill and
//! merging, applied together as one undo step. Only what the user changed is sent, so cells
//! of a selection keep the attributes the dialog did not touch.

use super::address::{CellRef, Range};
use super::merge::{MergeMode, overlaps};
use super::numfmt;
use super::sheet::{CellView, Sheet};
use super::style::{EDGE_STYLES, Edge, Style, norm_color};
use serde::Deserialize;
use serde_json::{Map, Value as Json};
use std::collections::BTreeSet;

/// A border line from the dialog; style "none" removes the edge.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Line {
    pub style: String,
    #[serde(default)]
    pub color: Option<String>,
}

/// The edges of the selection the dialog changes (absent = unchanged).
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Borders {
    pub top: Option<Line>,
    pub bottom: Option<Line>,
    pub left: Option<Line>,
    pub right: Option<Line>,
    /// Lines between the rows of the selection
    pub inside_h: Option<Line>,
    /// Lines between the columns of the selection
    pub inside_v: Option<Line>,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct FormatSpec {
    /// Number format code ("General" resets)
    pub number_format: Option<String>,
    /// Style fields as in [`Style::apply`]
    pub style: Map<String, Json>,
    pub borders: Option<Borders>,
    /// Some(true) merges the selection, Some(false) unmerges it
    pub merge: Option<bool>,
    /// The user agreed to lose content outside the top-left cell when merging
    pub discard: bool,
}

fn edge(line: &Option<Line>) -> Result<Option<Option<Edge>>, String> {
    let Some(l) = line else { return Ok(None) };
    if l.style == "none" {
        return Ok(Some(None));
    }
    if !EDGE_STYLES.contains(&l.style.as_str()) {
        return Err(format!("unknown line style {}", l.style));
    }
    let color = match &l.color {
        None => None,
        Some(c) => Some(norm_color(c).ok_or_else(|| format!("invalid color {c}"))?),
    };
    Ok(Some(Some(Edge { style: l.style.clone(), color })))
}

impl Sheet {
    /// Applies the dialog's changes to the selection (grown to whole merged areas) as one
    /// undo step. Errors: invalid values (nothing changes), "DATA_LOSS" when merging would
    /// discard content and `discard` is false.
    pub fn format_cells(&mut self, sel: Range, spec: &FormatSpec) -> Result<(Range, Vec<CellView>), String> {
        let g = self.grow_to_merges(sel);
        // Validate everything before touching anything
        Style::default().apply(&spec.style)?;
        let b = spec.borders.clone().unwrap_or_default();
        let (top, bottom, left, right, inside_h, inside_v) =
            (edge(&b.top)?, edge(&b.bottom)?, edge(&b.left)?, edge(&b.right)?, edge(&b.inside_h)?, edge(&b.inside_v)?);
        let pieces = if spec.merge == Some(true) { self.pieces(g, MergeMode::Cells) } else { Vec::new() };
        if spec.merge == Some(true) && !spec.discard && self.merge_loses_data(g, MergeMode::Cells) {
            return Err("DATA_LOSS".into());
        }

        // The selection and a ring around it (facing edges of the neighbours)
        let (r1, c1, r2, c2) = (g.start.row, g.start.col, g.end.row, g.end.col);
        let ring = Range::new(CellRef::new(r1.saturating_sub(1), c1.saturating_sub(1)), CellRef::new(r2 + 1, c2 + 1));
        let keys: Vec<_> = ring.cells().collect();
        let before = self.capture(&keys);
        let dims_before = self.dims.clone();

        if let Some(code) = &spec.number_format {
            for k in g.cells() {
                if numfmt::is_general(code) {
                    self.formats.remove(&k);
                } else {
                    self.formats.insert(k, code.clone());
                }
            }
        }
        let mut styles: std::collections::HashMap<(u32, u32), Style> = ring.cells().map(|k| (k, self.styles.get(&k).cloned().unwrap_or_default())).collect();
        for k in g.cells() {
            styles.get_mut(&k).unwrap().apply(&spec.style)?;
        }
        // An edge set (or removed) on the selection replaces the facing edge of the neighbour,
        // which would otherwise still show (a shared edge belongs to both cells).
        let mut set = |k: (u32, u32), side: u8, e: &Option<Edge>| {
            if let Some(s) = styles.get_mut(&k) {
                match side {
                    0 => s.border_top = e.clone(),
                    1 => s.border_right = e.clone(),
                    2 => s.border_bottom = e.clone(),
                    _ => s.border_left = e.clone(),
                }
            }
        };
        for c in c1..=c2 {
            if let Some(e) = &top {
                set((r1, c), 0, e);
                if r1 > 0 {
                    set((r1 - 1, c), 2, &None);
                }
            }
            if let Some(e) = &bottom {
                set((r2, c), 2, e);
                set((r2 + 1, c), 0, &None);
            }
        }
        for r in r1..=r2 {
            if let Some(e) = &left {
                set((r, c1), 3, e);
                if c1 > 0 {
                    set((r, c1 - 1), 1, &None);
                }
            }
            if let Some(e) = &right {
                set((r, c2), 1, e);
                set((r, c2 + 1), 3, &None);
            }
        }
        for (r, c) in g.cells() {
            if let Some(e) = &inside_h {
                if r < r2 {
                    set((r, c), 2, e);
                }
                if r > r1 {
                    set((r, c), 0, e);
                }
            }
            if let Some(e) = &inside_v {
                if c < c2 {
                    set((r, c), 1, e);
                }
                if c > c1 {
                    set((r, c), 3, e);
                }
            }
        }
        for (k, s) in styles {
            if s.is_default() {
                self.styles.remove(&k);
            } else {
                self.styles.insert(k, s);
            }
        }

        match spec.merge {
            Some(true) if !pieces.is_empty() => self.merge_pieces(g, &pieces, MergeMode::Cells),
            Some(false) => self.dims.merges.retain(|m| !overlaps(m, &g)),
            _ => {}
        }

        let dirty = self.dirty_with_volatile(&keys);
        self.recalc(&dirty);
        self.record_with_dims("format_cells".into(), g, before, Some(dims_before));
        let mut shown: BTreeSet<_> = keys.into_iter().collect();
        shown.extend(dirty);
        Ok((g, shown.into_iter().map(|(r, c)| self.view(r, c)).collect()))
    }

    /// How the active cell's value (or `value`, when given) would look with this number
    /// format (dialog sample).
    pub fn format_sample(&self, row: u32, col: u32, code: &str, value: Option<f64>) -> numfmt::Shown {
        let value = match value {
            Some(n) => super::value::Value::Number(n),
            None => self.cells.get(&(row, col)).map(|c| c.value.clone()).unwrap_or(super::value::Value::Empty),
        };
        numfmt::render(&value, code, self.locale)
    }
}

#[cfg(test)]
mod tests {
    use super::super::sheet::{Sheet, a1};
    use super::*;
    use serde_json::json;

    fn r(a: &str, b: &str) -> Range {
        let (x, y) = (a1(a), a1(b));
        Range::new(CellRef::new(x.0, x.1), CellRef::new(y.0, y.1))
    }
    fn spec(v: Json) -> FormatSpec {
        serde_json::from_value(v).unwrap()
    }
    fn edges(s: &Sheet, k: &str) -> [Option<String>; 4] {
        let (row, col) = a1(k);
        let st = s.style_of(row, col).cloned().unwrap_or_default();
        [st.border_top, st.border_right, st.border_bottom, st.border_left].map(|e| e.map(|e| e.style))
    }

    #[test]
    fn everything_in_one_undo_step() {
        let mut s = Sheet::new("x");
        s.set(0, 0, "1234.5").unwrap();
        s.set(0, 1, "x").unwrap();
        let sp = spec(json!({
            "numberFormat": "#,##0.00",
            "style": {"bold": true, "fill": "FFFF00", "hAlign": "right"},
            "borders": {"top": {"style": "thick"}, "bottom": {"style": "double", "color": "FF0000"}, "insideV": {"style": "dashed"}},
        }));
        let (g, _) = s.format_cells(r("A1", "B2"), &sp).unwrap();
        assert_eq!(g, r("A1", "B2"));
        assert_eq!(s.view(0, 0).display, "1,234.50");
        let st = s.style_of(1, 1).unwrap();
        assert!(st.bold && st.fill.as_deref() == Some("FFFF00") && st.h_align.as_deref() == Some("right"));
        assert_eq!(edges(&s, "A1"), [Some("thick".into()), Some("dashed".into()), None, None]);
        assert_eq!(edges(&s, "B2"), [None, None, Some("double".into()), Some("dashed".into())]);
        assert_eq!(s.style_of(1, 0).unwrap().border_bottom.as_ref().unwrap().color.as_deref(), Some("FF0000"));
        assert_eq!(s.history.undo_label(), Some("format_cells"));
        s.undo();
        assert_eq!(s.view(0, 0).display, "1234.5");
        assert!(s.style_of(1, 1).is_none());
    }

    #[test]
    fn untouched_fields_stay_and_none_removes_facing_edges() {
        let mut s = Sheet::new("x");
        s.set_style(r("A1", "A2"), json!({"italic": true}).as_object().unwrap()).unwrap();
        s.set_border(r("A1", "A1"), "bottom", "thin", None).unwrap();
        // Bold only: italic stays
        s.format_cells(r("A1", "A2"), &spec(json!({"style": {"bold": true}}))).unwrap();
        assert!(s.style_of(1, 0).unwrap().italic && s.style_of(1, 0).unwrap().bold);
        // Removing the top edge of A2 also removes A1's bottom (the same line)
        s.format_cells(r("A2", "A2"), &spec(json!({"borders": {"top": {"style": "none"}}}))).unwrap();
        assert_eq!(edges(&s, "A1")[2], None);
        // Invalid values change nothing
        assert!(s.format_cells(r("A1", "A1"), &spec(json!({"style": {"bold": false}, "borders": {"top": {"style": "zigzag"}}}))).is_err());
        assert!(s.style_of(0, 0).unwrap().bold);
    }

    #[test]
    fn merge_from_the_dialog_asks_and_is_part_of_the_step() {
        let mut s = Sheet::new("x");
        s.set(0, 0, "a").unwrap();
        s.set(0, 1, "b").unwrap();
        let sp = spec(json!({"merge": true, "style": {"hAlign": "center"}}));
        assert_eq!(s.format_cells(r("A1", "B1"), &sp).err().as_deref(), Some("DATA_LOSS"));
        let sp = spec(json!({"merge": true, "discard": true, "style": {"hAlign": "center"}}));
        s.format_cells(r("A1", "B1"), &sp).unwrap();
        assert_eq!(s.dims().merges, vec![r("A1", "B1")]);
        assert_eq!(s.view(0, 1).display, "");
        s.undo();
        assert!(s.dims().merges.is_empty());
        assert_eq!(s.view(0, 1).display, "b");
        // Unmerge from the dialog
        s.merge(r("A1", "B1"), MergeMode::Cells, true).unwrap();
        s.format_cells(r("A1", "A1"), &spec(json!({"merge": false}))).unwrap();
        assert!(s.dims().merges.is_empty());
    }

    #[test]
    fn sample_uses_the_cell_value() {
        let mut s = Sheet::new("x");
        s.set(0, 0, "0.256").unwrap();
        assert_eq!(s.format_sample(0, 0, "0.0%", None).text, "25.6%");
        assert_eq!(s.format_sample(0, 0, "#,##0.00;[Red]-#,##0.00", None).text, "0.26");
        assert_eq!(s.format_sample(0, 0, "0.0", Some(2.0)).text, "2.0");
    }
}
