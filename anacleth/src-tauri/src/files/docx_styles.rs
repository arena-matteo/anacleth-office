//! Styles (word/styles.xml, PAG-STY-001..009) and list numbering (word/numbering.xml,
//! PAG-LST-001..008) of Scribe documents.
//!
//! Reading turns paragraph and character styles into the editor's model: each style carries
//! its paragraph attributes and run marks in the same form as the document's paragraphs and
//! text (src/js/scribe/styles.js), plus the original XML. The editor drops that XML when it
//! changes a style; saving then writes a new w:style for it and copies every other style, the
//! document defaults and the latent styles as they were. Numbering works the same way: list
//! definitions keep their XML until Scribe creates new ones.
use super::docx::{escape_attr, int, marks_of, on, ordered, para_attrs, parse_tree, ppr_inner, rpr_of, s, set_override, El, Package, Reading, Theme};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};

const STYLES_TYPE: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml";
const NUMBERING_TYPE: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml";
const REL_STYLES: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles";
const REL_NUMBERING: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering";
const W_NS: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

/// Children of w:style the editor reads (the others stay as XML in `extra`).
const KNOWN: [&str; 11] = ["w:name", "w:basedOn", "w:next", "w:link", "w:autoRedefine", "w:uiPriority", "w:semiHidden", "w:unhideWhenUsed", "w:qFormat", "w:pPr", "w:rPr"];
/// Element order inside w:style (CT_Style).
const STYLE_ORDER: &[&str] = &[
    "w:name", "w:aliases", "w:basedOn", "w:next", "w:link", "w:autoRedefine", "w:hidden", "w:uiPriority", "w:semiHidden", "w:unhideWhenUsed", "w:qFormat", "w:locked",
    "w:personal", "w:personalCompose", "w:personalReply", "w:rsid", "w:pPr", "w:rPr", "w:tblPr", "w:trPr", "w:tcPr", "w:tblStylePr",
];
/// Element order inside w:lvl (CT_Lvl).
const LVL_ORDER: &[&str] = &["w:start", "w:numFmt", "w:lvlRestart", "w:pStyle", "w:isLgl", "w:suff", "w:lvlText", "w:lvlPicBulletId", "w:legacy", "w:lvlJc", "w:pPr", "w:rPr"];

fn part_tree(pkg: &Package, kind: &str) -> Option<(String, String)> {
    let name = pkg.related(kind)?;
    let xml = pkg.part_str(&name)?;
    Some((name, xml))
}

fn val<'a>(e: &'a El, child: &str) -> Option<&'a str> {
    e.child(child).and_then(|c| c.attr("w:val"))
}

/* ---------------------------------------------------------------- styles: reading */

