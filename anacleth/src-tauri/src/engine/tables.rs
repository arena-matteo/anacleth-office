//! Tables (GRD-TBL-001/002/005) and structured references (GRD-FX-016).
//!
//! A table is a named range with a header row, unique column names, a style and its own
//! filter. Tables live with the sheet's layout (`Dims`), so creating, resizing or restyling
//! one is undone like a change of row heights. The workbook gives every sheet a shared
//! directory of all tables (like the defined names), used to resolve structured references
//! when formulas are linked and evaluated.

use super::address::{CellRef, Range};
use super::data::AutoFilter;
use super::parser::{self, Expr, Spec};
use super::sheet::Sheet;
use super::structure::{Moved, Shift};
use super::value::ErrorKind;
use super::workbook::Workbook;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

type Key = (u32, u32);

/// The style new tables get (the reference's default name, our own look).
pub const DEFAULT_STYLE: &str = "TableStyleMedium2";

#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    /// Unique in the workbook (the file's table id)
    pub id: u32,
    pub name: String,
    /// Header row and totals row included
    pub range: Range,
    pub header: bool,
    /// Rows of totals at the bottom (kept from files; not created yet)
    pub totals: u32,
    pub columns: Vec<String>,
    pub style: String,
    pub first_col: bool,
    pub last_col: bool,
    pub row_stripes: bool,
    pub col_stripes: bool,
    /// The filter of the table (Some = filter buttons shown)
    pub filter: Option<AutoFilter>,
}

impl Table {
    pub fn data_first(&self) -> u32 {
        self.range.start.row + u32::from(self.header)
    }

    pub fn data_last(&self) -> u32 {
        self.range.end.row.saturating_sub(self.totals)
    }

    /// Header and data rows (what sorting and filtering cover).
    pub fn sort_range(&self) -> Range {
        Range::new(self.range.start, CellRef::new(self.data_last(), self.range.end.col))
    }

    pub fn set_filter_button(&mut self, on: bool) {
        self.filter = match (on && self.header, self.filter.take()) {
            (true, Some(mut f)) => {
                f.range = self.sort_range();
                Some(f)
            }
            (true, None) => Some(AutoFilter { range: self.sort_range(), columns: BTreeMap::new(), sort: None }),
            (false, _) => None,
        };
    }

    /// Keeps the filter's range on the table's rows.
    fn sync_filter(&mut self) {
        let r = self.sort_range();
        if let Some(f) = self.filter.as_mut() {
            f.range = r;
            let n = r.cols();
            f.columns.retain(|off, _| *off < n);
        }
    }
}

/// What the interface needs of a table.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TableView {
    pub id: u32,
    pub name: String,
    pub range: [u32; 4],
    pub header: bool,
    pub totals: u32,
    pub columns: Vec<String>,
    pub style: String,
    pub first_col: bool,
    pub last_col: bool,
    pub row_stripes: bool,
    pub col_stripes: bool,
    pub filter_button: bool,
}

/// Options the Table Design tab changes (missing = unchanged).
#[derive(Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct TablePatch {
    pub name: Option<String>,
    pub style: Option<String>,
    pub first_col: Option<bool>,
    pub last_col: Option<bool>,
    pub row_stripes: Option<bool>,
    pub col_stripes: Option<bool>,
    pub filter_button: Option<bool>,
}

/* ---------------------------------------------------------------- directory */

struct DirEntry {
    name: String,
    sheet: String,
    range: Range,
    header: bool,
    totals: u32,
    columns: Vec<String>,
}

/// Every table of the workbook, as formulas see them.
#[derive(Default)]
pub struct TableDir {
    entries: Vec<DirEntry>,
}

impl std::fmt::Debug for TableDir {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TableDir({} tables)", self.entries.len())
    }
}

pub type Tables = Arc<TableDir>;

impl TableDir {
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn has(&self, name: &str) -> bool {
        self.entries.iter().any(|e| e.name.eq_ignore_ascii_case(name))
    }

