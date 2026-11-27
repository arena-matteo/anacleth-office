//! A workbook: an ordered list of sheets (GRD-SHT-001…005, 007), references between them
//! (GRD-FX-009), recalculation across sheets (GRD-FX-034) and one undo history for all of
//! them (XCT-UND-001).
//!
//! Each sheet keeps its own cells, dependency list and undo entries. In a workbook the sheets
//! leave recalculation to the workbook (`Sheet::deferred`): after every edit the workbook
//! re-evaluates the changed cells and every formula depending on them, on any sheet, in
//! dependency order. An undo step lists the sheets the edit recorded entries on, so that one
//! Ctrl+Z undoes an edit that touched several sheets (a cut moved to another sheet).

use super::address::{CellRef, Range};
use super::clipboard::{Clip, Pasted, with_formula};
use super::eval::{self, Context};
use super::history::{Applied, LIMIT};
use super::locale::{self, Locale};
use super::parser::{self, Expr, same_sheet};
use super::sheet::Sheet;
use super::value::{ErrorKind, Value};
use std::collections::{HashMap, HashSet};

/// The longest sheet name the file format allows (GRD-SHT-002).
pub const MAX_NAME: usize = 31;

type Key = (u32, u32);
/// A cell of the workbook: (sheet index, (row, col)).
type Node = (usize, Key);

pub struct Workbook {
    pub sheets: Vec<Sheet>,
    /// Index of the sheet shown.
    pub active: usize,
    pub locale: Locale,
    /// What new sheets are called before their number ("Sheet", "Foglio").
    pub base_name: String,
    next_id: u32,
    /// Undo steps, latest last: the ids of the sheets the edit recorded an entry on (one per
    /// entry; the first is the sheet the edit was made on).
    undo: Vec<Vec<u32>>,
    redo: Vec<Vec<u32>>,
    /// Defined names (GRD-FX-014)
    pub names: Vec<super::names::DefinedName>,
    /// Document properties (GRD-IO-016)
    pub props: super::page::DocProps,
}

/// Formulas read the cells of every sheet through this.
pub(super) struct Ctx<'a> {
    pub(super) sheets: &'a [Sheet],
    pub(super) current: usize,
    /// The cell whose formula is evaluated (for `[@Column]`), when there is one
    pub(super) cell: Option<Key>,
}

impl Context for Ctx<'_> {
    fn value(&self, row: u32, col: u32) -> Value {
        self.sheets[self.current].value(row, col)
    }
    fn sheet_index(&self, name: &str) -> Option<usize> {
        self.sheets.iter().position(|s| same_sheet(&s.name, name))
    }
    fn value_on(&self, sheet: Option<usize>, row: u32, col: u32) -> Value {
        self.sheets[sheet.unwrap_or(self.current)].value(row, col)
    }
    fn name(&self, name: &str) -> Option<Expr> {
        let s = &self.sheets[self.current];
        s.names.lookup(name, &s.name).cloned().or_else(|| s.tables.has(name).then(|| Expr::Structured(name.to_string(), parser::Spec { items: parser::Spec::DATA, ..Default::default() })))
    }
    fn structured(&self, table: &str, spec: &parser::Spec) -> Option<eval::Arg> {
        let s = &self.sheets[self.current];
        let (sheet, g) = s.tables.resolve(table, spec, &s.name, self.cell).ok()?;
        let i = self.sheets.iter().position(|x| same_sheet(&x.name, &sheet))?;
        Some(eval::Arg::Range(g, (i != self.current).then_some(i)))
    }
}

/// What changed after an edit, undo or redo.
pub struct Done<T> {
    pub out: T,
    /// Cells of the active sheet whose shown value may have changed.
    pub recalculated: Vec<Key>,
}

impl Workbook {
    /// A new workbook with one empty sheet, "<base>1".
    pub fn new(base_name: &str, locale: Locale) -> Self {
        let mut wb = Workbook { sheets: Vec::new(), active: 0, locale, base_name: base_name.into(), next_id: 1, undo: Vec::new(), redo: Vec::new(), names: Vec::new(), props: Default::default() };
        let first = wb.make_sheet(&format!("{base_name}1"));
        wb.sheets.push(first);
        wb
    }

    /// A sheet ready to join this workbook (not inserted yet).
    pub fn make_sheet(&mut self, name: &str) -> Sheet {
        let mut s = Sheet::new(name);
        s.id = self.next_id;
        self.next_id += 1;
        s.locale = self.locale;
        s.deferred = true;
        s.default_font = self.sheets.first().and_then(|f| f.default_font.clone());
        if let Some(f) = self.sheets.first() {
            s.names = f.names.clone();
            s.tables = f.tables.clone();
        }
        s
    }

    /// Replaces every sheet (a file was opened). The sheets come from [`Workbook::make_sheet`].
    pub fn replace(&mut self, sheets: Vec<Sheet>, active: usize) {
        self.sheets = sheets;
        if self.sheets.is_empty() {
            let s = self.make_sheet(&format!("{}1", self.base_name));
            self.sheets.push(s);
        }
        self.active = active.min(self.sheets.len() - 1);
        if !self.sheets[self.active].is_visible() {
            self.active = self.sheets.iter().position(Sheet::is_visible).unwrap_or(0);
            self.sheets[self.active].state = None;
        }
        self.undo.clear();
        self.redo.clear();
        self.recalc_all();
    }