/// Paragraph and character styles, in the file's order (other kinds stay in the part).
pub(super) fn read_styles(pkg: &Package, theme: &Theme) -> Value {
    let Some((_, xml)) = part_tree(pkg, "/styles") else { return json!([]) };
    let Ok(tree) = parse_tree(&xml) else { return json!([]) };
    let Some(root) = tree.els().next() else { return json!([]) };
    let rd = Reading { src: &xml, theme: Theme { minor: theme.minor.clone(), major: theme.major.clone() }, rels: HashMap::new(), notes: Default::default(), dir: String::new() };
    let mut out = Vec::new();
    for st in root.els().filter(|e| e.name == "w:style") {
        let kind = st.attr("w:type").unwrap_or("paragraph");
        if kind != "paragraph" && kind != "character" && kind != "table" {
            continue;
        }
        let Some(id) = st.attr("w:styleId") else { continue };
        let flag = |name: &str| st.child(name).is_some_and(on);
        let mut p = Map::new();
        if kind == "paragraph" {
            for (k, v) in para_attrs(st.child("w:pPr"), &xml) {
                if !v.is_null() && k != "sect" {
                    p.insert(k, v);
                }
            }
        }
        let r = st.child("w:rPr").map(|r| marks_of(r, &rd)).unwrap_or_default();
        let extra: String = st.els().filter(|e| !KNOWN.contains(&e.name.as_str())).map(|e| e.raw(&xml)).collect();
        // Table styles: their look (borders, shading, conditional formats) for the editor
        if kind == "table" {
            let known = ["w:name", "w:basedOn", "w:next", "w:link", "w:autoRedefine", "w:uiPriority", "w:semiHidden", "w:unhideWhenUsed", "w:qFormat"];
            let rest: String = st
                .els()
                .filter(|e| !known.contains(&e.name.as_str()) && !matches!(e.name.as_str(), "w:pPr" | "w:rPr" | "w:tblPr" | "w:trPr" | "w:tcPr" | "w:tblStylePr"))
                .map(|e| e.raw(&xml))
                .collect();
            out.push(json!({
                "id": id,
                "type": "table",
                "name": val(st, "w:name").unwrap_or(id),
                "basedOn": val(st, "w:basedOn"),
                "default": matches!(st.attr("w:default"), Some("1" | "true" | "on")),
                "custom": matches!(st.attr("w:customStyle"), Some("1" | "true" | "on")),
                "primary": flag("w:qFormat"),
                "priority": val(st, "w:uiPriority").and_then(int),
                "semiHidden": flag("w:semiHidden"),
                "unhide": flag("w:unhideWhenUsed"),
                "t": super::docx_tables::read_table_style(st, &xml, &rd),
                "extra": rest,
                "xml": st.raw(&xml),
            }));
            continue;
        }
        out.push(json!({
            "id": id,
            "type": kind,
            "name": val(st, "w:name").unwrap_or(id),
            "basedOn": val(st, "w:basedOn"),
            "next": val(st, "w:next"),
            "link": val(st, "w:link"),
            "default": matches!(st.attr("w:default"), Some("1" | "true" | "on")),
            "custom": matches!(st.attr("w:customStyle"), Some("1" | "true" | "on")),
            "primary": flag("w:qFormat"),
            "priority": val(st, "w:uiPriority").and_then(int),
            "semiHidden": flag("w:semiHidden"),
            "unhide": flag("w:unhideWhenUsed"),
            "auto": flag("w:autoRedefine"),
            "p": p,
            "r": r,
            "extra": extra,
            "xml": st.raw(&xml),
        }));
    }
    Value::Array(out)
}

/* ---------------------------------------------------------------- styles: writing */

fn style_xml(st: &Value) -> String {
    let kind = match s(st, "type") {
        "character" => "character",
        "table" => "table",
        _ => "paragraph",
    };
    let id = s(st, "id");
    let mut made: Vec<(String, String)> = Vec::new();
    let name = if s(st, "name").is_empty() { id } else { s(st, "name") };
    made.push(("w:name".into(), format!("<w:name w:val=\"{}\"/>", escape_attr(name))));
    for (key, el) in [("basedOn", "w:basedOn"), ("next", "w:next"), ("link", "w:link")] {
        let v = s(st, key);
        if !v.is_empty() {
            made.push((el.into(), format!("<{el} w:val=\"{}\"/>", escape_attr(v))));
        }
    }
    let flag = |k: &str| st.get(k).and_then(Value::as_bool).unwrap_or(false);
    if flag("auto") {
        made.push(("w:autoRedefine".into(), "<w:autoRedefine/>".into()));
    }
    if let Some(n) = st.get("priority").and_then(Value::as_i64) {
        made.push(("w:uiPriority".into(), format!("<w:uiPriority w:val=\"{n}\"/>")));
    }
    for (key, el) in [("semiHidden", "w:semiHidden"), ("unhide", "w:unhideWhenUsed"), ("primary", "w:qFormat")] {
        if flag(key) {
            made.push((el.into(), format!("<{el}/>")));
        }
    }
    if kind == "table" {
        made.extend(super::docx_tables::table_style_elements(&st["t"]));
        let inner = ordered(STYLE_ORDER, made, s(st, "extra"));
        let def = if flag("default") { " w:default=\"1\"" } else { "" };
        let custom = if flag("custom") { " w:customStyle=\"1\"" } else { "" };
        return format!("<w:style w:type=\"table\"{def}{custom} w:styleId=\"{}\">{inner}</w:style>", escape_attr(id));
    }
    if kind == "paragraph" {
        let ppr = ppr_inner(&st["p"]);
        if !ppr.is_empty() {
            made.push(("w:pPr".into(), format!("<w:pPr>{ppr}</w:pPr>")));
        }
    }
    let marks: Vec<Value> = st.get("r").and_then(Value::as_array).cloned().unwrap_or_default();
    let rpr = rpr_of(&marks);
    if !rpr.is_empty() {
        made.push(("w:rPr".into(), rpr));
    }
    let inner = ordered(STYLE_ORDER, made, s(st, "extra"));
    let def = if flag("default") { " w:default=\"1\"" } else { "" };
    let custom = if flag("custom") { " w:customStyle=\"1\"" } else { "" };
    format!("<w:style w:type=\"{kind}\"{def}{custom} w:styleId=\"{}\">{inner}</w:style>", escape_attr(id))
}

