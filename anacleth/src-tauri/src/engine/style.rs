//! Cell formatting other than the number format (GRD-FMT-001/003/005/006/007): font, fill,
//! borders, alignment and wrapping. Formatting never changes stored values.
//!
//! A style only holds what differs from the workbook's default (font 0 in the file), so an
//! unformatted cell has no style at all. Colors are "RRGGBB" (resolved from theme or
//! palette colors when a file is read).

use super::address::Range;
use super::sheet::{CellView, Sheet};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Edge {
    /// thin, medium, thick, dashed, dotted, double, hair (OOXML names)
    pub style: String,
    pub color: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Style {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    /// Points
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    #[serde(skip_serializing_if = "is_false")]
    pub bold: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub italic: bool,
    /// "single" or "double"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub underline: Option<String>,
    #[serde(skip_serializing_if = "is_false")]
    pub strike: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    /// left, center, right, justify (none = General: by value type)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h_align: Option<String>,
    /// top, center (none = bottom)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub v_align: Option<String>,
    #[serde(skip_serializing_if = "is_false")]
    pub wrap: bool,
    #[serde(skip_serializing_if = "is_zero")]
    pub indent: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_top: Option<Edge>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_right: Option<Edge>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_bottom: Option<Edge>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_left: Option<Edge>,
}

fn is_false(b: &bool) -> bool {
    !*b
}
fn is_zero(n: &u32) -> bool {
    *n == 0
}

pub const H_ALIGN: &[&str] = &["left", "center", "right", "justify"];
pub const V_ALIGN: &[&str] = &["top", "center", "bottom"];
pub const EDGE_STYLES: &[&str] = &["thin", "medium", "thick", "dashed", "dotted", "double", "hair"];
/// Indent limit of the reference
pub const MAX_INDENT: u32 = 250;

/// "#a1b2c3", "A1B2C3" or "FFA1B2C3" (ARGB) -> "A1B2C3"
pub fn norm_color(s: &str) -> Option<String> {
    let h = s.trim().trim_start_matches('#');
    let h = if h.len() == 8 { &h[2..] } else { h };
    (h.len() == 6 && h.chars().all(|c| c.is_ascii_hexdigit())).then(|| h.to_ascii_uppercase())
}

impl Style {
    pub fn is_default(&self) -> bool {
        *self == Style::default()
    }

    /// Applies the fields named in `patch` (JSON from the interface); null resets a field.
    /// Unknown fields and invalid values are refused, so nothing half-applies.
    pub fn apply(&mut self, patch: &Map<String, Json>) -> Result<(), String> {
        let mut s = self.clone();
        let text = |v: &Json| v.as_str().map(str::to_string);
        for (k, v) in patch {
            let bad = || format!("invalid value for {k}: {v}");
            match k.as_str() {
                "font" => s.font = text(v).filter(|f| !f.trim().is_empty()),
                "size" => {
                    s.size = match v {
                        Json::Null => None,
                        _ => Some(v.as_f64().filter(|n| (1.0..=409.0).contains(n)).ok_or_else(bad)?),
                    }
                }
                "bold" => s.bold = v.as_bool().ok_or_else(bad)?,
                "italic" => s.italic = v.as_bool().ok_or_else(bad)?,
                "strike" => s.strike = v.as_bool().ok_or_else(bad)?,
                "wrap" => s.wrap = v.as_bool().ok_or_else(bad)?,
                "underline" => {
                    s.underline = match text(v).as_deref() {
                        None | Some("none") => None,
                        Some(u @ ("single" | "double")) => Some(u.into()),
                        _ => return Err(bad()),
                    }
                }
                "color" | "fill" => {
                    let c = match v {
                        Json::Null => None,
                        _ => Some(v.as_str().and_then(norm_color).ok_or_else(bad)?),
                    };
                    if k == "color" { s.color = c } else { s.fill = c }
                }
                "hAlign" => {
                    s.h_align = match text(v) {
                        None => None,
                        Some(a) if a == "general" => None,
                        Some(a) if H_ALIGN.contains(&a.as_str()) => Some(a),
                        _ => return Err(bad()),
                    }
                }
                "vAlign" => {
                    s.v_align = match text(v) {
                        None => None,
                        Some(a) if a == "bottom" => None,
                        Some(a) if V_ALIGN.contains(&a.as_str()) => Some(a),
                        _ => return Err(bad()),
                    }
                }
                "indent" => s.indent = v.as_u64().map(|n| n.min(MAX_INDENT as u64) as u32).ok_or_else(bad)?,
                // Relative change for the Increase/Decrease Indent buttons
                "indentBy" => s.indent = (s.indent as i64 + v.as_i64().ok_or_else(bad)?).clamp(0, MAX_INDENT as i64) as u32,
                _ => return Err(format!("unknown style field {k}")),
            }
        }
        *self = s;
        Ok(())
    }
}

/// Border presets of the Borders button (GRD-FMT-005).
pub const BORDER_PRESETS: &[&str] = &["bottom", "top", "left", "right", "none", "all", "outside", "thick_outside", "double_bottom", "top_bottom", "inside"];

impl Sheet {
    /// Styles read from a file (after [`Sheet::load`]).
    pub fn load_styles(&mut self, styles: Vec<(u32, u32, Style)>, default_font: Option<(String, f64)>) {
        self.styles = styles.into_iter().filter(|s| !s.2.is_default()).map(|(r, c, s)| ((r, c), s)).collect();
        self.default_font = default_font;
    }

    pub fn style_of(&self, row: u32, col: u32) -> Option<&Style> {
        self.styles.get(&(row, col))
    }

    fn put_style(&mut self, key: (u32, u32), s: Style) {
        if s.is_default() {
            self.styles.remove(&key);
        } else {
            self.styles.insert(key, s);
        }
    }

    /// Applies a style patch to every cell of the range (one undo step).
    pub fn set_style(&mut self, range: Range, patch: &Map<String, Json>) -> Result<Vec<CellView>, String> {
        // Validate once before touching anything
        Style::default().apply(patch)?;
        let keys: Vec<_> = range.cells().collect();
        let before = self.capture(&keys);
        for &k in &keys {
            let mut s = self.styles.get(&k).cloned().unwrap_or_default();
            s.apply(patch)?;
            self.put_style(k, s);
        }
        self.record("style".into(), range, before);
        Ok(self.views_in(range))
    }

    /// Draws or removes borders with a preset, line style and color (GRD-FMT-005). Removing
    /// also clears the facing edges of neighbouring cells, since a shared edge belongs to both.
    pub fn set_border(&mut self, range: Range, preset: &str, line: &str, color: Option<String>) -> Result<Vec<CellView>, String> {
        if !BORDER_PRESETS.contains(&preset) {
            return Err(format!("unknown border preset {preset}"));
        }
        if !EDGE_STYLES.contains(&line) {
            return Err(format!("unknown line style {line}"));
        }
        let color = color.as_deref().and_then(norm_color);
        let edge = |style: &str| Some(Edge { style: style.into(), color: color.clone() });
        let (top, bottom, left, right) = (range.start.row, range.end.row, range.start.col, range.end.col);
        // Cells touched: the range plus a ring around it (for "none")
        let ring = Range::new(
            super::address::CellRef::new(top.saturating_sub(1), left.saturating_sub(1)),
            super::address::CellRef::new(bottom + 1, right + 1),
        );
        let keys: Vec<_> = if preset == "none" { ring.cells().collect() } else { range.cells().collect() };
        let before = self.capture(&keys);
        for (r, c) in range.cells() {
            let mut s = self.styles.get(&(r, c)).cloned().unwrap_or_default();
            match preset {
                "none" => {
                    s.border_top = None;
                    s.border_bottom = None;
                    s.border_left = None;
                    s.border_right = None;
                }
                "all" => {
                    s.border_top = edge(line);
                    s.border_bottom = edge(line);
                    s.border_left = edge(line);
                    s.border_right = edge(line);
                }
                "inside" => {
                    if r > top { s.border_top = edge(line) }
                    if r < bottom { s.border_bottom = edge(line) }
                    if c > left { s.border_left = edge(line) }
                    if c < right { s.border_right = edge(line) }
                }
                "outside" | "thick_outside" => {
                    let l = if preset == "thick_outside" { "thick" } else { line };
                    if r == top { s.border_top = edge(l) }
                    if r == bottom { s.border_bottom = edge(l) }
                    if c == left { s.border_left = edge(l) }
                    if c == right { s.border_right = edge(l) }
                }
                "bottom" if r == bottom => s.border_bottom = edge(line),
                "double_bottom" if r == bottom => s.border_bottom = edge("double"),
                "top" if r == top => s.border_top = edge(line),
                "left" if c == left => s.border_left = edge(line),
                "right" if c == right => s.border_right = edge(line),
                "top_bottom" => {
                    if r == top { s.border_top = edge(line) }
                    if r == bottom { s.border_bottom = edge(line) }
                }
                _ => {}
            }
            self.put_style((r, c), s);
        }
        if preset == "none" {
            for (r, c) in ring.cells().filter(|&(r, c)| !range.contains(r, c)) {
                let Some(mut s) = self.styles.get(&(r, c)).cloned() else { continue };
                let inside_cols = c >= left && c <= right;
                let inside_rows = r >= top && r <= bottom;
                if inside_cols && r + 1 == top { s.border_bottom = None }
                if inside_cols && r == bottom + 1 { s.border_top = None }
                if inside_rows && c + 1 == left { s.border_right = None }
                if inside_rows && c == right + 1 { s.border_left = None }
                self.put_style((r, c), s);
            }
        }
        self.record("border".into(), range, before);
        let mut shown: BTreeSet<(u32, u32)> = keys.into_iter().filter(|k| self.styles.contains_key(k) || self.cells.contains_key(k)).collect();
        // Cells whose borders were removed must be redrawn even if now unstyled
        shown.extend(range.cells());
        Ok(shown.into_iter().map(|(r, c)| self.view(r, c)).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::super::address::{CellRef, Range};
    use super::super::sheet::Sheet;
    use super::*;
    use serde_json::json;

    fn r(r1: u32, c1: u32, r2: u32, c2: u32) -> Range {
        Range::new(CellRef::new(r1, c1), CellRef::new(r2, c2))
    }
    fn patch(v: Json) -> Map<String, Json> {
        v.as_object().unwrap().clone()
    }

    #[test]
    fn patches_apply_validate_and_undo() {
        let mut s = Sheet::new("x");
        s.set(0, 0, "1").unwrap();
        s.set_style(r(0, 0, 1, 1), &patch(json!({"bold": true, "fill": "#ffcc00", "hAlign": "center", "size": 14}))).unwrap();
        let st = s.style_of(1, 1).unwrap();
        assert!(st.bold && st.fill.as_deref() == Some("FFCC00") && st.size == Some(14.0));
        assert_eq!(s.view(0, 0).style.as_ref().unwrap().h_align.as_deref(), Some("center"));
        // Invalid values change nothing
        assert!(s.set_style(r(0, 0, 0, 0), &patch(json!({"bold": false, "fill": "giallo"}))).is_err());
        assert!(s.style_of(0, 0).unwrap().bold);
        // Resetting every field leaves no style
        s.set_style(r(0, 0, 1, 1), &patch(json!({"bold": false, "fill": null, "hAlign": "general", "size": null}))).unwrap();
        assert!(s.style_of(0, 0).is_none());
        s.undo();
        assert!(s.style_of(1, 1).unwrap().bold);
        // Content edits keep the style; clearing contents too
        s.set(1, 1, "x").unwrap();
        s.clear(r(1, 1, 1, 1));
        assert!(s.style_of(1, 1).unwrap().bold);
        s.set_style(r(0, 0, 0, 0), &patch(json!({"indentBy": -3}))).unwrap();
        assert_eq!(s.style_of(0, 0).unwrap().indent, 0);
    }

    #[test]
    fn border_presets() {
        let mut s = Sheet::new("x");
        s.set_border(r(1, 1, 2, 2), "outside", "thin", None).unwrap();
        let b = |s: &Sheet, row, col| {
            let st = s.style_of(row, col).cloned().unwrap_or_default();
            [st.border_top.is_some(), st.border_right.is_some(), st.border_bottom.is_some(), st.border_left.is_some()]
        };
        assert_eq!(b(&s, 1, 1), [true, false, false, true]);
        assert_eq!(b(&s, 2, 2), [false, true, true, false]);
        s.set_border(r(1, 1, 2, 2), "inside", "dashed", Some("#ff0000".into())).unwrap();
        assert_eq!(b(&s, 1, 1), [true, true, true, true]);
        assert_eq!(s.style_of(1, 1).unwrap().border_right.as_ref().unwrap().color.as_deref(), Some("FF0000"));
        // A neighbour's facing edge goes away with "none"
        s.set_border(r(0, 1, 0, 1), "bottom", "thin", None).unwrap();
        s.set_border(r(1, 1, 1, 1), "none", "thin", None).unwrap();
        assert_eq!(b(&s, 0, 1), [false, false, false, false]);
        assert_eq!(b(&s, 1, 1), [false, false, false, false]);
        assert!(s.set_border(r(0, 0, 0, 0), "zigzag", "thin", None).is_err());
        s.undo();
        assert_eq!(b(&s, 0, 1), [false, false, true, false]);
    }
}
