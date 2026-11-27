//! Tables of Scribe documents (stage 7f, PAG-TBL-001..012): w:tbl read into the editor's
//! table / table_row / table_cell nodes (src/js/scribe/schema.js) and written back, and the
//! table styles of word/styles.xml (w:style w:type="table").
//!
//! What the editor knows becomes attributes (widths, borders, shading, margins, alignment,
//! header rows…); every other property element is kept as XML and written back as it was.
//! Vertically merged cells (w:vMerge) become one cell with a row span, horizontally merged
//! ones (w:gridSpan) a column span; saving turns them back into the file's form.
use super::docx::{escape_attr, int, marks_of, on, ordered, para_attrs, ppr_inner, read_blocks, rpr_of, s, El, Reading};
use serde_json::{Map, Value, json};

/// Element order inside w:tblPr (CT_TblPr).
const TBLPR_ORDER: &[&str] = &[
    "w:tblStyle", "w:tblpPr", "w:tblOverlap", "w:bidiVisual", "w:tblStyleRowBandSize", "w:tblStyleColBandSize", "w:tblW", "w:jc", "w:tblCellSpacing", "w:tblInd",
    "w:tblBorders", "w:shd", "w:tblLayout", "w:tblCellMar", "w:tblLook", "w:tblCaption", "w:tblDescription", "w:tblPrChange",
];
/// Element order inside w:trPr (CT_TrPr).
const TRPR_ORDER: &[&str] = &[
    "w:cnfStyle", "w:divId", "w:gridBefore", "w:gridAfter", "w:wBefore", "w:wAfter", "w:cantSplit", "w:trHeight", "w:tblHeader", "w:tblCellSpacing", "w:jc", "w:hidden", "w:ins",
    "w:del", "w:trPrChange",
];
/// Element order inside w:tcPr (CT_TcPr).
const TCPR_ORDER: &[&str] = &[
    "w:cnfStyle", "w:tcW", "w:gridSpan", "w:hMerge", "w:vMerge", "w:tcBorders", "w:shd", "w:noWrap", "w:tcMar", "w:textDirection", "w:tcFitText", "w:vAlign", "w:hideMark",
    "w:headers", "w:cellIns", "w:cellDel", "w:cellMerge", "w:tcPrChange",
];
/// Border sides, in the file's order: (editor key, element names that mean it).
const SIDES: [(&str, &[&str]); 8] = [
    ("top", &["w:top"]),
    ("left", &["w:left", "w:start"]),
    ("bottom", &["w:bottom"]),
    ("right", &["w:right", "w:end"]),
    ("insideH", &["w:insideH"]),
    ("insideV", &["w:insideV"]),
    ("tl2br", &["w:tl2br"]),
    ("tr2bl", &["w:tr2bl"]),
];
/// Margin sides of w:tblCellMar / w:tcMar.
const MAR_SIDES: [(&str, &[&str]); 4] = [("top", &["w:top"]), ("left", &["w:left", "w:start"]), ("bottom", &["w:bottom"]), ("right", &["w:right", "w:end"])];
/// Conditional formats of a table style, in the order Word writes them.
pub(super) const CONDS: [&str; 13] = [
    "wholeTable", "band1Vert", "band2Vert", "band1Horz", "band2Horz", "firstRow", "lastRow", "firstCol", "lastCol", "neCell", "nwCell", "seCell", "swCell",
];

fn val<'a>(e: &'a El, child: &str) -> Option<&'a str> {
    e.child(child).and_then(|c| c.attr("w:val"))
}

fn hex6(v: &str) -> Option<String> {
    (v.len() == 6 && v.chars().all(|c| c.is_ascii_hexdigit())).then(|| v.to_ascii_uppercase())
}

/* ---------------------------------------------------------------- properties: reading */

/// One border line: {val, sz (eighths of a point), color ("RRGGBB" or "auto"), space, x: other attributes}.
fn border_of(e: &El) -> Value {
    let mut x = String::new();
    for (k, v) in &e.attrs {
        if !matches!(k.as_str(), "w:val" | "w:sz" | "w:color" | "w:space") {
            x.push_str(&format!(" {k}=\"{}\"", escape_attr(v)));
        }
    }
    json!({
        "val": e.attr("w:val").unwrap_or("single"),
        "sz": e.attr("w:sz").and_then(int),
        "color": e.attr("w:color").map(|c| hex6(c).unwrap_or_else(|| "auto".into())),
        "space": e.attr("w:space").and_then(int),
        "x": if x.is_empty() { Value::Null } else { json!(x) },
    })
}

/// w:tblBorders / w:tcBorders as {top, left, …}.
fn borders_of(e: &El) -> Value {
    let mut out = Map::new();
    for (key, names) in SIDES {
        if let Some(b) = e.els().find(|k| names.contains(&k.name.as_str())) {
            out.insert(key.into(), border_of(b));
        }
    }
    Value::Object(out)
}

/// w:tblCellMar / w:tcMar as {top, left, bottom, right} in twips.
fn margins_of(e: &El) -> Value {
    let mut out = Map::new();
    for (key, names) in MAR_SIDES {
        if let Some(m) = e.els().find(|k| names.contains(&k.name.as_str())) {
            if m.attr("w:type").is_none_or(|t| t == "dxa") {
                if let Some(w) = m.attr("w:w").and_then(int) {
                    out.insert(key.into(), json!(w));
                }
            }
        }
    }
    Value::Object(out)
}

/// A width (w:tblW, w:tcW): {w, type} with type "dxa" (twips), "pct" (fiftieths of a percent)
/// or "auto". Percentages written as "50%" are read as fiftieths.
fn width_of(e: &El) -> Value {
    let ty = e.attr("w:type").unwrap_or("dxa");
    let raw = e.attr("w:w").unwrap_or("0");
    let w = match raw.strip_suffix('%') {
        Some(p) => p.trim().parse::<f64>().map(|f| (f * 50.0).round() as i64).unwrap_or(0),
        None => int(raw).unwrap_or(0),
    };
    json!({"w": w, "type": if matches!(ty, "pct" | "auto" | "nil") { ty } else { "dxa" }})
}

