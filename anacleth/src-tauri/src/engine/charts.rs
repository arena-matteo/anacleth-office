//! Charts on a sheet (GRD-CHT-001/002/005/006/007/018/023/024).
//!
//! A chart floats over the cells, anchored to two cells plus offsets (it moves and resizes
//! with them). Its series point at ranges with formulas such as `Foglio1!$B$2:$B$13`, so
//! charts redraw when cells change and follow inserted rows and renamed sheets. Charts live
//! with the sheet's layout (`Dims`): adding, moving or restyling one is undone like a change
//! of row heights. A chart read from a file keeps its original XML (`raw`) and is written
//! back unchanged until its content is edited (GRD-CHT-024).

use super::address::{CellRef, Range};
use super::parser::{self, Expr};
use super::sheet::Sheet;
use super::structure::{Moved, Shift};
use super::value::Value;
use super::workbook::Workbook;
use serde::{Deserialize, Serialize};

/// Where a chart sits: top-left and bottom-right cells, plus offsets inside them in pixels.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Anchor {
    pub c1: u32,
    pub dx1: f64,
    pub r1: u32,
    pub dy1: f64,
    pub c2: u32,
    pub dx2: f64,
    pub r2: u32,
    pub dy2: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Series {
    /// The name as written in the file or typed (shown when there is no reference)
    pub name: String,
    /// Formulas (invariant, sheet-qualified, without "=")
    pub name_ref: Option<String>,
    pub cat_ref: Option<String>,
    pub val_ref: String,
    /// Values stored in the file, for charts whose references cannot be read
    #[serde(default)]
    pub cat_cache: Vec<String>,
    #[serde(default)]
    pub val_cache: Vec<Option<f64>>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Chart {
    pub id: u32,
    pub anchor: Anchor,
    /// column, bar, line, pie, doughnut, or the file's own name of a type not drawn yet
    pub kind: String,
    /// clustered, stacked, percentStacked (standard for lines)
    pub grouping: String,
    pub markers: bool,
    pub series: Vec<Series>,
    /// None = no title; Some("") = automatic (the series name with one series)
    pub title: Option<String>,
    /// r, l, t, b; None = no legend
    pub legend: Option<String>,
    pub labels: bool,
    pub gridlines: bool,
    pub x_title: Option<String>,
    pub y_title: Option<String>,
    /// Colour set: "anacleth", "blue", "green", "orange", "gray"
    pub colors: String,
    /// Where the series came from, for Switch Row/Column and Change Data
    pub source: Option<String>,
    pub by_cols: bool,
    /// The chart part as read from the file, written back while the chart is not edited
    #[serde(skip)]
    pub raw: Option<String>,
}

/// What the interface draws.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ChartView {
    #[serde(flatten)]
    pub chart: Chart,
    /// Category labels and, per series, its name and values (None = gap)
    pub categories: Vec<String>,
    pub names: Vec<String>,
    pub values: Vec<Vec<Option<f64>>>,
    /// The number format of the first value cell, for axis and labels
    pub format: String,
}

/// What the Chart Design tab changes (missing = unchanged).
#[derive(Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChartPatch {
    pub kind: Option<String>,
    pub grouping: Option<String>,
    pub markers: Option<bool>,
    /// Some(None) removes the title
    #[serde(default, deserialize_with = "double_option")]
    pub title: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    pub legend: Option<Option<String>>,
    pub labels: Option<bool>,
    pub gridlines: Option<bool>,
    #[serde(default, deserialize_with = "double_option")]
    pub x_title: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    pub y_title: Option<Option<String>>,
    pub colors: Option<String>,
    pub anchor: Option<Anchor>,
    pub switch_rows: Option<bool>,
}

/// A field that may be missing (unchanged), null (removed) or set.
fn double_option<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Option<String>>, D::Error> {
    Option::<String>::deserialize(d).map(Some)
}

/// The kinds the Insert › Charts gallery offers.
pub fn valid_kind(kind: &str, grouping: &str) -> bool {
    match kind {
        "column" | "bar" => matches!(grouping, "clustered" | "stacked" | "percentStacked"),
        "line" => matches!(grouping, "standard" | "stacked" | "percentStacked"),
        "pie" | "doughnut" => true,
        _ => false,
    }
}

