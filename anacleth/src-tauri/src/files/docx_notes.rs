//! Footnotes and endnotes (stage 7h, PAG-REF-004). The notes live in word/footnotes.xml and
//! word/endnotes.xml; the text holds references (`w:footnoteReference w:id`), and a note's
//! own text starts with its mark (`w:footnoteRef`).
//!
//! In the editor: doc attribute `notes` = {foot: {id: {content}}, end: {…}, sep: {foot, end}
//! (the separator notes as XML), pr: {foot: {fmt, start, restart}, end: {…}}, changed,
//! prChanged}; nodes `note_ref` {kind, id, custom} and `note_mark` {kind}. Notes are written
//! back only when changed, and then only those the text refers to.

use super::docx::{El, Notes, Package, Reading, escape_attr, parse_tree, resolve, s, set_override, theme_of};
use super::docx_sections::{rels_name_of, rels_of};
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;

pub(super) struct Kind {
    pub key: &'static str,
    part: &'static str,
    el: &'static str,
    root: &'static str,
    rel: &'static str,
    ct: &'static str,
    pr: &'static str,
}

pub(super) const KINDS: [Kind; 2] = [
    Kind { key: "foot", part: "footnotes", el: "w:footnote", root: "w:footnotes", rel: "http://schemas.openxmlformats.org/officeDocument/2006/relationships/footnotes", ct: "application/vnd.openxmlformats-officedocument.wordprocessingml.footnotes+xml", pr: "w:footnotePr" },
    Kind { key: "end", part: "endnotes", el: "w:endnote", root: "w:endnotes", rel: "http://schemas.openxmlformats.org/officeDocument/2006/relationships/endnotes", ct: "application/vnd.openxmlformats-officedocument.wordprocessingml.endnotes+xml", pr: "w:endnotePr" },
];

fn part_of(pkg: &Package, k: &Kind) -> Option<String> {
    let dir = pkg.main.rsplit_once('/').map(|(d, _)| d).unwrap_or("").to_string();
    rels_of(pkg, &pkg.main_rels()).into_values().find(|(_, ty)| ty == k.rel).map(|(t, _)| resolve(&dir, &t))
}

/// Number format, start and restart of the notes (w:settings).
fn props(pkg: &Package, k: &Kind) -> Value {
    let mut out = json!({"fmt": null, "start": null, "restart": null});
    let Some(name) = pkg.related("/settings") else { return out };
    let Some(xml) = pkg.part_str(&name) else { return out };
    let Ok(tree) = parse_tree(&xml) else { return out };
    if let Some(pr) = tree.find(k.pr) {
        out["fmt"] = json!(pr.child("w:numFmt").and_then(|e| e.attr("w:val")));
        out["start"] = json!(pr.child("w:numStart").and_then(|e| e.attr("w:val")).and_then(|v| v.parse::<i64>().ok()));
        out["restart"] = json!(pr.child("w:numRestart").and_then(|e| e.attr("w:val")));
    }
    out
}

/// The notes of the package (see the module comment).
pub(super) fn read_notes(pkg: &Package, notes: &mut Notes, read_blocks: impl Fn(&El, &mut Reading) -> Vec<Value>) -> Value {
    let mut out = json!({"foot": {}, "end": {}, "sep": {"foot": null, "end": null}, "pr": {}, "changed": false, "prChanged": false});
    for k in &KINDS {
        out["pr"][k.key] = props(pkg, k);
        let Some(part) = part_of(pkg, k) else { continue };
        let Some(src) = pkg.part_str(&part) else { continue };
        let Ok(tree) = parse_tree(&src) else {
            log::warn!("{part}: unreadable notes");
            continue;
        };
        let Some(root) = tree.els().find(|e| e.name == k.root) else { continue };
        let rels = rels_of(pkg, &rels_name_of(&part)).into_iter().map(|(id, (t, _))| (id, t)).collect();
        let dir = part.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default();
        let mut rd = Reading { src: &src, theme: theme_of(pkg), rels, notes: Notes::default(), dir };
        let mut sep = String::new();
        let mut map = Map::new();
        for n in root.els().filter(|e| e.name == k.el) {
            match n.attr("w:type") {
                Some(t) if t != "normal" => sep.push_str(n.raw(&src)),
                _ => {
                    let Some(id) = n.attr("w:id") else { continue };
                    map.insert(id.to_string(), json!({"content": read_blocks(n, &mut rd)}));
                }
            }
        }
        for (kind, c) in rd.notes.preserved {
            *notes.preserved.entry(kind).or_default() += c;
        }
        out[k.key] = Value::Object(map);
        out["sep"][k.key] = json!(sep);
    }
    out
}