/// Cell shading: {fill, raw} (raw kept while the fill is unchanged; patterns stay in raw).
fn shading_of(e: &El, src: &str) -> Value {
    let fill = e.attr("w:fill").and_then(hex6);
    json!({"fill": fill, "raw": e.raw(src)})
}

fn look_of(e: &El) -> Value {
    // Either the explicit attributes (Word 2010+) or the hex bit mask
    let mask = e.attr("w:val").and_then(|v| i64::from_str_radix(v, 16).ok()).unwrap_or(0);
    let flag = |name: &str, bit: i64| match e.attr(name) {
        Some(v) => matches!(v, "1" | "true" | "on"),
        None => mask & bit != 0,
    };
    json!({
        "firstRow": flag("w:firstRow", 0x20), "lastRow": flag("w:lastRow", 0x40), "firstColumn": flag("w:firstColumn", 0x80),
        "lastColumn": flag("w:lastColumn", 0x100), "noHBand": flag("w:noHBand", 0x200), "noVBand": flag("w:noVBand", 0x400),
    })
}

/// Table properties (w:tblPr) as attributes; unknown elements stay in `tblpr`.
fn table_props(tblpr: Option<&El>, src: &str, attrs: &mut Map<String, Value>) {
    let mut extra = String::new();
    let Some(p) = tblpr else { return };
    for k in p.els() {
        match k.name.as_str() {
            "w:tblStyle" => match k.attr("w:val") {
                Some(v) => {
                    attrs.insert("style".into(), json!(v));
                }
                None => extra.push_str(k.raw(src)),
            },
            // An automatic width is the same as none
            "w:tblW" if k.attr("w:type") != Some("auto") && k.attr("w:type") != Some("nil") => {
                attrs.insert("width".into(), width_of(k));
            }
            "w:tblW" => {}
            "w:jc" => match k.attr("w:val") {
                Some("center") => {
                    attrs.insert("align".into(), json!("center"));
                }
                Some("right" | "end") => {
                    attrs.insert("align".into(), json!("right"));
                }
                Some("left" | "start") => {
                    attrs.insert("align".into(), json!("left"));
                }
                _ => extra.push_str(k.raw(src)),
            },
            "w:tblInd" if k.attr("w:type").is_none_or(|t| t == "dxa") => {
                attrs.insert("indent".into(), json!(k.attr("w:w").and_then(int).unwrap_or(0)));
            }
            "w:tblBorders" => {
                attrs.insert("borders".into(), borders_of(k));
            }
            "w:shd" => {
                attrs.insert("shd".into(), shading_of(k, src));
            }
            "w:tblLayout" => {
                attrs.insert("layout".into(), json!(if k.attr("w:type") == Some("fixed") { "fixed" } else { "autofit" }));
            }
            "w:tblCellMar" => {
                attrs.insert("mar".into(), margins_of(k));
            }
            "w:tblLook" => {
                attrs.insert("look".into(), look_of(k));
            }
            _ => extra.push_str(k.raw(src)),
        }
    }
    if !extra.is_empty() {
        attrs.insert("tblpr".into(), json!(extra));
    }
}

/// Row properties (w:trPr); `skip` reports gridBefore / gridAfter (empty grid columns).
fn row_props(trpr: Option<&El>, src: &str) -> (Map<String, Value>, i64, i64) {
    let mut a = Map::new();
    for k in ["height", "hRule", "header", "cantSplit", "trpr", "ex"] {
        a.insert(k.into(), Value::Null);
    }
    let (mut before, mut after) = (0, 0);
    let mut extra = String::new();
    if let Some(p) = trpr {
        for k in p.els() {
            match k.name.as_str() {
                "w:trHeight" => {
                    a.insert("height".into(), json!(k.attr("w:val").and_then(int).unwrap_or(0)));
                    a.insert("hRule".into(), json!(if k.attr("w:hRule") == Some("exact") { "exact" } else { "atLeast" }));
                }
                "w:tblHeader" => {
                    a.insert("header".into(), json!(on(k)));
                }
                "w:cantSplit" => {
                    a.insert("cantSplit".into(), json!(on(k)));
                }
                "w:gridBefore" => before = k.attr("w:val").and_then(int).unwrap_or(0),
                "w:gridAfter" => after = k.attr("w:val").and_then(int).unwrap_or(0),
                "w:wBefore" | "w:wAfter" => {}
                _ => extra.push_str(k.raw(src)),
            }
        }
    }
    if !extra.is_empty() {
        a.insert("trpr".into(), json!(extra));
    }
    (a, before.max(0), after.max(0))
}

