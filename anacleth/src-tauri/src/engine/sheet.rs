//! A worksheet: cell contents, entry parsing (GRD-CEL-002/003), dependency graph and
//! recalculation (GRD-FX-034), circular references (GRD-FX-036).
//!
//! Recalculation is incremental: changing a cell re-evaluates only the formulas that depend
//! on it, directly or indirectly, in dependency order. Dependents are found by scanning the
//! formula list, which is fine for the sizes of this milestone; an index replaces the scan
//! when large workbooks arrive (performance, GRD-FX-048).

use super::address::Range;
use super::eval::{self, Context};
use super::history::History;
use super::style::Style;
use super::functions::VOLATILE;
use super::locale::{self, Locale, SHORT_DATE, SHORT_DATE_TIME};
use super::numfmt;
use super::parser::{self, Expr};
use super::value::{ErrorKind, Value};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    /// The content in invariant form ("=ROUND(A1*1.22,2)", "1234.5", "'007"): what files
    /// store. The formula bar shows it converted to the locale.
    pub input: String,
    pub formula: Option<Expr>,
    pub value: Value,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct CellView {
    pub row: u32,
    pub col: u32,
    /// What the formula bar shows, in the locale.
    pub input: String,
    /// The value as the cell's number format shows it.
    pub display: String,
    pub kind: &'static str,
    /// Color asked by the number format ("red", "blue", …).
    pub color: Option<String>,
    /// Font, fill, borders and alignment, when the cell has any (GRD-FMT).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
}

#[derive(Default)]
pub struct Sheet {
    pub name: String,
    pub locale: Locale,
    pub(super) cells: HashMap<(u32, u32), Cell>,
    /// Number format codes; a cell keeps its format when its content is cleared.
    pub(super) formats: HashMap<(u32, u32), String>,
    /// Font, fill, borders, alignment (only cells that have some).
    pub(super) styles: HashMap<(u32, u32), Style>,
    /// Column widths and row heights (GRD-FMT-011).
    pub(super) dims: super::dims::Dims,
    /// The workbook's default font (font 0 of the file): name and size in points.
    pub default_font: Option<(String, f64)>,
    /// Formula cell -> cells and ranges it reads (on this sheet or a named one).
    pub(super) precedents: HashMap<(u32, u32), Vec<parser::Dep>>,
    /// Formulas calling TODAY/NOW: recalculated on every change.
    pub(super) volatile: HashSet<(u32, u32)>,
    /// Cells currently part of a circular reference.
    pub circular: HashSet<(u32, u32)>,
    /// Undo and redo stacks (XCT-UND-001).
    pub history: History,
    /// Identifier inside the workbook: stays the same when the sheet is renamed or moved.
    pub id: u32,
    /// "hidden" or "veryHidden" (GRD-SHT-004); None = visible.
    pub state: Option<String>,
    /// Tab color, "RRGGBB" (GRD-SHT-005).
    pub tab_color: Option<String>,
    /// In a workbook, formulas may read other sheets: recalculation is left to the workbook,
    /// which finds the changed cells in `pending`.
    pub(super) deferred: bool,
    pub(super) pending: Vec<(u32, u32)>,
    /// Conditional formatting rules, highest priority first (GRD-FMT-020).
    pub cf: Vec<super::condfmt::Rule>,
    /// Defined names of the workbook, as formulas of this sheet see them (GRD-FX-014).
    pub names: super::names::Names,
    /// Every table of the workbook, for structured references (GRD-FX-016).
    pub tables: super::tables::Tables,
    /// Zoom in percent (GRD-UI-006), None = 100.
    pub zoom: Option<u32>,
    /// Frozen panes (GRD-DAT-015): rows above and columns left that do not scroll.
    pub freeze: Option<(u32, u32)>,
    /// Page setup for printing (GRD-PGS-001)
    pub page: super::page::PageSetup,
}

impl Context for Sheet {
    fn value(&self, row: u32, col: u32) -> Value {
        self.cells.get(&(row, col)).map(|c| c.value.clone()).unwrap_or(Value::Empty)
    }
    // A sheet on its own only knows itself.
    fn sheet_index(&self, name: &str) -> Option<usize> {
        parser::same_sheet(name, &self.name).then_some(0)
    }
    fn value_on(&self, _sheet: Option<usize>, row: u32, col: u32) -> Value {
        self.value(row, col)
    }
    fn name(&self, name: &str) -> Option<Expr> {
        self.names.lookup(name, &self.name).cloned()
    }
    fn structured(&self, table: &str, spec: &parser::Spec) -> Option<super::eval::Arg> {
        let (_, g) = self.tables.resolve(table, spec, &self.name, None).ok()?;
        Some(super::eval::Arg::Range(g, None))
    }
}

