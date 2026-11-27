//! Anacleth Table commands: cell editing (milestone 2b) and the document lifecycle
//! (milestone 2c): open, save, save as, recent files, close with unsaved changes.

use crate::engine::address::{CellRef, Range};
use crate::engine::sheet::{CellView, Sheet, Stats};
use crate::engine::workbook::Workbook;
use crate::files::{self, csv, xlsx};
use crate::{AppState, portable};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Instant;
use tauri::{State, WebviewWindow};

/// The open document (one per process, OQ-009).
pub struct Doc {
    pub path: Option<PathBuf>,
    /// "xlsx" or "csv": what Ctrl+S writes.
    pub format: String,
    pub csv_sep: char,
    pub dirty: bool,
    /// Why saving over the original file would lose content (GRD-IO-003).
    pub lossy: Vec<String>,
}

impl Default for Doc {
    fn default() -> Self {
        Doc { path: None, format: "xlsx".into(), csv_sep: ',', dirty: false, lossy: Vec::new() }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TableUpdate {
    sheet: String,
    cells: Vec<CellView>,
    /// A1 addresses of the cells currently in a circular reference.
    circular: Vec<String>,
    /// What Undo and Redo would do now (labels), for the buttons.
    history: HistoryInfo,
    /// The workbook's default font [name, points] (cells without their own font use it).
    default_font: Option<(String, f64)>,
    /// Column widths and row heights (GRD-FMT-011).
    dims: crate::engine::dims::DimsView,
    /// The sheet tabs, in order (GRD-UI-004), and the id of the active one.
    sheets: Vec<TabInfo>,
    active: u32,
    /// The update holds the whole active sheet (another sheet is shown, a file was opened):
    /// the interface redraws everything.
    full: bool,
    /// Conditional formats of the cells the grid shows, all of them every time (any edit can
    /// change which cells a rule formats).
    cf: Vec<crate::engine::condfmt::CfCell>,
    /// Zoom of the active sheet, percent (GRD-UI-006)
    zoom: u32,
    /// The filters of the active sheet: its AutoFilter and those of its tables (GRD-DAT-004),
    /// condition values in the locale
    filters: Vec<crate::engine::data::FilterView>,
    /// Tables of the active sheet (GRD-TBL-001) and the look of their cells in the grid
    tables: Vec<crate::engine::tables::TableView>,
    /// Charts of the active sheet with their data (GRD-CHT-001)
    charts: Vec<crate::engine::charts::ChartView>,
    table_cells: Vec<crate::engine::tables::TableCell>,
    /// Frozen rows and columns of the active sheet (GRD-DAT-015)
    freeze: Option<(u32, u32)>,
    /// Data validation areas of the active sheet (list arrows, input messages)
    validations: Vec<crate::engine::validation::RuleView>,
}

#[derive(Serialize)]
pub struct TabInfo {
    id: u32,
    name: String,
    /// "hidden" / "veryHidden" (no tab), None = visible
    state: Option<String>,
    color: Option<String>,
    /// Nothing typed or formatted: deleting it needs no confirmation.
    blank: bool,
}

#[derive(Serialize)]
pub struct HistoryInfo {
    undo: Option<String>,
    redo: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocInfo {
    path: Option<String>,
    name: Option<String>,
    format: String,
    dirty: bool,
    lossy: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenResult {
    /// Set when the CSV separator is ambiguous: nothing was loaded, the user picks one of these.
    need_separator: Option<Vec<String>>,
    update: Option<TableUpdate>,
    doc: DocInfo,
    /// Formulas this version could not read, kept as they are.
    preserved: usize,
    encoding: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveResult {
    doc: DocInfo,
    /// The author name used automatically, when the user should be told once (OQ-027 c).
    author_notice: Option<String>,
    /// CSV keeps the shown values only.
    values_only: bool,
    /// CSV keeps the active sheet only (the workbook has more).
    active_only: bool,
    backup: Option<String>,
}

fn circular_list(sheet: &Sheet) -> Vec<String> {
    let mut v: Vec<_> = sheet.circular.iter().copied().collect();
    v.sort();
    v.into_iter().map(|(r, c)| CellRef::new(r, c).to_a1()).collect()
}

/// Everything on the active sheet.
fn update_of(book: &Workbook) -> TableUpdate {
    let mut u = build_update(book, book.active_sheet().all_views());
    u.full = true;
    u
}

/// The cells an edit returned plus those recalculated meanwhile (on the active sheet), as
/// they are now.
fn make_update(book: &Workbook, cells: Vec<CellView>, recalculated: Vec<(u32, u32)>) -> TableUpdate {
    let sheet = book.active_sheet();
    let mut keys: BTreeSet<(u32, u32)> = cells.iter().map(|v| (v.row, v.col)).collect();
    keys.extend(recalculated);
    build_update(book, keys.into_iter().map(|(r, c)| sheet.view(r, c)).collect())
}

/// The area the grid shows (and a margin around it), set by the interface as it scrolls:
/// conditional formats and table looks are worked out for it only (one document per process).
static VIEW_AREA: std::sync::Mutex<(u32, u32, u32, u32)> = std::sync::Mutex::new((0, 0, 299, 39));

fn view_area() -> Range {
    let (r1, c1, r2, c2) = *VIEW_AREA.lock().unwrap();
    Range::new(CellRef::new(r1, c1), CellRef::new(r2, c2))
}

/// The sheet's limits (GRD-UI-001).
const SHEET_LIMIT: (u32, u32) = (crate::engine::address::MAX_ROWS, crate::engine::address::MAX_COLS);

fn build_update(book: &Workbook, cells: Vec<CellView>) -> TableUpdate {
    let sheet = book.active_sheet();
    let area = view_area();
    TableUpdate {
        sheet: sheet.name.clone(),
        cells,
        circular: circular_list(sheet),
        history: HistoryInfo { undo: book.undo_label().map(String::from), redo: book.redo_label().map(String::from) },
        default_font: sheet.default_font.clone(),
        dims: sheet.dims().view(),
        sheets: book.sheets.iter().map(|s| TabInfo { id: s.id, name: s.name.clone(), state: s.state.clone(), color: s.tab_color.clone(), blank: s.is_blank() }).collect(),
        active: sheet.id,
        full: false,
        cf: book.cf_view(area),
        zoom: sheet.zoom.unwrap_or(100),
        filters: sheet
            .filter_views()
            .into_iter()
            .map(|mut f| {
                for c in &mut f.columns {
                    c.1 = criteria_to_local(&c.1, sheet.locale);
                }
                f
            })
            .collect(),
        tables: sheet.table_views(),
        charts: book.chart_views(),
        table_cells: book.table_cells_view(area),
        freeze: sheet.freeze,
        validations: book.validation_views(),
    }
}

pub(crate) fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.display().to_string())
}

pub(crate) fn info(doc: &Doc) -> DocInfo {
    DocInfo {
        path: doc.path.as_ref().map(|p| p.display().to_string()),
        name: doc.path.as_deref().map(file_name),
        format: doc.format.clone(),
        dirty: doc.dirty,
        lossy: doc.lossy.clone(),
    }
}

fn set_title(window: &WebviewWindow, doc: &Doc) {
    let name = doc.path.as_deref().map(file_name).unwrap_or_else(|| "Table".into());
    let _ = window.set_title(&format!("{}{name} — Anacleth Table", if doc.dirty { "• " } else { "" }));
}

fn sep_char(s: &str) -> Option<char> {
    match s {
        "," => Some(','),
        ";" => Some(';'),
        "\t" | "tab" => Some('\t'),
        _ => None,
    }
}

pub(crate) fn remember_recent(state: &AppState, path: &Path) {
    if let Some((dir, _)) = state.data_dir.lock().unwrap().as_ref() {
        let fresh = portable::add_recent(dir, path);
        let mut s = state.settings.lock().unwrap();
        s.recent = fresh.recent;
    }
}

/* ---------------------------------------------------------------- editing */

/// Sets one cell from what the user typed; returns every cell to redraw.
#[tauri::command]
pub fn table_set(row: u32, col: u32, input: String, force: Option<bool>, state: State<AppState>, window: WebviewWindow) -> Result<TableUpdate, String> {
    let at = CellRef::new(row, col).to_a1();
    let started = Instant::now();
    let mut book = state.book.lock().unwrap();
    // Data validation (GRD-DAT-011/012): a typed constant breaking a rule gives the alert;
    // `force` = the user chose to keep it (warning, information).
    if !force.unwrap_or(false) {
        let sheet = book.active_sheet();
        let fmt = sheet.format_of(row, col).to_string();
        if let Ok(p) = crate::engine::sheet::parse_local(&input, sheet.locale, &fmt) {
            if p.formula.is_none() {
                let shown = crate::engine::numfmt::render(&p.value, p.format.as_deref().unwrap_or(&fmt), sheet.locale).text;
                if let Err(refusal) = book.validate(row, col, &p.value, &shown) {
                    log::info!("entry {input:?} in {at} breaks its validation rule ({})", refusal.style);
                    return Err(format!("INVALID:{}", serde_json::to_string(&refusal).unwrap_or_default()));
                }
            }
        }
    }
    let d = book.edit(|s| s.set(row, col, &input));
    match d.out {
        Ok(cells) => {
            // Tables: a header renames its column, typing next to a table grows it
            let tables_changed = book.table_after_typing(row, col);
            let circular = circular_list(book.active_sheet());
            log::debug!("set {at} = {:?}: {} cell(s) recalculated in {} µs", input, cells.len().max(d.recalculated.len()), started.elapsed().as_micros());
            if !circular.is_empty() {
                log::warn!("circular reference involving {}", circular.join(", "));
            }
            let update = if tables_changed { update_of(&book) } else { make_update(&book, cells, d.recalculated) };
            drop(book);
            mark_dirty(&state, &window);
            Ok(update)
        }
        Err(e) => {
            log::info!("rejected formula in {at}: {e} (input {:?})", input);
            Err(e)
        }
    }
}

/// Every non-empty cell of the sheet (used when a window opens or a file is loaded).
#[tauri::command]
pub fn table_cells(state: State<AppState>) -> TableUpdate {
    update_of(&state.book.lock().unwrap())
}

fn range_of(r1: u32, c1: u32, r2: u32, c2: u32) -> Range {
    Range::new(CellRef::new(r1, c1), CellRef::new(r2, c2))
}

fn mark_dirty(state: &AppState, window: &WebviewWindow) {
    let mut doc = state.doc.lock().unwrap();
    if !doc.dirty {
        doc.dirty = true;
        set_title(window, &doc);
    }
}

/// Applies a number format code to a range ("General" removes it) (GRD-NUM-001).
#[tauri::command]
pub fn table_format(r1: u32, c1: u32, r2: u32, c2: u32, code: String, state: State<AppState>, window: WebviewWindow) -> TableUpdate {
    let range = range_of(r1, c1, r2, c2);
    let mut book = state.book.lock().unwrap();
    let d = book.edit(|s| s.set_format(range, &code));
    log::debug!("format {}:{} = {:?}", range.start.to_a1(), range.end.to_a1(), code);
    let update = make_update(&book, d.out, d.recalculated);
    drop(book);
    mark_dirty(&state, &window);
    update
}

/// Applies font, fill or alignment changes to a range (GRD-FMT-001/003/006/007). `patch`
/// names only the fields to change, e.g. {"bold": true} or {"fill": null}.
#[tauri::command]
pub fn table_style(r1: u32, c1: u32, r2: u32, c2: u32, patch: serde_json::Map<String, serde_json::Value>, state: State<AppState>, window: WebviewWindow) -> Result<TableUpdate, String> {
    let range = range_of(r1, c1, r2, c2);
    let mut book = state.book.lock().unwrap();
    let d = book.edit(|s| s.set_style(range, &patch));
    let cells = d.out.inspect_err(|e| log::warn!("style refused: {e}"))?;
    log::debug!("style {}:{} {}", range.start.to_a1(), range.end.to_a1(), serde_json::Value::Object(patch));
    let update = make_update(&book, cells, d.recalculated);
    drop(book);
    mark_dirty(&state, &window);
    Ok(update)
}

/// Draws or removes borders with a preset (GRD-FMT-005).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn table_border(r1: u32, c1: u32, r2: u32, c2: u32, preset: String, line: String, color: Option<String>, state: State<AppState>, window: WebviewWindow) -> Result<TableUpdate, String> {
    let range = range_of(r1, c1, r2, c2);
    let mut book = state.book.lock().unwrap();
    let d = book.edit(|s| s.set_border(range, &preset, &line, color.clone()));
    let cells = d.out.inspect_err(|e| log::warn!("border refused: {e}"))?;
    log::debug!("border {}:{} {preset} {line} {:?}", range.start.to_a1(), range.end.to_a1(), color);
    let update = make_update(&book, cells, d.recalculated);
    drop(book);
    mark_dirty(&state, &window);
    Ok(update)
}

/// Sets column widths (`what` "col", file units), row heights ("row", points) or the
/// sheet's default column width ("default_col"). `size` None = default / fit the content;
/// 0 hides. For the columns or rows of the range (GRD-FMT-011).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn table_size(what: String, r1: u32, c1: u32, r2: u32, c2: u32, size: Option<f64>, state: State<AppState>, window: WebviewWindow) -> Result<TableUpdate, String> {
    let range = range_of(r1, c1, r2, c2);
    let mut book = state.book.lock().unwrap();
    book.edit(|sheet| match what.as_str() {
        "col" => sheet.set_col_width(range, size),
        "row" => sheet.set_row_height(range, size),
        "default_col" => sheet.set_default_col_width(size, range),
        _ => Err(format!("unknown size kind {what}")),
    })
    .out
    .inspect_err(|e| log::warn!("size refused: {e}"))?;
    log::debug!("{what} size {}:{} = {:?}", range.start.to_a1(), range.end.to_a1(), size);
    let update = make_update(&book, Vec::new(), Vec::new());
    drop(book);
    mark_dirty(&state, &window);
    Ok(update)
}

/// Hides or unhides the columns (`cols`) or rows of the range (GRD-FMT-012).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn table_hide(cols: bool, hidden: bool, r1: u32, c1: u32, r2: u32, c2: u32, state: State<AppState>, window: WebviewWindow) -> TableUpdate {
    let range = range_of(r1, c1, r2, c2);
    let mut book = state.book.lock().unwrap();
    book.edit(|s| s.set_hidden(range, cols, hidden));
    log::debug!("{} {} {}:{}", if hidden { "hide" } else { "unhide" }, if cols { "columns" } else { "rows" }, range.start.to_a1(), range.end.to_a1());
    let update = make_update(&book, Vec::new(), Vec::new());
    drop(book);
    mark_dirty(&state, &window);
    update
}