    /// The sheet and cells a structured reference stands for, seen from `cell` of `sheet`.
    pub fn resolve(&self, table: &str, spec: &Spec, sheet: &str, cell: Option<Key>) -> Result<(String, Range), ErrorKind> {
        let e = if table.is_empty() {
            let (r, c) = cell.ok_or(ErrorKind::Ref)?;
            self.entries.iter().find(|e| parser::same_sheet(&e.sheet, sheet) && e.range.contains(r, c))
        } else {
            self.entries.iter().find(|e| e.name.eq_ignore_ascii_case(table))
        }
        .ok_or(ErrorKind::Ref)?;
        let g = e.range;
        let first = g.start.row + u32::from(e.header);
        let last = g.end.row.saturating_sub(e.totals);
        let (r1, r2) = if spec.items & Spec::THIS_ROW != 0 {
            let (r, _) = cell.ok_or(ErrorKind::Value)?;
            if r < first || r > last {
                return Err(ErrorKind::Value);
            }
            (r, r)
        } else {
            let mut lo = u32::MAX;
            let mut hi = 0;
            let mut add = |a: u32, b: u32| {
                lo = lo.min(a);
                hi = hi.max(b);
            };
            let items = if spec.items == 0 { Spec::DATA } else { spec.items };
            if items & Spec::ALL != 0 {
                add(g.start.row, g.end.row);
            }
            if items & Spec::HEADERS != 0 {
                if !e.header {
                    return Err(ErrorKind::Ref);
                }
                add(g.start.row, g.start.row);
            }
            if items & Spec::DATA != 0 {
                if first > last {
                    return Err(ErrorKind::Ref);
                }
                add(first, last);
            }
            if items & Spec::TOTALS != 0 {
                if e.totals == 0 {
                    return Err(ErrorKind::Ref);
                }
                add(last + 1, g.end.row);
            }
            if lo > hi {
                return Err(ErrorKind::Ref);
            }
            (lo, hi)
        };
        let col = |n: &str| e.columns.iter().position(|c| c.eq_ignore_ascii_case(n) || c.to_lowercase() == n.to_lowercase()).map(|i| g.start.col + i as u32).ok_or(ErrorKind::Ref);
        let (c1, c2) = match (&spec.c1, &spec.c2) {
            (Some(a), Some(b)) => {
                let (x, y) = (col(a)?, col(b)?);
                (x.min(y), x.max(y))
            }
            (Some(a), None) => {
                let x = col(a)?;
                (x, x)
            }
            _ => (g.start.col, g.end.col),
        };
        Ok((e.sheet.clone(), Range::new(CellRef::new(r1, c1), CellRef::new(r2, c2))))
    }

    /// `e` with structured references (and bare table names) replaced by plain references,
    /// sheet-qualified, as seen from `cell` of `sheet`: for the dependency graph and for
    /// Convert to Range.
    pub fn plain(&self, e: &Expr, sheet: &str, cell: Option<Key>) -> Expr {
        let as_ref = |s: String, g: Range| {
            let inner = if g.rows() * g.cols() == 1 { Expr::Ref(g.start) } else { Expr::Range(g) };
            if parser::same_sheet(&s, sheet) { inner } else { Expr::OnSheet(s, Box::new(inner)) }
        };
        match e {
            Expr::Structured(t, spec) => match self.resolve(t, spec, sheet, cell) {
                Ok((s, g)) => as_ref(s, g),
                Err(k) => Expr::Error(k),
            },
            Expr::Name(n) if self.has(n) => match self.resolve(n, &Spec { items: Spec::DATA, ..Default::default() }, sheet, cell) {
                Ok((s, g)) => as_ref(s, g),
                Err(k) => Expr::Error(k),
            },
            Expr::Neg(a) => Expr::Neg(Box::new(self.plain(a, sheet, cell))),
            Expr::Percent(a) => Expr::Percent(Box::new(self.plain(a, sheet, cell))),
            Expr::Binary(op, a, b) => Expr::Binary(*op, Box::new(self.plain(a, sheet, cell)), Box::new(self.plain(b, sheet, cell))),
            Expr::Call(n, args) => Expr::Call(n.clone(), args.iter().map(|a| self.plain(a, sheet, cell)).collect()),
            other => other.clone(),
        }
    }
}

/// Whether an expression holds a structured reference (or a bare name, maybe a table).
pub fn has_structured(e: &Expr) -> bool {
    match e {
        Expr::Structured(..) | Expr::Name(_) => true,
        Expr::Neg(a) | Expr::Percent(a) => has_structured(a),
        Expr::Binary(_, a, b) => has_structured(a) || has_structured(b),
        Expr::Call(_, args) => args.iter().any(has_structured),
        _ => false,
    }
}

/// Rewrites the structured references of `e`: `f(table, spec)` returns the replacement.
fn map_structured(e: &Expr, f: &dyn Fn(&str, &Spec) -> Option<Expr>) -> Expr {
    match e {
        Expr::Structured(t, s) => f(t, s).unwrap_or_else(|| e.clone()),
        Expr::Neg(a) => Expr::Neg(Box::new(map_structured(a, f))),
        Expr::Percent(a) => Expr::Percent(Box::new(map_structured(a, f))),
        Expr::Binary(op, a, b) => Expr::Binary(*op, Box::new(map_structured(a, f)), Box::new(map_structured(b, f))),
        Expr::Call(n, args) => Expr::Call(n.clone(), args.iter().map(|a| map_structured(a, f)).collect()),
        other => other.clone(),
    }
}

/* ---------------------------------------------------------------- look (GRD-TBL-002) */

/// What a table style gives a cell, under the cell's own formatting.
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct TableCell {
    pub row: u32,
    pub col: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub bold: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_top: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_bottom: Option<String>,
}

/// Theme colours the styles are built from: neutral, then the six accents.
const BASE: [&str; 7] = ["404040", "4472C4", "ED7D31", "A5A5A5", "FFC000", "5B9BD5", "70AD47"];

