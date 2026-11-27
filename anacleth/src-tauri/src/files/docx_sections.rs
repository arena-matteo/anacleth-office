//! Sections, headers and footers and page fields of .docx files for Anacleth Scribe
//! (PAG-LAY-001…011, stage 7e).
//!
//! - A section's properties (`w:sectPr`) become an object the editor reads and changes (page
//!   size, orientation, margins, start type, page numbering, header and footer references).
//!   The original XML travels with it; once the editor changes something (`changed: true`) the
//!   known elements are written anew and every other element is kept.
//! - Header and footer parts are read into editor content (doc attribute `hf`, by relationship
//!   id). Only those the editor changed are written back; new ones become new parts.
//! - PAGE, NUMPAGES and SECTIONPAGES fields become `field` nodes whose result the layout fills in.
use super::docx::{El, Notes, Package, Reading, escape_attr, int, on, ordered, parse_tree, resolve, s, set_override, split_fragment, theme_of};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

/// Element order of w:sectPr (header and footer references first).
const SECT_ORDER: &[&str] = &[
    "w:headerReference", "w:footerReference", "w:footnotePr", "w:endnotePr", "w:type", "w:pgSz", "w:pgMar", "w:paperSrc", "w:pgBorders", "w:lnNumType", "w:pgNumType", "w:cols",
    "w:formProt", "w:vAlign", "w:noEndnote", "w:titlePg", "w:textDirection", "w:bidi", "w:rtlGutter", "w:docGrid", "w:printerSettings", "w:sectPrChange",
];
/// The elements the editor writes itself.
const SECT_OWN: &[&str] = &["w:headerReference", "w:footerReference", "w:type", "w:pgSz", "w:pgMar", "w:pgNumType", "w:titlePg", "w:vAlign"];

/// A4 portrait with margins 2.5 cm top, 2 cm the others; header and footer 1.25 cm from the edge.
pub const BLANK_SECT: &str = r#"<w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1417" w:right="1134" w:bottom="1134" w:left="1134" w:header="708" w:footer="708" w:gutter="0"/><w:cols w:space="708"/><w:docGrid w:linePitch="360"/></w:sectPr>"#;

const HF_KINDS: [&str; 3] = ["default", "first", "even"];

/* ---------------------------------------------------------------- sections */

/// Section properties as the editor's object (lengths in twips).
pub fn sect_of(raw: &str) -> Value {
    let tree = match parse_tree(raw) {
        Ok(t) => t,
        Err(_) => return json!({ "xml": raw }),
    };
    let Some(sp) = tree.els().next() else { return json!({ "xml": raw }) };
    let num = |e: Option<&El>, k: &str| e.and_then(|e| e.attr(k)).and_then(int);
    let pg = sp.child("w:pgSz");
    let mar = sp.child("w:pgMar");
    let png = sp.child("w:pgNumType");
    let refs = |tag: &str| {
        let mut m = Map::new();
        for r in sp.els().filter(|e| e.name == tag) {
            let kind = r.attr("w:type").unwrap_or("default");
            if let Some(id) = r.attr("r:id") {
                m.insert(kind.to_string(), json!(id));
            }
        }
        Value::Object(m)
    };
    json!({
        "xml": raw,
        "type": sp.child("w:type").and_then(|t| t.attr("w:val")).unwrap_or("nextPage"),
        "w": num(pg, "w:w").unwrap_or(11906),
        "h": num(pg, "w:h").unwrap_or(16838),
        "orient": pg.and_then(|p| p.attr("w:orient")).unwrap_or("portrait"),
        "code": num(pg, "w:code"),
        "top": num(mar, "w:top").unwrap_or(1440),
        "right": num(mar, "w:right").unwrap_or(1440),
        "bottom": num(mar, "w:bottom").unwrap_or(1440),
        "left": num(mar, "w:left").unwrap_or(1440),
        "header": num(mar, "w:header").unwrap_or(720),
        "footer": num(mar, "w:footer").unwrap_or(720),
        "gutter": num(mar, "w:gutter").unwrap_or(0),
        "titlePg": sp.child("w:titlePg").is_some_and(on),
        "pgFmt": png.and_then(|p| p.attr("w:fmt")),
        "pgStart": num(png, "w:start"),
        "chapStyle": png.and_then(|p| p.attr("w:chapStyle")),
        "chapSep": png.and_then(|p| p.attr("w:chapSep")),
        "vAlign": sp.child("w:vAlign").and_then(|v| v.attr("w:val")),
        "cols": num(sp.child("w:cols"), "w:num"),
        "hdr": refs("w:headerReference"),
        "ftr": refs("w:footerReference"),
    })
}