/// The style of a cell, for the ribbon's toggles (bold, alignment, …).
#[tauri::command]
pub fn table_style_of(row: u32, col: u32, state: State<AppState>) -> crate::engine::style::Style {
    state.book.lock().unwrap().active_sheet().style_of(row, col).cloned().unwrap_or_default()
}

/// Adds (delta 1) or removes (-1) a decimal, based on the active cell's format.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn table_decimals(r1: u32, c1: u32, r2: u32, c2: u32, row: u32, col: u32, delta: i32, state: State<AppState>, window: WebviewWindow) -> TableUpdate {
    let mut book = state.book.lock().unwrap();
    let d = book.edit(|s| s.adjust_decimals(range_of(r1, c1, r2, c2), (row, col), delta.signum()));
    log::debug!("decimals {delta:+} -> {:?}", book.active_sheet().format_of(row, col));
    let update = make_update(&book, d.out, d.recalculated);
    drop(book);
    mark_dirty(&state, &window);
    update
}

/// Clears the contents of a range (Delete key on a selection).
#[tauri::command]
pub fn table_clear(r1: u32, c1: u32, r2: u32, c2: u32, state: State<AppState>, window: WebviewWindow) -> TableUpdate {
    let range = range_of(r1, c1, r2, c2);
    let mut book = state.book.lock().unwrap();
    let d = book.edit(|s| s.clear(range));
    log::debug!("cleared {}:{}", range.start.to_a1(), range.end.to_a1());
    let update = make_update(&book, d.out, d.recalculated);
    drop(book);
    mark_dirty(&state, &window);
    update
}

/* ---------------------------------------------------------------- undo and clipboard */

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EditResult {
    update: TableUpdate,
    /// [r1, c1, r2, c2]: the cells to select afterwards
    range: [u32; 4],
    label: String,
    /// A cut was pasted: the source marquee goes away and the clip cannot be pasted again.
    cut_done: bool,
}

fn corners(g: &Range) -> [u32; 4] {
    [g.start.row, g.start.col, g.end.row, g.end.col]
}

/// Undo (`redo` false) or redo the latest edit (XCT-UND-001). Error "NOTHING" when the
/// stack is empty.
#[tauri::command]
pub fn table_undo(redo: bool, state: State<AppState>, window: WebviewWindow) -> Result<EditResult, String> {
    let mut book = state.book.lock().unwrap();
    let was = book.active_sheet().id;
    let d = book.undo(redo).ok_or("NOTHING")?;
    let applied = d.out;
    log::info!("{} {} at {}!{}", if redo { "redo" } else { "undo" }, applied.label, book.active_sheet().name, applied.range.start.to_a1());
    // Undoing an edit made on another sheet shows that sheet.
    let update = if book.active_sheet().id != was { update_of(&book) } else { make_update(&book, applied.cells, d.recalculated) };
    let out = EditResult { range: corners(&applied.range), label: applied.label, update, cut_done: false };
    drop(book);
    mark_dirty(&state, &window);
    Ok(out)
}

/// Where a copy is shared with the other Anacleth windows (one process per document), so
/// that pasting there keeps formulas and formats.
fn shared_clip_path() -> PathBuf {
    std::env::temp_dir().join(format!("anacleth-clipboard-{}.json", portable::account_name()))
}

/// Same text, ignoring the line ending style the system clipboard may have changed.
fn same_text(a: &str, b: &str) -> bool {
    a.replace("\r\n", "\n").trim_end_matches('\n') == b.replace("\r\n", "\n").trim_end_matches('\n')
}

#[derive(Serialize)]
pub struct CopyInfo {
    rows: u32,
    cols: u32,
}

// The clipboard commands are `async`, so they run off the main thread: reading text that
// this very window put on the clipboard (copied from the cell editor or the formula bar)
// needs the main thread to answer, and a blocking read there waited for itself forever.

/// Copy or cut a range (GRD-CEL-014): our own format stays here (and in a file shared with
/// the other windows), other programs get tab-separated text and an HTML table.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn table_copy(r1: u32, c1: u32, r2: u32, c2: u32, cut: bool, app: tauri::AppHandle, state: State<'_, AppState>) -> Result<CopyInfo, String> {
    use tauri_plugin_clipboard_manager::ClipboardExt;
    let range = range_of(r1, c1, r2, c2);
    let clip = {
        let book = state.book.lock().unwrap();
        let mut clip = book.active_sheet().copy(range, cut);
        clip.sheet = Some(book.active_sheet().id);
        clip
    };
    if let Err(e) = app.clipboard().write_html(clip.html.clone(), Some(clip.text.clone())) {
        log::warn!("clipboard: HTML refused ({e}), writing text only");
        app.clipboard().write_text(clip.text.clone()).map_err(|e| {
            log::error!("clipboard write failed: {e}");
            e.to_string()
        })?;
    }
    // A cut can only be pasted in this window: the others receive a copy.
    let shared = crate::engine::clipboard::Clip { cut: false, ..clip.clone() };
    if let Err(e) = serde_json::to_vec(&shared).map_err(|e| e.to_string()).and_then(|b| std::fs::write(shared_clip_path(), b).map_err(|e| e.to_string())) {
        log::warn!("clipboard: cannot share the copy with other windows: {e}");
    }
    log::info!("{} {}:{} ({} bytes of text)", if cut { "cut" } else { "copy" }, range.start.to_a1(), range.end.to_a1(), clip.text.len());
    let info = CopyInfo { rows: clip.rows, cols: clip.cols };
    *state.clip.lock().unwrap() = Some(clip);
    Ok(info)
}

/// Forgets the copy (Esc): the marquee goes away and a cut is cancelled.
#[tauri::command]
pub fn table_clip_cancel(state: State<AppState>) {
    if state.clip.lock().unwrap().take().is_some() {
        log::debug!("clipboard marquee cancelled");
    }
}