fn mix(hex: &str, toward: (f64, f64, f64), amount: f64) -> String {
    let v = u32::from_str_radix(hex, 16).unwrap_or(0);
    let (r, g, b) = (((v >> 16) & 255) as f64, ((v >> 8) & 255) as f64, (v & 255) as f64);
    let m = |c: f64, t: f64| (c + (t - c) * amount).round().clamp(0.0, 255.0) as u32;
    format!("{:02X}{:02X}{:02X}", m(r, toward.0), m(g, toward.1), m(b, toward.2))
}
fn tint(hex: &str, a: f64) -> String {
    mix(hex, (255.0, 255.0, 255.0), a)
}
fn shade(hex: &str, a: f64) -> String {
    mix(hex, (0.0, 0.0, 0.0), a)
}

/// Family ("Light", "Medium", "Dark"), variant and colour of a style name.
fn parse_style(name: &str) -> (&'static str, u32, &'static str) {
    let (fam, n) = if let Some(n) = name.strip_prefix("TableStyleLight") {
        ("Light", n)
    } else if let Some(n) = name.strip_prefix("TableStyleMedium") {
        ("Medium", n)
    } else if let Some(n) = name.strip_prefix("TableStyleDark") {
        ("Dark", n)
    } else {
        ("Medium", "2")
    };
    let n: u32 = n.parse().unwrap_or(2).max(1);
    (fam, (n - 1) / 7, BASE[((n - 1) % 7) as usize])
}

/// The look of a part of a table. `band` = an odd stripe; `first`/`last` = emphasised edges.
fn look(style: &str, header: bool, band: bool, edge: bool, last_row: bool) -> TableCell {
    let (fam, variant, c) = parse_style(style);
    let mut t = TableCell::default();
    let line = |hex: &str| Some(format!("thin {hex}"));
    match (fam, variant) {
        ("Light", 0) => {
            if header {
                t.bold = true;
                t.border_bottom = line(c);
                t.border_top = line(c);
            } else if band {
                t.fill = Some(tint(c, 0.8));
            }
            if last_row {
                t.border_bottom = line(c);
            }
        }
        ("Light", 1) => {
            if header {
                t.bold = true;
                t.fill = Some(c.into());
                t.color = Some("FFFFFF".into());
            } else {
                t.border_bottom = line(&tint(c, 0.4));
                if band {
                    t.fill = Some(tint(c, 0.85));
                }
            }
        }
        ("Light", _) => {
            t.border_top = line(&tint(c, 0.4));
            t.border_bottom = line(&tint(c, 0.4));
            if header {
                t.bold = true;
                t.border_bottom = line(c);
            } else if band {
                t.fill = Some(tint(c, 0.8));
            }
        }
        ("Medium", 0) => {
            if header {
                t.bold = true;
                t.fill = Some(c.into());
                t.color = Some("FFFFFF".into());
            } else {
                t.fill = Some(tint(c, if band { 0.8 } else { 0.95 }));
                t.border_bottom = line(&tint(c, 0.6));
            }
        }
        ("Medium", 1) => {
            if header {
                t.bold = true;
                t.fill = Some(shade(c, 0.25));
                t.color = Some("FFFFFF".into());
            } else {
                t.fill = Some(tint(c, if band { 0.6 } else { 0.8 }));
            }
        }
        ("Medium", 2) => {
            if header {
                t.bold = true;
                t.fill = Some("404040".into());
                t.color = Some("FFFFFF".into());
                t.border_bottom = line(c);
            } else if band {
                t.fill = Some("E7E6E6".into());
            }
        }
        ("Medium", _) => {
            if header {
                t.bold = true;
                t.fill = Some(c.into());
                t.color = Some("FFFFFF".into());
            } else {
                t.fill = Some(tint(c, if band { 0.6 } else { 0.8 }));
                t.border_bottom = line("FFFFFF");
            }
        }
        (_, 0) => {
            if header {
                t.bold = true;
                t.fill = Some("000000".into());
                t.color = Some("FFFFFF".into());
            } else {
                t.fill = Some(shade(c, if band { 0.5 } else { 0.25 }));
                t.color = Some("FFFFFF".into());
            }
        }
        _ => {
            if header {
                t.bold = true;
                t.fill = Some(shade(c, 0.5));
                t.color = Some("FFFFFF".into());
            } else {
                t.fill = Some(tint(c, if band { 0.6 } else { 0.8 }));
            }
        }
    }
    if edge && !header {
        t.bold = true;
    }
    t
}

impl Sheet {
    /// The look of every table cell inside `area`.
    pub fn table_cells(&self, area: Range) -> Vec<TableCell> {
        let mut out = Vec::new();
        for t in &self.dims.tables {
            let g = t.range;
            let first = t.data_first();
            let r_end = g.end.row.min(area.end.row);
            let c_end = g.end.col.min(area.end.col);
            for r in g.start.row.max(area.start.row)..=r_end {
                for c in g.start.col.max(area.start.col)..=c_end {
                    let header = t.header && r == g.start.row;
                    let totals = t.totals > 0 && r > t.data_last();
                    let band = (t.row_stripes && r >= first && (r - first) % 2 == 0) || (t.col_stripes && (c - g.start.col) % 2 == 0);
                    let edge = (t.first_col && c == g.start.col) || (t.last_col && c == g.end.col) || totals;
                    let mut cell = look(&t.style, header || totals, band && !header, edge, r == g.end.row);
                    if totals {
                        cell.border_top = Some(format!("double {}", parse_style(&t.style).2));
                    }
                    cell.row = r;
                    cell.col = c;
                    out.push(cell);
                }
            }
        }
        out
    }