/// Totals of a selection for the status bar (GRD-UI-005).
#[derive(Serialize, Debug, PartialEq)]
pub struct Stats {
    /// Non-empty cells
    pub count: usize,
    /// Cells holding numbers
    pub numbers: usize,
    pub sum: String,
    pub average: Option<String>,
}

/// How an invariant entry is interpreted (files, GRD-CEL-003): "=…" formula, "'…" forced
/// text, TRUE/FALSE, error literals, numbers and percentages, otherwise text.
pub fn parse_entry(input: &str) -> Result<(Option<Expr>, Value), String> {
    if let Some(f) = input.strip_prefix('=') {
        if f.trim().is_empty() {
            return Ok((None, Value::Text(input.to_string())));
        }
        return parser::parse(f).map(|e| (Some(e), Value::Empty)).map_err(|e| e.0);
    }
    if input.is_empty() {
        return Ok((None, Value::Empty));
    }
    if let Some(t) = input.strip_prefix('\'') {
        return Ok((None, Value::Text(t.to_string())));
    }
    let trimmed = input.trim();
    if trimmed.eq_ignore_ascii_case("TRUE") {
        return Ok((None, Value::Bool(true)));
    }
    if trimmed.eq_ignore_ascii_case("FALSE") {
        return Ok((None, Value::Bool(false)));
    }
    if let Some(e) = ErrorKind::parse(trimmed) {
        return Ok((None, Value::Error(e)));
    }
    if let Some(n) = eval::parse_invariant_number(trimmed) {
        return Ok((None, Value::Number(n)));
    }
    Ok((None, Value::Text(input.to_string())))
}

/// The invariant text that reads back as this constant (text that would be read as
/// something else gets the forcing apostrophe).
pub fn invariant_input(v: &Value) -> String {
    match v {
        Value::Empty => String::new(),
        Value::Number(n) => format!("{n}"),
        Value::Bool(b) => (if *b { "TRUE" } else { "FALSE" }).into(),
        Value::Error(e) => e.code().into(),
        Value::Text(s) if s.is_empty() => String::new(),
        Value::Text(s) => match parse_entry(s) {
            Ok((None, Value::Text(t))) if &t == s => s.clone(),
            _ => format!("\'{s}"),
        },
    }
}

/// An entry typed by the user, in the locale.
pub struct Parsed {
    pub formula: Option<Expr>,
    pub value: Value,
    /// Invariant form to store
    pub input: String,
    /// Number format the entry implies ("50%" -> "0%"), applied to General cells.
    pub format: Option<String>,
}

/// Reads what the user typed (GRD-CEL-003, GRD-NUM-*), in the locale: formulas with the
/// locale's separators, numbers, percentages, currency, dates and times. In a cell
/// formatted as Text ("@") everything is text.
pub fn parse_local(input: &str, loc: Locale, cell_format: &str) -> Result<Parsed, String> {
    let text = |s: &str| Parsed { formula: None, value: Value::Text(s.to_string()), input: invariant_input(&Value::Text(s.to_string())), format: None };
    if input.is_empty() {
        return Ok(Parsed { formula: None, value: Value::Empty, input: String::new(), format: None });
    }
    if cell_format == "@" {
        return Ok(text(input));
    }
    if let Some(f) = input.strip_prefix('=') {
        if f.trim().is_empty() {
            return Ok(text(input));
        }
        let inv = locale::formula_to_invariant(f, loc);
        let expr = parser::parse(&inv).map_err(|e| e.0)?;
        let format = match &expr {
            Expr::Call(name, _) if name == "DATE" || name == "TODAY" => Some(SHORT_DATE.to_string()),
            Expr::Call(name, _) if name == "NOW" => Some(SHORT_DATE_TIME.to_string()),
            Expr::Call(name, _) if name == "TIME" => Some("h:mm".to_string()),
            _ => None,
        };
        return Ok(Parsed { formula: Some(expr), value: Value::Empty, input: format!("={inv}"), format });
    }
    if let Some(t) = input.strip_prefix('\'') {
        return Ok(text(t));
    }
    let trimmed = input.trim();
    let constant = if trimmed.eq_ignore_ascii_case("TRUE") {
        Some(Value::Bool(true))
    } else if trimmed.eq_ignore_ascii_case("FALSE") {
        Some(Value::Bool(false))
    } else {
        ErrorKind::parse(trimmed).map(Value::Error)
    };
    if let Some(v) = constant {
        return Ok(Parsed { input: invariant_input(&v), value: v, formula: None, format: None });
    }
    if let Some(r) = locale::recognize(trimmed, loc) {
        let v = Value::Number(r.value);
        return Ok(Parsed { input: invariant_input(&v), value: v, formula: None, format: r.format });
    }
    Ok(text(input))
}