    pub fn active_sheet(&self) -> &Sheet {
        &self.sheets[self.active]
    }

    pub fn index_of(&self, id: u32) -> Option<usize> {
        self.sheets.iter().position(|s| s.id == id)
    }

    fn index(&self, id: u32) -> Result<usize, String> {
        self.index_of(id).ok_or_else(|| "NO_SHEET".to_string())
    }

    /// True when nothing has been typed or formatted anywhere.
    pub fn is_blank(&self) -> bool {
        self.sheets.len() == 1 && self.sheets[0].is_blank()
    }

    #[allow(dead_code)] // the regional format is chosen at start for now
    pub fn set_locale(&mut self, loc: Locale) {
        self.locale = loc;
        for s in &mut self.sheets {
            s.locale = loc;
        }
        self.recalc_all();
    }

    /* ------------------------------------------------------------ editing and recalculation */

    /// One undo step around edits made outside [`Workbook::edit`] (charts).
    pub fn push_counts_pub(&self) -> Vec<(u32, u64)> {
        self.push_counts()
    }

    pub fn finish_edit_pub(&mut self, before: &[(u32, u64)]) -> Vec<Key> {
        self.finish_edit(before)
    }

    pub(super) fn push_counts(&self) -> Vec<(u32, u64)> {
        self.sheets.iter().map(|s| (s.id, s.history.pushes)).collect()
    }

    /// Makes one undo step of the entries the sheets recorded since `before`.
    fn close_step(&mut self, before: &[(u32, u64)]) {
        let main = self.sheets[self.active].id;
        let mut ids = Vec::new();
        for s in &self.sheets {
            let was = before.iter().find(|(id, _)| *id == s.id).map(|x| x.1).unwrap_or(0);
            for _ in was..s.history.pushes {
                ids.push(s.id);
            }
        }
        if ids.is_empty() {
            return;
        }
        // The sheet the edit was made on first: undo goes back to it.
        ids.sort_by_key(|id| *id != main);
        for s in &mut self.sheets {
            if !ids.contains(&s.id) {
                s.history.clear_redo();
            }
        }
        self.redo.clear();
        self.undo.push(ids);
        if self.undo.len() > LIMIT {
            self.undo.remove(0);
        }
    }

    /// Runs an edit on the active sheet, then recalculates the workbook and records the undo
    /// step.
    pub fn edit<T>(&mut self, f: impl FnOnce(&mut Sheet) -> T) -> Done<T> {
        let before = self.push_counts();
        let out = f(&mut self.sheets[self.active]);
        let recalculated = self.finish_edit(&before);
        Done { out, recalculated }
    }

    pub(super) fn finish_edit(&mut self, before: &[(u32, u64)]) -> Vec<Key> {
        let dirty = self.recalc_pending();
        self.close_step(before);
        let a = self.active;
        dirty.into_iter().filter(|n| n.0 == a).map(|n| n.1).collect()
    }

    /// Recalculates what the last edits changed (the sheets' `pending` cells).
    fn recalc_pending(&mut self) -> Vec<Node> {
        let mut changed = Vec::new();
        for (i, s) in self.sheets.iter_mut().enumerate() {
            changed.extend(s.pending.drain(..).map(|k| (i, k)));
        }
        if changed.is_empty() {
            return changed;
        }
        for (i, s) in self.sheets.iter().enumerate() {
            changed.extend(s.volatile.iter().map(|k| (i, *k)));
        }
        self.recalc_from(changed)
    }

    /// Recalculates every formula (file opened, sheets renamed or deleted, locale changed).
    pub fn recalc_all(&mut self) {
        let mut all = Vec::new();
        for (i, s) in self.sheets.iter_mut().enumerate() {
            s.pending.clear();
            all.extend(s.precedents.keys().map(|k| (i, *k)));
        }
        self.recalc_from(all);
    }

    /// Re-evaluates `start` and every formula depending on it, directly or not, on any sheet,
    /// each after the cells it reads. Cells in a cycle get 0 and are marked circular.
    /// Returns every cell visited.
    fn recalc_from(&mut self, start: Vec<Node>) -> Vec<Node> {
        locale::set_current(self.locale);
        let names: HashMap<String, usize> = self.sheets.iter().enumerate().map(|(i, s)| (s.name.to_lowercase(), i)).collect();
        // Every formula with the cells it reads, sheets resolved
        let mut reads: HashMap<Node, Vec<(usize, Range)>> = HashMap::new();
        for (j, s) in self.sheets.iter().enumerate() {
            for (k, deps) in &s.precedents {
                let resolved = deps
                    .iter()
                    .filter_map(|(n, g)| match n {
                        None => Some((j, *g)),
                        Some(n) => names.get(&n.to_lowercase()).map(|&i| (i, *g)),
                    })
                    .collect();
                reads.insert((j, *k), resolved);
            }
        }
        // The changed cells and their dependents
        let mut seen: HashSet<Node> = HashSet::new();
        let mut order: Vec<Node> = Vec::new();
        for n in start {
            if seen.insert(n) {
                order.push(n);
            }
        }
        let mut i = 0;
        while i < order.len() {
            let (s, (r, c)) = order[i];
            for (f, deps) in &reads {
                if !seen.contains(f) && deps.iter().any(|(ds, g)| *ds == s && g.contains(r, c)) {
                    seen.insert(*f);
                    order.push(*f);
                }
            }
            i += 1;
        }
        for &(s, k) in &order {
            self.sheets[s].circular.remove(&k);
        }
        // Evaluation order: every formula after the cells it reads
        let mut state: HashMap<Node, u8> = HashMap::new();
        let mut sorted = Vec::new();
        let mut cyclic = HashSet::new();
        for &n in &order {
            visit(n, &seen, &reads, &mut state, &mut sorted, &mut cyclic, &mut Vec::new());
        }
        for n in sorted {
            if cyclic.contains(&n) {
                continue;
            }
            let Some(f) = self.sheets[n.0].cells.get(&n.1).and_then(|c| c.formula.clone()) else { continue };
            let v = eval::eval(&f, &Ctx { sheets: &self.sheets, current: n.0, cell: Some(n.1) });
            if let Some(cell) = self.sheets[n.0].cells.get_mut(&n.1) {
                cell.value = v;
            }
        }
        for (s, k) in cyclic {
            if let Some(cell) = self.sheets[s].cells.get_mut(&k) {
                cell.value = Value::Number(0.0);
            }
            self.sheets[s].circular.insert(k);
        }
        order
    }

