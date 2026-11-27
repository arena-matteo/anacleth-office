//! Word processing files for Anacleth Scribe: .docx, .docm, .dotx, .dotm (PAG-IO-001/002/003/005)
//! and plain text (PAG-IO-009).
//!
//! The document is read straight into the editor's model (ProseMirror JSON, see
//! src/js/scribe/schema.js). What Scribe cannot edit yet is kept as the original XML inside
//! "opaque" nodes (tables, pictures, fields, bookmarks, revisions…) or inside attributes
//! (paragraph and run properties it does not know), and written back as it was (PAG-IO-003).
//! Saving rewrites the main document part and the properties; every other part of the
//! package is copied byte for byte.
use quick_xml::Reader;
use quick_xml::escape::escape;
use quick_xml::events::Event;
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Write};
use std::path::Path;

/* ---------------------------------------------------------------- a small XML tree */

/// An element with the byte span it covers in the source, so it can be copied verbatim.
pub struct El {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub kids: Vec<Node>,
    pub span: (usize, usize),
}

pub enum Node {
    El(El),
    Text(String),
}

fn push_text(el: &mut El, s: &str) {
    if let Some(Node::Text(t)) = el.kids.last_mut() {
        t.push_str(s);
    } else {
        el.kids.push(Node::Text(s.to_string()));
    }
}

fn start_of(e: &quick_xml::events::BytesStart, pos: usize) -> El {
    let attrs = e
        .attributes()
        .flatten()
        .map(|a| {
            let v = a.normalized_value(quick_xml::XmlVersion::default()).map(|v| v.into_owned()).unwrap_or_default();
            (a.key.into_inner().to_string(), v)
        })
        .collect();
    El { name: e.name().into_inner().to_string(), attrs, kids: Vec::new(), span: (pos, pos) }
}

/// Parses `src` into a tree; the returned root holds the top-level nodes.
pub fn parse_tree(src: &str) -> Result<El, String> {
    let mut r = Reader::from_str(src);
    let mut stack = vec![El { name: "#root".into(), attrs: Vec::new(), kids: Vec::new(), span: (0, src.len()) }];
    loop {
        let pos = r.buffer_position() as usize;
        match r.read_event().map_err(|e| format!("XML error at {pos}: {e}"))? {
            Event::Start(e) => stack.push(start_of(&e, pos)),
            Event::Empty(e) => {
                let mut el = start_of(&e, pos);
                el.span.1 = r.buffer_position() as usize;
                stack.last_mut().unwrap().kids.push(Node::El(el));
            }
            Event::End(_) => {
                let mut el = stack.pop().unwrap();
                el.span.1 = r.buffer_position() as usize;
                let parent = stack.last_mut().ok_or("XML: unbalanced end tag")?;
                parent.kids.push(Node::El(el));
            }
            Event::Text(t) => push_text(stack.last_mut().unwrap(), &t.xml10_content()),
            Event::GeneralRef(g) => push_text(stack.last_mut().unwrap(), &super::xlsx::ref_text(&g)),
            Event::CData(c) => push_text(stack.last_mut().unwrap(), &c.into_inner()),
            Event::Eof => break,
            _ => {}
        }
    }
    if stack.len() != 1 {
        return Err("XML: unclosed elements".into());
    }
    Ok(stack.pop().unwrap())
}

impl El {
    pub(super) fn els(&self) -> impl Iterator<Item = &El> {
        self.kids.iter().filter_map(|k| if let Node::El(e) = k { Some(e) } else { None })
    }
    pub(super) fn child(&self, name: &str) -> Option<&El> {
        self.els().find(|e| e.name == name)
    }
    /// An attribute by qualified name, or else by local name (`w:val` also finds `val`).
    pub(super) fn attr(&self, key: &str) -> Option<&str> {
        self.qattr(key).or_else(|| {
            let local = key.rsplit(':').next().unwrap_or(key);
            self.attrs.iter().find(|(k, _)| k.rsplit(':').next() == Some(local)).map(|(_, v)| v.as_str())
        })
    }
    /// The attribute with exactly this qualified name.
    pub(super) fn qattr(&self, key: &str) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }
    pub(super) fn raw<'s>(&self, src: &'s str) -> &'s str {
        &src[self.span.0..self.span.1]
    }
    pub(super) fn find(&self, name: &str) -> Option<&El> {
        for e in self.els() {
            if e.name == name {
                return Some(e);
            }
            if let Some(f) = e.find(name) {
                return Some(f);
            }
        }
        None
    }
    /// Visible text of the descendants (w:t, w:delText; tabs and breaks as spaces).
    fn text(&self) -> String {
        let mut s = String::new();
        self.collect_text(&mut s);
        s
    }
    fn collect_text(&self, s: &mut String) {
        for k in &self.kids {
            if let Node::El(e) = k {
                match e.name.as_str() {
                    "w:t" | "w:delText" => {
                        for t in &e.kids {
                            if let Node::Text(x) = t {
                                s.push_str(x);
                            }
                        }
                    }
                    "w:tab" | "w:br" | "w:cr" => s.push(' '),
                    "w:instrText" | "w:rPr" | "w:pPr" => {}
                    _ => e.collect_text(s),
                }
            }
        }
    }
}

/// Is a toggle property on (`<w:b/>`, `<w:b w:val="true"/>`)?
pub(super) fn on(e: &El) -> bool {
    !matches!(e.attr("w:val"), Some("0" | "false" | "off"))
}

/// The top-level elements of a fragment of XML, each with its name and raw text.
pub(super) fn split_fragment(frag: &str) -> Vec<(String, String)> {
    let wrapped = format!("<x>{frag}</x>");
    let Ok(root) = parse_tree(&wrapped) else { return Vec::new() };
    let Some(x) = root.els().next() else { return Vec::new() };
    x.els().map(|e| (e.name.clone(), e.raw(&wrapped).to_string())).collect()
}

/// The attributes part of an element's start tag (` r:id="rId4" w:history="1"`).
fn start_tag_attrs(raw: &str, name: &str) -> String {
    let rest = raw.strip_prefix('<').and_then(|r| r.strip_prefix(name)).unwrap_or("");
    let end = rest.find('>').unwrap_or(rest.len());
    rest[..end].trim_end_matches('/').to_string()
}

/* ---------------------------------------------------------------- the package */

/// The parts of the file that was opened (or of a new document), kept for saving.
#[derive(Clone, Default)]
pub struct Package {
    /// Every part, in the order of the original zip.
    pub parts: Vec<(String, Vec<u8>)>,
    /// Name of the main document part ("word/document.xml").
    pub main: String,
    /// The original `<w:document …>` start tag (namespace declarations).
    pub root_tag: String,
    /// Elements of w:document before w:body (w:background).
    pub pre_body: String,
    /// The final section properties (w:body/w:sectPr), kept as they are until stage 7e.
    pub sect: String,
}

/// What the interface tells the user after opening.
#[derive(Serialize, Default, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Notes {
    /// Kinds of content kept but not editable, with their counts (PAG-IO-003 info bar).
    pub preserved: BTreeMap<String, usize>,
    /// The package has a VBA project (macros never run; PAG-IO-005).
    pub macros: bool,
    /// The package is digitally signed (signatures become invalid after saving).
    pub signed: bool,
    /// The file is a template: it opened as a new document based on it.
    pub template: bool,
}

pub struct Loaded {
    pub doc: Value,
    pub package: Package,
    pub notes: Notes,
}

impl Package {
    pub fn part(&self, name: &str) -> Option<&[u8]> {
        self.parts.iter().find(|(n, _)| n == name).map(|(_, b)| b.as_slice())
    }
    pub(super) fn part_str(&self, name: &str) -> Option<String> {
        self.part(name).map(|b| String::from_utf8_lossy(b.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(b)).into_owned())
    }
    pub fn set_part(&mut self, name: &str, bytes: Vec<u8>) {
        match self.parts.iter_mut().find(|(n, _)| n == name) {
            Some(p) => p.1 = bytes,
            None => self.parts.push((name.to_string(), bytes)),
        }
    }
    pub fn has_macros(&self) -> bool {
        self.parts.iter().any(|(n, _)| n.ends_with("vbaProject.bin"))
    }
    pub fn is_signed(&self) -> bool {
        self.parts.iter().any(|(n, _)| n.starts_with("_xmlsignatures/"))
    }
    /// The relationships part of the main document.
    pub(super) fn main_rels(&self) -> String {
        let (dir, file) = self.main.rsplit_once('/').unwrap_or(("", &self.main));
        if dir.is_empty() { format!("_rels/{file}.rels") } else { format!("{dir}/_rels/{file}.rels") }
    }
    /// A part related to the main document by type suffix (".../theme"), as a zip name.
    pub(super) fn related(&self, kind: &str) -> Option<String> {
        let rels = self.part_str(&self.main_rels())?;
        let tree = parse_tree(&rels).ok()?;
        let dir = self.main.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
        for r in tree.els().flat_map(|e| e.els()) {
            if r.attr("Type").is_some_and(|t| t.ends_with(kind)) {
                let target = r.attr("Target")?;
                return Some(resolve(dir, target));
            }
        }
        None
    }

    /// A new, empty document's package (document defaults Calibri 11, 8 pt after, 1.08 lines).
    pub fn blank() -> Package {
        let mut p = Package { main: "word/document.xml".into(), root_tag: ROOT_TAG.into(), sect: BLANK_SECT.into(), ..Default::default() };
        p.parts = vec![
            ("[Content_Types].xml".into(), BLANK_TYPES.as_bytes().to_vec()),
            ("_rels/.rels".into(), BLANK_RELS.as_bytes().to_vec()),
            ("word/document.xml".into(), Vec::new()),
            ("word/_rels/document.xml.rels".into(), BLANK_DOC_RELS.as_bytes().to_vec()),
            ("word/styles.xml".into(), BLANK_STYLES.as_bytes().to_vec()),
            ("word/settings.xml".into(), BLANK_SETTINGS.as_bytes().to_vec()),
            ("docProps/core.xml".into(), Vec::new()),
            ("docProps/app.xml".into(), BLANK_APP.as_bytes().to_vec()),
        ];
        p
    }
}

/// Resolves a relationship target against the source part's folder.
pub(super) fn resolve(dir: &str, target: &str) -> String {
    if let Some(abs) = target.strip_prefix('/') {
        return abs.to_string();
    }
    let mut parts: Vec<&str> = if dir.is_empty() { Vec::new() } else { dir.split('/').collect() };
    for seg in target.split('/') {
        match seg {
            ".." => {
                parts.pop();
            }
            "." | "" => {}
            s => parts.push(s),
        }
    }
    parts.join("/")
}

const W_NS: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const ROOT_TAG: &str = r#"<w:document xmlns:wpc="http://schemas.microsoft.com/office/word/2010/wordprocessingCanvas" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:o="urn:schemas-microsoft-com:office:office" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math" xmlns:v="urn:schemas-microsoft-com:vml" xmlns:wp14="http://schemas.microsoft.com/office/word/2010/wordprocessingDrawing" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:w10="urn:schemas-microsoft-com:office:word" xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:w14="http://schemas.microsoft.com/office/word/2010/wordml" xmlns:wpg="http://schemas.microsoft.com/office/word/2010/wordprocessingGroup" xmlns:wpi="http://schemas.microsoft.com/office/word/2010/wordprocessingInk" xmlns:wne="http://schemas.microsoft.com/office/word/2006/wordml" xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape" mc:Ignorable="w14 wp14">"#;
// A4, margins 2.5 cm top, 2 cm the others, header and footer at 1.25 cm (stage 7e makes them editable).
use super::docx_sections::BLANK_SECT;
const BLANK_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/><Override PartName="/word/settings.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml"/><Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/><Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/></Types>"#;
const BLANK_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;
const BLANK_DOC_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/settings" Target="settings.xml"/></Relationships>"#;
const BLANK_STYLES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:eastAsia="Calibri" w:cs="Calibri"/><w:sz w:val="22"/><w:szCs w:val="22"/><w:lang w:val="it-IT" w:eastAsia="en-US" w:bidi="ar-SA"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="160" w:line="259" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults><w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/></w:style><w:style w:type="character" w:default="1" w:styleId="DefaultParagraphFont"><w:name w:val="Default Paragraph Font"/><w:uiPriority w:val="1"/><w:semiHidden/><w:unhideWhenUsed/></w:style><w:style w:type="character" w:styleId="Hyperlink"><w:name w:val="Hyperlink"/><w:basedOn w:val="DefaultParagraphFont"/><w:uiPriority w:val="99"/><w:unhideWhenUsed/><w:rPr><w:color w:val="0563C1"/><w:u w:val="single"/></w:rPr></w:style></w:styles>"#;
const BLANK_SETTINGS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:settings xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:defaultTabStop w:val="709"/><w:characterSpacingControl w:val="doNotCompress"/><w:compat><w:compatSetting w:name="compatibilityMode" w:uri="http://schemas.microsoft.com/office/word" w:val="15"/></w:compat></w:settings>"#;
const BLANK_APP: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes"><Template>Normal.dotm</Template><TotalTime>0</TotalTime><Pages>1</Pages><Words>0</Words><Characters>0</Characters><Application>Anacleth Scribe</Application><DocSecurity>0</DocSecurity><Lines>0</Lines><Paragraphs>0</Paragraphs><ScaleCrop>false</ScaleCrop><Company></Company><LinksUpToDate>false</LinksUpToDate><CharactersWithSpaces>0</CharactersWithSpaces><SharedDoc>false</SharedDoc><HyperlinksChanged>false</HyperlinksChanged><AppVersion>16.0000</AppVersion></Properties>"#;

/* ---------------------------------------------------------------- reading */

/// Document defaults shown by the editor until styles arrive (stage 7d).
struct Defaults {
    font: String,
    size: f64,
    after: i64,
    line: i64,
}

pub(super) struct Theme {
    pub(super) minor: String,
    pub(super) major: String,
}