/// Our own copy, when the system clipboard still holds it (this window's, or one shared by
/// another Anacleth window).
fn own_clip(state: &AppState, text: &str) -> Option<crate::engine::clipboard::Clip> {
    let own = state.clip.lock().unwrap().clone().filter(|c| same_text(&c.text, text));
    own.or_else(|| {
        std::fs::read(shared_clip_path())
            .ok()
            .and_then(|b| serde_json::from_slice::<crate::engine::clipboard::Clip>(&b).ok())
            .filter(|c| same_text(&c.text, text))
    })
}

/// Paste onto the selection. Our own copy keeps formulas and formats; text from other
/// programs is read as typed. Errors: "EMPTY", "OUT_OF_SHEET", and "LARGE:<MB>" when text
/// from another program is over the size that needs a confirmation (OQ-027 d) and
/// `confirm_large` is false.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn table_paste(r1: u32, c1: u32, r2: u32, c2: u32, confirm_large: bool, app: tauri::AppHandle, state: State<'_, AppState>, window: WebviewWindow) -> Result<EditResult, String> {
    use tauri_plugin_clipboard_manager::ClipboardExt;
    let started = Instant::now();
    let sel = range_of(r1, c1, r2, c2);
    let text = app.clipboard().read_text().unwrap_or_default();
    if text.is_empty() {
        log::info!("paste: clipboard has no text");
        return Err("EMPTY".into());
    }
    let own = own_clip(&state, &text);
    let mut book = state.book.lock().unwrap();
    let recalculated;
    let (pasted, label, cut_done) = match own {
        Some(clip) => {
            let d = book.paste(&clip, sel)?;
            recalculated = d.recalculated;
            let r = d.out;
            if clip.cut {
                *state.clip.lock().unwrap() = None;
            }
            (r, if clip.cut { "cut" } else { "paste" }, clip.cut)
        }
        None => {
            let limit = state.settings.lock().unwrap().paste_confirm_mb as usize;
            let mb = text.len().div_ceil(1024 * 1024);
            if limit > 0 && text.len() > limit * 1024 * 1024 && !confirm_large {
                log::info!("paste: {mb} MB from another program, asking the user (limit {limit} MB)");
                return Err(format!("LARGE:{mb}"));
            }
            let preview: String = text.chars().take(300).collect();
            log::debug!("paste from another program: {} bytes, text {:?}", text.len(), preview);
            let d = book.edit(|s| s.paste_text(&text, sel.start));
            recalculated = d.recalculated;
            let pasted = d.out?;
            let now = book.active_sheet();
            let kinds: Vec<String> = pasted.cells.iter().take(12).map(|v| format!("{}{}={}", crate::engine::address::col_to_letters(v.col), v.row + 1, now.view(v.row, v.col).kind)).collect();
            log::debug!("paste from another program read as: {}", kinds.join(", "));
            (pasted, "paste", false)
        }
    };
    log::info!(
        "{label} into {}:{} ({} cell(s) redrawn) in {} ms",
        pasted.range.start.to_a1(),
        pasted.range.end.to_a1(),
        pasted.cells.len(),
        started.elapsed().as_millis()
    );
    let out = EditResult { range: corners(&pasted.range), label: label.into(), update: make_update(&book, pasted.cells, recalculated), cut_done };
    drop(book);
    mark_dirty(&state, &window);
    Ok(out)
}

/// Paste Special (GRD-CEL-015/016): what to paste, operation, skip blanks, transpose, link.
/// Text from other programs is read as typed first. Errors as `table_paste`, plus "CUT"
/// (a cut is only pasted whole).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn table_paste_special(
    r1: u32,
    c1: u32,
    r2: u32,
    c2: u32,
    options: crate::engine::clipboard::PasteSpecial,
    confirm_large: bool,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    window: WebviewWindow,
) -> Result<EditResult, String> {
    use tauri_plugin_clipboard_manager::ClipboardExt;
    let started = Instant::now();
    let sel = range_of(r1, c1, r2, c2);
    let text = app.clipboard().read_text().unwrap_or_default();
    if text.is_empty() {
        log::info!("paste special: clipboard has no text");
        return Err("EMPTY".into());
    }
    let clip = match own_clip(&state, &text) {
        Some(c) => c,
        None => {
            let limit = state.settings.lock().unwrap().paste_confirm_mb as usize;
            if limit > 0 && text.len() > limit * 1024 * 1024 && !confirm_large {
                return Err(format!("LARGE:{}", text.len().div_ceil(1024 * 1024)));
            }
            let loc = state.book.lock().unwrap().locale;
            log::debug!("paste special: {} bytes from another program", text.len());
            crate::engine::clipboard::Clip::from_text(&text, loc, sel.start)
        }
    };
    let mut book = state.book.lock().unwrap();
    let d = book.edit(|s| s.paste_special(&clip, sel, options));
    let pasted = d.out.inspect_err(|e| log::info!("paste special refused: {e}"))?;
    log::info!(
        "paste special {options:?} into {}:{} ({} cell(s) redrawn) in {} ms",
        pasted.range.start.to_a1(),
        pasted.range.end.to_a1(),
        pasted.cells.len(),
        started.elapsed().as_millis()
    );
    let label = book.undo_label().unwrap_or("paste_special").to_string();
    let out = EditResult { range: corners(&pasted.range), label, update: make_update(&book, pasted.cells, d.recalculated), cut_done: false };
    drop(book);
    mark_dirty(&state, &window);
    Ok(out)
}

/// Format Painter, first click (GRD-FMT-013): remembers the formats of the selection.
#[tauri::command]
pub fn table_painter_pick(r1: u32, c1: u32, r2: u32, c2: u32, state: State<AppState>) {
    let range = range_of(r1, c1, r2, c2);
    let clip = state.book.lock().unwrap().active_sheet().copy(range, false);
    log::info!("format painter: picked {}:{}", range.start.to_a1(), range.end.to_a1());
    *state.painter.lock().unwrap() = Some(clip);
}

/// Format Painter, the selection painted: the picked formats, tiled. "NOTHING" if none.
#[tauri::command]
pub fn table_painter_apply(r1: u32, c1: u32, r2: u32, c2: u32, state: State<AppState>, window: WebviewWindow) -> Result<EditResult, String> {
    let sel = range_of(r1, c1, r2, c2);
    let clip = state.painter.lock().unwrap().clone().ok_or("NOTHING")?;
    let mut book = state.book.lock().unwrap();
    let d = book.edit(|s| s.paint_formats(&clip, sel));
    let pasted = d.out?;
    log::info!("format painter: painted {}:{}", pasted.range.start.to_a1(), pasted.range.end.to_a1());
    let out = EditResult { range: corners(&pasted.range), label: "paint".into(), update: make_update(&book, pasted.cells, d.recalculated), cut_done: false };
    drop(book);
    mark_dirty(&state, &window);
    Ok(out)
}

/// Merge (GRD-FMT-009): `mode` center / across / cells. Errors "DATA_LOSS" (other cells
/// hold content and `discard` is false: the interface asks) and "SINGLE".
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn table_merge(r1: u32, c1: u32, r2: u32, c2: u32, mode: crate::engine::merge::MergeMode, discard: bool, state: State<AppState>, window: WebviewWindow) -> Result<EditResult, String> {
    let mut book = state.book.lock().unwrap();
    let d = book.edit(|s| s.merge(range_of(r1, c1, r2, c2), mode, discard));
    let (g, cells) = d.out.inspect_err(|e| log::info!("merge {mode:?} refused: {e}"))?;
    log::info!("merge {mode:?} {}:{}{}", g.start.to_a1(), g.end.to_a1(), if discard { " (content discarded)" } else { "" });
    let label = book.undo_label().unwrap_or("merge").to_string();
    let out = EditResult { range: corners(&g), label, update: make_update(&book, cells, d.recalculated), cut_done: false };
    drop(book);
    mark_dirty(&state, &window);
    Ok(out)
}

/// Insert or delete cells, rows or columns (GRD-CEL-017). Errors: "FULL" (content would be
/// pushed off the sheet), "MERGE" (a merged area would be split). The whole sheet is redrawn.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn table_structure(kind: crate::engine::structure::StructKind, r1: u32, c1: u32, r2: u32, c2: u32, state: State<AppState>, window: WebviewWindow) -> Result<EditResult, String> {
    let started = Instant::now();
    let mut book = state.book.lock().unwrap();
    let sel = range_of(r1, c1, r2, c2);
    let d = book.restructure(kind, sel).inspect_err(|e| log::info!("{kind:?} {}:{} refused: {e}", sel.start.to_a1(), sel.end.to_a1()))?;
    log::info!("{kind:?} {}:{} in {} ms", sel.start.to_a1(), sel.end.to_a1(), started.elapsed().as_millis());
    let label = book.undo_label().unwrap_or("insert").to_string();
    let out = EditResult { range: corners(&d.out.range), label, update: update_of(&book), cut_done: false };
    drop(book);
    mark_dirty(&state, &window);
    Ok(out)
}

/// AutoFill / Fill Down… (GRD-CEL-008, 010): `src` continued over `target`. Errors: "BAD",
/// "MERGE". `target` None = the fill handle's double-click (down as far as the next column
/// has data; "NOTHING" when it has none).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn table_fill(src: [u32; 4], target: Option<[u32; 4]>, mode: crate::engine::fill::FillMode, state: State<AppState>, window: WebviewWindow) -> Result<EditResult, String> {
    let mut book = state.book.lock().unwrap();
    let src = range_of(src[0], src[1], src[2], src[3]);
    let target = match target {
        Some(t) => range_of(t[0], t[1], t[2], t[3]),
        None => crate::engine::fill::double_click_target(book.active_sheet(), src).ok_or("NOTHING")?,
    };
    let d = book.edit(|s| s.fill(src, target, mode));
    let p = d.out.inspect_err(|e| log::info!("fill {mode:?} refused: {e}"))?;
    log::info!("fill {mode:?} {}:{} over {}:{}", src.start.to_a1(), src.end.to_a1(), target.start.to_a1(), target.end.to_a1());
    let out = EditResult { range: corners(&p.range), label: "fill".into(), update: make_update(&book, p.cells, d.recalculated), cut_done: false };
    drop(book);
    mark_dirty(&state, &window);
    Ok(out)
}