    /* ------------------------------------------------------------ undo */

    pub fn undo_label(&self) -> Option<&str> {
        let id = *self.undo.last()?.first()?;
        self.sheets.iter().find(|s| s.id == id)?.history.undo_label()
    }

    pub fn redo_label(&self) -> Option<&str> {
        let id = *self.redo.last()?.first()?;
        self.sheets.iter().find(|s| s.id == id)?.history.redo_label()
    }

    /// Undo (or redo) the latest step. The sheet it was made on becomes the active one.
    pub fn undo(&mut self, redo: bool) -> Option<Done<Applied>> {
        loop {
            let group = if redo { self.redo.pop()? } else { self.undo.pop()? };
            let mut main = None;
            for (n, id) in group.iter().enumerate() {
                let Some(i) = self.index_of(*id) else { continue };
                let s = &mut self.sheets[i];
                let applied = if redo { s.redo() } else { s.undo() };
                if n == 0 {
                    main = applied.map(|a| (i, a));
                }
            }
            if redo { self.undo.push(group) } else { self.redo.push(group) }
            if let Some((i, applied)) = main {
                self.active = i;
                self.sheets[i].state = None;
                let dirty = self.recalc_pending();
                let recalculated = dirty.into_iter().filter(|n| n.0 == i).map(|n| n.1).collect();
                return Some(Done { out: applied, recalculated });
            }
        }
    }

    /* ------------------------------------------------------------ paste across sheets */

    /// Pastes our own copy on the active sheet. A cut moves the cells, also from another
    /// sheet, and formulas reading them follow, on every sheet (GRD-FX-011).
    pub fn paste(&mut self, clip: &Clip, sel: Range) -> Result<Done<Pasted>, String> {
        let source = clip.sheet.and_then(|id| self.index_of(id));
        // The sheet cut from was deleted meanwhile: the cells can only be copied.
        let gone = clip.sheet.is_some() && source.is_none();
        if !clip.cut || gone {
            let copy = Clip { cut: false, ..clip.clone() };
            let d = self.edit(|s| s.paste(&copy, sel));
            return d.out.map(|out| Done { out, recalculated: d.recalculated });
        }
        let before = self.push_counts();
        let src_block = clip.source();
        let target_at = sel.start;
        let (dr, dc) = (target_at.row as i64 - src_block.start.row as i64, target_at.col as i64 - src_block.start.col as i64);
        let a = self.active;
        let pasted = match source {
            Some(src) if src != a => self.move_between(clip, src, target_at)?,
            _ => self.sheets[a].paste(clip, sel)?,
        };
        let src = source.unwrap_or(a);
        let (src_name, tgt_name) = (self.sheets[src].name.clone(), self.sheets[a].name.clone());
        // Formulas on the other sheets that name the source sheet
        for (j, s) in self.sheets.iter_mut().enumerate() {
            let own = j == a;
            let moved_from_here = j == src;
            let f = |q: Option<&str>, e: &Expr| -> Option<Expr> {
                let on_source = match q {
                    Some(n) => same_sheet(n, &src_name),
                    None => moved_from_here && src != a,
                };
                if !on_source || (q.is_none() && j == a) {
                    return None;
                }
                let moved = parser::relocate_ref(e, &src_block, dr, dc)?;
                Some(if own { moved } else { Expr::OnSheet(tgt_name.clone(), Box::new(moved)) })
            };
            if src == a && j == a {
                continue; // the sheet's own cut already rewrote its formulas
            }
            s.rewrite_formulas("cut", &f);
        }
        let recalculated = self.finish_edit(&before);
        Ok(Done { out: pasted, recalculated })
    }