/// The cell whose format a new formula inherits, as the reference does: the first cell of
/// a simple reference, sum or arithmetic (=A5+1 next to a date is a date).
fn format_source(e: &Expr) -> Option<(u32, u32)> {
    match e {
        Expr::Ref(r) => Some((r.row, r.col)),
        Expr::Range(g) => Some((g.start.row, g.start.col)),
        Expr::Binary(op, a, b) if matches!(op, parser::BinOp::Add | parser::BinOp::Sub | parser::BinOp::Mul | parser::BinOp::Div) => {
            format_source(a).or_else(|| format_source(b))
        }
        Expr::Neg(a) => format_source(a),
        Expr::Call(name, args) if ["SUM", "AVERAGE", "MIN", "MAX", "ROUND", "ROUNDUP", "ROUNDDOWN", "ABS", "IF"].contains(&name.as_str()) => {
            let from = if name == "IF" { 1 } else { 0 };
            args.iter().skip(from).find_map(format_source)
        }
        _ => None,
    }
}

fn contains_volatile(e: &Expr) -> bool {
    match e {
        Expr::Call(name, args) => VOLATILE.contains(&name.as_str()) || args.iter().any(contains_volatile),
        Expr::Neg(a) | Expr::Percent(a) => contains_volatile(a),
        Expr::Binary(_, a, b) => contains_volatile(a) || contains_volatile(b),
        _ => false,
    }
}

impl Sheet {
    pub fn new(name: &str) -> Self {
        Sheet { name: name.into(), ..Default::default() }
    }

    /// A reference read by a formula of this sheet points to this sheet.
    pub(super) fn is_local(&self, d: &parser::Dep) -> bool {
        d.0.as_deref().is_none_or(|n| parser::same_sheet(n, &self.name))
    }

    pub fn is_visible(&self) -> bool {
        self.state.is_none()
    }

    /// True when the sheet holds nothing: no content, format or style.
    pub fn is_blank(&self) -> bool {
        self.cells.is_empty() && self.formats.is_empty() && self.styles.is_empty()
    }

    /// A copy of the contents, formats and layout (no history), for Move or Copy.
    pub(super) fn duplicate(&self, name: &str, id: u32) -> Sheet {
        Sheet {
            name: name.into(),
            locale: self.locale,
            cells: self.cells.clone(),
            formats: self.formats.clone(),
            styles: self.styles.clone(),
            dims: self.dims.clone(),
            default_font: self.default_font.clone(),
            precedents: self.precedents.clone(),
            volatile: self.volatile.clone(),
            circular: self.circular.clone(),
            history: History::default(),
            id,
            state: None,
            tab_color: self.tab_color.clone(),
            deferred: self.deferred,
            pending: Vec::new(),
            cf: self.cf.clone(),
            zoom: self.zoom,
            freeze: self.freeze,
            page: self.page.clone(),
            names: self.names.clone(),
            tables: self.tables.clone(),
        }
    }

    pub fn format_of(&self, row: u32, col: u32) -> &str {
        self.formats.get(&(row, col)).map(String::as_str).unwrap_or("")
    }

    pub fn view(&self, row: u32, col: u32) -> CellView {
        let fmt = self.format_of(row, col);
        let (input, value) = match self.cells.get(&(row, col)) {
            Some(c) => (self.edit_text(c, fmt), c.value.clone()),
            None => (String::new(), Value::Empty),
        };
        let shown = numfmt::render(&value, fmt, self.locale);
        CellView { row, col, input, display: shown.text, kind: value.kind(), color: shown.color, style: self.styles.get(&(row, col)).cloned() }
    }

    /// The formula bar text: formulas with the locale's separators, numbers as the locale
    /// writes them (dates as dates), text with an apostrophe only when needed.
    fn edit_text(&self, c: &Cell, fmt: &str) -> String {
        // A formula, or one kept as typed because the parser could not read it
        if let Some(f) = c.input.strip_prefix('=') {
            if c.formula.is_some() || parse_entry(&c.input).is_err() {
                return format!("={}", locale::formula_to_local(f, self.locale));
            }
        }
        match &c.value {
            Value::Number(n) => numfmt::edit_text(*n, fmt, self.locale),
            Value::Text(s) => match parse_local(s, self.locale, fmt) {
                Ok(p) if p.formula.is_none() && p.value == Value::Text(s.clone()) => s.clone(),
                _ => format!("\'{s}"),
            },
            v => invariant_input(v),
        }
    }

    /// Every cell with content or a style (empty filled or bordered cells show too).
    pub fn all_views(&self) -> Vec<CellView> {
        let keys: std::collections::BTreeSet<_> = self.cells.keys().chain(self.styles.keys()).copied().collect();
        keys.into_iter().map(|(r, c)| self.view(r, c)).collect()
    }