    pub fn table_views(&self) -> Vec<TableView> {
        self.dims
            .tables
            .iter()
            .map(|t| TableView {
                id: t.id,
                name: t.name.clone(),
                range: [t.range.start.row, t.range.start.col, t.range.end.row, t.range.end.col],
                header: t.header,
                totals: t.totals,
                columns: t.columns.clone(),
                style: t.style.clone(),
                first_col: t.first_col,
                last_col: t.last_col,
                row_stripes: t.row_stripes,
                col_stripes: t.col_stripes,
                filter_button: t.filter.is_some(),
            })
            .collect()
    }

    /// Inserting or deleting rows and columns moves the tables; deleted columns leave them.
    pub(super) fn shift_tables(&mut self, s: &Shift) {
        let list = std::mem::take(&mut self.dims.tables);
        for mut t in list {
            let Some(range) = s.range(&t.range) else { continue };
            let h = t.range.start.row;
            let mut columns = vec![None; range.cols() as usize];
            for (i, name) in t.columns.iter().enumerate() {
                let at = (h, t.range.start.col + i as u32);
                let to = match s.cell(at) {
                    Moved::Same => Some(at.1),
                    Moved::To(k) => Some(k.1),
                    Moved::Gone => None,
                };
                if let Some(c) = to.filter(|c| *c >= range.start.col && *c <= range.end.col) {
                    columns[(c - range.start.col) as usize] = Some(name.clone());
                }
            }
            t.range = range;
            t.columns = unique_columns(columns.into_iter().map(|c| c.unwrap_or_default()).collect(), &self.locale_word());
            t.sync_filter();
            self.dims.tables.push(t);
        }
    }

    fn locale_word(&self) -> String {
        if self.locale.decimal == ',' { "Colonna".into() } else { "Column".into() }
    }

    fn header_texts(&self, g: &Range) -> Vec<String> {
        (g.start.col..=g.end.col).map(|c| self.view(g.start.row, c).display.trim().to_string()).collect()
    }
}

/// Column names made unique (case ignored): empty ones get "Column<n>", repeats a number.
pub fn unique_columns(names: Vec<String>, word: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (i, n) in names.into_iter().enumerate() {
        let base = if n.is_empty() { format!("{word}{}", i + 1) } else { n };
        let mut name = base.clone();
        let mut k = 2;
        while out.iter().any(|o| o.to_lowercase() == name.to_lowercase()) {
            name = format!("{base}{k}");
            k += 1;
        }
        out.push(name);
    }
    out
}

impl Workbook {
    /// Gives every sheet the directory of all tables; formulas are relinked and recalculated.
    pub fn refresh_tables(&mut self) {
        let entries = self
            .sheets
            .iter()
            .flat_map(|s| s.dims.tables.iter().map(move |t| DirEntry { name: t.name.clone(), sheet: s.name.clone(), range: t.range, header: t.header, totals: t.totals, columns: t.columns.clone() }))
            .collect();
        let dir: Tables = Arc::new(TableDir { entries });
        for s in &mut self.sheets {
            s.tables = dir.clone();
            s.relink();
        }
        self.recalc_all();
    }

    fn table_name_taken(&self, name: &str, except: Option<u32>) -> bool {
        self.sheets.iter().flat_map(|s| s.dims.tables.iter()).any(|t| Some(t.id) != except && t.name.eq_ignore_ascii_case(name)) || self.names.iter().any(|d| d.name.eq_ignore_ascii_case(name))
    }

    fn next_table_id(&self) -> u32 {
        self.sheets.iter().flat_map(|s| s.dims.tables.iter()).map(|t| t.id).max().unwrap_or(0) + 1
    }

    /// Where the table with this id is: (sheet index, table index).
    fn table_pos(&self, id: u32) -> Option<(usize, usize)> {
        self.sheets.iter().enumerate().find_map(|(i, s)| s.dims.tables.iter().position(|t| t.id == id).map(|j| (i, j)))
    }

    /// The table of the active sheet holding a cell.
    #[allow(dead_code)]
    pub fn table_at(&self, r: u32, c: u32) -> Option<&Table> {
        self.sheets[self.active].dims.tables.iter().find(|t| t.range.contains(r, c))
    }