    /// A cut from sheet `src` pasted at `at` on the active sheet.
    fn move_between(&mut self, clip: &Clip, src: usize, at: CellRef) -> Result<Pasted, String> {
        let block = clip.source();
        let (dr, dc) = (at.row as i64 - block.start.row as i64, at.col as i64 - block.start.col as i64);
        let src_name = self.sheets[src].name.clone();
        // The moved formulas keep reading the same cells: those moved with them follow,
        // the others are now on another sheet.
        let mut moved = clip.clone();
        moved.cut = false;
        moved.src_row = at.row;
        moved.src_col = at.col;
        for cell in &mut moved.cells {
            let Some(f) = cell.input.strip_prefix('=').and_then(|f| parser::parse(f).ok()) else { continue };
            let g = parser::map_refs(&f, &|q, e| match q {
                None => Some(parser::relocate_ref(e, &block, dr, dc).unwrap_or_else(|| Expr::OnSheet(src_name.clone(), Box::new(e.clone())))),
                Some(_) => None,
            });
            cell.input = format!("={}", parser::to_text(&g));
        }
        let one = Range::new(at, at);
        let pasted = self.sheets[self.active].paste(&moved, one)?;
        let empty = Clip { cells: Vec::new(), merges: Vec::new(), cf: Vec::new(), cut: false, ..clip.clone() };
        self.sheets[src].paste(&empty, block)?;
        Ok(pasted)
    }

    /* ------------------------------------------------------------ insert and delete */

    /// Inserts or deletes cells, rows or columns on the active sheet (GRD-CEL-017); formulas
    /// on the other sheets that read it follow (GRD-FX-011). One undo step.
    pub fn restructure(&mut self, kind: super::structure::StructKind, sel: Range) -> Result<Done<Pasted>, String> {
        let before = self.push_counts();
        let a = self.active;
        let out = self.sheets[a].restructure(kind, sel)?;
        let shift = super::structure::Shift::of(kind, sel);
        let name = self.sheets[a].name.clone();
        for (j, s) in self.sheets.iter_mut().enumerate() {
            if j != a {
                s.rewrite_formulas(if shift.insert { "insert" } else { "delete" }, &|q, e| shift.formula_elsewhere(q, e, &name));
            }
        }
        self.map_chart_refs(Some(a), &|q, e| q.and_then(|_| shift.formula_elsewhere(q, e, &name)));
        if !self.names.is_empty() {
            self.map_names(&|q, e| q.and_then(|_| shift.formula_elsewhere(q, e, &name)));
            self.refresh_names();
        }
        let recalculated = self.finish_edit(&before);
        Ok(Done { out, recalculated })
    }

    /* ------------------------------------------------------------ sheets */

    /// Checks a sheet name (GRD-SHT-002). Errors: NAME_EMPTY, NAME_LONG, NAME_CHARS,
    /// NAME_QUOTE, NAME_RESERVED, NAME_TAKEN.
    pub fn check_name(&self, name: &str, except: Option<u32>) -> Result<(), String> {
        if name.trim().is_empty() {
            return Err("NAME_EMPTY".into());
        }
        if name.chars().count() > MAX_NAME {
            return Err("NAME_LONG".into());
        }
        if name.chars().any(|c| "/\\?*:[]".contains(c) || c.is_control()) {
            return Err("NAME_CHARS".into());
        }
        if name.starts_with('\'') || name.ends_with('\'') {
            return Err("NAME_QUOTE".into());
        }
        if same_sheet(name, "History") {
            return Err("NAME_RESERVED".into());
        }
        if self.sheets.iter().any(|s| Some(s.id) != except && same_sheet(&s.name, name)) {
            return Err("NAME_TAKEN".into());
        }
        Ok(())
    }

    fn free_name(&self, base: &str, mut n: usize) -> String {
        loop {
            let name = format!("{base}{n}");
            if self.check_name(&name, None).is_ok() {
                return name;
            }
            n += 1;
        }
    }

    /// Inserts a new empty sheet at `at` and makes it active. Returns its id.
    pub fn add_sheet(&mut self, at: usize) -> u32 {
        let base = self.base_name.clone();
        let name = self.free_name(&base, self.sheets.len() + 1);
        let s = self.make_sheet(&name);
        let id = s.id;
        let at = at.min(self.sheets.len());
        self.sheets.insert(at, s);
        self.active = at;
        // Formulas waiting for a sheet with this name now read it
        self.recalc_all();
        id
    }

    fn visible_count(&self) -> usize {
        self.sheets.iter().filter(|s| s.is_visible()).count()
    }

    /// The nearest visible sheet to `i` (right first), for when `i` goes away or hides.
    fn neighbour(&self, i: usize) -> usize {
        (i + 1..self.sheets.len()).chain((0..i).rev()).find(|&j| self.sheets[j].is_visible()).unwrap_or(0)
    }

    /// Deletes a sheet. References to it become #REF! (GRD-FX-011); this cannot be undone,
    /// as in the reference. Error "LAST": the only visible sheet.
    pub fn delete_sheet(&mut self, id: u32) -> Result<(), String> {
        let i = self.index(id)?;
        if self.sheets[i].is_visible() && self.visible_count() == 1 {
            return Err("LAST".into());
        }
        let keep = self.sheets[self.neighbour(i)].id;
        let name = self.sheets.remove(i).name;
        self.names.retain(|d| d.scope != Some(id));
        self.rewrite_everywhere(&|q, _| q.filter(|n| same_sheet(n, &name)).map(|_| Expr::Error(ErrorKind::Ref)));
        for list in [&mut self.undo, &mut self.redo] {
            for g in list.iter_mut() {
                g.retain(|x| *x != id);
            }
            list.retain(|g| !g.is_empty());
        }
        let active_id = if i == self.active { keep } else { self.sheets[if self.active > i { self.active - 1 } else { self.active }].id };
        self.active = self.index_of(active_id).unwrap_or(0);
        self.refresh_names();
        Ok(())
    }