/// Writes the styles the editor changed, added or deleted; untouched styles, the document
/// defaults and the latent styles are copied as they were. Nothing changes when the editor
/// changed no style.
pub(super) fn write_styles(pkg: &mut Package, styles: Option<&Value>) {
    let Some(list) = styles.and_then(Value::as_array) else { return };
    let changed = list.iter().any(|st| st.get("xml").and_then(Value::as_str).is_none() || st.get("deleted").and_then(Value::as_bool) == Some(true));
    if !changed {
        return;
    }
    let by_id: HashMap<&str, &Value> = list.iter().map(|st| (s(st, "id"), st)).collect();
    let mut written: HashSet<String> = HashSet::new();
    let fresh = |st: &Value| st.get("xml").and_then(Value::as_str).map(String::from).unwrap_or_else(|| style_xml(st));
    let alive = |st: &Value| st.get("deleted").and_then(Value::as_bool) != Some(true);

    let (name, out) = match part_tree(pkg, "/styles") {
        Some((name, xml)) => {
            let Ok(tree) = parse_tree(&xml) else { return };
            let Some(root) = tree.els().next() else { return };
            let raw = root.raw(&xml);
            let start = &raw[..raw.find('>').map(|i| i + 1).unwrap_or(0)];
            let mut body = String::new();
            for e in root.els() {
                let kind = e.attr("w:type").unwrap_or("paragraph");
                if e.name == "w:style" && (kind == "paragraph" || kind == "character" || kind == "table") {
                    let id = e.attr("w:styleId").unwrap_or("");
                    if let Some(st) = by_id.get(id) {
                        written.insert(id.to_string());
                        if alive(st) {
                            body.push_str(&fresh(st));
                        }
                        continue;
                    }
                }
                body.push_str(e.raw(&xml));
            }
            for st in list.iter().filter(|st| alive(st) && !written.contains(s(st, "id"))) {
                body.push_str(&fresh(st));
            }
            (name, format!("{}{start}{body}</{}>", &xml[..root.span.0], root.name))
        }
        None => {
            let body: String = list.iter().filter(|st| alive(st)).map(|st| fresh(st)).collect();
            let name = "word/styles.xml".to_string();
            add_part(pkg, &name, REL_STYLES, "styles.xml", STYLES_TYPE);
            (name, format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n<w:styles xmlns:w=\"{W_NS}\">{body}</w:styles>"))
        }
    };
    pkg.set_part(&name, out.into_bytes());
}