    /// Every style, in row-major order (for saving).
    pub fn styles(&self) -> Vec<(u32, u32, Style)> {
        let mut v: Vec<_> = self.styles.iter().map(|(k, s)| (k.0, k.1, s.clone())).collect();
        v.sort_by_key(|x| (x.0, x.1));
        v
    }

    /// Iterates the stored cells as (row, col, input, value), in row-major order.
    pub fn entries(&self) -> Vec<(u32, u32, String, Value)> {
        let mut keys: Vec<_> = self.cells.keys().copied().collect();
        keys.sort();
        keys.into_iter()
            .map(|k| {
                let c = &self.cells[&k];
                (k.0, k.1, c.input.clone(), c.value.clone())
            })
            .collect()
    }

    /// Every non-General format, in row-major order (for saving).
    pub fn formats(&self) -> Vec<(u32, u32, String)> {
        let mut v: Vec<_> = self.formats.iter().map(|(k, f)| (k.0, k.1, f.clone())).collect();
        v.sort();
        v
    }

    pub(super) fn put(&mut self, key: (u32, u32), p: Parsed) {
        if p.input.is_empty() {
            self.place(key, None);
            return;
        }
        if let Some(nf) = p.format {
            if numfmt::is_general(self.format_of(key.0, key.1)) {
                self.formats.insert(key, nf);
            }
        }
        self.place(key, Some(Cell { input: p.input, formula: p.formula, value: p.value }));
    }

    /// Stores (or removes) a cell and keeps the dependency graph in step. Values of formulas
    /// are refreshed by the caller's recalculation.
    /// The cells and ranges a formula reads, names expanded.
    pub(super) fn deps_of(&self, f: &Expr, key: (u32, u32)) -> Vec<parser::Dep> {
        let mut deps = Vec::new();
        let mut e = std::borrow::Cow::Borrowed(f);
        if !self.names.is_empty() {
            e = std::borrow::Cow::Owned(self.names.expand_for(&e, &self.name));
        }
        if !self.tables.is_empty() && super::tables::has_structured(&e) {
            e = std::borrow::Cow::Owned(self.tables.plain(&e, &self.name, Some(key)));
        }
        parser::precedents(&e, &mut deps);
        deps
    }

    /// Links every formula again (the defined names changed).
    pub(super) fn relink(&mut self) {
        let keys: Vec<(u32, u32)> = self.cells.iter().filter(|(_, c)| c.formula.is_some()).map(|(k, _)| *k).collect();
        for k in keys {
            let c = self.cells[&k].clone();
            self.place(k, Some(c));
        }
    }

    pub(super) fn place(&mut self, key: (u32, u32), cell: Option<Cell>) {
        self.precedents.remove(&key);
        self.volatile.remove(&key);
        let Some(cell) = cell else {
            self.cells.remove(&key);
            return;
        };
        if let Some(f) = &cell.formula {
            let deps = self.deps_of(f, key);
            self.precedents.insert(key, deps);
            if contains_volatile(f) {
                self.volatile.insert(key);
            }
        }
        self.cells.insert(key, cell);
    }

    fn recalc_all(&mut self) {
        let all: Vec<_> = self.precedents.keys().copied().collect();
        self.recalc(&all);
    }

    /// Replaces the whole sheet with invariant entries (an .xlsx file) and their formats.
    /// Formulas the parser rejects are kept with their cached value. Returns how many.
    pub fn load(&mut self, entries: Vec<(u32, u32, String, Value)>, formats: Vec<(u32, u32, String)>) -> usize {
        self.styles.clear();
        self.dims = Default::default();
        self.cells.clear();
        self.precedents.clear();
        self.volatile.clear();
        self.circular.clear();
        self.history.clear();
        self.formats = formats.into_iter().filter(|f| !numfmt::is_general(&f.2)).map(|(r, c, f)| ((r, c), f)).collect();
        let mut preserved = 0;
        for (r, c, input, cached) in entries {
            match parse_entry(&input) {
                Ok((formula, constant)) => {
                    let value = if formula.is_some() { cached } else { constant };
                    self.put((r, c), Parsed { formula, value, input, format: None });
                }
                Err(_) => {
                    preserved += 1;
                    self.cells.insert((r, c), Cell { input, formula: None, value: cached });
                }
            }
        }
        self.recalc_all();
        preserved
    }

    /// Replaces the whole sheet with text typed in the locale (a CSV file).
    pub fn load_local(&mut self, fields: Vec<(u32, u32, String)>) {
        self.load(Vec::new(), Vec::new());
        for (r, c, field) in fields {
            let p = parse_local(&field, self.locale, "").unwrap_or_else(|_| Parsed {
                formula: None,
                input: invariant_input(&Value::Text(field.clone())),
                value: Value::Text(field.clone()),
                format: None,
            });
            self.put((r, c), p);
        }
        self.recalc_all();
    }