pub(super) struct Reading<'a> {
    pub(super) src: &'a str,
    pub(super) theme: Theme,
    /// Relationship id → target (hyperlinks shown with their address).
    pub(super) rels: HashMap<String, String>,
    pub(super) notes: Notes,
    /// Folder of the part being read ("word"): relationship targets are relative to it.
    pub(super) dir: String,
}

impl Reading<'_> {
    fn keep(&mut self, kind: &str) {
        *self.notes.preserved.entry(kind.to_string()).or_default() += 1;
    }
    fn font_of(&self, f: &El) -> Option<String> {
        if let Some(a) = f.qattr("w:ascii").or(f.qattr("w:hAnsi")) {
            return Some(a.to_string());
        }
        let theme = f.qattr("w:asciiTheme").or(f.qattr("w:hAnsiTheme"))?;
        Some(if theme.starts_with("major") { self.theme.major.clone() } else { self.theme.minor.clone() })
    }
}

pub(super) fn theme_of(pkg: &Package) -> Theme {
    let mut t = Theme { minor: "Calibri".into(), major: "Calibri Light".into() };
    let Some(name) = pkg.related("/theme") else { return t };
    let Some(xml) = pkg.part_str(&name) else { return t };
    let Ok(tree) = parse_tree(&xml) else { return t };
    if let Some(v) = tree.find("a:minorFont").and_then(|m| m.child("a:latin")).and_then(|l| l.attr("typeface")) {
        t.minor = v.to_string();
    }
    if let Some(v) = tree.find("a:majorFont").and_then(|m| m.child("a:latin")).and_then(|l| l.attr("typeface")) {
        t.major = v.to_string();
    }
    t
}

/// Document defaults (w:docDefaults), as far as the editor shows them; styles come on top
/// (files/docx_styles.rs).
fn defaults_of(pkg: &Package, rd: &Reading) -> Defaults {
    // Values the file format assumes when styles say nothing: Times New Roman 10 pt.
    let mut d = Defaults { font: "Times New Roman".into(), size: 10.0, after: 0, line: 240 };
    let Some(name) = pkg.related("/styles") else { return d };
    let Some(xml) = pkg.part_str(&name) else { return d };
    let Ok(tree) = parse_tree(&xml) else { return d };
    let Some(styles) = tree.els().next() else { return d };
    let apply_r = |d: &mut Defaults, rpr: &El| {
        if let Some(f) = rpr.child("w:rFonts").and_then(|f| rd.font_of(f)) {
            d.font = f;
        }
        if let Some(sz) = rpr.child("w:sz").and_then(|s| s.attr("w:val")).and_then(|v| v.parse::<f64>().ok()) {
            d.size = sz / 2.0;
        }
    };
    let apply_p = |d: &mut Defaults, ppr: &El| {
        if let Some(sp) = ppr.child("w:spacing") {
            if let Some(a) = sp.attr("w:after").and_then(|v| v.parse().ok()) {
                d.after = a;
            }
            if matches!(sp.attr("w:lineRule"), None | Some("auto")) {
                if let Some(l) = sp.attr("w:line").and_then(|v| v.parse().ok()) {
                    d.line = l;
                }
            }
        }
    };
    if let Some(dd) = styles.child("w:docDefaults") {
        if let Some(rpr) = dd.child("w:rPrDefault").and_then(|x| x.child("w:rPr")) {
            apply_r(&mut d, rpr);
        }
        if let Some(ppr) = dd.child("w:pPrDefault").and_then(|x| x.child("w:pPr")) {
            apply_p(&mut d, ppr);
        }
    }
    d
}

/// On/off character properties: mark ↔ element.
pub(super) const TOGGLE_MARKS: [(&str, &str); 7] = [
    ("bold", "w:b"), ("italic", "w:i"), ("strike", "w:strike"), ("dstrike", "w:dstrike"), ("caps", "w:caps"), ("smallcaps", "w:smallCaps"), ("hidden", "w:vanish"),
];

pub const UNDERLINES: [&str; 7] = ["single", "double", "thick", "dotted", "dash", "wave", "words"];
pub const HIGHLIGHTS: [&str; 15] = [
    "yellow", "green", "cyan", "magenta", "blue", "red", "darkBlue", "darkCyan", "darkGreen", "darkMagenta", "darkRed", "darkYellow", "darkGray", "lightGray", "black",
];

/// Marks of a run's properties; what the editor does not know goes into an `rpr` mark.
pub(super) fn marks_of(rpr: &El, rd: &Reading) -> Vec<Value> {
    let mut marks = Vec::new();
    let mut extra = String::new();
    for k in rpr.els() {
        let raw = k.raw(rd.src);
        match k.name.as_str() {
            // On, or explicitly off (to cancel what a style turns on)
            "w:b" | "w:i" | "w:strike" | "w:dstrike" | "w:caps" | "w:smallCaps" | "w:vanish" if k.attrs.len() <= 1 => {
                let kind = TOGGLE_MARKS.iter().find(|(_, el)| *el == k.name).map(|(m, _)| *m).unwrap_or("bold");
                marks.push(if on(k) { json!({"type": kind}) } else { json!({"type": kind, "attrs": {"off": true}}) });
            }
            "w:rStyle" => match k.attr("w:val") {
                Some(id) => marks.push(json!({"type": "cstyle", "attrs": {"id": id}})),
                None => extra.push_str(raw),
            },
            "w:shd" => match k.attr("w:fill") {
                Some(f) if f.len() == 6 && f.chars().all(|c| c.is_ascii_hexdigit()) && k.attr("w:val").is_none_or(|v| v == "clear") => {
                    marks.push(json!({"type": "shading", "attrs": {"fill": f.to_ascii_uppercase(), "raw": raw}}))
                }
                _ => extra.push_str(raw),
            },
            "w:u" => match k.attr("w:val").unwrap_or("single") {
                "none" | "0" => extra.push_str(raw),
                v => {
                    let style = match v {
                        s if UNDERLINES.contains(&s) => s,
                        "dottedHeavy" | "dotDash" | "dotDotDash" | "dotDashHeavy" | "dotDotDashHeavy" => "dotted",
                        "dashedHeavy" | "dashLong" | "dashLongHeavy" => "dash",
                        "wavyHeavy" | "wavyDouble" => "wave",
                        _ => "single",
                    };
                    let color = k.attr("w:color").filter(|c| c.len() == 6 && c.chars().all(|x| x.is_ascii_hexdigit())).map(|c| c.to_ascii_uppercase());
                    marks.push(json!({"type": "underline", "attrs": {"style": style, "color": color, "raw": raw}}));
                }
            },
            "w:vertAlign" => match k.attr("w:val") {
                Some("superscript") => marks.push(json!({"type": "script", "attrs": {"v": "super"}})),
                Some("subscript") => marks.push(json!({"type": "script", "attrs": {"v": "sub"}})),
                _ => extra.push_str(raw),
            },
            "w:rFonts" => match rd.font_of(k) {
                Some(f) => marks.push(json!({"type": "font", "attrs": {"family": f, "raw": raw}})),
                None => extra.push_str(raw),
            },
            "w:sz" => match k.attr("w:val").and_then(|v| v.parse::<f64>().ok()) {
                Some(hp) if hp >= 2.0 => marks.push(json!({"type": "size", "attrs": {"pt": hp / 2.0}})),
                _ => extra.push_str(raw),
            },
            "w:color" => match k.attr("w:val") {
                Some(v) if v.len() == 6 && v.chars().all(|c| c.is_ascii_hexdigit()) => {
                    marks.push(json!({"type": "color", "attrs": {"hex": v.to_ascii_uppercase(), "raw": raw}}))
                }
                _ => extra.push_str(raw),
            },
            "w:highlight" => match k.attr("w:val") {
                Some(v) if HIGHLIGHTS.contains(&v) => marks.push(json!({"type": "highlight", "attrs": {"color": v}})),
                _ => extra.push_str(raw),
            },
            "w:rPrChange" => extra.push_str(raw),
            _ => extra.push_str(raw),
        }
    }
    if !extra.is_empty() {
        marks.push(json!({"type": "rpr", "attrs": {"xml": extra}}));
    }
    marks
}

/// Kinds of opaque content the user never sees (they keep their place in the text).
const HIDDEN: [&str; 4] = ["bookmark", "comment-range", "field-code", "perm"];

fn opaque(xml: String, kind: &str, text: String, marks: &[Value]) -> Value {
    opaque_sized(xml, kind, text, marks, None, None)
}

/// Kept content shown at its size (a drawing that is not a picture, an old VML picture).
fn opaque_sized(xml: String, kind: &str, text: String, marks: &[Value], size: Option<(i64, i64)>, media: Option<String>) -> Value {
    let mut o = json!({"type": "opaque", "attrs": {"xml": xml, "kind": kind, "text": text}});
    if let Some((cx, cy)) = size {
        o["attrs"]["size"] = json!([cx, cy]);
    }
    if let Some(m) = media {
        o["attrs"]["media"] = json!(m);
    }
    if !marks.is_empty() {
        o["marks"] = Value::Array(marks.to_vec());
    }
    o
}

fn text_node(text: &str, marks: &[Value]) -> Value {
    let mut t = json!({"type": "text", "text": text});
    if !marks.is_empty() {
        t["marks"] = Value::Array(marks.to_vec());
    }
    t
}

/// One run: text, tabs and line breaks become editable text; anything else in the run is
/// kept as a run of its own with the same properties.
fn read_run(r: &El, outer: &[Value], out: &mut Vec<Value>, rd: &mut Reading) {
    let rpr = r.child("w:rPr");
    let mut marks: Vec<Value> = outer.to_vec();
    if let Some(p) = rpr {
        marks.extend(marks_of(p, rd));
    }
    let rpr_raw = rpr.map(|p| p.raw(rd.src).to_string()).unwrap_or_default();
    let mut text = String::new();
    let flush = |text: &mut String, out: &mut Vec<Value>| {
        if !text.is_empty() {
            out.push(text_node(text, &marks));
            text.clear();
        }
    };
    for k in r.els() {
        match k.name.as_str() {
            "w:rPr" | "w:lastRenderedPageBreak" => {}
            "w:t" => text.push_str(&k.text_direct()),
            "w:tab" => text.push('\t'),
            "w:noBreakHyphen" => text.push('\u{2011}'),
            "w:softHyphen" => text.push('\u{00AD}'),
            "w:br" if matches!(k.attr("w:type"), Some("page" | "column")) && k.attr("w:clear").is_none() => {
                flush(&mut text, out);
                let mut br = json!({"type": "page_break", "attrs": {"kind": k.attr("w:type").unwrap_or("page")}});
                if !marks.is_empty() {
                    br["marks"] = Value::Array(marks.clone());
                }
                out.push(br);
            }
            "w:br" | "w:cr" if k.attr("w:type").is_none_or(|t| t == "textWrapping") && k.attr("w:clear").is_none() => {
                flush(&mut text, out);
                let mut br = json!({"type": "hard_break"});
                if !marks.is_empty() {
                    br["marks"] = Value::Array(marks.clone());
                }
                out.push(br);
            }
            name => {
                flush(&mut text, out);
                let xml = format!("<w:r>{rpr_raw}{}</w:r>", k.raw(rd.src));
                let (kind, shown) = match name {
                    "w:br" => ("break", String::new()),
                    "w:fldChar" => {
                        if k.attr("w:fldCharType") == Some("begin") {
                            rd.keep("field");
                        }
                        ("field-code", String::new())
                    }
                    "w:instrText" | "w:delInstrText" => ("field-code", String::new()),
                    "w:drawing" | "mc:AlternateContent" => {
                        // A picture is editable; other drawings are kept, shown at their size
                        let drawing = if name == "w:drawing" { Some(k) } else { k.child("mc:Choice").and_then(|c| c.child("w:drawing")) };
                        if let Some(attrs) = drawing.and_then(|d| super::docx_images::read_drawing(d, rd)) {
                            let mut img = json!({"type": "image", "attrs": attrs});
                            if !marks.is_empty() {
                                img["marks"] = Value::Array(marks.clone());
                            }
                            out.push(img);
                            continue;
                        }
                        rd.keep("image");
                        let size = drawing.and_then(super::docx_images::drawing_size);
                        out.push(opaque_sized(xml, "image", String::new(), &marks, size, None));
                        continue;
                    }
                    "w:pict" => {
                        rd.keep("image");
                        let vml = super::docx_images::vml_picture(k, rd);
                        out.push(opaque_sized(xml, "image", String::new(), &marks, vml.as_ref().map(|v| (v.0, v.1)), vml.and_then(|v| v.2)));
                        continue;
                    }
                    "w:object" | "w:control" | "w:embeddedObject" => {
                        rd.keep("object");
                        ("object", String::new())
                    }
                    "w:footnoteReference" | "w:endnoteReference" => {
                        // A note's reference (PAG-REF-004): the note is in the notes part
                        let kind = if name == "w:endnoteReference" { "end" } else { "foot" };
                        let mut n = json!({"type": "note_ref", "attrs": {"kind": kind, "id": k.attr("w:id").unwrap_or("0"), "custom": k.attr("w:customMarkFollows").is_some_and(|v| v == "1" || v == "true")}});
                        if !marks.is_empty() {
                            n["marks"] = Value::Array(marks.clone());
                        }
                        out.push(n);
                        continue;
                    }
                    "w:footnoteRef" | "w:endnoteRef" => {
                        // The note's own number, at the start of its text
                        let mut n = json!({"type": "note_mark", "attrs": {"kind": if name == "w:endnoteRef" { "end" } else { "foot" }}});
                        if !marks.is_empty() {
                            n["marks"] = Value::Array(marks.clone());
                        }
                        out.push(n);
                        continue;
                    }
                    "w:commentReference" => {
                        rd.keep("comment");
                        ("comment", String::new())
                    }
                    "w:sym" => {
                        let c = k.attr("w:char").and_then(|h| u32::from_str_radix(h, 16).ok()).map(|n| if (0xF000..0xF100).contains(&n) { n - 0xF000 } else { n }).and_then(char::from_u32);
                        ("symbol", c.map(String::from).unwrap_or_default())
                    }
                    _ => {
                        rd.keep("other");
                        ("other", k.text())
                    }
                };
                out.push(opaque(xml, kind, shown, &marks));
            }
        }
    }
    flush(&mut text, out);
}