    /// Renames a sheet; formulas naming it follow (GRD-SHT-002).
    pub fn rename_sheet(&mut self, id: u32, name: &str) -> Result<(), String> {
        let i = self.index(id)?;
        self.check_name(name, Some(id))?;
        let old = self.sheets[i].name.clone();
        if old == name {
            return Ok(());
        }
        let new = name.to_string();
        self.rewrite_everywhere(&|q, e| q.filter(|n| same_sheet(n, &old)).map(|_| Expr::OnSheet(new.clone(), Box::new(e.clone()))));
        self.sheets[i].name = new;
        self.refresh_names();
        Ok(())
    }

    /// Rewrites references in every formula and in the undo history (not an undoable edit).
    fn rewrite_everywhere(&mut self, f: &dyn Fn(Option<&str>, &Expr) -> Option<Expr>) {
        self.map_names(f);
        self.map_chart_refs(None, f);
        let fix = |c: &mut super::sheet::Cell| {
            if let Some(old) = &c.formula {
                let new = parser::map_refs(old, f);
                if &new != old {
                    *c = with_formula(c, new);
                }
            }
        };
        for s in &mut self.sheets {
            let keys: Vec<Key> = s.cells.iter().filter(|(_, c)| c.formula.is_some()).map(|(k, _)| *k).collect();
            for k in keys {
                let mut c = s.cells[&k].clone();
                let before = c.clone();
                fix(&mut c);
                if c != before {
                    s.place(k, Some(c));
                }
            }
            s.history.map_cells(&fix);
            // Conditional formatting formulas too
            for rule in &mut s.cf {
                for text in rule.formulas_mut() {
                    if let Ok(old) = parser::parse(text) {
                        let new = parser::map_refs(&old, f);
                        if new != old {
                            *text = parser::to_text(&new);
                        }
                    }
                }
            }
        }
    }

    /// The conditional formats shown on the cells of `area` of the active sheet.
    pub fn cf_view(&self, area: Range) -> Vec<super::condfmt::CfCell> {
        super::condfmt::evaluate(&self.sheets[self.active], &Ctx { sheets: &self.sheets, current: self.active, cell: None }, area)
    }

    /// Moves a sheet to position `to` (GRD-SHT-003).
    pub fn move_sheet(&mut self, id: u32, to: usize) -> Result<(), String> {
        let i = self.index(id)?;
        let active_id = self.sheets[self.active].id;
        let s = self.sheets.remove(i);
        let to = to.min(self.sheets.len());
        self.sheets.insert(to, s);
        self.active = self.index_of(active_id).unwrap_or(0);
        Ok(())
    }

    /// The name of a copy: "Name (2)", "Name (3)" …, shortened to fit.
    fn copy_name(&self, name: &str) -> String {
        let base = name.rsplit_once(" (").filter(|(_, n)| n.strip_suffix(')').is_some_and(|d| d.parse::<u32>().is_ok())).map(|x| x.0).unwrap_or(name);
        for n in 2.. {
            let suffix = format!(" ({n})");
            let room = MAX_NAME - suffix.chars().count();
            let candidate: String = base.chars().take(room).collect::<String>() + &suffix;
            if self.check_name(&candidate, None).is_ok() {
                return candidate;
            }
        }
        unreachable!()
    }

    /// Copies a sheet to position `to` and makes the copy active. Returns its id.
    pub fn copy_sheet(&mut self, id: u32, to: usize) -> Result<u32, String> {
        let i = self.index(id)?;
        let name = self.copy_name(&self.sheets[i].name);
        let new_id = self.next_id;
        self.next_id += 1;
        let copy = self.sheets[i].duplicate(&name, new_id);
        let to = to.min(self.sheets.len());
        self.sheets.insert(to, copy);
        self.active = to;
        self.recalc_all();
        Ok(new_id)
    }

    /// Hides or shows a sheet (GRD-SHT-004). Error "LAST": the only visible sheet.
    pub fn hide_sheet(&mut self, id: u32, hidden: bool) -> Result<(), String> {
        let i = self.index(id)?;
        if !hidden {
            self.sheets[i].state = None;
            self.active = i;
            return Ok(());
        }
        if self.sheets[i].is_visible() && self.visible_count() == 1 {
            return Err("LAST".into());
        }
        self.sheets[i].state = Some("hidden".into());
        if self.active == i {
            self.active = self.neighbour(i);
        }
        Ok(())
    }

    /// Tab color "RRGGBB", or None (GRD-SHT-005).
    pub fn color_sheet(&mut self, id: u32, color: Option<String>) -> Result<(), String> {
        let i = self.index(id)?;
        if let Some(c) = &color {
            if c.len() != 6 || !c.chars().all(|x| x.is_ascii_hexdigit()) {
                return Err(format!("bad color {c}"));
            }
        }
        self.sheets[i].tab_color = color.map(|c| c.to_ascii_uppercase());
        Ok(())
    }