/// A new part related to the main document (relationship and content type).
fn add_part(pkg: &mut Package, name: &str, rel_type: &str, target: &str, content_type: &str) {
    let rels_name = pkg.main_rels();
    let rels = pkg
        .part_str(&rels_name)
        .unwrap_or_else(|| "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"></Relationships>".into());
    if !rels.contains(&format!("Type=\"{rel_type}\"")) {
        let id = if rel_type.ends_with("/numbering") { "rIdScribeNum" } else { "rIdScribeStyles" };
        let r = rels.replace("</Relationships>", &format!("<Relationship Id=\"{id}\" Type=\"{rel_type}\" Target=\"{target}\"/></Relationships>"));
        pkg.set_part(&rels_name, r.into_bytes());
    }
    let types = pkg.part_str("[Content_Types].xml").unwrap_or_default();
    pkg.set_part("[Content_Types].xml", set_override(&types, name, content_type).into_bytes());
}

/* ---------------------------------------------------------------- numbering: reading */

fn level_of(l: &El, src: &str, rd: &Reading) -> Value {
    let ind = l.child("w:pPr").and_then(|p| p.child("w:ind"));
    let indent = ind.and_then(|i| i.attr("w:left").or(i.attr("w:start"))).and_then(int);
    let hanging = ind.and_then(|i| i.attr("w:hanging").and_then(int).or_else(|| i.attr("w:firstLine").and_then(int).map(|f| -f)));
    let _ = src;
    json!({
        "fmt": val(l, "w:numFmt").unwrap_or("decimal"),
        "text": val(l, "w:lvlText").unwrap_or(""),
        "start": val(l, "w:start").and_then(int).unwrap_or(0),
        "jc": val(l, "w:lvlJc").unwrap_or("left"),
        "suff": val(l, "w:suff").unwrap_or("tab"),
        "restart": val(l, "w:lvlRestart").and_then(int),
        "lgl": l.child("w:isLgl").is_some_and(on),
        "pstyle": val(l, "w:pStyle"),
        "indent": indent,
        "hanging": hanging,
        "r": l.child("w:rPr").map(|r| marks_of(r, rd)).unwrap_or_default(),
    })
}

/// List definitions: `abs` (abstract definitions with their levels) and `nums` (list
/// instances pointing at one, with start overrides), keyed by id.
pub(super) fn read_numbering(pkg: &Package, theme: &Theme, _styles: &Value) -> Value {
    let Some((_, xml)) = part_tree(pkg, "/numbering") else { return Value::Null };
    let Ok(tree) = parse_tree(&xml) else { return Value::Null };
    let Some(root) = tree.els().next() else { return Value::Null };
    let rd = Reading { src: &xml, theme: Theme { minor: theme.minor.clone(), major: theme.major.clone() }, rels: HashMap::new(), notes: Default::default(), dir: String::new() };
    let mut abs = Map::new();
    let mut links: Vec<(String, String)> = Vec::new(); // abstract id → list style it follows
    for a in root.els().filter(|e| e.name == "w:abstractNum") {
        let Some(id) = a.attr("w:abstractNumId") else { continue };
        let mut levels = vec![Value::Null; 9];
        for l in a.els().filter(|e| e.name == "w:lvl") {
            if let Some(i) = l.attr("w:ilvl").and_then(int).filter(|i| (0..9).contains(i)) {
                levels[i as usize] = level_of(l, &xml, &rd);
            }
        }
        if let Some(link) = val(a, "w:numStyleLink") {
            links.push((id.to_string(), link.to_string()));
        }
        abs.insert(id.to_string(), json!({"levels": levels, "xml": a.raw(&xml), "style": val(a, "w:styleLink")}));
    }
    let mut nums = Map::new();
    for n in root.els().filter(|e| e.name == "w:num") {
        let Some(id) = n.attr("w:numId") else { continue };
        let Some(a) = val(n, "w:abstractNumId") else { continue };
        let mut starts = Map::new();
        for o in n.els().filter(|e| e.name == "w:lvlOverride") {
            if let (Some(i), Some(v)) = (o.attr("w:ilvl"), o.child("w:startOverride").and_then(|x| x.attr("w:val")).and_then(int)) {
                starts.insert(i.to_string(), json!(v));
            }
        }
        nums.insert(id.to_string(), json!({"abs": a, "starts": starts, "xml": n.raw(&xml)}));
    }
    // A definition that follows a list style (w:numStyleLink) shows the levels of the
    // definition that style points to (w:styleLink).
    for (id, link) in links {
        let target = abs.iter().find(|(_, v)| v["style"].as_str() == Some(link.as_str())).map(|(_, v)| v["levels"].clone());
        if let (Some(levels), Some(a)) = (target, abs.get_mut(&id)) {
            a["levels"] = levels;
        }
    }
    json!({"abs": abs, "nums": nums})
}

/* ---------------------------------------------------------------- numbering: writing */

fn level_xml(i: usize, l: &Value) -> String {
    let mut made: Vec<(String, String)> = Vec::new();
    let num = |k: &str| l.get(k).and_then(Value::as_i64);
    made.push(("w:start".into(), format!("<w:start w:val=\"{}\"/>", num("start").unwrap_or(1))));
    let fmt = if s(l, "fmt").is_empty() { "decimal" } else { s(l, "fmt") };
    made.push(("w:numFmt".into(), format!("<w:numFmt w:val=\"{}\"/>", escape_attr(fmt))));
    if let Some(r) = num("restart") {
        made.push(("w:lvlRestart".into(), format!("<w:lvlRestart w:val=\"{r}\"/>")));
    }
    if l.get("lgl").and_then(Value::as_bool) == Some(true) {
        made.push(("w:isLgl".into(), "<w:isLgl/>".into()));
    }
    let suff = s(l, "suff");
    if suff == "space" || suff == "nothing" {
        made.push(("w:suff".into(), format!("<w:suff w:val=\"{suff}\"/>")));
    }
    made.push(("w:lvlText".into(), format!("<w:lvlText w:val=\"{}\"/>", escape_attr(s(l, "text")))));
    let jc = if s(l, "jc").is_empty() { "left" } else { s(l, "jc") };
    made.push(("w:lvlJc".into(), format!("<w:lvlJc w:val=\"{}\"/>", escape_attr(jc))));
    let mut ind = String::new();
    if let Some(n) = num("indent") {
        ind.push_str(&format!(" w:left=\"{n}\""));
    }
    match num("hanging") {
        Some(h) if h >= 0 => ind.push_str(&format!(" w:hanging=\"{h}\"")),
        Some(h) => ind.push_str(&format!(" w:firstLine=\"{}\"", -h)),
        None => {}
    }
    if !ind.is_empty() {
        made.push(("w:pPr".into(), format!("<w:pPr><w:ind{ind}/></w:pPr>")));
    }
    let marks: Vec<Value> = l.get("r").and_then(Value::as_array).cloned().unwrap_or_default();
    let rpr = rpr_of(&marks);
    if !rpr.is_empty() {
        made.push(("w:rPr".into(), rpr));
    }
    format!("<w:lvl w:ilvl=\"{i}\">{}</w:lvl>", ordered(LVL_ORDER, made, ""))
}

fn abstract_xml(id: &str, a: &Value) -> String {
    let levels: String = a.get("levels").and_then(Value::as_array).into_iter().flatten().enumerate().filter(|(_, l)| l.is_object()).map(|(i, l)| level_xml(i, l)).collect();
    format!("<w:abstractNum w:abstractNumId=\"{}\"><w:multiLevelType w:val=\"hybridMultilevel\"/>{levels}</w:abstractNum>", escape_attr(id))
}

fn num_xml(id: &str, n: &Value) -> String {
    let overrides: String = n
        .get("starts")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(lvl, v)| Some(format!("<w:lvlOverride w:ilvl=\"{}\"><w:startOverride w:val=\"{}\"/></w:lvlOverride>", escape_attr(lvl), v.as_i64()?)))
        .collect();
    format!("<w:num w:numId=\"{}\"><w:abstractNumId w:val=\"{}\"/>{overrides}</w:num>", escape_attr(id), escape_attr(s(n, "abs")))
}