    /// Changes the locale; coercions of text to numbers may change, so everything recalculates.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn set_locale(&mut self, loc: Locale) {
        self.locale = loc;
        self.recalc_all();
    }

    /// Sets a cell from what the user typed (in the locale) and recalculates what depends on
    /// it. Returns every cell whose shown value may have changed. A formula with a syntax
    /// error is rejected.
    pub fn set(&mut self, row: u32, col: u32, input: &str) -> Result<Vec<CellView>, String> {
        let key = (row, col);
        let mut p = parse_local(input, self.locale, self.format_of(row, col))?;
        if p.format.is_none() {
            if let Some(src) = p.formula.as_ref().and_then(format_source) {
                let f = self.format_of(src.0, src.1);
                if !numfmt::is_general(f) && f != "@" {
                    p.format = Some(f.to_string());
                }
            }
        }
        let before = self.capture(&[key]);
        self.put(key, p);
        let dirty = self.dirty_with_volatile(&[key]);
        self.recalc(&dirty);
        let at = super::address::CellRef::new(row, col);
        self.record("typing".into(), Range::new(at, at), before);
        Ok(dirty.iter().map(|&(r, c)| self.view(r, c)).collect())
    }

    pub(super) fn dirty_with_volatile(&self, changed: &[(u32, u32)]) -> Vec<(u32, u32)> {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for &k in changed.iter().chain(self.volatile.iter()) {
            for d in self.dirty_from(k) {
                if seen.insert(d) {
                    out.push(d);
                }
            }
        }
        out
    }

    /// Clears the contents of a range (formats stay, as with the Delete key).
    pub fn clear(&mut self, range: Range) -> Vec<CellView> {
        let keys: Vec<_> = self.cells.keys().copied().filter(|&(r, c)| range.contains(r, c)).collect();
        let before = self.capture(&keys);
        for &k in &keys {
            self.place(k, None);
        }
        let dirty = self.dirty_with_volatile(&keys);
        self.recalc(&dirty);
        self.record("clear".into(), range, before);
        dirty.iter().map(|&(r, c)| self.view(r, c)).collect()
    }

    /// Applies a number format to a range ("General" or "" removes it).
    pub fn set_format(&mut self, range: Range, code: &str) -> Vec<CellView> {
        let keys: Vec<_> = range.cells().collect();
        let before = self.capture(&keys);
        for (r, c) in range.cells() {
            if numfmt::is_general(code) {
                self.formats.remove(&(r, c));
            } else {
                self.formats.insert((r, c), code.to_string());
            }
        }
        self.record("format".into(), range, before);
        self.views_in(range)
    }

    /// Increase (+1) or decrease (-1) decimals, starting from the active cell's format.
    pub fn adjust_decimals(&mut self, range: Range, active: (u32, u32), delta: i32) -> Vec<CellView> {
        let code = self.format_of(active.0, active.1).to_string();
        let shown = match self.cells.get(&active).map(|c| &c.value) {
            Some(Value::Number(n)) => numfmt::general(*n, self.locale),
            _ => String::new(),
        };
        let new = numfmt::adjust_decimals(&code, &shown, delta, self.locale);
        self.set_format(range, &new)
    }

    /// Cells of the range to redraw: all of them for small ranges (a style may have just
    /// been removed), otherwise those with content or a style.
    pub(super) fn views_in(&self, range: Range) -> Vec<CellView> {
        if (range.rows() as u64) * (range.cols() as u64) <= 100_000 {
            return range.cells().map(|(r, c)| self.view(r, c)).collect();
        }
        let keys: std::collections::BTreeSet<_> =
            self.cells.keys().chain(self.styles.keys()).copied().filter(|&(r, c)| range.contains(r, c)).collect();
        keys.into_iter().map(|(r, c)| self.view(r, c)).collect()
    }

    /// Count, sum and average of a selection, shown with the cells' common format.
    pub fn stats(&self, range: Range) -> Stats {
        let mut count = 0;
        let mut nums = Vec::new();
        let mut common: Option<&str> = None;
        let mut same = true;
        for (&(r, c), cell) in &self.cells {
            if !range.contains(r, c) || cell.value.is_empty() {
                continue;
            }
            count += 1;
            if let Value::Number(n) = cell.value {
                nums.push(n);
                let f = self.format_of(r, c);
                match common {
                    None => common = Some(f),
                    Some(x) if x != f => same = false,
                    _ => {}
                }
            }
        }
        let fmt = if same { common.unwrap_or("") } else { "" };
        let show = |n: f64| numfmt::render(&Value::Number(n), fmt, self.locale).text;
        let sum: f64 = nums.iter().sum();
        Stats {
            count,
            numbers: nums.len(),
            sum: show(sum),
            average: if nums.is_empty() { None } else { Some(show(sum / nums.len() as f64)) },
        }
    }

    /// The changed cell plus every formula depending on it, transitively.
    fn dirty_from(&self, start: (u32, u32)) -> Vec<(u32, u32)> {
        let mut seen: HashSet<(u32, u32)> = HashSet::from([start]);
        let mut order = vec![start];
        let mut i = 0;
        while i < order.len() {
            let (r, c) = order[i];
            for (cell, ranges) in &self.precedents {
                if !seen.contains(cell) && ranges.iter().any(|d| self.is_local(d) && d.1.contains(r, c)) {
                    seen.insert(*cell);
                    order.push(*cell);
                }
            }
            i += 1;
        }
        order
    }

    /// Re-evaluates the formulas among `dirty` so that every formula is computed after the
    /// cells it reads. Cells in a cycle get 0 and are listed in `circular`.
    pub(super) fn recalc(&mut self, dirty: &[(u32, u32)]) {
        if self.deferred {
            self.pending.extend_from_slice(dirty);
            return;
        }
        locale::set_current(self.locale);
        let set: HashSet<_> = dirty.iter().copied().collect();
        for k in dirty {
            self.circular.remove(k);
        }
        // 0 = not visited, 1 = in progress, 2 = done
        let mut state: HashMap<(u32, u32), u8> = HashMap::new();
        let mut order = Vec::new();
        let mut cyclic = HashSet::new();
        for &k in dirty {
            self.visit(k, &set, &mut state, &mut order, &mut cyclic, &mut Vec::new());
        }
        for k in order {
            if cyclic.contains(&k) {
                continue;
            }
            let Some(f) = self.cells.get(&k).and_then(|c| c.formula.clone()) else { continue };
            let v = eval::eval(&f, self);
            if let Some(cell) = self.cells.get_mut(&k) {
                cell.value = v;
            }
        }
        for k in cyclic {
            if let Some(cell) = self.cells.get_mut(&k) {
                cell.value = Value::Number(0.0);
            }
            self.circular.insert(k);
        }
    }

    fn visit(
        &self,
        k: (u32, u32),
        set: &HashSet<(u32, u32)>,
        state: &mut HashMap<(u32, u32), u8>,
        order: &mut Vec<(u32, u32)>,
        cyclic: &mut HashSet<(u32, u32)>,
        stack: &mut Vec<(u32, u32)>,
    ) {
        match state.get(&k) {
            Some(2) => return,
            Some(1) => {
                // Everything on the stack from k onward is in the cycle.
                if let Some(pos) = stack.iter().position(|x| *x == k) {
                    cyclic.extend(stack[pos..].iter().copied());
                }
                return;
            }
            _ => {}
        }
        state.insert(k, 1);
        stack.push(k);
        if let Some(ranges) = self.precedents.get(&k) {
            let deps: Vec<_> = set.iter().copied().filter(|(r, c)| ranges.iter().any(|d| self.is_local(d) && d.1.contains(*r, *c))).collect();
            for d in deps {
                self.visit(d, set, state, order, cyclic, stack);
            }
        }
        stack.pop();
        state.insert(k, 2);
        order.push(k);
    }
}