    /// Shows another sheet (GRD-SHT-007).
    pub fn activate(&mut self, id: u32) -> Result<(), String> {
        let i = self.index(id)?;
        if !self.sheets[i].is_visible() {
            return Err("HIDDEN".into());
        }
        self.active = i;
        Ok(())
    }
}

fn visit(
    n: Node,
    set: &HashSet<Node>,
    reads: &HashMap<Node, Vec<(usize, Range)>>,
    state: &mut HashMap<Node, u8>,
    order: &mut Vec<Node>,
    cyclic: &mut HashSet<Node>,
    stack: &mut Vec<Node>,
) {
    match state.get(&n) {
        Some(2) => return,
        Some(1) => {
            if let Some(pos) = stack.iter().position(|x| *x == n) {
                cyclic.extend(stack[pos..].iter().copied());
            }
            return;
        }
        _ => {}
    }
    state.insert(n, 1);
    stack.push(n);
    if let Some(deps) = reads.get(&n) {
        let inputs: Vec<Node> = set.iter().copied().filter(|(s, (r, c))| deps.iter().any(|(ds, g)| ds == s && g.contains(*r, *c))).collect();
        for d in inputs {
            visit(d, set, reads, state, order, cyclic, stack);
        }
    }
    stack.pop();
    state.insert(n, 2);
    order.push(n);
}

impl Sheet {
    /// Rewrites references in this sheet's formulas as one undoable edit (cells moved by a
    /// cut on another sheet).
    pub(super) fn rewrite_formulas(&mut self, label: &str, f: &dyn Fn(Option<&str>, &Expr) -> Option<Expr>) {
        let mut changes: Vec<(Key, Expr)> = Vec::new();
        for (k, c) in &self.cells {
            if let Some(old) = &c.formula {
                let new = parser::map_refs(old, f);
                if &new != old {
                    changes.push((*k, new));
                }
            }
        }
        if changes.is_empty() {
            return;
        }
        changes.sort_by_key(|c| c.0);
        let keys: Vec<Key> = changes.iter().map(|c| c.0).collect();
        let before = self.capture(&keys);
        for (k, e) in changes {
            let cell = with_formula(&self.cells[&k], e);
            self.place(k, Some(cell));
        }
        let dirty = self.dirty_with_volatile(&keys);
        self.recalc(&dirty);
        let at = CellRef::new(keys[0].0, keys[0].1);
        self.record(label.into(), Range::new(at, at), before);
    }
}

#[cfg(test)]
mod tests {
    use super::super::sheet::a1;
    use super::*;

    fn wb() -> Workbook {
        Workbook::new("Sheet", Locale::default())
    }
    fn set(w: &mut Workbook, at: &str, input: &str) {
        let (r, c) = a1(at);
        w.edit(|s| s.set(r, c, input)).out.unwrap();
    }
    fn show(w: &Workbook, sheet: usize, at: &str) -> String {
        let (r, c) = a1(at);
        w.sheets[sheet].view(r, c).display
    }
    fn input(w: &Workbook, sheet: usize, at: &str) -> String {
        let (r, c) = a1(at);
        w.sheets[sheet].view(r, c).input
    }
    fn rg(a: &str, b: &str) -> Range {
        let (x, y) = (a1(a), a1(b));
        Range::new(CellRef::new(x.0, x.1), CellRef::new(y.0, y.1))
    }

    #[test]
    fn formulas_read_other_sheets_and_follow_changes() {
        let mut w = wb();
        w.add_sheet(1); // Sheet2, active
        set(&mut w, "A1", "=Sheet1!A1*2");
        set(&mut w, "A2", "=SUM(Sheet1!A1:A3)+'Sheet1'!B1");
        set(&mut w, "A3", "=Nowhere!A1");
        assert_eq!(show(&w, 1, "A3"), "#REF!");
        w.activate(w.sheets[0].id).unwrap();
        set(&mut w, "A1", "5");
        set(&mut w, "A2", "1");
        set(&mut w, "B1", "100");
        // a chain going back and forth between the sheets
        set(&mut w, "C1", "=Sheet2!A1+1");
        assert_eq!(show(&w, 1, "A1"), "10");
        assert_eq!(show(&w, 1, "A2"), "106");
        assert_eq!(show(&w, 0, "C1"), "11");
        let (r, c) = a1("A1");
        let d = w.edit(|s| s.set(r, c, "7"));
        assert_eq!(show(&w, 0, "C1"), "15");
        assert!(d.recalculated.contains(&a1("C1")), "cells of the active sheet changed through another sheet are redrawn");
        // A sheet created with a missing name makes the reference work
        w.add_sheet(2);
        w.rename_sheet(w.sheets[2].id, "Nowhere").unwrap();
        set(&mut w, "A1", "42");
        assert_eq!(show(&w, 1, "A3"), "42");
    }