/// Cell properties (w:tcPr); returns the attributes, the grid span and the vMerge state
/// (None: not merged, Some(true): restart, Some(false): continue).
fn cell_props(tcpr: Option<&El>, src: &str) -> (Map<String, Value>, i64, Option<bool>) {
    let mut a = Map::new();
    for k in ["colspan", "rowspan"] {
        a.insert(k.into(), json!(1));
    }
    for k in ["colwidth", "width", "valign", "shd", "borders", "mar", "noWrap", "tcpr"] {
        a.insert(k.into(), Value::Null);
    }
    let mut span = 1;
    let mut vmerge = None;
    let mut extra = String::new();
    if let Some(p) = tcpr {
        for k in p.els() {
            match k.name.as_str() {
                // Only a percentage is kept: other widths come from the table grid when saving
                "w:tcW" if k.attr("w:type") == Some("pct") => {
                    a.insert("width".into(), width_of(k));
                }
                "w:tcW" => {}
                "w:gridSpan" => span = k.attr("w:val").and_then(int).unwrap_or(1).max(1),
                "w:vMerge" => vmerge = Some(k.attr("w:val") == Some("restart")),
                "w:hMerge" => {}
                "w:tcBorders" => {
                    a.insert("borders".into(), borders_of(k));
                }
                "w:shd" => {
                    a.insert("shd".into(), shading_of(k, src));
                }
                "w:tcMar" => {
                    a.insert("mar".into(), margins_of(k));
                }
                "w:noWrap" => {
                    a.insert("noWrap".into(), json!(on(k)));
                }
                "w:vAlign" => match k.attr("w:val") {
                    Some(v @ ("top" | "center" | "bottom")) => {
                        a.insert("valign".into(), json!(v));
                    }
                    _ => extra.push_str(k.raw(src)),
                },
                "w:cnfStyle" => {} // recomputed by Word from the table look
                _ => extra.push_str(k.raw(src)),
            }
        }
    }
    a.insert("colspan".into(), json!(span));
    if !extra.is_empty() {
        a.insert("tcpr".into(), json!(extra));
    }
    (a, span, vmerge)
}

/* ---------------------------------------------------------------- tables: reading */

fn empty_cell(span: i64) -> Value {
    let (mut a, _, _) = cell_props(None, "");
    a.insert("colspan".into(), json!(span));
    a.insert("borders".into(), json!({"top": {"val": "nil"}, "left": {"val": "nil"}, "bottom": {"val": "nil"}, "right": {"val": "nil"}}));
    json!({"type": "table_cell", "attrs": a, "content": [{"type": "paragraph"}]})
}

/// Has a list of blocks any visible content (text, pictures, tables)?
fn has_content(blocks: &[Value]) -> bool {
    blocks.iter().any(|b| s(b, "type") != "paragraph" || b.get("content").and_then(Value::as_array).is_some_and(|c| !c.is_empty()))
}

/// A w:tbl as a table node.
pub(super) fn read_table(tbl: &El, rd: &mut Reading) -> Value {
    let src = rd.src;
    let mut attrs = Map::new();
    for k in ["style", "width", "align", "indent", "layout", "borders", "shd", "mar", "look", "tblpr"] {
        attrs.insert(k.into(), Value::Null);
    }
    table_props(tbl.child("w:tblPr"), src, &mut attrs);
    let mut grid: Vec<i64> = tbl
        .child("w:tblGrid")
        .map(|g| g.els().filter(|c| c.name == "w:gridCol").map(|c| c.attr("w:w").and_then(int).unwrap_or(0).max(0)).collect())
        .unwrap_or_default();

    // Rows; a vertically merged run of cells becomes one cell spanning rows
    let mut rows: Vec<Value> = Vec::new();
    // Per grid column: (row index, cell index) of the cell a vMerge continuation extends
    let mut origin: Vec<Option<(usize, usize)>> = Vec::new();
    for tr in tbl.els().filter(|e| e.name == "w:tr") {
        let (mut ra, before, after) = row_props(tr.child("w:trPr"), src);
        if let Some(ex) = tr.child("w:tblPrEx") {
            ra.insert("ex".into(), json!(ex.raw(src)));
        }
        let r = rows.len();
        let mut cells: Vec<Value> = Vec::new();
        let mut col: usize = 0;
        if before > 0 {
            cells.push(empty_cell(before));
            col += before as usize;
        }
        // Cells, also those inside w:sdt or w:customXml wrappers
        let mut tcs: Vec<&El> = Vec::new();
        for k in tr.els() {
            match k.name.as_str() {
                "w:tc" => tcs.push(k),
                "w:sdt" => tcs.extend(k.child("w:sdtContent").into_iter().flat_map(|c| c.els().filter(|e| e.name == "w:tc"))),
                "w:customXml" => tcs.extend(k.els().filter(|e| e.name == "w:tc")),
                _ => {}
            }
        }
        for tc in tcs {
            let (ca, span, vmerge) = cell_props(tc.child("w:tcPr"), src);
            let span_u = span as usize;
            if origin.len() < col + span_u {
                origin.resize(col + span_u, None);
            }
            let blocks = read_blocks(tc, rd, &mut String::new());
            if vmerge == Some(false) {
                if let Some((orow, ocell)) = origin[col] {
                    let target = if orow == r { &mut cells[ocell] } else { &mut rows[orow]["content"][ocell] };
                    let n = target["attrs"]["rowspan"].as_i64().unwrap_or(1);
                    target["attrs"]["rowspan"] = json!(n + 1);
                    // A continuation with content: its blocks join the merged cell
                    if has_content(&blocks) {
                        if let Some(c) = target["content"].as_array_mut() {
                            c.extend(blocks);
                        }
                    }
                    col += span_u;
                    continue;
                }
            }
            let idx = cells.len();
            for c in origin.iter_mut().skip(col).take(span_u) {
                *c = if vmerge == Some(true) { Some((r, idx)) } else { None };
            }
            cells.push(json!({"type": "table_cell", "attrs": ca, "content": blocks}));
            col += span_u;
        }
        if after > 0 {
            cells.push(empty_cell(after));
            col += after as usize;
        }
        // A row with no cell of its own (all continuations) still needs one
        if cells.is_empty() {
            cells.push(empty_cell(1));
            col += 1;
        }
        if grid.len() < col {
            grid.resize(col, 0);
        }
        rows.push(json!({"type": "table_row", "attrs": ra, "content": cells}));
    }
    if rows.is_empty() {
        rows.push(json!({"type": "table_row", "attrs": row_props(None, "").0, "content": [empty_cell(1)]}));
    }
    // Columns without a width take the average of the others (or 2 cm)
    let known: Vec<i64> = grid.iter().copied().filter(|w| *w > 0).collect();
    let fallback = if known.is_empty() { 1134 } else { known.iter().sum::<i64>() / known.len() as i64 };
    for w in grid.iter_mut().filter(|w| **w == 0) {
        *w = fallback;
    }
    if grid.is_empty() {
        grid.push(fallback);
    }
    attrs.insert("grid".into(), json!(grid));
    json!({"type": "table", "attrs": attrs, "content": rows})
}