/// Clear (GRD-CEL-019): what = "all", "formats" or "contents".
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn table_clear_parts(r1: u32, c1: u32, r2: u32, c2: u32, what: String, state: State<AppState>, window: WebviewWindow) -> Result<TableUpdate, String> {
    if !["all", "formats", "contents"].contains(&what.as_str()) {
        return Err(format!("bad clear {what}"));
    }
    let range = range_of(r1, c1, r2, c2);
    let mut book = state.book.lock().unwrap();
    let d = book.edit(|s| s.clear_parts(range, &what));
    log::info!("clear {what} {}:{}", range.start.to_a1(), range.end.to_a1());
    let update = update_of(&book);
    drop(book);
    let _ = d;
    mark_dirty(&state, &window);
    Ok(update)
}

/// Zoom of the active sheet (GRD-UI-006), 10–400 %. Kept in the file; not an edit to undo.
#[tauri::command]
pub fn table_zoom(percent: u32, state: State<AppState>) -> u32 {
    let z = percent.clamp(10, 400);
    let mut book = state.book.lock().unwrap();
    let a = book.active;
    book.sheets[a].zoom = (z != 100).then_some(z);
    log::debug!("zoom {z}%");
    z
}

#[derive(Serialize)]
pub struct GoTo {
    /// The sheet to show (its id)
    sheet: u32,
    range: [u32; 4],
}

/// Go To (GRD-CEL-007) and the Name Box: "B7", "A1:C5", "Foglio2!B3", "'Il mio foglio'!A1".
/// Errors: "REF" (not a reference), "SHEET" (no such sheet), "OUTSIDE" (beyond the cells the
/// grid shows for now).
#[tauri::command]
pub fn table_goto(text: String, define: Option<[u32; 4]>, state: State<AppState>, window: WebviewWindow) -> Result<GoTo, String> {
    let mut book = state.book.lock().unwrap();
    let t = text.trim().trim_start_matches('=');
    // A defined name: go where it points; in the Name Box a new name names the selection
    if !t.contains('!') && CellRef::parse(t.split(':').next().unwrap_or("")).is_none() {
        if let Some((i, g)) = book.name_target(t) {
            if g.end.row >= SHEET_LIMIT.0 || g.end.col >= SHEET_LIMIT.1 {
                return Err("OUTSIDE".into());
            }
            return Ok(GoTo { sheet: book.sheets[i].id, range: corners(&g) });
        }
        if let Some(sel) = define {
            crate::engine::names::check(t)?;
            let g = range_of(sel[0], sel[1], sel[2], sel[3]);
            let q = crate::engine::parser::quote_sheet(&book.active_sheet().name);
            let abs = |c: CellRef| CellRef { row_abs: true, col_abs: true, ..c }.to_a1();
            let formula = if g.rows() * g.cols() == 1 { format!("{q}!{}", abs(g.start)) } else { format!("{q}!{}:{}", abs(g.start), abs(g.end)) };
            book.set_name(None, crate::engine::names::DefinedName { name: t.to_string(), scope: None, formula, comment: None, hidden: false })?;
            log::info!("name {t} defined from the Name Box");
            let sheet = book.active_sheet().id;
            drop(book);
            mark_dirty(&state, &window);
            return Ok(GoTo { sheet, range: sel });
        }
    }
    let (sheet, cells) = match t.rsplit_once('!') {
        Some((s, c)) => {
            let name = s.trim().trim_matches('\'').replace("''", "'");
            let i = book.sheets.iter().position(|x| crate::engine::parser::same_sheet(&x.name, &name)).ok_or("SHEET")?;
            (book.sheets[i].id, c)
        }
        None => (book.active_sheet().id, t),
    };
    let (a, b) = cells.split_once(':').unwrap_or((cells, cells));
    let (Some(a), Some(b)) = (CellRef::parse(a.trim()), CellRef::parse(b.trim())) else { return Err("REF".into()) };
    let g = Range::new(CellRef::new(a.row, a.col), CellRef::new(b.row, b.col));
    if g.end.row >= SHEET_LIMIT.0 || g.end.col >= SHEET_LIMIT.1 {
        return Err("OUTSIDE".into());
    }
    log::debug!("go to {}", text.trim());
    Ok(GoTo { sheet, range: corners(&g) })
}

/// Unmerge every merged area the selection touches. Error "NOTHING" when there is none.
#[tauri::command]
pub fn table_unmerge(r1: u32, c1: u32, r2: u32, c2: u32, state: State<AppState>, window: WebviewWindow) -> Result<EditResult, String> {
    let mut book = state.book.lock().unwrap();
    let d = book.edit(|s| s.unmerge(range_of(r1, c1, r2, c2)));
    let g = d.out.ok_or("NOTHING")?;
    log::info!("unmerge {}:{}", g.start.to_a1(), g.end.to_a1());
    let out = EditResult { range: corners(&g), label: "unmerge".into(), update: make_update(&book, Vec::new(), d.recalculated), cut_done: false };
    drop(book);
    mark_dirty(&state, &window);
    Ok(out)
}

/// The Format Cells dialog (GRD-FMT-014): all its changes as one undo step. Errors as
/// `table_merge` ("DATA_LOSS") or an invalid value.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn table_format_cells(r1: u32, c1: u32, r2: u32, c2: u32, spec: crate::engine::format_cells::FormatSpec, state: State<AppState>, window: WebviewWindow) -> Result<EditResult, String> {
    let mut book = state.book.lock().unwrap();
    let d = book.edit(|s| s.format_cells(range_of(r1, c1, r2, c2), &spec));
    let (g, cells) = d.out.inspect_err(|e| log::info!("format cells refused: {e}"))?;
    log::info!(
        "format cells {}:{}: number={:?} style={:?} borders={} merge={:?}",
        g.start.to_a1(),
        g.end.to_a1(),
        spec.number_format,
        spec.style,
        spec.borders.is_some(),
        spec.merge
    );
    let out = EditResult { range: corners(&g), label: "format_cells".into(), update: make_update(&book, cells, d.recalculated), cut_done: false };
    drop(book);
    mark_dirty(&state, &window);
    Ok(out)
}

/// The active cell's value shown with a number format (sample in the dialog).
#[tauri::command]
pub fn table_format_sample(row: u32, col: u32, code: String, value: Option<f64>, state: State<AppState>) -> crate::engine::numfmt::Shown {
    state.book.lock().unwrap().active_sheet().format_sample(row, col, &code, value)
}

/// Count, sum and average of a selection (status bar).
#[tauri::command]
pub fn table_stats(r1: u32, c1: u32, r2: u32, c2: u32, state: State<AppState>) -> Stats {
    state.book.lock().unwrap().active_sheet().stats(range_of(r1, c1, r2, c2))
}

/// The number format of a cell, for the ribbon (GRD-UI-002).
#[tauri::command]
pub fn table_format_of(row: u32, col: u32, state: State<AppState>) -> String {
    state.book.lock().unwrap().active_sheet().format_of(row, col).to_string()
}

/// Names of the functions the engine implements (for autocomplete and help).
#[tauri::command]
pub fn table_functions() -> Vec<&'static str> {
    crate::engine::functions::NAMES.to_vec()
}

/* ---------------------------------------------------------------- conditional formatting */

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CfList {
    rules: Vec<crate::engine::condfmt::RuleView>,
    /// For each rule: it applies to some cell of the selection (Manager › Current selection).
    in_selection: Vec<bool>,
}

/// The rules of the active sheet, as the interface edits them (GRD-FMT-027).
#[tauri::command]
pub fn table_cf_rules(r1: u32, c1: u32, r2: u32, c2: u32, state: State<AppState>) -> CfList {
    let book = state.book.lock().unwrap();
    let sel = range_of(r1, c1, r2, c2);
    let rules = book.active_sheet().cf_rules();
    CfList {
        rules: rules.iter().map(|r| r.view(book.locale)).collect(),
        in_selection: rules.iter().map(|r| r.ranges.iter().any(|g| crate::engine::merge::overlaps(g, &sel))).collect(),
    }
}

fn cf_rules_from(views: Vec<crate::engine::condfmt::RuleView>, loc: crate::engine::locale::Locale) -> Result<Vec<crate::engine::condfmt::Rule>, String> {
    views.into_iter().map(|v| crate::engine::condfmt::Rule::from_view(v, loc)).collect()
}

/// Adds a rule at the top (`rules` holds one) or, with `replace`, replaces the whole list
/// (Rules Manager). One undo step. Errors: APPLIES, VALUE, FORMULA, RANK.
#[tauri::command]
pub fn table_cf_set(rules: Vec<crate::engine::condfmt::RuleView>, replace: bool, state: State<AppState>, window: WebviewWindow) -> Result<TableUpdate, String> {
    let mut book = state.book.lock().unwrap();
    let mut parsed = cf_rules_from(rules, book.locale).inspect_err(|e| log::info!("conditional formatting refused: {e}"))?;
    let n = parsed.len();
    if replace {
        book.edit(|s| s.set_cf(parsed, "cf_manage"));
    } else {
        let Some(rule) = parsed.pop() else { return Err("VALUE".into()) };
        log::info!("conditional formatting: new rule {:?} on {}", rule.kind, crate::engine::condfmt::applies_text(&rule.ranges, book.locale));
        book.edit(|s| s.add_cf(rule));
    }
    if replace {
        log::info!("conditional formatting: {n} rule(s) set by the manager");
    }
    let update = make_update(&book, Vec::new(), Vec::new());
    drop(book);
    mark_dirty(&state, &window);
    Ok(update)
}

/// Clear Rules from the selected cells, or (`all`) from the entire sheet (GRD-FMT-028).
/// Error "NOTHING" when no rule was touched.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn table_cf_clear(r1: u32, c1: u32, r2: u32, c2: u32, all: bool, state: State<AppState>, window: WebviewWindow) -> Result<TableUpdate, String> {
    let mut book = state.book.lock().unwrap();
    let area = if all { None } else { Some(range_of(r1, c1, r2, c2)) };
    if !book.edit(|s| s.clear_cf(area)).out {
        return Err("NOTHING".into());
    }
    log::info!("conditional formatting cleared from {}", if all { "the sheet".to_string() } else { format!("{}:{}", CellRef::new(r1, c1).to_a1(), CellRef::new(r2, c2).to_a1()) });
    let update = make_update(&book, Vec::new(), Vec::new());
    drop(book);
    mark_dirty(&state, &window);
    Ok(update)
}