    #[test]
    fn conditional_formats_read_other_sheets_and_follow_renames() {
        use super::super::condfmt::{CfFormat, Kind, Rule, parse_applies};
        let mut w = wb();
        set(&mut w, "A1", "5");
        set(&mut w, "A2", "50");
        w.add_sheet(1);
        set(&mut w, "B1", "10");
        w.activate(w.sheets[0].id).unwrap();
        let rule = Rule { kind: Kind::Expression { formula: "A1>Sheet2!$B$1".into() }, format: CfFormat { bold: Some(true), ..Default::default() }, ranges: parse_applies("A1:A2").unwrap(), stop: false };
        w.edit(|s| s.add_cf(rule));
        let all = parse_applies("A1:Z50").unwrap()[0];
        let at = |w: &Workbook| w.cf_view(all).iter().map(|c| CellRef::new(c.row, c.col).to_a1()).collect::<Vec<_>>();
        assert_eq!(at(&w), ["A2"]);
        w.rename_sheet(w.sheets[1].id, "Soglie").unwrap();
        assert_eq!(w.sheets[0].cf[0].kind, Kind::Expression { formula: "A1>Soglie!$B$1".into() });
        w.activate(w.sheets[1].id).unwrap();
        set(&mut w, "B1", "1");
        w.activate(w.sheets[0].id).unwrap();
        assert_eq!(at(&w), ["A1", "A2"]);
        // One undo history: the rule goes, and comes back
        w.undo(false).unwrap(); // B1 on Soglie
        w.undo(false).unwrap(); // the rule
        assert!(w.sheets[0].cf.is_empty());
        w.undo(true).unwrap();
        assert_eq!(w.sheets[0].cf.len(), 1);
    }

    #[test]
    fn cycles_across_sheets() {
        let mut w = wb();
        w.add_sheet(1);
        set(&mut w, "A1", "=Sheet1!A1+1");
        w.activate(w.sheets[0].id).unwrap();
        set(&mut w, "A1", "=Sheet2!A1+1");
        assert!(w.sheets[0].circular.contains(&a1("A1")) && w.sheets[1].circular.contains(&a1("A1")));
        set(&mut w, "A1", "3");
        assert!(w.sheets[1].circular.is_empty());
        assert_eq!(show(&w, 1, "A1"), "4");
    }

    #[test]
    fn rename_and_delete_update_formulas() {
        let mut w = wb();
        w.add_sheet(1);
        set(&mut w, "B2", "9");
        w.activate(w.sheets[0].id).unwrap();
        set(&mut w, "A1", "=Sheet2!B2+sheet2!B2");
        let id2 = w.sheets[1].id;
        w.rename_sheet(id2, "Conti 2026").unwrap();
        assert_eq!(input(&w, 0, "A1"), "='Conti 2026'!B2+'Conti 2026'!B2");
        assert_eq!(show(&w, 0, "A1"), "18");
        // The undo history follows the new name too
        set(&mut w, "A1", "1");
        w.undo(false).unwrap();
        assert_eq!(show(&w, 0, "A1"), "18");
        assert_eq!(w.rename_sheet(id2, "sheet1"), Err("NAME_TAKEN".into()));
        assert_eq!(w.rename_sheet(id2, "a/b"), Err("NAME_CHARS".into()));
        assert_eq!(w.rename_sheet(id2, "'x"), Err("NAME_QUOTE".into()));
        assert_eq!(w.rename_sheet(id2, "history"), Err("NAME_RESERVED".into()));
        assert_eq!(w.rename_sheet(id2, &"x".repeat(32)), Err("NAME_LONG".into()));
        assert_eq!(w.rename_sheet(id2, " "), Err("NAME_EMPTY".into()));
        w.delete_sheet(id2).unwrap();
        assert_eq!(input(&w, 0, "A1"), "=#REF!+#REF!");
        assert_eq!(show(&w, 0, "A1"), "#REF!");
        assert_eq!(w.delete_sheet(w.sheets[0].id), Err("LAST".into()));
    }

    #[test]
    fn one_undo_history_for_all_sheets() {
        let mut w = wb();
        set(&mut w, "A1", "1");
        w.add_sheet(1);
        set(&mut w, "A1", "2");
        w.activate(w.sheets[0].id).unwrap();
        assert_eq!(w.undo_label(), Some("typing"));
        // Undo goes back to Sheet2, where the last edit was made
        let d = w.undo(false).unwrap();
        assert_eq!(w.active, 1);
        assert_eq!(d.out.range.start.row, 0);
        assert_eq!(show(&w, 1, "A1"), "");
        w.undo(false).unwrap();
        assert_eq!(w.active, 0);
        assert_eq!(show(&w, 0, "A1"), "");
        assert!(w.undo(false).is_none());
        w.undo(true).unwrap();
        w.undo(true).unwrap();
        assert_eq!((show(&w, 0, "A1"), show(&w, 1, "A1")), ("1".into(), "2".into()));
        // A new edit on one sheet clears what other sheets could redo
        w.undo(false).unwrap();
        w.activate(w.sheets[0].id).unwrap();
        set(&mut w, "B1", "x");
        assert!(w.undo(true).is_none());
    }