/* ---------------------------------------------------------------- properties: writing */

fn border_xml(tag: &str, b: &Value) -> String {
    let v = if s(b, "val").is_empty() { "single" } else { s(b, "val") };
    let mut out = format!("<{tag} w:val=\"{}\"", escape_attr(v));
    if let Some(sz) = b.get("sz").and_then(Value::as_i64) {
        out.push_str(&format!(" w:sz=\"{sz}\""));
    }
    out.push_str(&format!(" w:space=\"{}\"", b.get("space").and_then(Value::as_i64).unwrap_or(0)));
    let color = s(b, "color");
    out.push_str(&format!(" w:color=\"{}\"", if color.is_empty() { "auto" } else { color }));
    out.push_str(s(b, "x"));
    out.push_str("/>");
    out
}

fn borders_xml(tag: &str, b: &Value) -> String {
    let Some(o) = b.as_object().filter(|o| !o.is_empty()) else { return String::new() };
    let inner: String = SIDES.iter().filter_map(|(key, names)| o.get(*key).filter(|v| v.is_object()).map(|v| border_xml(names[0], v))).collect();
    if inner.is_empty() { String::new() } else { format!("<{tag}>{inner}</{tag}>") }
}

fn margins_xml(tag: &str, m: &Value) -> String {
    let Some(o) = m.as_object().filter(|o| !o.is_empty()) else { return String::new() };
    let inner: String = MAR_SIDES
        .iter()
        .filter_map(|(key, names)| o.get(*key).and_then(Value::as_i64).map(|w| format!("<{} w:w=\"{w}\" w:type=\"dxa\"/>", names[0])))
        .collect();
    if inner.is_empty() { String::new() } else { format!("<{tag}>{inner}</{tag}>") }
}

fn width_xml(tag: &str, w: &Value) -> String {
    let ty = match s(w, "type") {
        t @ ("pct" | "auto" | "nil") => t,
        _ => "dxa",
    };
    format!("<{tag} w:w=\"{}\" w:type=\"{ty}\"/>", w.get("w").and_then(Value::as_i64).unwrap_or(0))
}

/// Shading: the kept element while its fill is unchanged, else a plain fill.
fn shading_xml(shd: &Value) -> Option<String> {
    if !shd.is_object() {
        return None;
    }
    let fill = shd.get("fill").and_then(Value::as_str);
    if let Some(raw) = shd.get("raw").and_then(Value::as_str).filter(|r| !r.is_empty()) {
        let same = super::docx::parse_tree(raw)
            .ok()
            .and_then(|t| t.els().next().map(|e| e.attr("w:fill").and_then(hex6).as_deref() == fill))
            .unwrap_or(false);
        if same {
            return Some(raw.to_string());
        }
    }
    fill.map(|f| format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{}\"/>", escape_attr(f)))
}

fn look_xml(l: &Value) -> String {
    let f = |k: &str| l.get(k).and_then(Value::as_bool).unwrap_or(false);
    let bits = [("firstRow", 0x20), ("lastRow", 0x40), ("firstColumn", 0x80), ("lastColumn", 0x100), ("noHBand", 0x200), ("noVBand", 0x400)];
    let mask: i64 = bits.iter().filter(|(k, _)| f(k)).map(|(_, b)| b).sum();
    let attrs: String = bits.iter().map(|(k, _)| format!(" w:{k}=\"{}\"", u8::from(f(k)))).collect();
    format!("<w:tblLook w:val=\"{mask:04X}\"{attrs}/>")
}

fn table_pr_xml(a: &Value) -> String {
    let mut made: Vec<(String, String)> = Vec::new();
    let style = s(a, "style");
    if !style.is_empty() {
        made.push(("w:tblStyle".into(), format!("<w:tblStyle w:val=\"{}\"/>", escape_attr(style))));
    }
    let width = a.get("width").filter(|w| w.is_object()).map(|w| width_xml("w:tblW", w)).unwrap_or_else(|| "<w:tblW w:w=\"0\" w:type=\"auto\"/>".into());
    made.push(("w:tblW".into(), width));
    match s(a, "align") {
        al @ ("center" | "right" | "left") => made.push(("w:jc".into(), format!("<w:jc w:val=\"{al}\"/>"))),
        _ => {}
    }
    if let Some(ind) = a.get("indent").and_then(Value::as_i64) {
        made.push(("w:tblInd".into(), format!("<w:tblInd w:w=\"{ind}\" w:type=\"dxa\"/>")));
    }
    if let Some(b) = a.get("borders") {
        let x = borders_xml("w:tblBorders", b);
        if !x.is_empty() {
            made.push(("w:tblBorders".into(), x));
        }
    }
    if let Some(x) = a.get("shd").and_then(shading_xml) {
        made.push(("w:shd".into(), x));
    }
    match s(a, "layout") {
        "fixed" => made.push(("w:tblLayout".into(), "<w:tblLayout w:type=\"fixed\"/>".into())),
        "autofit" => made.push(("w:tblLayout".into(), "<w:tblLayout w:type=\"autofit\"/>".into())),
        _ => {}
    }
    if let Some(m) = a.get("mar") {
        let x = margins_xml("w:tblCellMar", m);
        if !x.is_empty() {
            made.push(("w:tblCellMar".into(), x));
        }
    }
    if let Some(l) = a.get("look").filter(|l| l.is_object()) {
        made.push(("w:tblLook".into(), look_xml(l)));
    }
    format!("<w:tblPr>{}</w:tblPr>", ordered(TBLPR_ORDER, made, s(a, "tblpr")))
}