/// Before writing changed notes: their ids become 1, 2, 3… in the order of the references,
/// as Word saves them (LibreOffice pairs notes and references by that order).
pub fn renumber(doc: &mut Value) {
    if !doc.pointer("/attrs/notes/changed").and_then(Value::as_bool).unwrap_or(false) {
        return;
    }
    let mut maps: [Vec<(String, String)>; 2] = [Vec::new(), Vec::new()];
    fn walk(v: &mut Value, maps: &mut [Vec<(String, String)>; 2]) {
        match v {
            Value::Object(m) => {
                if m.get("type").and_then(Value::as_str) == Some("note_ref") {
                    if let Some(a) = m.get_mut("attrs") {
                        let i = if s(a, "kind") == "end" { 1 } else { 0 };
                        let old = a.get("id").map(|x| x.as_str().map(str::to_string).unwrap_or_else(|| x.to_string())).unwrap_or_default();
                        let new = match maps[i].iter().find(|(o, _)| *o == old) {
                            Some((_, n)) => n.clone(),
                            None => {
                                let n = (maps[i].len() + 1).to_string();
                                maps[i].push((old, n.clone()));
                                n
                            }
                        };
                        a["id"] = json!(new);
                    }
                    return;
                }
                for (k, x) in m.iter_mut() {
                    if k != "notes" && k != "hf" {
                        walk(x, maps);
                    }
                }
            }
            Value::Array(a) => a.iter_mut().for_each(|x| walk(x, maps)),
            _ => {}
        }
    }
    if let Some(c) = doc.get_mut("content") {
        walk(c, &mut maps);
    }
    for (i, k) in KINDS.iter().enumerate() {
        let Some(old) = doc.pointer(&format!("/attrs/notes/{}", k.key)).and_then(Value::as_object).cloned() else { continue };
        let mut next = Map::new();
        for (o, n) in &maps[i] {
            if let Some(note) = old.get(o) {
                next.insert(n.clone(), note.clone());
            }
        }
        doc["attrs"]["notes"][k.key] = Value::Object(next);
    }
}

/// Note ids the text refers to, by kind.
fn used(doc: &Value) -> [BTreeSet<i64>; 2] {
    let mut sets = [BTreeSet::new(), BTreeSet::new()];
    fn walk(v: &Value, sets: &mut [BTreeSet<i64>; 2]) {
        match v {
            Value::Object(m) => {
                if m.get("type").and_then(Value::as_str) == Some("note_ref") {
                    let a = &m["attrs"];
                    let i = if s(a, "kind") == "end" { 1 } else { 0 };
                    if let Some(id) = a.get("id").and_then(|x| x.as_str().and_then(|t| t.parse().ok()).or_else(|| x.as_i64())) {
                        sets[i].insert(id);
                    }
                }
                for (k, x) in m {
                    if k != "notes" {
                        walk(x, sets);
                    }
                }
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, sets)),
            _ => {}
        }
    }
    walk(doc, &mut sets);
    sets
}

fn default_sep(k: &Kind) -> String {
    let p = |inner: &str, ty: &str, id: i64| format!("<{el} w:type=\"{ty}\" w:id=\"{id}\"><w:p><w:pPr><w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr><w:r>{inner}</w:r></w:p></{el}>", el = k.el);
    format!("{}{}", p("<w:separator/>", "separator", -1), p("<w:continuationSeparator/>", "continuationSeparator", 0))
}