impl El {
    /// Text directly inside this element (w:t).
    fn text_direct(&self) -> String {
        self.kids.iter().filter_map(|k| if let Node::Text(t) = k { Some(t.as_str()) } else { None }).collect()
    }
}

/// Paragraph-level content: runs, hyperlinks, and kept elements.
fn read_inline(parent: &El, outer: &[Value], out: &mut Vec<Value>, rd: &mut Reading) {
    for k in parent.els() {
        match k.name.as_str() {
            "w:pPr" | "w:proofErr" => {}
            "w:r" => read_run(k, outer, out, rd),
            "w:hyperlink" => {
                let raw = k.raw(rd.src);
                let attrs = start_tag_attrs(raw, "w:hyperlink");
                let href = match (k.attr("r:id").and_then(|id| rd.rels.get(id)), k.attr("w:anchor")) {
                    (Some(t), _) => t.clone(),
                    (None, Some(a)) => format!("#{a}"),
                    _ => String::new(),
                };
                let mut marks = outer.to_vec();
                let tooltip = k.attr("w:tooltip").map(str::to_string);
                marks.push(json!({"type": "link", "attrs": {"href": href, "xml": attrs, "tooltip": tooltip}}));
                read_inline(k, &marks, out, rd);
            }
            // Wrappers whose content is ordinary text: read through them.
            "w:smartTag" | "w:customXml" if k.find("w:fldChar").is_none() => read_inline(k, outer, out, rd),
            "w:fldSimple" if super::docx_sections::is_page_field(k.attr("w:instr").unwrap_or("")) => {
                let mut marks = outer.to_vec();
                if let Some(rpr) = k.find("w:rPr") {
                    marks.extend(marks_of(rpr, rd));
                }
                out.push(super::docx_sections::field_node(k.attr("w:instr").unwrap_or(""), &k.text(), &marks));
            }
            name => {
                let raw = k.raw(rd.src).to_string();
                let (kind, shown) = match name {
                    "w:bookmarkStart" | "w:bookmarkEnd" => ("bookmark", String::new()),
                    "w:commentRangeStart" | "w:commentRangeEnd" => ("comment-range", String::new()),
                    "w:permStart" | "w:permEnd" => ("perm", String::new()),
                    "w:fldSimple" => {
                        rd.keep("field");
                        ("field", k.text())
                    }
                    "w:ins" | "w:moveTo" => {
                        rd.keep("revision");
                        ("insertion", k.text())
                    }
                    "w:del" | "w:moveFrom" => {
                        rd.keep("revision");
                        ("deletion", k.text())
                    }
                    "w:sdt" => {
                        rd.keep("control");
                        ("control", k.text())
                    }
                    "m:oMath" | "m:oMathPara" => {
                        rd.keep("equation");
                        ("equation", k.text())
                    }
                    _ => {
                        if !name.contains("RangeStart") && !name.contains("RangeEnd") {
                            rd.keep("other");
                        }
                        ("other", k.text())
                    }
                };
                let kind = if name.contains("RangeStart") || name.contains("RangeEnd") { "bookmark" } else { kind };
                out.push(opaque(raw, kind, shown, outer));
            }
        }
    }
}

/// Paragraph attributes Scribe edits (src/js/scribe/schema.js): null = not set here
/// (the style or the document default applies).
/// Lengths in twips, line in 240ths of a line ("auto") or twips ("exact", "atLeast").
pub const PARA_ATTRS: [&str; 24] = [
    "style", "num", "align", "indent", "right", "first", "before", "after", "beforeAuto", "afterAuto", "line", "lineRule", "contextual", "keepNext", "keepLines", "pageBreakBefore",
    "widowControl", "noLineNumbers", "noHyphen", "tabs", "outline", "ppr", "ind", "spc",
];
/// On/off paragraph properties: attribute ↔ element.
const PARA_TOGGLES: [(&str, &str); 7] = [
    ("keepNext", "w:keepNext"), ("keepLines", "w:keepLines"), ("pageBreakBefore", "w:pageBreakBefore"), ("widowControl", "w:widowControl"),
    ("noLineNumbers", "w:suppressLineNumbers"), ("noHyphen", "w:suppressAutoHyphens"), ("contextual", "w:contextualSpacing"),
];

pub(super) fn int(v: &str) -> Option<i64> {
    v.trim().parse::<f64>().ok().map(|f| f.round() as i64)
}

fn read_paragraph(p: &El, lead: Vec<Value>, rd: &mut Reading) -> Value {
    let attrs = para_attrs(p.child("w:pPr"), rd.src);
    let mut content = lead;
    read_inline(p, &[], &mut content, rd);
    // Page fields become field nodes the layout fills in (PAG-LAY-011)
    let made = super::docx_sections::collapse_fields(&mut content);
    if made > 0 {
        let n = rd.notes.preserved.entry("field".into()).or_default();
        *n = n.saturating_sub(made);
        if *n == 0 {
            rd.notes.preserved.remove("field");
        }
    }
    super::docx_images::floats_first(&mut content);
    let mut para = json!({"type": "paragraph", "attrs": attrs});
    if !content.is_empty() {
        para["content"] = Value::Array(content);
    }
    para
}

/// Paragraph properties (w:pPr of a paragraph or of a style) as the editor's attributes;
/// `sect` holds a section break that ends here.
pub(super) fn para_attrs(ppr: Option<&El>, src: &str) -> Map<String, Value> {
    let mut attrs = Map::new();
    for k in PARA_ATTRS {
        attrs.insert(k.into(), Value::Null);
    }
    let mut ppr_extra = String::new();
    let mut ind_rest = String::new();
    let mut spc_rest = String::new();
    let mut sect = Value::Null;
    if let Some(ppr) = ppr {
        for k in ppr.els() {
            let raw = k.raw(src);
            if let Some((attr, _)) = PARA_TOGGLES.iter().find(|(_, el)| *el == k.name) {
                attrs.insert((*attr).into(), json!(on(k)));
                continue;
            }
            match k.name.as_str() {
                "w:jc" => match k.attr("w:val") {
                    Some("left" | "start") => {
                        attrs.insert("align".into(), json!("left"));
                    }
                    Some("center") => {
                        attrs.insert("align".into(), json!("center"));
                    }
                    Some("right" | "end") => {
                        attrs.insert("align".into(), json!("right"));
                    }
                    Some("both" | "distribute") => {
                        attrs.insert("align".into(), json!("justify"));
                    }
                    _ => ppr_extra.push_str(raw),
                },
                "w:ind" => {
                    for (key, v) in &k.attrs {
                        let n = int(v);
                        match (key.as_str(), n) {
                            ("w:left" | "w:start", Some(n)) => {
                                attrs.insert("indent".into(), json!(n));
                            }
                            ("w:right" | "w:end", Some(n)) => {
                                attrs.insert("right".into(), json!(n));
                            }
                            ("w:firstLine", Some(n)) if attrs["first"].is_null() || n != 0 => {
                                attrs.insert("first".into(), json!(n));
                            }
                            ("w:hanging", Some(n)) => {
                                attrs.insert("first".into(), json!(-n));
                            }
                            _ => ind_rest.push_str(&format!(" {key}=\"{}\"", escape(v.as_str()))),
                        }
                    }
                }
                "w:spacing" => {
                    for (key, v) in &k.attrs {
                        match key.as_str() {
                            "w:before" => {
                                attrs.insert("before".into(), json!(int(v)));
                            }
                            "w:after" => {
                                attrs.insert("after".into(), json!(int(v)));
                            }
                            "w:line" => {
                                attrs.insert("line".into(), json!(int(v)));
                            }
                            "w:lineRule" => {
                                attrs.insert("lineRule".into(), json!(v));
                            }
                            "w:beforeAutospacing" => {
                                attrs.insert("beforeAuto".into(), json!(!matches!(v.as_str(), "0" | "false" | "off")));
                            }
                            "w:afterAutospacing" => {
                                attrs.insert("afterAuto".into(), json!(!matches!(v.as_str(), "0" | "false" | "off")));
                            }
                            _ => spc_rest.push_str(&format!(" {key}=\"{}\"", escape(v.as_str()))),
                        }
                    }
                    if !attrs["line"].is_null() && attrs["lineRule"].is_null() {
                        attrs.insert("lineRule".into(), json!("auto"));
                    }
                }
                "w:tabs" => {
                    let tabs: Vec<Value> = k
                        .els()
                        .filter(|t| t.name == "w:tab")
                        .filter_map(|t| {
                            let pos = int(t.attr("w:pos")?)?;
                            let val = match t.attr("w:val").unwrap_or("left") {
                                "start" => "left",
                                "end" => "right",
                                v => v,
                            };
                            Some(json!({"pos": pos, "val": val, "leader": t.attr("w:leader").unwrap_or("none")}))
                        })
                        .collect();
                    attrs.insert("tabs".into(), json!(tabs));
                }
                "w:outlineLvl" => match k.attr("w:val").and_then(int) {
                    Some(n) => {
                        attrs.insert("outline".into(), json!(n));
                    }
                    None => ppr_extra.push_str(raw),
                },
                "w:pStyle" => match k.attr("w:val") {
                    Some(v) => {
                        attrs.insert("style".into(), json!(v));
                    }
                    None => ppr_extra.push_str(raw),
                },
                // List membership (PAG-LST-001): numId 0 cancels a list the style gives
                "w:numPr" => {
                    let id = k.child("w:numId").and_then(|e| e.attr("w:val")).and_then(int);
                    let lvl = k.child("w:ilvl").and_then(|e| e.attr("w:val")).and_then(int).unwrap_or(0);
                    match id {
                        Some(id) if k.els().all(|e| e.name == "w:numId" || e.name == "w:ilvl") => {
                            attrs.insert("num".into(), json!({"id": id, "lvl": lvl.clamp(0, 8)}));
                        }
                        _ => ppr_extra.push_str(raw),
                    }
                }
                "w:sectPr" => sect = super::docx_sections::sect_of(raw),
                _ => ppr_extra.push_str(raw),
            }
        }
    }
    attrs.insert("ppr".into(), if ppr_extra.is_empty() { Value::Null } else { json!(ppr_extra) });
    attrs.insert("ind".into(), if ind_rest.is_empty() { Value::Null } else { json!(ind_rest) });
    attrs.insert("spc".into(), if spc_rest.is_empty() { Value::Null } else { json!(spc_rest) });
    attrs.insert("sect".into(), sect);
    attrs
}

fn opaque_block(xml: &str, kind: &str, text: String, rows: Value) -> Value {
    json!({"type": "opaque_block", "attrs": {"xml": xml, "kind": kind, "text": text, "rows": rows}})
}

/// Reads a .docx/.docm/.dotx/.dotm file.
pub fn read(path: &Path) -> Result<Loaded, String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("not a valid document package: {e}"))?;
    let mut pkg = Package::default();
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).map_err(|e| e.to_string())?;
        if f.is_dir() {
            continue;
        }
        let name = f.name().map_err(|e| e.to_string())?.to_string();
        let mut bytes = Vec::with_capacity(f.size() as usize);
        f.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        pkg.parts.push((name, bytes));
    }
    read_package(pkg)
}

pub fn read_package(mut pkg: Package) -> Result<Loaded, String> {
    // The main part, from the package relationships
    let rels = pkg.part_str("_rels/.rels").ok_or("the package has no relationships")?;
    let tree = parse_tree(&rels)?;
    pkg.main = tree
        .els()
        .flat_map(|e| e.els())
        .find(|r| r.attr("Type").is_some_and(|t| t.ends_with("/officeDocument")))
        .and_then(|r| r.attr("Target"))
        .map(|t| resolve("", t))
        .ok_or("the package has no main document")?;
    let src = pkg.part_str(&pkg.main).ok_or_else(|| format!("missing part {}", pkg.main))?;
    let types = pkg.part_str("[Content_Types].xml").unwrap_or_default();
    let mut notes = Notes { macros: pkg.has_macros(), signed: pkg.is_signed(), template: types_of_main(&types, &pkg.main).contains("template"), ..Default::default() };
    if !src.contains(W_NS) {
        log::warn!("{}: not the transitional WordprocessingML namespace (strict conformance?)", pkg.main);
    }

    let tree = parse_tree(&src)?;
    let document = tree.els().find(|e| e.name == "w:document").ok_or("the main part is not a document")?;
    let raw_doc = document.raw(&src);
    pkg.root_tag = raw_doc[..raw_doc.find('>').map(|i| i + 1).unwrap_or(0)].to_string();
    if pkg.root_tag.ends_with("/>") {
        pkg.root_tag = format!("{}>", pkg.root_tag.trim_end_matches("/>"));
    }

    let mut rd = Reading { src: &src, theme: theme_of(&pkg), rels: HashMap::new(), notes: Notes::default(), dir: pkg.main.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default() };
    if let Some(r) = pkg.part_str(&pkg.main_rels()).and_then(|x| parse_tree(&x).ok()) {
        for e in r.els().flat_map(|e| e.els()) {
            if let (Some(id), Some(t)) = (e.attr("Id"), e.attr("Target")) {
                rd.rels.insert(id.to_string(), t.to_string());
            }
        }
    }
    let defaults = defaults_of(&pkg, &rd);
    let tab = default_tab(&pkg).unwrap_or(720);

    let mut blocks: Vec<Value> = Vec::new();
    for k in document.els() {
        if k.name != "w:body" {
            pkg.pre_body.push_str(k.raw(&src));
            continue;
        }
        let mut sect = String::new();
        blocks = read_blocks(k, &mut rd, &mut sect);
        if !sect.is_empty() {
            pkg.sect = sect;
        }
    }
    let hf = super::docx_sections::read_parts(&pkg, &mut rd.notes, |root, r| read_blocks(root, r, &mut String::new()));
    let note_parts = super::docx_notes::read_notes(&pkg, &mut rd.notes, |root, r| read_blocks(root, r, &mut String::new()));
    notes.preserved = std::mem::take(&mut rd.notes.preserved);
    let sect = super::docx_sections::sect_of(if pkg.sect.is_empty() { BLANK_SECT } else { &pkg.sect });
    let even_odd = super::docx_sections::even_odd(&pkg);
    let styles = super::docx_styles::read_styles(&pkg, &rd.theme);
    let numbering = super::docx_styles::read_numbering(&pkg, &rd.theme, &styles);
    let doc = json!({
        "type": "doc",
        "attrs": {
            "font": defaults.font, "size": defaults.size, "after": defaults.after, "line": defaults.line, "tab": tab,
            "major": rd.theme.major, "styles": styles, "numbering": numbering,
            "sect": sect, "hf": hf, "evenOdd": even_odd, "compat": compat_mode(&pkg), "notes": note_parts,
        },
        "content": blocks,
    });
    Ok(Loaded { doc, package: pkg, notes })
}