fn row_pr_xml(a: &Value) -> String {
    let mut made: Vec<(String, String)> = Vec::new();
    if let Some(b) = a.get("cantSplit").and_then(Value::as_bool) {
        made.push(("w:cantSplit".into(), if b { "<w:cantSplit/>".into() } else { "<w:cantSplit w:val=\"0\"/>".into() }));
    }
    if let Some(h) = a.get("height").and_then(Value::as_i64).filter(|h| *h > 0) {
        let rule = if s(a, "hRule") == "exact" { " w:hRule=\"exact\"" } else { "" };
        made.push(("w:trHeight".into(), format!("<w:trHeight w:val=\"{h}\"{rule}/>")));
    }
    if a.get("header").and_then(Value::as_bool) == Some(true) {
        made.push(("w:tblHeader".into(), "<w:tblHeader/>".into()));
    }
    let inner = ordered(TRPR_ORDER, made, s(a, "trpr"));
    if inner.is_empty() { String::new() } else { format!("<w:trPr>{inner}</w:trPr>") }
}

/// w:tcPr of a cell; `merge` is the vMerge state to write.
fn cell_pr_xml(a: &Value, width: i64, span: i64, merge: Option<bool>) -> String {
    let mut made: Vec<(String, String)> = Vec::new();
    // The preferred width: the cell's own percentage, else its columns' width
    let w = a.get("width").filter(|w| s(w, "type") == "pct").map(|w| width_xml("w:tcW", w)).unwrap_or_else(|| format!("<w:tcW w:w=\"{width}\" w:type=\"dxa\"/>"));
    made.push(("w:tcW".into(), w));
    if span > 1 {
        made.push(("w:gridSpan".into(), format!("<w:gridSpan w:val=\"{span}\"/>")));
    }
    match merge {
        Some(true) => made.push(("w:vMerge".into(), "<w:vMerge w:val=\"restart\"/>".into())),
        Some(false) => made.push(("w:vMerge".into(), "<w:vMerge/>".into())),
        None => {}
    }
    if let Some(b) = a.get("borders") {
        let x = borders_xml("w:tcBorders", b);
        if !x.is_empty() {
            made.push(("w:tcBorders".into(), x));
        }
    }
    if let Some(x) = a.get("shd").and_then(shading_xml) {
        made.push(("w:shd".into(), x));
    }
    if a.get("noWrap").and_then(Value::as_bool) == Some(true) {
        made.push(("w:noWrap".into(), "<w:noWrap/>".into()));
    }
    if let Some(m) = a.get("mar") {
        let x = margins_xml("w:tcMar", m);
        if !x.is_empty() {
            made.push(("w:tcMar".into(), x));
        }
    }
    match s(a, "valign") {
        v @ ("top" | "center" | "bottom") => made.push(("w:vAlign".into(), format!("<w:vAlign w:val=\"{v}\"/>"))),
        _ => {}
    }
    format!("<w:tcPr>{}</w:tcPr>", ordered(TCPR_ORDER, made, s(a, "tcpr")))
}

/* ---------------------------------------------------------------- tables: writing */

/// A table node as w:tbl; `blocks` writes the content of a cell.
pub(super) fn table_xml(t: &Value, blocks: &mut dyn FnMut(&[Value]) -> String) -> String {
    let a = &t["attrs"];
    let grid: Vec<i64> = a.get("grid").and_then(Value::as_array).map(|g| g.iter().map(|w| w.as_f64().unwrap_or(0.0).round() as i64).collect()).unwrap_or_default();
    let rows: Vec<&Value> = t.get("content").and_then(Value::as_array).map(|r| r.iter().collect()).unwrap_or_default();
    let ncols = grid.len().max(1);
    let width_of = |c: usize, span: usize| -> i64 { grid.iter().skip(c).take(span).sum::<i64>().max(0) };

    let mut out = String::from("<w:tbl>");
    out.push_str(&table_pr_xml(a));
    out.push_str("<w:tblGrid>");
    for w in &grid {
        out.push_str(&format!("<w:gridCol w:w=\"{w}\"/>"));
    }
    out.push_str("</w:tblGrid>");
    // Per grid column: rows still covered by a cell from above (remaining, attrs, span)
    let mut pending: Vec<Option<(i64, Value, usize)>> = vec![None; ncols];
    for row in rows {
        let ra = &row["attrs"];
        out.push_str("<w:tr>");
        out.push_str(s(ra, "ex"));
        out.push_str(&row_pr_xml(ra));
        let cells: Vec<&Value> = row.get("content").and_then(Value::as_array).map(|c| c.iter().collect()).unwrap_or_default();
        let mut next = 0;
        let mut col = 0;
        while col < ncols {
            if let Some((left, ca, span)) = pending[col].clone() {
                // The continuation of a merged cell: same borders and shading, no text
                out.push_str(&format!("<w:tc>{}<w:p/></w:tc>", cell_pr_xml(&ca, width_of(col, span), span as i64, Some(false))));
                pending[col] = if left > 1 { Some((left - 1, ca, span)) } else { None };
                col += span;
                continue;
            }
            let Some(cell) = cells.get(next) else { break };
            next += 1;
            let ca = &cell["attrs"];
            let span = (ca.get("colspan").and_then(Value::as_i64).unwrap_or(1).max(1) as usize).min(ncols - col);
            let rowspan = ca.get("rowspan").and_then(Value::as_i64).unwrap_or(1).max(1);
            let merge = if rowspan > 1 { Some(true) } else { None };
            if rowspan > 1 {
                pending[col] = Some((rowspan - 1, ca.clone(), span));
            }
            let content: Vec<Value> = cell.get("content").and_then(Value::as_array).cloned().unwrap_or_default();
            let mut inner = blocks(&content);
            // A cell ends with a paragraph (Word refuses a cell that ends with a table)
            if content.last().is_none_or(|b| s(b, "type") != "paragraph") {
                inner.push_str("<w:p/>");
            }
            out.push_str(&format!("<w:tc>{}{inner}</w:tc>", cell_pr_xml(ca, width_of(col, span), span as i64, merge)));
            col += span;
        }
        out.push_str("</w:tr>");
    }
    out.push_str("</w:tbl>");
    out
}