/// Writes list definitions the editor added (new lists, restarted numbering); the others are
/// copied as they were. Abstract definitions come before the list instances, as the schema
/// requires.
pub(super) fn write_numbering(pkg: &mut Package, numbering: Option<&Value>) {
    let Some(n) = numbering.filter(|v| v.is_object()) else { return };
    let empty = Map::new();
    let abs = n.get("abs").and_then(Value::as_object).unwrap_or(&empty);
    let nums = n.get("nums").and_then(Value::as_object).unwrap_or(&empty);
    let changed = abs.values().chain(nums.values()).any(|v| v.get("xml").and_then(Value::as_str).is_none());
    if !changed {
        return;
    }
    let keep = |v: &Value| v.get("xml").and_then(Value::as_str).map(String::from);
    let abs_out: String = abs.iter().map(|(id, a)| keep(a).unwrap_or_else(|| abstract_xml(id, a))).collect();
    let nums_out: String = nums.iter().map(|(id, x)| keep(x).unwrap_or_else(|| num_xml(id, x))).collect();
    let (name, out) = match part_tree(pkg, "/numbering") {
        Some((name, xml)) => {
            let Ok(tree) = parse_tree(&xml) else { return };
            let Some(root) = tree.els().next() else { return };
            let raw = root.raw(&xml);
            let start = &raw[..raw.find('>').map(|i| i + 1).unwrap_or(0)];
            let (mut head, mut old_abs, mut old_nums, mut tail) = (String::new(), String::new(), String::new(), String::new());
            for e in root.els() {
                match e.name.as_str() {
                    "w:numPicBullet" => head.push_str(e.raw(&xml)),
                    // Definitions the editor does not know of are kept too
                    "w:abstractNum" if !abs.contains_key(e.attr("w:abstractNumId").unwrap_or("")) => old_abs.push_str(e.raw(&xml)),
                    "w:num" if !nums.contains_key(e.attr("w:numId").unwrap_or("")) => old_nums.push_str(e.raw(&xml)),
                    "w:abstractNum" | "w:num" => {}
                    _ => tail.push_str(e.raw(&xml)),
                }
            }
            (name, format!("{}{start}{head}{old_abs}{abs_out}{old_nums}{nums_out}{tail}</{}>", &xml[..root.span.0], root.name))
        }
        None => {
            let name = "word/numbering.xml".to_string();
            add_part(pkg, &name, REL_NUMBERING, "numbering.xml", NUMBERING_TYPE);
            (name, format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n<w:numbering xmlns:w=\"{W_NS}\">{abs_out}{nums_out}</w:numbering>"))
        }
    };
    pkg.set_part(&name, out.into_bytes());
}