fn qualified(sheet: &str, g: &Range) -> String {
    let abs = |c: CellRef| CellRef { row_abs: true, col_abs: true, ..c }.to_a1();
    let q = parser::quote_sheet(sheet);
    if g.rows() * g.cols() == 1 { format!("{q}!{}", abs(g.start)) } else { format!("{q}!{}:{}", abs(g.start), abs(g.end)) }
}

impl Sheet {
    fn is_text_at(&self, r: u32, c: u32) -> bool {
        matches!(self.cells.get(&(r, c)).map(|x| &x.value), Some(Value::Text(t)) if !t.is_empty())
    }

    /// Series of a block of data (GRD-CHT-001): a text first row gives the series names, a
    /// text first column the category labels; the longer side runs along the categories.
    pub fn infer_series(&self, g: Range, by_cols: Option<bool>) -> (Vec<Series>, bool) {
        let first_row_text = (g.start.col..=g.end.col).filter(|&c| c != g.start.col || g.cols() == 1).any(|c| self.is_text_at(g.start.row, c));
        let first_col_text = (g.start.row + 1..=g.end.row).any(|r| self.is_text_at(r, g.start.col)) || (g.rows() == 1 && self.is_text_at(g.start.row, g.start.col));
        let top_left_free = self.cells.get(&(g.start.row, g.start.col)).is_none_or(|c| matches!(c.value, Value::Text(_) | Value::Empty));
        let header = first_row_text && g.rows() > 1;
        let labels = first_col_text && g.cols() > 1 && (top_left_free || !header);
        let r0 = g.start.row + u32::from(header);
        let c0 = g.start.col + u32::from(labels);
        let rows = g.end.row.saturating_sub(r0) + 1;
        let cols = g.end.col.saturating_sub(c0) + 1;
        let by_cols = by_cols.unwrap_or(rows >= cols);
        let mut out = Vec::new();
        let rect = |r1: u32, c1: u32, r2: u32, c2: u32| qualified(&self.name, &Range::new(CellRef::new(r1, c1), CellRef::new(r2, c2)));
        if r0 > g.end.row || c0 > g.end.col {
            return (out, by_cols);
        }
        if by_cols {
            for c in c0..=g.end.col {
                out.push(Series {
                    name: if header { self.view(g.start.row, c).display } else { String::new() },
                    name_ref: header.then(|| rect(g.start.row, c, g.start.row, c)),
                    cat_ref: labels.then(|| rect(r0, g.start.col, g.end.row, g.start.col)),
                    val_ref: rect(r0, c, g.end.row, c),
                    ..Default::default()
                });
            }
        } else {
            for r in r0..=g.end.row {
                out.push(Series {
                    name: if labels { self.view(r, g.start.col).display } else { String::new() },
                    name_ref: labels.then(|| rect(r, g.start.col, r, g.start.col)),
                    cat_ref: header.then(|| rect(g.start.row, c0, g.start.row, g.end.col)),
                    val_ref: rect(r, c0, r, g.end.col),
                    ..Default::default()
                });
            }
        }
        (out, by_cols)
    }

    /// Inserting or deleting rows and columns moves the charts and their references.
    pub(super) fn shift_charts(&mut self, s: &Shift, own: &str) {
        let fix = |f: &str| -> String {
            match parser::parse(f) {
                Ok(e) => parser::to_text(&s.formula(&e, own)),
                Err(_) => f.to_string(),
            }
        };
        for ch in &mut self.dims.charts {
            let a = &mut ch.anchor;
            if let Moved::To((r, c)) = s.cell((a.r1, a.c1)) {
                let (dr, dc) = (r as i64 - a.r1 as i64, c as i64 - a.c1 as i64);
                a.r1 = r;
                a.c1 = c;
                if s.band.is_none() || matches!(s.cell((a.r2, a.c2)), Moved::To(_)) {
                    a.r2 = (a.r2 as i64 + dr).max(r as i64) as u32;
                    a.c2 = (a.c2 as i64 + dc).max(c as i64) as u32;
                }
            } else if let Moved::To((r, c)) = s.cell((a.r2, a.c2)) {
                a.r2 = r;
                a.c2 = c;
            }
            for se in &mut ch.series {
                se.val_ref = fix(&se.val_ref);
                se.cat_ref = se.cat_ref.as_deref().map(fix);
                se.name_ref = se.name_ref.as_deref().map(fix);
            }
            if let Some(src) = ch.source.as_deref().map(fix) {
                ch.source = Some(src);
            }
            ch.raw = None;
        }
    }
}

