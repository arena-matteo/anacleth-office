//! Tables of contents (stage 7h, PAG-REF-002). A TOC is a field whose result is several
//! paragraphs: it begins in one paragraph and ends in a later one, often inside a content
//! control (`w:sdt` with the gallery "Table of Contents") that also holds a title paragraph.
//!
//! In the editor the TOC's paragraphs stay ordinary paragraphs (so they flow across pages
//! like any text) with a `toc` attribute: {id, instr, sdt, title}. `instr` is the field
//! instruction, `sdt` the content control's properties as XML (null without one), `title`
//! marks paragraphs inside the control before the field (the "Contents" heading). The
//! entries keep their own fields (PAGEREF) and links, read as in any paragraph.

use super::docx::{El, s};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(1);

fn new_id() -> String {
    format!("toc{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

/// A block content control holding a table of contents.
pub(super) fn is_toc_sdt(b: &El) -> bool {
    b.child("w:sdtPr")
        .and_then(|p| p.find("w:docPartGallery"))
        .and_then(|g| g.attr("w:val"))
        .is_some_and(|v| v.starts_with("Table of Contents"))
}

/// The control's own parts (everything but its content), as XML.
pub(super) fn sdt_props(b: &El, src: &str) -> String {
    b.els().filter(|k| k.name != "w:sdtContent").map(|k| k.raw(src)).collect()
}

#[derive(PartialEq)]
enum Code {
    Begin,
    Separate,
    End,
    Instr(String),
}

fn code(n: &Value) -> Option<Code> {
    if s(n, "type") != "opaque" || s(&n["attrs"], "kind") != "field-code" {
        return None;
    }
    let xml = s(&n["attrs"], "xml");
    if xml.contains("fldCharType=\"begin\"") {
        Some(Code::Begin)
    } else if xml.contains("fldCharType=\"separate\"") {
        Some(Code::Separate)
    } else if xml.contains("fldCharType=\"end\"") {
        Some(Code::End)
    } else if xml.contains("instrText") {
        let tree = super::docx::parse_tree(xml).ok()?;
        let it = tree.find("w:instrText")?;
        Some(Code::Instr(it.kids.iter().filter_map(|k| if let super::docx::Node::Text(t) = k { Some(t.as_str()) } else { None }).collect()))
    } else {
        None
    }
}

fn content_of(p: &Value) -> &[Value] {
    p.get("content").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

/// Finds TOC fields in `blocks` and marks their paragraphs; the field's own codes are taken
/// out (they are written again around the paragraphs). `sdt`: the blocks are a TOC content
/// control's (its paragraphs all belong to the table, the ones before the field as titles).
pub(super) fn group_toc(blocks: &mut [Value], sdt: Option<String>) {
    // A control whose field was already found (reading its content found a bare TOC field):
    // all its paragraphs join that table, the ones before it as titles
    if let Some(props) = &sdt {
        if let Some(first) = blocks.iter().position(|b| b.pointer("/attrs/toc/id").is_some_and(Value::is_string)) {
            let id = blocks[first]["attrs"]["toc"]["id"].clone();
            let instr = blocks[first]["attrs"]["toc"]["instr"].clone();
            for (x, b) in blocks.iter_mut().enumerate() {
                if s(b, "type") == "paragraph" {
                    b["attrs"]["toc"] = json!({"id": id, "instr": instr, "sdt": props, "title": x < first});
                }
            }
            return;
        }
    }
    let mut found = false;
    let mut i = 0;
    while i < blocks.len() {
        if s(&blocks[i], "type") != "paragraph" || blocks[i].pointer("/attrs/toc").is_some_and(|t| !t.is_null()) {
            i += 1;
            continue;
        }
        // A begin whose instruction is TOC
        let c = content_of(&blocks[i]);
        let mut start = None;
        for (k, n) in c.iter().enumerate() {
            if code(n) == Some(Code::Begin) {
                let instr: String = c[k + 1..].iter().map_while(|x| match code(x) {
                    Some(Code::Instr(t)) => Some(t),
                    _ => None,
                }).collect();
                if instr.trim_start().to_ascii_uppercase().starts_with("TOC") {
                    start = Some((k, instr));
                    break;
                }
            }
        }
        let Some((k0, instr)) = start else {
            i += 1;
            continue;
        };
        // Its end: where the nesting comes back to zero
        let mut depth = 0i32;
        let mut end = None;
        'outer: for (j, b) in blocks.iter().enumerate().skip(i) {
            let from = if j == i { k0 } else { 0 };
            for (k, n) in content_of(b).iter().enumerate().skip(from) {
                match code(n) {
                    Some(Code::Begin) => depth += 1,
                    Some(Code::End) => {
                        depth -= 1;
                        if depth == 0 {
                            end = Some((j, k));
                            break 'outer;
                        }
                    }
                    _ => {}
                }
            }
        }
        let Some((j, kend)) = end else {
            i += 1;
            continue;
        };
        // The codes come out: begin, instructions and separate; the end
        if let Some(c) = blocks[j].get_mut("content").and_then(Value::as_array_mut) {
            c.remove(kend);
        }
        if let Some(c) = blocks[i].get_mut("content").and_then(Value::as_array_mut) {
            let k = k0;
            let mut n = 0;
            while k + n < c.len() {
                let x = code(&c[k + n]);
                n += 1;
                if x == Some(Code::Separate) {
                    break;
                }
            }
            c.drain(k..k + n);
        }
        let id = new_id();
        let first = if sdt.is_some() { 0 } else { i };
        let last = if sdt.is_some() { blocks.len() - 1 } else { j };
        for (x, b) in blocks.iter_mut().enumerate().take(last + 1).skip(first) {
            if s(b, "type") != "paragraph" {
                continue;
            }
            b["attrs"]["toc"] = json!({"id": id, "instr": instr.trim(), "sdt": sdt, "title": x < i});
        }
        found = true;
        i = j + 1;
        if sdt.is_some() {
            break;
        }
    }
    // A table of contents control without a TOC field: its paragraphs still belong together
    if !found {
        if let Some(sdt) = sdt {
            let id = new_id();
            for b in blocks.iter_mut().filter(|b| s(b, "type") == "paragraph") {
                b["attrs"]["toc"] = json!({"id": id, "instr": null, "sdt": sdt, "title": false});
            }
        }
    }
}

/// The paragraphs of one table of contents (XML of each), with the field around them and
/// the content control when there was one.
pub(super) fn toc_xml(paragraphs: &[(Value, String)]) -> String {
    let Some((first, _)) = paragraphs.first() else { return String::new() };
    let toc = &first["attrs"]["toc"];
    let instr = toc.get("instr").and_then(Value::as_str).filter(|x| !x.trim().is_empty());
    let mut xml: Vec<String> = paragraphs.iter().map(|(_, x)| x.clone()).collect();
    if let Some(instr) = instr {
        let start = paragraphs.iter().position(|(p, _)| !p["attrs"]["toc"]["title"].as_bool().unwrap_or(false)).unwrap_or(0);
        let begin = format!(
            "<w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText xml:space=\"preserve\"> {} </w:instrText></w:r><w:r><w:fldChar w:fldCharType=\"separate\"/></w:r>",
            super::docx::escape_attr(instr.trim())
        );
        let p = &mut xml[start];
        let at = p.find("</w:pPr>").map(|i| i + "</w:pPr>".len()).or_else(|| p.find('>').map(|i| i + 1)).unwrap_or(0);
        p.insert_str(at, &begin);
        let last = xml.len() - 1;
        let p = &mut xml[last];
        let at = p.rfind("</w:p>").unwrap_or(p.len());
        p.insert_str(at, "<w:r><w:fldChar w:fldCharType=\"end\"/></w:r>");
    }
    let body: String = xml.concat();
    match toc.get("sdt").and_then(Value::as_str).filter(|x| !x.is_empty()) {
        Some(props) => format!("<w:sdt>{props}<w:sdtContent>{body}</w:sdtContent></w:sdt>"),
        None => body,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fc(x: &str) -> Value {
        json!({"type": "opaque", "attrs": {"kind": "field-code", "xml": x}})
    }

    #[test]
    fn a_toc_field_over_paragraphs_is_grouped_and_written_back() {
        let begin = fc("<w:r><w:fldChar w:fldCharType=\"begin\"/></w:r>");
        let instr = fc("<w:r><w:instrText xml:space=\"preserve\"> TOC \\o \"1-3\" \\h </w:instrText></w:r>");
        let sep = fc("<w:r><w:fldChar w:fldCharType=\"separate\"/></w:r>");
        let end = fc("<w:r><w:fldChar w:fldCharType=\"end\"/></w:r>");
        let text = |t: &str| json!({"type": "text", "text": t});
        let mut blocks = vec![
            json!({"type": "paragraph", "attrs": {}, "content": [text("prima")]}),
            json!({"type": "paragraph", "attrs": {"style": "TOC1"}, "content": [begin, instr, sep, text("Uno\t1")]}),
            json!({"type": "paragraph", "attrs": {"style": "TOC1"}, "content": [text("Due\t2")]}),
            json!({"type": "paragraph", "attrs": {}, "content": [end]}),
            json!({"type": "paragraph", "attrs": {}, "content": [text("dopo")]}),
        ];
        group_toc(&mut blocks, None);
        assert!(blocks[0]["attrs"]["toc"].is_null());
        assert_eq!(blocks[1]["attrs"]["toc"]["instr"], "TOC \\o \"1-3\" \\h");
        assert_eq!(blocks[1]["content"].as_array().unwrap().len(), 1, "codes taken out");
        assert_eq!(blocks[3]["attrs"]["toc"]["id"], blocks[1]["attrs"]["toc"]["id"]);
        assert!(blocks[3]["content"].as_array().unwrap().is_empty());
        assert!(blocks[4]["attrs"]["toc"].is_null());
        let group: Vec<(Value, String)> = blocks[1..4].iter().map(|b| (b.clone(), "<w:p><w:pPr><w:pStyle w:val=\"TOC1\"/></w:pPr><w:r><w:t>x</w:t></w:r></w:p>".to_string())).collect();
        let x = toc_xml(&group);
        assert!(x.starts_with("<w:p><w:pPr><w:pStyle w:val=\"TOC1\"/></w:pPr><w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText xml:space=\"preserve\"> TOC \\o &quot;1-3&quot; \\h </w:instrText>"), "{x}");
        assert!(x.ends_with("<w:r><w:fldChar w:fldCharType=\"end\"/></w:r></w:p>"), "{x}");
    }

    #[test]
    fn a_toc_control_keeps_its_title_and_properties() {
        let begin = fc("<w:r><w:fldChar w:fldCharType=\"begin\"/></w:r>");
        let instr = fc("<w:r><w:instrText> TOC \\o </w:instrText></w:r>");
        let sep = fc("<w:r><w:fldChar w:fldCharType=\"separate\"/></w:r>");
        let end = fc("<w:r><w:fldChar w:fldCharType=\"end\"/></w:r>");
        let mut blocks = vec![
            json!({"type": "paragraph", "attrs": {"style": "TOCHeading"}, "content": [{"type": "text", "text": "Sommario"}]}),
            json!({"type": "paragraph", "attrs": {}, "content": [begin, instr, sep, {"type": "text", "text": "A"}, end]}),
        ];
        let props = "<w:sdtPr><w:docPartObj><w:docPartGallery w:val=\"Table of Contents\"/></w:docPartObj></w:sdtPr>".to_string();
        // As read: the content's own pass first (bare field), then the control
        group_toc(&mut blocks, None);
        group_toc(&mut blocks, Some(props.clone()));
        assert_eq!(blocks[1]["attrs"]["toc"]["instr"], "TOC \\o");
        assert_eq!(blocks[0]["attrs"]["toc"]["title"], true);
        assert_eq!(blocks[1]["attrs"]["toc"]["title"], false);
        let group: Vec<(Value, String)> = blocks.iter().map(|b| (b.clone(), "<w:p></w:p>".to_string())).collect();
        let x = toc_xml(&group);
        assert!(x.starts_with(&format!("<w:sdt>{props}<w:sdtContent><w:p></w:p><w:p><w:r><w:fldChar w:fldCharType=\"begin\"/>")), "{x}");
        assert!(x.ends_with("</w:sdtContent></w:sdt>"), "{x}");
    }
}