    /// Makes a table of `g` on the active sheet (GRD-TBL-001). Without headers a header row
    /// is put above (in the row above when it is empty, otherwise cells are shifted down).
    /// Errors: "OVERLAP" (another table), "MERGE", "SMALL" (no data rows). Returns its name.
    pub fn create_table(&mut self, g: Range, header: bool, style: Option<String>) -> Result<String, String> {
        let a = self.active;
        {
            let s = &self.sheets[a];
            if s.dims.tables.iter().any(|t| super::merge::overlaps(&t.range, &g)) {
                return Err("OVERLAP".into());
            }
            if s.dims.merges.iter().any(|m| super::merge::overlaps(m, &g)) {
                return Err("MERGE".into());
            }
            if header && g.rows() < 2 {
                return Err("SMALL".into());
            }
        }
        let before_counts = self.push_counts();
        let mut g = g;
        if !header {
            let above_free = g.start.row > 0 && (g.start.col..=g.end.col).all(|c| self.sheets[a].view(g.start.row - 1, c).input.is_empty());
            if above_free {
                g = Range::new(CellRef::new(g.start.row - 1, g.start.col), g.end);
            } else {
                let band = Range::new(g.start, CellRef::new(g.start.row, g.end.col));
                self.sheets[a].restructure(super::structure::StructKind::ShiftDown, band)?;
                g = Range::new(g.start, CellRef::new(g.end.row + 1, g.end.col));
            }
        }
        let word = self.sheets[a].locale_word();
        let names = unique_columns(if header { self.sheets[a].header_texts(&g) } else { vec![String::new(); g.cols() as usize] }, &word);
        // Header cells hold the column names, as text
        let changes: Vec<(Key, String)> = names.iter().enumerate().map(|(i, n)| ((g.start.row, g.start.col + i as u32), format!("'{n}"))).filter(|(k, n)| self.sheets[a].view(k.0, k.1).display != n[1..]).collect();
        if !changes.is_empty() {
            self.sheets[a].set_many(changes, "table");
        }
        let base = if self.base_name.eq_ignore_ascii_case("Foglio") { "Tabella" } else { "Table" };
        let mut n = 1;
        let name = loop {
            let cand = format!("{base}{n}");
            if !self.table_name_taken(&cand, None) {
                break cand;
            }
            n += 1;
        };
        let id = self.next_table_id();
        let s = &mut self.sheets[a];
        let before = s.dims.clone();
        // The sheet's AutoFilter gives way to the table's
        if s.dims.filter.as_ref().is_some_and(|f| super::merge::overlaps(&f.range, &g)) {
            s.dims.filter = None;
        }
        let mut t = Table { id, name: name.clone(), range: g, header: true, totals: 0, columns: names, style: style.unwrap_or_else(|| DEFAULT_STYLE.into()), first_col: false, last_col: false, row_stripes: true, col_stripes: false, filter: None };
        t.set_filter_button(true);
        s.dims.tables.push(t);
        s.apply_filter();
        s.record_dims("table_create".into(), g, before);
        self.finish_edit(&before_counts);
        self.refresh_tables();
        Ok(name)
    }

    /// Changes name, style or options of a table. Errors: name rules, "NAME_TAKEN".
    pub fn set_table(&mut self, id: u32, p: TablePatch) -> Result<(), String> {
        let (i, j) = self.table_pos(id).ok_or("NO_TABLE")?;
        let mut rename = None;
        if let Some(n) = p.name.as_ref().map(|n| n.trim().to_string()) {
            if n != self.sheets[i].dims.tables[j].name {
                super::names::check(&n)?;
                if self.table_name_taken(&n, Some(id)) {
                    return Err("NAME_TAKEN".into());
                }
                rename = Some((self.sheets[i].dims.tables[j].name.clone(), n));
            }
        }
        let before_counts = self.push_counts();
        let s = &mut self.sheets[i];
        let before = s.dims.clone();
        let t = &mut s.dims.tables[j];
        if let Some((_, n)) = &rename {
            t.name = n.clone();
        }
        if let Some(v) = p.style {
            t.style = v;
        }
        if let Some(v) = p.first_col {
            t.first_col = v;
        }
        if let Some(v) = p.last_col {
            t.last_col = v;
        }
        if let Some(v) = p.row_stripes {
            t.row_stripes = v;
        }
        if let Some(v) = p.col_stripes {
            t.col_stripes = v;
        }
        if let Some(v) = p.filter_button {
            t.set_filter_button(v);
        }
        let range = t.range;
        s.apply_filter();
        s.record_dims("table_options".into(), range, before);
        if let Some((old, new)) = rename {
            // Formulas naming the table follow it
            self.rewrite_structured(&|t, spec| (t.eq_ignore_ascii_case(&old)).then(|| Expr::Structured(new.clone(), spec.clone())));
        }
        self.finish_edit(&before_counts);
        self.refresh_tables();
        Ok(())
    }