impl Workbook {
    fn next_chart_id(&self) -> u32 {
        self.sheets.iter().flat_map(|s| s.dims.charts.iter()).map(|c| c.id).max().unwrap_or(0) + 1
    }

    fn chart_pos(&self, id: u32) -> Option<usize> {
        self.sheets[self.active].dims.charts.iter().position(|c| c.id == id)
    }

    /// Insert › Chart (GRD-CHT-001): the selection (or the block around a single cell) as a
    /// chart of `kind`, placed beside the data. Returns its id.
    pub fn insert_chart(&mut self, sel: Range, kind: &str, grouping: &str, markers: bool) -> Result<u32, String> {
        if !valid_kind(kind, grouping) {
            return Err("BAD_KIND".into());
        }
        let a = self.active;
        let s = &self.sheets[a];
        let g = if sel.rows() * sel.cols() == 1 { s.current_region(sel) } else { sel };
        let (series, by_cols) = if g.cells().any(|(r, c)| !s.view(r, c).input.is_empty()) { s.infer_series(g, None) } else { (Vec::new(), true) };
        let id = self.next_chart_id();
        let c1 = g.end.col + 2;
        let chart = Chart {
            id,
            anchor: Anchor { c1, dx1: 0.0, r1: g.start.row, dy1: 0.0, c2: c1 + 7, dx2: 0.0, r2: g.start.row + 15, dy2: 0.0 },
            kind: kind.into(),
            grouping: grouping.into(),
            markers,
            title: Some(String::new()),
            legend: Some(if matches!(kind, "pie" | "doughnut") { "r" } else { "b" }.into()),
            labels: false,
            gridlines: !matches!(kind, "pie" | "doughnut"),
            x_title: None,
            y_title: None,
            colors: "anacleth".into(),
            source: Some(qualified(&s.name, &g)),
            by_cols,
            series,
            raw: None,
        };
        let s = &mut self.sheets[a];
        let before = s.dims.clone();
        s.dims.charts.push(chart);
        s.record_dims("chart_insert".into(), g, before);
        Ok(id)
    }

    /// Chart Design changes and moves (GRD-CHT-018/023).
    pub fn set_chart(&mut self, id: u32, p: ChartPatch) -> Result<(), String> {
        let j = self.chart_pos(id).ok_or("NO_CHART")?;
        let switch = p.switch_rows.unwrap_or(false);
        let source = self.sheets[self.active].dims.charts[j].source.clone();
        let rebuilt = if switch {
            let by = !self.sheets[self.active].dims.charts[j].by_cols;
            let g = source.as_deref().and_then(|f| self.range_of_ref(f)).ok_or("NO_SOURCE")?;
            Some((self.sheets[g.0].infer_series(g.1, Some(by)).0, by))
        } else {
            None
        };
        if let (Some(k), Some(gr)) = (&p.kind, &p.grouping) {
            if !valid_kind(k, gr) {
                return Err("BAD_KIND".into());
            }
        }
        let s = &mut self.sheets[self.active];
        let before = s.dims.clone();
        let c = &mut s.dims.charts[j];
        let content = p.kind.is_some() || p.grouping.is_some() || p.markers.is_some() || p.title.is_some() || p.legend.is_some() || p.labels.is_some() || p.gridlines.is_some() || p.x_title.is_some() || p.y_title.is_some() || p.colors.is_some() || switch;
        if let Some(v) = p.kind {
            c.kind = v;
        }
        if let Some(v) = p.grouping {
            c.grouping = v;
        }
        if let Some(v) = p.markers {
            c.markers = v;
        }
        if let Some(v) = p.title {
            c.title = v;
        }
        if let Some(v) = p.legend {
            c.legend = v;
        }
        if let Some(v) = p.labels {
            c.labels = v;
        }
        if let Some(v) = p.gridlines {
            c.gridlines = v;
        }
        if let Some(v) = p.x_title {
            c.x_title = v;
        }
        if let Some(v) = p.y_title {
            c.y_title = v;
        }
        if let Some(v) = p.colors {
            c.colors = v;
        }
        if let Some(v) = p.anchor {
            c.anchor = v;
        }
        if let Some((series, by)) = rebuilt {
            c.series = series;
            c.by_cols = by;
        }
        if content {
            c.raw = None;
        }
        let at = Range::new(CellRef::new(c.anchor.r1, c.anchor.c1), CellRef::new(c.anchor.r1, c.anchor.c1));
        s.record_dims("chart".into(), at, before);
        Ok(())
    }