/// The blocks of a body, header or footer; `sect` receives a final w:sectPr.
pub(super) fn read_blocks(container: &El, rd: &mut Reading, sect: &mut String) -> Vec<Value> {
    let src = rd.src;
    let mut blocks: Vec<Value> = Vec::new();
    let mut lead: Vec<Value> = Vec::new(); // body-level markers waiting for the next paragraph
    for b in container.els() {
        let raw = b.raw(src);
        match b.name.as_str() {
            "w:p" => blocks.push(read_paragraph(b, std::mem::take(&mut lead), rd)),
            "w:sectPr" => *sect = raw.to_string(),
            "w:tbl" => blocks.push(super::docx_tables::read_table(b, rd)),
            "w:tcPr" => {}
            "w:sdt" if super::docx_toc::is_toc_sdt(b) => {
                // A table of contents: its paragraphs are read as text (PAG-REF-002)
                let mut inner = b.child("w:sdtContent").map(|c| read_blocks(c, rd, &mut String::new())).unwrap_or_default();
                super::docx_toc::group_toc(&mut inner, Some(super::docx_toc::sdt_props(b, src)));
                blocks.extend(inner);
            }
            "w:sdt" => {
                rd.keep("control");
                let lines: Vec<String> = b.child("w:sdtContent").map(|c| c.els().map(|p| p.text()).collect()).unwrap_or_default();
                blocks.push(opaque_block(raw, "control", lines.join("\n"), Value::Null));
            }
            "w:bookmarkStart" | "w:bookmarkEnd" | "w:commentRangeStart" | "w:commentRangeEnd" | "w:permStart" | "w:permEnd" | "w:proofErr" => {
                if b.name != "w:proofErr" {
                    lead.push(opaque(raw.to_string(), if b.name.starts_with("w:comment") { "comment-range" } else { "bookmark" }, String::new(), &[]));
                }
            }
            name => {
                let kind = if name.starts_with("m:") { "equation" } else { "other" };
                rd.keep(kind);
                blocks.push(opaque_block(raw, kind, b.text(), Value::Null));
            }
        }
    }
    if !lead.is_empty() {
        // Markers after the last paragraph: they go at its end.
        match blocks.iter_mut().rev().find(|b| b["type"] == "paragraph") {
            Some(p) => {
                let c = p.as_object_mut().unwrap().entry("content").or_insert_with(|| json!([]));
                c.as_array_mut().unwrap().extend(lead);
            }
            None => blocks.push(json!({"type": "paragraph", "content": lead})),
        }
    }
    if blocks.is_empty() {
        blocks.push(json!({"type": "paragraph"}));
    }
    // Tables of contents written as a bare field over several paragraphs
    super::docx_toc::group_toc(&mut blocks, None);
    blocks
}

/// The document's default tab stop interval (w:settings/w:defaultTabStop), twips.
/// The Word version the file is laid out for (w:compat/w:compatSetting compatibilityMode):
/// 15 for Word 2013 and later; older modes place tables by their first cell's text.
fn compat_mode(pkg: &Package) -> Option<i64> {
    let name = pkg.related("/settings")?;
    let xml = pkg.part_str(&name)?;
    let tree = parse_tree(&xml).ok()?;
    let compat = tree.find("w:compat")?;
    compat.els().find(|e| e.name == "w:compatSetting" && e.attr("w:name") == Some("compatibilityMode")).and_then(|e| e.attr("w:val")).and_then(int)
}

fn default_tab(pkg: &Package) -> Option<i64> {
    let name = pkg.related("/settings")?;
    let xml = pkg.part_str(&name)?;
    let tree = parse_tree(&xml).ok()?;
    tree.find("w:defaultTabStop").and_then(|e| e.attr("w:val")).and_then(int).filter(|n| *n > 0)
}

/// Writes the default tab stop into the settings part when the document changed it.
fn set_default_tab(pkg: &mut Package, twips: i64) {
    if default_tab(pkg) == Some(twips) {
        return;
    }
    let Some(name) = pkg.related("/settings") else { return };
    let Some(xml) = pkg.part_str(&name) else { return };
    let el = format!("<w:defaultTabStop w:val=\"{twips}\"/>");
    let out = match xml.find("<w:defaultTabStop") {
        Some(a) => {
            let end = xml[a..].find("/>").map(|e| a + e + 2).unwrap_or(xml.len());
            format!("{}{el}{}", &xml[..a], &xml[end..])
        }
        // Early in w:settings: after the elements that precede it in the schema
        None => match xml.find("<w:characterSpacingControl").or_else(|| xml.find("<w:compat")).or_else(|| xml.find("</w:settings>")) {
            Some(i) => format!("{}{el}{}", &xml[..i], &xml[i..]),
            None => return,
        },
    };
    pkg.set_part(&name, out.into_bytes());
}

/// The content type of the main part in [Content_Types].xml.
fn types_of_main(types: &str, main: &str) -> String {
    parse_tree(types)
        .ok()
        .and_then(|t| {
            t.els()
                .flat_map(|e| e.els())
                .find(|o| o.name.ends_with("Override") && o.attr("PartName").map(|p| p.trim_start_matches('/')) == Some(main))
                .and_then(|o| o.attr("ContentType").map(String::from))
        })
        .unwrap_or_default()
}

/* ---------------------------------------------------------------- writing */

// Element order of run and paragraph properties (the schema's sequences: Word rejects
// files whose properties are out of order).
const RPR_ORDER: &[&str] = &[
    "w:rStyle", "w:rFonts", "w:b", "w:bCs", "w:i", "w:iCs", "w:caps", "w:smallCaps", "w:strike", "w:dstrike", "w:outline", "w:shadow", "w:emboss", "w:imprint", "w:noProof",
    "w:snapToGrid", "w:vanish", "w:webHidden", "w:color", "w:spacing", "w:w", "w:kern", "w:position", "w:sz", "w:szCs", "w:highlight", "w:u", "w:effect", "w:bdr", "w:shd",
    "w:fitText", "w:vertAlign", "w:rtl", "w:cs", "w:em", "w:lang", "w:eastAsianLayout", "w:specVanish", "w:oMath", "w:ins", "w:del", "w:moveFrom", "w:moveTo", "w:rPrChange",
];
const PPR_ORDER: &[&str] = &[
    "w:pStyle", "w:keepNext", "w:keepLines", "w:pageBreakBefore", "w:framePr", "w:widowControl", "w:numPr", "w:suppressLineNumbers", "w:pBdr", "w:shd", "w:tabs",
    "w:suppressAutoHyphens", "w:kinsoku", "w:wordWrap", "w:overflowPunct", "w:topLinePunct", "w:autoSpaceDE", "w:autoSpaceDN", "w:bidi", "w:adjustRightInd",
    "w:snapToGrid", "w:spacing", "w:ind", "w:contextualSpacing", "w:mirrorIndents", "w:suppressOverlap", "w:jc", "w:textDirection", "w:textAlignment",
    "w:textboxTightWrap", "w:outlineLvl", "w:divId", "w:cnfStyle", "w:rPr", "w:sectPr", "w:pPrChange",
];

/// Joins property elements in schema order; generated ones replace kept ones of the same name.
pub(super) fn ordered(order: &[&str], generated: Vec<(String, String)>, kept: &str) -> String {
    let mut all: Vec<(String, String)> = split_fragment(kept).into_iter().filter(|(n, _)| !generated.iter().any(|(g, _)| g == n)).collect();
    all.extend(generated);
    let rank = |n: &str| order.iter().position(|o| *o == n).unwrap_or(order.len() - 1);
    all.sort_by_key(|(n, _)| rank(n));
    all.into_iter().map(|(_, x)| x).collect()
}

/// Text escaped for an XML attribute value.
pub(super) fn escape_attr(v: &str) -> String {
    escape(v).into_owned()
}

pub(super) fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

/// A raw property element is kept when the user did not change what it says.
fn raw_if(attrs: &Value, check: impl Fn(&El) -> bool) -> Option<String> {
    let raw = attrs.get("raw").and_then(Value::as_str)?;
    let tree = parse_tree(raw).ok()?;
    let el = tree.els().next()?;
    check(el).then(|| raw.to_string())
}

pub(super) fn rpr_of(marks: &[Value]) -> String {
    let mut made: Vec<(String, String)> = Vec::new();
    let mut kept = String::new();
    for m in marks {
        let a = &m["attrs"];
        match s(m, "type") {
            t if TOGGLE_MARKS.iter().any(|(m, _)| *m == t) => {
                let el = TOGGLE_MARKS.iter().find(|(m, _)| *m == t).map(|(_, e)| *e).unwrap_or("w:b");
                let off = a.get("off").and_then(Value::as_bool).unwrap_or(false);
                made.push((el.into(), if off { format!("<{el} w:val=\"0\"/>") } else { format!("<{el}/>") }));
            }
            "cstyle" => made.push(("w:rStyle".into(), format!("<w:rStyle w:val=\"{}\"/>", escape(s(a, "id"))))),
            "underline" => {
                let style = s(a, "style");
                let color = a.get("color").and_then(Value::as_str);
                let raw = raw_if(a, |e| {
                    let v = e.attr("w:val").unwrap_or("single");
                    (v == style || !UNDERLINES.contains(&v)) && e.attr("w:color").map(|c| c.to_ascii_uppercase()).as_deref() == color.map(|c| c.to_ascii_uppercase()).as_deref()
                });
                let col = color.map(|c| format!(" w:color=\"{}\"", escape(c))).unwrap_or_default();
                made.push(("w:u".into(), raw.unwrap_or_else(|| format!("<w:u w:val=\"{}\"{col}/>", if style.is_empty() { "single" } else { style }))));
            }
            "shading" => {
                let fill = s(a, "fill");
                let raw = raw_if(a, |e| e.attr("w:fill").is_some_and(|f| f.eq_ignore_ascii_case(fill)));
                made.push(("w:shd".into(), raw.unwrap_or_else(|| format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{}\"/>", escape(fill)))));
            }
            "script" => made.push(("w:vertAlign".into(), format!("<w:vertAlign w:val=\"{}\"/>", if s(a, "v") == "sub" { "subscript" } else { "superscript" }))),
            "font" => {
                let fam = s(a, "family");
                let raw = raw_if(a, |e| e.qattr("w:ascii").or(e.qattr("w:hAnsi")).is_none_or(|f| f == fam));
                let f = escape(fam);
                made.push(("w:rFonts".into(), raw.unwrap_or_else(|| format!("<w:rFonts w:ascii=\"{f}\" w:hAnsi=\"{f}\" w:cs=\"{f}\"/>"))));
            }
            "size" => {
                let hp = (a["pt"].as_f64().unwrap_or(11.0) * 2.0).round() as i64;
                made.push(("w:sz".into(), format!("<w:sz w:val=\"{hp}\"/>")));
            }
            "color" => {
                let hex = s(a, "hex");
                let raw = raw_if(a, |e| e.attr("w:val").is_some_and(|v| v.eq_ignore_ascii_case(hex)));
                made.push(("w:color".into(), raw.unwrap_or_else(|| format!("<w:color w:val=\"{}\"/>", escape(hex)))));
            }
            "highlight" => made.push(("w:highlight".into(), format!("<w:highlight w:val=\"{}\"/>", escape(s(a, "color"))))),
            "rpr" => kept.push_str(s(a, "xml")),
            _ => {}
        }
    }
    let inner = ordered(RPR_ORDER, made, &kept);
    if inner.is_empty() { String::new() } else { format!("<w:rPr>{inner}</w:rPr>") }
}

/// Characters XML 1.0 cannot hold are dropped.
fn xml_text(t: &str) -> String {
    escape(&t.chars().filter(|c| !matches!(*c as u32, 0..=8 | 11 | 12 | 14..=31 | 0xFFFE | 0xFFFF)).collect::<String>()).into_owned()
}

fn run_xml(text: &str, rpr: &str) -> String {
    let mut out = format!("<w:r>{rpr}");
    let mut buf = String::new();
    let flush = |buf: &mut String, out: &mut String| {
        if !buf.is_empty() {
            out.push_str(&format!("<w:t xml:space=\"preserve\">{}</w:t>", xml_text(buf)));
            buf.clear();
        }
    };
    for c in text.chars() {
        match c {
            '\t' => {
                flush(&mut buf, &mut out);
                out.push_str("<w:tab/>");
            }
            '\n' => {
                flush(&mut buf, &mut out);
                out.push_str("<w:br/>");
            }
            '\u{2011}' => {
                flush(&mut buf, &mut out);
                out.push_str("<w:noBreakHyphen/>");
            }
            '\u{00AD}' => {
                flush(&mut buf, &mut out);
                out.push_str("<w:softHyphen/>");
            }
            '\r' => {}
            c => buf.push(c),
        }
    }
    flush(&mut buf, &mut out);
    out.push_str("</w:r>");
    out
}