/* ---------------------------------------------------------------- sheets */

/// What to do with the sheets (GRD-SHT-001…005, 007).
#[derive(Deserialize, Debug)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum SheetOp {
    Activate { id: u32 },
    Add { at: usize },
    Delete { id: u32 },
    Rename { id: u32, name: String },
    Move { id: u32, to: usize },
    Copy { id: u32, to: usize },
    Hide { id: u32, hidden: bool },
    Color { id: u32, color: Option<String> },
}

/// Changes the sheets; returns the whole active sheet. Errors the interface explains:
/// "LAST" (the only visible sheet), "HIDDEN", NAME_* (see `Workbook::check_name`).
#[tauri::command]
pub fn table_sheet(op: SheetOp, state: State<AppState>, window: WebviewWindow) -> Result<TableUpdate, String> {
    let mut book = state.book.lock().unwrap();
    let name_of = |b: &Workbook, id: u32| b.index_of(id).map(|i| b.sheets[i].name.clone()).unwrap_or_default();
    let what = format!("{op:?}");
    let before = match &op {
        SheetOp::Activate { id } | SheetOp::Delete { id } | SheetOp::Rename { id, .. } | SheetOp::Move { id, .. } | SheetOp::Copy { id, .. } | SheetOp::Hide { id, .. } | SheetOp::Color { id, .. } => name_of(&book, *id),
        SheetOp::Add { .. } => String::new(),
    };
    let changes_doc = !matches!(op, SheetOp::Activate { .. });
    let result = match op {
        SheetOp::Activate { id } => book.activate(id),
        SheetOp::Add { at } => {
            book.add_sheet(at);
            Ok(())
        }
        SheetOp::Delete { id } => book.delete_sheet(id),
        SheetOp::Rename { id, name } => book.rename_sheet(id, &name),
        SheetOp::Move { id, to } => book.move_sheet(id, to),
        SheetOp::Copy { id, to } => book.copy_sheet(id, to).map(|_| ()),
        SheetOp::Hide { id, hidden } => book.hide_sheet(id, hidden),
        SheetOp::Color { id, color } => book.color_sheet(id, color),
    };
    if let Err(e) = result {
        log::info!("sheet {what} on {before:?} refused: {e}");
        return Err(e);
    }
    let names: Vec<&str> = book.sheets.iter().map(|s| s.name.as_str()).collect();
    log::info!("sheet {what} on {before:?}: sheets now {names:?}, active {:?}", book.active_sheet().name);
    let update = update_of(&book);
    drop(book);
    if changes_doc {
        mark_dirty(&state, &window);
    }
    Ok(update)
}

/* ---------------------------------------------------------------- documents */

#[tauri::command]
pub fn doc_info(state: State<AppState>) -> DocInfo {
    info(&state.doc.lock().unwrap())
}

/// True when this window holds an untouched new sheet, so a file can open here instead of
/// in a new window.
#[tauri::command]
pub fn doc_is_blank(state: State<AppState>) -> bool {
    let doc = state.doc.lock().unwrap();
    doc.path.is_none() && !doc.dirty && state.book.lock().unwrap().is_blank()
}

/// Loads a file into this window. `sep` answers a previous `need_separator`.
#[tauri::command]
pub fn table_open(path: String, sep: Option<String>, state: State<AppState>, window: WebviewWindow) -> Result<OpenResult, String> {
    let started = Instant::now();
    let p = PathBuf::from(&path);
    let ext = files::extension(&p);
    enum Content {
        Xlsx(xlsx::Loaded),
        Csv(Vec<(u32, u32, String)>),
    }
    let (content, lossy, encoding, format, csv_sep) = match ext.as_str() {
        "xlsx" | "xlsm" => {
            let mut loaded = xlsx::read(&p).inspect_err(|e| log::error!("open {}: {e}", p.display()))?;
            let lossy = std::mem::take(&mut loaded.lossy);
            (Content::Xlsx(loaded), lossy, None, "xlsx", ',')
        }
        "csv" | "txt" | "tsv" => {
            let bytes = std::fs::read(&p).map_err(|e| {
                log::error!("open {}: {e}", p.display());
                e.to_string()
            })?;
            let (text, enc) = csv::decode(&bytes);
            let chosen = match sep.as_deref().and_then(sep_char) {
                Some(c) => c,
                None if ext == "tsv" => '\t',
                None => match csv::detect(&text) {
                    csv::Detect::Found(c) => c,
                    csv::Detect::Ambiguous(options) => {
                        log::info!("open {}: separator ambiguous among {:?}, asking the user", p.display(), options);
                        return Ok(OpenResult {
                            need_separator: Some(options.iter().map(|c| c.to_string()).collect()),
                            update: None,
                            doc: info(&state.doc.lock().unwrap()),
                            preserved: 0,
                            encoding: Some(enc.into()),
                        });
                    }
                },
            };
            let rows = csv::parse(&text, chosen);
            log::debug!("csv {}: {} row(s), separator {:?}, {enc}", p.display(), rows.len(), chosen);
            (Content::Csv(csv::to_fields(rows)), Vec::new(), Some(enc.to_string()), "csv", chosen)
        }
        _ => return Err(format!("unsupported file type: .{ext}")),
    };
    let mut book = state.book.lock().unwrap();
    // CSV holds text as people type it, so it is read in the locale (as the reference does).
    let (count, preserved) = match content {
        Content::Xlsx(loaded) => {
            let n: usize = loaded.sheets.iter().map(|s| s.entries.len()).sum();
            for s in &loaded.sheets {
                log::debug!("sheet {:?}: {} cell(s), {} styled, state {:?}", s.name, s.entries.len(), s.styles.len(), s.state);
            }
            log::debug!("{} sheet(s), active {}, default font {:?}", loaded.sheets.len(), loaded.active, loaded.default_font);
            let preserved = xlsx::into_workbook(&mut book, loaded);
            (n, preserved)
        }
        Content::Csv(fields) => {
            let n = fields.len();
            // The sheet is named after the file, as the reference does.
            let stem: String = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let mut name: String = stem.chars().map(|c| if "/\\?*:[]".contains(c) { '_' } else { c }).take(crate::engine::workbook::MAX_NAME).collect();
            name = name.trim_matches('\'').to_string();
            if book.check_name(&name, None).is_err() && name.trim().is_empty() {
                name = format!("{}1", book.base_name);
            }
            let mut sheet = book.make_sheet(&name);
            sheet.load_local(fields);
            book.replace(vec![sheet], 0);
            (n, 0)
        }
    };
    let mut doc = state.doc.lock().unwrap();
    *doc = Doc { path: Some(p.clone()), format: format.into(), csv_sep, dirty: false, lossy };
    log::info!(
        "opened {} ({format}, {count} cell(s), {preserved} formula(s) kept as text) in {} ms",
        p.display(),
        started.elapsed().as_millis()
    );
    if !doc.lossy.is_empty() {
        log::warn!("{} cannot be saved back without losses: {}", p.display(), doc.lossy.join("; "));
    }
    set_title(&window, &doc);
    let result = OpenResult { need_separator: None, update: Some(update_of(&book)), doc: info(&doc), preserved, encoding };
    drop(doc);
    drop(book);
    remember_recent(&state, &p);
    Ok(result)
}

/// Saves to `path` (Save As) or to the current file (Save).
/// Errors the interface handles: "NEED_PATH" (untitled: ask for a name) and "LOSSY"
/// (the original has content this version drops: ask before overwriting).
#[tauri::command]
pub fn table_save(path: Option<String>, allow_lossy: bool, state: State<AppState>, window: WebviewWindow) -> Result<SaveResult, String> {
    let started = Instant::now();
    let (target, same_file) = {
        let doc = state.doc.lock().unwrap();
        match path {
            Some(p) => {
                let mut t = PathBuf::from(p);
                if !matches!(files::extension(&t).as_str(), "xlsx" | "csv") {
                    let mut s = t.into_os_string();
                    s.push(".xlsx");
                    t = PathBuf::from(s);
                }
                let same = doc.path.as_ref() == Some(&t);
                (t, same)
            }
            None => (doc.path.clone().ok_or("NEED_PATH")?, true),
        }
    };
    {
        let doc = state.doc.lock().unwrap();
        if same_file && !doc.lossy.is_empty() && !allow_lossy {
            return Err("LOSSY".into());
        }
    }
    let format = files::extension(&target);
    let (author, author_notice, backup) = save_context(&state, &target);

    let book = state.book.lock().unwrap();
    let sheet = book.active_sheet();
    let csv_sep = {
        let doc = state.doc.lock().unwrap();
        // A workbook saved as CSV for the first time uses the locale's list separator.
        if doc.format == "csv" { doc.csv_sep } else if sheet.locale.decimal == ',' { ';' } else { ',' }
    };
    // CSV holds one sheet: the active one (as the reference does).
    let active_only = format == "csv" && book.sheets.len() > 1;
    let result = if format == "csv" {
        let shown: Vec<_> = sheet.all_views().into_iter().map(|v| (v.row, v.col, v.display)).collect();
        let text = csv::write(&shown, csv_sep);
        files::safe_write(&target, |tmp| std::fs::write(tmp, text.as_bytes()).map_err(|e| e.to_string()))
    } else {
        let mut out: Vec<xlsx::SheetOut> = book.sheets.iter().map(xlsx::SheetOut::of).collect();
        // Charts carry the current values of their references
        for (o, charts) in out.iter_mut().zip(book.chart_caches()) {
            o.dims.charts = charts;
        }
        let default_font = sheet.default_font.clone();
        let active = book.active;
        // Names with the index of their sheet in the file
        let props = book.props.clone();
        let names: Vec<crate::engine::names::DefinedName> = book.names.iter().map(|d| crate::engine::names::DefinedName { scope: d.scope.and_then(|id| book.index_of(id)).map(|i| i as u32), ..d.clone() }).collect();
        files::safe_write(&target, |tmp| xlsx::write(tmp, &out, &xlsx::WriteInfo { props: props.clone(), names: names.clone(), author: &author, default_font: default_font.as_ref(), active }))
    };
    drop(book);
    if let Err(e) = result {
        log::error!("save {}: {e}", target.display());
        return Err(e);
    }

    let mut doc = state.doc.lock().unwrap();
    doc.path = Some(target.clone());
    if format == "csv" {
        doc.csv_sep = csv_sep;
    }
    doc.format = if format == "csv" { "csv".into() } else { "xlsx".into() };
    doc.dirty = false;
    doc.lossy.clear();
    log::info!(
        "saved {} ({}) in {} ms{}",
        target.display(),
        doc.format,
        started.elapsed().as_millis(),
        backup.as_deref().map(|b| format!(", previous version copied to {b}")).unwrap_or_default()
    );
    set_title(&window, &doc);
    let out = SaveResult { doc: info(&doc), author_notice, values_only: doc.format == "csv", active_only, backup };
    drop(doc);
    remember_recent(&state, &target);
    Ok(out)
}

