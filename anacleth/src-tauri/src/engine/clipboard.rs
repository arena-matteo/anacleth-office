//! Cut, copy and paste of cells (GRD-CEL-014, XCT-CLP-001/002).
//!
//! A copy keeps the cells in invariant form (formulas, number formats) and also as text for
//! other programs: tab-separated values as shown, plus an HTML table. Pasting our own copy
//! adjusts relative references; a destination that is a multiple of the copied size is
//! tiled. Cut moves the cells when pasted: references to them, in the moved formulas and in
//! the rest of the sheet, follow (GRD-FX-011). Text from other programs is split at tabs and
//! line breaks and read as if typed, in the regional format.

use super::address::{CellRef, MAX_COLS, MAX_ROWS, Range};
use super::parser::{self, Expr};
use super::sheet::{Cell, CellView, Sheet, invariant_input, parse_entry, parse_local};
use super::style::Style;
use super::value::Value;
use super::condfmt::{self, CfFormat, Kind, Rule};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ClipCell {
    /// Position inside the copied block
    pub r: u32,
    pub c: u32,
    /// Invariant content, as files store it
    pub input: String,
    pub format: Option<String>,
    #[serde(default)]
    pub style: Option<super::style::Style>,
    /// The value shown, in invariant form (what Paste Values writes)
    #[serde(default)]
    pub value: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Clip {
    pub rows: u32,
    pub cols: u32,
    /// Top-left of the copied block in its sheet
    pub src_row: u32,
    pub src_col: u32,
    /// Cells with content or a format; the others are empty
    pub cells: Vec<ClipCell>,
    /// Tab-separated shown values: what other programs receive, and how a paste recognizes
    /// that the system clipboard still holds this copy.
    pub text: String,
    pub html: String,
    pub cut: bool,
    /// Widths of the copied columns (None = default), for Paste Special › Column widths
    #[serde(default)]
    pub widths: Vec<Option<f64>>,
    /// Merged areas inside the copy, relative to its top-left: [r1, c1, r2, c2]
    #[serde(default)]
    pub merges: Vec<[u32; 4]>,
    /// The sheet copied from (its id in the workbook), for a cut moved to another sheet.
    #[serde(default)]
    pub sheet: Option<u32>,
    /// Conditional formatting of the copied cells: pasting formats brings it along.
    #[serde(default)]
    pub cf: Vec<ClipRule>,
}

/// A conditional formatting rule of a copy: rectangles relative to the copied block
/// [r1, c1, r2, c2]; formulas relative to the first one, as in a sheet.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ClipRule {
    pub kind: Kind,
    pub format: CfFormat,
    pub stop: bool,
    pub ranges: Vec<[u32; 4]>,
}

impl Clip {
    pub fn source(&self) -> Range {
        Range::new(
            CellRef::new(self.src_row, self.src_col),
            CellRef::new(self.src_row + self.rows - 1, self.src_col + self.cols - 1),
        )
    }
}

/// What Paste Special writes (GRD-CEL-015).
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PasteWhat {
    #[default]
    All,
    Formulas,
    Values,
    Formats,
    AllExceptBorders,
    ColumnWidths,
    FormulasAndNumberFormats,
    ValuesAndNumberFormats,
}

/// How copied numbers combine with the destination (GRD-CEL-016): destination op source.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PasteOp {
    #[default]
    None,
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct PasteSpecial {
    pub what: PasteWhat,
    pub op: PasteOp,
    /// Blank copied cells leave the destination as it is
    pub skip_blanks: bool,
    /// Rows become columns
    pub transpose: bool,
    /// Formulas pointing at the copied cells instead of their content
    pub link: bool,
}

impl PasteWhat {
    fn content(self) -> bool {
        !matches!(self, PasteWhat::Formats | PasteWhat::ColumnWidths)
    }
    fn values(self) -> bool {
        matches!(self, PasteWhat::Values | PasteWhat::ValuesAndNumberFormats)
    }
    fn number_format(self) -> bool {
        matches!(self, PasteWhat::All | PasteWhat::Formats | PasteWhat::AllExceptBorders | PasteWhat::FormulasAndNumberFormats | PasteWhat::ValuesAndNumberFormats)
    }
    fn style(self) -> bool {
        matches!(self, PasteWhat::All | PasteWhat::Formats | PasteWhat::AllExceptBorders)
    }
}

/// The style with rows and columns swapped: top border becomes left, and so on.
fn transposed_style(st: Style) -> Style {
    Style { border_top: st.border_left.clone(), border_left: st.border_top.clone(), border_right: st.border_bottom.clone(), border_bottom: st.border_right.clone(), ..st }
}

/// The destination's borders on the source's style (Paste Special › All except borders).
fn keep_borders(src: Option<Style>, dest: Option<&Style>) -> Option<Style> {
    let d = dest.cloned().unwrap_or_default();
    let st = Style { border_top: d.border_top, border_right: d.border_right, border_bottom: d.border_bottom, border_left: d.border_left, ..src.unwrap_or_default() };
    (!st.is_default()).then_some(st)
}

fn number_of(input: &str) -> Option<f64> {
    match parse_entry(input) {
        Ok((None, Value::Number(n))) => Some(n),
        Ok((None, Value::Empty)) => Some(0.0),
        _ => None,
    }
}

