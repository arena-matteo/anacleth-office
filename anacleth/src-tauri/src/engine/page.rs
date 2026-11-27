//! Page setup of a sheet (GRD-PGS-001/003/004/005/008), print areas (GRD-PGS-002) and the
//! document properties (GRD-IO-016). The pages themselves are laid out by the interface,
//! which draws exactly what is printed and exported to PDF.

use super::address::{CellRef, Range};
use super::names::DefinedName;
use super::parser;
use super::workbook::Workbook;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct PageSetup {
    pub landscape: bool,
    /// Paper code as files store it (9 = A4, 1 = Letter…)
    pub paper: u32,
    /// Margins in inches, as files store them
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
    pub header_margin: f64,
    pub footer_margin: f64,
    pub center_h: bool,
    pub center_v: bool,
    /// First page number (None = automatic)
    pub first_page: Option<u32>,
    /// Adjust to this percent (10–400) unless `fit` is on
    pub scale: u32,
    /// Fit to (width, height) pages; 0 = automatic in that direction
    pub fit: Option<(u32, u32)>,
    /// Header and footer with section and field codes (&L &C &R, &P &N &D &T &F &A)
    pub header: String,
    pub footer: String,
    pub gridlines: bool,
    pub headings: bool,
    /// Down then over (false) or over then down
    pub over_then_down: bool,
}

impl Default for PageSetup {
    fn default() -> Self {
        // The reference's "Normal" margins
        PageSetup {
            landscape: false,
            paper: 9,
            left: 0.7,
            right: 0.7,
            top: 0.75,
            bottom: 0.75,
            header_margin: 0.3,
            footer_margin: 0.3,
            center_h: false,
            center_v: false,
            first_page: None,
            scale: 100,
            fit: None,
            header: String::new(),
            footer: String::new(),
            gridlines: false,
            headings: false,
            over_then_down: false,
        }
    }
}

/// Core properties of the document (Dublin Core) and the custom ones kept as read.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct DocProps {
    pub title: String,
    pub subject: String,
    pub creator: String,
    pub keywords: String,
    pub description: String,
    pub category: String,
    pub last_modified_by: String,
    /// W3CDTF dates as files write them
    pub created: String,
    pub modified: String,
    /// docProps/custom.xml as read (written back unchanged)
    #[serde(skip)]
    pub custom_xml: Option<String>,
}

const PRINT_AREA: &str = "_xlnm.Print_Area";
const PRINT_TITLES: &str = "_xlnm.Print_Titles";

/// What the interface needs to lay a sheet out on pages.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PageInfo {
    pub setup: PageSetup,
    /// Print areas ([r1, c1, r2, c2]); empty = the used range
    pub areas: Vec<[u32; 4]>,
    /// The print area as text (for the dialog), in the file's form ("$A$1:$D$20")
    pub area_text: String,
    pub title_rows: Option<(u32, u32)>,
    pub title_cols: Option<(u32, u32)>,
    /// Everything with content, format or a chart ([r1, c1, r2, c2]); None = empty sheet
    pub used: Option<[u32; 4]>,
}