/// Hyperlinks added in the editor that need a relationship.
pub(super) struct NewLinks {
    rels: Vec<(String, String)>, // (id, target)
    next: usize,
    /// Prefix of new ids, and the relationships already in the part (ids must not repeat).
    prefix: String,
    taken: String,
    /// Picture relationships of the part (stage 7g).
    images: super::docx_images::ImageRels,
}

impl NewLinks {
    /// `taken` is the part's relationships XML, `dir` its folder.
    pub(super) fn new(prefix: &str, taken: String, dir: &str) -> NewLinks {
        let images = super::docx_images::ImageRels::new(&taken, dir, &format!("{prefix}Img"));
        NewLinks { rels: Vec::new(), next: 0, prefix: prefix.to_string(), taken, images }
    }
    /// The new relationships, as XML elements.
    pub(super) fn rels_xml(&self) -> String {
        let mut x: String = self
            .rels
            .iter()
            .map(|(id, t)| format!("<Relationship Id=\"{id}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink\" Target=\"{}\" TargetMode=\"External\"/>", escape(t.as_str())))
            .collect();
        x.push_str(&self.images.xml());
        x
    }
}

fn link_of(marks: &[Value]) -> Option<&Value> {
    marks.iter().find(|m| s(m, "type") == "link")
}

fn inline_xml(content: &[Value], links: &mut NewLinks) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < content.len() {
        let marks = |n: &Value| n.get("marks").and_then(Value::as_array).cloned().unwrap_or_default();
        let m0 = marks(&content[i]);
        if let Some(link) = link_of(&m0).cloned() {
            // Consecutive nodes with the same link go inside one w:hyperlink
            let mut j = i;
            let mut inner = String::new();
            while j < content.len() && link_of(&marks(&content[j])) == Some(&link) {
                let rest: Vec<Value> = marks(&content[j]).into_iter().filter(|m| s(m, "type") != "link").collect();
                inner.push_str(&node_xml(&content[j], &rest, links));
                j += 1;
            }
            let a = &link["attrs"];
            let mut attrs = s(a, "xml").to_string();
            if attrs.trim().is_empty() {
                let href = s(a, "href");
                let tip = a.get("tooltip").and_then(Value::as_str).filter(|x| !x.is_empty()).map(|x| format!(" w:tooltip=\"{}\"", escape(x))).unwrap_or_default();
                attrs = if let Some(anchor) = href.strip_prefix('#') {
                    format!(" w:anchor=\"{}\"{tip} w:history=\"1\"", escape(anchor))
                } else {
                    let id = loop {
                        links.next += 1;
                        let id = format!("{}{}", links.prefix, links.next);
                        if !links.taken.contains(&format!("Id=\"{id}\"")) {
                            break id;
                        }
                    };
                    links.rels.push((id.clone(), href.to_string()));
                    format!(" r:id=\"{id}\"{tip} w:history=\"1\"")
                };
            }
            out.push_str(&format!("<w:hyperlink{attrs}>{inner}</w:hyperlink>"));
            i = j;
        } else {
            out.push_str(&node_xml(&content[i], &m0, links));
            i += 1;
        }
    }
    out
}

fn node_xml(n: &Value, marks: &[Value], links: &mut NewLinks) -> String {
    match s(n, "type") {
        "image" => super::docx_images::image_xml(&n["attrs"], &rpr_of(marks), &mut |m| links.images.id_for(m)),
        "text" => run_xml(s(n, "text"), &rpr_of(marks)),
        "hard_break" => format!("<w:r>{}<w:br/></w:r>", rpr_of(marks)),
        "page_break" => format!("<w:r>{}<w:br w:type=\"{}\"/></w:r>", rpr_of(marks), if s(&n["attrs"], "kind") == "column" { "column" } else { "page" }),
        "field" => super::docx_sections::field_xml_locked(s(&n["attrs"], "instr"), s(&n["attrs"], "result"), &rpr_of(marks), n["attrs"]["lock"].as_bool().unwrap_or(false)),
        "opaque" => s(&n["attrs"], "xml").to_string(),
        "note_ref" => {
            let a = &n["attrs"];
            let id = a.get("id").map(|x| x.as_str().map(str::to_string).unwrap_or_else(|| x.to_string())).unwrap_or_default();
            let el = if s(a, "kind") == "end" { "w:endnoteReference" } else { "w:footnoteReference" };
            let custom = if a["custom"].as_bool().unwrap_or(false) { " w:customMarkFollows=\"1\"" } else { "" };
            format!("<w:r>{}<{el}{custom} w:id=\"{}\"/></w:r>", rpr_of(marks), escape(&id))
        }
        "note_mark" => format!("<w:r>{}<{}/></w:r>", rpr_of(marks), if s(&n["attrs"], "kind") == "end" { "w:endnoteRef" } else { "w:footnoteRef" }),
        _ => String::new(),
    }
}

fn paragraph_xml(p: &Value, links: &mut NewLinks) -> String {
    let ppr = ppr_inner(&p["attrs"]);
    let content = p.get("content").and_then(Value::as_array).map(|c| inline_xml(c, links)).unwrap_or_default();
    if ppr.is_empty() { format!("<w:p>{content}</w:p>") } else { format!("<w:p><w:pPr>{ppr}</w:pPr>{content}</w:p>") }
}

/// The content of w:pPr for paragraph (or style) attributes.
pub(super) fn ppr_inner(a: &Value) -> String {
    let mut made: Vec<(String, String)> = Vec::new();
    let style = s(a, "style");
    if !style.is_empty() {
        made.push(("w:pStyle".into(), format!("<w:pStyle w:val=\"{}\"/>", escape(style))));
    }
    if let (Some(id), lvl) = (a.pointer("/num/id").and_then(Value::as_i64), a.pointer("/num/lvl").and_then(Value::as_i64).unwrap_or(0)) {
        made.push(("w:numPr".into(), format!("<w:numPr><w:ilvl w:val=\"{}\"/><w:numId w:val=\"{id}\"/></w:numPr>", lvl.clamp(0, 8))));
    }
    let num = |k: &str| a.get(k).and_then(Value::as_f64).map(|f| f.round() as i64);
    for (attr, el) in PARA_TOGGLES {
        if let Some(b) = a.get(attr).and_then(Value::as_bool) {
            made.push((el.into(), if b { format!("<{el}/>") } else { format!("<{el} w:val=\"0\"/>") }));
        }
    }
    match s(a, "align") {
        "left" => made.push(("w:jc".into(), "<w:jc w:val=\"left\"/>".into())),
        "center" => made.push(("w:jc".into(), "<w:jc w:val=\"center\"/>".into())),
        "right" => made.push(("w:jc".into(), "<w:jc w:val=\"right\"/>".into())),
        "justify" => made.push(("w:jc".into(), "<w:jc w:val=\"both\"/>".into())),
        _ => {}
    }
    // Indents: left, right, first line (positive) or hanging (negative)
    let mut ind = String::new();
    if let Some(n) = num("indent") {
        ind.push_str(&format!(" w:left=\"{n}\""));
    }
    if let Some(n) = num("right") {
        ind.push_str(&format!(" w:right=\"{n}\""));
    }
    match num("first") {
        Some(n) if n < 0 => ind.push_str(&format!(" w:hanging=\"{}\"", -n)),
        Some(n) => ind.push_str(&format!(" w:firstLine=\"{n}\"")),
        None => {}
    }
    ind.push_str(s(a, "ind"));
    if !ind.is_empty() {
        made.push(("w:ind".into(), format!("<w:ind{ind}/>")));
    }
    let mut spc = String::new();
    if let Some(n) = num("before") {
        spc.push_str(&format!(" w:before=\"{n}\""));
    }
    if let Some(b) = a.get("beforeAuto").and_then(Value::as_bool) {
        spc.push_str(&format!(" w:beforeAutospacing=\"{}\"", u8::from(b)));
    }
    if let Some(n) = num("after") {
        spc.push_str(&format!(" w:after=\"{n}\""));
    }
    if let Some(b) = a.get("afterAuto").and_then(Value::as_bool) {
        spc.push_str(&format!(" w:afterAutospacing=\"{}\"", u8::from(b)));
    }
    if let Some(n) = num("line") {
        let rule = match s(a, "lineRule") {
            "exact" => "exact",
            "atLeast" => "atLeast",
            _ => "auto",
        };
        spc.push_str(&format!(" w:line=\"{n}\" w:lineRule=\"{rule}\""));
    }
    spc.push_str(s(a, "spc"));
    if !spc.is_empty() {
        made.push(("w:spacing".into(), format!("<w:spacing{spc}/>")));
    }
    if let Some(tabs) = a.get("tabs").and_then(Value::as_array) {
        let mut sorted: Vec<&Value> = tabs.iter().collect();
        sorted.sort_by_key(|t| t["pos"].as_i64().unwrap_or(0));
        let inner: String = sorted
            .iter()
            .map(|t| {
                let leader = s(t, "leader");
                let leader = if leader.is_empty() || leader == "none" { String::new() } else { format!(" w:leader=\"{}\"", escape(leader)) };
                format!("<w:tab w:val=\"{}\"{leader} w:pos=\"{}\"/>", escape(if s(t, "val").is_empty() { "left" } else { s(t, "val") }), t["pos"].as_i64().unwrap_or(0))
            })
            .collect();
        if !inner.is_empty() {
            made.push(("w:tabs".into(), format!("<w:tabs>{inner}</w:tabs>")));
        }
    }
    if let Some(n) = num("outline") {
        made.push(("w:outlineLvl".into(), format!("<w:outlineLvl w:val=\"{n}\"/>")));
    }
    if let Some(sect) = a.get("sect").filter(|v| !v.is_null()) {
        made.push(("w:sectPr".into(), super::docx_sections::sect_xml(sect)));
    }
    ordered(PPR_ORDER, made, s(a, "ppr"))
}

fn blocks_xml(blocks: &[Value], links: &mut NewLinks) -> String {
    let mut body = String::new();
    let toc_id = |b: &Value| b.pointer("/attrs/toc/id").and_then(Value::as_str).map(str::to_string);
    let mut i = 0;
    while i < blocks.len() {
        let b = &blocks[i];
        i += 1;
        // The paragraphs of a table of contents go back inside their field
        if let Some(id) = toc_id(b) {
            let mut group = vec![(b.clone(), paragraph_xml(b, links))];
            while i < blocks.len() && toc_id(&blocks[i]).as_deref() == Some(id.as_str()) {
                group.push((blocks[i].clone(), paragraph_xml(&blocks[i], links)));
                i += 1;
            }
            body.push_str(&super::docx_toc::toc_xml(&group));
            continue;
        }
        match s(b, "type") {
            "paragraph" => body.push_str(&paragraph_xml(b, links)),
            "opaque_block" => body.push_str(s(&b["attrs"], "xml")),
            "table" => body.push_str(&super::docx_tables::table_xml(b, &mut |c: &[Value]| blocks_xml(c, links))),
            _ => {}
        }
    }
    body
}

fn document_xml(doc: &Value, pkg: &Package, links: &mut NewLinks) -> String {
    let body = blocks_xml(doc.get("content").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]), links);
    // The final section: the editor's object (stage 7e), else the file's
    let edited = doc.pointer("/attrs/sect").filter(|v| !v.is_null()).map(super::docx_sections::sect_xml);
    let sect = edited.as_deref().unwrap_or(if pkg.sect.is_empty() { BLANK_SECT } else { &pkg.sect });
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n{}{}<w:body>{body}{sect}</w:body></w:document>", pkg.root_tag, pkg.pre_body)
}

/// Counts for the document properties (PAG-IO-002: statistics updated on save).
#[derive(Default, Debug, PartialEq)]
pub struct Stats {
    pub words: usize,
    pub chars: usize,
    pub chars_spaces: usize,
    pub paragraphs: usize,
}

pub fn stats(doc: &Value) -> Stats {
    let text = to_text(doc, "\n");
    let mut st = Stats { words: text.split_whitespace().count(), ..Default::default() };
    st.chars = text.chars().filter(|c| !c.is_whitespace()).count();
    st.chars_spaces = text.chars().filter(|c| *c != '\n').count();
    st.paragraphs = text.lines().filter(|l| !l.trim().is_empty()).count();
    st
}

pub struct WriteInfo<'a> {
    pub author: &'a str,
    /// Target is .docm/.dotm: keep the macros and the macro-enabled content type.
    pub macro_enabled: bool,
    /// Target is a template (.dotx/.dotm).
    pub template: bool,
}

/// Removes self-closing tags `<tag …/>` for which `drop` is true.
fn drop_tags(xml: &str, tag: &str, drop: impl Fn(&str) -> bool) -> String {
    let open = format!("<{tag} ");
    let mut out = String::with_capacity(xml.len());
    let mut rest = xml;
    while let Some(i) = rest.find(&open) {
        out.push_str(&rest[..i]);
        let after = &rest[i..];
        let end = after.find("/>").map(|e| e + 2).unwrap_or(after.len());
        let t = &after[..end];
        if !drop(t) {
            out.push_str(t);
        }
        rest = &after[end..];
    }
    out.push_str(rest);
    out
}

/// Sets the content type of one part in [Content_Types].xml.
pub(super) fn set_override(types: &str, part: &str, content_type: &str) -> String {
    let needle = format!("PartName=\"/{part}\"");
    let mut found = false;
    let mut result = String::new();
    let mut rest = types;
    while let Some(i) = rest.find("<Override ") {
        result.push_str(&rest[..i]);
        let after = &rest[i..];
        let end = after.find("/>").map(|e| e + 2).unwrap_or(after.len());
        let t = &after[..end];
        if t.contains(&needle) {
            found = true;
            result.push_str(&format!("<Override PartName=\"/{part}\" ContentType=\"{content_type}\"/>"));
        } else {
            result.push_str(t);
        }
        rest = &after[end..];
    }
    result.push_str(rest);
    if !found {
        result = result.replace("</Types>", &format!("<Override PartName=\"/{part}\" ContentType=\"{content_type}\"/></Types>"));
    }
    result
}