/// The w:sectPr of a section object: the original when unchanged, else the known elements
/// written anew around the kept ones. A plain string is raw XML (older documents).
pub fn sect_xml(v: &Value) -> String {
    if let Some(raw) = v.as_str() {
        return raw.to_string();
    }
    let raw = s(v, "xml");
    if !raw.is_empty() && v.get("changed").and_then(Value::as_bool) != Some(true) {
        return raw.to_string();
    }
    let raw = if raw.is_empty() { BLANK_SECT } else { raw };
    // Start tag (its attributes) and the elements that are kept
    let start_end = raw.find('>').map(|i| i + 1).unwrap_or(0);
    let mut start = raw[..start_end].to_string();
    let inner = if start.ends_with("/>") {
        start = format!("{}>", start.trim_end_matches("/>"));
        ""
    } else {
        raw[start_end..].trim_end().strip_suffix("</w:sectPr>").unwrap_or("")
    };
    let kept: String = split_fragment(inner).into_iter().filter(|(n, _)| !SECT_OWN.contains(&n.as_str())).map(|(_, x)| x).collect();
    let n = |k: &str| v.get(k).and_then(Value::as_f64).map(|f| f.round() as i64);
    let mut made: Vec<(String, String)> = Vec::new();
    for (tag, key) in [("w:headerReference", "hdr"), ("w:footerReference", "ftr")] {
        for kind in HF_KINDS {
            let id = v.pointer(&format!("/{key}/{kind}")).and_then(Value::as_str).unwrap_or("");
            if !id.is_empty() {
                made.push((tag.into(), format!("<{tag} w:type=\"{kind}\" r:id=\"{}\"/>", escape_attr(id))));
            }
        }
    }
    let ty = s(v, "type");
    if !ty.is_empty() && ty != "nextPage" {
        made.push(("w:type".into(), format!("<w:type w:val=\"{}\"/>", escape_attr(ty))));
    }
    let mut pg = format!("<w:pgSz w:w=\"{}\" w:h=\"{}\"", n("w").unwrap_or(11906), n("h").unwrap_or(16838));
    if s(v, "orient") == "landscape" {
        pg.push_str(" w:orient=\"landscape\"");
    }
    if let Some(c) = n("code") {
        pg.push_str(&format!(" w:code=\"{c}\""));
    }
    made.push(("w:pgSz".into(), format!("{pg}/>")));
    made.push((
        "w:pgMar".into(),
        format!(
            "<w:pgMar w:top=\"{}\" w:right=\"{}\" w:bottom=\"{}\" w:left=\"{}\" w:header=\"{}\" w:footer=\"{}\" w:gutter=\"{}\"/>",
            n("top").unwrap_or(1440),
            n("right").unwrap_or(1440),
            n("bottom").unwrap_or(1440),
            n("left").unwrap_or(1440),
            n("header").unwrap_or(720),
            n("footer").unwrap_or(720),
            n("gutter").unwrap_or(0)
        ),
    ));
    let mut png = String::new();
    let fmt = s(v, "pgFmt");
    if !fmt.is_empty() && fmt != "decimal" {
        png.push_str(&format!(" w:fmt=\"{}\"", escape_attr(fmt)));
    }
    if let Some(st) = n("pgStart") {
        png.push_str(&format!(" w:start=\"{st}\""));
    }
    for k in ["chapStyle", "chapSep"] {
        let x = s(v, k);
        if !x.is_empty() {
            png.push_str(&format!(" w:{k}=\"{}\"", escape_attr(x)));
        }
    }
    if !png.is_empty() {
        made.push(("w:pgNumType".into(), format!("<w:pgNumType{png}/>")));
    }
    let va = s(v, "vAlign");
    if !va.is_empty() && va != "top" {
        made.push(("w:vAlign".into(), format!("<w:vAlign w:val=\"{}\"/>", escape_attr(va))));
    }
    if v.get("titlePg").and_then(Value::as_bool) == Some(true) {
        made.push(("w:titlePg".into(), "<w:titlePg/>".into()));
    }
    format!("{start}{}</w:sectPr>", ordered(SECT_ORDER, made, &kept))
}