#[cfg(test)]
mod tests {
    use super::super::docx::{build, read_package, WriteInfo};
    use super::*;

    const STYLES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:docDefaults><w:rPrDefault><w:rPr><w:sz w:val="22"/></w:rPr></w:rPrDefault></w:docDefaults><w:latentStyles w:count="1"><w:lsdException w:name="heading 2" w:uiPriority="9"/></w:latentStyles><w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/><w:pPr><w:spacing w:after="120"/></w:pPr></w:style><w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:uiPriority w:val="9"/><w:qFormat/><w:rsid w:val="00AB12"/><w:pPr><w:keepNext/><w:outlineLvl w:val="0"/></w:pPr><w:rPr><w:b/><w:sz w:val="32"/><w:lang w:val="it-IT"/></w:rPr></w:style><w:style w:type="character" w:styleId="Strong"><w:name w:val="Strong"/><w:rPr><w:b/></w:rPr></w:style><w:style w:type="table" w:styleId="TableGrid"><w:name w:val="Table Grid"/></w:style></w:styles>"#;
    const NUMBERING: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:numbering xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:abstractNum w:abstractNumId="0"><w:multiLevelType w:val="hybridMultilevel"/><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="%1."/><w:lvlJc w:val="left"/><w:pPr><w:ind w:left="720" w:hanging="360"/></w:pPr></w:lvl><w:lvl w:ilvl="1"><w:start w:val="1"/><w:numFmt w:val="bullet"/><w:lvlText w:val=""/><w:lvlJc w:val="left"/><w:pPr><w:ind w:left="1440" w:hanging="360"/></w:pPr><w:rPr><w:rFonts w:ascii="Symbol" w:hAnsi="Symbol" w:hint="default"/></w:rPr></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num><w:num w:numId="2"><w:abstractNumId w:val="0"/><w:lvlOverride w:ilvl="0"><w:startOverride w:val="5"/></w:lvlOverride></w:num></w:numbering>"#;