    /// Resize Table (GRD-TBL-005): same header row and first column. Errors: "BAD_RANGE",
    /// "OVERLAP".
    pub fn resize_table(&mut self, id: u32, g: Range) -> Result<(), String> {
        let (i, j) = self.table_pos(id).ok_or("NO_TABLE")?;
        let t = &self.sheets[i].dims.tables[j];
        if g.start.row != t.range.start.row || g.rows() < 2 || !super::merge::overlaps(&g, &t.range) {
            return Err("BAD_RANGE".into());
        }
        if self.sheets[i].dims.tables.iter().any(|o| o.id != id && super::merge::overlaps(&o.range, &g)) {
            return Err("OVERLAP".into());
        }
        let before_counts = self.push_counts();
        let s = &mut self.sheets[i];
        let word = s.locale_word();
        let texts = s.header_texts(&g);
        let names = unique_columns(texts, &word);
        let changes: Vec<(Key, String)> = names.iter().enumerate().map(|(k, n)| ((g.start.row, g.start.col + k as u32), format!("'{n}"))).filter(|(k, n)| s.view(k.0, k.1).display != n[1..]).collect();
        if !changes.is_empty() {
            s.set_many(changes, "table");
        }
        let before = s.dims.clone();
        let t = &mut s.dims.tables[j];
        t.range = g;
        t.columns = names;
        t.sync_filter();
        s.apply_filter();
        s.record_dims("table_resize".into(), g, before);
        self.finish_edit(&before_counts);
        self.refresh_tables();
        Ok(())
    }

    /// Convert to Range: the table goes, its look stays as cell formatting, and formulas
    /// naming it get ordinary references.
    pub fn convert_table(&mut self, id: u32) -> Result<(), String> {
        let (i, j) = self.table_pos(id).ok_or("NO_TABLE")?;
        let name = self.sheets[i].dims.tables[j].name.clone();
        let before_counts = self.push_counts();
        // Formulas first, while the table can still be resolved
        let dir = self.sheets[i].tables.clone();
        for s in &mut self.sheets {
            let sheet = s.name.clone();
            let keys: Vec<Key> = s.cells.iter().filter(|(_, c)| c.formula.as_ref().is_some_and(has_structured)).map(|(k, _)| *k).collect();
            let mut changes = Vec::new();
            for k in keys {
                let f = s.cells[&k].formula.clone().unwrap();
                let only = map_structured(&f, &|t, spec| {
                    let mine = t.eq_ignore_ascii_case(&name) || (t.is_empty() && s.dims.tables.iter().any(|x| x.id == id && x.range.contains(k.0, k.1)));
                    mine.then(|| dir.plain(&Expr::Structured(t.to_string(), spec.clone()), &sheet, Some(k)))
                });
                let only = match &only {
                    Expr::Name(n) if n.eq_ignore_ascii_case(&name) => dir.plain(&only, &sheet, Some(k)),
                    _ => only,
                };
                if only != f {
                    changes.push((k, only));
                }
            }
            if !changes.is_empty() {
                let keys: Vec<Key> = changes.iter().map(|c| c.0).collect();
                let before = s.capture(&keys);
                for (k, e) in changes {
                    let c = super::clipboard::with_formula(&s.cells[&k], e);
                    s.place(k, Some(c));
                }
                let at = CellRef::new(keys[0].0, keys[0].1);
                s.record("table_convert".into(), Range::new(at, at), before);
            }
        }
        // The look becomes the cells' own formatting
        let s = &mut self.sheets[i];
        let t = s.dims.tables[j].clone();
        let looks = s.table_cells(t.range);
        let keys: Vec<Key> = looks.iter().map(|l| (l.row, l.col)).collect();
        let before = s.capture(&keys);
        let dims_before = s.dims.clone();
        for l in looks {
            let k = (l.row, l.col);
            let mut st = s.styles.get(&k).cloned().unwrap_or_default();
            if st.fill.is_none() {
                st.fill = l.fill.clone();
            }
            if st.color.is_none() {
                st.color = l.color.clone();
            }
            st.bold |= l.bold;
            let edge = |b: &Option<String>| b.as_ref().and_then(|x| x.split_once(' ')).map(|(style, color)| super::style::Edge { style: style.into(), color: Some(color.into()) });
            if st.border_bottom.is_none() {
                st.border_bottom = edge(&l.border_bottom);
            }
            if st.border_top.is_none() {
                st.border_top = edge(&l.border_top);
            }
            if st != super::style::Style::default() {
                s.styles.insert(k, st);
            }
        }
        s.dims.tables.remove(j);
        s.apply_filter();
        s.record_edit("table_convert".into(), t.range, before, Some(dims_before), None);
        self.finish_edit(&before_counts);
        self.refresh_tables();
        Ok(())
    }

    /// Rewrites structured references in every formula (one undo entry per sheet).
    fn rewrite_structured(&mut self, f: &dyn Fn(&str, &Spec) -> Option<Expr>) {
        for s in &mut self.sheets {
            let keys: Vec<Key> = s.cells.iter().filter(|(_, c)| c.formula.as_ref().is_some_and(has_structured)).map(|(k, _)| *k).collect();
            let mut changes = Vec::new();
            for k in keys {
                let old = s.cells[&k].formula.clone().unwrap();
                let new = map_structured(&old, f);
                if new != old {
                    changes.push((k, new));
                }
            }
            if changes.is_empty() {
                continue;
            }
            let keys: Vec<Key> = changes.iter().map(|c| c.0).collect();
            let before = s.capture(&keys);
            for (k, e) in changes {
                let c = super::clipboard::with_formula(&s.cells[&k], e);
                s.place(k, Some(c));
            }
            let at = CellRef::new(keys[0].0, keys[0].1);
            s.record("table".into(), Range::new(at, at), before);
        }
    }