/// Settings for new notes parts: the separators (Word expects them) and the numbering.
fn set_props(pkg: &mut Package, k: &Kind, pr: &Value, add_seps: bool) {
    let Some(name) = pkg.related("/settings") else { return };
    let Some(xml) = pkg.part_str(&name) else { return };
    let tag = k.pr;
    let (old_inner, a, b) = match xml.find(&format!("<{tag}")) {
        Some(a) => {
            let open_end = xml[a..].find('>').map(|e| a + e + 1).unwrap_or(xml.len());
            if xml[..open_end].ends_with("/>") {
                (String::new(), a, open_end)
            } else {
                let close = format!("</{tag}>");
                let c = xml[open_end..].find(&close).map(|e| open_end + e).unwrap_or(open_end);
                (xml[open_end..c].to_string(), a, c + close.len())
            }
        }
        None => (String::new(), usize::MAX, usize::MAX),
    };
    // Kept: the separator references; written: format, start, restart
    let el_name = k.el;
    let mut seps: String = parse_tree(&format!("<x>{old_inner}</x>"))
        .ok()
        .map(|t| t.els().flat_map(|x| x.els()).filter(|e| e.name == el_name).map(|e| format!("<{el_name} w:id=\"{}\"/>", e.attr("w:id").unwrap_or("0"))).collect())
        .unwrap_or_default();
    if seps.is_empty() && add_seps {
        seps = format!("<{el_name} w:id=\"-1\"/><{el_name} w:id=\"0\"/>");
    }
    let mut inner = String::new();
    if let Some(f) = pr.get("fmt").and_then(Value::as_str) {
        inner.push_str(&format!("<w:numFmt w:val=\"{}\"/>", escape_attr(f)));
    }
    if let Some(n) = pr.get("start").and_then(Value::as_i64) {
        inner.push_str(&format!("<w:numStart w:val=\"{n}\"/>"));
    }
    if let Some(r) = pr.get("restart").and_then(Value::as_str) {
        inner.push_str(&format!("<w:numRestart w:val=\"{}\"/>", escape_attr(r)));
    }
    inner.push_str(&seps);
    let el = if inner.is_empty() { String::new() } else { format!("<{tag}>{inner}</{tag}>") };
    let out = if a != usize::MAX {
        format!("{}{el}{}", &xml[..a], &xml[b..])
    } else {
        // Its place in w:settings: before the endnote properties / compatibility settings
        let before = if k.key == "foot" { xml.find("<w:endnotePr").or_else(|| xml.find("<w:compat")) } else { xml.find("<w:compat") };
        match before.or_else(|| xml.find("</w:settings>")) {
            Some(i) => format!("{}{el}{}", &xml[..i], &xml[i..]),
            None => return,
        }
    };
    pkg.set_part(&name, out.into_bytes());
}