/* ---------------------------------------------------------------- table styles */

/// The table part of a style or of one of its conditional formats:
/// {tbl: {borders, mar, indent, rowBand, colBand}, tc: {shd, borders, valign, mar}, p, r}.
fn style_part(e: &El, src: &str, rd: &Reading) -> Value {
    let mut tbl = Map::new();
    if let Some(p) = e.child("w:tblPr") {
        if let Some(b) = p.child("w:tblBorders") {
            tbl.insert("borders".into(), borders_of(b));
        }
        if let Some(m) = p.child("w:tblCellMar") {
            tbl.insert("mar".into(), margins_of(m));
        }
        if let Some(i) = p.child("w:tblInd").and_then(|i| i.attr("w:w")).and_then(int) {
            tbl.insert("indent".into(), json!(i));
        }
        if let Some(n) = val(p, "w:tblStyleRowBandSize").and_then(int) {
            tbl.insert("rowBand".into(), json!(n));
        }
        if let Some(n) = val(p, "w:tblStyleColBandSize").and_then(int) {
            tbl.insert("colBand".into(), json!(n));
        }
        if let Some(sh) = p.child("w:shd") {
            tbl.insert("shd".into(), shading_of(sh, src));
        }
    }
    let mut tc = Map::new();
    if let Some(p) = e.child("w:tcPr") {
        if let Some(b) = p.child("w:tcBorders") {
            tc.insert("borders".into(), borders_of(b));
        }
        if let Some(sh) = p.child("w:shd") {
            tc.insert("shd".into(), shading_of(sh, src));
        }
        if let Some(v) = val(p, "w:vAlign") {
            tc.insert("valign".into(), json!(v));
        }
        if let Some(m) = p.child("w:tcMar") {
            tc.insert("mar".into(), margins_of(m));
        }
    }
    let mut pp = Map::new();
    for (k, v) in para_attrs(e.child("w:pPr"), src) {
        if !v.is_null() && !matches!(k.as_str(), "sect" | "ppr" | "ind" | "spc") {
            pp.insert(k, v);
        }
    }
    let r: Vec<Value> = e.child("w:rPr").map(|r| marks_of(r, rd)).unwrap_or_default().into_iter().filter(|m| s(m, "type") != "rpr").collect();
    json!({"tbl": tbl, "tc": tc, "p": pp, "r": r})
}

/// The table look of a w:style w:type="table": its own part and its conditional formats.
pub(super) fn read_table_style(st: &El, src: &str, rd: &Reading) -> Value {
    let mut conds = Map::new();
    for c in st.els().filter(|e| e.name == "w:tblStylePr") {
        if let Some(ty) = c.attr("w:type").filter(|t| CONDS.contains(t)) {
            conds.insert(ty.into(), style_part(c, src, rd));
        }
    }
    let mut t = style_part(st, src, rd);
    t["conds"] = Value::Object(conds);
    t
}

fn style_part_xml(part: &Value, tag_props: bool) -> Vec<(String, String)> {
    let mut made: Vec<(String, String)> = Vec::new();
    let p = part.get("p").cloned().unwrap_or(json!({}));
    let ppr = ppr_inner(&p);
    if !ppr.is_empty() {
        made.push(("w:pPr".into(), format!("<w:pPr>{ppr}</w:pPr>")));
    }
    let marks: Vec<Value> = part.get("r").and_then(Value::as_array).cloned().unwrap_or_default();
    let rpr = rpr_of(&marks);
    if !rpr.is_empty() {
        made.push(("w:rPr".into(), rpr));
    }
    let tbl = &part["tbl"];
    let mut tp: Vec<(String, String)> = Vec::new();
    if tag_props {
        if let Some(n) = tbl.get("rowBand").and_then(Value::as_i64) {
            tp.push(("w:tblStyleRowBandSize".into(), format!("<w:tblStyleRowBandSize w:val=\"{n}\"/>")));
        }
        if let Some(n) = tbl.get("colBand").and_then(Value::as_i64) {
            tp.push(("w:tblStyleColBandSize".into(), format!("<w:tblStyleColBandSize w:val=\"{n}\"/>")));
        }
        if let Some(i) = tbl.get("indent").and_then(Value::as_i64) {
            tp.push(("w:tblInd".into(), format!("<w:tblInd w:w=\"{i}\" w:type=\"dxa\"/>")));
        }
    }
    if let Some(b) = tbl.get("borders") {
        let x = borders_xml("w:tblBorders", b);
        if !x.is_empty() {
            tp.push(("w:tblBorders".into(), x));
        }
    }
    if let Some(x) = tbl.get("shd").and_then(shading_xml) {
        tp.push(("w:shd".into(), x));
    }
    if let Some(m) = tbl.get("mar") {
        let x = margins_xml("w:tblCellMar", m);
        if !x.is_empty() {
            tp.push(("w:tblCellMar".into(), x));
        }
    }
    if !tp.is_empty() {
        made.push(("w:tblPr".into(), format!("<w:tblPr>{}</w:tblPr>", ordered(TBLPR_ORDER, tp, ""))));
    }
    let tc = &part["tc"];
    let mut cp: Vec<(String, String)> = Vec::new();
    if let Some(b) = tc.get("borders") {
        let x = borders_xml("w:tcBorders", b);
        if !x.is_empty() {
            cp.push(("w:tcBorders".into(), x));
        }
    }
    if let Some(x) = tc.get("shd").and_then(shading_xml) {
        cp.push(("w:shd".into(), x));
    }
    if let Some(m) = tc.get("mar") {
        let x = margins_xml("w:tcMar", m);
        if !x.is_empty() {
            cp.push(("w:tcMar".into(), x));
        }
    }
    if let Some(v) = tc.get("valign").and_then(Value::as_str) {
        cp.push(("w:vAlign".into(), format!("<w:vAlign w:val=\"{}\"/>", escape_attr(v))));
    }
    if !cp.is_empty() {
        made.push(("w:tcPr".into(), format!("<w:tcPr>{}</w:tcPr>", ordered(TCPR_ORDER, cp, ""))));
    }
    made
}