fn replace_element(xml: &str, tag: &str, value: &str) -> String {
    let (open, close) = (format!("<{tag}>"), format!("</{tag}>"));
    if let (Some(a), Some(b)) = (xml.find(&open), xml.find(&close)) {
        if a < b {
            return format!("{}{open}{}{}", &xml[..a], escape(value), &xml[b..]);
        }
    }
    // <tag/> or a tag with attributes: replaced as a whole
    let empty = format!("<{tag}/>");
    if xml.contains(&empty) {
        return xml.replacen(&empty, &format!("{open}{}{close}", escape(value)), 1);
    }
    xml.to_string()
}

fn core_xml(old: Option<&str>, author: &str) -> String {
    let now = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    match old.filter(|o| o.contains("coreProperties")) {
        Some(o) => {
            let mut x = o.to_string();
            if x.contains("<cp:lastModifiedBy") {
                x = replace_element(&x, "cp:lastModifiedBy", author);
            } else {
                x = x.replace("</cp:coreProperties>", &format!("<cp:lastModifiedBy>{}</cp:lastModifiedBy></cp:coreProperties>", escape(author)));
            }
            if let (Some(a), Some(b)) = (x.find("<dcterms:modified"), x.find("</dcterms:modified>")) {
                x = format!("{}<dcterms:modified xsi:type=\"dcterms:W3CDTF\">{now}{}", &x[..a], &x[b..]);
            } else {
                x = x.replace("</cp:coreProperties>", &format!("<dcterms:modified xsi:type=\"dcterms:W3CDTF\">{now}</dcterms:modified></cp:coreProperties>"));
            }
            x
        }
        None => {
            let a = escape(author);
            format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:dcterms=\"http://purl.org/dc/terms/\" xmlns:dcmitype=\"http://purl.org/dc/dcmitype/\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\"><dc:creator>{a}</dc:creator><cp:lastModifiedBy>{a}</cp:lastModifiedBy><cp:revision>1</cp:revision><dcterms:created xsi:type=\"dcterms:W3CDTF\">{now}</dcterms:created><dcterms:modified xsi:type=\"dcterms:W3CDTF\">{now}</dcterms:modified></cp:coreProperties>"
            )
        }
    }
}

const MAIN_DOC: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml";
const MAIN_DOCM: &str = "application/vnd.ms-word.document.macroEnabled.main+xml";
const MAIN_DOTX: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.template.main+xml";
const MAIN_DOTM: &str = "application/vnd.ms-word.template.macroEnabledTemplate.main+xml";

/// The package to write: the kept parts with a new main document, properties and types.
pub fn build(doc: &Value, original: &Package, info: &WriteInfo) -> Package {
    let mut pkg = original.clone();
    let mut doc = doc.clone();
    let missing = super::docx_images::drop_missing(&mut doc, &|name| pkg.part(name).is_some());
    if missing > 0 {
        log::warn!("{missing} picture(s) left out of the file: their picture is not available");
    }
    super::docx_images::assign_ids(&mut doc);
    super::docx_notes::renumber(&mut doc);
    let doc = &doc;
    let taken = pkg.part_str(&pkg.main_rels()).unwrap_or_default();
    let main_dir = pkg.main.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default();
    let mut links = NewLinks::new("rIdScribe", taken, &main_dir);
    let main = document_xml(doc, &pkg, &mut links);
    let main_name = pkg.main.clone();
    pkg.set_part(&main_name, main.into_bytes());
    if let Some(tab) = doc.pointer("/attrs/tab").and_then(Value::as_i64).filter(|t| *t > 0) {
        set_default_tab(&mut pkg, tab);
    }
    // Styles and lists changed in the editor (PAG-STY, PAG-LST)
    super::docx_styles::write_styles(&mut pkg, doc.pointer("/attrs/styles"));
    super::docx_styles::write_numbering(&mut pkg, doc.pointer("/attrs/numbering"));
    // Headers, footers and the odd/even setting (PAG-LAY-010)
    let root_tag = if pkg.root_tag.is_empty() { ROOT_TAG.to_string() } else { pkg.root_tag.clone() };
    super::docx_sections::write_parts(&mut pkg, original, doc.pointer("/attrs/hf"), &root_tag, |blocks, prefix, taken, dir| {
        let mut l = NewLinks::new(prefix, taken.to_string(), dir);
        let x = blocks_xml(blocks, &mut l);
        (x, l.rels_xml())
    });
    // Footnotes and endnotes (PAG-REF-004)
    super::docx_notes::write_notes(&mut pkg, original, doc, &root_tag, |blocks, prefix, taken, dir| {
        let mut l = NewLinks::new(prefix, taken.to_string(), dir);
        let x = blocks_xml(blocks, &mut l);
        (x, l.rels_xml())
    });
    if let Some(b) = doc.pointer("/attrs/evenOdd").and_then(Value::as_bool) {
        super::docx_sections::set_even_odd(&mut pkg, b);
    }

    // New hyperlink relationships
    let rels_name = pkg.main_rels();
    let add = links.rels_xml();
    if !add.is_empty() {
        let mut rels = pkg.part_str(&rels_name).unwrap_or_else(|| BLANK_DOC_RELS.replace("<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/><Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/settings\" Target=\"settings.xml\"/>", ""));
        rels = rels.replace("</Relationships>", &format!("{add}</Relationships>"));
        pkg.set_part(&rels_name, rels.into_bytes());
    }

    let mut types = pkg.part_str("[Content_Types].xml").unwrap_or_else(|| BLANK_TYPES.to_string());
    // Macros: kept byte for byte in .docm/.dotm, dropped otherwise (PAG-IO-005)
    if !info.macro_enabled && pkg.has_macros() {
        pkg.parts.retain(|(n, _)| !(n.ends_with("vbaProject.bin") || n.ends_with("vbaData.xml") || n.ends_with("vbaProject.bin.rels")));
        if let Some(r) = pkg.part_str(&rels_name) {
            let r = drop_tags(&r, "Relationship", |t| t.contains("/vbaProject\"") || t.contains("/wordVbaData\""));
            pkg.set_part(&rels_name, r.into_bytes());
        }
        types = drop_tags(&types, "Override", |t| t.contains("vbaData") || t.contains("vbaProject"));
        types = drop_tags(&types, "Default", |t| t.contains("vbaProject"));
        log::info!("macros removed: saved as a document without macros");
    }
    // Signatures stop being valid once the content changes: they are removed (PAG-IO-003).
    if pkg.is_signed() {
        pkg.parts.retain(|(n, _)| !n.starts_with("_xmlsignatures/"));
        if let Some(r) = pkg.part_str("_rels/.rels") {
            pkg.set_part("_rels/.rels", drop_tags(&r, "Relationship", |t| t.contains("_xmlsignatures")).into_bytes());
        }
        types = drop_tags(&types, "Override", |t| t.contains("_xmlsignatures"));
        types = drop_tags(&types, "Default", |t| t.contains("digital-signature"));
    }
    let ct = match (info.template, info.macro_enabled && pkg.has_macros()) {
        (false, false) => MAIN_DOC,
        (false, true) => MAIN_DOCM,
        (true, false) => MAIN_DOTX,
        (true, true) => MAIN_DOTM,
    };
    types = set_override(&types, &main_name, ct);

    // Properties: author and date of this save, statistics
    let core_name = "docProps/core.xml";
    let old_core = pkg.part_str(core_name);
    pkg.set_part(core_name, core_xml(old_core.as_deref().filter(|s| !s.is_empty()), info.author).into_bytes());
    if !types.contains("/docProps/core.xml") {
        types = set_override(&types, core_name, "application/vnd.openxmlformats-package.core-properties+xml");
    }
    if let Some(root) = pkg.part_str("_rels/.rels") {
        if !root.contains("docProps/core.xml") {
            let r = root.replace("</Relationships>", "<Relationship Id=\"rIdScribeCore\" Type=\"http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties\" Target=\"docProps/core.xml\"/></Relationships>");
            pkg.set_part("_rels/.rels", r.into_bytes());
        }
    }
    if let Some(app) = pkg.part_str("docProps/app.xml") {
        let st = stats(doc);
        let mut a = app;
        for (tag, v) in [("Words", st.words), ("Characters", st.chars), ("CharactersWithSpaces", st.chars_spaces), ("Paragraphs", st.paragraphs)] {
            a = replace_element(&a, tag, &v.to_string());
        }
        pkg.set_part("docProps/app.xml", a.into_bytes());
    }
    // Picture parts: every extension has a content type (PAG-IMG-001)
    types = super::docx_images::ensure_types(&types, &pkg.parts);
    pkg.set_part("[Content_Types].xml", types.into_bytes());
    pkg
}

/// Writes the package to `target` ([Content_Types].xml first, as some readers expect).
pub fn write_package(target: &Path, pkg: &Package) -> Result<(), String> {
    let file = std::fs::File::create(target).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut order: Vec<&(String, Vec<u8>)> = pkg.parts.iter().collect();
    order.sort_by_key(|(n, _)| n != "[Content_Types].xml");
    for (name, bytes) in order {
        zip.start_file(name.as_str(), opts).map_err(|e| e.to_string())?;
        zip.write_all(bytes).map_err(|e| e.to_string())?;
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(())
}

/* ---------------------------------------------------------------- plain text */

/// Visible text of the document: paragraphs separated by `eol`, line breaks as `eol` too;
/// table rows as lines with the cells separated by tabs.
pub fn to_text(doc: &Value, eol: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    blocks_text(doc.get("content").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]), eol, &mut out);
    out.join(eol)
}

fn blocks_text(blocks: &[Value], eol: &str, out: &mut Vec<String>) {
    for b in blocks {
        match s(b, "type") {
            "paragraph" => {
                let mut line = String::new();
                for n in b.get("content").and_then(Value::as_array).into_iter().flatten() {
                    match s(n, "type") {
                        "text" => line.push_str(s(n, "text")),
                        "hard_break" => line.push_str(eol),
                        "page_break" => line.push_str(eol),
                        "field" => line.push_str(s(&n["attrs"], "result")),
                        "opaque" if s(&n["attrs"], "kind") != "deletion" && !HIDDEN.contains(&s(&n["attrs"], "kind")) => line.push_str(s(&n["attrs"], "text")),
                        _ => {}
                    }
                }
                out.push(line.replace('\u{2011}', "-").replace('\u{00AD}', ""));
            }
            "table" => {
                for r in b.get("content").and_then(Value::as_array).into_iter().flatten() {
                    let cells: Vec<String> = r
                        .get("content")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .map(|c| {
                            let mut inner = Vec::new();
                            blocks_text(c.get("content").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]), " ", &mut inner);
                            inner.join(" ")
                        })
                        .collect();
                    out.push(cells.join("\t"));
                }
            }
            "opaque_block" => {
                let a = &b["attrs"];
                match a["rows"].as_array() {
                    Some(rows) => {
                        for r in rows {
                            out.push(r.as_array().map(|c| c.iter().map(|x| x.as_str().unwrap_or("").replace('\n', " ")).collect::<Vec<_>>().join("\t")).unwrap_or_default());
                        }
                    }
                    None => out.extend(s(a, "text").lines().map(String::from)),
                }
            }
            _ => {}
        }
    }
}

/// Does the document hold anything that plain text would lose?
pub fn has_formatting(doc: &Value) -> bool {
    doc.get("content").and_then(Value::as_array).into_iter().flatten().any(|b| {
        if s(b, "type") != "paragraph" {
            return true;
        }
        let a = &b["attrs"];
        let plain = |k: &str| a[k].is_null() || a[k] == json!(0) || (k == "style" && matches!(a[k].as_str(), Some("Normal" | "Standard")));
        if PARA_ATTRS.iter().any(|k| !plain(k)) {
            return true;
        }
        b.get("content").and_then(Value::as_array).into_iter().flatten().any(|n| matches!(s(n, "type"), "opaque" | "page_break" | "field") || n.get("marks").and_then(Value::as_array).is_some_and(|m| !m.is_empty()))
    })
}

/// Decodes text: byte order marks (UTF-8, UTF-16) and valid UTF-8 are recognised; otherwise
/// `encoding` must say how ("windows-1252" or "ibm850"), and None is returned without it.
pub fn decode_text(bytes: &[u8], encoding: Option<&str>) -> Option<(String, &'static str)> {
    if let Some(b) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return Some((String::from_utf8_lossy(b).into_owned(), "UTF-8"));
    }
    let utf16 = |b: &[u8], le: bool| -> String {
        let units: Vec<u16> = b.chunks_exact(2).map(|c| if le { u16::from_le_bytes([c[0], c[1]]) } else { u16::from_be_bytes([c[0], c[1]]) }).collect();
        String::from_utf16_lossy(&units)
    };
    if let Some(b) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        return Some((utf16(b, true), "UTF-16 LE"));
    }
    if let Some(b) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        return Some((utf16(b, false), "UTF-16 BE"));
    }
    match encoding {
        Some("windows-1252") => Some((super::csv::decode(bytes).0, "Windows-1252")),
        Some("ibm850") => Some((bytes.iter().map(|&b| if b < 0x80 { b as char } else { CP850[(b - 0x80) as usize] }).collect(), "MS-DOS (850)")),
        Some(_) => Some((String::from_utf8_lossy(bytes).into_owned(), "UTF-8")),
        None => std::str::from_utf8(bytes).ok().map(|s| (s.to_string(), "UTF-8")),
    }
}