    #[test]
    fn cut_to_another_sheet_moves_cells_and_readers_follow() {
        let mut w = wb();
        set(&mut w, "A1", "5");
        set(&mut w, "A2", "=A1*2");
        set(&mut w, "B1", "3");
        set(&mut w, "A3", "=B1+1");
        set(&mut w, "D1", "=A1+A2");
        w.add_sheet(1);
        set(&mut w, "Z1", "=Sheet1!A1");
        // Cut Sheet1!A1:A3, paste in Sheet2!C5
        w.activate(w.sheets[0].id).unwrap();
        let mut clip = w.sheets[0].copy(rg("A1", "A3"), true);
        clip.sheet = Some(w.sheets[0].id);
        w.activate(w.sheets[1].id).unwrap();
        w.paste(&clip, rg("C5", "C5")).unwrap();
        assert_eq!(show(&w, 0, "A1"), "");
        assert_eq!(input(&w, 1, "C5"), "5");
        assert_eq!(input(&w, 1, "C6"), "=C5*2");
        assert_eq!(input(&w, 1, "C7"), "=Sheet1!B1+1");
        assert_eq!(show(&w, 1, "C7"), "4");
        assert_eq!(input(&w, 0, "D1"), "=Sheet2!C5+Sheet2!C6");
        assert_eq!(show(&w, 0, "D1"), "15");
        assert_eq!(input(&w, 1, "Z1"), "=C5");
        // One undo puts everything back
        w.undo(false).unwrap();
        assert_eq!(w.active, 1);
        assert_eq!(input(&w, 0, "A2"), "=A1*2");
        assert_eq!(input(&w, 0, "D1"), "=A1+A2");
        assert_eq!(input(&w, 1, "Z1"), "=Sheet1!A1");
        assert_eq!(show(&w, 1, "Z1"), "5");
        assert_eq!(show(&w, 1, "C5"), "");
    }

    #[test]
    fn cut_on_one_sheet_updates_readers_on_others() {
        let mut w = wb();
        set(&mut w, "A1", "5");
        w.add_sheet(1);
        set(&mut w, "B1", "=Sheet1!A1");
        w.activate(w.sheets[0].id).unwrap();
        let mut clip = w.sheets[0].copy(rg("A1", "A1"), true);
        clip.sheet = Some(w.sheets[0].id);
        w.paste(&clip, rg("E4", "E4")).unwrap();
        assert_eq!(input(&w, 1, "B1"), "=Sheet1!E4");
        assert_eq!(show(&w, 1, "B1"), "5");
    }

    #[test]
    fn inserting_rows_updates_readers_on_other_sheets_in_one_undo_step() {
        use super::super::structure::StructKind;
        let mut w = wb();
        set(&mut w, "A3", "7");
        w.add_sheet(1);
        set(&mut w, "B1", "=Sheet1!A3*2");
        set(&mut w, "B2", "=SUM(Sheet1!A1:A5)");
        w.activate(w.sheets[0].id).unwrap();
        w.restructure(StructKind::InsertRows, rg("A1", "Z2")).unwrap();
        assert_eq!(input(&w, 1, "B1"), "=Sheet1!A5*2");
        assert_eq!(input(&w, 1, "B2"), "=SUM(Sheet1!A3:A7)");
        assert_eq!(show(&w, 1, "B1"), "14");
        w.restructure(StructKind::DeleteRows, rg("A5", "Z5")).unwrap();
        assert_eq!(input(&w, 1, "B1"), "=#REF!*2");
        w.undo(false).unwrap();
        assert_eq!(input(&w, 1, "B1"), "=Sheet1!A5*2");
        w.undo(false).unwrap();
        assert_eq!(input(&w, 1, "B1"), "=Sheet1!A3*2");
        assert_eq!(input(&w, 0, "A3"), "7");
    }

    #[test]
    fn move_copy_hide_and_names() {
        let mut w = wb();
        set(&mut w, "A1", "1");
        w.add_sheet(1);
        w.add_sheet(2);
        assert_eq!(w.sheets.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Sheet1", "Sheet2", "Sheet3"]);
        let id1 = w.sheets[0].id;
        w.move_sheet(id1, 2).unwrap();
        assert_eq!(w.sheets[2].name, "Sheet1");
        assert_eq!(w.active_sheet().name, "Sheet3");
        let c = w.copy_sheet(id1, 3).unwrap();
        assert_eq!(w.active_sheet().name, "Sheet1 (2)");
        assert_eq!(show(&w, 3, "A1"), "1");
        let c2 = w.copy_sheet(c, 4).unwrap();
        assert_eq!(w.sheets[w.index_of(c2).unwrap()].name, "Sheet1 (3)");
        let long = "x".repeat(31);
        w.rename_sheet(c2, &long).unwrap();
        w.copy_sheet(c2, 9).unwrap();
        assert_eq!(w.active_sheet().name, format!("{} (2)", "x".repeat(27)));
        // Hiding the active sheet shows a neighbour; the last visible one cannot hide
        let active = w.active_sheet().id;
        w.hide_sheet(active, true).unwrap();
        assert_ne!(w.active_sheet().id, active);
        assert_eq!(w.activate(active), Err("HIDDEN".into()));
        for s in w.sheets.clone_ids() {
            let _ = w.hide_sheet(s, true);
        }
        assert_eq!(w.sheets.iter().filter(|s| s.is_visible()).count(), 1);
        // New sheets take the first free number
        assert_eq!(w.free_name("Sheet", 2), "Sheet4");
        w.color_sheet(id1, Some("ff0000".into())).unwrap();
        assert_eq!(w.sheets[w.index_of(id1).unwrap()].tab_color.as_deref(), Some("FF0000"));
        assert!(w.color_sheet(id1, Some("red".into())).is_err());
    }

    trait Ids {
        fn clone_ids(&self) -> Vec<u32>;
    }
    impl Ids for Vec<Sheet> {
        fn clone_ids(&self) -> Vec<u32> {
            self.iter().map(|s| s.id).collect()
        }
    }
}