/// Splits "A!$A$1:$B$2,A!$D$1:$E$4" at top-level commas.
fn parts(f: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    for ch in f.chars() {
        match ch {
            '\'' => {
                quoted = !quoted;
                cur.push(ch);
            }
            ',' if !quoted => out.push(std::mem::take(&mut cur)),
            c => cur.push(c),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out.into_iter().map(|s| s.trim().to_string()).collect()
}

/// A part as a range, whole rows ("$1:$3") and columns ("$A:$B") included.
fn part_range(p: &str) -> Option<Range> {
    let body = p.rsplit_once('!').map(|x| x.1).unwrap_or(p).replace('$', "");
    let (a, b) = body.split_once(':').unwrap_or((&body, &body));
    if let (Ok(r1), Ok(r2)) = (a.parse::<u32>(), b.parse::<u32>()) {
        return Some(Range::new(CellRef::new(r1.max(1) - 1, 0), CellRef::new(r2.max(1) - 1, super::address::MAX_COLS - 1)));
    }
    if let (Some(c1), Some(c2)) = (super::address::col_from_letters(a), super::address::col_from_letters(b)) {
        return Some(Range::new(CellRef::new(0, c1), CellRef::new(super::address::MAX_ROWS - 1, c2)));
    }
    let (Some(x), Some(y)) = (CellRef::parse(a), CellRef::parse(b)) else { return None };
    Some(Range::new(CellRef::new(x.row, x.col), CellRef::new(y.row, y.col)))
}

impl Workbook {
    fn reserved(&self, name: &str, sheet: u32) -> Option<&DefinedName> {
        self.names.iter().find(|d| d.name.eq_ignore_ascii_case(name) && d.scope == Some(sheet))
    }

    fn set_reserved(&mut self, name: &str, sheet: u32, formula: Option<String>) {
        self.names.retain(|d| !(d.name.eq_ignore_ascii_case(name) && d.scope == Some(sheet)));
        if let Some(f) = formula.filter(|f| !f.is_empty()) {
            self.names.push(DefinedName { name: name.into(), scope: Some(sheet), formula: f, comment: None, hidden: false });
        }
        self.refresh_names();
    }

    /// The page layout facts of a sheet (index `i`).
    pub fn page_info(&self, i: usize) -> PageInfo {
        let s = &self.sheets[i];
        let area_text = self.reserved(PRINT_AREA, s.id).map(|d| d.formula.clone()).unwrap_or_default();
        let areas = parts(&area_text).iter().filter_map(|p| part_range(p)).map(|g| [g.start.row, g.start.col, g.end.row, g.end.col]).collect();
        let mut title_rows = None;
        let mut title_cols = None;
        if let Some(d) = self.reserved(PRINT_TITLES, s.id) {
            for p in parts(&d.formula) {
                if let Some(g) = part_range(&p) {
                    if g.start.col == 0 && g.end.col == super::address::MAX_COLS - 1 {
                        title_rows = Some((g.start.row, g.end.row));
                    } else if g.start.row == 0 && g.end.row == super::address::MAX_ROWS - 1 {
                        title_cols = Some((g.start.col, g.end.col));
                    }
                }
            }
        }
        // Used range: cells with content or style, and charts
        let mut used: Option<(u32, u32, u32, u32)> = None;
        let mut add = |r: u32, c: u32| {
            used = Some(match used {
                None => (r, c, r, c),
                Some((a, b, x, y)) => (a.min(r), b.min(c), x.max(r), y.max(c)),
            });
        };
        for (r, c) in s.cells.keys().chain(s.styles.keys()) {
            add(*r, *c);
        }
        for ch in &s.dims.charts {
            add(ch.anchor.r1, ch.anchor.c1);
            add(ch.anchor.r2, ch.anchor.c2);
        }
        PageInfo {
            setup: s.page.clone(),
            areas,
            area_text: area_text.replace(&format!("{}!", parser::quote_sheet(&s.name)), ""),
            title_rows,
            title_cols,
            used: used.map(|(a, b, x, y)| [a, b, x, y]),
        }
    }

    /// Page setup of the sheet with this id. Not an edit to undo (as in the reference).
    pub fn set_page(&mut self, id: u32, setup: PageSetup) -> Result<(), String> {
        let i = self.index_of(id).ok_or("NO_SHEET")?;
        let mut p = setup;
        p.scale = p.scale.clamp(10, 400);
        for m in [&mut p.left, &mut p.right, &mut p.top, &mut p.bottom, &mut p.header_margin, &mut p.footer_margin] {
            *m = m.clamp(0.0, 20.0);
        }
        self.sheets[i].page = p;
        Ok(())
    }

    /// Set, Add to or Clear the print area of a sheet (GRD-PGS-002). `ranges` like
    /// "A1:D20" or "$A$1:$D$20,$F$1:$G$9". Error "REF".
    pub fn set_print_area(&mut self, id: u32, action: &str, ranges: &str) -> Result<(), String> {
        let i = self.index_of(id).ok_or("NO_SHEET")?;
        let q = parser::quote_sheet(&self.sheets[i].name);
        let abs = |g: Range| {
            let a = |c: CellRef| CellRef { row_abs: true, col_abs: true, ..c }.to_a1();
            format!("{q}!{}:{}", a(g.start), a(g.end))
        };
        let mut list: Vec<String> = Vec::new();
        if action == "add" {
            list.extend(parts(&self.reserved(PRINT_AREA, id).map(|d| d.formula.clone()).unwrap_or_default()));
        }
        if action != "clear" {
            for p in parts(ranges.trim().trim_start_matches('=')) {
                list.push(abs(part_range(&p).ok_or("REF")?));
            }
        }
        self.set_reserved(PRINT_AREA, id, (!list.is_empty()).then(|| list.join(",")));
        Ok(())
    }

    /// Rows to repeat at top ("$1:$2" or "1:2") and columns at left ("$A:$A"); empty = none.
    /// Error "REF".
    pub fn set_print_titles(&mut self, id: u32, rows: &str, cols: &str) -> Result<(), String> {
        let i = self.index_of(id).ok_or("NO_SHEET")?;
        let q = parser::quote_sheet(&self.sheets[i].name);
        let mut list = Vec::new();
        let clean = |t: &str| t.trim().trim_start_matches('=').rsplit_once('!').map(|x| x.1.to_string()).unwrap_or_else(|| t.trim().trim_start_matches('=').to_string()).replace('$', "");
        let rows = clean(rows);
        if !rows.is_empty() {
            let (a, b) = rows.split_once(':').unwrap_or((&rows, &rows));
            let (Ok(a), Ok(b)) = (a.parse::<u32>(), b.parse::<u32>()) else { return Err("REF".into()) };
            list.push(format!("{q}!${}:${}", a.min(b).max(1), a.max(b).max(1)));
        }
        let cols = clean(cols);
        if !cols.is_empty() {
            let (a, b) = cols.split_once(':').unwrap_or((&cols, &cols));
            let (Some(x), Some(y)) = (super::address::col_from_letters(a), super::address::col_from_letters(b)) else { return Err("REF".into()) };
            let l = |c: u32| super::address::col_to_letters(c);
            list.push(format!("{q}!${}:${}", l(x.min(y)), l(x.max(y))));
        }
        // Rows first, then columns, as files write them
        list.sort_by_key(|p| !p.contains(|c: char| c.is_ascii_digit()));
        self.set_reserved(PRINT_TITLES, id, (!list.is_empty()).then(|| list.join(",")));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::locale::Locale;

    #[test]
    fn print_areas_and_titles() {
        let mut b = Workbook::new("Foglio", Locale::from_code("en"));
        b.edit(|s| {
            s.set(0, 0, "a").unwrap();
            s.set(9, 3, "b").unwrap();
        });
        let id = b.sheets[0].id;
        assert_eq!(b.page_info(0).used, Some([0, 0, 9, 3]));
        b.set_print_area(id, "set", "A1:B5").unwrap();
        b.set_print_area(id, "add", "$D$1:$D$3").unwrap();
        let info = b.page_info(0);
        assert_eq!(info.areas, [[0, 0, 4, 1], [0, 3, 2, 3]]);
        assert_eq!(b.names[0].formula, "Foglio1!$A$1:$B$5,Foglio1!$D$1:$D$3");
        assert!(b.name_views().is_empty(), "reserved names are not listed");
        b.set_print_titles(id, "$1:$2", "A:A").unwrap();
        let info = b.page_info(0);
        assert_eq!(info.title_rows, Some((0, 1)));
        assert_eq!(info.title_cols, Some((0, 0)));
        assert_eq!(b.set_print_area(id, "set", "A1:?"), Err("REF".into()));
        b.set_print_area(id, "clear", "").unwrap();
        assert!(b.page_info(0).areas.is_empty());
        let mut p = PageSetup { landscape: true, scale: 1000, ..Default::default() };
        p.fit = Some((1, 0));
        b.set_page(id, p).unwrap();
        assert_eq!(b.sheets[0].page.scale, 400);
    }
}