/// Elements of a new table style (w:pPr, w:rPr, w:tblPr, w:tcPr, w:tblStylePr…) from its look.
pub(super) fn table_style_elements(t: &Value) -> Vec<(String, String)> {
    let mut made = style_part_xml(t, true);
    let conds = t.get("conds").and_then(Value::as_object);
    let mut cx = String::new();
    for c in CONDS {
        let Some(part) = conds.and_then(|m| m.get(c)) else { continue };
        let inner: String = {
            let mut v = style_part_xml(part, false);
            let rank = |n: &str| ["w:pPr", "w:rPr", "w:tblPr", "w:trPr", "w:tcPr"].iter().position(|o| *o == n).unwrap_or(9);
            v.sort_by_key(|(n, _)| rank(n));
            v.into_iter().map(|(_, x)| x).collect()
        };
        cx.push_str(&format!("<w:tblStylePr w:type=\"{c}\">{inner}</w:tblStylePr>"));
    }
    if !cx.is_empty() {
        made.push(("w:tblStylePr".into(), cx));
    }
    made
}

/* ---------------------------------------------------------------- tests */

#[cfg(test)]
mod tests {
    use super::super::docx::{build, read_package, Package, WriteInfo};
    use serde_json::json;

    fn package_with(body: &str) -> Package {
        let mut p = Package::blank();
        let doc = format!(
            "<?xml version=\"1.0\"?><w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body>{body}<w:sectPr><w:pgSz w:w=\"11906\" w:h=\"16838\"/></w:sectPr></w:body></w:document>"
        );
        p.set_part("word/document.xml", doc.into_bytes());
        p
    }

    fn written(doc: &serde_json::Value, pkg: &Package) -> String {
        let out = build(doc, pkg, &WriteInfo { author: "Test", macro_enabled: false, template: false });
        String::from_utf8(out.parts.iter().find(|(n, _)| n == "word/document.xml").unwrap().1.clone()).unwrap()
    }

    const TBL: &str = r#"<w:tbl><w:tblPr><w:tblStyle w:val="TableGrid"/><w:tblW w:w="5000" w:type="pct"/><w:jc w:val="center"/><w:tblBorders><w:top w:val="single" w:sz="4" w:space="0" w:color="auto"/><w:insideH w:val="dashed" w:sz="8" w:space="0" w:color="FF0000" w:themeColor="accent1"/></w:tblBorders><w:tblLayout w:type="fixed"/><w:tblLook w:val="04A0" w:firstRow="1" w:lastRow="0" w:firstColumn="1" w:lastColumn="0" w:noHBand="0" w:noVBand="1"/><w:tblCaption w:val="Prova"/></w:tblPr><w:tblGrid><w:gridCol w:w="2000"/><w:gridCol w:w="3000"/><w:gridCol w:w="4000"/></w:tblGrid><w:tr><w:trPr><w:tblHeader/><w:trHeight w:val="400" w:hRule="exact"/></w:trPr><w:tc><w:tcPr><w:tcW w:w="5000" w:type="dxa"/><w:gridSpan w:val="2"/><w:shd w:val="clear" w:color="auto" w:fill="D9E2F3"/></w:tcPr><w:p><w:r><w:t>A</w:t></w:r></w:p></w:tc><w:tc><w:tcPr><w:vMerge w:val="restart"/><w:vAlign w:val="center"/></w:tcPr><w:p><w:r><w:t>C</w:t></w:r></w:p></w:tc></w:tr><w:tr><w:tc><w:p><w:r><w:t>A2</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>B2</w:t></w:r></w:p></w:tc><w:tc><w:tcPr><w:vMerge/></w:tcPr><w:p/></w:tc></w:tr><w:tr><w:tc><w:tcPr><w:gridSpan w:val="3"/></w:tcPr><w:tbl><w:tblGrid><w:gridCol w:w="1000"/></w:tblGrid><w:tr><w:tc><w:p><w:r><w:t>N</w:t></w:r></w:p></w:tc></w:tr></w:tbl><w:p/></w:tc></w:tr></w:tbl>"#;