    /// After typing in (r, c) of the active sheet: a header cell renames its column (and
    /// the formulas naming it); right below or right of a table, the table grows to take
    /// the cell in (GRD-TBL-001). Returns whether a table changed.
    pub fn table_after_typing(&mut self, r: u32, c: u32) -> bool {
        let a = self.active;
        let word = self.sheets[a].locale_word();
        let s = &self.sheets[a];
        // A header cell
        if let Some(j) = s.dims.tables.iter().position(|t| t.header && t.range.start.row == r && c >= t.range.start.col && c <= t.range.end.col) {
            let t = &s.dims.tables[j];
            let names = unique_columns(s.header_texts(&t.range), &word);
            if names == t.columns {
                return false;
            }
            let (table, old_names) = (t.name.clone(), t.columns.clone());
            let s = &mut self.sheets[a];
            let before = s.dims.clone();
            s.dims.tables[j].columns = names.clone();
            let range = s.dims.tables[j].range;
            s.record_dims("table_header".into(), range, before);
            // A header left empty or repeated gets its generated name written back
            let i = (c - range.start.col) as usize;
            if s.view(r, c).display.trim() != names[i] {
                s.set_many(vec![((r, c), format!("'{}", names[i]))], "table");
            }
            let renames: Vec<(String, String)> = old_names.into_iter().zip(names).filter(|(o, n)| o != n).collect();
            self.rewrite_structured(&|t, spec| {
                let same = t.is_empty() || t.eq_ignore_ascii_case(&table);
                if !same {
                    return None;
                }
                let fix = |c: &Option<String>| c.as_ref().map(|c| renames.iter().find(|(o, _)| o.eq_ignore_ascii_case(c)).map(|(_, n)| n.clone()).unwrap_or_else(|| c.clone()));
                let new = Spec { items: spec.items, c1: fix(&spec.c1), c2: fix(&spec.c2) };
                (new != *spec).then(|| Expr::Structured(t.to_string(), new))
            });
            self.refresh_tables();
            return true;
        }
        if s.view(r, c).input.is_empty() {
            return false;
        }
        // Right below (data) or right of (header or data) a table
        let grow = s.dims.tables.iter().position(|t| {
            let g = t.range;
            (t.totals == 0 && r == g.end.row + 1 && c >= g.start.col && c <= g.end.col) || (c == g.end.col + 1 && r >= g.start.row && r <= g.end.row)
        });
        let Some(j) = grow else { return false };
        let s = &mut self.sheets[a];
        let t = s.dims.tables[j].clone();
        if s.dims.tables.iter().any(|o| o.id != t.id && (o.range.contains(r, c) || super::merge::overlaps(&o.range, &Range::new(CellRef::new(t.range.start.row, t.range.start.col), CellRef::new(r.max(t.range.end.row), c.max(t.range.end.col)))))) {
            return false;
        }
        let before = s.dims.clone();
        let mut nt = t.clone();
        if r == t.range.end.row + 1 {
            nt.range = Range::new(t.range.start, CellRef::new(r, t.range.end.col));
            // Number formats of the row above follow
            for col in t.range.start.col..=t.range.end.col {
                if let Some(f) = s.formats.get(&(r - 1, col)).cloned() {
                    s.formats.entry((r, col)).or_insert(f);
                }
            }
        } else {
            nt.range = Range::new(t.range.start, CellRef::new(t.range.end.row, c));
            let mut cols = nt.columns.clone();
            cols.push(String::new());
            nt.columns = unique_columns(cols, &word);
        }
        nt.sync_filter();
        let range = nt.range;
        let new_header = (nt.columns.len() > t.columns.len()).then(|| nt.columns.last().cloned()).flatten();
        s.dims.tables[j] = nt;
        s.record_dims("table_grow".into(), range, before);
        if let Some(h) = new_header {
            if t.header && s.view(t.range.start.row, c).input.is_empty() {
                s.set_many(vec![((t.range.start.row, c), format!("'{h}"))], "table");
            }
        }
        self.refresh_tables();
        true
    }

