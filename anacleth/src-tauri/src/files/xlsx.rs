//! .xlsx reading and writing for Anacleth Table (GRD-IO-001/002). This milestone handles one
//! worksheet with values and formulas; formatting, more sheets and other parts arrive later.
//! Opening a file with content this version cannot keep is reported as `lossy`, so the
//! interface can protect the original file (GRD-IO-003).

use crate::engine::address::CellRef;
use crate::engine::condfmt::{self, CfFormat, Kind};
use crate::engine::parser;
use crate::engine::sheet::invariant_input;
use crate::engine::dims::{self, Dims};
use crate::engine::style::Style;

const MAX_DIM_COLS: u32 = crate::engine::address::MAX_COLS;
/// A `<col>` run at least this long sets the sheet's default width instead.
const LONG_COL_RUN: u32 = 1000;
use super::xlsx_styles::{self, StyleTable};
use crate::engine::value::{ErrorKind, Value};
use quick_xml::Reader;
use quick_xml::escape::escape;
use quick_xml::events::Event;
use std::collections::{BTreeMap, HashMap};
use crate::engine::data::{AutoFilter, Cond, Criteria};
use crate::engine::names::DefinedName;
use crate::engine::validation::Validation;
use crate::engine::tables::Table;
use std::io::{Read, Write};
use std::path::Path;

/// One cell as stored: the text the user would type, and the cached value.
pub type Entry = (u32, u32, String, Value);

/// One worksheet read from a file.
pub struct LoadedSheet {
    pub name: String,
    pub entries: Vec<Entry>,
    /// Number formats of the cells (non-General only), also on empty cells.
    pub formats: Vec<(u32, u32, String)>,
    /// Font, fill, borders and alignment of the cells that have some.
    pub styles: Vec<(u32, u32, Style)>,
    /// Column widths, row heights, hidden rows and columns.
    pub dims: Dims,
    /// "hidden" / "veryHidden", None = visible (GRD-SHT-004)
    pub state: Option<String>,
    /// Tab color "RRGGBB" (GRD-SHT-005)
    pub tab_color: Option<String>,
    /// Zoom in percent (GRD-UI-006)
    pub zoom: Option<u32>,
    /// Conditional formatting rules, highest priority first (GRD-FMT-020).
    pub cf: Vec<condfmt::Rule>,
    /// Frozen rows and columns (GRD-DAT-015)
    pub freeze: Option<(u32, u32)>,
    /// Page setup (GRD-PGS-001)
    pub page: crate::engine::page::PageSetup,
}

/// A defined name as the workbook part writes it: name, localSheetId, formula, hidden, comment.
type RawName = (String, Option<usize>, String, bool, Option<String>);

pub struct Loaded {
    pub sheets: Vec<LoadedSheet>,
    /// Index of the sheet shown when the file was saved.
    pub active: usize,
    /// The workbook's default font (name, points).
    pub default_font: Option<(String, f64)>,
    /// Why saving back to the same file would lose content (empty = none), as codes the
    /// interface translates: "objects" (charts, images, chart sheets, other parts),
    /// "formatting", "array" (array formulas).
    pub lossy: Vec<String>,
    /// Defined names (GRD-FX-014) with the index (among the loaded sheets) of their scope
    pub names: Vec<(DefinedName, Option<usize>)>,
    /// Document properties (GRD-IO-016)
    pub props: crate::engine::page::DocProps,
}

/// Functions newer than the 2007 file format are stored with the `_xlfn.` prefix.
const FUTURE_FUNCTIONS: &[&str] = &["CONCAT", "IFNA", "TEXTJOIN", "IFS", "SWITCH", "MAXIFS", "MINIFS", "XLOOKUP"];

/* ---------------------------------------------------------------- reading */

fn read_part(zip: &mut zip::ZipArchive<std::fs::File>, name: &str) -> Option<String> {
    let mut f = zip.by_name(name).ok()?;
    let mut s = String::new();
    f.read_to_string(&mut s).ok()?;
    Some(s)
}

fn attr(e: &quick_xml::events::BytesStart, key: &str) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|a| a.key.as_ref() == key || a.key.local_name().as_ref() == key)
        .and_then(|a| a.normalized_value(quick_xml::XmlVersion::default()).ok().map(|v| v.into_owned()))
}

/// Text of an entity or character reference event (`&amp;`, `&#38;`).
pub(super) fn ref_text(r: &quick_xml::events::BytesRef) -> String {
    if let Ok(Some(c)) = r.resolve_char_ref() {
        return c.to_string();
    }
    match &**r {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        _ => "",
    }
    .to_string()
}

/// Removes `_xlfn.` / `_xlws.` prefixes outside string literals.
fn strip_prefixes(f: &str) -> String {
    map_outside_strings(f, |s| s.replace("_xlfn._xlws.", "").replace("_xlfn.", "").replace("_xlws.", ""))
}

fn add_prefixes(f: &str) -> String {
    map_outside_strings(f, |s| {
        let mut out = String::with_capacity(s.len());
        let chars: Vec<char> = s.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if c.is_ascii_alphabetic() && (i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '.' || chars[i - 1] == '_')) {
                let start = i;
                while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '.' || chars[i] == '_') {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                if chars.get(i) == Some(&'(') && FUTURE_FUNCTIONS.contains(&word.to_ascii_uppercase().as_str()) {
                    out.push_str("_xlfn.");
                }
                out.push_str(&word);
            } else {
                out.push(c);
                i += 1;
            }
        }
        out
    })
}

/// Applies `map` to the formula text outside string literals and quoted sheet names.
fn map_outside_strings(f: &str, map: impl Fn(&str) -> String) -> String {
    let mut out = String::new();
    let mut chunk = String::new();
    let mut quote: Option<char> = None;
    for c in f.chars() {
        if c == '"' || c == '\'' {
            match quote {
                Some(q) if q == c => {
                    chunk.push(c);
                    out.push_str(&chunk);
                    chunk.clear();
                    quote = None;
                    continue;
                }
                None => {
                    out.push_str(&map(&chunk));
                    chunk.clear();
                    quote = Some(c);
                }
                _ => {}
            }
        }
        chunk.push(c);
    }
    if quote.is_some() { out.push_str(&chunk) } else { out.push_str(&map(&chunk)) }
    out
}

fn shared_strings(xml: &str) -> Vec<String> {
    let mut reader = Reader::from_str(xml);
    let mut out = Vec::new();
    let mut current: Option<String> = None;
    let mut in_t = false;
    let mut in_rph = false; // phonetic runs are not part of the text
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => match e.local_name().as_ref() as &str {
                "si" => current = Some(String::new()),
                "t" => in_t = true,
                "rPh" => in_rph = true,
                _ => {}
            },
            Ok(Event::Empty(e)) if e.local_name().as_ref() == "si" => out.push(String::new()),
            Ok(Event::Text(t)) if in_t && !in_rph => {
                if let Some(s) = current.as_mut() {
                    s.push_str(&t.xml10_content());
                }
            }
            Ok(Event::GeneralRef(r)) if in_t && !in_rph => {
                if let Some(s) = current.as_mut() {
                    s.push_str(&ref_text(&r));
                }
            }
            Ok(Event::End(e)) => match e.local_name().as_ref() as &str {
                "si" => out.push(current.take().unwrap_or_default()),
                "t" => in_t = false,
                "rPh" => in_rph = false,
                _ => {}
            },
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    out
}

/// A sheet listed in the workbook: name, part path, state.
struct SheetEntry {
    name: String,
    path: Option<String>,
    state: Option<String>,
}