/// Who saves and the backup of the previous version, as both editors need them before
/// writing a file (OQ-027 c, e): the author name (the account name when the setting is
/// empty, with a one-time notice) and the backup copy made, if the option is on.
pub(crate) fn save_context(state: &AppState, target: &Path) -> (String, Option<String>, Option<String>) {
    let data_dir = state.data_dir.lock().unwrap().as_ref().map(|(p, _)| p.clone());
    // Read fresh: the author or the backup option may have changed in the launcher meanwhile.
    let mut settings = match &data_dir {
        Some(dir) => portable::load_settings(Some(dir)),
        None => state.settings.lock().unwrap().clone(),
    };

    let mut author_notice = None;
    let author = if settings.author.trim().is_empty() {
        let name = portable::account_name();
        if !settings.author_notice_shown {
            author_notice = Some(name.clone());
            settings.author_notice_shown = true;
            if let Some(dir) = &data_dir {
                let mut on_disk = portable::load_settings(Some(dir));
                on_disk.author_notice_shown = true;
                let _ = portable::save_settings(dir, &on_disk);
            }
            state.settings.lock().unwrap().author_notice_shown = true;
        }
        name
    } else {
        settings.author.trim().to_string()
    };

    let backup = match (&data_dir, settings.backup_on_save) {
        (Some(dir), true) => files::backup_previous(&target, dir).map(|b| b.display().to_string()),
        _ => None,
    };

    (author, author_notice, backup)
}

/* ---------------------------------------------------------------- dialogs and windows */

// The file dialogs are `async` commands so they run off the main thread: a blocking dialog
// on the main thread waits for the event loop that should draw it, and the window freezes.

#[tauri::command]
pub async fn pick_open_file(app: tauri::AppHandle, kind: String) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    let d = app.dialog().file();
    let d = match kind.as_str() {
        "table" => d.add_filter("Anacleth Table", &["xlsx", "xlsm", "csv", "tsv", "txt"]).add_filter("Excel", &["xlsx", "xlsm"]).add_filter("CSV", &["csv", "tsv", "txt"]),
        "scribe" => d
            .add_filter("Anacleth Scribe", &["docx", "docm", "dotx", "dotm", "txt"])
            .add_filter("Word", &["docx", "docm", "dotx", "dotm"])
            .add_filter("Text", &["txt"]),
        _ => d,
    };
    let picked = d.blocking_pick_file().and_then(|p| p.into_path().ok()).map(|p| p.display().to_string());
    log::debug!("open dialog: {}", picked.as_deref().unwrap_or("cancelled"));
    picked
}

#[tauri::command]
pub async fn pick_save_file(app: tauri::AppHandle, suggested: String, format: String) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    let d = app.dialog().file().set_file_name(&suggested);
    // The chosen format's filter first (the dialog starts with it)
    let d = if matches!(format.as_str(), "docx" | "docm" | "dotx" | "txt") {
        let all: [(&str, &str); 4] = [("docx", "Word"), ("docm", "Word (macro)"), ("dotx", "Word template"), ("txt", "Text")];
        let mut d = d;
        for (ext, label) in all.iter().filter(|(e, _)| *e == format).chain(all.iter().filter(|(e, _)| *e != format)) {
            d = d.add_filter(*label, &[*ext]);
        }
        d
    } else if format == "csv" {
        d.add_filter("CSV (UTF-8)", &["csv"]).add_filter("Excel", &["xlsx"])
    } else {
        d.add_filter("Excel", &["xlsx"]).add_filter("CSV (UTF-8)", &["csv"])
    };
    let picked = d.blocking_save_file().and_then(|p| p.into_path().ok()).map(|p| p.display().to_string());
    log::debug!("save dialog: {}", picked.as_deref().unwrap_or("cancelled"));
    picked
}

#[derive(Serialize)]
pub struct RecentItem {
    path: String,
    name: String,
    app: Option<String>,
    exists: bool,
}

/// The recent files list (most recent first), read fresh from disk.
#[tauri::command]
pub fn recent_files(state: State<AppState>) -> Vec<RecentItem> {
    let dir = state.data_dir.lock().unwrap().as_ref().map(|(p, _)| p.clone());
    let s = portable::load_settings(dir.as_deref());
    s.recent
        .into_iter()
        .take(s.recent_max)
        .map(|f| {
            let p = PathBuf::from(&f);
            RecentItem {
                name: file_name(&p),
                app: crate::app_for_file(&f),
                exists: p.exists(),
                path: f,
            }
        })
        .collect()
}

/// Closes this window for good (after the interface handled unsaved changes).
#[tauri::command]
pub fn close_window(window: WebviewWindow, state: State<AppState>) {
    let doc = state.doc.lock().unwrap();
    if doc.dirty {
        log::info!("closing with unsaved changes discarded by the user");
    }
    drop(doc);
    let _ = window.destroy();
}

/* ---------------------------------------------------------------- sort, filter, find */

use crate::engine::data::{Criteria, SortScope};
use crate::engine::find::FindOpts;
use crate::engine::locale::Locale;
use crate::engine::value::Value;

/// Condition values: what the user typed (numbers in the locale) <-> invariant.
fn criteria_map(c: &Criteria, f: &dyn Fn(&str) -> String) -> Criteria {
    match c {
        Criteria::Custom { and, conds } => Criteria::Custom {
            and: *and,
            conds: conds.iter().map(|x| crate::engine::data::Cond { op: x.op.clone(), value: f(&x.value) }).collect(),
        },
        other => other.clone(),
    }
}

fn criteria_to_local(c: &Criteria, loc: Locale) -> Criteria {
    criteria_map(c, &|v| match crate::engine::eval::parse_invariant_number(v.trim()) {
        Some(n) => crate::engine::numfmt::general(n, loc),
        None => v.to_string(),
    })
}

fn criteria_to_invariant(c: &Criteria, loc: Locale) -> Criteria {
    criteria_map(c, &|v| match crate::engine::sheet::parse_local(v.trim(), loc, "") {
        Ok(p) if p.formula.is_none() => match p.value {
            Value::Number(n) => format!("{n}"),
            _ => v.to_string(),
        },
        _ => v.to_string(),
    })
}

/// Sort A→Z / Z→A by the active cell's column (GRD-DAT-001). Errors: "ASK" (data beside a
/// partial selection: expand or not, then `scope`), "EMPTY", "MERGE".
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn table_sort(r1: u32, c1: u32, r2: u32, c2: u32, row: u32, col: u32, descending: bool, scope: SortScope, state: State<AppState>, window: WebviewWindow) -> Result<EditResult, String> {
    let mut book = state.book.lock().unwrap();
    let sel = range_of(r1, c1, r2, c2);
    let (g, header) = book.active_sheet().sort_target(sel, (row, col), scope).inspect_err(|e| log::info!("sort {}:{} refused: {e}", sel.start.to_a1(), sel.end.to_a1()))?;
    let d = book.edit(|s| s.sort(g, col, descending, header));
    let p = d.out.inspect_err(|e| log::info!("sort {}:{} refused: {e}", g.start.to_a1(), g.end.to_a1()))?;
    log::info!("sort {}:{} by column {} {} (header: {header})", g.start.to_a1(), g.end.to_a1(), crate::engine::address::col_to_letters(col), if descending { "descending" } else { "ascending" });
    let out = EditResult { range: corners(&p.range), label: "sort".into(), update: make_update(&book, p.cells, d.recalculated), cut_done: false };
    drop(book);
    mark_dirty(&state, &window);
    Ok(out)
}

/// AutoFilter commands (GRD-DAT-004/007): action "toggle" (on the selection or its region),
/// "clear" (all criteria), "reapply". Errors: "EMPTY", "NO_FILTER".
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn table_filter(action: String, r1: u32, c1: u32, r2: u32, c2: u32, state: State<AppState>, window: WebviewWindow) -> Result<TableUpdate, String> {
    let mut book = state.book.lock().unwrap();
    let sel = range_of(r1, c1, r2, c2);
    let d = book.edit(|s| match action.as_str() {
        "toggle" => s.toggle_filter(sel).map(|_| ()),
        "clear" => s.clear_filter((sel.start.row, sel.start.col)),
        "reapply" => s.reapply_filter((sel.start.row, sel.start.col)),
        _ => Err(format!("bad filter action {action}")),
    });
    d.out.inspect_err(|e| log::info!("filter {action} refused: {e}"))?;
    log::info!("filter {action}: {:?}", book.active_sheet().filter().map(|f| (f.range.start.to_a1(), f.range.end.to_a1(), f.columns.len())));
    let update = make_update(&book, Vec::new(), d.recalculated);
    drop(book);
    mark_dirty(&state, &window);
    Ok(update)
}

/// The checklist of a filter drop-down (column `col`).
#[tauri::command]
pub fn table_filter_list(row: u32, col: u32, state: State<AppState>) -> Result<crate::engine::data::ColumnList, String> {
    let book = state.book.lock().unwrap();
    let sheet = book.active_sheet();
    let mut list = sheet.filter_list(row, col)?;
    list.criteria = list.criteria.map(|c| criteria_to_local(&c, sheet.locale));
    Ok(list)
}

