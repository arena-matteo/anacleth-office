//! Sorting (GRD-DAT-001/003), AutoFilter (GRD-DAT-004/005/007) and freeze panes
//! (GRD-DAT-015).
//!
//! A sort reorders whole rows of a range: contents, number formats and styles move together;
//! relative references in the moved formulas follow their row, as in the reference. Blank
//! cells always go last.
//!
//! The AutoFilter lives with the sheet's layout (`Dims`), so that turning it on, changing a
//! criterion or clearing it are undone like a change of row heights. Rows it hides are
//! marked `filtered`, apart from the rows the user hid. Criteria are not re-evaluated on
//! every edit: Reapply does it (GRD-DAT-007).

use super::address::{CellRef, Range};
use super::clipboard::{Pasted, with_formula};
use super::dims::Dim;
use super::eval;
use super::numfmt::{self, Shows};
use super::parser;
use super::sheet::Sheet;
use super::structure::{Moved, Shift};
use super::value::Value;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};

type Key = (u32, u32);

/// The reference lists at most this many distinct values in a filter's checklist.
pub const MAX_LISTED: usize = 10_000;

/// One condition of a custom filter. `op`: eq, ne, gt, ge, lt, le, begins, ends, contains,
/// notContains. `value` is invariant ("1234.5", text as typed; `?` `*` `~` wildcards).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Cond {
    pub op: String,
    pub value: String,
}

/// What a column of the filter keeps.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Criteria {
    /// The checked values of the list (as shown, case ignored) and whether blanks stay.
    Values { values: Vec<String>, blanks: bool },
    /// One or two conditions joined by And (`and`) or Or.
    Custom { and: bool, conds: Vec<Cond> },
    /// The highest (`top`) or lowest `count` items, or `count` percent of them.
    Top { top: bool, percent: bool, count: f64 },
    /// Numbers above (or below) the column's average.
    Average { above: bool },
}

#[derive(Clone, Debug, PartialEq)]
pub struct AutoFilter {
    /// Header row included.
    pub range: Range,
    /// Criteria by column offset inside the range.
    pub columns: BTreeMap<u32, Criteria>,
    /// The last sort made with the filter's buttons: (column offset, descending).
    pub sort: Option<(u32, bool)>,
}

/// The filter as the interface draws it (absolute columns).
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct FilterView {
    /// The table the filter belongs to (None = the sheet's AutoFilter)
    pub table: Option<String>,
    pub range: [u32; 4],
    pub columns: Vec<(u32, Criteria)>,
    pub sort: Option<(u32, bool)>,
    /// Data rows shown, and all of them.
    pub shown: u32,
    pub total: u32,
}

/// The checklist of a filter's drop-down.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ColumnList {
    /// (value as shown, checked)
    pub values: Vec<(String, bool)>,
    /// Some(checked) when the column has blank cells.
    pub blanks: Option<bool>,
    /// "number", "date" or "text": which condition menu fits (the most frequent type).
    pub kind: &'static str,
    /// More distinct values than listed.
    pub truncated: bool,
    pub criteria: Option<Criteria>,
}

/// Which filter: the sheet's AutoFilter or that of a table (its index).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Which {
    Sheet,
    Table(usize),
}

/// How a sort treats a partial selection.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum SortScope {
    /// Decide: a single cell sorts its region; a selection with data next to it asks ("ASK").
    Auto,
    Expand,
    Selection,
}

/* ---------------------------------------------------------------- wildcards */

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tok {
    One,
    Any,
    Lit(char),
}

