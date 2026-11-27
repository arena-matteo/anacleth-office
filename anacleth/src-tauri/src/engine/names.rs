//! Defined names (GRD-FX-014/015): a name stands for a reference, a constant or a formula,
//! with workbook scope or the scope of one sheet (which wins on that sheet).
//!
//! The workbook keeps the definitions; every sheet gets a shared, read-only table of them
//! already parsed (`NameTable`), used to evaluate formulas and to find what they read. Names
//! inside names are expanded when the table is built; a name that refers to itself becomes
//! #REF!. References in a name are taken as they are written (relative references are not
//! re-based on the cell that uses the name).

use super::address::{CellRef, Range};
use super::parser::{self, Expr, same_sheet};
use super::value::ErrorKind;
use super::workbook::Workbook;
use serde::Serialize;
use std::sync::Arc;

/// The longest name the reference allows.
pub const MAX_LEN: usize = 255;

#[derive(Clone, Debug, PartialEq)]
pub struct DefinedName {
    pub name: String,
    /// The sheet (its id) for a sheet-scoped name; None = the workbook.
    pub scope: Option<u32>,
    /// What it refers to, invariant formula text without "=" ("Foglio1!$A$1:$A$9", "0.22").
    pub formula: String,
    pub comment: Option<String>,
    /// Hidden names (and the reserved `_xlnm.` ones) are kept but not listed.
    pub hidden: bool,
}

/// One entry of the table the sheets read: lower-case name, lower-case scope sheet name,
/// the expression (None when it cannot be read: #NAME? where used).
#[derive(Debug, Default)]
pub struct NameTable {
    entries: Vec<(String, Option<String>, Option<Expr>)>,
}

pub type Names = Arc<NameTable>;

impl NameTable {
    /// The expression a name stands for in a formula of `sheet`.
    pub fn lookup(&self, name: &str, sheet: &str) -> Option<&Expr> {
        let key = name.to_lowercase();
        let sheet = sheet.to_lowercase();
        let found = self.entries.iter().find(|e| e.0 == key && e.1.as_deref() == Some(sheet.as_str())).or_else(|| self.entries.iter().find(|e| e.0 == key && e.1.is_none()));
        found.and_then(|e| e.2.as_ref())
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// `e` with its names replaced by what they stand for (for the dependency graph).
    pub fn expand_for(&self, e: &Expr, sheet: &str) -> Expr {
        match e {
            Expr::Name(n) => self.lookup(n, sheet).cloned().unwrap_or_else(|| e.clone()),
            Expr::Neg(a) => Expr::Neg(Box::new(self.expand_for(a, sheet))),
            Expr::Percent(a) => Expr::Percent(Box::new(self.expand_for(a, sheet))),
            Expr::Binary(op, a, b) => Expr::Binary(*op, Box::new(self.expand_for(a, sheet)), Box::new(self.expand_for(b, sheet))),
            Expr::Call(n, args) => Expr::Call(n.clone(), args.iter().map(|a| self.expand_for(a, sheet)).collect()),
            other => other.clone(),
        }
    }
}

/// Checks a name against the rules of GRD-FX-014. Errors: NAME_EMPTY, NAME_LONG, NAME_CHARS,
/// NAME_REF (looks like a cell reference or is R/C).
pub fn check(name: &str) -> Result<(), String> {
    let mut chars = name.chars();
    let Some(first) = chars.next() else { return Err("NAME_EMPTY".into()) };
    if name.chars().count() > MAX_LEN {
        return Err("NAME_LONG".into());
    }
    if !(first.is_alphabetic() || first == '_' || first == '\\') || !chars.all(|c| c.is_alphanumeric() || c == '.' || c == '_' || c == '\\') {
        return Err("NAME_CHARS".into());
    }
    let up = name.to_uppercase();
    let rc = {
        let rest = up.strip_prefix('R').map(|r| r.trim_start_matches(|c: char| c.is_ascii_digit()));
        let rc1 = rest.is_some_and(|r| r.is_empty() || r.strip_prefix('C').is_some_and(|c| c.chars().all(|d| d.is_ascii_digit())));
        let c1 = up.strip_prefix('C').is_some_and(|c| c.chars().all(|d| d.is_ascii_digit()));
        rc1 || c1
    };
    if CellRef::parse(name).is_some() || rc || up == "TRUE" || up == "FALSE" {
        return Err("NAME_REF".into());
    }
    Ok(())
}

/// Expands the names inside `e` (scope sheet `sheet`), `depth` levels at most.
fn expand(e: &Expr, defs: &[(String, Option<String>, Option<Expr>)], sheet: Option<&str>, depth: u8) -> Expr {
    let find = |n: &str| {
        let key = n.to_lowercase();
        defs.iter()
            .find(|d| d.0 == key && sheet.is_some_and(|s| d.1.as_deref() == Some(&s.to_lowercase())))
            .or_else(|| defs.iter().find(|d| d.0 == key && d.1.is_none()))
    };
    match e {
        Expr::Name(n) => match find(n) {
            _ if depth == 0 => Expr::Error(ErrorKind::Ref),
            Some((_, _, Some(inner))) => expand(inner, defs, sheet, depth - 1),
            Some((_, _, None)) => Expr::Error(ErrorKind::Name),
            None => e.clone(),
        },
        Expr::Neg(a) => Expr::Neg(Box::new(expand(a, defs, sheet, depth))),
        Expr::Percent(a) => Expr::Percent(Box::new(expand(a, defs, sheet, depth))),
        Expr::Binary(op, a, b) => Expr::Binary(*op, Box::new(expand(a, defs, sheet, depth)), Box::new(expand(b, defs, sheet, depth))),
        Expr::Call(n, args) => Expr::Call(n.clone(), args.iter().map(|a| expand(a, defs, sheet, depth)).collect()),
        other => other.clone(),
    }
}

fn ctx_value(ctx: &dyn super::eval::Context, s: Option<usize>, r: u32, c: u32) -> super::value::Value {
    ctx.value_on(s, r, c)
}

/// What a name shows in the Name Manager.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct NameView {
    pub name: String,
    pub scope: Option<u32>,
    /// "=Foglio1!$A$1:$A$9", in the locale
    pub refers: String,
    /// The value, as text ("{1;2;3…}" for a range)
    pub value: String,
    pub comment: Option<String>,
}