/// Destination op source, for Paste Special operations. None = leave the destination.
fn combine(dest: Option<&Cell>, src: &Cell, op: PasteOp) -> Option<Cell> {
    use parser::BinOp;
    let bin = match op {
        PasteOp::None => return Some(src.clone()),
        PasteOp::Add => BinOp::Add,
        PasteOp::Subtract => BinOp::Sub,
        PasteOp::Multiply => BinOp::Mul,
        PasteOp::Divide => BinOp::Div,
    };
    // Text (or another non-number) in the copy replaces the destination; text there stays.
    let src_expr = match &src.formula {
        Some(f) => f.clone(),
        None => match number_of(&src.input) {
            Some(n) => Expr::Number(n),
            None => return Some(src.clone()),
        },
    };
    let dest_expr = match dest {
        None => Expr::Number(0.0),
        Some(d) => match &d.formula {
            Some(f) => f.clone(),
            None => Expr::Number(number_of(&d.input)?),
        },
    };
    if let (Expr::Number(a), Expr::Number(b)) = (&dest_expr, &src_expr) {
        let v = match bin {
            BinOp::Add => Value::Number(a + b),
            BinOp::Sub => Value::Number(a - b),
            BinOp::Mul => Value::Number(a * b),
            _ if *b == 0.0 => Value::Error(super::value::ErrorKind::Div0),
            _ => Value::Number(a / b),
        };
        return cell_from_input(invariant_input(&v));
    }
    let f = Expr::Binary(bin, Box::new(dest_expr), Box::new(src_expr));
    Some(with_formula(src, f))
}

impl Clip {
    /// Text from another program as a copy (for Paste Special): each field read as typed,
    /// as if it had been copied at `at`.
    pub fn from_text(text: &str, loc: super::locale::Locale, at: CellRef) -> Clip {
        let text = text.strip_suffix('\n').unwrap_or(text);
        let text = text.strip_suffix('\r').unwrap_or(text);
        let rows = crate::files::csv::parse(text, '\t');
        let mut cells = Vec::new();
        for (r, row) in rows.iter().enumerate() {
            for (c, field) in row.iter().enumerate() {
                let (input, format, value) = match parse_local(field, loc, "") {
                    Ok(p) => (p.input, p.format, invariant_input(&p.value)),
                    Err(_) => (format!("'{field}"), None, format!("'{field}")),
                };
                if !input.is_empty() {
                    cells.push(ClipCell { r: r as u32, c: c as u32, value: if value.is_empty() { input.clone() } else { value }, input, format, style: None });
                }
            }
        }
        Clip {
            rows: rows.len().max(1) as u32,
            cols: rows.iter().map(Vec::len).max().unwrap_or(1).max(1) as u32,
            src_row: at.row,
            src_col: at.col,
            cells,
            text: text.to_string(),
            html: String::new(),
            cut: false,
            widths: Vec::new(),
            merges: Vec::new(),
            sheet: None,
            cf: Vec::new(),
        }
    }
}

pub struct Pasted {
    /// The cells written (selected after the paste)
    pub range: Range,
    pub cells: Vec<CellView>,
}

fn overlaps(a: &Range, b: &Range) -> bool {
    a.start.row <= b.end.row && b.start.row <= a.end.row && a.start.col <= b.end.col && b.start.col <= a.end.col
}