fn fold(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

/// A pattern with `?` (one character), `*` (any sequence) and `~` (escape) (XCT-FND-002).
#[derive(Clone, Debug)]
pub struct Glob {
    toks: Vec<Tok>,
    case: bool,
}

impl Glob {
    pub fn new(p: &str, match_case: bool) -> Glob {
        let mut toks = Vec::new();
        let mut it = p.chars();
        while let Some(c) = it.next() {
            toks.push(match c {
                '~' => match it.next() {
                    Some(n) => Tok::Lit(n),
                    None => Tok::Lit('~'),
                },
                '?' => Tok::One,
                '*' => Tok::Any,
                c => Tok::Lit(c),
            });
        }
        Glob { toks, case: match_case }
    }

    pub fn has_wildcards(&self) -> bool {
        self.toks.iter().any(|t| !matches!(t, Tok::Lit(_)))
    }

    fn eq(&self, a: char, b: char) -> bool {
        if self.case { a == b } else { fold(a) == fold(b) }
    }

    /// Whether the pattern matches all of `text`.
    fn full(&self, t: &[Tok], text: &[char]) -> bool {
        match t.first() {
            None => text.is_empty(),
            Some(Tok::Any) => (0..=text.len()).rev().any(|i| self.full(&t[1..], &text[i..])),
            Some(Tok::One) => !text.is_empty() && self.full(&t[1..], &text[1..]),
            Some(Tok::Lit(c)) => !text.is_empty() && self.eq(*c, text[0]) && self.full(&t[1..], &text[1..]),
        }
    }

    pub fn matches(&self, text: &str) -> bool {
        let v: Vec<char> = text.chars().collect();
        self.full(&self.toks, &v)
    }

    /// The first (leftmost, then longest) part of `text` the pattern matches, in chars.
    pub fn find_in(&self, text: &[char], from: usize) -> Option<(usize, usize)> {
        if self.toks.is_empty() {
            return None;
        }
        let fixed = !self.has_wildcards();
        for s in from..text.len() {
            if fixed {
                let e = s + self.toks.len();
                if e <= text.len() && self.full(&self.toks, &text[s..e]) {
                    return Some((s, e));
                }
                continue;
            }
            for e in (s + 1..=text.len()).rev() {
                if self.full(&self.toks, &text[s..e]) {
                    return Some((s, e));
                }
            }
        }
        None
    }
}

/* ---------------------------------------------------------------- sort order */

/// Letters without accents, lower case: the primary key of text order.
fn collate(s: &str) -> String {
    s.chars()
        .map(|c| match fold(c) {
            'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

fn rank(v: &Value) -> u8 {
    match v {
        Value::Number(_) => 0,
        Value::Text(s) if s.is_empty() => 4,
        Value::Text(_) => 1,
        Value::Bool(_) => 2,
        Value::Error(_) => 3,
        Value::Empty => 4,
    }
}

/// Ascending order of GRD-DAT-003 (numbers, text, logical values, errors); blanks are
/// handled by the caller (always last).
pub fn sort_cmp(a: &Value, b: &Value) -> Ordering {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.partial_cmp(y).unwrap_or(Ordering::Equal),
        (Value::Text(x), Value::Text(y)) => collate(x).cmp(&collate(y)).then_with(|| x.cmp(y)),
        (Value::Bool(x), Value::Bool(y)) => x.cmp(y),
        _ => rank(a).cmp(&rank(b)),
    }
}

/* ---------------------------------------------------------------- criteria */

fn number_of(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => Some(*n),
        _ => None,
    }
}

/// Wildcard text of a condition's operator (begins with → "x*").
fn cond_glob(op: &str, value: &str) -> String {
    match op {
        "begins" => format!("{value}*"),
        "ends" => format!("*{value}"),
        "contains" | "notContains" => format!("*{value}*"),
        _ => value.to_string(),
    }
}

fn cond_matches(c: &Cond, v: &Value, shown: &str) -> bool {
    let target = eval::parse_invariant_number(c.value.trim());
    let blank = shown.is_empty() && matches!(v, Value::Empty | Value::Text(_));
    match c.op.as_str() {
        "eq" | "ne" => {
            let hit = if c.value.is_empty() {
                blank
            } else if let (Some(t), Some(n)) = (target, number_of(v)) {
                n == t || Glob::new(&c.value, false).matches(shown)
            } else {
                Glob::new(&c.value, false).matches(shown)
            };
            (c.op == "eq") == hit
        }
        "gt" | "ge" | "lt" | "le" => {
            let ord = match (target, number_of(v)) {
                (Some(t), Some(n)) => n.partial_cmp(&t),
                (None, None) if !blank => match v {
                    Value::Text(s) => Some(collate(s).cmp(&collate(&c.value))),
                    _ => None,
                },
                _ => None,
            };
            match ord {
                Some(o) => match c.op.as_str() {
                    "gt" => o == Ordering::Greater,
                    "ge" => o != Ordering::Less,
                    "lt" => o == Ordering::Less,
                    _ => o != Ordering::Greater,
                },
                None => false,
            }
        }
        "begins" | "ends" | "contains" => !blank && Glob::new(&cond_glob(&c.op, &c.value), false).matches(shown),
        "notContains" => !Glob::new(&cond_glob(&c.op, &c.value), false).matches(shown),
        _ => true,
    }
}

impl Sheet {
    fn has_content(&self, r: u32, c: u32) -> bool {
        self.cells.get(&(r, c)).is_some_and(|x| !x.input.is_empty())
    }

    /// The block of data around a cell, up to blank rows and columns (diagonals included),
    /// as Ctrl+* selects it.
    pub fn current_region(&self, g: Range) -> Range {
        let (mut r1, mut c1, mut r2, mut c2) = (g.start.row, g.start.col, g.end.row, g.end.col);
        loop {
            let (lo_c, hi_c) = (c1.saturating_sub(1), c2 + 1);
            let (lo_r, hi_r) = (r1.saturating_sub(1), r2 + 1);
            let row_has = |r: u32| (lo_c..=hi_c).any(|c| self.has_content(r, c));
            let col_has = |c: u32| (lo_r..=hi_r).any(|r| self.has_content(r, c));
            let mut grew = false;
            if r1 > 0 && row_has(r1 - 1) {
                r1 -= 1;
                grew = true;
            }
            if row_has(r2 + 1) {
                r2 += 1;
                grew = true;
            }
            if c1 > 0 && col_has(c1 - 1) {
                c1 -= 1;
                grew = true;
            }
            if col_has(c2 + 1) {
                c2 += 1;
                grew = true;
            }
            if !grew {
                break;
            }
        }
        Range::new(CellRef::new(r1, c1), CellRef::new(r2, c2))
    }

    fn is_blank_range(&self, g: &Range) -> bool {
        !g.cells().any(|(r, c)| self.has_content(r, c))
    }

    /// Whether the first row of a block looks like headers: all text, while some column holds
    /// something else below it, or is styled differently (bold) from the row below.
    pub fn guess_header(&self, g: &Range) -> bool {
        if g.rows() < 2 {
            return false;
        }
        let (h, d) = (g.start.row, g.start.row + 1);
        let all_text = (g.start.col..=g.end.col).all(|c| matches!(self.value_at(h, c), Value::Text(s) if !s.is_empty()));
        if !all_text {
            return false;
        }
        let differs = (g.start.col..=g.end.col).any(|c| {
            let below = self.value_at(d, c);
            !matches!(below, Value::Text(_) | Value::Empty)
                || self.styles.get(&(h, c)).is_some_and(|s| s.bold) != self.styles.get(&(d, c)).is_some_and(|s| s.bold)
        });
        differs
    }

    fn value_at(&self, r: u32, c: u32) -> Value {
        self.cells.get(&(r, c)).map(|x| x.value.clone()).unwrap_or(Value::Empty)
    }

    fn shown_at(&self, r: u32, c: u32) -> String {
        match self.cells.get(&(r, c)) {
            Some(x) => numfmt::render(&x.value, self.format_of(r, c), self.locale).text,
            None => String::new(),
        }
    }

    /* ------------------------------------------------------------ sort */

    /// What a quick sort works on: (range, header row?). The filter's range when the cell is
    /// inside it; a single cell sorts its region; a selection with data beside it gives
    /// "ASK" (expand or not) unless `scope` says. Errors: "EMPTY".
    pub fn sort_target(&self, sel: Range, active: Key, scope: SortScope) -> Result<(Range, bool), String> {
        // Inside a table: its rows, header kept, totals left out
        if let Some(t) = self.dims.tables.iter().find(|t| t.range.contains(active.0, active.1)) {
            return Ok((t.sort_range(), t.header));
        }
        if let Some(f) = &self.dims.filter {
            if f.range.contains(active.0, active.1) && (sel.rows() * sel.cols() == 1 || scope != SortScope::Selection) {
                return Ok((self.extended(f.range), true));
            }
        }
        let g = if sel.rows() * sel.cols() == 1 {
            self.current_region(sel)
        } else {
            let region = self.current_region(sel);
            let wider = region.start.col < sel.start.col || region.end.col > sel.end.col;
            match scope {
                SortScope::Auto if wider => return Err("ASK".into()),
                SortScope::Expand => region,
                _ => sel,
            }
        };
        if self.is_blank_range(&g) {
            return Err("EMPTY".into());
        }
        Ok((g, self.guess_header(&g)))
    }

    /// Sorts the rows of `range` by column `key` (GRD-DAT-001/003); rows hidden by the
    /// filter stay where they are. One undo step. Error "MERGE": a merged area inside.
    pub fn sort(&mut self, range: Range, key: u32, descending: bool, header: bool) -> Result<Pasted, String> {
        let first = range.start.row + u32::from(header);
        if first > range.end.row {
            return Ok(Pasted { range, cells: Vec::new() });
        }
        let body = Range::new(CellRef::new(first, range.start.col), CellRef::new(range.end.row, range.end.col));
        if self.dims.merges.iter().any(|m| super::merge::overlaps(m, &body)) {
            return Err("MERGE".into());
        }
        let key = key.clamp(range.start.col, range.end.col);
        let rows: Vec<u32> = (first..=range.end.row).filter(|r| !self.dims.rows.get(r).is_some_and(|d| d.filtered)).collect();
        let mut order = rows.clone();
        order.sort_by(|&a, &b| {
            let (x, y) = (self.value_at(a, key), self.value_at(b, key));
            match (rank(&x) == 4, rank(&y) == 4) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                _ if descending => sort_cmp(&y, &x),
                _ => sort_cmp(&x, &y),
            }
        });
        let cols: Vec<u32> = (range.start.col..=range.end.col).collect();
        let keys: Vec<Key> = rows.iter().flat_map(|&r| cols.iter().map(move |&c| (r, c))).collect();
        let before = self.capture(&keys);
        // Take every moved row out, then put each one at its new place.
        let mut taken: HashMap<u32, Vec<(u32, Option<super::sheet::Cell>, Option<String>, Option<super::style::Style>)>> = HashMap::new();
        for &r in &rows {
            let line = cols.iter().map(|&c| (c, self.cells.get(&(r, c)).cloned(), self.formats.get(&(r, c)).cloned(), self.styles.get(&(r, c)).cloned())).collect();
            taken.insert(r, line);
        }
        for (&dest, &src) in rows.iter().zip(order.iter()) {
            for (c, cell, fmt, st) in taken[&src].clone() {
                let k = (dest, c);
                match fmt {
                    Some(f) => self.formats.insert(k, f),
                    None => self.formats.remove(&k),
                };
                match st {
                    Some(s) => self.styles.insert(k, s),
                    None => self.styles.remove(&k),
                };
                let cell = cell.map(|x| match &x.formula {
                    Some(f) if dest != src => with_formula(&x, parser::shift(f, dest as i64 - src as i64, 0)),
                    _ => x,
                });
                self.place(k, cell);
            }
        }
        let dims_before = self.dims.clone();
        for w in self.all_filters() {
            if let Some(f) = self.filter_of_mut(w) {
                if f.range.start.row == range.start.row && f.range.start.col == range.start.col {
                    f.sort = Some((key - range.start.col, descending));
                }
            }
        }
        let dirty = self.dirty_with_volatile(&keys);
        self.recalc(&dirty);
        self.record_with_dims("sort".into(), range, before, Some(dims_before));
        let mut shown: BTreeSet<Key> = keys.into_iter().collect();
        shown.extend(dirty);
        Ok(Pasted { range, cells: shown.into_iter().map(|(r, c)| self.view(r, c)).collect() })
    }

    /* ------------------------------------------------------------ AutoFilter */

    pub fn filter(&self) -> Option<&AutoFilter> {
        self.dims.filter.as_ref()
    }

    fn filter_of(&self, w: Which) -> Option<&AutoFilter> {
        match w {
            Which::Sheet => self.dims.filter.as_ref(),
            Which::Table(i) => self.dims.tables.get(i).and_then(|t| t.filter.as_ref()),
        }
    }

    fn filter_of_mut(&mut self, w: Which) -> Option<&mut AutoFilter> {
        match w {
            Which::Sheet => self.dims.filter.as_mut(),
            Which::Table(i) => self.dims.tables.get_mut(i).and_then(|t| t.filter.as_mut()),
        }
    }

    /// Every filter of the sheet: its own AutoFilter and those of its tables.
    fn all_filters(&self) -> Vec<Which> {
        let mut v: Vec<Which> = self.dims.filter.iter().map(|_| Which::Sheet).collect();
        v.extend(self.dims.tables.iter().enumerate().filter(|(_, t)| t.filter.is_some()).map(|(i, _)| Which::Table(i)));
        v
    }

    /// The filter whose range holds the cell (a table's first).
    fn filter_at(&self, r: u32, c: u32) -> Option<Which> {
        let mut all = self.all_filters();
        all.reverse();
        all.into_iter().find(|w| self.filter_of(*w).is_some_and(|f| f.range.contains(r, c)))
    }

    /// The filter whose header row holds the cell.
    fn filter_with_header(&self, r: u32, c: u32) -> Option<Which> {
        self.all_filters().into_iter().find(|w| self.filter_of(*w).is_some_and(|f| f.range.start.row == r && c >= f.range.start.col && c <= f.range.end.col))
    }

    /// The filter's range grown down over rows typed right below it.
    fn extended(&self, g: Range) -> Range {
        let mut end = g.end.row;
        while end + 1 < super::address::MAX_ROWS && (g.start.col..=g.end.col).any(|c| self.has_content(end + 1, c)) {
            end += 1;
        }
        Range::new(g.start, CellRef::new(end, g.end.col))
    }

    /// Turns the AutoFilter on (on the selection, or the region around a single cell) or
    /// off; inside a table, its filter buttons. Returns whether it is on. Errors: "EMPTY"
    /// (nothing to filter), "TABLE" (the region holds a table).
    pub fn toggle_filter(&mut self, sel: Range) -> Result<bool, String> {
        let before = self.dims.clone();
        if let Some(i) = self.dims.tables.iter().position(|t| t.range.contains(sel.start.row, sel.start.col)) {
            let on = self.dims.tables[i].filter.is_none();
            self.dims.tables[i].set_filter_button(on);
            self.apply_filter();
            self.record_dims(if on { "filter_on" } else { "filter_off" }.into(), sel, before);
            return Ok(on);
        }
        if self.dims.filter.is_some() {
            self.dims.filter = None;
            self.apply_filter();
            self.record_dims("filter_off".into(), sel, before);
            return Ok(false);
        }
        let g = if sel.rows() * sel.cols() == 1 { self.current_region(sel) } else { sel };
        if self.is_blank_range(&g) {
            return Err("EMPTY".into());
        }
        if self.dims.tables.iter().any(|t| super::merge::overlaps(&t.range, &g)) {
            return Err("TABLE".into());
        }
        self.dims.filter = Some(AutoFilter { range: g, columns: BTreeMap::new(), sort: None });
        self.record_dims("filter_on".into(), g, before);
        Ok(true)
    }

    /// Sets (or with None clears) the criteria of the column whose filter header is at
    /// (row, col), and applies the filters.
    pub fn set_filter_column(&mut self, row: u32, col: u32, criteria: Option<Criteria>) -> Result<(), String> {
        let before = self.dims.clone();
        let w = self.filter_with_header(row, col).ok_or("NO_FILTER")?;
        let f = self.filter_of_mut(w).ok_or("NO_FILTER")?;
        let off = col - f.range.start.col;
        match criteria {
            Some(Criteria::Values { values, blanks }) if values.is_empty() && !blanks => return Err("NOTHING_CHECKED".into()),
            Some(c) => {
                f.columns.insert(off, c);
            }
            None => {
                f.columns.remove(&off);
            }
        }
        let range = f.range;
        self.apply_filter();
        self.record_dims("filter".into(), range, before);
        Ok(())
    }

    /// The filter Clear and Reapply act on: the one holding the cell, else the sheet's.
    fn filter_for(&self, at: Key) -> Option<Which> {
        self.filter_at(at.0, at.1).or_else(|| self.dims.filter.as_ref().map(|_| Which::Sheet)).or_else(|| self.all_filters().into_iter().next())
    }

    /// Clear: every criterion goes, the buttons stay.
    pub fn clear_filter(&mut self, at: Key) -> Result<(), String> {
        let before = self.dims.clone();
        let w = self.filter_for(at).ok_or("NO_FILTER")?;
        let f = self.filter_of_mut(w).ok_or("NO_FILTER")?;
        f.columns.clear();
        let range = f.range;
        self.apply_filter();
        self.record_dims("filter_clear".into(), range, before);
        Ok(())
    }

    /// Reapply: the criteria again, on the data as it is now.
    pub fn reapply_filter(&mut self, at: Key) -> Result<(), String> {
        let before = self.dims.clone();
        let w = self.filter_for(at).ok_or("NO_FILTER")?;
        let range = self.filter_of(w).ok_or("NO_FILTER")?.range;
        self.apply_filter();
        self.record_dims("filter".into(), range, before);
        Ok(())
    }

    /// Hides the rows some filter rejects, shows the others.
    pub(super) fn apply_filter(&mut self) {
        if let Some(f) = self.dims.filter.clone() {
            let range = self.extended(f.range);
            if let Some(x) = self.dims.filter.as_mut() {
                x.range = range;
            }
        }
        let mut hide: BTreeSet<u32> = BTreeSet::new();
        for w in self.all_filters() {
            let Some(f) = self.filter_of(w).cloned() else { continue };
            let range = f.range;
            let first = range.start.row + 1;
            if first > range.end.row || f.columns.is_empty() {
                continue;
            }
            let tests: Vec<(u32, Box<dyn Fn(&Value, &str) -> bool>)> = f.columns.iter().map(|(off, c)| (range.start.col + off, self.test_of(c, range.start.col + off, first, range.end.row))).collect();
            for r in first..=range.end.row {
                if !tests.iter().all(|(c, test)| test(&self.value_at(r, *c), &self.shown_at(r, *c))) {
                    hide.insert(r);
                }
            }
        }
        let shown: Vec<u32> = self.dims.rows.iter().filter(|(r, d)| d.filtered && !hide.contains(r)).map(|(r, _)| *r).collect();
        for r in shown {
            set_filtered(&mut self.dims.rows, r, false);
        }
        for r in hide {
            set_filtered(&mut self.dims.rows, r, true);
        }
    }

    /// A row test for one column's criteria.
    fn test_of(&self, c: &Criteria, col: u32, first: u32, last: u32) -> Box<dyn Fn(&Value, &str) -> bool> {
        match c.clone() {
            Criteria::Values { values, blanks } => {
                let set: BTreeSet<String> = values.iter().map(|v| v.to_lowercase()).collect();
                Box::new(move |_, shown| if shown.is_empty() { blanks } else { set.contains(&shown.to_lowercase()) })
            }
            Criteria::Custom { and, conds } => Box::new(move |v, shown| {
                let mut it = conds.iter().map(|c| cond_matches(c, v, shown));
                if and { it.all(|x| x) } else { it.any(|x| x) }
            }),
            Criteria::Top { top, percent, count } => {
                let mut nums: Vec<f64> = (first..=last).filter_map(|r| number_of(&self.value_at(r, col))).collect();
                nums.sort_by(|a, b| if top { b.partial_cmp(a) } else { a.partial_cmp(b) }.unwrap_or(Ordering::Equal));
                let n = if percent { ((nums.len() as f64) * count / 100.0).ceil() as usize } else { count.max(0.0) as usize };
                let edge = if n == 0 { None } else { nums.get(n.min(nums.len()).saturating_sub(1)).copied() };
                Box::new(move |v, _| match (number_of(v), edge) {
                    (Some(x), Some(e)) => if top { x >= e } else { x <= e },
                    _ => false,
                })
            }
            Criteria::Average { above } => {
                let nums: Vec<f64> = (first..=last).filter_map(|r| number_of(&self.value_at(r, col))).collect();
                let avg = if nums.is_empty() { 0.0 } else { nums.iter().sum::<f64>() / nums.len() as f64 };
                Box::new(move |v, _| number_of(v).is_some_and(|x| if above { x > avg } else { x < avg }))
            }
        }
    }

    /// The checklist of column `col`'s drop-down: the values of the rows the other columns'
    /// criteria keep, sorted, and which are checked.
    pub fn filter_list(&self, row: u32, col: u32) -> Result<ColumnList, String> {
        let w = self.filter_with_header(row, col).ok_or("NO_FILTER")?;
        let f = self.filter_of(w).ok_or("NO_FILTER")?;
        let range = if w == Which::Sheet { self.extended(f.range) } else { f.range };
        if col < range.start.col || col > range.end.col {
            return Err("NO_FILTER".into());
        }
        let off = col - range.start.col;
        let first = range.start.row + 1;
        let others: Vec<(u32, Box<dyn Fn(&Value, &str) -> bool>)> = f
            .columns
            .iter()
            .filter(|(o, _)| **o != off)
            .map(|(o, c)| (range.start.col + o, self.test_of(c, range.start.col + o, first, range.end.row)))
            .collect();
        let own = f.columns.get(&off).map(|c| self.test_of(c, col, first, range.end.row));
        // shown text -> (value for ordering, checked)
        let mut seen: HashMap<String, (Value, String, bool)> = HashMap::new();
        let mut blanks: Option<bool> = None;
        let (mut numbers, mut dates, mut texts) = (0, 0, 0);
        for r in first..=range.end.row {
            if !others.iter().all(|(c, t)| t(&self.value_at(r, *c), &self.shown_at(r, *c))) {
                continue;
            }
            let (v, shown) = (self.value_at(r, col), self.shown_at(r, col));
            let checked = own.as_ref().is_none_or(|t| t(&v, &shown));
            match &v {
                Value::Number(_) if numfmt::shows(self.format_of(r, col), self.locale) != Shows::Number => dates += 1,
                Value::Number(_) => numbers += 1,
                Value::Text(s) if !s.is_empty() => texts += 1,
                _ => {}
            }
            if shown.is_empty() {
                blanks = Some(blanks.unwrap_or(false) || checked);
                continue;
            }
            let e = seen.entry(shown.to_lowercase()).or_insert((v, shown, false));
            e.2 |= checked;
        }
        let mut list: Vec<(Value, String, bool)> = seen.into_values().collect();
        list.sort_by(|a, b| sort_cmp(&a.0, &b.0));
        let truncated = list.len() > MAX_LISTED;
        list.truncate(MAX_LISTED);
        let kind = if texts > numbers + dates { "text" } else if dates > numbers { "date" } else if numbers > 0 { "number" } else { "text" };
        Ok(ColumnList { values: list.into_iter().map(|x| (x.1, x.2)).collect(), blanks, kind, truncated, criteria: f.columns.get(&off).cloned() })
    }

    /// Every filter of the sheet as the interface draws it.
    pub fn filter_views(&self) -> Vec<FilterView> {
        self.all_filters()
            .into_iter()
            .filter_map(|w| {
                let f = self.filter_of(w)?;
                let g = f.range;
                let total = g.rows().saturating_sub(1);
                let hidden = (g.start.row + 1..=g.end.row).filter(|r| self.dims.rows.get(r).is_some_and(|d| d.filtered)).count() as u32;
                Some(FilterView {
                    table: match w {
                        Which::Table(i) => Some(self.dims.tables[i].name.clone()),
                        Which::Sheet => None,
                    },
                    range: [g.start.row, g.start.col, g.end.row, g.end.col],
                    columns: f.columns.iter().map(|(o, c)| (g.start.col + o, c.clone())).collect(),
                    sort: f.sort.map(|(o, d)| (g.start.col + o, d)),
                    shown: total - hidden.min(total),
                    total,
                })
            })
            .collect()
    }

    /// The sheet's AutoFilter as the interface draws it.
    #[allow(dead_code)]
    pub fn filter_view(&self) -> Option<FilterView> {
        self.filter_views().into_iter().find(|v| v.table.is_none())
    }

    /// Inserting or deleting rows or columns moves the filter with its data (GRD-CEL-017).
    pub(super) fn shift_filter(&mut self, s: &Shift) {
        let Some(f) = self.dims.filter.take() else { return };
        let Some(range) = s.range(&f.range) else { return };
        let header = f.range.start.row;
        let mut columns = BTreeMap::new();
        for (off, c) in f.columns {
            let at = (header, f.range.start.col + off);
            let to = match s.cell(at) {
                Moved::Same => Some(at),
                Moved::To(k) => Some(k),
                Moved::Gone => None,
            };
            if let Some((_, col)) = to.filter(|k| k.1 >= range.start.col && k.1 <= range.end.col) {
                columns.insert(col - range.start.col, c);
            }
        }
        let sort = f.sort.and_then(|(off, d)| match s.cell((header, f.range.start.col + off)) {
            Moved::Same => Some((off, d)),
            Moved::To(k) if k.1 >= range.start.col && k.1 <= range.end.col => Some((k.1 - range.start.col, d)),
            _ => None,
        });
        self.dims.filter = Some(AutoFilter { range, columns, sort });
    }

    /* ------------------------------------------------------------ freeze panes */

    /// Freezes the rows above and the columns left of (row, col); (0, 0) unfreezes.
    pub fn set_freeze(&mut self, rows: u32, cols: u32) {
        self.freeze = (rows > 0 || cols > 0).then_some((rows, cols));
    }
}

fn set_filtered(map: &mut BTreeMap<u32, Dim>, r: u32, on: bool) {
    let mut d = map.get(&r).cloned().unwrap_or_default();
    if d.filtered == on {
        return;
    }
    d.filtered = on;
    if d.size.is_none() && !d.hidden && !d.filtered {
        map.remove(&r);
    } else {
        map.insert(r, d);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::sheet::a1;

    fn r(a: &str, b: &str) -> Range {
        let (x, y) = (a1(a), a1(b));
        Range::new(CellRef::new(x.0, x.1), CellRef::new(y.0, y.1))
    }
    fn sheet(rows: &[&[&str]]) -> Sheet {
        let mut s = Sheet::new("x");
        for (i, row) in rows.iter().enumerate() {
            for (j, v) in row.iter().enumerate() {
                if !v.is_empty() {
                    s.set(i as u32, j as u32, v).unwrap();
                }
            }
        }
        s
    }
    fn col(s: &Sheet, c: u32, rows: std::ops::RangeInclusive<u32>) -> Vec<String> {
        rows.map(|r| s.view(r, c).display).collect()
    }

    #[test]
    fn wildcards() {
        assert!(Glob::new("a?c", false).matches("ABC"));
        assert!(Glob::new("*ross*", false).matches("Rossi Mario"));
        assert!(!Glob::new("a?c", false).matches("ac"));
        assert!(Glob::new("100~*", false).matches("100*"));
        assert!(!Glob::new("100~*", false).matches("1000"));
        assert!(!Glob::new("Abc", true).matches("abc"));
        let t: Vec<char> = "il gatto e la gatta".chars().collect();
        assert_eq!(Glob::new("gatt?", false).find_in(&t, 0), Some((3, 8)));
        assert_eq!(Glob::new("g*a", false).find_in(&t, 0), Some((3, 19)), "longest");
    }

    #[test]
    fn sort_order_rules() {
        let mut s = sheet(&[&["Nome", "N"], &["b", "3"], &["", "5"], &["A11", "x"], &["a1", "TRUE"], &["A100", "-2"], &["è", "#N/A"], &["f", "1"]]);
        let (g, header) = s.sort_target(r("A2", "A2"), (1, 0), SortScope::Auto).unwrap();
        assert_eq!(g, r("A1", "B8"));
        assert!(header);
        s.sort(g, 1, false, true).unwrap();
        // numbers, text, logical, errors, blanks last
        assert_eq!(col(&s, 1, 1..=7), ["-2", "1", "3", "5", "x", "TRUE", "#N/A"]);
        assert_eq!(col(&s, 0, 1..=7), ["A100", "f", "b", "", "A11", "a1", "è"]);
        s.sort(g, 0, false, true).unwrap();
        assert_eq!(col(&s, 0, 1..=7), ["a1", "A100", "A11", "b", "è", "f", ""]);
        s.sort(g, 0, true, true).unwrap();
        assert_eq!(col(&s, 0, 1..=7), ["f", "è", "b", "A11", "A100", "a1", ""], "blanks stay last");
        s.undo();
        assert_eq!(col(&s, 0, 1..=7), ["a1", "A100", "A11", "b", "è", "f", ""]);
    }

    #[test]
    fn sort_moves_rows_with_formats_and_formulas() {
        let mut s = sheet(&[&["3", "=A1*10"], &["1", "=A2*10"], &["2", "=A3*10"]]);
        s.set_format(r("A1", "A1"), "0.00");
        let (g, header) = s.sort_target(r("A1", "A1"), (0, 0), SortScope::Auto).unwrap();
        assert!(!header);
        s.sort(g, 0, false, false).unwrap();
        assert_eq!(col(&s, 0, 0..=2), ["1", "2", "3.00"]);
        assert_eq!(col(&s, 1, 0..=2), ["10", "20", "30"], "relative references follow their row");
        assert_eq!(s.view(2, 1).input, "=A3*10");
    }

    #[test]
    fn partial_selection_asks() {
        let s = sheet(&[&["3", "c"], &["1", "a"]]);
        assert_eq!(s.sort_target(r("A1", "A2"), (0, 0), SortScope::Auto), Err("ASK".into()));
        assert_eq!(s.sort_target(r("A1", "A2"), (0, 0), SortScope::Expand).unwrap().0, r("A1", "B2"));
        assert_eq!(s.sort_target(r("A1", "A2"), (0, 0), SortScope::Selection).unwrap().0, r("A1", "A2"));
        assert_eq!(sheet(&[]).sort_target(r("C3", "C3"), (2, 2), SortScope::Auto), Err("EMPTY".into()));
    }

    #[test]
    fn autofilter_values_conditions_and_undo() {
        let mut s = sheet(&[&["Città", "Vendite"], &["Roma", "120"], &["Milano", "80"], &["Roma", "50"], &["Napoli", ""], &["Torino", "200"]]);
        assert!(s.toggle_filter(r("A1", "A1")).unwrap());
        assert_eq!(s.filter().unwrap().range, r("A1", "B6"));
        let hidden = |s: &Sheet| (1..=5).filter(|r| s.dims.rows.get(r).is_some_and(|d| d.filtered)).collect::<Vec<u32>>();
        s.set_filter_column(0, 0, Some(Criteria::Values { values: vec!["roma".into()], blanks: false })).unwrap();
        assert_eq!(hidden(&s), [2, 4, 5]);
        let list = s.filter_list(0, 0).unwrap();
        assert_eq!(list.values, [("Milano".into(), false), ("Napoli".into(), false), ("Roma".into(), true), ("Torino".into(), false)]);
        assert_eq!(list.kind, "text");
        // The other column lists only what the first one keeps
        let list = s.filter_list(0, 1).unwrap();
        assert_eq!(list.values.iter().map(|v| v.0.as_str()).collect::<Vec<_>>(), ["50", "120"]);
        assert_eq!(list.kind, "number");
        s.set_filter_column(0, 1, Some(Criteria::Custom { and: true, conds: vec![Cond { op: "gt".into(), value: "100".into() }] })).unwrap();
        assert_eq!(hidden(&s), [2, 3, 4, 5]);
        assert_eq!(s.filter_view().unwrap().shown, 1);
        s.undo();
        assert_eq!(hidden(&s), [2, 4, 5]);
        s.clear_filter((1, 0)).unwrap();
        assert!(hidden(&s).is_empty());
        s.set_filter_column(0, 1, Some(Criteria::Top { top: true, percent: false, count: 2.0 })).unwrap();
        assert_eq!(hidden(&s), [2, 3, 4]);
        s.set_filter_column(0, 1, Some(Criteria::Average { above: false })).unwrap();
        assert_eq!(hidden(&s), [1, 4, 5], "below the average of 112.5");
        s.set_filter_column(0, 1, None).unwrap();
        s.set_filter_column(0, 0, Some(Criteria::Custom { and: false, conds: vec![Cond { op: "begins".into(), value: "m".into() }, Cond { op: "ends".into(), value: "?oli".into() }] })).unwrap();
        assert_eq!(hidden(&s), [1, 3, 5]);
        // Data typed below joins on reapply
        s.set(6, 0, "Milano").unwrap();
        s.reapply_filter((1, 0)).unwrap();
        assert_eq!(s.filter().unwrap().range, r("A1", "B7"));
        assert!(!s.dims.rows.get(&6).is_some_and(|d| d.filtered));
        assert!(!s.toggle_filter(r("A1", "A1")).unwrap());
        assert!(s.dims.rows.is_empty(), "turning it off shows every row");
    }

    #[test]
    fn sort_inside_filter_keeps_hidden_rows() {
        let mut s = sheet(&[&["N"], &["3"], &["9"], &["1"], &["2"]]);
        s.toggle_filter(r("A1", "A1")).unwrap();
        s.set_filter_column(0, 0, Some(Criteria::Custom { and: true, conds: vec![Cond { op: "ne".into(), value: "9".into() }] })).unwrap();
        let (g, header) = s.sort_target(r("A3", "A3"), (2, 0), SortScope::Auto).unwrap();
        assert!(header);
        s.sort(g, 0, false, true).unwrap();
        assert_eq!(col(&s, 0, 1..=4), ["1", "9", "2", "3"]);
        assert_eq!(s.filter_view().unwrap().sort, Some((0, false)));
    }

    #[test]
    fn filter_follows_inserted_columns() {
        let mut s = sheet(&[&["a", "b"], &["1", "2"]]);
        s.toggle_filter(r("A1", "B2")).unwrap();
        s.set_filter_column(0, 1, Some(Criteria::Average { above: true })).unwrap();
        s.restructure(crate::engine::structure::StructKind::InsertCols, r("A1", "A1")).unwrap();
        let f = s.filter().unwrap();
        assert_eq!(f.range, r("B1", "C2"));
        assert!(f.columns.contains_key(&1));
    }
}