impl Workbook {
    /// Builds the shared table from the definitions and gives it to every sheet; formulas
    /// are relinked and recalculated.
    pub fn refresh_names(&mut self) {
        let sheet_name = |id: u32| self.sheets.iter().find(|s| s.id == id).map(|s| s.name.to_lowercase());
        let raw: Vec<(String, Option<String>, Option<Expr>)> = self
            .names
            .iter()
            .filter(|d| d.scope.is_none_or(|id| sheet_name(id).is_some()))
            .map(|d| (d.name.to_lowercase(), d.scope.and_then(sheet_name), parser::parse(&d.formula).ok()))
            .collect();
        let entries = raw.iter().map(|(n, s, e)| (n.clone(), s.clone(), e.as_ref().map(|e| expand(e, &raw, s.as_deref(), 16)))).collect();
        let table: Names = Arc::new(NameTable { entries });
        for s in &mut self.sheets {
            s.names = table.clone();
            s.relink();
        }
        self.recalc_all();
    }

    /// The value of a formula (invariant text, without "=") on sheet `i`, as text: a range
    /// shows its first values as {a;b;c…}.
    pub fn eval_text(&self, i: usize, formula: &str) -> String {
        let Ok(e) = parser::parse(formula) else { return ErrorKind::Name.code().into() };
        let ctx = super::workbook::Ctx { sheets: &self.sheets, current: i, cell: None };
        super::locale::set_current(self.locale);
        let loc = self.locale;
        let show = |v: &super::value::Value| match v {
            super::value::Value::Number(n) => super::numfmt::general(*n, loc),
            super::value::Value::Text(t) => format!("\"{t}\""),
            other => other.to_string(),
        };
        match super::eval::eval_arg(&e, &ctx) {
            super::eval::Arg::Value(v) => show(&v),
            super::eval::Arg::Range(g, s) => {
                let sep = if loc.arg_sep == ';' { ";" } else { "," };
                let mut parts = Vec::new();
                for (r, c) in g.cells().take(8) {
                    parts.push(show(&ctx_value(&ctx, s, r, c)));
                }
                let more = if g.rows() * g.cols() > 8 { "…" } else { "" };
                format!("{{{}{more}}}", parts.join(sep))
            }
        }
    }

    /// Where a name points, when it is a reference: (sheet index, range).
    pub fn name_target(&self, name: &str) -> Option<(usize, Range)> {
        let sheet = &self.sheets[self.active];
        let e = sheet.names.lookup(name, &sheet.name)?;
        match e {
            Expr::OnSheet(n, inner) => {
                let i = self.sheets.iter().position(|s| same_sheet(&s.name, n))?;
                match inner.as_ref() {
                    Expr::Ref(r) => Some((i, Range::new(*r, *r))),
                    Expr::Range(g) => Some((i, *g)),
                    _ => None,
                }
            }
            Expr::Ref(r) => Some((self.active, Range::new(*r, *r))),
            Expr::Range(g) => Some((self.active, *g)),
            _ => None,
        }
    }

    fn name_index(&self, name: &str, scope: Option<u32>) -> Option<usize> {
        self.names.iter().position(|d| d.name.to_lowercase() == name.to_lowercase() && d.scope == scope)
    }