/* ---------------------------------------------------------------- settings */

/// Different odd and even pages (w:settings/w:evenAndOddHeaders), a document-wide setting.
pub fn even_odd(pkg: &Package) -> bool {
    let Some(name) = pkg.related("/settings") else { return false };
    let Some(xml) = pkg.part_str(&name) else { return false };
    parse_tree(&xml).ok().and_then(|t| t.find("w:evenAndOddHeaders").map(on)).unwrap_or(false)
}

/// Settings that come after w:evenAndOddHeaders in the schema.
const AFTER_EVEN_ODD: &[&str] = &[
    "<w:bookFoldRevPrinting", "<w:bookFoldPrinting", "<w:drawingGrid", "<w:displayHorizontalDrawingGridEvery", "<w:displayVerticalDrawingGridEvery", "<w:doNotUseMarginsForDrawingGridOrigin",
    "<w:doNotShadeFormData", "<w:noPunctuationKerning", "<w:characterSpacingControl", "<w:printTwoOnOne", "<w:strictFirstAndLastChars", "<w:noLineBreaks", "<w:savePreviewPicture",
    "<w:doNotValidateAgainstSchema", "<w:saveInvalidXml", "<w:ignoreMixedContent", "<w:alwaysShowPlaceholderText", "<w:doNotDemarcateInvalidXml", "<w:saveXmlDataOnly",
    "<w:useXSLTWhenSaving", "<w:saveThroughXslt", "<w:showXMLTags", "<w:alwaysMergeEmptyNamespace", "<w:updateFields", "<w:hdrShapeDefaults", "<w:footnotePr", "<w:endnotePr",
    "<w:compat", "<w:docVars", "<w:rsids", "<m:mathPr", "<w:attachedSchema", "<w:themeFontLang", "<w:clrSchemeMapping", "<w:doNotIncludeSubdocsInStats",
    "<w:doNotAutoCompressPictures", "<w:forceUpgrade", "<w:captions", "<w:readModeInkLockDown", "<w:smartTagType", "<sl:schemaLibrary", "<w:shapeDefaults",
    "<w:doNotEmbedSmartTags", "<w:decimalSymbol", "<w:listSeparator", "</w:settings>",
];

pub fn set_even_odd(pkg: &mut Package, on_: bool) {
    if even_odd(pkg) == on_ {
        return;
    }
    let Some(name) = pkg.related("/settings") else { return };
    let Some(xml) = pkg.part_str(&name) else { return };
    // Drop the current element, then add it where the schema wants it
    let mut out = xml.clone();
    if let Some(a) = out.find("<w:evenAndOddHeaders") {
        let end = out[a..].find("/>").map(|e| a + e + 2).unwrap_or(out.len());
        out.replace_range(a..end, "");
    }
    if on_ {
        let at = AFTER_EVEN_ODD.iter().filter_map(|t| out.find(t)).min();
        let Some(i) = at else { return };
        out.insert_str(i, "<w:evenAndOddHeaders/>");
    }
    pkg.set_part(&name, out.into_bytes());
}

/* ---------------------------------------------------------------- headers and footers */

const HEADER_TYPE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/header";
const FOOTER_TYPE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/footer";
const HEADER_CT: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.header+xml";
const FOOTER_CT: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml";