    /// Change Data: the chart's series made again from another range (text, in the locale or
    /// not, with or without "=" and sheet). Error "REF".
    pub fn set_chart_source(&mut self, id: u32, text: &str) -> Result<(), String> {
        let j = self.chart_pos(id).ok_or("NO_CHART")?;
        let t = text.trim().trim_start_matches('=');
        let f = if t.contains('!') { t.to_string() } else { format!("{}!{t}", parser::quote_sheet(&self.sheets[self.active].name)) };
        let (i, g) = self.range_of_ref(&f).ok_or("REF")?;
        let (series, by) = self.sheets[i].infer_series(g, None);
        let src = qualified(&self.sheets[i].name, &g);
        let s = &mut self.sheets[self.active];
        let before = s.dims.clone();
        let c = &mut s.dims.charts[j];
        c.series = series;
        c.by_cols = by;
        c.source = Some(src);
        c.raw = None;
        s.record_dims("chart_data".into(), g, before);
        Ok(())
    }

    pub fn delete_chart(&mut self, id: u32) -> Result<(), String> {
        let j = self.chart_pos(id).ok_or("NO_CHART")?;
        let s = &mut self.sheets[self.active];
        let before = s.dims.clone();
        let c = s.dims.charts.remove(j);
        s.record_dims("chart_delete".into(), Range::new(CellRef::new(c.anchor.r1, c.anchor.c1), CellRef::new(c.anchor.r1, c.anchor.c1)), before);
        Ok(())
    }

    /// Copy and paste of a chart: a twin a little lower and to the right. Returns its id.
    pub fn duplicate_chart(&mut self, id: u32) -> Result<u32, String> {
        let j = self.chart_pos(id).ok_or("NO_CHART")?;
        let nid = self.next_chart_id();
        let s = &mut self.sheets[self.active];
        let before = s.dims.clone();
        let mut c = s.dims.charts[j].clone();
        c.id = nid;
        for (r, d) in [(&mut c.anchor.r1, 2), (&mut c.anchor.r2, 2)] {
            *r += d;
        }
        c.anchor.c1 += 1;
        c.anchor.c2 += 1;
        let at = Range::new(CellRef::new(c.anchor.r1, c.anchor.c1), CellRef::new(c.anchor.r1, c.anchor.c1));
        s.dims.charts.push(c);
        s.record_dims("chart_insert".into(), at, before);
        Ok(nid)
    }

    /// The sheet (index) and range of a reference like `Foglio1!$A$1:$B$4`.
    fn range_of_ref(&self, f: &str) -> Option<(usize, Range)> {
        match parser::parse(f).ok()? {
            Expr::OnSheet(n, inner) => {
                let i = self.sheets.iter().position(|s| parser::same_sheet(&s.name, &n))?;
                match *inner {
                    Expr::Ref(r) => Some((i, Range::new(r, r))),
                    Expr::Range(g) => Some((i, g)),
                    _ => None,
                }
            }
            Expr::Ref(r) => Some((self.active, Range::new(r, r))),
            Expr::Range(g) => Some((self.active, g)),
            _ => None,
        }
    }