/// Writes the notes parts when the notes changed. `blocks_xml(blocks, id prefix, rels of the
/// part, folder)` gives the XML of the content and the new relationships.
pub(super) fn write_notes(pkg: &mut Package, original: &Package, doc: &Value, root_tag: &str, blocks_xml: impl Fn(&[Value], &str, &str, &str) -> (String, String)) {
    let Some(notes) = doc.pointer("/attrs/notes").filter(|n| n.is_object()) else { return };
    let changed = notes.get("changed").and_then(Value::as_bool).unwrap_or(false);
    let pr_changed = notes.get("prChanged").and_then(Value::as_bool).unwrap_or(false);
    let used = used(doc);
    for (i, k) in KINDS.iter().enumerate() {
        let existing = part_of(pkg, k);
        if !changed && existing.is_some() {
            if pr_changed {
                set_props(pkg, k, &notes["pr"][k.key], false);
            }
            continue;
        }
        if used[i].is_empty() && existing.is_none() {
            continue;
        }
        let dir = pkg.main.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default();
        let part = existing.clone().unwrap_or_else(|| if dir.is_empty() { format!("{}.xml", k.part) } else { format!("{dir}/{}.xml", k.part) });
        let rn = rels_name_of(&part);
        let taken = pkg.part_str(&rn).unwrap_or_default();
        let mut body = notes["sep"][k.key].as_str().filter(|x| !x.is_empty()).map(str::to_string).unwrap_or_else(|| default_sep(k));
        let mut rels = String::new();
        let empty = Vec::new();
        for id in &used[i] {
            let content = notes[k.key].get(id.to_string()).and_then(|n| n.get("content")).and_then(Value::as_array).unwrap_or(&empty);
            let (mut x, r) = blocks_xml(content, &format!("rIdScribe{}{id}x", k.key), &taken, &dir);
            if !x.contains("<w:p") {
                x.push_str("<w:p/>");
            }
            body.push_str(&format!("<{} w:id=\"{id}\">{x}</{}>", k.el, k.el));
            rels.push_str(&r);
        }
        let start = original
            .part_str(&part)
            .and_then(|x| {
                let a = x.find(&format!("<{}", k.root))?;
                let b = x[a..].find('>')? + a + 1;
                Some(x[a..b].to_string())
            })
            .filter(|t| !t.ends_with("/>"))
            .unwrap_or_else(|| root_tag.replacen("<w:document", &format!("<{}", k.root), 1));
        let xml = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n{start}{body}</{}>", k.root);
        pkg.set_part(&part, xml.into_bytes());
        if !rels.is_empty() {
            let r = if taken.is_empty() { "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"></Relationships>".to_string() } else { taken.clone() };
            pkg.set_part(&rn, r.replace("</Relationships>", &format!("{rels}</Relationships>")).into_bytes());
        }
        if existing.is_none() {
            let main_rels = pkg.main_rels();
            let r = pkg.part_str(&main_rels).unwrap_or_default();
            let mut n = 1;
            while r.contains(&format!("Id=\"rIdScribeNotes{n}\"")) {
                n += 1;
            }
            let target = part.strip_prefix(&format!("{dir}/")).unwrap_or(&part).to_string();
            let r = r.replace("</Relationships>", &format!("<Relationship Id=\"rIdScribeNotes{n}\" Type=\"{}\" Target=\"{}\"/></Relationships>", k.rel, escape_attr(&target)));
            pkg.set_part(&main_rels, r.into_bytes());
            let types = pkg.part_str("[Content_Types].xml").unwrap_or_default();
            pkg.set_part("[Content_Types].xml", set_override(&types, &part, k.ct).into_bytes());
        }
        set_props(pkg, k, &notes["pr"][k.key], existing.is_none());
        log::debug!("{} notes written to {part}", used[i].len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::docx::{WriteInfo, build, read, write_package};

    #[test]
    fn notes_are_written_read_and_numbered_parts_set_up() {
        let doc = json!({"type": "doc", "attrs": {"notes": {
            "foot": {"1": {"content": [{"type": "paragraph", "attrs": {"style": "FootnoteText"}, "content": [{"type": "note_mark", "attrs": {"kind": "foot"}}, {"type": "text", "text": " Una nota."}]}]},
                     "9": {"content": [{"type": "paragraph", "content": [{"type": "text", "text": "non usata"}]}]}},
            "end": {"2": {"content": [{"type": "paragraph", "content": [{"type": "note_mark", "attrs": {"kind": "end"}}, {"type": "text", "text": " Fine."}]}]}},
            "sep": {}, "pr": {"end": {"fmt": "upperRoman"}}, "changed": true, "prChanged": true}},
            "content": [{"type": "paragraph", "content": [{"type": "text", "text": "Testo"}, {"type": "note_ref", "attrs": {"kind": "foot", "id": "1"}}, {"type": "note_ref", "attrs": {"kind": "end", "id": "2"}}]}]});
        let pkg = build(&doc, &Package::blank(), &WriteInfo { author: "t", macro_enabled: false, template: false });
        let fx = pkg.part_str("word/footnotes.xml").unwrap();
        // ids follow the text: the endnote "2" is the first endnote, so it becomes 1
        assert!(pkg.part_str("word/endnotes.xml").unwrap().contains("<w:endnote w:id=\"1\">"));
        assert!(fx.contains("w:type=\"separator\" w:id=\"-1\"") && fx.contains("<w:footnote w:id=\"1\">") && !fx.contains("non usata"), "{fx}");
        assert!(fx.contains("<w:footnoteRef/>"), "{fx}");
        let main = pkg.part_str("word/document.xml").unwrap();
        assert!(main.contains("<w:footnoteReference w:id=\"1\"/>") && main.contains("<w:endnoteReference w:id=\"1\"/>"), "{main}");
        let settings = pkg.part_str("word/settings.xml").unwrap();
        assert!(settings.contains("<w:footnotePr><w:footnote w:id=\"-1\"/><w:footnote w:id=\"0\"/></w:footnotePr>"), "{settings}");
        assert!(settings.contains("<w:endnotePr><w:numFmt w:val=\"upperRoman\"/><w:endnote w:id=\"-1\"/>"), "{settings}");
        assert!(pkg.part_str("[Content_Types].xml").unwrap().contains("/word/endnotes.xml"));
        let path = std::env::temp_dir().join(format!("anacleth-notes-{}.docx", std::process::id()));
        write_package(&path, &pkg).unwrap();
        let back = read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(back.doc["content"][0]["content"][1]["type"], "note_ref");
        assert_eq!(back.doc["attrs"]["notes"]["foot"]["1"]["content"][0]["content"][0]["type"], "note_mark");
        assert_eq!(back.doc["attrs"]["notes"]["end"]["1"]["content"][0]["content"][1]["text"], " Fine.");
        assert_eq!(back.doc["attrs"]["notes"]["pr"]["end"]["fmt"], "upperRoman");
        assert!(back.notes.preserved.get("note").is_none());
    }
}