/// Relationship id → target of a part's relationships file.
pub(super) fn rels_of(pkg: &Package, rels_name: &str) -> HashMap<String, (String, String)> {
    let mut m = HashMap::new();
    if let Some(r) = pkg.part_str(rels_name).and_then(|x| parse_tree(&x).ok()) {
        for e in r.els().flat_map(|e| e.els()) {
            if let (Some(id), Some(t)) = (e.attr("Id"), e.attr("Target")) {
                m.insert(id.to_string(), (t.to_string(), e.attr("Type").unwrap_or("").to_string()));
            }
        }
    }
    m
}

/// The relationships part of any part ("word/header1.xml" → "word/_rels/header1.xml.rels").
pub fn rels_name_of(part: &str) -> String {
    let (dir, file) = part.rsplit_once('/').unwrap_or(("", part));
    if dir.is_empty() { format!("_rels/{file}.rels") } else { format!("{dir}/_rels/{file}.rels") }
}

/// Header and footer parts of the document, read into editor content: {rId: {kind, part, content}}.
pub(super) fn read_parts(pkg: &Package, notes: &mut Notes, read_blocks: impl Fn(&El, &mut Reading) -> Vec<Value>) -> Value {
    let mut out = Map::new();
    let dir = pkg.main.rsplit_once('/').map(|(d, _)| d).unwrap_or("").to_string();
    for (id, (target, ty)) in rels_of(pkg, &pkg.main_rels()) {
        let kind = if ty.ends_with("/header") {
            "header"
        } else if ty.ends_with("/footer") {
            "footer"
        } else {
            continue;
        };
        let part = resolve(&dir, &target);
        let Some(src) = pkg.part_str(&part) else { continue };
        let Ok(tree) = parse_tree(&src) else {
            log::warn!("{part}: unreadable {kind}");
            continue;
        };
        let Some(root) = tree.els().find(|e| e.name == "w:hdr" || e.name == "w:ftr") else { continue };
        let rels = rels_of(pkg, &rels_name_of(&part)).into_iter().map(|(k, (t, _))| (k, t)).collect();
        let mut rd = Reading { src: &src, theme: theme_of(pkg), rels, notes: Notes::default(), dir: part.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default() };
        let content = read_blocks(root, &mut rd);
        for (k, n) in rd.notes.preserved {
            *notes.preserved.entry(k).or_default() += n;
        }
        out.insert(id, json!({ "kind": kind, "part": part, "content": content }));
    }
    Value::Object(out)
}