    /// Values of a series reference: visible cells only (hidden and filtered rows and
    /// columns are not plotted), as numbers (None = gap) and as shown text.
    fn series_cells(&self, f: &str) -> Option<(Vec<Option<f64>>, Vec<String>, String)> {
        let (i, g) = self.range_of_ref(f)?;
        let s = &self.sheets[i];
        let hidden_r = |r: u32| s.dims.rows.get(&r).is_some_and(|d| d.hidden || d.filtered);
        let hidden_c = |c: u32| s.dims.cols.get(&c).is_some_and(|d| d.hidden);
        let mut nums = Vec::new();
        let mut texts = Vec::new();
        for (r, c) in g.cells() {
            if hidden_r(r) || hidden_c(c) {
                continue;
            }
            let v = s.cells.get(&(r, c)).map(|x| x.value.clone()).unwrap_or(Value::Empty);
            nums.push(match v {
                Value::Number(n) => Some(n),
                _ => None,
            });
            texts.push(s.view(r, c).display);
        }
        Some((nums, texts, s.format_of(g.start.row, g.start.col).to_string()))
    }

    /// The charts of every sheet with the values of their references stored in the series
    /// (what a file keeps for programs that do not recalculate).
    pub fn chart_caches(&self) -> Vec<Vec<Chart>> {
        self.sheets
            .iter()
            .map(|s| {
                s.dims
                    .charts
                    .iter()
                    .map(|c| {
                        let mut c = c.clone();
                        for se in &mut c.series {
                            if let Some((v, _, _)) = self.series_cells(&se.val_ref) {
                                se.val_cache = v;
                            }
                            if let Some((_, t, _)) = se.cat_ref.as_deref().and_then(|f| self.series_cells(f)) {
                                se.cat_cache = t;
                            }
                            if let Some(n) = se.name_ref.as_deref().and_then(|f| self.series_cells(f)).and_then(|x| x.1.into_iter().next()) {
                                se.name = n;
                            }
                        }
                        c
                    })
                    .collect()
            })
            .collect()
    }

    /// The charts of the active sheet with their data, for drawing.
    pub fn chart_views(&self) -> Vec<ChartView> {
        self.sheets[self.active]
            .dims
            .charts
            .iter()
            .map(|c| {
                let mut values = Vec::new();
                let mut names = Vec::new();
                let mut categories: Vec<String> = Vec::new();
                let mut format = String::new();
                for (k, se) in c.series.iter().enumerate() {
                    let (v, _, fmt) = self.series_cells(&se.val_ref).unwrap_or((se.val_cache.clone(), Vec::new(), String::new()));
                    if k == 0 {
                        format = fmt;
                        categories = match se.cat_ref.as_deref().and_then(|f| self.series_cells(f)) {
                            Some((_, t, _)) => t,
                            None if !se.cat_cache.is_empty() => se.cat_cache.clone(),
                            None => (1..=v.len()).map(|i| i.to_string()).collect(),
                        };
                    }
                    values.push(v);
                    let name = se.name_ref.as_deref().and_then(|f| self.series_cells(f)).and_then(|x| x.1.into_iter().next()).filter(|n| !n.is_empty());
                    names.push(name.unwrap_or_else(|| if se.name.is_empty() { format!("Serie{}", k + 1) } else { se.name.clone() }));
                }
                ChartView { chart: c.clone(), categories, names, values, format }
            })
            .collect()
    }