    /// Adds or changes a name. `old` = (name, scope) being edited. The formula is invariant,
    /// without "=". Errors: those of [`check`], NAME_TAKEN, REFERS_BAD.
    pub fn set_name(&mut self, old: Option<(&str, Option<u32>)>, def: DefinedName) -> Result<(), String> {
        check(&def.name)?;
        if def.formula.trim().is_empty() || parser::parse(&def.formula).is_err() {
            return Err("REFERS_BAD".into());
        }
        let at = old.and_then(|(n, s)| self.name_index(n, s));
        if let Some(j) = self.name_index(&def.name, def.scope) {
            if Some(j) != at {
                return Err("NAME_TAKEN".into());
            }
        }
        match at {
            Some(j) => self.names[j] = def,
            None => self.names.push(def),
        }
        self.refresh_names();
        Ok(())
    }

    pub fn delete_name(&mut self, name: &str, scope: Option<u32>) -> Result<(), String> {
        let j = self.name_index(name, scope).ok_or("NO_NAME")?;
        self.names.remove(j);
        self.refresh_names();
        Ok(())
    }

    /// Rewrites references in the names (sheet renamed or deleted, rows inserted…).
    pub(super) fn map_names(&mut self, f: &dyn Fn(Option<&str>, &Expr) -> Option<Expr>) {
        for d in &mut self.names {
            if let Ok(old) = parser::parse(&d.formula) {
                let new = parser::map_refs(&old, f);
                if new != old {
                    d.formula = parser::to_text(&new);
                }
            }
        }
    }