/// Sets (or with None clears) a column's criteria. Error "NOTHING_CHECKED".
#[tauri::command]
pub fn table_filter_set(row: u32, col: u32, criteria: Option<Criteria>, state: State<AppState>, window: WebviewWindow) -> Result<TableUpdate, String> {
    let mut book = state.book.lock().unwrap();
    let loc = book.active_sheet().locale;
    let criteria = criteria.map(|c| criteria_to_invariant(&c, loc));
    log::info!("filter column {}: {criteria:?}", crate::engine::address::col_to_letters(col));
    let d = book.edit(|s| s.set_filter_column(row, col, criteria));
    d.out.inspect_err(|e| log::info!("filter refused: {e}"))?;
    let update = make_update(&book, Vec::new(), d.recalculated);
    drop(book);
    mark_dirty(&state, &window);
    Ok(update)
}

/// Freeze panes (GRD-DAT-015): rows above and columns left of the given cell; 0, 0
/// unfreezes. A view setting, kept in the file, not an edit to undo.
#[tauri::command]
pub fn table_freeze(rows: u32, cols: u32, state: State<AppState>) -> Option<(u32, u32)> {
    let mut book = state.book.lock().unwrap();
    let a = book.active;
    book.sheets[a].set_freeze(rows.min(SHEET_LIMIT.0 - 1), cols.min(SHEET_LIMIT.1 - 1));
    log::info!("freeze {:?}", book.sheets[a].freeze);
    book.sheets[a].freeze
}

/// Find All (GRD-DAT-014): every match in search order.
#[tauri::command]
pub fn table_find(opts: FindOpts, state: State<AppState>) -> Vec<crate::engine::find::Found> {
    let book = state.book.lock().unwrap();
    let found = book.find(&opts);
    log::debug!("find {:?}: {} match(es)", opts.what, found.len());
    found
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplaceResult {
    update: TableUpdate,
    count: usize,
    refused: usize,
}

/// Replace in one cell (`only` = [sheet id, row, col]) or Replace All. One undo step.
#[tauri::command]
pub fn table_replace(opts: FindOpts, with: String, only: Option<[u32; 3]>, state: State<AppState>, window: WebviewWindow) -> ReplaceResult {
    let mut book = state.book.lock().unwrap();
    let d = book.replace_text(&opts, &with, only.map(|o| (o[0], o[1], o[2])));
    log::info!("replace {:?} with {:?}: {} cell(s), {} refused", opts.what, with, d.out.count, d.out.refused);
    let (count, refused) = (d.out.count, d.out.refused);
    let update = make_update(&book, d.out.cells, d.recalculated);
    drop(book);
    if count > 0 {
        mark_dirty(&state, &window);
    }
    ReplaceResult { update, count, refused }
}

/* ---------------------------------------------------------------- names, functions, validation */

use crate::engine::names::{DefinedName, NameView};
use crate::engine::validation::Validation;

/// The names the Name Manager lists (GRD-FX-014).
#[tauri::command]
pub fn table_names(state: State<AppState>) -> Vec<NameView> {
    state.book.lock().unwrap().name_views()
}

/// Adds or changes a name; `refers` is in the locale ("=Foglio1!$A$1:$B$4", "=0,22").
/// `old` = [name, scope] being edited. Errors: NAME_EMPTY, NAME_LONG, NAME_CHARS, NAME_REF,
/// NAME_TAKEN, REFERS_BAD.
#[tauri::command]
pub fn table_name_set(old: Option<(String, Option<u32>)>, name: String, scope: Option<u32>, refers: String, comment: Option<String>, state: State<AppState>, window: WebviewWindow) -> Result<TableUpdate, String> {
    let mut book = state.book.lock().unwrap();
    let loc = book.locale;
    let text = refers.trim();
    let text = text.strip_prefix('=').unwrap_or(text);
    let formula = crate::engine::locale::formula_to_invariant(text, loc);
    let def = DefinedName { name: name.trim().to_string(), scope, formula, comment: comment.filter(|c| !c.trim().is_empty()), hidden: false };
    book.set_name(old.as_ref().map(|(n, s)| (n.as_str(), *s)), def).inspect_err(|e| log::info!("name {name:?} refused: {e}"))?;
    log::info!("name {name} = {refers}");
    let update = update_of(&book);
    drop(book);
    mark_dirty(&state, &window);
    Ok(update)
}

#[tauri::command]
pub fn table_name_delete(name: String, scope: Option<u32>, state: State<AppState>, window: WebviewWindow) -> Result<TableUpdate, String> {
    let mut book = state.book.lock().unwrap();
    book.delete_name(&name, scope)?;
    log::info!("name {name} deleted");
    let update = update_of(&book);
    drop(book);
    mark_dirty(&state, &window);
    Ok(update)
}

/// Create from Selection (GRD-FX-015): names from the labels in the top row, left column…
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn table_names_from_selection(r1: u32, c1: u32, r2: u32, c2: u32, top: bool, left: bool, bottom: bool, right: bool, state: State<AppState>, window: WebviewWindow) -> Result<Vec<String>, String> {
    let mut book = state.book.lock().unwrap();
    let made = book.names_from_selection(range_of(r1, c1, r2, c2), top, left, bottom, right);
    log::info!("{} name(s) created from the selection: {}", made.len(), made.join(", "));
    drop(book);
    if !made.is_empty() {
        mark_dirty(&state, &window);
    }
    Ok(made)
}

/// The value of a formula (in the locale, with or without "=") on the active sheet, as
/// text: for the Function Arguments dialog (GRD-FX-044). Error "BAD": cannot be read.
#[tauri::command]
pub fn table_eval(formula: String, state: State<AppState>) -> Result<String, String> {
    let book = state.book.lock().unwrap();
    let text = formula.trim();
    let text = text.strip_prefix('=').unwrap_or(text);
    if text.is_empty() {
        return Ok(String::new());
    }
    let inv = crate::engine::locale::formula_to_invariant(text, book.locale);
    crate::engine::parser::parse(&inv).map_err(|_| "BAD".to_string())?;
    Ok(book.eval_text(book.active, &inv))
}

/// The validation rule at a cell, with its formulas in the locale ("=$A$1:$A$5", "10",
/// "sì;no" for a written list).
#[tauri::command]
pub fn table_validation_get(row: u32, col: u32, state: State<AppState>) -> Option<Validation> {
    let book = state.book.lock().unwrap();
    let loc = book.locale;
    let mut v = book.validation_at(row, col)?;
    let local = |f: &str, list: bool| -> String {
        if f.is_empty() {
            return String::new();
        }
        match crate::engine::parser::parse(f) {
            Ok(crate::engine::parser::Expr::Text(t)) if list => t.split(',').map(str::trim).collect::<Vec<_>>().join(&loc.arg_sep.to_string()),
            Ok(crate::engine::parser::Expr::Number(n)) => crate::engine::numfmt::general(n, loc),
            _ => format!("={}", crate::engine::locale::formula_to_local(f, loc)),
        }
    };
    let list = v.kind == "list";
    v.f1 = local(&v.f1, list);
    v.f2 = local(&v.f2, false);
    Some(v)
}

/// Puts a validation rule on the selection, or removes it (None). Limits in the locale as
/// `table_validation_get` gives them; dates and times may be typed as such. Error "BAD".
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn table_validation_set(r1: u32, c1: u32, r2: u32, c2: u32, rule: Option<Validation>, state: State<AppState>, window: WebviewWindow) -> Result<TableUpdate, String> {
    let mut book = state.book.lock().unwrap();
    let loc = book.locale;
    let inv = |f: &str, list: bool| -> Result<String, String> {
        let t = f.trim();
        if t.is_empty() {
            return Ok(String::new());
        }
        if let Some(formula) = t.strip_prefix('=') {
            let x = crate::engine::locale::formula_to_invariant(formula, loc);
            crate::engine::parser::parse(&x).map_err(|_| "BAD".to_string())?;
            return Ok(x);
        }
        if list {
            let items: Vec<&str> = t.split(loc.arg_sep).map(str::trim).collect();
            return Ok(format!("\"{}\"", items.join(",").replace('"', "\"\"")));
        }
        match crate::engine::sheet::parse_local(t, loc, "") {
            Ok(p) => match p.value {
                Value::Number(n) => Ok(format!("{n}")),
                _ => Err("BAD".into()),
            },
            Err(_) => Err("BAD".into()),
        }
    };
    let rule = match rule {
        Some(mut v) => {
            let list = v.kind == "list";
            if v.kind != "any" && v.f1.trim().is_empty() {
                return Err("EMPTY".into());
            }
            v.f1 = inv(&v.f1, list)?;
            v.f2 = if matches!(v.op.as_str(), "between" | "notBetween") && !list && v.kind != "custom" { inv(&v.f2, false)? } else { String::new() };
            if matches!(v.op.as_str(), "between" | "notBetween") && !matches!(v.kind.as_str(), "any" | "list" | "custom") && v.f2.is_empty() {
                return Err("EMPTY".into());
            }
            Some(v)
        }
        None => None,
    };
    let g = range_of(r1, c1, r2, c2);
    log::info!("validation {}:{} = {rule:?}", g.start.to_a1(), g.end.to_a1());
    let d = book.edit(|s| s.set_validation(g, rule));
    d.out?;
    let update = make_update(&book, Vec::new(), d.recalculated);
    drop(book);
    mark_dirty(&state, &window);
    Ok(update)
}

/// The items of the drop-down list at a cell.
#[tauri::command]
pub fn table_validation_list(row: u32, col: u32, state: State<AppState>) -> Vec<String> {
    state.book.lock().unwrap().list_items(row, col).unwrap_or_default()
}

/* ---------------------------------------------------------------- tables (GRD-TBL) */

use crate::engine::tables::TablePatch;

/// The range a new table would take: the selection, or the region around a single cell,
/// and whether its first row looks like headers.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TableGuess {
    range: [u32; 4],
    header: bool,
}

#[tauri::command]
pub fn table_table_guess(r1: u32, c1: u32, r2: u32, c2: u32, state: State<AppState>) -> TableGuess {
    let book = state.book.lock().unwrap();
    let s = book.active_sheet();
    let sel = range_of(r1, c1, r2, c2);
    let g = if sel.rows() * sel.cols() == 1 { s.current_region(sel) } else { sel };
    TableGuess { range: corners(&g), header: s.guess_header(&g) || g.rows() > 1 && (g.start.col..=g.end.col).all(|c| matches!(s.view(g.start.row, c).kind, "text")) }
}