    /// Rewrites the series references of every chart (sheet renamed or deleted, cells moved
    /// on another sheet).
    pub(super) fn map_chart_refs(&mut self, skip: Option<usize>, f: &dyn Fn(Option<&str>, &Expr) -> Option<Expr>) {
        let fix = |t: &str| -> String {
            match parser::parse(t) {
                Ok(e) => {
                    let n = parser::map_refs(&e, f);
                    if n != e { parser::to_text(&n) } else { t.to_string() }
                }
                Err(_) => t.to_string(),
            }
        };
        for (i, s) in self.sheets.iter_mut().enumerate() {
            if Some(i) == skip {
                continue;
            }
            for c in &mut s.dims.charts {
                let before = c.series.clone();
                for se in &mut c.series {
                    se.val_ref = fix(&se.val_ref);
                    se.cat_ref = se.cat_ref.as_deref().map(fix);
                    se.name_ref = se.name_ref.as_deref().map(fix);
                }
                c.source = c.source.as_deref().map(fix);
                if c.series != before {
                    c.raw = None;
                }
            }
        }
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
            for (i, row) in [["", "Nord", "Sud"], ["Gen", "10", "5"], ["Feb", "12", "7"], ["Mar", "9", "8"]].iter().enumerate() {
                for (j, v) in row.iter().enumerate() {
                    if !v.is_empty() {
                        s.set(i as u32, j as u32, v).unwrap();
                    }
                }
            }
        });
        b
    }

    #[test]
    fn insert_infers_series_and_follows_edits() {
        let mut b = book();
        let id = b.insert_chart(r("B2", "B2"), "column", "clustered", false).unwrap();
        let v = &b.chart_views()[0];
        assert_eq!(v.names, ["Nord", "Sud"]);
        assert_eq!(v.categories, ["Gen", "Feb", "Mar"]);
        assert_eq!(v.values[0], [Some(10.0), Some(12.0), Some(9.0)]);
        assert_eq!(v.chart.series[0].val_ref, "Foglio1!$B$2:$B$4");
        assert_eq!(v.chart.anchor.c1, 4, "placed beside the data");
        // Values follow the cells; hidden rows are left out
        b.edit(|s| s.set(1, 1, "20").unwrap());
        assert_eq!(b.chart_views()[0].values[0][0], Some(20.0));
        b.edit(|s| s.set_hidden(r("A3", "A3"), false, true));
        assert_eq!(b.chart_views()[0].values[0], [Some(20.0), Some(9.0)]);
        b.undo(false);
        // Switch row/column
        b.set_chart(id, ChartPatch { switch_rows: Some(true), ..Default::default() }).unwrap();
        let v = &b.chart_views()[0];
        assert_eq!(v.names, ["Gen", "Feb", "Mar"]);
        assert_eq!(v.categories, ["Nord", "Sud"]);
        // Inserting a row above moves the chart and its references
        b.restructure(crate::engine::structure::StructKind::InsertRows, r("A1", "A1")).unwrap();
        let c = &b.sheets[0].dims.charts[0];
        assert_eq!(c.anchor.r1, 1);
        assert_eq!(c.series[0].val_ref, "Foglio1!$B$3:$C$3");
        // Renaming the sheet rewrites them
        let sid = b.sheets[0].id;
        b.rename_sheet(sid, "Dati").unwrap();
        assert_eq!(b.sheets[0].dims.charts[0].series[0].val_ref, "Dati!$B$3:$C$3");
        // Options, duplicate, delete, undo
        b.set_chart(id, ChartPatch { title: Some(Some("Vendite".into())), legend: Some(None), ..Default::default() }).unwrap();
        assert_eq!(b.sheets[0].dims.charts[0].title.as_deref(), Some("Vendite"));
        assert_eq!(b.sheets[0].dims.charts[0].legend, None);
        let twin = b.duplicate_chart(id).unwrap();
        assert_eq!(b.sheets[0].dims.charts.len(), 2);
        b.delete_chart(twin).unwrap();
        b.delete_chart(id).unwrap();
        assert!(b.sheets[0].dims.charts.is_empty());
        b.undo(false);
        assert_eq!(b.sheets[0].dims.charts.len(), 1);
    }

    #[test]
    fn rows_as_series_when_wider() {
        let mut b = Workbook::new("Sheet", Locale::from_code("en"));
        b.edit(|s| {
            for (j, v) in ["Q1", "Q2", "Q3", "Q4"].iter().enumerate() {
                s.set(0, j as u32 + 1, v).unwrap();
            }
            s.set(1, 0, "Rome").unwrap();
            for j in 1..=4 {
                s.set(1, j, &(j * 10).to_string()).unwrap();
            }
        });
        b.insert_chart(r("A1", "E2"), "line", "standard", true).unwrap();
        let v = &b.chart_views()[0];
        assert_eq!(v.names, ["Rome"]);
        assert_eq!(v.categories, ["Q1", "Q2", "Q3", "Q4"]);
        assert_eq!(v.values[0].len(), 4);
        assert!(b.insert_chart(r("A1", "E2"), "line", "clustered", false).is_err());
    }
}