    /// The names the Name Manager lists, sorted, with their values.
    pub fn name_views(&self) -> Vec<NameView> {
        let loc = self.locale;
        let mut out: Vec<NameView> = self
            .names
            .iter()
            .filter(|d| !d.hidden && !d.name.starts_with("_xlnm."))
            .map(|d| {
                let value = match d.scope.and_then(|id| self.index_of(id)) {
                    Some(i) => self.eval_text(i, &parser::to_text(&Expr::Name(d.name.clone()))),
                    None => self.eval_text(self.active, &parser::to_text(&Expr::Name(d.name.clone()))),
                };
                NameView { name: d.name.clone(), scope: d.scope, refers: format!("={}", super::locale::formula_to_local(&d.formula, loc)), value, comment: d.comment.clone() }
            })
            .collect();
        out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.scope.cmp(&b.scope)));
        out
    }

    /// Names created from the labels of a selection (Create from Selection, GRD-FX-015):
    /// `top` row, `left` column, `bottom` row, `right` column. Returns how many were made;
    /// labels that are not valid names get `_` for their bad characters.
    pub fn names_from_selection(&mut self, g: Range, top: bool, left: bool, bottom: bool, right: bool) -> Vec<String> {
        let sheet = &self.sheets[self.active];
        let q = parser::quote_sheet(&sheet.name);
        let abs = |r: u32, c: u32| CellRef { row: r, col: c, row_abs: true, col_abs: true }.to_a1();
        let label = |r: u32, c: u32| -> Option<String> {
            let shown = sheet.view(r, c).display;
            let mut n: String = shown.trim().chars().map(|ch| if ch.is_alphanumeric() || ch == '.' || ch == '_' { ch } else { '_' }).collect();
            if n.chars().next().is_some_and(|c| !(c.is_alphabetic() || c == '_')) {
                n.insert(0, '_');
            }
            check(&n).ok().map(|_| n)
        };
        let (mut r1, mut c1, mut r2, mut c2) = (g.start.row, g.start.col, g.end.row, g.end.col);
        if top {
            r1 += 1;
        }
        if bottom {
            r2 = r2.saturating_sub(1);
        }
        if left {
            c1 += 1;
        }
        if right {
            c2 = c2.saturating_sub(1);
        }
        let mut defs = Vec::new();
        if r1 <= r2 && c1 <= c2 {
            for c in c1..=c2 {
                for (on, lr) in [(top, g.start.row), (bottom, g.end.row)] {
                    if let Some(n) = on.then(|| label(lr, c)).flatten() {
                        defs.push((n, format!("{q}!{}:{}", abs(r1, c), abs(r2, c))));
                    }
                }
            }
            for r in r1..=r2 {
                for (on, lc) in [(left, g.start.col), (right, g.end.col)] {
                    if let Some(n) = on.then(|| label(r, lc)).flatten() {
                        defs.push((n, format!("{q}!{}:{}", abs(r, c1), abs(r, c2))));
                    }
                }
            }
        }
        let made: Vec<String> = defs.iter().map(|d| d.0.clone()).collect();
        let n = defs.len();
        for (name, formula) in defs {
            let def = DefinedName { name: name.clone(), scope: None, formula, comment: None, hidden: false };
            match self.name_index(&name, None) {
                Some(j) => self.names[j] = def,
                None => self.names.push(def),
            }
        }
        if n > 0 {
            self.refresh_names();
        }
        made
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::locale::Locale;

    fn def(name: &str, scope: Option<u32>, formula: &str) -> DefinedName {
        DefinedName { name: name.into(), scope, formula: formula.into(), comment: None, hidden: false }
    }

    #[test]
    fn name_rules() {
        assert!(check("Vendite_2026").is_ok());
        assert!(check("_x.y").is_ok());
        assert!(check("Città").is_ok());
        assert_eq!(check("A1"), Err("NAME_REF".into()));
        assert_eq!(check("r"), Err("NAME_REF".into()));
        assert_eq!(check("R1C1"), Err("NAME_REF".into()));
        assert_eq!(check("1abc"), Err("NAME_CHARS".into()));
        assert_eq!(check("a b"), Err("NAME_CHARS".into()));
        assert_eq!(check(""), Err("NAME_EMPTY".into()));
        assert!(check("Rate").is_ok(), "R followed by letters is a name");
    }

    #[test]
    fn names_in_formulas_scope_recalc_and_rename() {
        let mut b = Workbook::new("Foglio", Locale::from_code("en"));
        b.edit(|s| {
            s.set(0, 0, "10").unwrap();
            s.set(1, 0, "20").unwrap();
            s.set(2, 0, "=SUM(Dati)*Iva").unwrap();
            s.set(3, 0, "=Nessuno").unwrap();
        });
        assert_eq!(b.sheets[0].view(2, 0).display, "#NAME?");
        b.set_name(None, def("Dati", None, "Foglio1!$A$1:$A$2")).unwrap();
        b.set_name(None, def("Iva", None, "0.5")).unwrap();
        assert_eq!(b.sheets[0].view(2, 0).display, "15");
        // The named cells drive recalculation
        b.edit(|s| s.set(0, 0, "30").unwrap());
        assert_eq!(b.sheets[0].view(2, 0).display, "25");
        // A sheet-scoped name wins on its sheet
        let id = b.sheets[0].id;
        b.set_name(None, def("Iva", Some(id), "1")).unwrap();
        assert_eq!(b.sheets[0].view(2, 0).display, "50");
        assert_eq!(b.set_name(None, def("iva", None, "2")), Err("NAME_TAKEN".into()));
        // Names inside names, and a name that refers to itself
        b.set_name(None, def("Doppio", None, "Iva*2")).unwrap();
        b.set_name(None, def("Giro", None, "Giro+1")).unwrap();
        b.edit(|s| {
            s.set(4, 0, "=Doppio").unwrap();
            s.set(5, 0, "=Giro").unwrap();
        });
        assert_eq!(b.sheets[0].view(4, 0).display, "1", "workbook Iva (0.5) inside a workbook name");
        assert_eq!(b.sheets[0].view(5, 0).display, "#REF!");
        // Renaming the sheet rewrites the name
        b.rename_sheet(id, "Conti").unwrap();
        assert_eq!(b.names.iter().find(|d| d.name == "Dati").unwrap().formula, "Conti!$A$1:$A$2");
        assert_eq!(b.sheets[0].view(2, 0).display, "50");
        assert_eq!(b.name_target("dati"), Some((0, Range::new(CellRef::parse("$A$1").unwrap(), CellRef::parse("$A$2").unwrap()))));
        // Inserting rows above moves it
        b.restructure(crate::engine::structure::StructKind::InsertRows, Range::new(CellRef::new(0, 0), CellRef::new(0, 0))).unwrap();
        assert_eq!(b.names.iter().find(|d| d.name == "Dati").unwrap().formula, "Conti!$A$2:$A$3");
        assert_eq!(b.sheets[0].view(3, 0).display, "50");
        b.delete_name("Iva", Some(id)).unwrap();
        assert_eq!(b.sheets[0].view(3, 0).display, "25");
    }

    #[test]
    fn create_from_selection() {
        let mut b = Workbook::new("Foglio", Locale::from_code("en"));
        b.edit(|s| {
            for (c, h) in ["Prezzo", "Q.tà netta"].iter().enumerate() {
                s.set(0, c as u32, h).unwrap();
                s.set(1, c as u32, "1").unwrap();
                s.set(2, c as u32, "2").unwrap();
            }
        });
        let n = b.names_from_selection(Range::new(CellRef::new(0, 0), CellRef::new(2, 1)), true, false, false, false);
        assert_eq!(n, ["Prezzo", "Q.tà_netta"]);
        assert_eq!(b.names[1].name, "Q.tà_netta");
        assert_eq!(b.names[0].formula, "Foglio1!$A$2:$A$3");
    }
}