/// Writes the header and footer parts the editor changed or added. `blocks_xml` turns editor
/// blocks into WordprocessingML and returns new hyperlink relationships (id, target).
pub(super) fn write_parts(pkg: &mut Package, original: &Package, hf: Option<&Value>, root_tag: &str, blocks_xml: impl Fn(&[Value], &str, &str, &str) -> (String, String)) {
    let Some(map) = hf.and_then(Value::as_object) else { return };
    let main_rels = pkg.main_rels();
    let dir = pkg.main.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default();
    let mut ids: Vec<&String> = map.keys().collect();
    ids.sort();
    for id in ids {
        let e = &map[id];
        if e.get("changed").and_then(Value::as_bool) != Some(true) {
            continue;
        }
        let kind = if s(e, "kind") == "footer" { "footer" } else { "header" };
        let tag = if kind == "footer" { "w:ftr" } else { "w:hdr" };
        let mut part = s(e, "part").to_string();
        let is_new = part.is_empty() || original.part_str(&part).is_none();
        if part.is_empty() {
            let mut n = 1;
            while pkg.part_str(&format!("{dir}/{kind}{n}.xml")).is_some() {
                n += 1;
            }
            part = if dir.is_empty() { format!("{kind}{n}.xml") } else { format!("{dir}/{kind}{n}.xml") };
        }
        let empty = Vec::new();
        let content = e.get("content").and_then(Value::as_array).unwrap_or(&empty);
        let rn = rels_name_of(&part);
        let taken = pkg.part_str(&rn).unwrap_or_default();
        let part_dir = part.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default();
        let (mut body, links) = blocks_xml(content, &format!("rIdScribe{}", id.trim_start_matches("rId")), &taken, &part_dir);
        if body.is_empty() || !body.contains("<w:p") {
            body.push_str("<w:p/>");
        }
        // The original root element keeps its namespace declarations
        let start = original
            .part_str(&part)
            .and_then(|x| {
                let a = x.find(&format!("<{tag}"))?;
                let b = x[a..].find('>')? + a + 1;
                Some(x[a..b].to_string())
            })
            .filter(|t| !t.ends_with("/>"))
            .unwrap_or_else(|| root_tag.replacen("<w:document", &format!("<{tag}"), 1));
        let xml = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n{start}{body}</{tag}>");
        pkg.set_part(&part, xml.into_bytes());
        if !links.is_empty() {
            let rels = pkg
                .part_str(&rn)
                .unwrap_or_else(|| "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"></Relationships>".into());
            pkg.set_part(&rn, rels.replace("</Relationships>", &format!("{links}</Relationships>")).into_bytes());
        }
        if is_new {
            let rels = pkg.part_str(&main_rels).unwrap_or_default();
            if !rels.contains(&format!("Id=\"{id}\"")) {
                let target = part.strip_prefix(&format!("{dir}/")).unwrap_or(&part).to_string();
                let ty = if kind == "footer" { FOOTER_TYPE } else { HEADER_TYPE };
                let r = rels.replace("</Relationships>", &format!("<Relationship Id=\"{}\" Type=\"{ty}\" Target=\"{}\"/></Relationships>", escape_attr(id), escape_attr(&target)));
                pkg.set_part(&main_rels, r.into_bytes());
            }
            let types = pkg.part_str("[Content_Types].xml").unwrap_or_default();
            pkg.set_part("[Content_Types].xml", set_override(&types, &part, if kind == "footer" { FOOTER_CT } else { HEADER_CT }).into_bytes());
        }
        log::debug!("{kind} {id} written to {part}");
    }
}

/* ---------------------------------------------------------------- page fields */

/// PAGE, NUMPAGES and SECTIONPAGES: the fields the page layout fills in.
pub fn is_page_field(instr: &str) -> bool {
    matches!(instr.split_whitespace().next().map(str::to_ascii_uppercase).as_deref(), Some("PAGE" | "NUMPAGES" | "SECTIONPAGES"))
}

pub fn field_node(instr: &str, result: &str, marks: &[Value]) -> Value {
    field_node_locked(instr, result, marks, false)
}

/// A field (instruction and last result); `lock`: never updated (w:fldLock).
pub fn field_node_locked(instr: &str, result: &str, marks: &[Value], lock: bool) -> Value {
    let mut f = json!({"type": "field", "attrs": {"instr": instr.trim(), "result": result, "lock": lock}});
    if !marks.is_empty() {
        f["marks"] = Value::Array(marks.to_vec());
    }
    f
}

/// fldChar type ("begin", "separate", "end") or instruction text of a kept field-code run.
enum Code {
    /// begin: locked, a form field (w:ffData: kept as it is)
    Begin(bool, bool),
    Separate,
    End,
    Instr(String),
}

fn code_of(n: &Value) -> Option<Code> {
    if s(n, "type") != "opaque" || s(&n["attrs"], "kind") != "field-code" {
        return None;
    }
    let xml = s(&n["attrs"], "xml");
    let tree = parse_tree(xml).ok()?;
    if let Some(fc) = tree.find("w:fldChar") {
        return match fc.attr("w:fldCharType") {
            Some("begin") => Some(Code::Begin(matches!(fc.attr("w:fldLock"), Some("1" | "true" | "on")), fc.find("w:ffData").is_some())),
            Some("separate") => Some(Code::Separate),
            Some("end") => Some(Code::End),
            _ => None,
        };
    }
    let it = tree.find("w:instrText")?;
    let mut text = String::new();
    for k in &it.kids {
        if let super::docx::Node::Text(t) = k {
            text.push_str(t);
        }
    }
    Some(Code::Instr(text))
}

/// Page fields written as runs (begin, instruction, separate, result, end) inside one
/// paragraph become `field` nodes. Returns how many were made.
pub fn collapse_fields(content: &mut Vec<Value>) -> usize {
    let mut made = 0;
    let mut i = 0;
    while i < content.len() {
        let Some(Code::Begin(lock, form)) = code_of(&content[i]) else {
            i += 1;
            continue;
        };
        // Scan this field; nested fields are left as they are
        let mut instr = String::new();
        let mut sep = None;
        let mut end = None;
        let mut j = i + 1;
        while j < content.len() {
            match code_of(&content[j]) {
                Some(Code::Begin(..)) => break,
                Some(Code::Instr(t)) if sep.is_none() => instr.push_str(&t),
                Some(Code::Separate) => sep = Some(j),
                Some(Code::End) => {
                    end = Some(j);
                    break;
                }
                _ => {}
            }
            j += 1;
        }
        let Some(end) = end else {
            i += 1;
            continue;
        };
        let name = instr.split_whitespace().next().unwrap_or("").to_ascii_uppercase();
        let result_nodes: Vec<Value> = sep.map(|s_| content[s_ + 1..end].to_vec()).unwrap_or_default();
        let all_text = result_nodes.iter().all(|n| s(n, "type") == "text");
        // A link written as a field: its result becomes linked text (PAG-REF-009)
        if name == "HYPERLINK" && all_text && !form {
            if let Some(href) = hyperlink_target(&instr) {
                let tooltip = switch_arg(&instr, "o");
                let linked: Vec<Value> = result_nodes
                    .into_iter()
                    .map(|mut n| {
                        let mut marks = n.get("marks").and_then(Value::as_array).cloned().unwrap_or_default();
                        marks.push(json!({"type": "link", "attrs": {"href": href, "xml": null, "tooltip": tooltip}}));
                        n["marks"] = Value::Array(marks);
                        n
                    })
                    .collect();
                let n = linked.len();
                content.splice(i..=end, linked);
                made += 1;
                i += n.max(1);
                continue;
            }
        }
        // One field node: a result of plain text in one format (else kept as it is)
        let same_marks = result_nodes.windows(2).all(|w| w[0].get("marks") == w[1].get("marks"));
        let keep_raw = form || !all_text || !same_marks || matches!(name.as_str(), "TOC" | "INDEX" | "TOA" | "BIBLIOGRAPHY" | "CITATION" | "EQ" | "" );
        if keep_raw && !is_page_field(&instr) {
            i = end + 1;
            continue;
        }
        if !all_text {
            i = end + 1;
            continue;
        }
        let result: String = result_nodes.iter().map(|n| s(n, "text")).collect();
        let marks = result_nodes
            .iter()
            .find(|n| s(n, "type") == "text")
            .or(Some(&content[i]))
            .and_then(|n| n.get("marks"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let node = field_node_locked(&instr, &result, &marks, lock);
        content.splice(i..=end, [node]);
        made += 1;
        i += 1;
    }
    made
}

/// The quoted argument after a switch (`\o "text"`), or None.
fn switch_arg(instr: &str, sw: &str) -> Option<String> {
    let pat = format!("\\{sw}");
    let at = instr.find(&pat)? + pat.len();
    let rest = instr[at..].trim_start();
    let rest = rest.strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_string())
}

/// Where a HYPERLINK field points: its address, or "#bookmark" (\l).
fn hyperlink_target(instr: &str) -> Option<String> {
    let body = instr.trim_start().get(9..)?.trim_start();
    let address = if let Some(r) = body.strip_prefix('"') { r.find('"').map(|e| r[..e].to_string()) } else { body.split_whitespace().next().filter(|w| !w.starts_with('\\')).map(str::to_string) };
    match (address.filter(|a| !a.is_empty()), switch_arg(instr, "l")) {
        (Some(a), Some(l)) => Some(format!("{a}#{l}")),
        (Some(a), None) => Some(a),
        (None, Some(l)) => Some(format!("#{l}")),
        _ => None,
    }
}

/// The runs of a page field (complex field form, so Word and LibreOffice update it).
/// A field as complex field runs; `lock` keeps others from updating it.
pub fn field_xml_locked(instr: &str, result: &str, rpr: &str, lock: bool) -> String {
    let esc = |t: &str| escape_attr(t);
    let lock = if lock { " w:fldLock=\"true\"" } else { "" };
    format!(
        "<w:r>{rpr}<w:fldChar w:fldCharType=\"begin\"{lock}/></w:r><w:r>{rpr}<w:instrText xml:space=\"preserve\"> {} </w:instrText></w:r><w:r>{rpr}<w:fldChar w:fldCharType=\"separate\"/></w:r><w:r>{rpr}<w:t>{}</w:t></w:r><w:r>{rpr}<w:fldChar w:fldCharType=\"end\"/></w:r>",
        esc(instr.trim()),
        esc(if result.is_empty() && is_page_field(instr) { "1" } else { result })
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn section_object_round_trips_and_keeps_unknown_elements() {
        let raw = r#"<w:sectPr w:rsidR="00AB"><w:headerReference w:type="default" r:id="rId8"/><w:footerReference w:type="first" r:id="rId9"/><w:type w:val="continuous"/><w:pgSz w:w="12240" w:h="15840" w:code="1"/><w:pgMar w:top="1440" w:right="1080" w:bottom="1440" w:left="1080" w:header="720" w:footer="720" w:gutter="0"/><w:pgNumType w:fmt="lowerRoman" w:start="3"/><w:cols w:space="720"/><w:titlePg/><w:docGrid w:linePitch="360"/></w:sectPr>"#;
        let mut v = sect_of(raw);
        assert_eq!(v["type"], "continuous");
        assert_eq!(v["w"], 12240);
        assert_eq!(v["code"], 1);
        assert_eq!(v["left"], 1080);
        assert_eq!(v["pgFmt"], "lowerRoman");
        assert_eq!(v["pgStart"], 3);
        assert_eq!(v["titlePg"], true);
        assert_eq!(v["hdr"]["default"], "rId8");
        assert_eq!(v["ftr"]["first"], "rId9");
        assert_eq!(sect_xml(&v), raw, "unchanged: the original");
        v["changed"] = json!(true);
        v["orient"] = json!("landscape");
        v["w"] = json!(15840);
        v["h"] = json!(12240);
        v["pgFmt"] = json!("decimal");
        v["pgStart"] = Value::Null;
        v["titlePg"] = json!(false);
        let x = sect_xml(&v);
        assert!(x.starts_with("<w:sectPr w:rsidR=\"00AB\">"));
        assert!(x.contains("<w:pgSz w:w=\"15840\" w:h=\"12240\" w:orient=\"landscape\" w:code=\"1\"/>"));
        assert!(!x.contains("pgNumType") && !x.contains("titlePg"));
        assert!(x.contains("<w:cols w:space=\"720\"/>") && x.contains("<w:docGrid w:linePitch=\"360\"/>"));
        let order: Vec<usize> = ["<w:headerReference", "<w:footerReference", "<w:type", "<w:pgSz", "<w:pgMar", "<w:cols", "<w:docGrid"].iter().map(|t| x.find(t).unwrap()).collect();
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{x}");
        assert_eq!(sect_of(&x)["orient"], "landscape");
    }

    #[test]
    fn page_fields_collapse_into_field_nodes() {
        let op = |xml: &str| json!({"type": "opaque", "attrs": {"kind": "field-code", "xml": xml, "text": ""}});
        let mut c = vec![
            json!({"type": "text", "text": "Pagina "}),
            op(r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r>"#),
            op(r#"<w:r><w:instrText xml:space="preserve"> PAGE \* MERGEFORMAT </w:instrText></w:r>"#),
            op(r#"<w:r><w:fldChar w:fldCharType="separate"/></w:r>"#),
            json!({"type": "text", "text": "4", "marks": [{"type": "bold"}]}),
            op(r#"<w:r><w:fldChar w:fldCharType="end"/></w:r>"#),
            json!({"type": "text", "text": " di "}),
            op(r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r>"#),
            op(r#"<w:r><w:instrText> TOC \o </w:instrText></w:r>"#),
            op(r#"<w:r><w:fldChar w:fldCharType="end"/></w:r>"#),
        ];
        assert_eq!(collapse_fields(&mut c), 1);
        assert_eq!(c.len(), 6);
        assert_eq!(c[1]["type"], "field");
        assert_eq!(c[1]["attrs"]["instr"], "PAGE \\* MERGEFORMAT");
        assert_eq!(c[1]["attrs"]["result"], "4");
        assert_eq!(c[1]["marks"][0]["type"], "bold");
        assert_eq!(c[4]["attrs"]["kind"], "field-code", "other fields stay kept");
        let x = field_xml_locked("NUMPAGES", "", "<w:rPr><w:b/></w:rPr>", false);
        assert!(x.contains("<w:instrText xml:space=\"preserve\"> NUMPAGES </w:instrText>") && x.contains("<w:t>1</w:t>"));
    }

    #[test]
    fn even_and_odd_setting_is_placed_in_schema_order() {
        let mut pkg = Package::blank();
        assert!(!even_odd(&pkg));
        set_even_odd(&mut pkg, true);
        assert!(even_odd(&pkg));
        let name = pkg.related("/settings").unwrap();
        let x = pkg.part_str(&name).unwrap();
        assert!(x.find("<w:evenAndOddHeaders/>").unwrap() < x.find("<w:characterSpacingControl").unwrap_or(x.len()), "{x}");
        set_even_odd(&mut pkg, false);
        assert!(!even_odd(&pkg));
    }

    #[test]
    fn fields_collapse_links_become_marks_mixed_results_stay() {
        let code = |x: &str| json!({"type": "opaque", "attrs": {"kind": "field-code", "xml": x}});
        let begin = |lock: bool| code(&format!("<w:r><w:fldChar w:fldCharType=\"begin\"{}/></w:r>", if lock { " w:fldLock=\"1\"" } else { "" }));
        let instr = |t: &str| code(&format!("<w:r><w:instrText>{t}</w:instrText></w:r>"));
        let sep = code("<w:r><w:fldChar w:fldCharType=\"separate\"/></w:r>");
        let end = code("<w:r><w:fldChar w:fldCharType=\"end\"/></w:r>");
        let text = |t: &str, bold: bool| if bold { json!({"type": "text", "text": t, "marks": [{"type": "bold"}]}) } else { json!({"type": "text", "text": t}) };
        let mut c = vec![
            begin(true), instr(" DATE \\@ \"d/M/yyyy\" "), sep.clone(), text("1/2/2026", false), end.clone(),
            begin(false), instr(" HYPERLINK \"https://x.org\" \\o \"tip\" "), sep.clone(), text("qui", false), text(" là", true), end.clone(),
            begin(false), instr(" AUTHOR "), sep.clone(), text("Ma", false), text("rio", true), end.clone(),
        ];
        collapse_fields(&mut c);
        assert_eq!(c[0]["type"], "field");
        assert_eq!(c[0]["attrs"]["lock"], true);
        assert_eq!(c[0]["attrs"]["result"], "1/2/2026");
        assert_eq!(c[1]["marks"][0]["attrs"]["href"], "https://x.org");
        assert_eq!(c[1]["marks"][0]["attrs"]["tooltip"], "tip");
        assert_eq!(c[2]["marks"].as_array().unwrap().len(), 2, "bold kept, link added");
        assert_eq!(c[3]["type"], "opaque", "a result in two formats stays as it is");
        assert!(field_xml_locked("DATE", "x", "", true).contains("w:fldLock=\"true\""));
    }
}