    fn package(body: &str) -> Package {
        let mut p = Package::blank();
        p.set_part("word/document.xml", format!("<?xml version=\"1.0\"?><w:document xmlns:w=\"{W_NS}\"><w:body>{body}</w:body></w:document>").into_bytes());
        p.set_part("word/styles.xml", STYLES.as_bytes().to_vec());
        p.set_part("word/numbering.xml", NUMBERING.as_bytes().to_vec());
        let rels = p.part_str("word/_rels/document.xml.rels").unwrap().replace("</Relationships>", &format!("<Relationship Id=\"rId9\" Type=\"{REL_NUMBERING}\" Target=\"numbering.xml\"/></Relationships>"));
        p.set_part("word/_rels/document.xml.rels", rels.into_bytes());
        p
    }
    fn info() -> WriteInfo<'static> {
        WriteInfo { author: "T", macro_enabled: false, template: false }
    }

    #[test]
    fn reads_styles_lists_and_their_use() {
        let l = read_package(package(r#"<w:p><w:pPr><w:pStyle w:val="Heading1"/><w:numPr><w:ilvl w:val="1"/><w:numId w:val="2"/></w:numPr></w:pPr><w:r><w:rPr><w:rStyle w:val="Strong"/><w:b w:val="0"/></w:rPr><w:t>x</w:t></w:r></w:p>"#)).unwrap();
        let p = &l.doc["content"][0];
        assert_eq!(p["attrs"]["style"], "Heading1");
        assert_eq!(p["attrs"]["num"], json!({"id": 2, "lvl": 1}));
        assert_eq!(p["attrs"]["ppr"], Value::Null);
        assert_eq!(p["content"][0]["marks"], json!([{"type": "cstyle", "attrs": {"id": "Strong"}}, {"type": "bold", "attrs": {"off": true}}]));
        let styles = l.doc["attrs"]["styles"].as_array().unwrap();
        assert_eq!(styles.len(), 4, "the table style is read too");
        assert_eq!(styles[3]["type"], "table");
        let h = &styles[1];
        assert_eq!((h["id"].clone(), h["name"].clone(), h["basedOn"].clone(), h["next"].clone()), (json!("Heading1"), json!("heading 1"), json!("Normal"), json!("Normal")));
        assert_eq!((h["primary"].clone(), h["priority"].clone()), (json!(true), json!(9)));
        assert_eq!(h["p"], json!({"keepNext": true, "outline": 0}));
        assert_eq!(h["r"][0], json!({"type": "bold"}));
        assert_eq!(h["extra"], "<w:rsid w:val=\"00AB12\"/>");
        assert_eq!(styles[0]["p"]["after"], 120);
        assert_eq!(styles[0]["default"], true);
        let n = &l.doc["attrs"]["numbering"];
        assert_eq!(n["nums"]["2"]["starts"]["0"], 5);
        assert_eq!(n["abs"]["0"]["levels"][0]["text"], "%1.");
        assert_eq!(n["abs"]["0"]["levels"][1]["fmt"], "bullet");
        assert_eq!(n["abs"]["0"]["levels"][1]["indent"], 1440);
        // Unchanged: both parts are written back byte for byte
        let out = build(&l.doc, &l.package, &info());
        assert_eq!(out.part_str("word/styles.xml").unwrap(), STYLES);
        assert_eq!(out.part_str("word/numbering.xml").unwrap(), NUMBERING);
        let main = out.part_str("word/document.xml").unwrap();
        assert!(main.contains(r#"<w:pPr><w:pStyle w:val="Heading1"/><w:numPr><w:ilvl w:val="1"/><w:numId w:val="2"/></w:numPr></w:pPr><w:r><w:rPr><w:rStyle w:val="Strong"/><w:b w:val="0"/></w:rPr>"#), "{main}");
    }

    #[test]
    fn writes_changed_new_and_deleted_styles() {
        let l = read_package(package("<w:p/>")).unwrap();
        let mut doc = l.doc.clone();
        let styles = doc["attrs"]["styles"].as_array_mut().unwrap();
        // Heading 1 changed: bigger, italic, kept rsid and language
        styles[1]["xml"] = Value::Null;
        styles[1]["r"] = json!([{"type": "italic"}, {"type": "size", "attrs": {"pt": 20}}, {"type": "rpr", "attrs": {"xml": "<w:lang w:val=\"it-IT\"/>"}}]);
        styles[2]["deleted"] = json!(true);
        styles.push(json!({"id": "Citazione", "type": "paragraph", "name": "Citazione mia", "basedOn": "Normal", "custom": true, "primary": true, "p": {"indent": 720, "align": "center"}, "r": [{"type": "color", "attrs": {"hex": "404040"}}]}));
        let out = build(&doc, &l.package, &info());
        let x = out.part_str("word/styles.xml").unwrap();
        assert!(x.contains(r#"<w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:uiPriority w:val="9"/><w:qFormat/><w:rsid w:val="00AB12"/><w:pPr><w:keepNext/><w:outlineLvl w:val="0"/></w:pPr><w:rPr><w:i/><w:sz w:val="40"/><w:lang w:val="it-IT"/></w:rPr></w:style>"#), "{x}");
        assert!(!x.contains("Strong"), "deleted");
        assert!(x.contains(r#"<w:style w:type="table" w:styleId="TableGrid">"#), "other kinds kept");
        assert!(x.contains(r#"<w:latentStyles w:count="1">"#) && x.contains("<w:docDefaults>"));
        assert!(x.contains(r#"<w:style w:type="paragraph" w:customStyle="1" w:styleId="Citazione"><w:name w:val="Citazione mia"/><w:basedOn w:val="Normal"/><w:qFormat/><w:pPr><w:ind w:left="720"/><w:jc w:val="center"/></w:pPr><w:rPr><w:color w:val="404040"/></w:rPr></w:style></w:styles>"#), "{x}");
        // And it reads back the same
        let back = read_package(out).unwrap();
        let st = back.doc["attrs"]["styles"].as_array().unwrap();
        assert_eq!(st.iter().map(|s| s["id"].as_str().unwrap()).collect::<Vec<_>>(), ["Normal", "Heading1", "TableGrid", "Citazione"]);
        assert_eq!(st[3]["p"], json!({"indent": 720, "align": "center"}));
    }

    #[test]
    fn writes_new_lists_and_restarts() {
        let l = read_package(package("<w:p/>")).unwrap();
        let mut doc = l.doc.clone();
        let n = &mut doc["attrs"]["numbering"];
        n["abs"]["7"] = json!({"levels": [{"fmt": "upperRoman", "text": "%1)", "start": 1, "jc": "left", "suff": "space", "indent": 720, "hanging": 360, "r": [{"type": "bold"}]}]});
        n["nums"]["8"] = json!({"abs": "7", "starts": {}});
        n["nums"]["9"] = json!({"abs": "0", "starts": {"0": 1}});
        doc["content"][0]["attrs"]["num"] = json!({"id": 8, "lvl": 0});
        let out = build(&doc, &l.package, &info());
        let x = out.part_str("word/numbering.xml").unwrap();
        let abs_end = x.rfind("</w:abstractNum>").unwrap();
        let first_num = x.find("<w:num ").unwrap();
        assert!(abs_end < first_num, "definitions before instances: {x}");
        assert!(x.contains(r#"<w:abstractNum w:abstractNumId="7"><w:multiLevelType w:val="hybridMultilevel"/><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="upperRoman"/><w:suff w:val="space"/><w:lvlText w:val="%1)"/><w:lvlJc w:val="left"/><w:pPr><w:ind w:left="720" w:hanging="360"/></w:pPr><w:rPr><w:b/></w:rPr></w:lvl></w:abstractNum>"#), "{x}");
        assert!(x.contains(r#"<w:num w:numId="9"><w:abstractNumId w:val="0"/><w:lvlOverride w:ilvl="0"><w:startOverride w:val="1"/></w:lvlOverride></w:num>"#), "{x}");
        assert!(x.contains(r#"<w:num w:numId="2"><w:abstractNumId w:val="0"/><w:lvlOverride w:ilvl="0"><w:startOverride w:val="5"/></w:lvlOverride></w:num>"#), "old kept");
        let back = read_package(out).unwrap();
        assert_eq!(back.doc["content"][0]["attrs"]["num"], json!({"id": 8, "lvl": 0}));
        assert_eq!(back.doc["attrs"]["numbering"]["abs"]["7"]["levels"][0]["fmt"], "upperRoman");
    }

    #[test]
    fn a_new_document_gets_a_numbering_part() {
        let mut doc = super::super::docx::text_doc("uno");
        doc["attrs"]["numbering"] = json!({"abs": {"1": {"levels": [{"fmt": "bullet", "text": "•", "start": 1, "indent": 720, "hanging": 360}]}}, "nums": {"1": {"abs": "1", "starts": {}}}});
        doc["content"][0]["attrs"] = json!({"num": {"id": 1, "lvl": 0}});
        let out = build(&doc, &Package::blank(), &info());
        assert!(out.part_str("word/numbering.xml").unwrap().contains("<w:lvlText w:val=\"•\"/>"));
        assert!(out.part_str("word/_rels/document.xml.rels").unwrap().contains("Target=\"numbering.xml\""));
        assert!(out.part_str("[Content_Types].xml").unwrap().contains("/word/numbering.xml"));
        let back = read_package(out).unwrap();
        assert_eq!(back.doc["attrs"]["numbering"]["nums"]["1"]["abs"], "1");
    }
}