/// A field for tab-separated text: quoted when it holds a tab, a line break or a quote.
fn tsv_field(s: &str) -> String {
    if s.contains(['\t', '\n', '\r', '"']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_string() }
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn block(start: CellRef, rows: u32, cols: u32) -> Result<Range, String> {
    if start.row as u64 + rows as u64 > MAX_ROWS as u64 || start.col as u64 + cols as u64 > MAX_COLS as u64 {
        return Err("OUT_OF_SHEET".into());
    }
    Ok(Range::new(start, CellRef::new(start.row + rows - 1, start.col + cols - 1)))
}

/// A stored cell from invariant content, as a file would give it.
pub(super) fn cell_from_input(input: String) -> Option<Cell> {
    match parse_entry(&input) {
        _ if input.is_empty() => None,
        Ok((formula, value)) => Some(Cell { input, formula, value }),
        // A formula this version cannot read travels unchanged (as when loading a file).
        Err(_) => Some(Cell { input, formula: None, value: Value::Empty }),
    }
}

/// The copied merged areas placed on every tile of `target` (swapped when transposing),
/// leaving out those that would run past the sheet.
fn tiled_merges(clip: &Clip, target: &Range, h: u32, w: u32, transpose: bool) -> Vec<Range> {
    let mut out = Vec::new();
    for tr in (0..target.rows()).step_by(h as usize) {
        for tc in (0..target.cols()).step_by(w as usize) {
            for m in &clip.merges {
                let [r1, c1, r2, c2] = if transpose { [m[1], m[0], m[3], m[2]] } else { *m };
                let (a, b) = (target.start.row + tr, target.start.col + tc);
                if a as u64 + r2 as u64 >= MAX_ROWS as u64 || b as u64 + c2 as u64 >= MAX_COLS as u64 {
                    continue;
                }
                out.push(Range::new(CellRef::new(a + r1, b + c1), CellRef::new(a + r2, b + c2)));
            }
        }
    }
    out
}

pub(super) fn with_formula(cell: &Cell, f: Expr) -> Cell {
    Cell { input: format!("={}", parser::to_text(&f)), formula: Some(f), value: cell.value.clone() }
}

/// The rules of a copy placed on `target`, repeated for each copy of the block when it is
/// tiled (`h`×`w` = the block). One rule per copied rule: its formulas, relative to its
/// first cell, follow each copy as relative references do.
fn placed_rules(clip: &Clip, target: &Range, h: u32, w: u32) -> Vec<Rule> {
    let mut out = Vec::new();
    for cr in &clip.cf {
        let mut ranges = Vec::new();
        for tr in (0..target.rows()).step_by(h as usize) {
            for tc in (0..target.cols()).step_by(w as usize) {
                let (r0, c0) = (target.start.row + tr, target.start.col + tc);
                for g in &cr.ranges {
                    ranges.push(Range::new(CellRef::new(r0 + g[0], c0 + g[1]), CellRef::new(r0 + g[2], c0 + g[3])));
                }
            }
        }
        if !ranges.is_empty() {
            out.push(Rule { kind: cr.kind.clone(), format: cr.format.clone(), ranges, stop: cr.stop });
        }
    }
    out
}

impl Sheet {
    /// Pasting formats on `target`: its rules give way to those of the copy (put on top).
    /// Returns the rules before, for the undo step.
    fn paste_rules(&mut self, clip: &Clip, target: &Range, h: u32, w: u32) -> Vec<Rule> {
        let before = self.cf.clone();
        if clip.html.is_empty() {
            return before; // text from another program: no formats of its own
        }
        let mut rules = placed_rules(clip, target, h, w);
        rules.extend(condfmt::trim_rules(&self.cf, target));
        self.cf = rules;
        before
    }

    /// Copies (or, with `cut`, marks for moving) a range.
    pub fn copy(&self, range: Range, cut: bool) -> Clip {
        let mut cells = Vec::new();
        let mut text = String::new();
        let mut html = String::from("<meta name=\"generator\" content=\"Anacleth\"><table>");
        for r in range.start.row..=range.end.row {
            html.push_str("<tr>");
            for c in range.start.col..=range.end.col {
                let input = self.cells.get(&(r, c)).map(|x| x.input.clone()).unwrap_or_default();
                let value = self.cells.get(&(r, c)).map(|x| invariant_input(&x.value)).unwrap_or_default();
                let format = self.formats.get(&(r, c)).cloned();
                let style = self.styles.get(&(r, c)).cloned();
                if !input.is_empty() || format.is_some() || style.is_some() {
                    cells.push(ClipCell { r: r - range.start.row, c: c - range.start.col, input, format, style, value });
                }
                let shown = self.view(r, c).display;
                if c > range.start.col {
                    text.push('\t');
                }
                text.push_str(&tsv_field(&shown));
                html.push_str(&format!("<td>{}</td>", html_escape(&shown)));
            }
            text.push('\n');
            html.push_str("</tr>");
        }
        html.push_str("</table>");
        let widths = (range.start.col..=range.end.col).map(|c| self.dims.cols.get(&c).and_then(|d| d.size)).collect();
        let merges = self.merges_inside(&range);
        let (r0, c0) = (range.start.row, range.start.col);
        let cf = condfmt::rules_inside(&self.cf, &range)
            .into_iter()
            .map(|r| ClipRule { ranges: r.ranges.iter().map(|g| [g.start.row - r0, g.start.col - c0, g.end.row - r0, g.end.col - c0]).collect(), kind: r.kind, format: r.format, stop: r.stop })
            .collect();
        Clip { rows: range.rows(), cols: range.cols(), src_row: range.start.row, src_col: range.start.col, cells, text, html, cut, widths, merges, sheet: None, cf }
    }

    /// Pastes our own copy onto the selection. A cut moves the cells (once: the caller
    /// forgets the clip afterwards).
    pub fn paste(&mut self, clip: &Clip, sel: Range) -> Result<Pasted, String> {
        if clip.cut {
            return self.paste_cut(clip, sel.start);
        }
        // Tile when the selection is a multiple of the copied block, otherwise paste its size.
        let tiled = (sel.rows() > clip.rows || sel.cols() > clip.cols) && sel.rows() % clip.rows == 0 && sel.cols() % clip.cols == 0;
        let (rows, cols) = if tiled { (sel.rows(), sel.cols()) } else { (clip.rows, clip.cols) };
        let target = block(sel.start, rows, cols)?;
        let by_pos: HashMap<(u32, u32), &ClipCell> = clip.cells.iter().map(|x| ((x.r, x.c), x)).collect();
        let keys: Vec<_> = target.cells().collect();
        let before = self.capture(&keys);
        let dims_before = self.dims.clone();
        self.put_merges(&target, tiled_merges(clip, &target, clip.rows, clip.cols, false));
        for (r, c) in target.cells() {
            let (sr, sc) = ((r - target.start.row) % clip.rows, (c - target.start.col) % clip.cols);
            let src = by_pos.get(&(sr, sc));
            let (dr, dc) = (r as i64 - (clip.src_row + sr) as i64, c as i64 - (clip.src_col + sc) as i64);
            let cell = src.and_then(|x| cell_from_input(x.input.clone())).map(|cell| match &cell.formula {
                Some(f) => with_formula(&cell, parser::shift(f, dr, dc)),
                None => cell,
            });
            match src.and_then(|x| x.format.clone()) {
                Some(f) => self.formats.insert((r, c), f),
                None => self.formats.remove(&(r, c)),
            };
            match src.and_then(|x| x.style.clone()) {
                Some(st) => self.styles.insert((r, c), st),
                None => self.styles.remove(&(r, c)),
            };
            self.place((r, c), cell);
        }
        let cf_before = self.paste_rules(clip, &target, clip.rows, clip.cols);
        Ok(self.finish_with_rules("paste", target, keys, before, Some(dims_before), Some(cf_before)))
    }

    fn paste_cut(&mut self, clip: &Clip, at: CellRef) -> Result<Pasted, String> {
        let source = clip.source();
        let target = block(at, clip.rows, clip.cols)?;
        let (dr, dc) = (target.start.row as i64 - source.start.row as i64, target.start.col as i64 - source.start.col as i64);
        // Formulas elsewhere that read the moved cells are rewritten too.
        let readers: Vec<_> = self
            .cells
            .iter()
            .filter(|(k, cell)| {
                !source.contains(k.0, k.1) && !target.contains(k.0, k.1) && cell.formula.is_some()
            })
            .map(|(k, _)| *k)
            .filter(|k| self.reads(*k, &source))
            .collect();
        let mut keys: BTreeSet<(u32, u32)> = source.cells().chain(target.cells()).collect();
        keys.extend(readers.iter().copied());
        let keys: Vec<_> = keys.into_iter().collect();
        let before = self.capture(&keys);
        let dims_before = self.dims.clone();
        let moved: Vec<Range> = self.merges_inside(&source).iter().map(|m| Range::new(CellRef::new(target.start.row + m[0], target.start.col + m[1]), CellRef::new(target.start.row + m[2], target.start.col + m[3]))).collect();
        self.dims.merges.retain(|m| !(source.contains(m.start.row, m.start.col) && source.contains(m.end.row, m.end.col)));
        self.put_merges(&target, moved);

        let moving: Vec<_> = source
            .cells()
            .map(|k| (k, self.cells.get(&k).cloned(), self.formats.get(&k).cloned(), self.styles.get(&k).cloned()))
            .collect();
        for (k, _, _, _) in &moving {
            self.place(*k, None);
            self.formats.remove(k);
            self.styles.remove(k);
        }
        for ((r, c), cell, format, style) in moving {
            let to = ((r as i64 + dr) as u32, (c as i64 + dc) as u32);
            let cell = cell.map(|cell| match &cell.formula {
                Some(f) => with_formula(&cell, parser::relocate(f, &source, dr, dc)),
                None => cell,
            });
            if let Some(f) = format {
                self.formats.insert(to, f);
            }
            if let Some(st) = style {
                self.styles.insert(to, st);
            }
            self.place(to, cell);
        }
        for k in readers {
            let Some(cell) = self.cells.get(&k).cloned() else { continue };
            if let Some(f) = &cell.formula {
                self.place(k, Some(with_formula(&cell, parser::relocate(f, &source, dr, dc))));
            }
        }
        // The rules of the moved cells move with them
        let cf_before = self.cf.clone();
        let moved_cf = condfmt::rules_inside(&self.cf, &source);
        let mut rules: Vec<Rule> = moved_cf
            .into_iter()
            .map(|r| Rule { ranges: r.ranges.iter().map(|g| Range::new(CellRef::new((g.start.row as i64 + dr) as u32, (g.start.col as i64 + dc) as u32), CellRef::new((g.end.row as i64 + dr) as u32, (g.end.col as i64 + dc) as u32))).collect(), ..r })
            .collect();
        rules.extend(condfmt::trim_rules(&condfmt::trim_rules(&self.cf, &source), &target));
        self.cf = rules;
        Ok(self.finish_with_rules("cut", target, keys, before, Some(dims_before), Some(cf_before)))
    }

    /// Paste Special (GRD-CEL-015/016). A cut cannot be pasted this way ("CUT").
    pub fn paste_special(&mut self, clip: &Clip, sel: Range, opt: PasteSpecial) -> Result<Pasted, String> {
        self.paste_parts(clip, sel, opt, "paste_special")
    }

    /// Format Painter (GRD-FMT-013): the copied formats, tiled over the selection.
    pub fn paint_formats(&mut self, clip: &Clip, sel: Range) -> Result<Pasted, String> {
        self.paste_parts(clip, sel, PasteSpecial { what: PasteWhat::Formats, ..Default::default() }, "paint")
    }

    fn paste_parts(&mut self, clip: &Clip, sel: Range, opt: PasteSpecial, label: &str) -> Result<Pasted, String> {
        if clip.cut {
            return Err("CUT".into());
        }
        if opt.link {
            return self.paste_link(clip, sel);
        }
        if opt.what == PasteWhat::ColumnWidths {
            let target = block(CellRef::new(sel.start.row, sel.start.col), 1, clip.cols)?;
            let before = self.dims.clone();
            for (i, w) in clip.widths.iter().enumerate() {
                let c = sel.start.col + i as u32;
                let mut d = self.dims.cols.get(&c).cloned().unwrap_or_default();
                d.size = *w;
                if d.size.is_none() && !d.hidden {
                    self.dims.cols.remove(&c);
                } else {
                    self.dims.cols.insert(c, d);
                }
            }
            self.record_dims("paste_widths".into(), target, before);
            return Ok(Pasted { range: Range::new(sel.start, CellRef::new(sel.start.row, target.end.col)), cells: Vec::new() });
        }
        let (h, w) = if opt.transpose { (clip.cols, clip.rows) } else { (clip.rows, clip.cols) };
        let tiled = (sel.rows() > h || sel.cols() > w) && sel.rows() % h == 0 && sel.cols() % w == 0;
        let (rows, cols) = if tiled { (sel.rows(), sel.cols()) } else { (h, w) };
        let target = block(sel.start, rows, cols)?;
        let by_pos: HashMap<(u32, u32), &ClipCell> = clip.cells.iter().map(|x| ((x.r, x.c), x)).collect();
        let keys: Vec<_> = target.cells().collect();
        let before = self.capture(&keys);
        let dims_before = self.dims.clone();
        if opt.what.style() {
            self.put_merges(&target, tiled_merges(clip, &target, h, w, opt.transpose));
        }
        for (r, c) in target.cells() {
            let (tr, tc) = ((r - target.start.row) % h, (c - target.start.col) % w);
            let (sr, sc) = if opt.transpose { (tc, tr) } else { (tr, tc) };
            let src = by_pos.get(&(sr, sc)).copied();
            let blank = src.is_none_or(|x| x.input.is_empty());
            if opt.skip_blanks && blank {
                continue;
            }
            if opt.what.content() {
                let from = (clip.src_row + sr, clip.src_col + sc);
                let new = src.and_then(|x| {
                    if opt.what.values() {
                        return cell_from_input(x.value.clone());
                    }
                    let cell = cell_from_input(x.input.clone())?;
                    Some(match &cell.formula {
                        Some(f) if opt.transpose => with_formula(&cell, parser::transpose_shift(f, from, (r, c))),
                        Some(f) => with_formula(&cell, parser::shift(f, r as i64 - from.0 as i64, c as i64 - from.1 as i64)),
                        None => cell,
                    })
                });
                let new = match (opt.op, new) {
                    (PasteOp::None, new) => Some(new),
                    // An empty copied cell changes nothing when combining
                    (_, None) => None,
                    (op, Some(n)) => {
                        let dest = self.cells.get(&(r, c)).cloned();
                        combine(dest.as_ref(), &n, op).map(Some)
                    }
                };
                if let Some(new) = new {
                    self.place((r, c), new);
                }
            }
            if opt.what.number_format() {
                match src.and_then(|x| x.format.clone()) {
                    Some(f) => self.formats.insert((r, c), f),
                    None => self.formats.remove(&(r, c)),
                };
            }
            if opt.what.style() {
                let mut st = src.and_then(|x| x.style.clone());
                if opt.transpose {
                    st = st.map(transposed_style);
                }
                if opt.what == PasteWhat::AllExceptBorders {
                    st = keep_borders(st, self.styles.get(&(r, c)));
                }
                match st {
                    Some(st) => self.styles.insert((r, c), st),
                    None => self.styles.remove(&(r, c)),
                };
            }
        }
        // Formats bring the conditional formatting along (not when transposing: kept as it was)
        let cf_before = (opt.what.style() && !opt.transpose).then(|| self.paste_rules(clip, &target, h, w));
        Ok(self.finish_with_rules(label, target, keys, before, Some(dims_before), cf_before))
    }

    /// Paste Link: each cell gets a formula reading the copied cell.
    fn paste_link(&mut self, clip: &Clip, sel: Range) -> Result<Pasted, String> {
        let target = block(sel.start, clip.rows, clip.cols)?;
        let keys: Vec<_> = target.cells().collect();
        let before = self.capture(&keys);
        for (r, c) in target.cells() {
            let src = CellRef::new(clip.src_row + r - target.start.row, clip.src_col + c - target.start.col);
            let f = Expr::Ref(src);
            self.place((r, c), Some(Cell { input: format!("={}", parser::to_text(&f)), formula: Some(f), value: Value::Empty }));
        }
        Ok(self.finish("paste_link", target, keys, before, None))
    }

    /// True when the formula in `k` reads a cell of `block`.
    fn reads(&self, k: (u32, u32), block: &Range) -> bool {
        let Some(f) = self.cells.get(&k).and_then(|c| c.formula.as_ref()) else { return false };
        let deps = self.deps_of(f, k);
        deps.iter().any(|d| self.is_local(d) && overlaps(&d.1, block))
    }

    /// Text from another program: split at tabs and line breaks, each field read as typed.
    pub fn paste_text(&mut self, text: &str, at: CellRef) -> Result<Pasted, String> {
        let text = text.strip_suffix('\n').unwrap_or(text);
        let text = text.strip_suffix('\r').unwrap_or(text);
        let rows = crate::files::csv::parse(text, '\t');
        let height = rows.len().max(1) as u32;
        let width = rows.iter().map(Vec::len).max().unwrap_or(1).max(1) as u32;
        let target = block(at, height, width)?;
        let keys: Vec<_> = target.cells().collect();
        let before = self.capture(&keys);
        for (r, c) in target.cells() {
            let field = rows.get((r - at.row) as usize).and_then(|row| row.get((c - at.col) as usize)).map(String::as_str).unwrap_or("");
            match parse_local(field, self.locale, self.format_of(r, c)) {
                Ok(p) => self.put((r, c), p),
                // Not a valid formula: kept as text, as the reference does for pasted text
                Err(_) => self.place((r, c), Some(Cell { input: format!("'{field}"), formula: None, value: Value::Text(field.into()) })),
            }
        }
        Ok(self.finish("paste", target, keys, before, None))
    }

    fn finish(&mut self, label: &str, target: Range, keys: Vec<(u32, u32)>, before: Vec<((u32, u32), super::history::CellState)>, dims_before: Option<super::dims::Dims>) -> Pasted {
        self.finish_with_rules(label, target, keys, before, dims_before, None)
    }

    fn finish_with_rules(&mut self, label: &str, target: Range, keys: Vec<(u32, u32)>, before: Vec<((u32, u32), super::history::CellState)>, dims_before: Option<super::dims::Dims>, cf_before: Option<Vec<Rule>>) -> Pasted {
        let dirty = self.dirty_with_volatile(&keys);
        self.recalc(&dirty);
        self.record_edit(label.into(), target, before, dims_before, cf_before);
        let mut shown: BTreeSet<(u32, u32)> = keys.into_iter().collect();
        shown.extend(dirty);
        Pasted { range: target, cells: shown.into_iter().map(|(r, c)| self.view(r, c)).collect() }
    }
}

#[cfg(test)]
mod tests {
    use super::super::sheet::{Sheet, a1};
    use super::*;

    fn r(a: &str, b: &str) -> Range {
        let (x, y) = (a1(a), a1(b));
        Range::new(CellRef::new(x.0, x.1), CellRef::new(y.0, y.1))
    }
    fn at(a: &str) -> Range {
        r(a, a)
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
    fn bar(s: &Sheet, k: &str) -> String {
        let (row, col) = a1(k);
        s.view(row, col).input
    }

    #[test]
    fn copy_gives_tab_separated_text_and_html() {
        let s = sheet(&[("A1", "1"), ("B1", "a\tb"), ("A2", "=A1*2")]);
        let clip = s.copy(r("A1", "B2"), false);
        assert_eq!(clip.text, "1\t\"a\tb\"\n2\t\n");
        assert!(clip.html.contains("<td>2</td>"));
        assert_eq!((clip.rows, clip.cols, clip.cells.len()), (2, 2, 3));
    }

    #[test]
    fn paste_adjusts_relative_references_and_keeps_absolute_ones() {
        let mut s = sheet(&[("A1", "1"), ("A2", "2"), ("B1", "=A1*10+$A$1")]);
        s.set_format(at("B1"), "0.00");
        let clip = s.copy(at("B1"), false);
        let p = s.paste(&clip, at("B2")).unwrap();
        assert_eq!(bar(&s, "B2"), "=A2*10+$A$1");
        assert_eq!(show(&s, "B2"), "21.00");
        assert_eq!(p.range, at("B2"));
        // Off the sheet: #REF!
        let clip = s.copy(at("B2"), false);
        s.paste(&clip, at("B1")).unwrap();
        assert_eq!(bar(&s, "B1"), "=A1*10+$A$1");
        s.paste(&s.copy(at("A1"), false), at("C3")).unwrap();
        let clip = sheet(&[("B2", "=A1")]).copy(at("B2"), false);
        s.paste(&clip, at("A1")).unwrap();
        assert_eq!(show(&s, "A1"), "#REF!");
    }

    #[test]
    fn paste_tiles_a_multiple_selection_and_is_one_undo_step() {
        let mut s = sheet(&[("A1", "x"), ("B1", "=A1&\"!\"")]);
        let clip = s.copy(r("A1", "B1"), false);
        let p = s.paste(&clip, r("A3", "D4")).unwrap();
        assert_eq!(p.range, r("A3", "D4"));
        assert_eq!(show(&s, "D4"), "x!");
        assert_eq!(bar(&s, "D4"), "=C4&\"!\"");
        s.undo();
        assert_eq!(show(&s, "D4"), "");
        assert_eq!(show(&s, "A3"), "");
        // A selection that is not a multiple gets the copied size
        let p = s.paste(&clip, r("A3", "C3")).unwrap();
        assert_eq!(p.range, r("A3", "B3"));
    }

    #[test]
    fn cut_moves_cells_and_references_follow() {
        let mut s = sheet(&[("A1", "5"), ("A2", "=A1*2"), ("C1", "=SUM(A1:A2)"), ("C2", "=A1+B9")]);
        s.set_format(at("A1"), "0.0");
        let clip = s.copy(r("A1", "A2"), true);
        let p = s.paste(&clip, at("B5")).unwrap();
        assert_eq!(p.range, r("B5", "B6"));
        assert_eq!((show(&s, "A1"), show(&s, "A2")), (String::new(), String::new()));
        assert_eq!(show(&s, "B5"), "5.0");
        assert_eq!(bar(&s, "B6"), "=B5*2");
        assert_eq!(bar(&s, "C1"), "=SUM(B5:B6)");
        assert_eq!(bar(&s, "C2"), "=B5+B9");
        assert_eq!(show(&s, "C1"), "15");
        // One undo step brings everything back
        s.undo();
        assert_eq!(show(&s, "A1"), "5.0");
        assert_eq!(bar(&s, "C1"), "=SUM(A1:A2)");
        assert_eq!(show(&s, "B5"), "");
    }

    #[test]
    fn text_from_other_programs_is_read_in_the_locale() {
        let mut s = Sheet::new("x");
        s.set_locale(super::super::locale::IT);
        let p = s.paste_text("1,5\t16/11/2026\r\n=A1*2\tciao\r\n", CellRef::new(0, 0)).unwrap();
        assert_eq!(p.range, r("A1", "B2"));
        assert_eq!(show(&s, "A1"), "1,5");
        assert_eq!(show(&s, "B1"), "16/11/2026");
        assert_eq!(show(&s, "A2"), "3");
        assert_eq!(show(&s, "B2"), "ciao");
        s.paste_text("=SUM(", CellRef::new(5, 0)).unwrap();
        assert_eq!(show(&s, "A6"), "=SUM(");
    }

    fn special(what: PasteWhat) -> PasteSpecial {
        PasteSpecial { what, ..Default::default() }
    }

    #[test]
    fn paste_values_formats_and_number_formats() {
        let mut s = sheet(&[("A1", "2"), ("A2", "=A1*10")]);
        s.set_format(at("A2"), "0.00");
        s.set_style(at("A2"), serde_json::json!({"bold": true}).as_object().unwrap()).unwrap();
        let clip = s.copy(r("A1", "A2"), false);
        s.paste_special(&clip, at("C1"), special(PasteWhat::Values)).unwrap();
        assert_eq!(bar(&s, "C2"), "20");
        assert_eq!(show(&s, "C2"), "20");
        assert!(s.style_of(1, 2).is_none());
        s.paste_special(&clip, at("D1"), special(PasteWhat::ValuesAndNumberFormats)).unwrap();
        assert_eq!((bar(&s, "D2"), show(&s, "D2")), ("20".into(), "20.00".into()));
        assert!(s.style_of(1, 3).is_none());
        s.paste_special(&clip, at("E1"), special(PasteWhat::FormulasAndNumberFormats)).unwrap();
        assert_eq!((bar(&s, "E2"), show(&s, "E2")), ("=E1*10".into(), "20.00".into()));
        // Formats only: content stays, format and style arrive
        s.set(1, 5, "7").unwrap();
        s.paste_special(&clip, at("F1"), special(PasteWhat::Formats)).unwrap();
        assert_eq!(show(&s, "F2"), "7.00");
        assert!(s.style_of(1, 5).unwrap().bold);
        assert_eq!(s.history.undo_label(), Some("paste_special"));
        s.undo();
        assert_eq!(show(&s, "F2"), "7");
    }

    #[test]
    fn all_except_borders_keeps_the_destination_borders() {
        let mut s = sheet(&[("A1", "x")]);
        s.set_style(at("A1"), serde_json::json!({"italic": true}).as_object().unwrap()).unwrap();
        s.set_border(at("A1"), "all", "thick", None).unwrap();
        s.set_border(at("B1"), "bottom", "thin", None).unwrap();
        let clip = s.copy(at("A1"), false);
        s.paste_special(&clip, at("B1"), special(PasteWhat::AllExceptBorders)).unwrap();
        let st = s.style_of(0, 1).unwrap();
        assert!(st.italic);
        assert_eq!(st.border_bottom.as_ref().unwrap().style, "thin");
        assert!(st.border_top.is_none());
        assert_eq!(show(&s, "B1"), "x");
    }

    #[test]
    fn transpose_swaps_rows_and_columns_and_follows_references() {
        let mut s = sheet(&[("A1", "1"), ("A2", "=A1*2"), ("A3", "=$A$1+A2")]);
        let clip = s.copy(r("A1", "A3"), false);
        let p = s.paste_special(&clip, at("C1"), PasteSpecial { transpose: true, ..Default::default() }).unwrap();
        assert_eq!(p.range, r("C1", "E1"));
        assert_eq!(bar(&s, "D1"), "=C1*2");
        assert_eq!(bar(&s, "E1"), "=$A$1+D1");
        assert_eq!(show(&s, "E1"), "3");
    }

    #[test]
    fn skip_blanks_keeps_the_destination() {
        let mut s = sheet(&[("A1", "1"), ("A3", "3"), ("C1", "a"), ("C2", "b"), ("C3", "c")]);
        let clip = s.copy(r("A1", "A3"), false);
        s.paste_special(&clip, at("C1"), PasteSpecial { skip_blanks: true, ..Default::default() }).unwrap();
        assert_eq!((show(&s, "C1"), show(&s, "C2"), show(&s, "C3")), ("1".into(), "b".into(), "3".into()));
    }

    #[test]
    fn operations_combine_with_the_destination() {
        let mut s = sheet(&[("A1", "10"), ("A2", "0"), ("A3", "t"), ("B1", "5"), ("B2", "4"), ("B3", "4"), ("B4", "=B1")]);
        s.set(3, 0, "2").unwrap();
        let clip = s.copy(r("A1", "A4"), false);
        let div = PasteSpecial { what: PasteWhat::Values, op: PasteOp::Divide, ..Default::default() };
        s.paste_special(&clip, at("B1"), div).unwrap();
        assert_eq!(show(&s, "B1"), "0.5");
        assert_eq!(show(&s, "B2"), "#DIV/0!");
        assert_eq!(show(&s, "B3"), "t"); // text in the copy replaces
        assert_eq!(bar(&s, "B4"), "=B1/2"); // formula kept and combined
        let add = PasteSpecial { op: PasteOp::Add, ..Default::default() };
        let clip = s.copy(at("A1"), false);
        s.set(0, 3, "text").unwrap();
        s.paste_special(&clip, r("C1", "D1"), add).unwrap();
        assert_eq!(show(&s, "C1"), "10"); // empty destination counts as 0
        assert_eq!(show(&s, "D1"), "text"); // text in the destination stays
    }

    #[test]
    fn paste_link_and_column_widths() {
        let mut s = sheet(&[("A1", "4"), ("B1", "x")]);
        s.set_col_width(r("B1", "B1"), Some(20.0)).unwrap();
        let clip = s.copy(r("A1", "B1"), false);
        s.paste_special(&clip, at("A3"), PasteSpecial { link: true, ..Default::default() }).unwrap();
        assert_eq!((bar(&s, "A3"), show(&s, "A3")), ("=A1".into(), "4".into()));
        assert_eq!(bar(&s, "B3"), "=B1");
        s.set(0, 0, "9").unwrap();
        assert_eq!(show(&s, "A3"), "9");
        s.paste_special(&clip, at("D5"), special(PasteWhat::ColumnWidths)).unwrap();
        assert_eq!(s.dims().cols.get(&4).and_then(|d| d.size), Some(20.0));
        assert!(show(&s, "E5").is_empty());
        s.undo();
        assert!(s.dims().cols.get(&4).is_none());
        // A cut cannot be pasted specially
        let cut = s.copy(at("A1"), true);
        assert_eq!(s.paste_special(&cut, at("H1"), special(PasteWhat::Values)).err().as_deref(), Some("CUT"));
    }

    #[test]
    fn format_painter_tiles_formats_only() {
        let mut s = sheet(&[("A1", "1"), ("C1", "5"), ("C2", "6")]);
        s.set_format(at("A1"), "0.0");
        s.set_style(at("A1"), serde_json::json!({"fill": "FFFF00"}).as_object().unwrap()).unwrap();
        let clip = s.copy(at("A1"), false);
        s.paint_formats(&clip, r("C1", "C2")).unwrap();
        assert_eq!((show(&s, "C1"), show(&s, "C2")), ("5.0".into(), "6.0".into()));
        assert_eq!(s.style_of(1, 2).unwrap().fill.as_deref(), Some("FFFF00"));
        assert_eq!(s.history.undo_label(), Some("paint"));
    }

    #[test]
    fn conditional_formatting_travels_with_the_cells() {
        use super::super::condfmt::{CfFormat, Kind, Rule, applies_text, parse_applies};
        let en = super::super::locale::EN;
        let mut s = sheet(&[("A1", "1"), ("A2", "5"), ("B1", "3")]);
        let red = CfFormat { fill: Some("FF0000".into()), ..Default::default() };
        s.add_cf(Rule { kind: Kind::Expression { formula: "A1>$B$1".into() }, format: red.clone(), ranges: parse_applies("A1:A4").unwrap(), stop: false });
        let ranges = |s: &Sheet| s.cf_rules().iter().map(|r| applies_text(&r.ranges, en)).collect::<Vec<_>>();
        // Copy A1:A2, paste in D5: a rule for D5:D6 on top, reading D5 relatively and $B$1
        let clip = s.copy(r("A1", "A2"), false);
        s.paste(&clip, at("D5")).unwrap();
        assert_eq!(ranges(&s), ["$D$5:$D$6", "$A$1:$A$4"]);
        assert_eq!(s.cf_rules()[0].kind, Kind::Expression { formula: "A1>$B$1".into() }, "relative to its own first cell");
        // One undo step takes back cells and rule
        s.undo();
        assert_eq!(ranges(&s), ["$A$1:$A$4"]);
        // Tiled over D1:E4: one rule, four copies of the block
        s.paste(&clip, r("D1", "E4")).unwrap();
        assert_eq!(ranges(&s)[0], "$D$1:$D$2,$E$1:$E$2,$D$3:$D$4,$E$3:$E$4");
        // Pasting cells without rules over a ruled area takes the rules away there
        let plain = s.copy(r("H1", "H2"), false);
        s.paste(&plain, at("A3")).unwrap();
        assert!(ranges(&s).contains(&"$A$1:$A$2".to_string()));
        // Format Painter and Paste Special › Formats bring them; Values do not
        let mut p = sheet(&[("A1", "1")]);
        p.add_cf(Rule { kind: Kind::Blanks { not: true }, format: red.clone(), ranges: parse_applies("A1").unwrap(), stop: false });
        let clip = p.copy(r("A1", "A1"), false);
        p.paint_formats(&clip, at("C3")).unwrap();
        p.paste_special(&clip, at("E5"), special(PasteWhat::Values)).unwrap();
        p.paste_special(&clip, at("F6"), special(PasteWhat::Formats)).unwrap();
        assert_eq!(ranges(&p), ["$F$6", "$C$3", "$A$1"]);
        // Text from another program leaves them alone
        p.paste_text("x", CellRef::new(5, 5)).unwrap();
        assert_eq!(ranges(&p).len(), 3);
    }

    #[test]
    fn a_cut_moves_the_rules_of_its_cells() {
        use super::super::condfmt::{CfFormat, Kind, Rule, applies_text, parse_applies};
        let mut s = sheet(&[("A1", "1"), ("A2", "2")]);
        s.add_cf(Rule { kind: Kind::Blanks { not: true }, format: CfFormat { bold: Some(true), ..Default::default() }, ranges: parse_applies("A1:A3").unwrap(), stop: false });
        let clip = s.copy(r("A1", "A2"), true);
        s.paste(&clip, at("C1")).unwrap();
        let text = |s: &Sheet| s.cf_rules().iter().map(|r| applies_text(&r.ranges, super::super::locale::EN)).collect::<Vec<_>>();
        assert_eq!(text(&s), ["$C$1:$C$2", "$A$3"]);
        s.undo();
        assert_eq!(text(&s), ["$A$1:$A$3"]);
    }

    #[test]
    fn text_from_other_programs_can_be_pasted_specially() {
        let mut s = Sheet::new("x");
        let clip = Clip::from_text("1\t2\n3\t4\n", s.locale, CellRef::new(0, 0));
        s.paste_special(&clip, at("A1"), PasteSpecial { transpose: true, ..Default::default() }).unwrap();
        assert_eq!((show(&s, "A2"), show(&s, "B1")), ("2".into(), "3".into()));
    }
}