/// Convenience for tests using A1 text.
#[cfg(test)]
pub fn a1(s: &str) -> (u32, u32) {
    let r = super::address::CellRef::parse(s).expect("valid A1");
    (r.row, r.col)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(entries: &[(&str, &str)]) -> Sheet {
        let mut s = Sheet::new("Sheet1");
        for (at, input) in entries {
            let (r, c) = a1(at);
            s.set(r, c, input).unwrap();
        }
        s
    }

    fn show(s: &Sheet, at: &str) -> String {
        let (r, c) = a1(at);
        s.view(r, c).display
    }

    #[test]
    fn entry_parsing() {
        assert_eq!(parse_entry("12").unwrap().1, Value::Number(12.0));
        assert_eq!(parse_entry("50%").unwrap().1, Value::Number(0.5));
        assert_eq!(parse_entry("true").unwrap().1, Value::Bool(true));
        assert_eq!(parse_entry("'12").unwrap().1, Value::Text("12".into()));
        assert_eq!(parse_entry("#N/A").unwrap().1, Value::Error(ErrorKind::NA));
        assert_eq!(parse_entry("ciao").unwrap().1, Value::Text("ciao".into()));
        assert!(parse_entry("=1+").is_err());
        assert_eq!(parse_entry("=").unwrap().1, Value::Text("=".into()));
    }

    #[test]
    fn arithmetic_and_coercion() {
        let s = sheet(&[
            ("A1", "2"),
            ("A2", "3"),
            ("A3", "=A1*A2+1"),
            ("A4", "=-2^2"),
            ("A5", "=\"1\"+1"),
            ("A6", "=TRUE+1"),
            ("A7", "=A1/0"),
            ("A8", "=\"a\"+1"),
            ("A9", "=B9+1"),
            ("A10", "=10%"),
            ("A11", "=2^3^2"),
            ("A12", "=\"Tot: \"&A3"),
            ("A13", "=0.1+0.2"),
        ]);
        let expect = [
            ("A3", "7"), ("A4", "4"), ("A5", "2"), ("A6", "2"), ("A7", "#DIV/0!"), ("A8", "#VALUE!"),
            ("A9", "1"), ("A10", "0.1"), ("A11", "64"), ("A12", "Tot: 7"), ("A13", "0.3"),
        ];
        for (at, want) in expect {
            assert_eq!(show(&s, at), want, "{at}");
        }
    }

    #[test]
    fn comparisons() {
        let s = sheet(&[
            ("A1", "=\"abc\"=\"ABC\""),
            ("A2", "=1<\"a\""),
            ("A3", "=\"z\"<TRUE"),
            ("A4", "=B1=0"),
            ("A5", "=B1=\"\""),
            ("A6", "=2<>2"),
        ]);
        for (at, want) in [("A1", "TRUE"), ("A2", "TRUE"), ("A3", "TRUE"), ("A4", "TRUE"), ("A5", "TRUE"), ("A6", "FALSE")] {
            assert_eq!(show(&s, at), want, "{at}");
        }
    }

    #[test]
    fn functions_first_set() {
        let s = sheet(&[
            ("A1", "10"),
            ("A2", "20"),
            ("A3", "testo"),
            ("A4", "TRUE"),
            ("B1", "=SUM(A1:A4)"),
            ("B2", "=AVERAGE(A1:A4)"),
            ("B3", "=COUNT(A1:A4)"),
            ("B4", "=COUNTA(A1:A5)"),
            ("B5", "=SUM(1,\"2\",TRUE)"),
            ("B6", "=IF(A1>5,\"big\",\"small\")"),
            ("B7", "=IFERROR(1/0,\"oops\")"),
            ("B8", "=ROUND(2.675,2)"),
            ("B9", "=ROUND(-2.5,0)"),
            ("B10", "=MOD(-3,2)"),
            ("B11", "=MID(\"Anacleth\",2,4)"),
            ("B12", "=CONCAT(A1:A2,\"!\")"),
            ("B13", "=AND(A1>5,A2>5)"),
            ("B14", "=AVERAGE(C1:C3)"),
            ("B15", "=MAX(A1:A4)"),
            ("B16", "=COUNTBLANK(A1:A6)"),
            ("B17", "=LEFT(\"abc\")"),
            ("B18", "=SQRT(-1)"),
            ("B19", "=NOSUCH(1)"),
            ("B20", "=TRIM(\"  a   b \")"),
            ("B21", "=IF(FALSE,1)"),
            ("B22", "=ROUNDDOWN(-1.99,0)"),
        ]);
        let expect = [
            ("B1", "30"), ("B2", "15"), ("B3", "2"), ("B4", "4"), ("B5", "4"), ("B6", "big"), ("B7", "oops"),
            ("B8", "2.68"), ("B9", "-3"), ("B10", "1"), ("B11", "nacl"), ("B12", "1020!"), ("B13", "TRUE"),
            ("B14", "#DIV/0!"), ("B15", "20"), ("B16", "2"), ("B17", "a"), ("B18", "#NUM!"), ("B19", "#NAME?"),
            ("B20", "a b"), ("B21", "FALSE"), ("B22", "-1"),
        ];
        for (at, want) in expect {
            assert_eq!(show(&s, at), want, "{at}");
        }
    }

    #[test]
    fn recalculation_follows_dependencies() {
        let mut s = sheet(&[("A1", "1"), ("A2", "=A1*2"), ("A3", "=A2+A1"), ("A4", "=SUM(A1:A3)")]);
        assert_eq!(show(&s, "A4"), "6");
        let (r, c) = a1("A1");
        let changed = s.set(r, c, "10").unwrap();
        assert_eq!(show(&s, "A2"), "20");
        assert_eq!(show(&s, "A3"), "30");
        assert_eq!(show(&s, "A4"), "60");
        assert_eq!(changed.len(), 4);
        // Clearing a cell makes dependents see an empty value.
        s.set(r, c, "").unwrap();
        assert_eq!(show(&s, "A4"), "0");
    }

    #[test]
    fn loading_computes_formulas_and_keeps_unreadable_ones() {
        let mut s = Sheet::new("x");
        let n = s.load(vec![
            (0, 0, "2".into(), Value::Empty),
            (0, 1, "=A1*3".into(), Value::Empty),
            (0, 2, "=B1+1".into(), Value::Empty),
            (1, 0, "=FOO(".into(), Value::Number(7.0)),
        ], Vec::new());
        assert_eq!(n, 1);
        assert_eq!(show(&s, "C1"), "7");
        assert_eq!(show(&s, "A2"), "7");
        assert_eq!(s.view(1, 0).input, "=FOO(");
    }

    #[test]
    fn italian_entry_formats_and_formula_bar() {
        let mut s = Sheet::new("x");
        s.set_locale(super::locale::IT);
        for (at, input) in [
            ("A1", "1,5"), ("A2", "1.234,5"), ("A3", "=ROUND(A1*1,22;2)"), ("A4", "12,5%"), ("A5", "16/11/2026"),
            ("A6", "=A5+1"), ("A7", "=TEXT(A5;\"dddd d mmmm\")"), ("A8", "=\"Tot: \"&A1"), ("A9", "=VALUE(\"2,5\")*2"),
            ("A10", "1.5"), ("A11", "=YEAR(A5)&\"-\"&MONTH(A5)&\"-\"&DAY(A5)"), ("A12", "=WEEKDAY(A5;2)"),
            ("A13", "=DATE(2026;14;1)"), ("A14", "=HOUR(\"14:30\")+MINUTE(\"14:30\")"), ("A15", "=TIME(25;0;0)"),
        ] {
            let (r, c) = a1(at);
            s.set(r, c, input).unwrap();
        }
        let expect = [
            ("A1", "1,5"), ("A2", "1.234,50"), ("A3", "1,83"), ("A4", "12,5%"), ("A5", "16/11/2026"), ("A6", "17/11/2026"),
            ("A7", "lunedì 16 novembre"), ("A8", "Tot: 1,5"), ("A9", "5"), ("A10", "1.5"), ("A11", "2026-11-16"),
            ("A12", "1"), ("A13", "01/02/2027"), ("A14", "44"), ("A15", "1:00"),
        ];
        for (at, want) in expect {
            assert_eq!(show(&s, at), want, "{at}");
        }
        let bar = |s: &Sheet, at: &str| {
            let (r, c) = a1(at);
            s.view(r, c).input
        };
        assert_eq!(bar(&s, "A3"), "=ROUND(A1*1,22;2)");
        assert_eq!(bar(&s, "A2"), "1234,5");
        assert_eq!(bar(&s, "A4"), "12,5%");
        assert_eq!(bar(&s, "A5"), "16/11/2026");
        assert_eq!(bar(&s, "A10"), "1.5");
        // Stored invariant, so files read the same everywhere
        assert!(s.entries().iter().any(|e| e.2 == "=ROUND(A1*1.22,2)"));
        // A General cell keeps its value but shows Italian decimals
        let (r, c) = a1("B1");
        s.set(r, c, "'0,5").unwrap();
        assert_eq!(bar(&s, "B1"), "'0,5");
        let stats = s.stats(Range::new(super::super::address::CellRef::new(0, 0), super::super::address::CellRef::new(1, 0)));
        assert_eq!((stats.count, stats.numbers, stats.sum.as_str()), (2, 2, "1236"));
    }

    #[test]
    fn formats_survive_clearing_and_text_format_keeps_text() {
        let mut s = Sheet::new("x");
        let r = Range::new(super::super::address::CellRef::new(0, 0), super::super::address::CellRef::new(0, 0));
        s.set_format(r, "@");
        s.set(0, 0, "007").unwrap();
        assert_eq!(s.view(0, 0).display, "007");
        assert_eq!(s.view(0, 0).kind, "text");
        s.clear(r);
        assert_eq!(s.format_of(0, 0), "@");
        s.set_format(r, "0.00");
        s.set(0, 0, "2").unwrap();
        s.adjust_decimals(r, (0, 0), 1);
        assert_eq!(s.view(0, 0).display, "2.000");
        assert_eq!(s.format_of(0, 0), "0.000");
    }

    #[test]
    fn circular_references_are_detected_and_cleared() {
        let mut s = sheet(&[("A1", "=B1+1"), ("B1", "=A1+1")]);
        assert!(s.circular.contains(&a1("A1")) && s.circular.contains(&a1("B1")));
        assert_eq!(show(&s, "A1"), "0");
        let (r, c) = a1("B1");
        s.set(r, c, "5").unwrap();
        assert!(s.circular.is_empty());
        assert_eq!(show(&s, "A1"), "6");
        let mut s2 = sheet(&[("A1", "=A1")]);
        assert!(s2.circular.contains(&a1("A1")));
        let (r, c) = a1("A1");
        s2.set(r, c, "3").unwrap();
        assert!(s2.circular.is_empty());
    }
}