const CP850: [char; 128] = [
    'Ç', 'ü', 'é', 'â', 'ä', 'à', 'å', 'ç', 'ê', 'ë', 'è', 'ï', 'î', 'ì', 'Ä', 'Å', 'É', 'æ', 'Æ', 'ô', 'ö', 'ò', 'û', 'ù', 'ÿ', 'Ö', 'Ü', 'ø', '£', 'Ø', '×', 'ƒ',
    'á', 'í', 'ó', 'ú', 'ñ', 'Ñ', 'ª', 'º', '¿', '®', '¬', '½', '¼', '¡', '«', '»', '░', '▒', '▓', '│', '┤', 'Á', 'Â', 'À', '©', '╣', '║', '╗', '╝', '¢', '¥', '┐',
    '└', '┴', '┬', '├', '─', '┼', 'ã', 'Ã', '╚', '╔', '╩', '╦', '╠', '═', '╬', '¤', 'ð', 'Ð', 'Ê', 'Ë', 'È', 'ı', 'Í', 'Î', 'Ï', '┘', '┌', '█', '▄', '¦', 'Ì', '▀',
    'Ó', 'ß', 'Ô', 'Ò', 'õ', 'Õ', 'µ', 'þ', 'Þ', 'Ú', 'Û', 'Ù', 'ý', 'Ý', '¯', '´', '\u{AD}', '±', '‗', '¾', '¶', '§', '÷', '¸', '°', '¨', '·', '¹', '³', '²', '■', '\u{A0}',
];

/// Plain text → document (each line a paragraph), with the new-document defaults.
pub fn text_doc(text: &str) -> Value {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let blocks: Vec<Value> = text
        .split('\n')
        .map(|line| {
            let clean: String = line.chars().filter(|c| *c == '\t' || !c.is_control()).collect();
            if clean.is_empty() { json!({"type": "paragraph"}) } else { json!({"type": "paragraph", "content": [{"type": "text", "text": clean}]}) }
        })
        .collect();
    json!({"type": "doc", "attrs": {"font": "Calibri", "size": 11.0, "after": 160, "line": 259}, "content": blocks})
}

/* ---------------------------------------------------------------- tests */

#[cfg(test)]
mod tests {
    use super::*;

    fn package_with(body: &str) -> Package {
        let mut p = Package::blank();
        let doc = format!("<?xml version=\"1.0\"?>{ROOT_TAG}<w:body>{body}<w:sectPr><w:pgSz w:w=\"12240\" w:h=\"15840\"/></w:sectPr></w:body></w:document>");
        p.set_part("word/document.xml", doc.into_bytes());
        p
    }

    fn roundtrip(body: &str) -> (Loaded, String) {
        let loaded = read_package(package_with(body)).unwrap();
        let out = build(&loaded.doc, &loaded.package, &WriteInfo { author: "Test", macro_enabled: false, template: false });
        let xml = String::from_utf8(out.part("word/document.xml").unwrap().to_vec()).unwrap();
        (loaded, xml)
    }