    /// The look of the table cells the grid shows.
    pub fn table_cells_view(&self, area: Range) -> Vec<TableCell> {
        self.sheets[self.active].table_cells(area)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::locale::Locale;

    fn r(a: &str, b: &str) -> Range {
        Range::new(CellRef::parse(a).unwrap(), CellRef::parse(b).unwrap())
    }

    fn book() -> Workbook {
        let mut b = Workbook::new("Foglio", Locale::from_code("en"));
        b.edit(|s| {
            for (i, row) in [["Item", "Qty", "Price"], ["Pen", "2", "1.5"], ["Ink", "3", "4"], ["Pad", "1", "2"]].iter().enumerate() {
                for (j, v) in row.iter().enumerate() {
                    s.set(i as u32, j as u32, v).unwrap();
                }
            }
        });
        b
    }

    fn shown(b: &Workbook, a: &str) -> String {
        let c = CellRef::parse(a).unwrap();
        b.sheets[b.active].view(c.row, c.col).display
    }

    #[test]
    fn parse_and_print_structured_references() {
        for (text, back) in [
            ("SUM(Table1[Qty])", "SUM(Table1[Qty])"),
            ("[@Qty]*[@Price]", "[@Qty]*[@Price]"),
            ("Table1[[#This Row],[Qty]]", "Table1[@Qty]"),
            ("SUM(Table1[[#Headers],[Qty]:[Price]])", "SUM(Table1[[#Headers],[Qty]:[Price]])"),
            ("COUNTA(Table1[#All])", "COUNTA(Table1[#All])"),
            ("Table1[[Unit Price]]", "Table1[Unit Price]"),
            ("[@[Unit Price]]", "[@[Unit Price]]"),
            ("SUM(Table1[[Qty]:[Price]])", "SUM(Table1[[Qty]:[Price]])"),
        ] {
            let e = parser::parse(text).unwrap();
            assert_eq!(parser::to_text(&e), back, "{text}");
        }
        assert_eq!(parser::to_file_text(&parser::parse("[@Qty]").unwrap()), "[[#This Row],[Qty]]");
    }

    #[test]
    fn create_table_formulas_grow_rename_convert() {
        let mut b = book();
        let name = b.create_table(r("A1", "A1"), true, None).unwrap_err();
        assert_eq!(name, "SMALL", "a single cell has no data rows");
        let name = b.create_table(r("A1", "C4"), true, None).unwrap();
        assert_eq!(name, "Tabella1");
        b.edit(|s| {
            s.set(0, 4, "=SUM(Tabella1[Qty])").unwrap();
            s.set(1, 3, "=Tabella1[@Qty]*Tabella1[@Price]").unwrap();
            s.set(5, 4, "=COUNTA(Tabella1[#All])").unwrap();
            s.set(6, 4, "=SUM(Tabella1)").unwrap();
        });
        assert_eq!(shown(&b, "E1"), "6");
        assert_eq!(shown(&b, "D2"), "3");
        assert_eq!(shown(&b, "E6"), "12");
        // Typing right below grows the table; the formula follows
        b.edit(|s| s.set(4, 1, "10").unwrap());
        assert!(b.table_after_typing(4, 1));
        assert_eq!(b.table_at(4, 1).unwrap().range, r("A1", "C5"));
        assert_eq!(shown(&b, "E1"), "16");
        // Renaming a header renames the references
        b.edit(|s| s.set(0, 1, "Quantity").unwrap());
        assert!(b.table_after_typing(0, 1));
        assert_eq!(b.sheets[0].view(0, 4).input, "=SUM(Tabella1[Quantity])");
        assert_eq!(b.sheets[0].view(1, 3).input, "=Tabella1[@Quantity]*Tabella1[@Price]");
        // Renaming the table
        let id = b.table_at(0, 0).unwrap().id;
        b.set_table(id, TablePatch { name: Some("Ordini".into()), ..Default::default() }).unwrap();
        assert_eq!(b.sheets[0].view(0, 4).input, "=SUM(Ordini[Quantity])");
        assert_eq!(shown(&b, "E1"), "16");
        assert_eq!(b.set_table(id, TablePatch { name: Some("A1".into()), ..Default::default() }), Err("NAME_REF".into()));
        // Convert to range: ordinary references, look kept
        b.convert_table(id).unwrap();
        assert!(b.table_at(0, 0).is_none());
        assert_eq!(b.sheets[0].view(0, 4).input, "=SUM(B2:B5)");
        assert_eq!(b.sheets[0].view(1, 3).input, "=B2*C2");
        assert_eq!(shown(&b, "E1"), "16");
        assert!(b.sheets[0].styles.get(&(0, 0)).is_some_and(|s| s.bold), "the header look stays");
        b.undo(false);
        assert!(b.table_at(0, 0).is_some(), "one undo brings the table back");
    }

    #[test]
    fn tables_without_headers_and_filters() {
        let mut b2 = Workbook::new("Sheet", Locale::from_code("en"));
        b2.edit(|s| {
            s.set(1, 0, "3").unwrap();
            s.set(2, 0, "1").unwrap();
        });
        let n = b2.create_table(r("A2", "A3"), false, None).unwrap();
        assert_eq!(n, "Table1");
        let t = b2.table_at(0, 0).unwrap();
        assert_eq!(t.range, r("A1", "A3"), "the empty row above became the header");
        assert_eq!(t.columns, ["Column1"]);
        assert_eq!(shown(&b2, "A1"), "Column1");
        // The table's own filter
        b2.edit(|s| s.set_filter_column(0, 0, Some(crate::engine::data::Criteria::Average { above: true })).unwrap());
        assert!(b2.sheets[0].dims.rows.get(&2).is_some_and(|d| d.filtered));
        let (g, header) = b2.sheets[0].sort_target(r("A2", "A2"), (1, 0), crate::engine::data::SortScope::Auto).unwrap();
        assert_eq!((g, header), (r("A1", "A3"), true));
    }
}
