//! Find and replace in the grid (GRD-DAT-014, XCT-FND-001/002): in the sheet or the whole
//! workbook, by rows or by columns, in formulas (the formula bar text) or in the values as
//! shown, with `?` `*` `~` wildcards. Replace works on the formula bar text only, and Replace
//! All is one undo step.

use super::address::{CellRef, Range};
use super::data::Glob;
use super::sheet::{CellView, Sheet, parse_local};
use super::workbook::{Done, Workbook};
use serde::{Deserialize, Serialize};

type Key = (u32, u32);

/// Most matches listed by Find All.
pub const MAX_FOUND: usize = 10_000;

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct FindOpts {
    pub what: String,
    /// The whole workbook, not only the active sheet
    #[serde(default)]
    pub workbook: bool,
    /// Column by column instead of row by row
    #[serde(default)]
    pub by_cols: bool,
    /// Look in the values as shown instead of the formulas
    #[serde(default)]
    pub values: bool,
    #[serde(default)]
    pub match_case: bool,
    /// Match entire cell contents
    #[serde(default)]
    pub whole: bool,
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    pub sheet: u32,
    pub name: String,
    pub row: u32,
    pub col: u32,
    pub cell: String,
    pub value: String,
    pub formula: String,
}

impl FindOpts {
    fn glob(&self) -> Glob {
        Glob::new(&self.what, self.match_case)
    }

    fn hits(&self, g: &Glob, text: &str) -> bool {
        if text.is_empty() {
            return false;
        }
        if self.whole {
            return g.matches(text);
        }
        let chars: Vec<char> = text.chars().collect();
        g.find_in(&chars, 0).is_some()
    }

    /// `text` with every match replaced (all of it when matching entire contents).
    fn replaced(&self, g: &Glob, text: &str, with: &str) -> Option<String> {
        if self.whole {
            return g.matches(text).then(|| with.to_string());
        }
        let chars: Vec<char> = text.chars().collect();
        let mut out = String::new();
        let (mut at, mut any) = (0, false);
        while let Some((s, e)) = g.find_in(&chars, at) {
            out.extend(&chars[at..s]);
            out.push_str(with);
            at = e;
            any = true;
        }
        out.extend(&chars[at..]);
        any.then_some(out)
    }
}

impl Sheet {
    /// The matching cells of this sheet, in search order.
    fn find_cells(&self, o: &FindOpts, g: &Glob) -> Vec<CellView> {
        let mut keys: Vec<Key> = self.cells.keys().copied().collect();
        if o.by_cols {
            keys.sort_by_key(|k| (k.1, k.0));
        } else {
            keys.sort();
        }
        keys.into_iter()
            .map(|(r, c)| self.view(r, c))
            .filter(|v| self.dims.merges.iter().all(|m| !m.contains(v.row, v.col) || (m.start.row == v.row && m.start.col == v.col)))
            .filter(|v| o.hits(g, if o.values { &v.display } else { &v.input }))
            .collect()
    }

    /// Types new text into several cells at once (one undo step, `label`); entries the
    /// parser refuses are left out and counted.
    pub(super) fn set_many(&mut self, changes: Vec<(Key, String)>, label: &str) -> (Vec<CellView>, usize) {
        let keys: Vec<Key> = changes.iter().map(|c| c.0).collect();
        let before = self.capture(&keys);
        let mut refused = 0;
        let mut done = Vec::new();
        for (k, text) in changes {
            match parse_local(&text, self.locale, self.format_of(k.0, k.1)) {
                Ok(p) => {
                    self.put(k, p);
                    done.push(k);
                }
                Err(_) => refused += 1,
            }
        }
        let dirty = self.dirty_with_volatile(&done);
        self.recalc(&dirty);
        if let (Some(a), Some(b)) = (keys.iter().min(), keys.iter().max()) {
            self.record(label.into(), Range::new(CellRef::new(a.0, a.1), CellRef::new(b.0, b.1)), before);
        }
        let mut shown = done;
        shown.extend(dirty);
        shown.sort();
        shown.dedup();
        (shown.into_iter().map(|(r, c)| self.view(r, c)).collect(), refused)
    }
}

/// What Replace did.
#[derive(Debug, Default)]
pub struct Replaced {
    pub count: usize,
    /// Results the parser refused (e.g. a formula made invalid), left unchanged
    pub refused: usize,
    /// Cells changed on the active sheet, as they are now
    pub cells: Vec<CellView>,
}

impl Workbook {
    /// The sheets a search covers: the active one, or all visible ones in tab order.
    fn searched(&self, o: &FindOpts) -> Vec<usize> {
        if o.workbook {
            (0..self.sheets.len()).filter(|&i| self.sheets[i].is_visible()).collect()
        } else {
            vec![self.active]
        }
    }

    /// Find All: every match, in search order (at most [`MAX_FOUND`]).
    pub fn find(&self, o: &FindOpts) -> Vec<Found> {
        if o.what.is_empty() {
            return Vec::new();
        }
        let g = o.glob();
        let mut out = Vec::new();
        for i in self.searched(o) {
            let s = &self.sheets[i];
            for v in s.find_cells(o, &g) {
                out.push(Found { sheet: s.id, name: s.name.clone(), row: v.row, col: v.col, cell: CellRef::new(v.row, v.col).to_a1(), value: v.display, formula: v.input });
                if out.len() >= MAX_FOUND {
                    return out;
                }
            }
        }
        out
    }