    #[test]
    fn headers_footers_sections_page_fields_and_breaks() {
        let mut p = package_with(r#"<w:p><w:pPr><w:sectPr><w:headerReference w:type="default" r:id="rIdH1"/><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1417" w:right="1134" w:bottom="1134" w:left="1134" w:header="708" w:footer="708" w:gutter="0"/><w:titlePg/></w:sectPr></w:pPr><w:r><w:t>Uno</w:t></w:r><w:r><w:br w:type="page"/></w:r><w:r><w:t>Due</w:t></w:r></w:p>"#);
        let rels = p.part_str("word/_rels/document.xml.rels").unwrap().replace("</Relationships>", r#"<Relationship Id="rIdH1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/header" Target="header1.xml"/></Relationships>"#);
        p.set_part("word/_rels/document.xml.rels", rels.into_bytes());
        p.set_part("word/header1.xml", br#"<?xml version="1.0"?><w:hdr xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><w:p><w:r><w:t xml:space="preserve">Pagina </w:t></w:r><w:fldSimple w:instr=" PAGE "><w:r><w:t>1</w:t></w:r></w:fldSimple></w:p></w:hdr>"#.to_vec());
        let l = read_package(p).unwrap();
        let para = &l.doc["content"][0];
        assert_eq!(para["content"][1]["type"], "page_break");
        assert_eq!(para["attrs"]["sect"]["titlePg"], true);
        assert_eq!(para["attrs"]["sect"]["hdr"]["default"], "rIdH1");
        assert_eq!(l.doc["attrs"]["sect"]["w"], 12240, "final section from the body");
        let h = &l.doc["attrs"]["hf"]["rIdH1"];
        assert_eq!(h["kind"], "header");
        assert_eq!(h["part"], "word/header1.xml");
        assert_eq!(h["content"][0]["content"][1]["type"], "field");
        assert_eq!(h["content"][0]["content"][1]["attrs"]["instr"], "PAGE");
        assert!(l.notes.preserved.get("field").is_none());
        // Unchanged: every part as it was
        let info = WriteInfo { author: "Test", macro_enabled: false, template: false };
        let out = build(&l.doc, &l.package, &info);
        assert_eq!(out.part("word/header1.xml"), l.package.part("word/header1.xml"));
        let xml = String::from_utf8(out.part("word/document.xml").unwrap().to_vec()).unwrap();
        assert!(xml.contains(r#"<w:r><w:br w:type="page"/></w:r>"#), "{xml}");
        assert!(xml.contains(r#"<w:titlePg/></w:sectPr>"#));
        // Edited header, a new footer, a changed section, odd and even pages
        let mut doc = l.doc.clone();
        doc["attrs"]["hf"]["rIdH1"]["changed"] = json!(true);
        doc["attrs"]["hf"]["rIdH1"]["content"][0]["content"][0]["text"] = json!("Pag. ");
        doc["attrs"]["hf"]["rIdScribeF1"] = json!({"kind": "footer", "changed": true, "content": [{"type": "paragraph", "attrs": {"align": "center"}, "content": [{"type": "field", "attrs": {"instr": "NUMPAGES", "result": "2"}}]}]});
        doc["attrs"]["sect"]["changed"] = json!(true);
        doc["attrs"]["sect"]["ftr"] = json!({"default": "rIdScribeF1"});
        doc["attrs"]["evenOdd"] = json!(true);
        let out = build(&doc, &l.package, &info);
        let h1 = String::from_utf8(out.part("word/header1.xml").unwrap().to_vec()).unwrap();
        assert!(h1.contains("Pag. ") && h1.contains("<w:instrText xml:space=\"preserve\"> PAGE </w:instrText>"), "{h1}");
        assert!(h1.contains("xmlns:r="), "original root kept");
        let f1 = String::from_utf8(out.part("word/footer1.xml").expect("new footer part").to_vec()).unwrap();
        assert!(f1.starts_with("<?xml") && f1.contains("<w:ftr ") && f1.contains("NUMPAGES") && f1.contains("<w:jc w:val=\"center\"/>"), "{f1}");
        let rels = out.part_str("word/_rels/document.xml.rels").unwrap();
        assert!(rels.contains(r#"Id="rIdScribeF1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/footer" Target="footer1.xml""#), "{rels}");
        assert!(out.part_str("[Content_Types].xml").unwrap().contains("/word/footer1.xml"));
        let xml = String::from_utf8(out.part("word/document.xml").unwrap().to_vec()).unwrap();
        assert!(xml.contains(r#"<w:footerReference w:type="default" r:id="rIdScribeF1"/>"#), "{xml}");
        assert!(out.part_str("word/settings.xml").unwrap().contains("<w:evenAndOddHeaders/>"));
        // And it all reads back
        let again = read_package(out).unwrap();
        assert_eq!(again.doc["attrs"]["hf"]["rIdScribeF1"]["content"][0]["content"][0]["attrs"]["instr"], "NUMPAGES");
        assert_eq!(again.doc["attrs"]["evenOdd"], true);
    }

    #[test]
    fn reads_runs_marks_and_paragraphs() {
        let body = r#"<w:p><w:pPr><w:pStyle w:val="Title"/><w:jc w:val="center"/><w:ind w:left="720" w:hanging="360"/></w:pPr><w:r><w:rPr><w:b/><w:sz w:val="28"/><w:color w:val="C00000"/><w:lang w:val="it-IT"/></w:rPr><w:t xml:space="preserve">Ciao </w:t></w:r><w:r><w:t>mondo</w:t><w:tab/><w:t>a&amp;b</w:t><w:br/></w:r></w:p>"#;
        let (l, _) = roundtrip(body);
        let p = &l.doc["content"][0];
        assert_eq!(p["attrs"]["align"], "center");
        assert_eq!(p["attrs"]["indent"], 720);
        assert_eq!(p["attrs"]["first"], -360);
        assert_eq!(p["attrs"]["ind"], Value::Null);
        assert_eq!(p["attrs"]["ppr"], Value::Null);
        assert_eq!(p["attrs"]["style"], "Title");
        assert_eq!(p["content"][0]["text"], "Ciao ");
        let marks: Vec<&str> = p["content"][0]["marks"].as_array().unwrap().iter().map(|m| m["type"].as_str().unwrap()).collect();
        assert_eq!(marks, ["bold", "size", "color", "rpr"]);
        assert_eq!(p["content"][1]["text"], "mondo\ta&b");
        assert_eq!(p["content"][2]["type"], "hard_break");
        assert_eq!(l.package.sect, "<w:sectPr><w:pgSz w:w=\"12240\" w:h=\"15840\"/></w:sectPr>");
    }

    #[test]
    fn writes_properties_in_schema_order_and_keeps_unknown_ones() {
        let body = r#"<w:p><w:pPr><w:spacing w:after="0"/><w:jc w:val="both"/><w:pStyle w:val="Body"/></w:pPr><w:r><w:rPr><w:lang w:val="it-IT"/><w:i/><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="MS Mincho"/></w:rPr><w:t>x</w:t></w:r></w:p>"#;
        let (_, xml) = roundtrip(body);
        assert!(xml.contains(r#"<w:pPr><w:pStyle w:val="Body"/><w:spacing w:after="0"/><w:jc w:val="both"/></w:pPr>"#), "{xml}");
        assert!(xml.contains(r#"<w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="MS Mincho"/><w:i/><w:lang w:val="it-IT"/></w:rPr>"#), "{xml}");
        assert!(xml.contains("<w:sectPr><w:pgSz w:w=\"12240\" w:h=\"15840\"/></w:sectPr></w:body>"));
    }

    #[test]
    fn keeps_tables_pictures_fields_bookmarks_and_links() {
        let tbl = r#"<w:tbl><w:tblPr/><w:tr><w:tc><w:p><w:r><w:t>A1</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>B1</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#;
        let p = r#"<w:p><w:bookmarkStart w:id="0" w:name="x"/><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> DATE </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>3</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r><w:bookmarkEnd w:id="0"/><w:hyperlink r:id="rId9" w:history="1"><w:r><w:rPr><w:rStyle w:val="Hyperlink"/></w:rPr><w:t>sito</w:t></w:r></w:hyperlink><w:r><w:drawing><wp:inline/></w:drawing></w:r></w:p>"#;
        let (l, xml) = roundtrip(&format!("{tbl}{p}"));
        assert_eq!(l.notes.preserved.get("table"), None, "tables are editable (7f)");
        assert_eq!(l.notes.preserved.get("field"), None, "simple fields are editable (7h)");
        assert_eq!(l.doc["content"][1]["content"][1]["type"], "field");
        assert_eq!(l.notes.preserved.get("image"), Some(&1));
        assert_eq!(l.doc["content"][0]["type"], "table");
        assert!(xml.contains("<w:tc><w:tcPr><w:tcW w:w=\"1134\" w:type=\"dxa\"/></w:tcPr><w:p><w:r><w:t xml:space=\"preserve\">A1</w:t></w:r></w:p></w:tc>"), "{xml}");
        assert!(xml.contains(r#"<w:bookmarkStart w:id="0" w:name="x"/><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> DATE </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>3</w:t></w:r>"#), "{xml}");
        assert!(xml.contains(r#"<w:hyperlink r:id="rId9" w:history="1"><w:r><w:rPr><w:rStyle w:val="Hyperlink"/></w:rPr><w:t xml:space="preserve">sito</w:t></w:r></w:hyperlink>"#), "{xml}");
        assert!(xml.contains("<w:r><w:drawing><wp:inline/></w:drawing></w:r>"));
    }

    #[test]
    fn body_level_markers_move_into_the_next_paragraph() {
        let (l, xml) = roundtrip(r#"<w:bookmarkStart w:id="1" w:name="_GoBack"/><w:p><w:r><w:t>x</w:t></w:r></w:p><w:bookmarkEnd w:id="1"/>"#);
        assert_eq!(l.doc["content"].as_array().unwrap().len(), 1);
        assert!(xml.contains(r#"<w:p><w:bookmarkStart w:id="1" w:name="_GoBack"/><w:r><w:t xml:space="preserve">x</w:t></w:r><w:bookmarkEnd w:id="1"/></w:p>"#), "{xml}");
    }

    #[test]
    fn edited_marks_replace_kept_raw_properties() {
        let mut doc = json!({"type": "doc", "content": [{"type": "paragraph", "attrs": {}, "content": [
            {"type": "text", "text": "a", "marks": [{"type": "font", "attrs": {"family": "Cambria", "raw": "<w:rFonts w:ascii=\"Arial\" w:hAnsi=\"Arial\"/>"}}, {"type": "rpr", "attrs": {"xml": "<w:b w:val=\"0\"/><w:szCs w:val=\"20\"/>"}}, {"type": "bold"}]},
            {"type": "text", "text": "b", "marks": [{"type": "link", "attrs": {"href": "https://example.org/?a=1&b=2", "xml": ""}}]},
        ]}]});
        doc["attrs"] = json!({});
        let out = build(&doc, &Package::blank(), &WriteInfo { author: "T", macro_enabled: false, template: false });
        let xml = String::from_utf8(out.part("word/document.xml").unwrap().to_vec()).unwrap();
        assert!(xml.contains(r#"<w:rPr><w:rFonts w:ascii="Cambria" w:hAnsi="Cambria" w:cs="Cambria"/><w:b/><w:szCs w:val="20"/></w:rPr>"#), "{xml}");
        assert!(xml.contains(r#"<w:hyperlink r:id="rIdScribe1" w:history="1">"#));
        let rels = String::from_utf8(out.part("word/_rels/document.xml.rels").unwrap().to_vec()).unwrap();
        assert!(rels.contains(r#"Target="https://example.org/?a=1&amp;b=2" TargetMode="External""#), "{rels}");
    }

    #[test]
    fn macros_are_kept_in_docm_and_dropped_in_docx() {
        let mut p = package_with("<w:p/>");
        p.set_part("word/vbaProject.bin", vec![1, 2, 3]);
        let rels = String::from_utf8(p.part("word/_rels/document.xml.rels").unwrap().to_vec()).unwrap().replace("</Relationships>", "<Relationship Id=\"rId9\" Type=\"http://schemas.microsoft.com/office/2006/relationships/vbaProject\" Target=\"vbaProject.bin\"/></Relationships>");
        p.set_part("word/_rels/document.xml.rels", rels.into_bytes());
        let l = read_package(p).unwrap();
        assert!(l.notes.macros);
        let keep = build(&l.doc, &l.package, &WriteInfo { author: "T", macro_enabled: true, template: false });
        assert!(keep.part("word/vbaProject.bin").is_some());
        assert!(String::from_utf8_lossy(keep.part("[Content_Types].xml").unwrap()).contains(MAIN_DOCM));
        let drop = build(&l.doc, &l.package, &WriteInfo { author: "T", macro_enabled: false, template: false });
        assert!(drop.part("word/vbaProject.bin").is_none());
        assert!(!String::from_utf8_lossy(drop.part("word/_rels/document.xml.rels").unwrap()).contains("vbaProject"));
        assert!(String::from_utf8_lossy(drop.part("[Content_Types].xml").unwrap()).contains(MAIN_DOC));
    }

    #[test]
    fn links_with_tooltips_and_bookmarks_round_trip() {
        let link = |href: &str, tip: Option<&str>| json!([{"type": "link", "attrs": {"href": href, "xml": null, "tooltip": tip}}]);
        let doc = json!({"type": "doc", "attrs": {}, "content": [{"type": "paragraph", "content": [
            {"type": "opaque", "attrs": {"xml": "<w:bookmarkStart w:id=\"7\" w:name=\"Inizio\"/>", "kind": "bookmark", "text": ""}},
            {"type": "text", "text": "Sito", "marks": link("https://example.org/a?b=1&c=2", Some("Vai \"là\""))},
            {"type": "opaque", "attrs": {"xml": "<w:bookmarkEnd w:id=\"7\"/>", "kind": "bookmark", "text": ""}},
            {"type": "text", "text": " e "},
            {"type": "text", "text": "su", "marks": link("#Inizio", None)}
        ]}]});
        let pkg = build(&doc, &Package::blank(), &WriteInfo { author: "t", macro_enabled: false, template: false });
        let dir = std::env::temp_dir().join(format!("anacleth-links-{}.docx", std::process::id()));
        write_package(&dir, &pkg).unwrap();
        let back = read(&dir).unwrap();
        let _ = std::fs::remove_file(&dir);
        let c = &back.doc["content"][0]["content"];
        let marks_of = |i: usize| c[i]["marks"][0]["attrs"].clone();
        let texts: Vec<&str> = c.as_array().unwrap().iter().map(|n| n["text"].as_str().unwrap_or("·")).collect();
        let i_site = texts.iter().position(|t| *t == "Sito").unwrap();
        let i_su = texts.iter().position(|t| *t == "su").unwrap();
        assert_eq!(marks_of(i_site)["href"], "https://example.org/a?b=1&c=2");
        assert_eq!(marks_of(i_site)["tooltip"], "Vai \"là\"");
        assert_eq!(marks_of(i_su)["href"], "#Inizio");
        assert!(back.doc.to_string().contains("w:name=\\\"Inizio\\\""), "{}", back.doc);
    }

    #[test]
    fn new_picture_is_written_with_its_part_and_read_back() {
        let mut base = Package::blank();
        base.set_part("word/media/scribe1.png", b"\x89PNG\r\n\x1a\nfake".to_vec());
        let doc = json!({"type": "doc", "attrs": {}, "content": [{"type": "paragraph", "content": [
            {"type": "text", "text": "Prima "},
            {"type": "image", "attrs": {"media": "word/media/scribe1.png", "cx": 952500, "cy": 476250, "wrap": "square", "posH": {"rel": "margin", "align": "right", "off": null}, "posV": {"rel": "paragraph", "align": null, "off": 0}, "descr": "Prova"}}
        ]}]});
        let pkg = build(&doc, &base, &WriteInfo { author: "t", macro_enabled: false, template: false });
        let rels = pkg.part_str("word/_rels/document.xml.rels").unwrap();
        assert!(rels.contains("relationships/image\" Target=\"media/scribe1.png\""), "{rels}");
        assert!(pkg.part_str("[Content_Types].xml").unwrap().contains("Extension=\"png\""));
        let dir = std::env::temp_dir().join(format!("anacleth-img-{}.docx", std::process::id()));
        write_package(&dir, &pkg).unwrap();
        let back = read(&dir).unwrap();
        let _ = std::fs::remove_file(&dir);
        // A picture without its part is left out (no broken relationship)
        let mut doc2 = doc.clone();
        doc2["content"][0]["content"].as_array_mut().unwrap().push(json!({"type": "image", "attrs": {"media": "word/media/elsewhere.png", "cx": 1, "cy": 1}}));
        let p2 = build(&doc2, &base, &WriteInfo { author: "t", macro_enabled: false, template: false });
        assert!(!p2.part_str("word/_rels/document.xml.rels").unwrap().contains("elsewhere"));
        // The floating picture went to the start of its paragraph
        let img = &back.doc["content"][0]["content"][0];
        assert_eq!(img["type"], "image", "{}", back.doc);
        assert_eq!(img["attrs"]["media"], "word/media/scribe1.png");
        assert_eq!(img["attrs"]["wrap"], "square");
        assert_eq!(img["attrs"]["descr"], "Prova");
        assert!(img["attrs"]["docId"].as_i64().unwrap() > 0);
    }

    #[test]
    fn blank_document_writes_a_complete_package_and_reads_back() {
        let doc = text_doc("Prima riga\n\tseconda");
        let dir = std::env::temp_dir().join(format!("anacleth-docx-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("nuovo.docx");
        let pkg = build(&doc, &Package::blank(), &WriteInfo { author: "Prova", macro_enabled: false, template: false });
        write_package(&path, &pkg).unwrap();
        let back = read(&path).unwrap();
        assert_eq!(to_text(&back.doc, "\n"), "Prima riga\n\tseconda");
        assert_eq!(back.doc["attrs"]["font"], "Calibri");
        assert_eq!(back.doc["attrs"]["size"], 11.0);
        let core = back.package.part_str("docProps/core.xml").unwrap();
        assert!(core.contains("<dc:creator>Prova</dc:creator>"));
        let app = back.package.part_str("docProps/app.xml").unwrap();
        assert!(app.contains("<Words>3</Words>"), "{app}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn paragraph_properties_round_trip() {
        let body = r#"<w:p><w:pPr><w:keepNext/><w:widowControl w:val="0"/><w:tabs><w:tab w:val="right" w:leader="dot" w:pos="9000"/><w:tab w:val="decimal" w:pos="4000"/></w:tabs><w:spacing w:before="120" w:after="0" w:line="360" w:lineRule="auto" w:beforeLines="10"/><w:ind w:left="567" w:right="284" w:firstLine="425"/><w:contextualSpacing/><w:jc w:val="left"/><w:outlineLvl w:val="1"/></w:pPr><w:r><w:rPr><w:caps/><w:dstrike/><w:shd w:val="clear" w:color="auto" w:fill="FFF2CC"/><w:u w:val="single" w:color="FF0000"/></w:rPr><w:t>x</w:t></w:r></w:p>"#;
        let (l, xml) = roundtrip(body);
        let a = &l.doc["content"][0]["attrs"];
        assert_eq!((a["keepNext"].clone(), a["widowControl"].clone(), a["contextual"].clone()), (json!(true), json!(false), json!(true)));
        assert_eq!((a["before"].clone(), a["after"].clone(), a["line"].clone(), a["lineRule"].clone()), (json!(120), json!(0), json!(360), json!("auto")));
        assert_eq!((a["indent"].clone(), a["right"].clone(), a["first"].clone()), (json!(567), json!(284), json!(425)));
        assert_eq!(a["tabs"][0], json!({"pos": 9000, "val": "right", "leader": "dot"}));
        assert_eq!((a["align"].clone(), a["outline"].clone(), a["spc"].clone()), (json!("left"), json!(1), json!(" w:beforeLines=\"10\"")));
        let m: Vec<&str> = l.doc["content"][0]["content"][0]["marks"].as_array().unwrap().iter().map(|m| m["type"].as_str().unwrap()).collect();
        assert_eq!(m, ["caps", "dstrike", "shading", "underline"]);
        assert!(xml.contains(r#"<w:pPr><w:keepNext/><w:widowControl w:val="0"/><w:tabs><w:tab w:val="decimal" w:pos="4000"/><w:tab w:val="right" w:leader="dot" w:pos="9000"/></w:tabs><w:spacing w:before="120" w:after="0" w:line="360" w:lineRule="auto" w:beforeLines="10"/><w:ind w:left="567" w:right="284" w:firstLine="425"/><w:contextualSpacing/><w:jc w:val="left"/><w:outlineLvl w:val="1"/></w:pPr>"#), "{xml}");
        assert!(xml.contains(r#"<w:rPr><w:caps/><w:dstrike/><w:u w:val="single" w:color="FF0000"/><w:shd w:val="clear" w:color="auto" w:fill="FFF2CC"/></w:rPr>"#), "{xml}");
    }

    #[test]
    fn default_tab_stop_is_read_and_written() {
        let l = read_package(package_with("<w:p/>")).unwrap();
        assert_eq!(l.doc["attrs"]["tab"], 709);
        let mut doc = l.doc.clone();
        doc["attrs"]["tab"] = json!(567);
        let out = build(&doc, &l.package, &WriteInfo { author: "T", macro_enabled: false, template: false });
        let settings = String::from_utf8_lossy(out.part("word/settings.xml").unwrap()).into_owned();
        assert!(settings.contains(r#"<w:defaultTabStop w:val="567"/><w:characterSpacingControl"#), "{settings}");
    }

    #[test]
    fn decodes_text_encodings() {
        assert_eq!(decode_text(b"\xEF\xBB\xBFciao", None).unwrap().0, "ciao");
        assert_eq!(decode_text(&[0xFF, 0xFE, b'h', 0, b'i', 0], None).unwrap().0, "hi");
        assert!(decode_text(b"caff\xE8", None).is_none());
        assert_eq!(decode_text(b"caff\xE8", Some("windows-1252")).unwrap().0, "caffè");
        assert_eq!(decode_text(b"caff\x8A", Some("ibm850")).unwrap().0, "caffè");
    }

    #[test]
    fn theme_fonts_and_defaults() {
        let mut p = package_with("<w:p/>");
        p.set_part("word/styles.xml", br#"<w:styles xmlns:w="x"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:asciiTheme="minorHAnsi" w:hAnsiTheme="minorHAnsi"/><w:sz w:val="24"/></w:rPr></w:rPrDefault></w:docDefaults></w:styles>"#.to_vec());
        p.set_part("word/theme/theme1.xml", br#"<a:theme xmlns:a="y"><a:themeElements><a:fontScheme><a:majorFont><a:latin typeface="Aptos Display"/></a:majorFont><a:minorFont><a:latin typeface="Aptos"/></a:minorFont></a:fontScheme></a:themeElements></a:theme>"#.to_vec());
        let rels = String::from_utf8(p.part("word/_rels/document.xml.rels").unwrap().to_vec()).unwrap().replace("</Relationships>", "<Relationship Id=\"rId8\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme\" Target=\"theme/theme1.xml\"/></Relationships>");
        p.set_part("word/_rels/document.xml.rels", rels.into_bytes());
        let l = read_package(p).unwrap();
        assert_eq!(l.doc["attrs"]["font"], "Aptos");
        assert_eq!(l.doc["attrs"]["size"], 12.0);
        assert_eq!(l.doc["attrs"]["line"], 240);
    }
}

/// Round trip of a real file, for checks with other programs:
/// `ANACLETH_DOCX_IN=a.docx ANACLETH_DOCX_OUT=b.docx cargo test docx_external -- --ignored`
#[cfg(test)]
mod external {
    use super::*;

    #[test]
    #[ignore]
    fn docx_external_roundtrip() {
        let input = std::env::var("ANACLETH_DOCX_IN").expect("ANACLETH_DOCX_IN");
        let output = std::env::var("ANACLETH_DOCX_OUT").expect("ANACLETH_DOCX_OUT");
        if input.ends_with(".json") {
            // A document as the editor sends it, written into a new package (or into the
            // package of ANACLETH_DOCX_BASE, the file it was opened from)
            let doc: Value = serde_json::from_str(&std::fs::read_to_string(&input).unwrap()).unwrap();
            let base = std::env::var("ANACLETH_DOCX_BASE").ok().map(|b| read(Path::new(&b)).unwrap().package).unwrap_or_else(Package::blank);
            let pkg = build(&doc, &base, &WriteInfo { author: "Anacleth test", macro_enabled: false, template: false });
            write_package(Path::new(&output), &pkg).unwrap();
            return;
        }
        let l = read(Path::new(&input)).unwrap();
        if let Ok(j) = std::env::var("ANACLETH_DOCX_JSON") {
            std::fs::write(j, serde_json::to_string(&l.doc).unwrap()).unwrap();
        }
        println!("kept: {:?}", l.notes);
        println!("text:\n{}", to_text(&l.doc, "\n"));
        let pkg = build(&l.doc, &l.package, &WriteInfo { author: "Anacleth test", macro_enabled: false, template: false });
        write_package(Path::new(&output), &pkg).unwrap();
        if let Ok(json) = std::env::var("ANACLETH_DOCX_JSON") {
            std::fs::write(json, l.doc.to_string()).unwrap();
        }
    }
}