/// Create Table (GRD-TBL-001). Errors: "OVERLAP", "MERGE", "SMALL".
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn table_table_create(r1: u32, c1: u32, r2: u32, c2: u32, header: bool, style: Option<String>, state: State<AppState>, window: WebviewWindow) -> Result<EditResult, String> {
    let mut book = state.book.lock().unwrap();
    let g = range_of(r1, c1, r2, c2);
    let name = book.create_table(g, header, style).inspect_err(|e| log::info!("table on {}:{} refused: {e}", g.start.to_a1(), g.end.to_a1()))?;
    let t = book.active_sheet().dims().tables.iter().find(|t| t.name == name).map(|t| t.range).unwrap_or(g);
    log::info!("table {name} created on {}:{}", t.start.to_a1(), t.end.to_a1());
    let out = EditResult { range: corners(&t), label: "table_create".into(), update: update_of(&book), cut_done: false };
    drop(book);
    mark_dirty(&state, &window);
    Ok(out)
}

/// Table Design: name, style and options. Errors: name rules, "NAME_TAKEN".
#[tauri::command]
pub fn table_table_set(id: u32, patch: TablePatch, state: State<AppState>, window: WebviewWindow) -> Result<TableUpdate, String> {
    let mut book = state.book.lock().unwrap();
    log::info!("table {id}: {patch:?}");
    book.set_table(id, patch).inspect_err(|e| log::info!("table change refused: {e}"))?;
    let update = update_of(&book);
    drop(book);
    mark_dirty(&state, &window);
    Ok(update)
}

/// Resize Table (GRD-TBL-005), the new range as text ("A1:D20", "$A$1:$D$20").
/// Errors: "REF", "BAD_RANGE", "OVERLAP".
#[tauri::command]
pub fn table_table_resize(id: u32, range: String, state: State<AppState>, window: WebviewWindow) -> Result<TableUpdate, String> {
    let mut book = state.book.lock().unwrap();
    let t = range.trim().trim_start_matches('=');
    let t = t.rsplit_once('!').map(|x| x.1).unwrap_or(t);
    let (a, b) = t.split_once(':').ok_or("REF")?;
    let (Some(a), Some(b)) = (CellRef::parse(a.trim()), CellRef::parse(b.trim())) else { return Err("REF".into()) };
    let g = Range::new(CellRef::new(a.row, a.col), CellRef::new(b.row, b.col));
    book.resize_table(id, g).inspect_err(|e| log::info!("table resize refused: {e}"))?;
    log::info!("table {id} resized to {}:{}", g.start.to_a1(), g.end.to_a1());
    let update = update_of(&book);
    drop(book);
    mark_dirty(&state, &window);
    Ok(update)
}

/// Convert to Range (GRD-TBL-005).
#[tauri::command]
pub fn table_table_convert(id: u32, state: State<AppState>, window: WebviewWindow) -> Result<TableUpdate, String> {
    let mut book = state.book.lock().unwrap();
    book.convert_table(id)?;
    log::info!("table {id} converted to a range");
    let update = update_of(&book);
    drop(book);
    mark_dirty(&state, &window);
    Ok(update)
}

/* ---------------------------------------------------------------- charts (GRD-CHT) */

use crate::engine::charts::ChartPatch;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChartResult {
    update: TableUpdate,
    id: u32,
}

/// Insert › Chart: the selection (or its region) as a chart. Error "BAD_KIND".
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn table_chart_insert(r1: u32, c1: u32, r2: u32, c2: u32, kind: String, grouping: String, markers: bool, state: State<AppState>, window: WebviewWindow) -> Result<ChartResult, String> {
    let mut book = state.book.lock().unwrap();
    let before = book.push_counts_pub();
    let id = book.insert_chart(range_of(r1, c1, r2, c2), &kind, &grouping, markers)?;
    book.finish_edit_pub(&before);
    log::info!("chart {id} ({kind} {grouping}) inserted from {}", range_of(r1, c1, r2, c2).start.to_a1());
    let update = update_of(&book);
    drop(book);
    mark_dirty(&state, &window);
    Ok(ChartResult { update, id })
}

/// Chart Design changes, moves and resizes.
#[tauri::command]
pub fn table_chart_set(id: u32, patch: ChartPatch, state: State<AppState>, window: WebviewWindow) -> Result<TableUpdate, String> {
    let mut book = state.book.lock().unwrap();
    log::debug!("chart {id}: {patch:?}");
    let before = book.push_counts_pub();
    book.set_chart(id, patch)?;
    book.finish_edit_pub(&before);
    let update = update_of(&book);
    drop(book);
    mark_dirty(&state, &window);
    Ok(update)
}

/// Change Data: a new source range for the chart. Error "REF".
#[tauri::command]
pub fn table_chart_source(id: u32, range: String, state: State<AppState>, window: WebviewWindow) -> Result<TableUpdate, String> {
    let mut book = state.book.lock().unwrap();
    let before = book.push_counts_pub();
    book.set_chart_source(id, &range)?;
    book.finish_edit_pub(&before);
    log::info!("chart {id} data: {range}");
    let update = update_of(&book);
    drop(book);
    mark_dirty(&state, &window);
    Ok(update)
}

/// Delete or duplicate a chart ("delete" | "duplicate"). Returns the update and the chart
/// to select (the copy, or 0).
#[tauri::command]
pub fn table_chart_action(id: u32, action: String, state: State<AppState>, window: WebviewWindow) -> Result<ChartResult, String> {
    let mut book = state.book.lock().unwrap();
    let before = book.push_counts_pub();
    let out = match action.as_str() {
        "delete" => book.delete_chart(id).map(|_| 0),
        "duplicate" => book.duplicate_chart(id),
        _ => Err(format!("bad chart action {action}")),
    }?;
    book.finish_edit_pub(&before);
    log::info!("chart {id} {action}");
    let update = update_of(&book);
    drop(book);
    mark_dirty(&state, &window);
    Ok(ChartResult { update, id: out })
}

/* ---------------------------------------------------------------- page setup, print, properties */

use crate::engine::page::{DocProps, PageInfo, PageSetup};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetPage {
    id: u32,
    name: String,
    info: PageInfo,
}

fn sheet_index(book: &Workbook, id: Option<u32>) -> Result<usize, String> {
    match id {
        Some(id) => book.index_of(id).ok_or_else(|| "NO_SHEET".to_string()),
        None => Ok(book.active),
    }
}

/// Page setup, print areas and titles of a sheet (None = the active one).
#[tauri::command]
pub fn table_page_info(id: Option<u32>, state: State<AppState>) -> Result<SheetPage, String> {
    let book = state.book.lock().unwrap();
    let i = sheet_index(&book, id)?;
    Ok(SheetPage { id: book.sheets[i].id, name: book.sheets[i].name.clone(), info: book.page_info(i) })
}

#[tauri::command]
pub fn table_page_set(id: u32, setup: PageSetup, state: State<AppState>, window: WebviewWindow) -> Result<(), String> {
    let mut book = state.book.lock().unwrap();
    log::info!("page setup of sheet {id}: {setup:?}");
    book.set_page(id, setup)?;
    drop(book);
    mark_dirty(&state, &window);
    Ok(())
}

/// Print area: action "set" | "add" | "clear". Error "REF".
#[tauri::command]
pub fn table_print_area(id: u32, action: String, ranges: String, state: State<AppState>, window: WebviewWindow) -> Result<(), String> {
    let mut book = state.book.lock().unwrap();
    book.set_print_area(id, &action, &ranges)?;
    log::info!("print area {action} {ranges}");
    drop(book);
    mark_dirty(&state, &window);
    Ok(())
}

/// Rows to repeat at top, columns at left ("" = none). Error "REF".
#[tauri::command]
pub fn table_print_titles(id: u32, rows: String, cols: String, state: State<AppState>, window: WebviewWindow) -> Result<(), String> {
    let mut book = state.book.lock().unwrap();
    book.set_print_titles(id, &rows, &cols)?;
    log::info!("print titles rows {rows:?} cols {cols:?}");
    drop(book);
    mark_dirty(&state, &window);
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintSheet {
    id: u32,
    name: String,
    info: PageInfo,
    /// Everything drawn on the sheet, as when it is shown
    update: TableUpdate,
}

/// What to print: the active sheet or every visible one (GRD-PGS-009).
#[tauri::command]
pub fn table_print_data(all: bool, state: State<AppState>) -> Vec<PrintSheet> {
    let mut book = state.book.lock().unwrap();
    let active = book.active;
    let list: Vec<usize> = if all { (0..book.sheets.len()).filter(|&i| book.sheets[i].is_visible()).collect() } else { vec![active] };
    let mut out = Vec::new();
    for i in list {
        // The views are built for the active sheet: show each in turn, then go back
        book.active = i;
        let update = update_of(&book);
        out.push(PrintSheet { id: book.sheets[i].id, name: book.sheets[i].name.clone(), info: book.page_info(i), update });
    }
    book.active = active;
    out
}

#[tauri::command]
pub fn doc_props_get(state: State<AppState>) -> DocProps {
    state.book.lock().unwrap().props.clone()
}

/// File › Info: the properties the user can change (created/modified stay).
#[tauri::command]
pub fn doc_props_set(props: DocProps, state: State<AppState>, window: WebviewWindow) {
    let mut book = state.book.lock().unwrap();
    let p = &mut book.props;
    p.title = props.title;
    p.subject = props.subject;
    p.creator = props.creator;
    p.keywords = props.keywords;
    p.description = props.description;
    p.category = props.category;
    log::info!("document properties changed");
    drop(book);
    mark_dirty(&state, &window);
}

/* ---------------------------------------------------------------- the area in view */

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AreaLooks {
    cf: Vec<crate::engine::condfmt::CfCell>,
    table_cells: Vec<crate::engine::tables::TableCell>,
}

/// The grid scrolled: overlays (conditional formats, table looks) for the new area.
#[tauri::command]
pub fn table_view_area(r1: u32, c1: u32, r2: u32, c2: u32, state: State<AppState>) -> AreaLooks {
    let r2 = r2.min(SHEET_LIMIT.0 - 1);
    let c2 = c2.min(SHEET_LIMIT.1 - 1);
    *VIEW_AREA.lock().unwrap() = (r1, c1, r2, c2);
    let book = state.book.lock().unwrap();
    let area = view_area();
    log::trace!("view area {}:{}", area.start.to_a1(), area.end.to_a1());
    AreaLooks { cf: book.cf_view(area), table_cells: book.table_cells_view(area) }
}