    /// Replace in one cell (`only` = sheet id, row, col) or in every match (Replace All).
    /// Works on the formula text whatever `values` says. One undo step.
    pub fn replace_text(&mut self, o: &FindOpts, with: &str, only: Option<(u32, u32, u32)>) -> Done<Replaced> {
        let before = self.push_counts();
        let mut out = Replaced::default();
        let o = FindOpts { values: false, ..o.clone() };
        if !o.what.is_empty() {
            let g = o.glob();
            let active = self.active;
            for i in self.searched(&o) {
                let s = &mut self.sheets[i];
                if only.is_some_and(|(id, _, _)| id != s.id) {
                    continue;
                }
                let changes: Vec<(Key, String)> = s
                    .find_cells(&o, &g)
                    .into_iter()
                    .filter(|v| only.is_none_or(|(_, r, c)| (r, c) == (v.row, v.col)))
                    .filter_map(|v| o.replaced(&g, &v.input, with).map(|t| ((v.row, v.col), t)))
                    .collect();
                if changes.is_empty() {
                    continue;
                }
                let n = changes.len();
                let (cells, refused) = s.set_many(changes, "replace");
                out.count += n - refused;
                out.refused += refused;
                if i == active {
                    out.cells = cells;
                }
            }
        }
        let recalculated = self.finish_edit(&before);
        log::debug!("replaced {} cell(s), {} refused", out.count, out.refused);
        Done { out, recalculated }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::locale::Locale;

    fn opts(what: &str) -> FindOpts {
        FindOpts { what: what.into(), workbook: false, by_cols: false, values: false, match_case: false, whole: false }
    }

    fn book() -> Workbook {
        let mut b = Workbook::new("Foglio", Locale::from_code("en"));
        b.edit(|s| {
            s.set(0, 0, "Rossi").unwrap();
            s.set(0, 1, "=SUM(C1:C2)").unwrap();
            s.set(1, 0, "rosso").unwrap();
            s.set(2, 0, "100").unwrap();
            s.set(0, 2, "1").unwrap();
            s.set(1, 2, "2").unwrap();
        });
        let id = b.add_sheet(1);
        b.activate(id).unwrap();
        b.edit(|s| s.set(4, 4, "Rossa").unwrap());
        b.activate(b.sheets[0].id).unwrap();
        b
    }

    #[test]
    fn find_options() {
        let b = book();
        let cells = |o: &FindOpts| b.find(o).iter().map(|f| format!("{}!{}", f.name, f.cell)).collect::<Vec<_>>();
        assert_eq!(cells(&opts("ross?")), ["Foglio1!A1", "Foglio1!A2"]);
        assert_eq!(cells(&FindOpts { workbook: true, ..opts("ross?") }), ["Foglio1!A1", "Foglio1!A2", "Foglio2!E5"]);
        assert_eq!(cells(&FindOpts { match_case: true, ..opts("Ross") }), ["Foglio1!A1"]);
        assert_eq!(cells(&FindOpts { whole: true, ..opts("ross") }), Vec::<String>::new());
        assert_eq!(cells(&opts("sum")), ["Foglio1!B1"], "formulas");
        assert_eq!(cells(&FindOpts { values: true, ..opts("3") }), ["Foglio1!B1"], "values as shown");
        assert_eq!(cells(&FindOpts { by_cols: true, ..opts("1") }), ["Foglio1!A3", "Foglio1!B1", "Foglio1!C1"]);
    }

    #[test]
    fn replace_one_and_all_is_one_undo_step() {
        let mut b = book();
        let d = b.replace_text(&opts("ross"), "Bianc", Some((b.sheets[0].id, 1, 0)));
        assert_eq!(d.out.count, 1);
        assert_eq!(b.sheets[0].view(1, 0).display, "Biancoo".replace("oo", "o"));
        let d = b.replace_text(&FindOpts { workbook: true, ..opts("ross") }, "Verd", None);
        assert_eq!(d.out.count, 2);
        assert_eq!(b.sheets[0].view(0, 0).display, "Verdi");
        assert_eq!(b.sheets[1].view(4, 4).display, "Verda");
        let d = b.replace_text(&opts("C2"), "C1", None);
        assert_eq!(d.out.count, 1);
        assert_eq!((b.sheets[0].view(0, 1).input.as_str(), b.sheets[0].view(0, 1).display.as_str()), ("=SUM(C1:C1)", "1"), "formula text replaced and recalculated");
        let d = b.replace_text(&opts("SUM("), "SUM((", None);
        assert_eq!((d.out.count, d.out.refused), (0, 1), "an invalid formula is not written");
        b.undo(false);
        b.undo(false);
        assert_eq!(b.sheets[0].view(0, 0).display, "Rossi");
        assert_eq!(b.sheets[1].view(4, 4).display, "Rossa", "Replace All across sheets undone at once");
    }
}