    #[test]
    fn reads_tables_with_merged_cells_and_properties() {
        let l = read_package(package_with(&format!("{TBL}<w:p/>"))).unwrap();
        let t = &l.doc["content"][0];
        assert_eq!(t["type"], "table");
        let a = &t["attrs"];
        assert_eq!(a["style"], "TableGrid");
        assert_eq!(a["width"], json!({"w": 5000, "type": "pct"}));
        assert_eq!(a["align"], "center");
        assert_eq!(a["layout"], "fixed");
        assert_eq!(a["grid"], json!([2000, 3000, 4000]));
        assert_eq!(a["borders"]["insideH"]["val"], "dashed");
        assert_eq!(a["borders"]["insideH"]["color"], "FF0000");
        assert!(a["borders"]["insideH"]["x"].as_str().unwrap().contains("themeColor"));
        assert_eq!(a["look"]["firstRow"], true);
        assert_eq!(a["look"]["noVBand"], true);
        assert!(a["tblpr"].as_str().unwrap().contains("tblCaption"));
        let r0 = &t["content"][0];
        assert_eq!(r0["attrs"]["header"], true);
        assert_eq!(r0["attrs"]["height"], 400);
        assert_eq!(r0["attrs"]["hRule"], "exact");
        let c0 = &r0["content"][0];
        assert_eq!(c0["attrs"]["colspan"], 2);
        assert_eq!(c0["attrs"]["shd"]["fill"], "D9E2F3");
        let c1 = &r0["content"][1];
        assert_eq!(c1["attrs"]["rowspan"], 2);
        assert_eq!(c1["attrs"]["valign"], "center");
        // The continuation is gone: the second row has two cells
        assert_eq!(t["content"][1]["content"].as_array().unwrap().len(), 2);
        // A nested table inside the last row
        assert_eq!(t["content"][2]["content"][0]["content"][0]["type"], "table");
        assert!(!l.notes.preserved.contains_key("table"));
    }

    #[test]
    fn writes_tables_back_with_merges_in_file_form() {
        let pkg = package_with(&format!("{TBL}<w:p/>"));
        let l = read_package(pkg).unwrap();
        let xml = written(&l.doc, &l.package);
        assert!(xml.contains("<w:tblStyle w:val=\"TableGrid\"/><w:tblW w:w=\"5000\" w:type=\"pct\"/><w:jc w:val=\"center\"/>"));
        assert!(xml.contains("w:themeColor=\"accent1\""));
        assert!(xml.contains("<w:tblCaption w:val=\"Prova\"/>"));
        assert!(xml.contains("<w:tblGrid><w:gridCol w:w=\"2000\"/><w:gridCol w:w=\"3000\"/><w:gridCol w:w=\"4000\"/></w:tblGrid>"));
        assert!(xml.contains("<w:trPr><w:trHeight w:val=\"400\" w:hRule=\"exact\"/><w:tblHeader/></w:trPr>"));
        assert!(xml.contains("<w:tcW w:w=\"5000\" w:type=\"dxa\"/><w:gridSpan w:val=\"2\"/><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"D9E2F3\"/>"));
        assert!(xml.contains("<w:vMerge w:val=\"restart\"/>"));
        // The continuation cell is written again, in the third column of the second row
        let row2 = xml.split("<w:tr>").nth(2).unwrap();
        assert_eq!(row2.matches("<w:tc>").count(), 3);
        assert!(row2.contains("<w:vMerge/>"));
        // Nested table, and the cell still ends with a paragraph
        assert!(xml.contains("<w:tbl><w:tblPr><w:tblW w:w=\"0\" w:type=\"auto\"/></w:tblPr><w:tblGrid><w:gridCol w:w=\"1000\"/></w:tblGrid>"));
        // Read again: the same model
        let mut pkg2 = Package::blank();
        pkg2.set_part("word/document.xml", xml.into_bytes());
        let l2 = read_package(pkg2).unwrap();
        assert_eq!(l2.doc["content"][0], l.doc["content"][0]);
    }

    #[test]
    fn grid_before_and_missing_widths() {
        let tbl = r#"<w:tbl><w:tblPr/><w:tblGrid><w:gridCol w:w="1000"/><w:gridCol/></w:tblGrid><w:tr><w:trPr><w:gridBefore w:val="1"/></w:trPr><w:tc><w:p/></w:tc></w:tr></w:tbl>"#;
        let l = read_package(package_with(&format!("{tbl}<w:p/>"))).unwrap();
        let t = &l.doc["content"][0];
        assert_eq!(t["attrs"]["grid"], json!([1000, 1000]));
        assert_eq!(t["content"][0]["content"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn table_styles_read_and_written() {
        use super::super::docx_styles::read_styles;
        let mut pkg = package_with("<w:p/>");
        let styles = r#"<?xml version="1.0"?><w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:style w:type="table" w:styleId="TableGrid"><w:name w:val="Table Grid"/><w:basedOn w:val="TableNormal"/><w:pPr><w:spacing w:after="0" w:line="240" w:lineRule="auto"/></w:pPr><w:tblPr><w:tblBorders><w:top w:val="single" w:sz="4" w:space="0" w:color="auto"/></w:tblBorders></w:tblPr><w:tblStylePr w:type="firstRow"><w:rPr><w:b/></w:rPr><w:tcPr><w:shd w:val="clear" w:color="auto" w:fill="4472C4"/></w:tcPr></w:tblStylePr></w:style></w:styles>"#;
        pkg.set_part("word/styles.xml", styles.as_bytes().to_vec());
        let theme = super::super::docx::theme_of(&pkg);
        let list = read_styles(&pkg, &theme);
        let st = list.as_array().unwrap().iter().find(|s| s["id"] == "TableGrid").unwrap();
        assert_eq!(st["type"], "table");
        assert_eq!(st["t"]["p"]["after"], 0);
        assert_eq!(st["t"]["tbl"]["borders"]["top"]["sz"], 4);
        assert_eq!(st["t"]["conds"]["firstRow"]["r"][0]["type"], "bold");
        assert_eq!(st["t"]["conds"]["firstRow"]["tc"]["shd"]["fill"], "4472C4");
        // A new table style written from its look
        let made = super::table_style_elements(&st["t"]);
        let all: String = made.iter().map(|(_, x)| x.clone()).collect();
        assert!(all.contains("<w:tblStylePr w:type=\"firstRow\"><w:rPr><w:b/></w:rPr><w:tcPr><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"4472C4\"/></w:tcPr></w:tblStylePr>"));
    }
}