/// The worksheets of the workbook in tab order, and the active tab.
fn list_sheets(zip: &mut zip::ZipArchive<std::fs::File>) -> Result<(Vec<SheetEntry>, usize, Vec<RawName>), String> {
    let wb = read_part(zip, "xl/workbook.xml").ok_or("not a spreadsheet: xl/workbook.xml is missing")?;
    let rels = read_part(zip, "xl/_rels/workbook.xml.rels").unwrap_or_default();
    let mut targets = HashMap::new();
    let mut reader = Reader::from_str(&rels);
    loop {
        match reader.read_event() {
            Ok(Event::Empty(e)) | Ok(Event::Start(e)) if e.local_name().as_ref() == "Relationship" => {
                if let (Some(id), Some(target)) = (attr(&e, "Id"), attr(&e, "Target")) {
                    // Chart sheets and dialog sheets have no cells: not loaded (reported lossy)
                    let kind = attr(&e, "Type").unwrap_or_default();
                    if kind.is_empty() || kind.ends_with("/worksheet") {
                        targets.insert(id, target);
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    let mut sheets = Vec::new();
    let mut active = 0;
    let mut names: Vec<RawName> = Vec::new();
    let mut in_name = false;
    let mut reader = Reader::from_str(&wb);
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) if e.local_name().as_ref() == "definedName" => {
                let n = attr(&e, "name").unwrap_or_default();
                let scope = attr(&e, "localSheetId").and_then(|v| v.parse().ok());
                let hidden = attr(&e, "hidden").is_some_and(|v| v == "1" || v == "true");
                names.push((n, scope, String::new(), hidden, attr(&e, "comment")));
                in_name = true;
            }
            Ok(Event::Text(t)) if in_name => {
                if let Some(n) = names.last_mut() {
                    n.2.push_str(&t.xml10_content());
                }
            }
            Ok(Event::GeneralRef(r)) if in_name => {
                if let Some(n) = names.last_mut() {
                    n.2.push_str(&ref_text(&r));
                }
            }
            Ok(Event::End(e)) if e.local_name().as_ref() == "definedName" => in_name = false,
            Ok(Event::Empty(e)) | Ok(Event::Start(e)) if e.local_name().as_ref() == "workbookView" => {
                active = attr(&e, "activeTab").and_then(|v| v.parse().ok()).unwrap_or(0);
            }
            Ok(Event::Empty(e)) | Ok(Event::Start(e)) if e.local_name().as_ref() == "sheet" => {
                let name = attr(&e, "name").unwrap_or_else(|| format!("Sheet{}", sheets.len() + 1));
                let rid = e
                    .attributes()
                    .flatten()
                    .find(|a| a.key.local_name().as_ref() == "id")
                    .and_then(|a| a.normalized_value(quick_xml::XmlVersion::default()).ok().map(|v| v.into_owned()));
                let path = match rid {
                    Some(r) => targets.get(&r).map(|t| if let Some(abs) = t.strip_prefix('/') { abs.to_string() } else { format!("xl/{t}") }),
                    None if sheets.is_empty() => Some("xl/worksheets/sheet1.xml".into()),
                    None => None,
                };
                let state = attr(&e, "state").filter(|s| s == "hidden" || s == "veryHidden");
                sheets.push(SheetEntry { name, path, state });
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    if sheets.is_empty() {
        return Err("the workbook has no sheets".into());
    }
    Ok((sheets, active, names))
}

/// "xl/worksheets" + "../tables/table1.xml" -> "xl/tables/table1.xml"
fn resolve_path(dir: &str, target: &str) -> String {
    let mut parts: Vec<&str> = dir.split('/').filter(|p| !p.is_empty()).collect();
    for p in target.split('/') {
        match p {
            ".." => {
                parts.pop();
            }
            "." | "" => {}
            p => parts.push(p),
        }
    }
    parts.join("/")
}

pub fn read(path: &Path) -> Result<Loaded, String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("not a valid .xlsx package: {e}"))?;
    let (list, active, raw_names) = list_sheets(&mut zip)?;
    let strings = read_part(&mut zip, "xl/sharedStrings.xml").map(|s| shared_strings(&s)).unwrap_or_default();
    let theme = read_part(&mut zip, "xl/theme/theme1.xml");
    let table: StyleTable = read_part(&mut zip, "xl/styles.xml").map(|s| xlsx_styles::read(&s, theme.as_deref())).unwrap_or_default();

    let mut lossy = Vec::new();
    let mut known: Vec<String> = [
        "[Content_Types].xml", "_rels/.rels", "xl/workbook.xml", "xl/_rels/workbook.xml.rels",
        "xl/sharedStrings.xml", "xl/styles.xml", "xl/theme/theme1.xml", "docProps/core.xml",
        "docProps/app.xml", "xl/calcChain.xml",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    known.extend(list.iter().filter_map(|e| e.path.clone()));
    let extra: Vec<String> = zip
        .file_names()
        .flatten()
        .map(|n| n.into_owned())
        .filter(|n| !known.contains(n) && !n.ends_with('/'))
        .collect();
    let ours = |n: &str| ["xl/worksheets/_rels/", "docProps/", "xl/tables/", "xl/drawings/", "xl/charts/"].iter().any(|p| n.starts_with(p));
    if extra.iter().any(|n| !ours(n)) {
        lossy.push("objects".into());
    }
    let mut sheets = Vec::new();
    // The active tab counted among the sheets that load; file index -> loaded index
    let mut active_loaded = 0;
    let mut loaded_at: HashMap<usize, usize> = HashMap::new();
    let mut next_chart_id = 1;
    for (i, e) in list.into_iter().enumerate() {
        let Some(path) = e.path else {
            log::warn!("xlsx: sheet {:?} is not a worksheet, not loaded", e.name);
            if !lossy.iter().any(|l| l == "objects") {
                lossy.push("objects".into());
            }
            continue;
        };
        let xml = read_part(&mut zip, &path).ok_or_else(|| format!("missing worksheet part {path}"))?;
        if i == active {
            active_loaded = sheets.len();
        }
        loaded_at.insert(i, sheets.len());
        let mut sheet = read_sheet(&xml, &strings, &table, &mut lossy)?;
        // Tables linked from the sheet's relationships
        let (dir, file) = path.rsplit_once('/').unwrap_or(("", &path));
        if let Some(rels) = read_part(&mut zip, &format!("{dir}/_rels/{file}.rels")) {
            let mut reader = Reader::from_str(&rels);
            let mut targets = Vec::new();
            let mut drawings = Vec::new();
            loop {
                match reader.read_event() {
                    Ok(Event::Empty(e)) | Ok(Event::Start(e)) if e.local_name().as_ref() == "Relationship" => {
                        if attr(&e, "Type").is_some_and(|t| t.ends_with("/table")) {
                            if let Some(t) = attr(&e, "Target") {
                                targets.push(t);
                            }
                        }
                        if attr(&e, "Type").is_some_and(|t| t.ends_with("/drawing")) {
                            if let Some(t) = attr(&e, "Target") {
                                drawings.push(t);
                            }
                        }
                    }
                    Ok(Event::Eof) | Err(_) => break,
                    _ => {}
                }
            }
            // Charts of the sheet's drawing (other drawn objects are not kept yet)
            for d in drawings {
                let part = if let Some(abs) = d.strip_prefix('/') { abs.to_string() } else { resolve_path(dir, &d) };
                let Some(x) = read_part(&mut zip, &part) else { continue };
                let (anchors, others) = super::xlsx_charts::read_drawing(&x);
                if others && !lossy.iter().any(|l| l == "objects") {
                    lossy.push("objects".into());
                }
                let (ddir, dfile) = part.rsplit_once('/').unwrap_or(("", &part));
                let mut chart_of: HashMap<String, String> = HashMap::new();
                if let Some(drels) = read_part(&mut zip, &format!("{ddir}/_rels/{dfile}.rels")) {
                    let mut rr = Reader::from_str(&drels);
                    loop {
                        match rr.read_event() {
                            Ok(Event::Empty(e)) | Ok(Event::Start(e)) if e.local_name().as_ref() == "Relationship" => {
                                if let (Some(id), Some(t)) = (attr(&e, "Id"), attr(&e, "Target")) {
                                    chart_of.insert(id, if let Some(abs) = t.strip_prefix('/') { abs.to_string() } else { resolve_path(ddir, &t) });
                                }
                            }
                            Ok(Event::Eof) | Err(_) => break,
                            _ => {}
                        }
                    }
                }
                for (anchor, rid) in anchors {
                    let Some(cx) = chart_of.get(&rid).and_then(|p| read_part(&mut zip, p)) else { continue };
                    match super::xlsx_charts::read_chart(&cx) {
                        Some(mut ch) => {
                            ch.anchor = anchor;
                            ch.id = next_chart_id;
                            next_chart_id += 1;
                            sheet.dims.charts.push(ch);
                        }
                        None => {
                            if !lossy.iter().any(|l| l == "objects") {
                                lossy.push("objects".into());
                            }
                        }
                    }
                }
            }
            for t in targets {
                let part = if let Some(abs) = t.strip_prefix('/') { abs.to_string() } else { resolve_path(dir, &t) };
                if let Some(x) = read_part(&mut zip, &part) {
                    match read_table(&x, &table) {
                        Some(tb) => {
                            // Rows hidden inside a table filtered by criteria are the filter's
                            if let Some(f) = tb.filter.as_ref().filter(|f| !f.columns.is_empty()) {
                                for r in f.range.start.row + 1..=f.range.end.row {
                                    if let Some(d) = sheet.dims.rows.get_mut(&r).filter(|d| d.hidden) {
                                        d.hidden = false;
                                        d.filtered = true;
                                    }
                                }
                            }
                            sheet.dims.tables.push(tb);
                        }
                        None => log::warn!("xlsx: table part {part} not readable"),
                    }
                }
            }
        }
        sheet.name = e.name;
        sheet.state = e.state;
        sheets.push(sheet);
    }
    lossy.dedup();
    // Defined names; the filter database is rebuilt from the sheets' filters
    let names = raw_names
        .into_iter()
        .filter(|n| !n.0.eq_ignore_ascii_case("_xlnm._FilterDatabase"))
        .filter_map(|(name, scope, text, hidden, comment)| {
            let at = match scope {
                Some(i) => Some(*loaded_at.get(&i)?),
                None => None,
            };
            Some((DefinedName { name, scope: None, formula: strip_prefixes(text.trim().trim_start_matches('=')), comment, hidden }, at))
        })
        .collect();
    let mut props = crate::engine::page::DocProps::default();
    if let Some(core) = read_part(&mut zip, "docProps/core.xml") {
        let mut reader = Reader::from_str(&core);
        let mut field = String::new();
        loop {
            match reader.read_event() {
                Ok(Event::Start(e)) => field = (e.local_name().as_ref() as &str).to_string(),
                Ok(Event::Text(t)) => {
                    let v = t.xml10_content().into_owned();
                    let target = match field.as_str() {
                        "title" => Some(&mut props.title),
                        "subject" => Some(&mut props.subject),
                        "creator" => Some(&mut props.creator),
                        "keywords" => Some(&mut props.keywords),
                        "description" => Some(&mut props.description),
                        "category" => Some(&mut props.category),
                        "lastModifiedBy" => Some(&mut props.last_modified_by),
                        "created" => Some(&mut props.created),
                        "modified" => Some(&mut props.modified),
                        _ => None,
                    };
                    if let Some(t) = target {
                        t.push_str(&v);
                    }
                }
                Ok(Event::GeneralRef(r)) => {
                    let ch = ref_text(&r);
                    if let Some(t) = match field.as_str() {
                        "title" => Some(&mut props.title),
                        "subject" => Some(&mut props.subject),
                        "description" => Some(&mut props.description),
                        "keywords" => Some(&mut props.keywords),
                        _ => None,
                    } {
                        t.push_str(&ch);
                    }
                }
                Ok(Event::End(_)) => field.clear(),
                Ok(Event::Eof) | Err(_) => break,
                _ => {}
            }
        }
    }
    props.custom_xml = read_part(&mut zip, "docProps/custom.xml");
    Ok(Loaded { sheets, active: active_loaded, default_font: table.default_font.clone(), lossy, names, props })
}

fn all_attrs(e: &quick_xml::events::BytesStart) -> HashMap<String, String> {
    e.attributes()
        .flatten()
        .filter_map(|a| Some(((a.key.local_name().as_ref() as &str).to_string(), a.normalized_value(quick_xml::XmlVersion::default()).ok()?.into_owned())))
        .collect()
}

/// A conditional formatting rule this version cannot keep yet (data bars, color scales, icon
/// sets, …): the file is reported as lossy.
fn note_lossy(lossy: &mut Vec<String>, code: &str) {
    if !lossy.iter().any(|l| l == code) {
        log::warn!("xlsx: {code} not fully kept");
        lossy.push(code.into());
    }
}

/// A custom filter condition of the file; wildcard forms become begins/ends/contains.
fn cond_from_xml(op: &str, val: &str) -> Option<Cond> {
    let wrapped = val.len() >= 2 && val.starts_with('*') && val.ends_with('*') && !val.ends_with("~*");
    let (op, value) = match op {
        "equal" if wrapped => ("contains", &val[1..val.len() - 1]),
        "equal" if val.ends_with('*') && !val.ends_with("~*") && val.len() > 1 => ("begins", &val[..val.len() - 1]),
        "equal" if val.starts_with('*') && val.len() > 1 => ("ends", &val[1..]),
        "equal" => ("eq", val),
        "notEqual" if wrapped => ("notContains", &val[1..val.len() - 1]),
        "notEqual" => ("ne", val),
        "greaterThan" => ("gt", val),
        "greaterThanOrEqual" => ("ge", val),
        "lessThan" => ("lt", val),
        "lessThanOrEqual" => ("le", val),
        _ => return None,
    };
    Some(Cond { op: op.into(), value: value.into() })
}

/// A table part (GRD-TBL-001).
fn table_xml(t: &Table) -> String {
    let ns = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
    let r = format!("{}:{}", t.range.start.to_a1(), t.range.end.to_a1());
    let header = if t.header { String::new() } else { " headerRowCount=\"0\"".into() };
    let totals = if t.totals > 0 { format!(" totalsRowCount=\"{}\"", t.totals) } else { String::new() };
    let filter = t.filter.as_ref().map(filter_xml).unwrap_or_default();
    let cols: String = t.columns.iter().enumerate().map(|(i, c)| format!("<tableColumn id=\"{}\" name=\"{}\"/>", i + 1, escape(c.as_str()))).collect();
    let b = |v: bool| if v { "1" } else { "0" };
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<table xmlns=\"{ns}\" id=\"{}\" name=\"{n}\" displayName=\"{n}\" ref=\"{r}\"{header}{totals}>{filter}<tableColumns count=\"{}\">{cols}</tableColumns><tableStyleInfo name=\"{}\" showFirstColumn=\"{}\" showLastColumn=\"{}\" showRowStripes=\"{}\" showColumnStripes=\"{}\"/></table>",
        t.id,
        t.columns.len(),
        escape(t.style.as_str()),
        b(t.first_col),
        b(t.last_col),
        b(t.row_stripes),
        b(t.col_stripes),
        n = escape(t.name.as_str()),
    )
}

/// Reads a table part (`autoFilter` read the way a sheet's is).
fn read_table(xml: &str, table: &StyleTable) -> Option<Table> {
    let mut reader = Reader::from_str(xml);
    let mut t: Option<Table> = None;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if e.local_name().as_ref() == "table" => {
                let a = all_attrs(&e);
                let range = condfmt::parse_applies(a.get("ref")?).ok()?.first().copied()?;
                let name = a.get("displayName").or_else(|| a.get("name")).cloned()?;
                t = Some(Table {
                    id: a.get("id").and_then(|v| v.parse().ok()).unwrap_or(1),
                    name,
                    range,
                    header: a.get("headerRowCount").is_none_or(|v| v != "0"),
                    totals: a.get("totalsRowCount").and_then(|v| v.parse().ok()).unwrap_or(0),
                    columns: Vec::new(),
                    style: String::new(),
                    first_col: false,
                    last_col: false,
                    row_stripes: true,
                    col_stripes: false,
                    filter: None,
                });
            }
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if e.local_name().as_ref() == "tableColumn" => {
                if let (Some(t), Some(n)) = (t.as_mut(), attr(&e, "name")) {
                    t.columns.push(n);
                }
            }
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if e.local_name().as_ref() == "tableStyleInfo" => {
                if let Some(t) = t.as_mut() {
                    let on = |k: &str| attr(&e, k).is_some_and(|v| v == "1" || v == "true");
                    t.style = attr(&e, "name").unwrap_or_default();
                    t.first_col = on("showFirstColumn");
                    t.last_col = on("showLastColumn");
                    t.row_stripes = on("showRowStripes");
                    t.col_stripes = on("showColumnStripes");
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    let mut t = t?;
    // The filter, criteria included, through the sheet reader
    if let Some(start) = xml.find("<autoFilter") {
        let end = xml[start..].find("</autoFilter>").map(|e| start + e + "</autoFilter>".len()).or_else(|| xml[start..].find("/>").map(|e| start + e + 2)).unwrap_or(xml.len());
        let mut lossy = Vec::new();
        if let Ok(ls) = read_sheet(&format!("<worksheet><sheetData/>{}</worksheet>", &xml[start..end]), &[], table, &mut lossy) {
            t.filter = ls.dims.filter;
        }
    }
    if t.style.is_empty() {
        t.style = crate::engine::tables::DEFAULT_STYLE.into();
    }
    Some(t)
}

/// The `dataValidations` element of a sheet (GRD-DAT-011).
fn validations_xml(list: &[Validation]) -> String {
    if list.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    for v in list {
        let sqref: Vec<String> = v.ranges.iter().map(|g| if g.rows() * g.cols() == 1 { g.start.to_a1() } else { format!("{}:{}", g.start.to_a1(), g.end.to_a1()) }).collect();
        let mut a = String::new();
        if v.kind != "any" {
            a.push_str(&format!(" type=\"{}\"", v.kind));
        }
        if v.op != "between" && !matches!(v.kind.as_str(), "any" | "list" | "custom") {
            a.push_str(&format!(" operator=\"{}\"", v.op));
        }
        if v.allow_blank {
            a.push_str(" allowBlank=\"1\"");
        }
        // In the file the flag hides the arrow
        if v.kind == "list" && !v.dropdown {
            a.push_str(" showDropDown=\"1\"");
        }
        if v.show_prompt {
            a.push_str(" showInputMessage=\"1\"");
        }
        if v.show_error {
            a.push_str(" showErrorMessage=\"1\"");
        }
        if v.error_style != "stop" {
            a.push_str(&format!(" errorStyle=\"{}\"", v.error_style));
        }
        for (k, t) in [("errorTitle", &v.error_title), ("error", &v.error), ("promptTitle", &v.prompt_title), ("prompt", &v.prompt)] {
            if !t.is_empty() {
                a.push_str(&format!(" {k}=\"{}\"", escape(t.as_str())));
            }
        }
        let mut f = String::new();
        if !v.f1.is_empty() {
            f.push_str(&format!("<formula1>{}</formula1>", escape(add_prefixes(&v.f1).as_str())));
        }
        if !v.f2.is_empty() && matches!(v.op.as_str(), "between" | "notBetween") && !matches!(v.kind.as_str(), "list" | "custom") {
            f.push_str(&format!("<formula2>{}</formula2>", escape(add_prefixes(&v.f2).as_str())));
        }
        out.push_str(&format!("<dataValidation{a} sqref=\"{}\">{f}</dataValidation>", sqref.join(" ")));
    }
    format!("<dataValidations count=\"{}\">{out}</dataValidations>", list.len())
}

/// The `autoFilter` element of a sheet.
fn filter_xml(f: &AutoFilter) -> String {
    let mut cols = String::new();
    for (off, c) in &f.columns {
        let inner = match c {
            Criteria::Values { values, blanks } => {
                let list: String = values.iter().map(|v| format!("<filter val=\"{}\"/>", escape(v.as_str()))).collect();
                let blank = if *blanks { " blank=\"1\"" } else { "" };
                format!("<filters{blank}>{list}</filters>")
            }
            Criteria::Custom { and, conds } => {
                let list: String = conds
                    .iter()
                    .map(|c| {
                        let (op, val) = match c.op.as_str() {
                            "ne" => ("notEqual", c.value.clone()),
                            "gt" => ("greaterThan", c.value.clone()),
                            "ge" => ("greaterThanOrEqual", c.value.clone()),
                            "lt" => ("lessThan", c.value.clone()),
                            "le" => ("lessThanOrEqual", c.value.clone()),
                            "begins" => ("", format!("{}*", c.value)),
                            "ends" => ("", format!("*{}", c.value)),
                            "contains" => ("", format!("*{}*", c.value)),
                            "notContains" => ("notEqual", format!("*{}*", c.value)),
                            _ => ("", c.value.clone()),
                        };
                        let op = if op.is_empty() { String::new() } else { format!(" operator=\"{op}\"") };
                        format!("<customFilter{op} val=\"{}\"/>", escape(val.as_str()))
                    })
                    .collect();
                format!("<customFilters{}>{list}</customFilters>", if *and { " and=\"1\"" } else { "" })
            }
            Criteria::Top { top, percent, count } => format!("<top10{}{} val=\"{count}\"/>", if *top { "" } else { " top=\"0\"" }, if *percent { " percent=\"1\"" } else { "" }),
            Criteria::Average { above } => format!("<dynamicFilter type=\"{}\"/>", if *above { "aboveAverage" } else { "belowAverage" }),
        };
        cols.push_str(&format!("<filterColumn colId=\"{off}\">{inner}</filterColumn>"));
    }
    format!("<autoFilter ref=\"{}:{}\">{cols}</autoFilter>", f.range.start.to_a1(), f.range.end.to_a1())
}

fn note_cf_lossy(lossy: &mut Vec<String>, kind: &str) {
    log::warn!("xlsx: conditional formatting rule of type {kind:?} not kept");
    if !lossy.iter().any(|l| l == "conditional") {
        lossy.push("conditional".into());
    }
}

/// A color of a scale, bar or icon set: ARGB, or a theme color of the default Office theme
/// (tints are not applied).
fn cf_color(a: &HashMap<String, String>) -> Option<String> {
    if let Some(rgb) = a.get("rgb").filter(|v| v.len() == 8) {
        return Some(rgb[2..].to_ascii_uppercase());
    }
    const THEME: [&str; 10] = ["FFFFFF", "000000", "E7E6E6", "44546A", "4472C4", "ED7D31", "A5A5A5", "FFC000", "5B9BD5", "70AD47"];
    a.get("theme").and_then(|t| t.parse::<usize>().ok()).and_then(|i| THEME.get(i)).map(|c| c.to_string())
}

/// A threshold from its attributes (`val` holds the number or formula).
fn cfvo_from(a: &HashMap<String, String>) -> Option<condfmt::Cfvo> {
    let kind = a.get("type")?.clone();
    if !condfmt::CFVO_TYPES.contains(&kind.as_str()) {
        return None;
    }
    let mut c = condfmt::Cfvo { kind, value: String::new() };
    if c.has_value() {
        let v = strip_prefixes(a.get("val").map(String::as_str).unwrap_or("0").trim());
        parser::parse(&v).ok()?;
        c.value = v;
    }
    Some(c)
}

/// A color scale, data bar or icon set being read: the rule's attributes, its own
/// element's attributes, the thresholds, the colors and the link to its 2010 extension.
#[derive(Default)]
struct VisualRead {
    rule: HashMap<String, String>,
    own: HashMap<String, String>,
    cfvos: Vec<HashMap<String, String>>,
    colors: Vec<Option<String>>,
    id: String,
}

/// The 2010 extension of a data bar.
#[derive(Default)]
struct BarExt {
    attrs: HashMap<String, String>,
    cfvo_types: Vec<String>,
    colors: HashMap<String, Option<String>>,
}

fn visual_rule(v: &VisualRead, ranges: Vec<crate::engine::address::Range>) -> Option<(i64, condfmt::Rule)> {
    let flag = |a: &HashMap<String, String>, k: &str, default: bool| a.get(k).map(|v| v == "1" || v == "true").unwrap_or(default);
    let cfvos: Option<Vec<condfmt::Cfvo>> = v.cfvos.iter().map(cfvo_from).collect();
    let cfvos = cfvos?;
    let kind = match v.rule.get("type")?.as_str() {
        "colorScale" => {
            if !(2..=3).contains(&cfvos.len()) || v.colors.len() != cfvos.len() {
                return None;
            }
            let points = cfvos.into_iter().zip(&v.colors).map(|(at, c)| Some(condfmt::ScalePoint { at, color: c.clone()? })).collect::<Option<Vec<_>>>()?;
            Kind::ColorScale { points }
        }
        "dataBar" => {
            let mut it = cfvos.into_iter();
            let len = |k: &str, d: u32| v.own.get(k).and_then(|x| x.parse::<u32>().ok()).unwrap_or(d).min(100);
            // A bar of the 2007 format: gradient, no axis, negatives in the same color
            Kind::DataBar(condfmt::DataBar {
                min: it.next()?,
                max: it.next()?,
                color: v.colors.first().cloned().flatten().unwrap_or_else(|| "638EC6".into()),
                gradient: true,
                border: None,
                show_value: flag(&v.own, "showValue", true),
                negative_color: None,
                axis: "none".into(),
                direction: "context".into(),
                min_length: len("minLength", 10),
                max_length: len("maxLength", 90),
            })
        }
        "iconSet" => {
            let set = v.own.get("iconSet").cloned().unwrap_or_else(|| "3TrafficLights1".into());
            if condfmt::icon_count(&set) != Some(cfvos.len()) {
                return None;
            }
            let steps = cfvos.into_iter().zip(&v.cfvos).map(|(at, a)| condfmt::IconStep { at, gte: flag(a, "gte", true) }).collect();
            Kind::IconSet(condfmt::IconSet { set, steps, reverse: flag(&v.own, "reverse", false), show_value: flag(&v.own, "showValue", true) })
        }
        _ => return None,
    };
    let priority = v.rule.get("priority").and_then(|p| p.parse().ok()).unwrap_or(i64::MAX);
    Some((priority, condfmt::Rule { kind, format: CfFormat::default(), ranges, stop: false }))
}

/// Completes a data bar with its 2010 extension.
fn apply_bar_ext(b: &mut condfmt::DataBar, x: &BarExt) {
    let get = |k: &str| x.attrs.get(k).map(String::as_str);
    let on = |k: &str, d: bool| get(k).map(|v| v == "1" || v == "true").unwrap_or(d);
    b.min_length = get("minLength").and_then(|v| v.parse().ok()).unwrap_or(10).min(100);
    b.max_length = get("maxLength").and_then(|v| v.parse().ok()).unwrap_or(90).min(100);
    b.gradient = on("gradient", true);
    b.direction = get("direction").filter(|d| ["leftToRight", "rightToLeft"].contains(d)).unwrap_or("context").into();
    b.axis = match get("axisPosition") {
        Some("middle") => "middle",
        Some("none") => "none",
        _ => "auto",
    }
    .into();
    b.border = if on("border", false) { x.colors.get("borderColor").cloned().flatten().or_else(|| Some(b.color.clone())) } else { None };
    b.negative_color = if on("negativeBarColorSameAsPositive", false) { None } else { x.colors.get("negativeFillColor").cloned().flatten().or_else(|| Some("FF0000".into())) };
    if let Some(c) = x.colors.get("fillColor").cloned().flatten() {
        b.color = c;
    }
    // The automatic ends exist only in the extension
    for (cfvo, ty) in [&mut b.min, &mut b.max].into_iter().zip(&x.cfvo_types) {
        if ty == "autoMin" || ty == "autoMax" {
            *cfvo = condfmt::Cfvo { kind: ty.clone(), value: String::new() };
        }
    }
}

/// A `cfRule` as a rule (with its priority); None when this version does not support it.
fn cf_rule_from(a: &HashMap<String, String>, formulas: Vec<String>, ranges: Vec<crate::engine::address::Range>, dxfs: &[CfFormat]) -> Option<(i64, condfmt::Rule)> {
    let get = |k: &str| a.get(k).map(String::as_str);
    let flag = |k: &str, default: bool| get(k).map(|v| v == "1" || v == "true").unwrap_or(default);
    let num = |k: &str| get(k).and_then(|v| v.parse::<u32>().ok());
    let formulas: Vec<String> = formulas.iter().map(|f| strip_prefixes(f.trim())).collect();
    let formula = |i: usize| formulas.get(i).filter(|f| parser::parse(f).is_ok()).cloned();
    let kind = match get("type")? {
        "cellIs" => {
            let op = get("operator").unwrap_or("between").to_string();
            if !condfmt::CELL_OPS.contains(&op.as_str()) {
                return None;
            }
            let f2 = if op.contains("etween") { Some(formula(1)?) } else { None };
            Kind::CellIs { op, f1: formula(0)?, f2 }
        }
        t @ ("containsText" | "notContainsText" | "beginsWith" | "endsWith") => Kind::Text {
            op: match t {
                "containsText" => "contains",
                "notContainsText" => "notContains",
                other => other,
            }
            .into(),
            text: get("text")?.to_string(),
        },
        "timePeriod" => {
            let p = get("timePeriod")?;
            if !condfmt::PERIODS.contains(&p) {
                return None;
            }
            Kind::TimePeriod { period: p.into() }
        }
        "duplicateValues" => Kind::Duplicate { unique: false },
        "uniqueValues" => Kind::Duplicate { unique: true },
        "containsBlanks" => Kind::Blanks { not: false },
        "notContainsBlanks" => Kind::Blanks { not: true },
        "containsErrors" => Kind::Errors { not: false },
        "notContainsErrors" => Kind::Errors { not: true },
        "top10" => Kind::Top { rank: num("rank").unwrap_or(10), percent: flag("percent", false), bottom: flag("bottom", false) },
        "aboveAverage" => Kind::Average { above: flag("aboveAverage", true), equal: flag("equalAverage", false), std_dev: num("stdDev").unwrap_or(0).min(3) },
        "expression" => Kind::Expression { formula: formula(0)? },
        _ => return None,
    };
    let format = num("dxfId").and_then(|i| dxfs.get(i as usize).cloned()).unwrap_or_default();
    let priority = get("priority").and_then(|v| v.parse().ok()).unwrap_or(i64::MAX);
    Some((priority, condfmt::Rule { kind, format, ranges, stop: flag("stopIfTrue", false) }))
}

/// The formula a file stores for rules that the type alone describes (other programs read
/// it), relative to `at`.
fn cf_formula(kind: &Kind, at: &str) -> Vec<String> {
    let q = |t: &str| format!("\"{}\"", t.replace('"', "\"\""));
    match kind {
        Kind::CellIs { f1, f2, .. } => std::iter::once(f1.clone()).chain(f2.clone()).collect(),
        Kind::Expression { formula } => vec![formula.clone()],
        Kind::Text { op, text } => vec![match op.as_str() {
            "contains" => format!("NOT(ISERROR(SEARCH({},{at})))", q(text)),
            "notContains" => format!("ISERROR(SEARCH({},{at}))", q(text)),
            "beginsWith" => format!("LEFT({at},LEN({0}))={0}", q(text)),
            _ => format!("RIGHT({at},LEN({0}))={0}", q(text)),
        }],
        Kind::Blanks { not } => vec![format!("LEN(TRIM({at})){}0", if *not { ">" } else { "=" })],
        Kind::Errors { not } => vec![if *not { format!("NOT(ISERROR({at}))") } else { format!("ISERROR({at})") }],
        Kind::TimePeriod { period } => vec![match period.as_str() {
            "yesterday" => format!("FLOOR({at},1)=TODAY()-1"),
            "today" => format!("FLOOR({at},1)=TODAY()"),
            "tomorrow" => format!("FLOOR({at},1)=TODAY()+1"),
            "last7Days" => format!("AND(TODAY()-FLOOR({at},1)<=6,FLOOR({at},1)<=TODAY())"),
            "lastWeek" => format!("AND(TODAY()-ROUNDDOWN({at},0)>=(WEEKDAY(TODAY())),TODAY()-ROUNDDOWN({at},0)<(WEEKDAY(TODAY())+7))"),
            "thisWeek" => format!("AND(TODAY()-ROUNDDOWN({at},0)<=WEEKDAY(TODAY())-1,ROUNDDOWN({at},0)-TODAY()<=7-WEEKDAY(TODAY()))"),
            "nextWeek" => format!("AND(ROUNDDOWN({at},0)-TODAY()>(7-WEEKDAY(TODAY())),ROUNDDOWN({at},0)-TODAY()<(15-WEEKDAY(TODAY())))"),
            "lastMonth" => format!("AND(MONTH({at})=MONTH(EDATE(TODAY(),0-1)),YEAR({at})=YEAR(EDATE(TODAY(),0-1)))"),
            "thisMonth" => format!("AND(MONTH({at})=MONTH(TODAY()),YEAR({at})=YEAR(TODAY()))"),
            _ => format!("AND(MONTH({at})=MONTH(EDATE(TODAY(),0+1)),YEAR({at})=YEAR(EDATE(TODAY(),0+1)))"),
        }],
        _ => Vec::new(),
    }
}

const X14_NS: &str = "http://schemas.microsoft.com/office/spreadsheetml/2009/9/main";
const XM_NS: &str = "http://schemas.microsoft.com/office/excel/2006/main";

/// The GUID linking a data bar to its 2010 extension (any GUID will do; ours are stable).
fn bar_guid(sheet: usize, rule: usize) -> String {
    format!("{{A7C1E7A0-5F2B-4C6E-9D1A-{:06X}{:06X}}}", sheet, rule)
}

fn argb(hex: &str) -> String {
    format!("FF{hex}")
}

/// A threshold as the 2007 format writes it (the automatic ends of data bars are 2010 only).
fn cfvo_xml(c: &condfmt::Cfvo, gte: Option<bool>) -> String {
    let ty = match c.kind.as_str() {
        "autoMin" => "min",
        "autoMax" => "max",
        t => t,
    };
    let val = if c.has_value() { format!(" val=\"{}\"", escape(add_prefixes(&c.value).as_str())) } else { String::new() };
    let gte = if gte == Some(false) { " gte=\"0\"" } else { "" };
    format!("<cfvo type=\"{ty}\"{val}{gte}/>")
}

/// The same threshold in the 2010 extension (values as child formulas).
fn x14_cfvo_xml(c: &condfmt::Cfvo) -> String {
    if c.has_value() {
        format!("<x14:cfvo type=\"{}\"><xm:f>{}</xm:f></x14:cfvo>", c.kind, escape(add_prefixes(&c.value).as_str()))
    } else {
        format!("<x14:cfvo type=\"{}\"/>", c.kind)
    }
}

/// The 2010 extension of a data bar: negative bars, axis, border, direction, solid fill.
fn x14_bar_xml(b: &condfmt::DataBar, id: &str, sqref: &str) -> String {
    let mut a = format!(" minLength=\"{}\" maxLength=\"{}\"", b.min_length, b.max_length);
    if b.border.is_some() {
        a.push_str(" border=\"1\"");
    }
    if !b.gradient {
        a.push_str(" gradient=\"0\"");
    }
    if b.direction != "context" {
        a.push_str(&format!(" direction=\"{}\"", b.direction));
    }
    if b.negative_color.is_none() {
        a.push_str(" negativeBarColorSameAsPositive=\"1\"");
    }
    match b.axis.as_str() {
        "middle" => a.push_str(" axisPosition=\"middle\""),
        "none" => a.push_str(" axisPosition=\"none\""),
        _ => {}
    }
    let mut kids = x14_cfvo_xml(&b.min) + &x14_cfvo_xml(&b.max);
    if let Some(c) = &b.border {
        kids.push_str(&format!("<x14:borderColor rgb=\"{}\"/>", argb(c)));
    }
    if let Some(c) = &b.negative_color {
        kids.push_str(&format!("<x14:negativeFillColor rgb=\"{}\"/>", argb(c)));
    }
    kids.push_str("<x14:axisColor rgb=\"FF000000\"/>");
    format!("<x14:conditionalFormatting xmlns:xm=\"{XM_NS}\"><x14:cfRule type=\"dataBar\" id=\"{id}\"><x14:dataBar{a}>{kids}</x14:dataBar></x14:cfRule><xm:sqref>{sqref}</xm:sqref></x14:conditionalFormatting>")
}

/// The `conditionalFormatting` elements of a sheet (`dxf_start` is the dxfId of its first
/// rule), and the content of the sheet's 2010 extension for data bars (empty if none).
fn cf_xml(rules: &[condfmt::Rule], dxf_start: usize, sheet: usize) -> (String, String) {
    let mut out = String::new();
    let mut ext = String::new();
    for (i, r) in rules.iter().enumerate() {
        let sqref: Vec<String> = r.ranges.iter().map(|g| if g.rows() == 1 && g.cols() == 1 { g.start.to_a1() } else { format!("{}:{}", g.start.to_a1(), g.end.to_a1()) }).collect();
        let at = CellRef::new(r.base().0, r.base().1).to_a1();
        // Scales, bars and icons: their own elements, no format
        let visual = match &r.kind {
            Kind::ColorScale { points } => Some(("colorScale", format!(
                "<colorScale>{}{}</colorScale>",
                points.iter().map(|p| cfvo_xml(&p.at, None)).collect::<String>(),
                points.iter().map(|p| format!("<color rgb=\"{}\"/>", argb(&p.color))).collect::<String>()
            ))),
            Kind::IconSet(set) => Some(("iconSet", format!(
                "<iconSet iconSet=\"{}\"{}{}>{}</iconSet>",
                set.set,
                if set.reverse { " reverse=\"1\"" } else { "" },
                if set.show_value { "" } else { " showValue=\"0\"" },
                set.steps.iter().map(|st| cfvo_xml(&st.at, Some(st.gte))).collect::<String>()
            ))),
            Kind::DataBar(b) => {
                let id = bar_guid(sheet, i);
                ext.push_str(&x14_bar_xml(b, &id, &sqref.join(" ")));
                Some(("dataBar", format!(
                    "<dataBar minLength=\"{}\" maxLength=\"{}\"{}>{}{}<color rgb=\"{}\"/></dataBar><extLst><ext uri=\"{{B025F937-C7B1-47D3-B67F-A62EFF666E3E}}\" xmlns:x14=\"{X14_NS}\"><x14:id>{id}</x14:id></ext></extLst>",
                    b.min_length,
                    b.max_length,
                    if b.show_value { "" } else { " showValue=\"0\"" },
                    cfvo_xml(&b.min, None),
                    cfvo_xml(&b.max, None),
                    argb(&b.color)
                )))
            }
            _ => None,
        };
        if let Some((ty, inner)) = visual {
            out.push_str(&format!("<conditionalFormatting sqref=\"{}\"><cfRule type=\"{ty}\" priority=\"{}\">{inner}</cfRule></conditionalFormatting>", sqref.join(" "), i + 1));
            continue;
        }
        let mut attrs = String::new();
        let ty = match &r.kind {
            Kind::CellIs { op, .. } => {
                attrs.push_str(&format!(" operator=\"{op}\""));
                "cellIs"
            }
            Kind::Text { op, text } => {
                let t = match op.as_str() {
                    "contains" => "containsText",
                    "notContains" => "notContainsText",
                    "beginsWith" => "beginsWith",
                    _ => "endsWith",
                };
                let operator = match op.as_str() {
                    "contains" => "containsText",
                    "notContains" => "notContains",
                    other => other,
                };
                attrs.push_str(&format!(" operator=\"{operator}\" text=\"{}\"", escape(text.as_str())));
                t
            }
            Kind::TimePeriod { period } => {
                attrs.push_str(&format!(" timePeriod=\"{period}\""));
                "timePeriod"
            }
            Kind::Duplicate { unique } => if *unique { "uniqueValues" } else { "duplicateValues" },
            Kind::Blanks { not } => if *not { "notContainsBlanks" } else { "containsBlanks" },
            Kind::Errors { not } => if *not { "notContainsErrors" } else { "containsErrors" },
            Kind::Top { rank, percent, bottom } => {
                attrs.push_str(&format!(" rank=\"{rank}\""));
                if *percent {
                    attrs.push_str(" percent=\"1\"");
                }
                if *bottom {
                    attrs.push_str(" bottom=\"1\"");
                }
                "top10"
            }
            Kind::Average { above, equal, std_dev } => {
                if !above {
                    attrs.push_str(" aboveAverage=\"0\"");
                }
                if *equal {
                    attrs.push_str(" equalAverage=\"1\"");
                }
                if *std_dev > 0 {
                    attrs.push_str(&format!(" stdDev=\"{std_dev}\""));
                }
                "aboveAverage"
            }
            Kind::Expression { .. } => "expression",
            Kind::ColorScale { .. } | Kind::DataBar(_) | Kind::IconSet(_) => unreachable!("written above"),
        };
        if r.stop {
            attrs.push_str(" stopIfTrue=\"1\"");
        }
        let formulas: String = cf_formula(&r.kind, &at).iter().map(|f| format!("<formula>{}</formula>", escape(add_prefixes(f).as_str()))).collect();
        out.push_str(&format!(
            "<conditionalFormatting sqref=\"{}\"><cfRule type=\"{ty}\" dxfId=\"{}\" priority=\"{}\"{attrs}>{formulas}</cfRule></conditionalFormatting>",
            sqref.join(" "),
            dxf_start + i,
            i + 1
        ));
    }
    let ext = if ext.is_empty() {
        ext
    } else {
        format!("<extLst><ext uri=\"{{78C0D931-6437-407d-A8EE-F0AAD7539E65}}\" xmlns:x14=\"{X14_NS}\"><x14:conditionalFormattings>{ext}</x14:conditionalFormattings></ext></extLst>")
    };
    (out, ext)
}

/// Cells, formats, sizes and merged areas of one worksheet part.
fn read_sheet(xml: &str, strings: &[String], table: &StyleTable, lossy: &mut Vec<String>) -> Result<LoadedSheet, String> {
    let format_of_style = |s: usize| table.format_of(s);
    let mut tab_color = None;
    let mut zoom = None;
    let mut freeze = None;
    let mut page = crate::engine::page::PageSetup::default();
    let mut fit_to_page = false;
    let mut fit_size: (u32, u32) = (1, 1);
    // Data validation being read (GRD-DAT-011) and which formula
    let mut dvs: Vec<Validation> = Vec::new();
    let mut dv_field = 0u8;
    // AutoFilter being read (GRD-DAT-004): the filter, the column, its lists and conditions
    let mut af: Option<AutoFilter> = None;
    let mut af_col: Option<u32> = None;
    let mut af_values: Option<(Vec<String>, bool)> = None;
    let mut af_custom: Option<(bool, Vec<Cond>)> = None;
    // Conditional formatting being read: the ranges, the rule's attributes and formulas
    let mut cf_sqref: Option<Vec<crate::engine::address::Range>> = None;
    let mut cf_open: Option<(HashMap<String, String>, Vec<String>)> = None;
    let mut cf_rules: Vec<(i64, condfmt::Rule)> = Vec::new();
    let mut in_ext = false;
    // Color scales, data bars, icon sets; 2010 extensions of data bars by id
    let mut visual: Option<VisualRead> = None;
    let mut bar_links: HashMap<String, usize> = HashMap::new();
    let mut bar_ext: Option<(String, BarExt)> = None;
    let mut bar_exts: HashMap<String, BarExt> = HashMap::new();
    let mut formats = Vec::new();
    let mut styles = Vec::new();
    let mut dims = Dims::default();
    let mut styled_beyond_numbers = false;

    let mut entries = Vec::new();
    let mut shared: HashMap<String, (u32, u32, String)> = HashMap::new(); // si -> (row, col, text)
    let mut reader = Reader::from_str(xml);
    // State of the cell being read
    let (mut at, mut typ, mut style) = (None::<CellRef>, String::new(), 0usize);
    let (mut formula, mut value, mut inline) = (None::<String>, None::<String>, String::new());
    let (mut f_shared_si, mut f_is_master) = (None::<String>, false);
    let mut in_tag: &'static str = "";
    loop {
        match reader.read_event() {
            Ok(Event::Empty(e)) if e.local_name().as_ref() == "c" => {
                // An empty cell may still carry a format.
                let s = attr(&e, "s").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
                if let Some(cell) = attr(&e, "r").and_then(|r| CellRef::parse(&r)) {
                    if let Some(code) = format_of_style(s) {
                        formats.push((cell.row, cell.col, code));
                    }
                    if let Some(st) = table.style_of(s) {
                        styles.push((cell.row, cell.col, st));
                    }
                    styled_beyond_numbers |= table.unsupported(s);
                }
            }
            // Zoom of the sheet (GRD-UI-006)
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if e.local_name().as_ref() == "sheetView" => {
                zoom = attr(&e, "zoomScale").and_then(|v| v.parse::<u32>().ok()).filter(|z| (10..=400).contains(z) && *z != 100);
            }
            // Frozen panes (GRD-DAT-015); a split without freezing is not kept
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if e.local_name().as_ref() == "pane" => {
                let n = |k: &str| attr(&e, k).and_then(|v| v.parse::<f64>().ok()).map(|v| v.max(0.0) as u32).unwrap_or(0);
                if attr(&e, "state").is_some_and(|s| s == "frozen" || s == "frozenSplit") && (n("xSplit") > 0 || n("ySplit") > 0) {
                    freeze = Some((n("ySplit"), n("xSplit")));
                }
            }
            // AutoFilter (GRD-DAT-004/005)
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if e.local_name().as_ref() == "autoFilter" => {
                af = attr(&e, "ref").and_then(|r| condfmt::parse_applies(&r).ok()).and_then(|v| v.first().copied()).map(|range| AutoFilter { range, columns: BTreeMap::new(), sort: None });
            }
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if af.is_some() && e.local_name().as_ref() == "filterColumn" => {
                af_col = attr(&e, "colId").and_then(|v| v.parse::<u32>().ok());
            }
            Ok(Event::Start(e)) if af_col.is_some() && e.local_name().as_ref() == "filters" => {
                af_values = Some((Vec::new(), attr(&e, "blank").is_some_and(|v| v == "1" || v == "true")));
            }
            Ok(Event::Empty(e)) if af_col.is_some() && e.local_name().as_ref() == "filters" => {
                let blanks = attr(&e, "blank").is_some_and(|v| v == "1" || v == "true");
                if let (Some(f), Some(c)) = (af.as_mut(), af_col) {
                    f.columns.insert(c, Criteria::Values { values: Vec::new(), blanks });
                }
            }
            Ok(Event::Empty(e)) if af_values.is_some() && e.local_name().as_ref() == "filter" => {
                if let (Some(v), Some(val)) = (af_values.as_mut(), attr(&e, "val")) {
                    v.0.push(val);
                }
            }
            Ok(Event::End(e)) if e.local_name().as_ref() == "filters" => {
                if let (Some(f), Some(c), Some((values, blanks))) = (af.as_mut(), af_col, af_values.take()) {
                    f.columns.insert(c, Criteria::Values { values, blanks });
                }
            }
            Ok(Event::Start(e)) if af_col.is_some() && e.local_name().as_ref() == "customFilters" => {
                af_custom = Some((attr(&e, "and").is_some_and(|v| v == "1" || v == "true"), Vec::new()));
            }
            Ok(Event::Empty(e)) if af_custom.is_some() && e.local_name().as_ref() == "customFilter" => {
                let op = attr(&e, "operator").unwrap_or_else(|| "equal".into());
                if let Some(c) = cond_from_xml(&op, &attr(&e, "val").unwrap_or_default()) {
                    af_custom.as_mut().unwrap().1.push(c);
                }
            }
            Ok(Event::End(e)) if e.local_name().as_ref() == "customFilters" => {
                if let (Some(f), Some(c), Some((and, conds))) = (af.as_mut(), af_col, af_custom.take()) {
                    if !conds.is_empty() {
                        f.columns.insert(c, Criteria::Custom { and, conds });
                    }
                }
            }
            Ok(Event::Empty(e)) if af_col.is_some() && e.local_name().as_ref() == "top10" => {
                let on = |k: &str, d: bool| attr(&e, k).map(|v| v == "1" || v == "true").unwrap_or(d);
                let count = attr(&e, "val").and_then(|v| v.parse::<f64>().ok()).unwrap_or(10.0);
                if let (Some(f), Some(c)) = (af.as_mut(), af_col) {
                    f.columns.insert(c, Criteria::Top { top: on("top", true), percent: on("percent", false), count });
                }
            }
            Ok(Event::Empty(e)) if af_col.is_some() && e.local_name().as_ref() == "dynamicFilter" => {
                match (attr(&e, "type").as_deref(), af.as_mut(), af_col) {
                    (Some(t @ ("aboveAverage" | "belowAverage")), Some(f), Some(c)) => {
                        f.columns.insert(c, Criteria::Average { above: t == "aboveAverage" });
                    }
                    _ => note_lossy(lossy, "filter"),
                }
            }
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if af_col.is_some() && { let n = e.local_name(); n.as_ref() == "dateGroupItem" || n.as_ref() == "colorFilter" || n.as_ref() == "iconFilter" } => {
                note_lossy(lossy, "filter");
            }
            Ok(Event::End(e)) if e.local_name().as_ref() == "filterColumn" => af_col = None,
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if e.local_name().as_ref() == "dataValidation" => {
                let a = all_attrs(&e);
                let on = |k: &str| a.get(k).is_some_and(|v| v == "1" || v == "true");
                let text = |k: &str| a.get(k).cloned().unwrap_or_default();
                let ranges = a.get("sqref").and_then(|q| condfmt::parse_applies(q).ok()).unwrap_or_default();
                let kind = a.get("type").cloned().unwrap_or_else(|| "any".into());
                if !ranges.is_empty() && kind != "none" {
                    dvs.push(Validation {
                        ranges,
                        kind,
                        op: a.get("operator").cloned().unwrap_or_else(|| "between".into()),
                        f1: String::new(),
                        f2: String::new(),
                        allow_blank: on("allowBlank"),
                        dropdown: !on("showDropDown"),
                        show_prompt: on("showInputMessage"),
                        prompt_title: text("promptTitle"),
                        prompt: text("prompt"),
                        show_error: on("showErrorMessage"),
                        error_style: a.get("errorStyle").cloned().unwrap_or_else(|| "stop".into()),
                        error_title: text("errorTitle"),
                        error: text("error"),
                    });
                }
            }
            Ok(Event::Start(e)) if !dvs.is_empty() && (e.local_name().as_ref() == "formula1" || e.local_name().as_ref() == "formula2") => {
                dv_field = if e.local_name().as_ref() == "formula1" { 1 } else { 2 };
                in_tag = "dv";
            }
            Ok(Event::End(e)) if e.local_name().as_ref() == "formula1" || e.local_name().as_ref() == "formula2" => in_tag = "",
            // Page setup (GRD-PGS-001/004/005/008)
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if e.local_name().as_ref() == "pageSetUpPr" => {
                fit_to_page = attr(&e, "fitToPage").is_some_and(|v| v == "1" || v == "true");
            }
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if e.local_name().as_ref() == "printOptions" => {
                let on = |k: &str| attr(&e, k).is_some_and(|v| v == "1" || v == "true");
                page.gridlines = on("gridLines");
                page.headings = on("headings");
                page.center_h = on("horizontalCentered");
                page.center_v = on("verticalCentered");
            }
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if e.local_name().as_ref() == "pageMargins" => {
                let n = |k: &str, d: f64| attr(&e, k).and_then(|v| v.parse::<f64>().ok()).unwrap_or(d);
                page.left = n("left", page.left);
                page.right = n("right", page.right);
                page.top = n("top", page.top);
                page.bottom = n("bottom", page.bottom);
                page.header_margin = n("header", page.header_margin);
                page.footer_margin = n("footer", page.footer_margin);
            }
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if e.local_name().as_ref() == "pageSetup" => {
                let n = |k: &str| attr(&e, k).and_then(|v| v.parse::<u32>().ok());
                page.landscape = attr(&e, "orientation").is_some_and(|v| v == "landscape");
                page.paper = n("paperSize").unwrap_or(9);
                page.scale = n("scale").unwrap_or(100).clamp(10, 400);
                fit_size = (n("fitToWidth").unwrap_or(1), n("fitToHeight").unwrap_or(1));
                if attr(&e, "useFirstPageNumber").is_some_and(|v| v == "1" || v == "true") {
                    page.first_page = n("firstPageNumber");
                }
                page.over_then_down = attr(&e, "pageOrder").is_some_and(|v| v == "overThenDown");
            }
            Ok(Event::Start(e)) if e.local_name().as_ref() == "oddHeader" => in_tag = "hh",
            Ok(Event::Start(e)) if e.local_name().as_ref() == "oddFooter" => in_tag = "hf",
            Ok(Event::End(e)) if e.local_name().as_ref() == "oddHeader" || e.local_name().as_ref() == "oddFooter" => in_tag = "",
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if e.local_name().as_ref() == "tabColor" => {
                // ARGB; theme colors are not resolved yet
                tab_color = attr(&e, "rgb").filter(|v| v.len() == 8).map(|v| v[2..].to_ascii_uppercase());
            }
            // Merged areas (GRD-FMT-009)
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if e.local_name().as_ref() == "mergeCell" => {
                let area = attr(&e, "ref").and_then(|r| {
                    let (a, b) = r.split_once(':')?;
                    Some(crate::engine::address::Range::new(CellRef::parse(a)?, CellRef::parse(b)?))
                });
                match area {
                    Some(g) if g.rows() * g.cols() > 1 && !dims.merges.iter().any(|m| crate::engine::merge::overlaps(m, &g)) => {
                        let g = crate::engine::address::Range::new(CellRef::new(g.start.row, g.start.col), CellRef::new(g.end.row, g.end.col));
                        dims.merges.push(g);
                    }
                    _ => log::warn!("xlsx: merged area ignored: {:?}", attr(&e, "ref")),
                }
            }
            // Sizes of rows and columns (GRD-FMT-011/012). Formatting of whole rows or columns
            // is not kept yet.
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if matches!(e.local_name().as_ref() as &str, "row" | "col" | "sheetFormatPr") => {
                let num = |k: &str| attr(&e, k).and_then(|v| v.parse::<f64>().ok());
                let on = |k: &str| matches!(attr(&e, k).as_deref(), Some("1" | "true"));
                match e.local_name().as_ref() as &str {
                    "sheetFormatPr" => {
                        dims.default_row_height = num("defaultRowHeight").filter(|h| *h != dims::STANDARD_ROW_HEIGHT);
                        dims.default_col_width = num("defaultColWidth")
                            .or_else(|| num("baseColWidth").map(|b| ((b * 7.0 + 5.0) / 7.0 * 256.0).trunc() / 256.0))
                            .filter(|w| *w != dims::STANDARD_COL_WIDTH);
                    }
                    "col" => {
                        styled_beyond_numbers |= attr(&e, "style").is_some_and(|v| v != "0");
                        if let (Some(min), Some(max)) = (num("min"), num("max")) {
                            let default_w = dims.default_col_width.unwrap_or(dims::STANDARD_COL_WIDTH);
                            let width = num("width").filter(|w| on("customWidth") || (attr(&e, "customWidth").is_none() && *w != default_w));
                            let d = dims::Dim { size: width, hidden: on("hidden"), filtered: false };
                            let (min, max) = ((min as u32).max(1), (max as u32).min(MAX_DIM_COLS));
                            if (d.size.is_some() || d.hidden) && max >= min {
                                if max - min >= LONG_COL_RUN && !d.hidden {
                                    // A run to the end of the sheet (as LibreOffice writes): the
                                    // width of every other column, i.e. the default.
                                    dims.default_col_width = d.size.filter(|w| *w != dims::STANDARD_COL_WIDTH);
                                } else {
                                    for c in min..=max {
                                        dims.cols.insert(c - 1, d.clone());
                                    }
                                }
                            }
                        }
                    }
                    _ => {
                        let styled = attr(&e, "s").is_some_and(|v| v != "0") && on("customFormat");
                        styled_beyond_numbers |= styled;
                        if let Some(r) = num("r") {
                            let height = num("ht").filter(|_| on("customHeight"));
                            if height.is_some() || on("hidden") {
                                dims.rows.insert(r as u32 - 1, dims::Dim { size: height, hidden: on("hidden"), filtered: false });
                            }
                        }
                    }
                }
            }
            Ok(Event::Start(e)) if e.local_name().as_ref() == "c" => {
                at = attr(&e, "r").and_then(|r| CellRef::parse(&r));
                typ = attr(&e, "t").unwrap_or_default();
                style = attr(&e, "s").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
                formula = None;
                value = None;
                inline.clear();
                f_shared_si = None;
                f_is_master = false;
            }
            // Conditional formatting (GRD-FMT-020); the extension list holds rules this
            // version does not read yet.
            Ok(Event::Start(e)) if e.local_name().as_ref() == "extLst" => in_ext = true,
            Ok(Event::End(e)) if e.local_name().as_ref() == "extLst" => in_ext = false,
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if !in_ext && e.local_name().as_ref() == "conditionalFormatting" => {
                cf_sqref = attr(&e, "sqref").and_then(|s| condfmt::parse_applies(&s).ok());
            }
            Ok(Event::Start(e)) if e.local_name().as_ref() == "cfRule" => {
                let attrs = all_attrs(&e);
                let ty = attrs.get("type").map(String::as_str).unwrap_or("?");
                if in_ext {
                    // Only the extension of a data bar is understood
                    match attrs.get("id") {
                        Some(id) if ty == "dataBar" => bar_ext = Some((id.clone(), BarExt::default())),
                        _ => note_cf_lossy(lossy, ty),
                    }
                } else if matches!(ty, "colorScale" | "dataBar" | "iconSet") {
                    visual = Some(VisualRead { rule: attrs, ..Default::default() });
                } else {
                    cf_open = Some((attrs, Vec::new()));
                }
            }
            // Inside a scale, bar or icon set (2007 part, or 2010 extension of a bar)
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if (visual.is_some() || bar_ext.is_some()) && matches!(e.local_name().as_ref() as &str, "colorScale" | "dataBar" | "iconSet" | "cfvo" | "color" | "id" | "fillColor" | "borderColor" | "negativeFillColor" | "axisColor") => {
                let name = (e.local_name().as_ref() as &str).to_string();
                let attrs = all_attrs(&e);
                if let Some((_, x)) = bar_ext.as_mut() {
                    match name.as_str() {
                        "dataBar" => x.attrs = attrs,
                        "cfvo" => x.cfvo_types.push(attrs.get("type").cloned().unwrap_or_default()),
                        "colorScale" | "iconSet" | "color" | "id" => {}
                        _ => {
                            x.colors.insert(name, cf_color(&attrs));
                        }
                    }
                } else if let Some(v) = visual.as_mut() {
                    match name.as_str() {
                        "colorScale" | "dataBar" | "iconSet" => v.own = attrs,
                        "cfvo" => v.cfvos.push(attrs),
                        "color" => v.colors.push(cf_color(&attrs)),
                        "id" => in_tag = "x14id",
                        _ => {}
                    }
                }
            }
            // A rule without formulas (duplicates, blanks …)
            Ok(Event::Empty(e)) if e.local_name().as_ref() == "cfRule" => {
                let attrs = all_attrs(&e);
                let rule = if in_ext { None } else { cf_sqref.clone().and_then(|ranges| cf_rule_from(&attrs, Vec::new(), ranges, &table.dxfs)) };
                match rule {
                    Some(r) => cf_rules.push(r),
                    None => note_cf_lossy(lossy, attrs.get("type").map(String::as_str).unwrap_or("?")),
                }
            }
            Ok(Event::Start(e)) if cf_open.is_some() && e.local_name().as_ref() == "formula" => {
                in_tag = "cf";
                if let Some((_, fs)) = cf_open.as_mut() {
                    fs.push(String::new());
                }
            }
            Ok(Event::End(e)) if e.local_name().as_ref() == "formula" => in_tag = "",
            Ok(Event::End(e)) if e.local_name().as_ref() == "id" && in_tag == "x14id" => in_tag = "",
            Ok(Event::End(e)) if e.local_name().as_ref() == "cfRule" && bar_ext.is_some() => {
                if let Some((id, x)) = bar_ext.take() {
                    bar_exts.insert(id, x);
                }
            }
            Ok(Event::End(e)) if e.local_name().as_ref() == "cfRule" && visual.is_some() => {
                let v = visual.take().unwrap_or_default();
                let ty = v.rule.get("type").cloned().unwrap_or_default();
                match cf_sqref.clone().and_then(|ranges| visual_rule(&v, ranges)) {
                    Some(r) => {
                        if !v.id.is_empty() {
                            bar_links.insert(v.id.clone(), cf_rules.len());
                        }
                        cf_rules.push(r);
                    }
                    None => note_cf_lossy(lossy, &ty),
                }
            }
            Ok(Event::End(e)) if e.local_name().as_ref() == "cfRule" => {
                if let (Some((attrs, formulas)), Some(ranges)) = (cf_open.take(), cf_sqref.clone()) {
                    match cf_rule_from(&attrs, formulas, ranges, &table.dxfs) {
                        Some(r) => cf_rules.push(r),
                        None => note_cf_lossy(lossy, attrs.get("type").map(String::as_str).unwrap_or("?")),
                    }
                }
            }
            Ok(Event::Start(e)) => match e.local_name().as_ref() as &str {
                "f" => {
                    in_tag = "f";
                    formula = Some(String::new());
                    if attr(&e, "t").as_deref() == Some("shared") {
                        f_shared_si = attr(&e, "si");
                        f_is_master = attr(&e, "ref").is_some();
                    }
                    if attr(&e, "t").as_deref() == Some("array") && !lossy.iter().any(|l| l == "array") {
                        lossy.push("array".into());
                    }
                }
                "v" => in_tag = "v",
                "t" => in_tag = "t",
                _ => {}
            },
            Ok(Event::Empty(e)) if e.local_name().as_ref() == "f" => {
                // Shared formula reference without text: expanded from its master later.
                if attr(&e, "t").as_deref() == Some("shared") {
                    f_shared_si = attr(&e, "si");
                    formula = Some(String::new());
                }
            }
            Ok(Event::Text(t)) => {
                let txt = t.xml10_content().into_owned();
                match in_tag {
                    "f" => formula.get_or_insert_with(String::new).push_str(&txt),
                    "v" => value.get_or_insert_with(String::new).push_str(&txt),
                    "t" => inline.push_str(&txt),
                    "cf" => {
                        if let Some(f) = cf_open.as_mut().and_then(|c| c.1.last_mut()) {
                            f.push_str(&txt);
                        }
                    }
                    "dv" => {
                        if let Some(v) = dvs.last_mut() {
                            if dv_field == 1 { v.f1.push_str(&txt) } else { v.f2.push_str(&txt) }
                        }
                    }
                    "hh" => page.header.push_str(&txt),
                    "hf" => page.footer.push_str(&txt),
                    "x14id" => {
                        if let Some(v) = visual.as_mut() {
                            v.id.push_str(txt.trim());
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::GeneralRef(r)) => {
                let ch = ref_text(&r);
                match in_tag {
                    "f" => formula.get_or_insert_with(String::new).push_str(&ch),
                    "v" => value.get_or_insert_with(String::new).push_str(&ch),
                    "t" => inline.push_str(&ch),
                    "cf" => {
                        if let Some(f) = cf_open.as_mut().and_then(|c| c.1.last_mut()) {
                            f.push_str(&ch);
                        }
                    }
                    "dv" => {
                        if let Some(v) = dvs.last_mut() {
                            if dv_field == 1 { v.f1.push_str(&ch) } else { v.f2.push_str(&ch) }
                        }
                    }
                    "hh" => page.header.push_str(&ch),
                    "hf" => page.footer.push_str(&ch),
                    _ => {}
                }
            }
            Ok(Event::End(e)) => match e.local_name().as_ref() as &str {
                "f" | "v" | "t" => in_tag = "",
                "c" => {
                    let Some(cell) = at.take() else { continue };
                    if let Some(code) = format_of_style(style) {
                        formats.push((cell.row, cell.col, code));
                    }
                    if let Some(st) = table.style_of(style) {
                        styles.push((cell.row, cell.col, st));
                    }
                    styled_beyond_numbers |= table.unsupported(style);
                    let cached = match typ.as_str() {
                        "s" => value.as_deref().and_then(|v| v.parse::<usize>().ok()).and_then(|i| strings.get(i).cloned()).map(Value::Text).unwrap_or(Value::Empty),
                        "inlineStr" => Value::Text(inline.clone()),
                        "str" => Value::Text(value.clone().unwrap_or_default()),
                        "b" => Value::Bool(value.as_deref() == Some("1")),
                        "e" => Value::Error(value.as_deref().and_then(ErrorKind::parse).unwrap_or(ErrorKind::Value)),
                        _ => value.as_deref().and_then(|v| v.parse::<f64>().ok()).map(Value::Number).unwrap_or(Value::Empty),
                    };
                    let mut ftext = formula.take().map(|f| strip_prefixes(&f));
                    if let Some(si) = &f_shared_si {
                        if f_is_master {
                            if let Some(f) = &ftext {
                                shared.insert(si.clone(), (cell.row, cell.col, f.clone()));
                            }
                        } else if ftext.as_deref().is_none_or(str::is_empty) {
                            ftext = shared.get(si).map(|(r0, c0, f)| match parser::parse(f) {
                                Ok(e) => parser::to_text(&parser::shift(&e, cell.row as i64 - *r0 as i64, cell.col as i64 - *c0 as i64)),
                                Err(_) => f.clone(),
                            });
                        }
                    }
                    let input = match ftext {
                        Some(f) if !f.is_empty() => format!("={f}"),
                        _ => invariant_input(&cached),
                    };
                    if !input.is_empty() {
                        entries.push((cell.row, cell.col, input, cached));
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("damaged worksheet XML: {e}")),
            _ => {}
        }
    }
    if styled_beyond_numbers && !lossy.iter().any(|l| l == "formatting") {
        lossy.push("formatting".into());
    }
    for (id, x) in &bar_exts {
        match bar_links.get(id).and_then(|&i| cf_rules.get_mut(i)) {
            Some((_, condfmt::Rule { kind: Kind::DataBar(b), .. })) => apply_bar_ext(b, x),
            _ => note_cf_lossy(lossy, "dataBar (2010 only)"),
        }
    }
    cf_rules.sort_by_key(|r| r.0);
    let cf = cf_rules.into_iter().map(|r| r.1).collect();
    // Rows hidden inside a filter with criteria are the filter's
    if let Some(f) = &af {
        if !f.columns.is_empty() {
            for r in f.range.start.row + 1..=f.range.end.row {
                if let Some(d) = dims.rows.get_mut(&r).filter(|d| d.hidden) {
                    d.hidden = false;
                    d.filtered = true;
                }
            }
        }
    }
    dims.filter = af;
    for v in &mut dvs {
        v.f1 = strip_prefixes(&v.f1);
        v.f2 = strip_prefixes(&v.f2);
    }
    dims.validations = dvs;
    if fit_to_page {
        page.fit = Some(fit_size);
    }
    Ok(LoadedSheet { name: String::new(), entries, formats, styles, dims, state: None, tab_color, cf, zoom, freeze, page })
}

/* ---------------------------------------------------------------- writing */

/// One worksheet to write.
pub struct SheetOut {
    pub name: String,
    pub entries: Vec<Entry>,
    pub formats: Vec<(u32, u32, String)>,
    pub styles: Vec<(u32, u32, Style)>,
    pub dims: Dims,
    pub state: Option<String>,
    pub tab_color: Option<String>,
    pub cf: Vec<condfmt::Rule>,
    pub zoom: Option<u32>,
    pub freeze: Option<(u32, u32)>,
    pub page: crate::engine::page::PageSetup,
}

pub struct WriteInfo<'a> {
    /// Document properties (GRD-IO-016); the author fills an empty creator
    pub props: crate::engine::page::DocProps,
    /// Defined names, scope = index of the sheet in the file
    pub names: Vec<DefinedName>,
    pub author: &'a str,
    pub default_font: Option<&'a (String, f64)>,
    /// Index of the sheet shown on opening.
    pub active: usize,
}

impl SheetOut {
    /// What a sheet of the workbook writes.
    pub fn of(s: &crate::engine::sheet::Sheet) -> SheetOut {
        SheetOut {
            name: s.name.clone(),
            entries: s.entries(),
            formats: s.formats(),
            styles: s.styles(),
            dims: s.dims().clone(),
            state: s.state.clone(),
            tab_color: s.tab_color.clone(),
            cf: s.cf.clone(),
            zoom: s.zoom,
            freeze: s.freeze,
            page: s.page.clone(),
        }
    }
}

/// Replaces the workbook's sheets with those of a file read. Returns how many formulas this
/// version could not read (kept as they are).
pub fn into_workbook(book: &mut crate::engine::workbook::Workbook, loaded: Loaded) -> usize {
    let mut preserved = 0;
    let mut sheets = Vec::new();
    for ls in loaded.sheets {
        let mut s = book.make_sheet(&ls.name);
        preserved += s.load(ls.entries, ls.formats);
        s.load_styles(ls.styles, loaded.default_font.clone());
        s.load_dims(ls.dims);
        s.state = ls.state;
        s.tab_color = ls.tab_color;
        s.cf = ls.cf;
        s.zoom = ls.zoom;
        s.freeze = ls.freeze;
        s.page = ls.page;
        sheets.push(s);
    }
    book.replace(sheets, loaded.active);
    book.names = loaded.names.into_iter().map(|(mut d, at)| {
        d.scope = at.and_then(|i| book.sheets.get(i)).map(|s| s.id);
        d
    }).collect();
    book.props = loaded.props;
    book.refresh_names();
    book.refresh_tables();
    preserved
}

/// The style table is shared by all sheets: cells are told apart by putting the sheet index
/// above the row bits (rows fit in 20 bits).
const SHEET_SHIFT: u32 = 20;

fn cell_xml(out: &mut String, strings: &mut Vec<String>, index: &mut HashMap<String, usize>, r: u32, c: u32, input: &str, value: &Value, style: usize) {
    let a1 = if style == 0 { CellRef::new(r, c).to_a1() } else { format!("{}\" s=\"{style}", CellRef::new(r, c).to_a1()) };
    let mut sst = |s: &str| -> usize {
        if let Some(&i) = index.get(s) {
            return i;
        }
        strings.push(s.to_string());
        index.insert(s.to_string(), strings.len() - 1);
        strings.len() - 1
    };
    if let Some(f) = input.strip_prefix('=').filter(|f| !f.is_empty()) {
        // Table references to the current row are written the long way, as files do
        let long = if f.contains('[') { crate::engine::parser::parse(f).map(|e| crate::engine::parser::to_file_text(&e)).unwrap_or_else(|_| f.to_string()) } else { f.to_string() };
        let f = escape(&add_prefixes(&long)).into_owned();
        let (t, v) = match value {
            Value::Number(n) => ("", format!("{n}")),
            Value::Text(s) => (" t=\"str\"", escape(s.as_str()).into_owned()),
            Value::Bool(b) => (" t=\"b\"", (if *b { "1" } else { "0" }).into()),
            Value::Error(e) => (" t=\"e\"", e.code().into()),
            Value::Empty => ("", String::new()),
        };
        if v.is_empty() {
            out.push_str(&format!("<c r=\"{a1}\"{t}><f>{f}</f></c>"));
        } else {
            out.push_str(&format!("<c r=\"{a1}\"{t}><f>{f}</f><v>{v}</v></c>"));
        }
        return;
    }
    match value {
        Value::Empty => {
            if style != 0 {
                out.push_str(&format!("<c r=\"{a1}\"/>"));
            }
        }
        Value::Number(n) => out.push_str(&format!("<c r=\"{a1}\"><v>{n}</v></c>")),
        Value::Text(s) => out.push_str(&format!("<c r=\"{a1}\" t=\"s\"><v>{}</v></c>", sst(s))),
        Value::Bool(b) => out.push_str(&format!("<c r=\"{a1}\" t=\"b\"><v>{}</v></c>", if *b { 1 } else { 0 })),
        Value::Error(e) => out.push_str(&format!("<c r=\"{a1}\" t=\"e\"><v>{}</v></c>", e.code())),
    }
}

/// The worksheet part of one sheet.
fn sheet_xml(sh: &SheetOut, i: usize, selected: bool, dxf_start: usize, style_of: &HashMap<(u32, u32), usize>, strings: &mut Vec<String>, index: &mut HashMap<String, usize>) -> String {
    // Cells with content and formatted empty cells, row by row.
    let mut all: std::collections::BTreeMap<(u32, u32), (&str, Value)> = std::collections::BTreeMap::new();
    for (r, c, input, value) in &sh.entries {
        all.insert((*r, *c), (input.as_str(), value.clone()));
    }
    for (r, c) in sh.formats.iter().map(|f| (f.0, f.1)).chain(sh.styles.iter().map(|s| (s.0, s.1))) {
        all.entry((r, c)).or_insert(("", Value::Empty));
    }
    // Row by row: cells, and rows that only have a height or are hidden.
    let mut by_row: std::collections::BTreeMap<u32, String> = sh.dims.rows.keys().map(|r| (*r, String::new())).collect();
    let mut last = (0u32, 0u32);
    for (&(r, c), (input, value)) in &all {
        let out = by_row.entry(r).or_default();
        cell_xml(out, strings, index, r, c, input, value, style_of.get(&(r | ((i as u32) << SHEET_SHIFT), c)).copied().unwrap_or(0));
        last = (last.0.max(r), last.1.max(c));
    }
    let mut rows = String::new();
    for (r, cells) in by_row {
        let mut attrs = format!(" r=\"{}\"", r + 1);
        if let Some(d) = sh.dims.rows.get(&r) {
            if let Some(h) = d.size {
                attrs.push_str(&format!(" ht=\"{h}\" customHeight=\"1\""));
            }
            if d.hidden || d.filtered {
                attrs.push_str(" hidden=\"1\"");
            }
        }
        if cells.is_empty() {
            rows.push_str(&format!("<row{attrs}/>"));
        } else {
            rows.push_str(&format!("<row{attrs}>{cells}</row>"));
        }
    }
    // Consecutive columns with the same width and visibility make one <col> run.
    let mut cols = String::new();
    let default_w = sh.dims.default_col_width.unwrap_or(dims::STANDARD_COL_WIDTH);
    let mut run: Option<(u32, u32, &dims::Dim)> = None;
    let flush = |cols: &mut String, run: Option<(u32, u32, &dims::Dim)>| {
        if let Some((a, b, d)) = run {
            let w = d.size.unwrap_or(default_w);
            let custom = if d.size.is_some() { " customWidth=\"1\"" } else { "" };
            let hidden = if d.hidden { " hidden=\"1\"" } else { "" };
            cols.push_str(&format!("<col min=\"{}\" max=\"{}\" width=\"{w}\"{custom}{hidden}/>", a + 1, b + 1));
        }
    };
    for (c, d) in &sh.dims.cols {
        run = match run {
            Some((a, b, prev)) if b + 1 == *c && prev == d => Some((a, *c, prev)),
            other => {
                flush(&mut cols, other);
                Some((*c, *c, d))
            }
        };
    }
    flush(&mut cols, run);
    let cols = if cols.is_empty() { String::new() } else { format!("<cols>{cols}</cols>") };
    let mut format_pr = format!("<sheetFormatPr defaultRowHeight=\"{}\"", sh.dims.default_row_height.unwrap_or(dims::STANDARD_ROW_HEIGHT));
    if let Some(w) = sh.dims.default_col_width {
        format_pr.push_str(&format!(" defaultColWidth=\"{w}\""));
    }
    format_pr.push_str("/>");
    let dimension = if all.is_empty() { "A1".to_string() } else { format!("A1:{}", CellRef::new(last.0, last.1).to_a1()) };
    let merges = if sh.dims.merges.is_empty() {
        String::new()
    } else {
        let list: String = sh.dims.merges.iter().map(|m| format!("<mergeCell ref=\"{}:{}\"/>", m.start.to_a1(), m.end.to_a1())).collect();
        format!("<mergeCells count=\"{}\">{list}</mergeCells>", sh.dims.merges.len())
    };
    let ns = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
    let rns = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let pg = &sh.page;
    let tab = sh.tab_color.as_ref().map(|c| format!("<tabColor rgb=\"FF{c}\"/>")).unwrap_or_default();
    let fit_pr = if pg.fit.is_some() { "<pageSetUpPr fitToPage=\"1\"/>" } else { "" };
    let sheet_pr = if tab.is_empty() && fit_pr.is_empty() { String::new() } else { format!("<sheetPr>{tab}{fit_pr}</sheetPr>") };
    // Page setup (GRD-PGS-001/004/005/008)
    let b = |v: bool| if v { "1" } else { "0" };
    let print_options = if pg.gridlines || pg.headings || pg.center_h || pg.center_v {
        format!("<printOptions horizontalCentered=\"{}\" verticalCentered=\"{}\" headings=\"{}\" gridLines=\"{}\"/>", b(pg.center_h), b(pg.center_v), b(pg.headings), b(pg.gridlines))
    } else {
        String::new()
    };
    let margins = format!("<pageMargins left=\"{}\" right=\"{}\" top=\"{}\" bottom=\"{}\" header=\"{}\" footer=\"{}\"/>", pg.left, pg.right, pg.top, pg.bottom, pg.header_margin, pg.footer_margin);
    let mut setup_attrs = format!(" paperSize=\"{}\" orientation=\"{}\"", pg.paper, if pg.landscape { "landscape" } else { "portrait" });
    if pg.scale != 100 {
        setup_attrs.push_str(&format!(" scale=\"{}\"", pg.scale));
    }
    if let Some((w, h)) = pg.fit {
        setup_attrs.push_str(&format!(" fitToWidth=\"{w}\" fitToHeight=\"{h}\""));
    }
    if let Some(f) = pg.first_page {
        setup_attrs.push_str(&format!(" firstPageNumber=\"{f}\" useFirstPageNumber=\"1\""));
    }
    if pg.over_then_down {
        setup_attrs.push_str(" pageOrder=\"overThenDown\"");
    }
    let page_setup = format!("<pageSetup{setup_attrs}/>");
    let header_footer = if pg.header.is_empty() && pg.footer.is_empty() {
        String::new()
    } else {
        let h = if pg.header.is_empty() { String::new() } else { format!("<oddHeader>{}</oddHeader>", escape(pg.header.as_str())) };
        let f = if pg.footer.is_empty() { String::new() } else { format!("<oddFooter>{}</oddFooter>", escape(pg.footer.as_str())) };
        format!("<headerFooter>{h}{f}</headerFooter>")
    };
    let zoom = sh.zoom.filter(|z| *z != 100).map(|z| format!(" zoomScale=\"{z}\" zoomScaleNormal=\"{z}\"")).unwrap_or_default();
    let pane = match sh.freeze {
        Some((r, c)) if r > 0 || c > 0 => {
            let active = match (r > 0, c > 0) {
                (true, true) => "bottomRight",
                (true, false) => "bottomLeft",
                _ => "topRight",
            };
            let xs = if c > 0 { format!(" xSplit=\"{c}\"") } else { String::new() };
            let ys = if r > 0 { format!(" ySplit=\"{r}\"") } else { String::new() };
            format!("<pane{xs}{ys} topLeftCell=\"{}\" activePane=\"{active}\" state=\"frozen\"/>", CellRef::new(r, c).to_a1())
        }
        _ => String::new(),
    };
    let selected_attr = if selected { " tabSelected=\"1\"" } else { "" };
    let views = if pane.is_empty() {
        format!("<sheetViews><sheetView workbookViewId=\"0\"{selected_attr}{zoom}/></sheetViews>")
    } else {
        format!("<sheetViews><sheetView workbookViewId=\"0\"{selected_attr}{zoom}>{pane}</sheetView></sheetViews>")
    };
    let auto_filter = sh.dims.filter.as_ref().map(filter_xml).unwrap_or_default();
    let validations = validations_xml(&sh.dims.validations);
    let drawing = if sh.dims.charts.is_empty() { String::new() } else { "<drawing r:id=\"rIdD1\"/>".to_string() };
    let table_parts = if sh.dims.tables.is_empty() {
        String::new()
    } else {
        let list: String = (1..=sh.dims.tables.len()).map(|j| format!("<tablePart r:id=\"rIdT{j}\"/>")).collect();
        format!("<tableParts count=\"{}\">{list}</tableParts>", sh.dims.tables.len())
    };
    let (cf, ext) = cf_xml(&sh.cf, dxf_start, i);
    let sheet = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<worksheet xmlns=\"{ns}\" xmlns:r=\"{rns}\">{sheet_pr}<dimension ref=\"{dimension}\"/>{views}{format_pr}{cols}<sheetData>{rows}</sheetData>{auto_filter}{merges}{cf}{validations}{print_options}{margins}{page_setup}{header_footer}{drawing}{table_parts}{ext}</worksheet>",
    );
    sheet
}

pub fn write(path: &Path, sheets: &[SheetOut], info: &WriteInfo) -> Result<(), String> {
    let all_formats: Vec<_> = sheets.iter().enumerate().flat_map(|(i, sh)| sh.formats.iter().map(move |(r, c, f)| (r | ((i as u32) << SHEET_SHIFT), *c, f.clone()))).collect();
    let all_styles: Vec<_> = sheets.iter().enumerate().flat_map(|(i, sh)| sh.styles.iter().map(move |(r, c, st)| (r | ((i as u32) << SHEET_SHIFT), *c, st.clone()))).collect();
    // Conditional formats of every sheet, in order: dxfId = position
    let dxfs: Vec<CfFormat> = sheets.iter().flat_map(|sh| sh.cf.iter().map(|r| r.format.clone())).collect();
    let dxf_starts: Vec<usize> = sheets.iter().scan(0, |acc, sh| {
        let start = *acc;
        *acc += sh.cf.len();
        Some(start)
    }).collect();
    let (styles_xml, style_of) = xlsx_styles::write(&all_formats, &all_styles, info.default_font, &dxfs);
    let mut strings = Vec::new();
    let mut index = HashMap::new();
    let parts_xml: Vec<String> = sheets
        .iter()
        .enumerate()
        .map(|(i, sh)| sheet_xml(sh, i, i == info.active, dxf_starts[i], &style_of, &mut strings, &mut index))
        .collect();
    let ns = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
    let rns = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let sst = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<sst xmlns=\"{ns}\" count=\"{n}\" uniqueCount=\"{n}\">{}</sst>",
        strings.iter().map(|s| {
            let space = if s.starts_with(' ') || s.ends_with(' ') || s.contains('\n') { " xml:space=\"preserve\"" } else { "" };
            format!("<si><t{space}>{}</t></si>", escape(s.as_str()))
        }).collect::<String>(),
        n = strings.len()
    );
    let n = sheets.len();
    let sheet_list: String = sheets
        .iter()
        .enumerate()
        .map(|(i, sh)| {
            let state = sh.state.as_ref().map(|s| format!(" state=\"{s}\"")).unwrap_or_default();
            format!("<sheet name=\"{}\" sheetId=\"{}\"{state} r:id=\"rId{}\"/>", escape(sh.name.as_str()), i + 1, i + 3)
        })
        .collect();
    // The filtered ranges as the reference names them (_xlnm._FilterDatabase)
    let names: String = sheets
        .iter()
        .enumerate()
        .filter_map(|(i, sh)| {
            let g = sh.dims.filter.as_ref()?.range;
            let abs = |c: CellRef| format!("${}${}", crate::engine::address::col_to_letters(c.col), c.row + 1);
            Some(format!("<definedName name=\"_xlnm._FilterDatabase\" localSheetId=\"{i}\" hidden=\"1\">{}!{}:{}</definedName>", escape(crate::engine::parser::quote_sheet(&sh.name).as_str()), abs(g.start), abs(g.end)))
        })
        .collect();
    let mut names = names;
    for d in &info.names {
        let local = d.scope.map(|i| format!(" localSheetId=\"{i}\"")).unwrap_or_default();
        let hidden = if d.hidden { " hidden=\"1\"" } else { "" };
        let comment = d.comment.as_ref().map(|c| format!(" comment=\"{}\"", escape(c.as_str()))).unwrap_or_default();
        names.push_str(&format!("<definedName name=\"{}\"{local}{hidden}{comment}>{}</definedName>", escape(d.name.as_str()), escape(add_prefixes(&d.formula).as_str())));
    }
    let names = if names.is_empty() { names } else { format!("<definedNames>{names}</definedNames>") };
    let workbook = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<workbook xmlns=\"{ns}\" xmlns:r=\"{rns}\"><bookViews><workbookView activeTab=\"{}\"/></bookViews><sheets>{sheet_list}</sheets>{names}<calcPr calcId=\"191029\" fullCalcOnLoad=\"1\"/></workbook>",
        info.active
    );
    let sheet_rels: String = (0..n)
        .map(|i| format!("<Relationship Id=\"rId{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet{}.xml\"/>", i + 3, i + 1))
        .collect();
    let wb_rels = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings\" Target=\"sharedStrings.xml\"/><Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>{sheet_rels}</Relationships>");
    let mut sheet_types: String = (0..n)
        .map(|i| format!("<Override PartName=\"/xl/worksheets/sheet{}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>", i + 1))
        .collect();
    // Tables (GRD-TBL-001): one part each, linked from its sheet
    let mut table_files: Vec<(String, String)> = Vec::new();
    let mut k = 0;
    let mut chart_n = 0;
    let mut drawing_n = 0;
    for (i, sh) in sheets.iter().enumerate() {
        if sh.dims.tables.is_empty() && sh.dims.charts.is_empty() {
            continue;
        }
        let mut rels = String::new();
        // Charts (GRD-CHT-001): one drawing part per sheet, one chart part per chart
        if !sh.dims.charts.is_empty() {
            drawing_n += 1;
            rels.push_str(&format!("<Relationship Id=\"rIdD1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing\" Target=\"../drawings/drawing{drawing_n}.xml\"/>"));
            let mut drels = String::new();
            for (j, c) in sh.dims.charts.iter().enumerate() {
                chart_n += 1;
                drels.push_str(&format!("<Relationship Id=\"rIdC{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart\" Target=\"../charts/chart{chart_n}.xml\"/>", j + 1));
                table_files.push((format!("xl/charts/chart{chart_n}.xml"), super::xlsx_charts::chart_xml(c)));
                sheet_types.push_str(&format!("<Override PartName=\"/xl/charts/chart{chart_n}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.drawingml.chart+xml\"/>"));
            }
            table_files.push((format!("xl/drawings/drawing{drawing_n}.xml"), super::xlsx_charts::drawing_xml(&sh.dims.charts)));
            table_files.push((format!("xl/drawings/_rels/drawing{drawing_n}.xml.rels"), format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{drels}</Relationships>")));
            sheet_types.push_str(&format!("<Override PartName=\"/xl/drawings/drawing{drawing_n}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.drawing+xml\"/>"));
        }
        for (j, t) in sh.dims.tables.iter().enumerate() {
            k += 1;
            rels.push_str(&format!("<Relationship Id=\"rIdT{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/table\" Target=\"../tables/table{k}.xml\"/>", j + 1));
            table_files.push((format!("xl/tables/table{k}.xml"), table_xml(t)));
            sheet_types.push_str(&format!("<Override PartName=\"/xl/tables/table{k}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.table+xml\"/>"));
        }
        table_files.push((format!("xl/worksheets/_rels/sheet{}.xml.rels", i + 1), format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{rels}</Relationships>")));
    }
    let custom_rel = if info.props.custom_xml.is_some() { "<Relationship Id=\"rId4\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/custom-properties\" Target=\"docProps/custom.xml\"/>" } else { "" };
    if info.props.custom_xml.is_some() {
        sheet_types.push_str("<Override PartName=\"/docProps/custom.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.custom-properties+xml\"/>");
    }
    let content_types = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>{sheet_types}<Override PartName=\"/xl/sharedStrings.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml\"/><Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/><Override PartName=\"/docProps/core.xml\" ContentType=\"application/vnd.openxmlformats-package.core-properties+xml\"/><Override PartName=\"/docProps/app.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.extended-properties+xml\"/></Types>");
    let root_rels = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/><Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties\" Target=\"docProps/core.xml\"/><Relationship Id=\"rId3\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties\" Target=\"docProps/app.xml\"/>CUSTOM_REL</Relationships>";
    let root_rels = root_rels.replace("CUSTOM_REL", custom_rel);
    let now = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ");
    let author = escape(info.author);
    let p = &info.props;
    let opt = |tag: &str, v: &str| if v.trim().is_empty() { String::new() } else { format!("<{tag}>{}</{tag}>", escape(v)) };
    let creator = if p.creator.trim().is_empty() { author.to_string() } else { escape(p.creator.as_str()).into_owned() };
    let created = if p.created.trim().is_empty() { now.to_string() } else { escape(p.created.as_str()).into_owned() };
    let core = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:dcterms=\"http://purl.org/dc/terms/\" xmlns:dcmitype=\"http://purl.org/dc/dcmitype/\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">{}{}<dc:creator>{creator}</dc:creator>{}{}<cp:lastModifiedBy>{author}</cp:lastModifiedBy><dcterms:created xsi:type=\"dcterms:W3CDTF\">{created}</dcterms:created><dcterms:modified xsi:type=\"dcterms:W3CDTF\">{now}</dcterms:modified>{}</cp:coreProperties>",
        opt("dc:title", &p.title),
        opt("dc:subject", &p.subject),
        opt("cp:keywords", &p.keywords),
        opt("dc:description", &p.description),
        opt("cp:category", &p.category),
    );
    let app = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Properties xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/extended-properties\"><Application>Anacleth Table</Application><AppVersion>{}</AppVersion></Properties>",
        env!("CARGO_PKG_VERSION")
    );

    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let names: Vec<String> = (0..n).map(|i| format!("xl/worksheets/sheet{}.xml", i + 1)).collect();
    let mut parts: Vec<(&str, &str)> = vec![
        ("[Content_Types].xml", &content_types),
        ("_rels/.rels", &root_rels),
        ("docProps/core.xml", &core),
        ("docProps/app.xml", &app),
        ("xl/workbook.xml", &workbook),
        ("xl/_rels/workbook.xml.rels", &wb_rels),
        ("xl/styles.xml", &styles_xml),
        ("xl/sharedStrings.xml", &sst),
    ];
    parts.extend(names.iter().map(String::as_str).zip(parts_xml.iter().map(String::as_str)));
    parts.extend(table_files.iter().map(|(a, b)| (a.as_str(), b.as_str())));
    if let Some(c) = &info.props.custom_xml {
        parts.push(("docProps/custom.xml", c.as_str()));
    }
    for (name, data) in parts {
        zip.start_file(name, opts).map_err(|e| e.to_string())?;
        zip.write_all(data.as_bytes()).map_err(|e| e.to_string())?;
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::address::Range;
    use crate::engine::sheet::Sheet;

    #[test]
    fn prefixes_only_outside_strings() {
        assert_eq!(add_prefixes("CONCAT(A1,\"CONCAT(\")&IFNA(B1,0)"), "_xlfn.CONCAT(A1,\"CONCAT(\")&_xlfn.IFNA(B1,0)");
        assert_eq!(strip_prefixes("_xlfn.CONCAT(\"_xlfn.x\")"), "CONCAT(\"_xlfn.x\")");
        assert_eq!(add_prefixes("SUM(A1)"), "SUM(A1)");
    }

    #[test]
    fn constants_that_look_like_other_types_keep_an_apostrophe() {
        assert_eq!(invariant_input(&Value::Text("12".into())), "'12");
        assert_eq!(invariant_input(&Value::Text("=x".into())), "'=x");
        assert_eq!(invariant_input(&Value::Text("ciao".into())), "ciao");
        assert_eq!(invariant_input(&Value::Number(0.1)), "0.1");
    }

    #[test]
    fn write_then_read_round_trip() {
        let mut s = Sheet::new("Conti");
        s.locale = crate::engine::locale::IT;
        for (at, input) in [
            ("A1", "10"), ("A2", "20"), ("A3", "=SUM(A1:A2)"), ("B1", "Totale <netto> & \"lordo\""), ("B2", "'007"),
            ("B3", "=CONCAT(\"x\";A3)"), ("C1", "TRUE"), ("C2", "=1/0"), ("D1", "12,5%"), ("D2", "16/11/2026"),
            ("D3", "€ 1.234,50"), ("D4", "14:30"), ("D5", "1.5"),
        ] {
            let r = CellRef::parse(at).unwrap();
            s.set(r.row, r.col, input).unwrap();
        }
        let e5 = Range::new(CellRef::parse("E5").unwrap(), CellRef::parse("E5").unwrap());
        s.set_format(e5, "0.000;[Red]-0.000");
        let path = std::env::temp_dir().join(format!("anacleth-test-{}.xlsx", std::process::id()));
        write(&path, &[SheetOut::of(&s)], &WriteInfo { props: Default::default(), names: Vec::new(), author: "Test", default_font: None, active: 0 }).unwrap();
        let mut loaded = read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(loaded.lossy.is_empty(), "{:?}", loaded.lossy);
        let ls = loaded.sheets.remove(0);
        assert_eq!(ls.name, "Conti");
        let mut back = Sheet::new("Conti");
        back.locale = crate::engine::locale::IT;
        back.load(ls.entries, ls.formats);
        assert_eq!(back.entries(), s.entries());
        assert_eq!(back.formats(), s.formats());
        let shown = |s: &Sheet, a: &str| {
            let r = CellRef::parse(a).unwrap();
            s.view(r.row, r.col).display
        };
        assert_eq!(shown(&back, "D1"), "12,5%");
        assert_eq!(shown(&back, "D2"), "16/11/2026");
        assert_eq!(shown(&back, "D3"), "€ 1.234,50");
        assert_eq!(shown(&back, "D4"), "14:30");
        assert_eq!(shown(&back, "D5"), "1.5"); // not an Italian number: text
    }

    #[test]
    fn conditional_formatting_round_trip() {
        use crate::engine::condfmt::{CfFormat, Kind, Rule, parse_applies};
        use crate::engine::style::Edge;
        let mut s = Sheet::new("S");
        s.set(0, 0, "5").unwrap();
        s.zoom = Some(150);
        let fmt = CfFormat {
            bold: Some(true),
            italic: Some(false),
            underline: Some("double".into()),
            color: Some("9C0006".into()),
            fill: Some("FFC7CE".into()),
            number_format: Some("0.00%".into()),
            border_bottom: Some(Edge { style: "thin".into(), color: Some("C00000".into()) }),
            ..Default::default()
        };
        let kinds = vec![
            Kind::CellIs { op: "between".into(), f1: "1".into(), f2: Some("$B$1*2".into()) },
            Kind::CellIs { op: "equal".into(), f1: "\"a<b\"".into(), f2: None },
            Kind::Text { op: "notContains".into(), text: "x&y".into() },
            Kind::TimePeriod { period: "lastWeek".into() },
            Kind::Duplicate { unique: true },
            Kind::Blanks { not: true },
            Kind::Errors { not: false },
            Kind::Top { rank: 15, percent: true, bottom: true },
            Kind::Average { above: false, equal: true, std_dev: 2 },
            Kind::Expression { formula: "AND($C2>0,CONCAT(A2,\"x\")<>\"\")".into() },
        ];
        s.cf = kinds
            .into_iter()
            .enumerate()
            .map(|(i, kind)| Rule { kind, format: if i == 0 { fmt.clone() } else { CfFormat { fill: Some("C6EFCE".into()), ..Default::default() } }, ranges: parse_applies("A2:C9 E1").unwrap(), stop: i == 1 })
            .collect();
        let path = std::env::temp_dir().join(format!("anacleth-cf-{}.xlsx", std::process::id()));
        write(&path, &[SheetOut::of(&s)], &WriteInfo { props: Default::default(), names: Vec::new(), author: "t", default_font: None, active: 0 }).unwrap();
        let loaded = read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(loaded.lossy.is_empty(), "{:?}", loaded.lossy);
        assert_eq!(loaded.sheets[0].cf, s.cf);
        assert_eq!(loaded.sheets[0].zoom, Some(150), "the sheet's zoom");
    }

    #[test]
    fn unsupported_conditional_formatting_is_reported() {
        // An icon set of the 2010 format only (stars) is not kept
        let xml = r#"<worksheet><sheetData/><conditionalFormatting sqref="A1:A9"><cfRule type="iconSet" priority="2"><iconSet iconSet="3Stars"><cfvo type="percent" val="0"/><cfvo type="percent" val="33"/><cfvo type="percent" val="67"/></iconSet></cfRule><cfRule type="duplicateValues" dxfId="0" priority="1"/></conditionalFormatting></worksheet>"#;
        let styles = r#"<styleSheet><dxfs count="1"><dxf><font><color theme="5"/></font><fill><patternFill><bgColor rgb="FFFFEB9C"/></patternFill></fill></dxf></dxfs></styleSheet>"#;
        let path = std::env::temp_dir().join(format!("anacleth-cfx-{}.xlsx", std::process::id()));
        {
            let f = std::fs::File::create(&path).unwrap();
            let mut z = zip::ZipWriter::new(f);
            let o = zip::write::SimpleFileOptions::default();
            for (name, data) in [
                ("xl/workbook.xml", r#"<workbook xmlns:r="r"><sheets><sheet name="S" sheetId="1" r:id="rId1"/></sheets></workbook>"#),
                ("xl/_rels/workbook.xml.rels", r#"<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/></Relationships>"#),
                ("xl/worksheets/sheet1.xml", xml),
                ("xl/styles.xml", styles),
            ] {
                z.start_file(name, o).unwrap();
                z.write_all(data.as_bytes()).unwrap();
            }
            z.finish().unwrap();
        }
        let loaded = read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(loaded.lossy, ["conditional"]);
        let cf = &loaded.sheets[0].cf;
        assert_eq!(cf.len(), 1);
        assert_eq!(cf[0].format.fill.as_deref(), Some("FFEB9C"));
        assert_eq!(cf[0].format.color.as_deref(), Some("ED7D31"), "theme color resolved");
    }

    #[test]
    fn scales_bars_and_icons_round_trip() {
        use crate::engine::condfmt::{Cfvo, DataBar, IconSet, IconStep, Kind, Rule, ScalePoint, parse_applies};
        let mut s = Sheet::new("S");
        s.set(0, 0, "5").unwrap();
        let bar = DataBar {
            min: Cfvo::new("num", "-10"),
            max: Cfvo::new("autoMax", ""),
            color: "63C384".into(),
            gradient: false,
            border: Some("006100".into()),
            show_value: false,
            negative_color: Some("C00000".into()),
            axis: "middle".into(),
            direction: "rightToLeft".into(),
            min_length: 0,
            max_length: 100,
        };
        let kinds = vec![
            Kind::ColorScale { points: vec![ScalePoint { at: Cfvo::new("min", ""), color: "F8696B".into() }, ScalePoint { at: Cfvo::new("percentile", "50"), color: "FFEB84".into() }, ScalePoint { at: Cfvo::new("formula", "$B$1*2"), color: "63BE7B".into() }] },
            Kind::DataBar(bar),
            Kind::DataBar(DataBar::default()),
            Kind::IconSet(IconSet { set: "4Rating".into(), steps: vec![IconStep { at: Cfvo::new("percent", "0"), gte: true }, IconStep { at: Cfvo::new("num", "2"), gte: false }, IconStep { at: Cfvo::new("percentile", "50"), gte: true }, IconStep { at: Cfvo::new("percent", "90"), gte: true }], reverse: true, show_value: false }),
            Kind::Duplicate { unique: false },
        ];
        s.cf = kinds.into_iter().map(|kind| Rule { format: if matches!(kind, Kind::Duplicate { .. }) { crate::engine::condfmt::CfFormat { bold: Some(true), ..Default::default() } } else { Default::default() }, kind, ranges: parse_applies("A1:A9 C2").unwrap(), stop: false }).collect();
        let path = std::env::temp_dir().join(format!("anacleth-cfv-{}.xlsx", std::process::id()));
        write(&path, &[SheetOut::of(&s)], &WriteInfo { props: Default::default(), names: Vec::new(), author: "t", default_font: None, active: 0 }).unwrap();
        let loaded = read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(loaded.lossy.is_empty(), "{:?}", loaded.lossy);
        assert_eq!(loaded.sheets[0].cf, s.cf);
    }

    #[test]
    fn data_bars_of_the_2007_format_and_their_2010_extension() {
        let read_xml = |xml: &str| {
            let path = std::env::temp_dir().join(format!("anacleth-cfb-{}-{}.xlsx", std::process::id(), xml.len()));
            {
                let f = std::fs::File::create(&path).unwrap();
                let mut z = zip::ZipWriter::new(f);
                let o = zip::write::SimpleFileOptions::default();
                for (name, data) in [
                    ("xl/workbook.xml", r#"<workbook xmlns:r="r"><sheets><sheet name="S" sheetId="1" r:id="rId1"/></sheets></workbook>"#),
                    ("xl/_rels/workbook.xml.rels", r#"<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/></Relationships>"#),
                    ("xl/worksheets/sheet1.xml", xml),
                ] {
                    z.start_file(name, o).unwrap();
                    z.write_all(data.as_bytes()).unwrap();
                }
                z.finish().unwrap();
            }
            let loaded = read(&path).unwrap();
            let _ = std::fs::remove_file(&path);
            loaded
        };
        // 2007 only: lengths 10–90, no axis, negatives in the same color
        let old = read_xml(r#"<worksheet><sheetData/><conditionalFormatting sqref="A1:A6"><cfRule type="dataBar" priority="1"><dataBar><cfvo type="min"/><cfvo type="max"/><color theme="4"/></dataBar></cfRule></conditionalFormatting></worksheet>"#);
        assert!(old.lossy.is_empty());
        let Kind::DataBar(b) = &old.sheets[0].cf[0].kind else { panic!() };
        assert_eq!((b.color.as_str(), b.min_length, b.max_length, b.axis.as_str(), b.negative_color.as_deref()), ("4472C4", 10, 90, "none", None));
        // As Excel 2010 writes it
        let new = read_xml(r#"<worksheet xmlns:x14="x" xmlns:xm="m"><sheetData/><conditionalFormatting sqref="A1:A6"><cfRule type="dataBar" priority="1"><dataBar><cfvo type="min"/><cfvo type="max"/><color rgb="FF638EC6"/></dataBar><extLst><ext uri="{B025F937-C7B1-47D3-B67F-A62EFF666E3E}"><x14:id>{AB-1}</x14:id></ext></extLst></cfRule></conditionalFormatting><extLst><ext uri="{78C0D931-6437-407d-A8EE-F0AAD7539E65}"><x14:conditionalFormattings><x14:conditionalFormatting><x14:cfRule type="dataBar" id="{AB-1}"><x14:dataBar minLength="0" maxLength="100" gradient="0" border="1"><x14:cfvo type="autoMin"/><x14:cfvo type="autoMax"/><x14:borderColor rgb="FF00B050"/><x14:negativeFillColor rgb="FFFF0000"/><x14:axisColor rgb="FF000000"/></x14:dataBar></x14:cfRule><xm:sqref>A1:A6</xm:sqref></x14:conditionalFormatting></x14:conditionalFormattings></ext></extLst></worksheet>"#);
        assert!(new.lossy.is_empty(), "{:?}", new.lossy);
        let Kind::DataBar(b) = &new.sheets[0].cf[0].kind else { panic!() };
        assert_eq!((b.min.kind.as_str(), b.max.kind.as_str(), b.min_length, b.max_length, b.gradient), ("autoMin", "autoMax", 0, 100, false));
        assert_eq!((b.border.as_deref(), b.negative_color.as_deref(), b.axis.as_str()), (Some("00B050"), Some("FF0000"), "auto"));
    }

    #[test]
    fn several_sheets_round_trip() {
        use crate::engine::workbook::Workbook;
        let mut w = Workbook::new("Foglio", crate::engine::locale::Locale::default());
        let set = |w: &mut Workbook, at: &str, input: &str| {
            let r = CellRef::parse(at).unwrap();
            w.edit(|s| s.set(r.row, r.col, input)).out.unwrap();
        };
        set(&mut w, "A1", "2");
        w.add_sheet(1);
        let id2 = w.active_sheet().id;
        w.rename_sheet(id2, "Conti; 2026").unwrap();
        set(&mut w, "A1", "=Foglio1!A1*10");
        set(&mut w, "B1", "=CONCAT(\"x\",A1)");
        let one = Range::new(CellRef::new(0, 0), CellRef::new(0, 0));
        w.edit(|s| s.set_style(one, &serde_json::json!({"bold": true}).as_object().unwrap().clone())).out.unwrap();
        w.add_sheet(2);
        set(&mut w, "C3", "='Conti; 2026'!A1+1");
        let id3 = w.active_sheet().id;
        w.color_sheet(id2, Some("FF0000".into())).unwrap();
        w.add_sheet(3);
        w.hide_sheet(w.active_sheet().id, true).unwrap();
        w.activate(id2).unwrap();
        let path = std::env::temp_dir().join(format!("anacleth-sheets-{}.xlsx", std::process::id()));
        let out: Vec<_> = w.sheets.iter().map(SheetOut::of).collect();
        write(&path, &out, &WriteInfo { props: Default::default(), names: Vec::new(), author: "Test", default_font: None, active: w.active }).unwrap();
        let loaded = read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(loaded.lossy.is_empty(), "{:?}", loaded.lossy);
        let mut back = Workbook::new("Sheet", crate::engine::locale::Locale::default());
        assert_eq!(into_workbook(&mut back, loaded), 0);
        let names: Vec<_> = back.sheets.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Foglio1", "Conti; 2026", "Foglio3", "Foglio4"]);
        assert_eq!(back.active, 1);
        assert_eq!(back.sheets[1].tab_color.as_deref(), Some("FF0000"));
        assert_eq!(back.sheets[3].state.as_deref(), Some("hidden"));
        assert!(back.sheets[1].style_of(0, 0).is_some_and(|s| s.bold));
        assert!(back.sheets[0].style_of(0, 0).is_none(), "styles stay on their own sheet");
        assert_eq!(back.sheets[1].view(0, 0).display, "20");
        assert_eq!(back.sheets[1].view(0, 1).display, "x20");
        assert_eq!(back.sheets[2].view(2, 2).display, "21");
        assert_eq!(back.sheets[2].view(2, 2).input, "='Conti; 2026'!A1+1");
        let _ = id3;
    }
}

#[cfg(test)]
mod dims_tests {
    use super::*;
    use crate::engine::address::Range;
    use crate::engine::sheet::Sheet;

    #[test]
    fn widths_heights_and_hidden_round_trip() {
        let mut s = Sheet::new("x");
        s.set(0, 0, "1").unwrap();
        let r = |a: &str, b: &str| Range::new(CellRef::parse(a).unwrap(), CellRef::parse(b).unwrap());
        s.set_col_width(r("B1", "D1"), Some(20.7109375)).unwrap();
        s.set_hidden(r("F1", "F1"), true, true);
        s.set_row_height(r("A3", "A3"), Some(30.0)).unwrap();
        s.set_hidden(r("A7", "A8"), false, true);
        s.merge(r("A1", "C2"), crate::engine::merge::MergeMode::Center, true).unwrap();
        s.merge(r("E10", "E12"), crate::engine::merge::MergeMode::Cells, true).unwrap();
        let path = std::env::temp_dir().join(format!("anacleth-dims-{}.xlsx", std::process::id()));
        write(&path, &[SheetOut::of(&s)], &WriteInfo { props: Default::default(), names: Vec::new(), author: "t", default_font: None, active: 0 }).unwrap();
        let loaded = read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(&loaded.sheets[0].dims, s.dims());
        assert_eq!(loaded.sheets[0].dims.merges.len(), 2);
        assert!(loaded.lossy.is_empty());
    }

    #[test]
    fn filter_and_frozen_panes_round_trip() {
        use crate::engine::data::{Cond, Criteria};
        let mut s = Sheet::new("Dati");
        for (r, row) in [["Città", "N", "Note"], ["Roma", "5", "a"], ["Milano", "50", "b"], ["Bari", "7", "c"], ["Roma", "70", ""]].iter().enumerate() {
            for (c, v) in row.iter().enumerate() {
                s.set(r as u32, c as u32, v).unwrap();
            }
        }
        let r = |a: &str, b: &str| Range::new(CellRef::parse(a).unwrap(), CellRef::parse(b).unwrap());
        s.toggle_filter(r("A1", "A1")).unwrap();
        s.set_filter_column(0, 0, Some(Criteria::Values { values: vec!["Roma".into(), "Bari".into()], blanks: false })).unwrap();
        s.set_filter_column(0, 1, Some(Criteria::Custom { and: false, conds: vec![Cond { op: "gt".into(), value: "6".into() }, Cond { op: "begins".into(), value: "5".into() }] })).unwrap();
        s.set_filter_column(0, 2, Some(Criteria::Custom { and: true, conds: vec![Cond { op: "notContains".into(), value: "z".into() }] })).unwrap();
        s.set_hidden(r("A10", "A10"), false, true);
        s.set_freeze(1, 2);
        let path = std::env::temp_dir().join(format!("anacleth-filter-{}.xlsx", std::process::id()));
        write(&path, &[SheetOut::of(&s)], &WriteInfo { props: Default::default(), names: Vec::new(), author: "t", default_font: None, active: 0 }).unwrap();
        let loaded = read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(loaded.lossy.is_empty(), "{:?}", loaded.lossy);
        assert_eq!(&loaded.sheets[0].dims, s.dims(), "filter, criteria, filtered and hidden rows");
        assert_eq!(loaded.sheets[0].freeze, Some((1, 2)));
        // Top 10 and averages, and filters this version does not read
        let xml = r#"<worksheet><sheetData/><autoFilter ref="A1:C9"><filterColumn colId="0"><top10 percent="1" val="20"/></filterColumn><filterColumn colId="1"><dynamicFilter type="belowAverage"/></filterColumn><filterColumn colId="2"><filters><dateGroupItem year="2026" dateTimeGrouping="year"/></filters></filterColumn></autoFilter></worksheet>"#;
        let mut lossy = Vec::new();
        let ls = read_sheet(xml, &[], &StyleTable::default(), &mut lossy).unwrap();
        let f = ls.dims.filter.unwrap();
        assert_eq!(f.columns[&0], Criteria::Top { top: true, percent: true, count: 20.0 });
        assert_eq!(f.columns[&1], Criteria::Average { above: false });
        assert_eq!(lossy, ["filter"]);
    }

    #[test]
    fn names_and_validation_round_trip() {
        use crate::engine::names::DefinedName;
        use crate::engine::workbook::Workbook;
        let mut b = Workbook::new("Foglio", crate::engine::locale::Locale::from_code("en"));
        let r = |a: &str, z: &str| Range::new(CellRef::parse(a).unwrap(), CellRef::parse(z).unwrap());
        b.edit(|s| {
            s.set(0, 0, "4").unwrap();
            s.set(1, 0, "=Prezzo*Iva").unwrap();
            let rule: Validation = serde_json::from_value(serde_json::json!({"kind": "list", "f1": "\"sì,no\"", "showPrompt": true, "promptTitle": "Scegli", "prompt": "Sì o no", "errorStyle": "warning", "error": "Solo sì o no"})).unwrap();
            s.set_validation(r("C1", "C9"), Some(rule)).unwrap();
            let rule: Validation = serde_json::from_value(serde_json::json!({"kind": "decimal", "op": "between", "f1": "0", "f2": "$A$1*2", "allowBlank": false})).unwrap();
            s.set_validation(r("D1", "D1"), Some(rule)).unwrap();
        });
        let id = b.sheets[0].id;
        b.set_name(None, DefinedName { name: "Prezzo".into(), scope: None, formula: "Foglio1!$A$1".into(), comment: Some("netto".into()), hidden: false }).unwrap();
        b.set_name(None, DefinedName { name: "Iva".into(), scope: Some(id), formula: "1.22".into(), comment: None, hidden: false }).unwrap();
        assert_eq!(b.sheets[0].view(1, 0).display, "4.88");
        let path = std::env::temp_dir().join(format!("anacleth-names-{}.xlsx", std::process::id()));
        let names = b.names.iter().map(|d| DefinedName { scope: d.scope.map(|_| 0), ..d.clone() }).collect();
        write(&path, &[SheetOut::of(&b.sheets[0])], &WriteInfo { props: Default::default(), names, author: "t", default_font: None, active: 0 }).unwrap();
        let loaded = read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(loaded.lossy.is_empty(), "{:?}", loaded.lossy);
        assert_eq!(loaded.sheets[0].dims.validations, b.sheets[0].dims().validations);
        let mut back = Workbook::new("Foglio", crate::engine::locale::Locale::from_code("en"));
        into_workbook(&mut back, loaded);
        assert_eq!(back.names.len(), 2);
        assert_eq!(back.names[1].scope, Some(back.sheets[0].id));
        assert_eq!(back.names[0].comment.as_deref(), Some("netto"));
        assert_eq!(back.sheets[0].view(1, 0).display, "4.88");
    }

    #[test]
    fn tables_round_trip() {
        use crate::engine::workbook::Workbook;
        let mut b = Workbook::new("Foglio", crate::engine::locale::Locale::from_code("en"));
        b.edit(|s| {
            for (i, row) in [["Item", "Qty"], ["Pen", "2"], ["Ink", "3"]].iter().enumerate() {
                for (j, v) in row.iter().enumerate() {
                    s.set(i as u32, j as u32, v).unwrap();
                }
            }
        });
        b.create_table(Range::new(CellRef::new(0, 0), CellRef::new(2, 1)), true, Some("TableStyleLight9".into())).unwrap();
        b.edit(|s| {
            s.set(4, 0, "=SUM(Tabella1[Qty])").unwrap();
            s.set_filter_column(0, 1, Some(crate::engine::data::Criteria::Average { above: true })).unwrap();
        });
        let path = std::env::temp_dir().join(format!("anacleth-tables-{}.xlsx", std::process::id()));
        write(&path, &[SheetOut::of(&b.sheets[0])], &WriteInfo { props: Default::default(), names: Vec::new(), author: "t", default_font: None, active: 0 }).unwrap();
        let loaded = read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(loaded.lossy.is_empty(), "{:?}", loaded.lossy);
        assert_eq!(loaded.sheets[0].dims.tables, b.sheets[0].dims().tables);
        let mut back = Workbook::new("Foglio", crate::engine::locale::Locale::from_code("en"));
        into_workbook(&mut back, loaded);
        assert_eq!(back.sheets[0].view(4, 0).display, "5");
        assert!(back.sheets[0].dims().rows.get(&1).is_some_and(|d| d.filtered));
    }

    #[test]
    fn charts_round_trip() {
        use crate::engine::workbook::Workbook;
        let mut b = Workbook::new("Foglio", crate::engine::locale::Locale::from_code("en"));
        b.edit(|s| {
            for (i, row) in [["", "Nord", "Sud"], ["Gen", "10", "5"], ["Feb", "12", "7"]].iter().enumerate() {
                for (j, v) in row.iter().enumerate() {
                    if !v.is_empty() {
                        s.set(i as u32, j as u32, v).unwrap();
                    }
                }
            }
        });
        for (k, g) in [("column", "stacked"), ("line", "standard"), ("pie", "clustered"), ("bar", "percentStacked"), ("doughnut", "clustered")] {
            b.insert_chart(Range::new(CellRef::new(0, 0), CellRef::new(2, 2)), k, g, true).unwrap();
        }
        b.set_chart(1, crate::engine::charts::ChartPatch { title: Some(Some("Vendite".into())), labels: Some(true), y_title: Some(Some("Euro".into())), ..Default::default() }).unwrap();
        let path = std::env::temp_dir().join(format!("anacleth-charts-{}.xlsx", std::process::id()));
        let mut out = SheetOut::of(&b.sheets[0]);
        out.dims.charts = b.chart_caches().remove(0);
        write(&path, &[out], &WriteInfo { props: Default::default(), names: Vec::new(), author: "t", default_font: None, active: 0 }).unwrap();
        let loaded = read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(loaded.lossy.is_empty(), "{:?}", loaded.lossy);
        let charts = &loaded.sheets[0].dims.charts;
        assert_eq!(charts.len(), 5);
        let kinds: Vec<(&str, &str)> = charts.iter().map(|c| (c.kind.as_str(), c.grouping.as_str())).collect();
        assert_eq!(&kinds[..2], &[("column", "stacked"), ("line", "standard")]);
        assert_eq!(kinds[2].0, "pie");
        assert_eq!(kinds[3], ("bar", "percentStacked"));
        let c = &charts[0];
        assert_eq!(c.title.as_deref(), Some("Vendite"));
        assert!(c.labels && c.gridlines);
        assert_eq!(c.y_title.as_deref(), Some("Euro"));
        assert_eq!(c.legend.as_deref(), Some("b"));
        assert_eq!(c.anchor, b.sheets[0].dims().charts[0].anchor);
        assert_eq!(c.series[1].val_ref, "Foglio1!$C$2:$C$3");
        assert_eq!(c.series[1].val_cache, [Some(5.0), Some(7.0)]);
        assert_eq!(c.series[0].cat_cache, ["Gen", "Feb"]);
        assert_eq!(c.series[0].name, "Nord");
        assert!(c.raw.is_some(), "a chart read is kept as it is");
        // Written back unchanged
        assert_eq!(crate::files::xlsx_charts::chart_xml(c), c.raw.clone().unwrap());
    }

    #[test]
    fn page_setup_and_properties_round_trip() {
        use crate::engine::page::{DocProps, PageSetup};
        let mut s = Sheet::new("x");
        s.set(0, 0, "1").unwrap();
        s.page = PageSetup { landscape: true, paper: 8, left: 0.25, top: 1.0, center_h: true, fit: Some((1, 0)), header: "&C&A".into(), footer: "&CPagina &P di &N".into(), gridlines: true, headings: true, first_page: Some(3), ..Default::default() };
        let props = DocProps { title: "Bilancio <2026>".into(), subject: "Conti".into(), keywords: "soldi".into(), description: "Note".into(), category: "Lavoro".into(), custom_xml: Some("<?xml version=\"1.0\"?><Properties xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/custom-properties\"/>".into()), ..Default::default() };
        let path = std::env::temp_dir().join(format!("anacleth-page-{}.xlsx", std::process::id()));
        write(&path, &[SheetOut::of(&s)], &WriteInfo { props: props.clone(), names: Vec::new(), author: "Ada", default_font: None, active: 0 }).unwrap();
        let loaded = read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(loaded.lossy.is_empty(), "{:?}", loaded.lossy);
        assert_eq!(loaded.sheets[0].page, s.page);
        let p = &loaded.props;
        assert_eq!((p.title.as_str(), p.creator.as_str(), p.last_modified_by.as_str(), p.category.as_str()), ("Bilancio <2026>", "Ada", "Ada", "Lavoro"));
        assert!(!p.created.is_empty());
        assert_eq!(p.custom_xml, props.custom_xml);
    }

    /// Sample for the stage 6f checks: ANACLETH_SAMPLE_OUT=path cargo test -- --ignored write_charts_sample
    #[test]
    #[ignore]
    fn write_charts_sample() {
        let Ok(out) = std::env::var("ANACLETH_SAMPLE_OUT") else { return };
        use crate::engine::workbook::Workbook;
        let mut b = Workbook::new("Foglio", crate::engine::locale::IT);
        b.edit(|s| {
            let rows = [["Mese", "Nord", "Centro", "Sud"], ["Gennaio", "1200", "950", "700"], ["Febbraio", "1350", "1010", "760"], ["Marzo", "1500", "1100", "820"], ["Aprile", "1420", "1180", "900"], ["Maggio", "1610", "1250", "980"], ["Giugno", "1700", "1320", "1050"]];
            for (i, row) in rows.iter().enumerate() {
                for (j, v) in row.iter().enumerate() {
                    s.set(i as u32, j as u32, v).unwrap();
                }
            }
            s.set_style(Range::new(CellRef::new(0, 0), CellRef::new(0, 3)), &serde_json::from_str(r##"{"bold":true}"##).unwrap()).unwrap();
        });
        let sid = b.sheets[0].id;
        b.rename_sheet(sid, "Vendite").unwrap();
        b.insert_chart(Range::new(CellRef::new(0, 0), CellRef::new(6, 3)), "column", "clustered", false).unwrap();
        b.set_chart(1, crate::engine::charts::ChartPatch { title: Some(Some("Vendite per area".into())), ..Default::default() }).unwrap();
        b.insert_chart(Range::new(CellRef::new(0, 0), CellRef::new(6, 3)), "line", "standard", true).unwrap();
        b.set_chart(2, crate::engine::charts::ChartPatch { anchor: Some(crate::engine::charts::Anchor { c1: 5, r1: 17, c2: 12, r2: 32, ..Default::default() }), ..Default::default() }).unwrap();
        let mut o = SheetOut::of(&b.sheets[0]);
        o.dims.charts = b.chart_caches().remove(0);
        write(std::path::Path::new(&out), &[o], &WriteInfo { props: Default::default(), names: Vec::new(), author: "Anacleth", default_font: None, active: 0 }).unwrap();
    }

    /// Writes the sample for the stage 6c checks: ANACLETH_SAMPLE_OUT=path cargo test -- --ignored write_sort_filter_sample
    #[test]
    #[ignore]
    fn write_sort_filter_sample() {
        let Ok(out) = std::env::var("ANACLETH_SAMPLE_OUT") else { return };
        let mut s = Sheet::new("Vendite");
        s.locale = crate::engine::locale::IT;
        let rows = [
            ("Nord", "Milano", "Rossi", 1250.0), ("Sud", "Napoli", "Esposito", 830.5), ("Centro", "Roma", "Bianchi", 1490.0),
            ("Nord", "Torino", "Ferrari", 610.0), ("Isole", "Palermo", "Russo", 455.0), ("Centro", "Firenze", "Romano", 990.0),
            ("Nord", "Milano", "Colombo", 2100.0), ("Sud", "Bari", "Ricci", 720.0), ("Isole", "Cagliari", "Marino", 380.0),
            ("Centro", "Roma", "Greco", 1730.0), ("Nord", "Venezia", "Bruno", 875.0), ("Sud", "Napoli", "Gallo", 1105.0),
            ("Nord", "Bologna", "Conti", 1320.0), ("Centro", "Perugia", "De Luca", 540.0), ("Sud", "Reggio Calabria", "Mancini", 300.0),
            ("Nord", "Genova", "Costa", 960.0), ("Isole", "Palermo", "Giordano", 1215.0), ("Centro", "Ancona", "Rizzo", 670.0),
            ("Nord", "Trieste", "Lombardi", 445.0), ("Sud", "Bari", "Moretti", 1580.0),
        ];
        for (c, h) in ["Area", "Città", "Agente", "Vendite", "Data", "Provvigione"].iter().enumerate() {
            s.set(0, c as u32, h).unwrap();
        }
        for (i, (area, city, agent, amount)) in rows.iter().enumerate() {
            let r = i as u32 + 1;
            s.set(r, 0, area).unwrap();
            s.set(r, 1, city).unwrap();
            s.set(r, 2, agent).unwrap();
            s.set(r, 3, &amount.to_string().replace('.', ",")).unwrap();
            s.set(r, 4, &format!("{}/{}/2026", 1 + (i * 7) % 28, 1 + i % 12)).unwrap();
            s.set(r, 5, &format!("=D{}*5%", r + 1)).unwrap();
        }
        let all = Range::new(CellRef::new(0, 0), CellRef::new(0, 5));
        s.set_style(all, &serde_json::from_str(r##"{"bold":true,"fill":"#D9EAD3"}"##).unwrap()).unwrap();
        s.set_format(Range::new(CellRef::new(1, 3), CellRef::new(20, 3)), "#,##0.00");
        s.set_format(Range::new(CellRef::new(1, 5), CellRef::new(20, 5)), "#,##0.00");
        s.set_col_width(Range::new(CellRef::new(0, 1), CellRef::new(0, 2)), Some(16.0)).unwrap();
        s.set_col_width(Range::new(CellRef::new(0, 3), CellRef::new(0, 5)), Some(13.0)).unwrap();
        write(std::path::Path::new(&out), &[SheetOut::of(&s)], &WriteInfo { props: Default::default(), names: Vec::new(), author: "Anacleth", default_font: None, active: 0 }).unwrap();
    }

    #[test]
    fn libreoffice_style_column_runs() {
        let xml = r#"<worksheet><sheetFormatPr baseColWidth="10" defaultRowHeight="12.8"/><cols><col min="1" max="1" width="20" customWidth="1"/><col min="2" max="1025" width="11.52"/></cols><sheetData><row r="2" ht="25" customHeight="1"><c r="A2"><v>1</v></c></row><row r="3" ht="13"/></sheetData></worksheet>"#;
        let path = std::env::temp_dir().join(format!("anacleth-lo-{}.xlsx", std::process::id()));
        {
            let f = std::fs::File::create(&path).unwrap();
            let mut z = zip::ZipWriter::new(f);
            let o = zip::write::SimpleFileOptions::default();
            z.start_file("xl/workbook.xml", o).unwrap();
            z.write_all(br#"<workbook xmlns:r="r"><sheets><sheet name="S" sheetId="1" r:id="rId1"/></sheets></workbook>"#).unwrap();
            z.start_file("xl/_rels/workbook.xml.rels", o).unwrap();
            z.write_all(br#"<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/></Relationships>"#).unwrap();
            z.start_file("xl/worksheets/sheet1.xml", o).unwrap();
            z.write_all(xml.as_bytes()).unwrap();
            z.finish().unwrap();
        }
        let loaded = read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        let d = loaded.sheets.into_iter().next().unwrap().dims;
        assert_eq!(d.cols.len(), 1);
        assert_eq!(d.cols[&0].size, Some(20.0));
        assert_eq!(d.default_col_width, Some(11.52));
        assert_eq!(d.default_row_height, Some(12.8));
        assert_eq!(d.rows.len(), 1, "an automatic height is not a custom one");
        assert_eq!(d.rows[&1].size, Some(25.0));
    }
}

#[cfg(test)]
mod interop {
    use super::*;
    use crate::engine::sheet::Sheet;

    /// Writes a sample workbook to $ANACLETH_INTEROP_OUT (run on demand, checked with LibreOffice).
    #[test]
    #[ignore]
    fn write_sample_for_external_check() {
        let Ok(out) = std::env::var("ANACLETH_INTEROP_OUT") else { return };
        let mut s = Sheet::new("Prova");
        for (at, input) in [
            ("A1", "10"), ("A2", "32.5"), ("A3", "=SUM(A1:A2)*2"), ("B1", "Città & <prova>"), ("B2", "=CONCAT(B1,\"!\")"),
            ("B3", "=IFNA(NA(),\"ok\")"), ("C1", "TRUE"), ("C2", "=ROUND(2/3,4)"), ("C3", "=A9/0"), ("D1", "12.5%"),
            ("D2", "11/16/2026"), ("D3", "$1,234.50"), ("D4", "2:30 PM"), ("D5", "=DATE(2026,12,25)"), ("D6", "1,234,567"),
        ] {
            let r = CellRef::parse(at).unwrap();
            s.set(r.row, r.col, input).unwrap();
        }
        let r = |a: &str, b: &str| crate::engine::address::Range::new(CellRef::parse(a).unwrap(), CellRef::parse(b).unwrap());
        let p = |v: serde_json::Value| v.as_object().unwrap().clone();
        s.set_style(r("A1", "A3"), &p(serde_json::json!({"bold": true, "fill": "FFC000", "hAlign": "center"}))).unwrap();
        s.set_style(r("B1", "B1"), &p(serde_json::json!({"font": "Arial", "size": 14, "italic": true, "color": "C00000", "underline": "double", "wrap": true, "vAlign": "top"}))).unwrap();
        s.set_border(r("C1", "D3"), "all", "thin", Some("0070C0".into())).unwrap();
        s.set_border(r("C1", "D3"), "thick_outside", "thin", None).unwrap();
        s.set_style(r("D6", "D6"), &p(serde_json::json!({"indent": 2, "hAlign": "left", "strike": true}))).unwrap();
        s.set_col_width(r("B1", "B1"), Some(25.7109375)).unwrap();
        s.set_hidden(r("E1", "E1"), true, true);
        s.set_row_height(r("A2", "A2"), Some(30.0)).unwrap();
        s.set_hidden(r("A9", "A9"), false, true);
        s.set(10, 0, "Titolo unito").unwrap();
        s.merge(r("A11", "C12"), crate::engine::merge::MergeMode::Center, true).unwrap();
        {
            use crate::engine::condfmt::{CfFormat, Kind, Rule, parse_applies};
            let red = CfFormat { fill: Some("FFC7CE".into()), color: Some("9C0006".into()), ..Default::default() };
            let mk = |kind, applies: &str| Rule { kind, format: red.clone(), ranges: parse_applies(applies).unwrap(), stop: false };
            s.cf = vec![
                mk(Kind::CellIs { op: "greaterThan".into(), f1: "20".into(), f2: None }, "A1:A3"),
                mk(Kind::Text { op: "contains".into(), text: "città".into() }, "B1:B3"),
                mk(Kind::Expression { formula: "$C1=TRUE".into() }, "C1:D1"),
                mk(Kind::Top { rank: 1, percent: false, bottom: false }, "A1:A3"),
                mk(Kind::Duplicate { unique: false }, "F1:F5"),
            ];
            s.cf[0].format.bold = Some(true);
            // Scales, bars, icons (GRD-FMT-023…025) on G1:I6
            use crate::engine::condfmt::{Cfvo, DataBar, IconSet, ScalePoint};
            for (i, v) in ["-20", "0", "10", "40", "70", "100"].iter().enumerate() {
                for c in 6..9 {
                    s.set(i as u32, c, v).unwrap();
                }
            }
            let plain = |kind, applies: &str| Rule { kind, format: CfFormat::default(), ranges: parse_applies(applies).unwrap(), stop: false };
            s.cf.push(plain(Kind::DataBar(DataBar { border: Some("638EC6".into()), ..DataBar::default() }), "G1:G6"));
            s.cf.push(plain(Kind::ColorScale { points: vec![ScalePoint { at: Cfvo::new("min", ""), color: "F8696B".into() }, ScalePoint { at: Cfvo::new("percentile", "50"), color: "FFEB84".into() }, ScalePoint { at: Cfvo::new("max", ""), color: "63BE7B".into() }] }, "H1:H6"));
            s.cf.push(plain(Kind::IconSet(IconSet::standard("3Arrows")), "I1:I6"));
        }
        let mut s2 = Sheet::new("Secondo foglio");
        s2.set(0, 0, "=Prova!A3+1").unwrap();
        s2.tab_color = Some("00B050".into());
        write(Path::new(&out), &[SheetOut::of(&s), SheetOut::of(&s2)], &WriteInfo { props: Default::default(), names: Vec::new(), author: "Interop", default_font: None, active: 1 }).unwrap();
    }

    /// Reads $ANACLETH_INTEROP_IN (a file written by another application) and prints the cells.
    #[test]
    #[ignore]
    fn read_external_file() {
        let Ok(input) = std::env::var("ANACLETH_INTEROP_IN") else { return };
        let loaded = read(Path::new(&input)).unwrap();
        let lossy = loaded.lossy.clone();
        let loc = crate::engine::locale::Locale::from_code(&std::env::var("ANACLETH_LOCALE").unwrap_or_default());
        let mut w = crate::engine::workbook::Workbook::new("Sheet", loc);
        into_workbook(&mut w, loaded);
        println!("active: {}", w.active);
        for s in &w.sheets {
            println!("== sheet {:?} state {:?} color {:?}", s.name, s.state, s.tab_color);
            for v in s.all_views() {
                println!("{} | {} | {}", CellRef::new(v.row, v.col).to_a1(), v.input, v.display);
            }
            println!("dims {:?}", s.dims());
            for (r, c, st) in s.styles() {
                println!("style {} {}", CellRef::new(r, c).to_a1(), serde_json::to_string(&st).unwrap());
            }
            for r in &s.cf {
                println!("cf {:?} {:?} {:?} stop={}", r.ranges.iter().map(|g| format!("{}:{}", g.start.to_a1(), g.end.to_a1())).collect::<Vec<_>>(), r.kind, r.format, r.stop);
            }
        }
        println!("lossy: {lossy:?}");
    }
}
