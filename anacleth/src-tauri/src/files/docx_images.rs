//! Pictures in Scribe documents (stage 7g, PAG-IMG-001/003/004/005/006/011).
//!
//! A `w:drawing` holding a picture (`pic:pic`) becomes an editable `image` node; its picture
//! lives in a package part ("word/media/image1.png") named by `media`. Other drawings (shapes,
//! charts, SmartArt, groups) stay opaque, shown at their size.
//!
//! The node keeps the parts of the XML it does not model as they were: the `a:graphic`
//! element (effects, outline, extensions) is patched where the user changed something (size,
//! rotation, flips, crop, the picture's relationship), the wrapper (`wp:inline` or
//! `wp:anchor`) is written from the attributes plus its kept children.
//!
//! Lengths in EMU (914400 per inch, 9525 per pixel at 96 ppi); rotation in 60000ths of a
//! degree; crop in thousandths of a percent.

use super::docx::{El, Node, Reading, escape_attr, resolve, s};
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};

const PIC_URI: &str = "http://schemas.openxmlformats.org/drawingml/2006/picture";
const A_NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const SVG_EXT: &str = "{96DAC541-7B7A-43D3-8B79-37D633B846F1}";
const SVG_NS: &str = "http://schemas.microsoft.com/office/drawing/2016/SVG/main";
const DECORATIVE_EXT: &str = "{C183D7F6-B498-43B3-948B-1728B52AA6E4}";
const DECORATIVE_NS: &str = "http://schemas.microsoft.com/office/drawing/2017/decorative";
pub const IMAGE_REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";

fn num(e: Option<&El>, key: &str) -> Option<i64> {
    e?.attr(key)?.trim().parse::<f64>().ok().map(|v| v as i64)
}

fn flag(v: Option<&str>) -> bool {
    matches!(v, Some("1" | "true" | "on"))
}

/// First descendant whose local name is `local` (any prefix).
fn find_local<'a>(e: &'a El, local: &str) -> Option<&'a El> {
    for k in e.els() {
        if k.name.rsplit(':').next() == Some(local) {
            return Some(k);
        }
        if let Some(f) = find_local(k, local) {
            return Some(f);
        }
    }
    None
}

fn own_text(e: &El) -> String {
    e.kids.iter().filter_map(|k| if let Node::Text(t) = k { Some(t.as_str()) } else { None }).collect()
}

fn position(p: Option<&El>) -> Value {
    let Some(p) = p else { return Value::Null };
    let align = p.child("wp:align").map(|a| own_text(a).trim().to_string()).filter(|a| !a.is_empty());
    let off = p.child("wp:posOffset").and_then(|o| own_text(o).trim().parse::<i64>().ok());
    json!({"rel": p.attr("relativeFrom").unwrap_or("column"), "align": align, "off": if align.is_some() { Value::Null } else { json!(off.unwrap_or(0)) }})
}

/// The picture of a `w:drawing`, or None when it is something else (kept opaque).
pub(super) fn read_drawing(d: &El, rd: &Reading) -> Option<Value> {
    let src = rd.src;
    let (wrapper, inline) = match (d.child("wp:inline"), d.child("wp:anchor")) {
        (Some(w), _) => (w, true),
        (None, Some(w)) => (w, false),
        _ => return None,
    };
    let graphic = wrapper.child("a:graphic")?;
    let data = graphic.child("a:graphicData")?;
    if data.attr("uri") != Some(PIC_URI) {
        return None;
    }
    let pic = data.child("pic:pic")?;
    let blip = pic.find("a:blip")?;
    let embed = blip.qattr("r:embed").or_else(|| blip.attr("embed"))?;
    let media = resolve(&rd.dir, rd.rels.get(embed)?);
    let svg = find_local(blip, "svgBlip").and_then(|b| b.qattr("r:embed").or_else(|| b.attr("embed"))).and_then(|id| rd.rels.get(id)).map(|t| resolve(&rd.dir, t));
    let extent = wrapper.child("wp:extent");
    let xfrm = pic.find("a:xfrm");
    let crop = pic.find("a:srcRect").map(|r| [num(Some(r), "l").unwrap_or(0), num(Some(r), "t").unwrap_or(0), num(Some(r), "r").unwrap_or(0), num(Some(r), "b").unwrap_or(0)]).filter(|c| c.iter().any(|v| *v != 0));
    let doc_pr = wrapper.child("wp:docPr");
    let doc_pr_kids: String = doc_pr.map(|p| p.els().map(|k| k.raw(src)).collect()).unwrap_or_default();
    let decorative = doc_pr.and_then(|p| find_local(p, "decorative")).is_some_and(|e| flag(e.attr("val")));
    let dist: Vec<i64> = ["distT", "distB", "distL", "distR"].iter().map(|k| num(Some(wrapper), k).unwrap_or(0)).collect();
    let mut attrs = json!({
        "media": media,
        "svg": svg,
        "cx": num(extent, "cx").unwrap_or(914400),
        "cy": num(extent, "cy").unwrap_or(914400),
        "wrap": "inline",
        "rot": num(xfrm, "rot").unwrap_or(0),
        "flipH": flag(xfrm.and_then(|x| x.attr("flipH"))),
        "flipV": flag(xfrm.and_then(|x| x.attr("flipV"))),
        "crop": crop,
        "descr": doc_pr.and_then(|p| p.attr("descr")).unwrap_or(""),
        "title": doc_pr.and_then(|p| p.attr("title")).unwrap_or(""),
        "name": doc_pr.and_then(|p| p.attr("name")).unwrap_or(""),
        "docId": num(doc_pr, "id"),
        "decorative": decorative,
        "dist": dist,
        "graphic": graphic.raw(src),
        "kept": {
            "docPr": doc_pr_kids,
            "hidden": doc_pr.and_then(|p| p.attr("hidden")),
            "frame": wrapper.child("wp:cNvGraphicFramePr").map(|f| f.raw(src)),
            "effect": wrapper.child("wp:effectExtent").map(|f| f.raw(src)),
        },
    });
    if !inline {
        let wrap_el = wrapper.els().find(|k| k.name.starts_with("wp:wrap"));
        let behind = flag(wrapper.attr("behindDoc"));
        let wrap = match wrap_el.map(|w| w.name.as_str()) {
            Some("wp:wrapSquare") => "square",
            Some("wp:wrapTight") => "tight",
            Some("wp:wrapThrough") => "through",
            Some("wp:wrapTopAndBottom") => "topBottom",
            _ if behind => "behind",
            _ => "front",
        };
        attrs["wrap"] = json!(wrap);
        attrs["side"] = json!(wrap_el.and_then(|w| w.attr("wrapText")).unwrap_or("bothSides"));
        attrs["posH"] = position(wrapper.child("wp:positionH"));
        attrs["posV"] = position(wrapper.child("wp:positionV"));
        const MODELED: [&str; 13] = ["wp:simplePos", "wp:positionH", "wp:positionV", "wp:extent", "wp:effectExtent", "wp:wrapNone", "wp:wrapSquare", "wp:wrapTight", "wp:wrapThrough", "wp:wrapTopAndBottom", "wp:docPr", "wp:cNvGraphicFramePr", "a:graphic"];
        let extra: String = wrapper.els().filter(|k| !MODELED.contains(&k.name.as_str())).map(|k| k.raw(src)).collect();
        let k = &mut attrs["kept"];
        k["relH"] = json!(num(Some(wrapper), "relativeHeight").unwrap_or(0));
        k["locked"] = json!(flag(wrapper.attr("locked")));
        k["layoutInCell"] = json!(wrapper.attr("layoutInCell").is_none_or(|v| flag(Some(v))));
        k["allowOverlap"] = json!(wrapper.attr("allowOverlap").is_none_or(|v| flag(Some(v))));
        k["poly"] = json!(wrap_el.and_then(|w| w.child("wp:wrapPolygon")).map(|p| p.raw(src)));
        k["extra"] = json!(extra);
    }
    Some(attrs)
}

/// Size of a drawing that is not a picture (EMU), for its place holder in the text.
pub(super) fn drawing_size(d: &El) -> Option<(i64, i64)> {
    let w = d.child("wp:inline")?;
    let e = w.child("wp:extent")?;
    Some((num(Some(e), "cx")?, num(Some(e), "cy")?))
}

/// An old-style (VML) picture: its size in EMU and its picture part, for display only.
pub(super) fn vml_picture(p: &El, rd: &Reading) -> Option<(i64, i64, Option<String>)> {
    let shape = find_local(p, "shape")?;
    let style = shape.attr("style")?;
    if style.contains("position:absolute") {
        return None;
    }
    let len = |key: &str| -> Option<i64> {
        let v = style.split(';').find_map(|kv| kv.split_once(':').filter(|(k, _)| k.trim() == key).map(|(_, v)| v.trim().to_string()))?;
        let (n, unit) = v.split_at(v.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(v.len()));
        let n: f64 = n.parse().ok()?;
        let emu = match unit {
            "pt" | "" => n * 12700.0,
            "in" => n * 914400.0,
            "cm" => n * 360000.0,
            "mm" => n * 36000.0,
            "px" => n * 9525.0,
            _ => return None,
        };
        Some(emu as i64)
    };
    let media = find_local(shape, "imagedata").and_then(|i| i.qattr("r:id").or_else(|| i.attr("id"))).and_then(|id| rd.rels.get(id)).map(|t| resolve(&rd.dir, t));
    Some((len("width")?, len("height")?, media))
}

/// Whether a picture wraps text and is placed from its paragraph (not from its line or
/// character): its anchor can be anywhere in the paragraph.
pub fn is_movable_float(n: &Value) -> bool {
    let a = &n["attrs"];
    n.get("type").and_then(Value::as_str) == Some("image")
        && matches!(s(a, "wrap"), "square" | "tight" | "through" | "topBottom")
        && a.pointer("/posV/rel").and_then(Value::as_str) != Some("line")
        && a.pointer("/posH/rel").and_then(Value::as_str) != Some("character")
}

/// Floating pictures go to the start of their paragraph: the text then wraps around them
/// from the paragraph's first line, as in Word (their position does not depend on where the
/// anchor is in the paragraph).
pub(super) fn floats_first(content: &mut Vec<Value>) {
    let mut floats = Vec::new();
    let mut i = 0;
    let mut before_text = true;
    while i < content.len() {
        if is_movable_float(&content[i]) {
            if before_text {
                i += 1;
                continue;
            }
            floats.push(content.remove(i));
        } else {
            before_text = false;
            i += 1;
        }
    }
    if floats.is_empty() {
        return;
    }
    let at = content.iter().take_while(|n| is_movable_float(n)).count();
    for (k, f) in floats.into_iter().enumerate() {
        content.insert(at + k, f);
    }
}

/* ---------------------------------------------------------------- writing */

/// A start tag with some attributes set (Some) or removed (None); `from` is where to start
/// looking for `<tag`. Returns the xml unchanged when the tag is not there.
fn patch_tag(xml: &str, tag: &str, from: usize, edits: &[(&str, Option<String>)]) -> String {
    let Some(start) = find_tag(xml, tag, from) else { return xml.to_string() };
    let Some(len) = xml[start..].find('>') else { return xml.to_string() };
    let end = start + len + 1;
    let inner = &xml[start + 1 + tag.len()..end - 1];
    let self_closing = inner.trim_end().ends_with('/');
    let body = inner.trim_end().trim_end_matches('/');
    let mut attrs: Vec<(String, String)> = Vec::new();
    let b = body.as_bytes();
    let mut i = 0;
    while i < b.len() {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let ns = i;
        while i < b.len() && b[i] != b'=' && !b[i].is_ascii_whitespace() {
            i += 1;
        }
        let name = body[ns..i].to_string();
        while i < b.len() && (b[i] == b'=' || b[i].is_ascii_whitespace()) {
            i += 1;
        }
        if i >= b.len() {
            break;
        }
        let q = b[i];
        i += 1;
        let vs = i;
        while i < b.len() && b[i] != q {
            i += 1;
        }
        attrs.push((name, body[vs..i.min(b.len())].to_string()));
        i += 1;
    }
    for (k, v) in edits {
        match v {
            Some(v) => match attrs.iter_mut().find(|(n, _)| n == k) {
                Some(a) => a.1 = escape_attr(v),
                None => attrs.push((k.to_string(), escape_attr(v))),
            },
            None => attrs.retain(|(n, _)| n != k),
        }
    }
    let attrs: String = attrs.iter().map(|(k, v)| format!(" {k}=\"{v}\"")).collect();
    format!("{}<{tag}{attrs}{}>{}", &xml[..start], if self_closing { "/" } else { "" }, &xml[end..])
}

fn find_tag(xml: &str, tag: &str, from: usize) -> Option<usize> {
    let pat = format!("<{tag}");
    let mut at = from;
    while let Some(i) = xml.get(at..)?.find(&pat) {
        let p = at + i;
        match xml.as_bytes().get(p + pat.len()) {
            Some(b' ' | b'\t' | b'\r' | b'\n' | b'/' | b'>') => return Some(p),
            _ => at = p + pat.len(),
        }
    }
    None
}

/// End of the element starting at `start` (after its end tag, or after `/>`).
fn element_end(xml: &str, tag: &str, start: usize) -> Option<usize> {
    let close = start + xml[start..].find('>')? + 1;
    if xml[..close].ends_with("/>") {
        return Some(close);
    }
    let end_tag = format!("</{tag}>");
    Some(close + xml[close..].find(&end_tag)? + end_tag.len())
}

fn crop_xml(a: &Value) -> String {
    match a.get("crop").and_then(Value::as_array) {
        Some(c) if c.iter().any(|v| v.as_i64().unwrap_or(0) != 0) => {
            let v = |i: usize| c.get(i).and_then(Value::as_i64).unwrap_or(0);
            let mut x = String::from("<a:srcRect");
            for (k, i) in [("l", 0), ("t", 1), ("r", 2), ("b", 3)] {
                if v(i) != 0 {
                    x.push_str(&format!(" {k}=\"{}\"", v(i)));
                }
            }
            x.push_str("/>");
            x
        }
        _ => String::new(),
    }
}

fn int(a: &Value, key: &str) -> i64 {
    a.get(key).and_then(|v| v.as_i64().or_else(|| v.as_f64().map(|f| f.round() as i64))).unwrap_or(0)
}

fn bool_of(a: &Value, key: &str) -> bool {
    a.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// The `a:graphic` element: the file's own, patched, or a new one.
fn graphic_xml(a: &Value, embed: &str, svg_embed: Option<&str>, id: i64) -> String {
    let (cx, cy, rot) = (int(a, "cx").max(1), int(a, "cy").max(1), int(a, "rot"));
    let flip = |k: &str| if bool_of(a, k) { Some("1".to_string()) } else { None };
    let rot_attr = if rot != 0 { Some(rot.to_string()) } else { None };
    let svg_ext = |id: &str| format!("<a:extLst><a:ext uri=\"{SVG_EXT}\"><asvg:svgBlip xmlns:asvg=\"{SVG_NS}\" r:embed=\"{id}\"/></a:ext></a:extLst>");
    let original = s(a, "graphic");
    if original.is_empty() {
        let blip = match svg_embed {
            Some(sid) => format!("<a:blip r:embed=\"{embed}\">{}</a:blip>", svg_ext(sid)),
            None => format!("<a:blip r:embed=\"{embed}\"/>"),
        };
        let mut xfrm = String::from("<a:xfrm");
        if let Some(r) = &rot_attr {
            xfrm.push_str(&format!(" rot=\"{r}\""));
        }
        for k in ["flipH", "flipV"] {
            if bool_of(a, k) {
                xfrm.push_str(&format!(" {k}=\"1\""));
            }
        }
        return format!(
            "<a:graphic xmlns:a=\"{A_NS}\"><a:graphicData uri=\"{PIC_URI}\"><pic:pic xmlns:pic=\"{PIC_URI}\"><pic:nvPicPr><pic:cNvPr id=\"{id}\" name=\"{}\" descr=\"{}\"/><pic:cNvPicPr><a:picLocks noChangeAspect=\"1\" noChangeArrowheads=\"1\"/></pic:cNvPicPr></pic:nvPicPr><pic:blipFill>{blip}{}<a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr bwMode=\"auto\">{xfrm}><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom><a:noFill/></pic:spPr></pic:pic></a:graphicData></a:graphic>",
            escape_attr(&name_of(a, id)),
            escape_attr(s(a, "descr")),
            crop_xml(a)
        );
    }
    let mut g = patch_tag(original, "a:blip", 0, &[("r:embed", Some(embed.to_string()))]);
    // The SVG picture: its relationship, added or dropped
    if let Some(sid) = svg_embed {
        if let Some(i) = g.find(":svgBlip") {
            let start = g[..i].rfind('<').unwrap_or(0);
            let tag = g[start + 1..i + ":svgBlip".len()].to_string();
            g = patch_tag(&g, &tag, start, &[("r:embed", Some(sid.to_string()))]);
        } else if let Some(b) = find_tag(&g, "a:blip", 0) {
            let close = b + g[b..].find('>').unwrap_or(0);
            if g[..close + 1].ends_with("/>") {
                g = format!("{}>{}</a:blip>{}", &g[..close - 1], svg_ext(sid), &g[close + 1..]);
            } else if let Some(e) = g[b..].find("</a:blip>") {
                g.insert_str(b + e, &svg_ext(sid));
            }
        }
    }
    // Crop: the srcRect after the blip
    if let Some(r) = find_tag(&g, "a:srcRect", 0) {
        if let Some(e) = element_end(&g, "a:srcRect", r) {
            g.replace_range(r..e, "");
        }
    }
    let crop = crop_xml(a);
    if !crop.is_empty() {
        if let Some(b) = find_tag(&g, "a:blip", 0).and_then(|b| element_end(&g, "a:blip", b)) {
            g.insert_str(b, &crop);
        }
    }
    if let Some(x) = find_tag(&g, "a:xfrm", 0) {
        g = patch_tag(&g, "a:xfrm", x, &[("rot", rot_attr), ("flipH", flip("flipH")), ("flipV", flip("flipV"))]);
        if let Some(e) = find_tag(&g, "a:ext", x) {
            g = patch_tag(&g, "a:ext", e, &[("cx", Some(cx.to_string())), ("cy", Some(cy.to_string()))]);
        }
    }
    if let Some(c) = find_tag(&g, "pic:cNvPr", 0) {
        let d = s(a, "descr");
        g = patch_tag(&g, "pic:cNvPr", c, &[("descr", if d.is_empty() || bool_of(a, "decorative") { None } else { Some(d.to_string()) })]);
    }
    g
}

fn name_of(a: &Value, id: i64) -> String {
    let n = s(a, "name");
    if n.is_empty() { format!("Immagine {id}") } else { n.to_string() }
}

/// `wp:docPr` with the description, the title and the decorative mark.
fn doc_pr_xml(a: &Value, id: i64) -> String {
    let kept = &a["kept"];
    let mut kids = s(kept, "docPr").to_string();
    // The decorative mark lives in an extension: drop the old one, add it when set
    if let Some(i) = kids.find(DECORATIVE_EXT) {
        if let (Some(st), Some(en)) = (kids[..i].rfind("<a:ext "), kids[i..].find("</a:ext>")) {
            kids.replace_range(st..i + en + "</a:ext>".len(), "");
        }
        if kids.contains("<a:extLst></a:extLst>") {
            kids = kids.replace("<a:extLst></a:extLst>", "");
        }
    }
    if bool_of(a, "decorative") {
        let ext = format!("<a:ext uri=\"{DECORATIVE_EXT}\"><adec:decorative xmlns:adec=\"{DECORATIVE_NS}\" val=\"1\"/></a:ext>");
        if let Some(i) = kids.find("</a:extLst>") {
            kids.insert_str(i, &ext);
        } else {
            kids.push_str(&format!("<a:extLst xmlns:a=\"{A_NS}\">{ext}</a:extLst>"));
        }
    }
    let mut x = format!("<wp:docPr id=\"{id}\" name=\"{}\"", escape_attr(&name_of(a, id)));
    for k in ["descr", "title"] {
        let v = s(a, k);
        if !v.is_empty() && !(k == "descr" && bool_of(a, "decorative")) {
            x.push_str(&format!(" {k}=\"{}\"", escape_attr(v)));
        }
    }
    if let Some(h) = kept.get("hidden").and_then(Value::as_str) {
        x.push_str(&format!(" hidden=\"{}\"", escape_attr(h)));
    }
    if kids.is_empty() { format!("{x}/>") } else { format!("{x}>{kids}</wp:docPr>") }
}

fn position_xml(tag: &str, p: &Value, default_rel: &str) -> String {
    let rel = p.get("rel").and_then(Value::as_str).unwrap_or(default_rel);
    let inner = match p.get("align").and_then(Value::as_str) {
        Some(al) => format!("<wp:align>{}</wp:align>", escape_attr(al)),
        None => format!("<wp:posOffset>{}</wp:posOffset>", int(p, "off")),
    };
    format!("<{tag} relativeFrom=\"{}\">{inner}</{tag}>", escape_attr(rel))
}

const FULL_POLYGON: &str = "<wp:wrapPolygon edited=\"0\"><wp:start x=\"0\" y=\"0\"/><wp:lineTo x=\"0\" y=\"21600\"/><wp:lineTo x=\"21600\" y=\"21600\"/><wp:lineTo x=\"21600\" y=\"0\"/><wp:lineTo x=\"0\" y=\"0\"/></wp:wrapPolygon>";

/// The run holding a picture. `rel` gives the relationship id of a picture part in the part
/// being written.
pub(super) fn image_xml(a: &Value, rpr: &str, rel: &mut dyn FnMut(&str) -> String) -> String {
    let media = s(a, "media");
    if media.is_empty() {
        return String::new();
    }
    let embed = rel(media);
    let svg = a.get("svg").and_then(Value::as_str).filter(|x| !x.is_empty()).map(|x| rel(x));
    let id = a.get("docId").and_then(Value::as_i64).unwrap_or(1);
    let graphic = graphic_xml(a, &embed, svg.as_deref(), id);
    let kept = &a["kept"];
    let (cx, cy) = (int(a, "cx").max(1), int(a, "cy").max(1));
    let dist = a.get("dist").and_then(Value::as_array).cloned().unwrap_or_default();
    let d = |i: usize| dist.get(i).and_then(Value::as_i64).unwrap_or(0);
    let effect = kept.get("effect").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| "<wp:effectExtent l=\"0\" t=\"0\" r=\"0\" b=\"0\"/>".into());
    let frame = kept
        .get("frame")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| format!("<wp:cNvGraphicFramePr><a:graphicFrameLocks xmlns:a=\"{A_NS}\" noChangeAspect=\"1\"/></wp:cNvGraphicFramePr>"));
    let doc_pr = doc_pr_xml(a, id);
    let wrap = s(a, "wrap");
    // A rotated picture in line takes the room of its turned rectangle (as Word writes it)
    let rot = int(a, "rot");
    let effect = if (wrap.is_empty() || wrap == "inline") && rot % 10800000 != 0 {
        let rad = (rot as f64 / 60000.0).to_radians();
        let (c, sn) = (rad.cos().abs(), rad.sin().abs());
        let (bw, bh) = (cx as f64 * c + cy as f64 * sn, cx as f64 * sn + cy as f64 * c);
        let (ex, ey) = (((bw - cx as f64) / 2.0).max(0.0) as i64, ((bh - cy as f64) / 2.0).max(0.0) as i64);
        format!("<wp:effectExtent l=\"{ex}\" t=\"{ey}\" r=\"{ex}\" b=\"{ey}\"/>")
    } else {
        effect
    };
    let body = if wrap.is_empty() || wrap == "inline" {
        format!("<wp:inline distT=\"{}\" distB=\"{}\" distL=\"{}\" distR=\"{}\"><wp:extent cx=\"{cx}\" cy=\"{cy}\"/>{effect}{doc_pr}{frame}{graphic}</wp:inline>", d(0), d(1), d(2), d(3))
    } else {
        let side = a.get("side").and_then(Value::as_str).unwrap_or("bothSides");
        let poly = kept.get("poly").and_then(Value::as_str).unwrap_or(FULL_POLYGON);
        let wrap_el = match wrap {
            "square" => format!("<wp:wrapSquare wrapText=\"{side}\"/>"),
            "tight" => format!("<wp:wrapTight wrapText=\"{side}\">{poly}</wp:wrapTight>"),
            "through" => format!("<wp:wrapThrough wrapText=\"{side}\">{poly}</wp:wrapThrough>"),
            "topBottom" => "<wp:wrapTopAndBottom/>".to_string(),
            _ => "<wp:wrapNone/>".to_string(),
        };
        let b01 = |b: bool| if b { "1" } else { "0" };
        let k = |key: &str, def: bool| kept.get(key).and_then(Value::as_bool).unwrap_or(def);
        let rel_h = kept.get("relH").and_then(Value::as_i64).unwrap_or(251659264);
        let null = Value::Null;
        let ph = a.get("posH").filter(|v| v.is_object()).unwrap_or(&null);
        let pv = a.get("posV").filter(|v| v.is_object()).unwrap_or(&null);
        format!(
            "<wp:anchor distT=\"{}\" distB=\"{}\" distL=\"{}\" distR=\"{}\" simplePos=\"0\" relativeHeight=\"{rel_h}\" behindDoc=\"{}\" locked=\"{}\" layoutInCell=\"{}\" allowOverlap=\"{}\"><wp:simplePos x=\"0\" y=\"0\"/>{}{}<wp:extent cx=\"{cx}\" cy=\"{cy}\"/>{effect}{wrap_el}{doc_pr}{frame}{graphic}{}</wp:anchor>",
            d(0),
            d(1),
            d(2),
            d(3),
            b01(wrap == "behind"),
            b01(k("locked", false)),
            b01(k("layoutInCell", true)),
            b01(k("allowOverlap", true)),
            position_xml("wp:positionH", ph, "column"),
            position_xml("wp:positionV", pv, "paragraph"),
            s(kept, "extra")
        )
    };
    format!("<w:r>{rpr}<w:drawing>{body}</w:drawing></w:r>")
}

/* ---------------------------------------------------------------- the package */

/// Picture relationships of one part: the ones it has (by target) and the new ones.
#[derive(Default)]
pub(super) struct ImageRels {
    dir: String,
    have: HashMap<String, String>, // media part → id
    pub added: Vec<(String, String)>, // (id, target relative to the part)
    taken: String,
    prefix: String,
    next: usize,
}

impl ImageRels {
    /// `rels` is the part's relationships XML (may be empty); `dir` the part's folder.
    pub(super) fn new(rels: &str, dir: &str, prefix: &str) -> ImageRels {
        let mut have = HashMap::new();
        if let Ok(t) = super::docx::parse_tree(rels) {
            for e in t.els().flat_map(|e| e.els()) {
                if e.attr("Type") == Some(IMAGE_REL) && e.attr("TargetMode") != Some("External") {
                    if let (Some(id), Some(target)) = (e.attr("Id"), e.attr("Target")) {
                        have.entry(resolve(dir, target)).or_insert_with(|| id.to_string());
                    }
                }
            }
        }
        ImageRels { dir: dir.to_string(), have, added: Vec::new(), taken: rels.to_string(), prefix: prefix.to_string(), next: 0 }
    }

    pub(super) fn id_for(&mut self, media: &str) -> String {
        if let Some(id) = self.have.get(media) {
            return id.clone();
        }
        let id = loop {
            self.next += 1;
            let id = format!("{}{}", self.prefix, self.next);
            if !self.taken.contains(&format!("Id=\"{id}\"")) {
                break id;
            }
        };
        let target = relative(&self.dir, media);
        self.added.push((id.clone(), target));
        self.have.insert(media.to_string(), id.clone());
        id
    }

    pub(super) fn xml(&self) -> String {
        self.added.iter().map(|(id, t)| format!("<Relationship Id=\"{id}\" Type=\"{IMAGE_REL}\" Target=\"{}\"/>", escape_attr(t))).collect()
    }
}

/// `media` ("word/media/a.png") as seen from a part in `dir` ("word") → "media/a.png".
fn relative(dir: &str, media: &str) -> String {
    if dir.is_empty() {
        return media.to_string();
    }
    match media.strip_prefix(&format!("{dir}/")) {
        Some(r) => r.to_string(),
        None => format!("/{media}"),
    }
}

pub fn content_type(ext: &str) -> Option<&'static str> {
    Some(match ext.to_ascii_lowercase().as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" | "jpe" => "image/jpeg",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "svg" => "image/svg+xml",
        "tif" | "tiff" => "image/tiff",
        "emf" => "image/x-emf",
        "wmf" => "image/x-wmf",
        "webp" => "image/webp",
        _ => return None,
    })
}

/// Content types for every picture extension of the package that has none.
pub(super) fn ensure_types(types: &str, parts: &[(String, Vec<u8>)]) -> String {
    let lower = types.to_ascii_lowercase();
    let mut add = BTreeSet::new();
    for (name, _) in parts {
        let Some((_, ext)) = name.rsplit_once('.') else { continue };
        let Some(ct) = content_type(ext) else { continue };
        if lower.contains(&format!("extension=\"{}\"", ext.to_ascii_lowercase())) || lower.contains(&format!("partname=\"/{}\"", name.to_ascii_lowercase())) {
            continue;
        }
        add.insert(format!("<Default Extension=\"{ext}\" ContentType=\"{ct}\"/>"));
    }
    if add.is_empty() {
        return types.to_string();
    }
    let add: String = add.into_iter().collect();
    // Defaults come before the overrides
    match types.find("<Override") {
        Some(i) => format!("{}{add}{}", &types[..i], &types[i..]),
        None => types.replace("</Types>", &format!("{add}</Types>")),
    }
}

/// Every picture node of the document (body and headers), for ids and parts.
fn each_image<'a>(v: &'a mut Value, f: &mut dyn FnMut(&mut Value)) {
    if v.get("type").and_then(Value::as_str) == Some("image") {
        f(v);
        return;
    }
    if let Some(c) = v.get_mut("content").and_then(Value::as_array_mut) {
        for k in c {
            each_image(k, f);
        }
    }
}

/// Gives every picture a drawing id no other drawing of the document uses (`wp:docPr/@id`).
pub fn assign_ids(doc: &mut Value) {
    let text = doc.to_string();
    // Ids written inside kept XML (shapes, charts)
    let mut used = BTreeSet::new();
    let pat = "docPr id=\\\"";
    let mut at = 0;
    while let Some(i) = text[at..].find(pat) {
        let st = at + i + pat.len();
        let n: String = text[st..].chars().take_while(char::is_ascii_digit).collect();
        if let Ok(n) = n.parse::<i64>() {
            used.insert(n);
        }
        at = st;
    }
    let mut next = used.iter().max().copied().unwrap_or(0).max(1);
    let mut mine = BTreeSet::new();
    let mut fix = |img: &mut Value| {
        let a = &mut img["attrs"];
        let id = a.get("docId").and_then(Value::as_i64);
        match id {
            Some(id) if id > 0 && !mine.contains(&id) => {
                mine.insert(id);
            }
            _ => {
                next += 1;
                while mine.contains(&next) {
                    next += 1;
                }
                mine.insert(next);
                a["docId"] = json!(next);
            }
        }
    };
    each_image(doc, &mut fix);
    if let Some(hf) = doc.pointer_mut("/attrs/hf").and_then(Value::as_object_mut) {
        for e in hf.values_mut() {
            each_image(e, &mut fix);
        }
    }
}

/// Pictures whose part is not in the package (pasted from another window) are left out of
/// the file, an SVG version without its part is dropped: a relationship to a missing part
/// makes the file unreadable for Word. Returns how many pictures were left out.
pub fn drop_missing(doc: &mut Value, exists: &dyn Fn(&str) -> bool) -> usize {
    fn walk(v: &mut Value, exists: &dyn Fn(&str) -> bool, n: &mut usize) {
        if let Some(c) = v.get_mut("content").and_then(Value::as_array_mut) {
            c.retain(|k| {
                let a = &k["attrs"];
                let gone = k.get("type").and_then(Value::as_str) == Some("image") && !exists(s(a, "media"));
                if gone {
                    *n += 1;
                }
                !gone
            });
            for k in c.iter_mut() {
                if k.get("type").and_then(Value::as_str) == Some("image") {
                    let svg = s(&k["attrs"], "svg").to_string();
                    if !svg.is_empty() && !exists(&svg) {
                        k["attrs"]["svg"] = Value::Null;
                    }
                }
                walk(k, exists, n);
            }
        }
    }
    let mut n = 0;
    walk(doc, exists, &mut n);
    if let Some(hf) = doc.pointer_mut("/attrs/hf").and_then(Value::as_object_mut) {
        for e in hf.values_mut() {
            walk(e, exists, &mut n);
        }
    }
    n
}

/// The picture parts a document refers to (media and SVG of every picture).
pub fn media_of(doc: &Value) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    fn walk(v: &Value, out: &mut BTreeSet<String>) {
        match v {
            Value::Object(m) => {
                if m.get("type").and_then(Value::as_str) == Some("image") {
                    for k in ["media", "svg"] {
                        if let Some(x) = m.get("attrs").and_then(|a| a.get(k)).and_then(Value::as_str).filter(|x| !x.is_empty()) {
                            out.insert(x.to_string());
                        }
                    }
                }
                for x in m.values() {
                    walk(x, out);
                }
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    walk(doc, &mut out);
    out
}

/* ---------------------------------------------------------------- picture files */

/// The kind of a picture from its first bytes: png, jpeg, gif, bmp, svg, webp, tiff, emf, wmf.
pub fn sniff(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("png");
    }
    if b.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("jpeg");
    }
    if b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a") {
        return Some("gif");
    }
    if b.starts_with(b"BM") && b.len() > 26 {
        return Some("bmp");
    }
    if b.len() > 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        return Some("webp");
    }
    if b.starts_with(b"II*\0") || b.starts_with(b"MM\0*") {
        return Some("tiff");
    }
    if b.len() > 44 && &b[40..44] == b" EMF" {
        return Some("emf");
    }
    if b.starts_with(&[0xD7, 0xCD, 0xC6, 0x9A]) {
        return Some("wmf");
    }
    let head = String::from_utf8_lossy(&b[..b.len().min(2048)]).to_ascii_lowercase();
    if head.contains("<svg") {
        return Some("svg");
    }
    None
}

/// Decodes base64 (standard alphabet, padding and whitespace allowed).
pub fn base64_decode(s: &str) -> Option<Vec<u8>> {
    let val = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => (c - b'A') as u32,
            b'a'..=b'z' => (c - b'a' + 26) as u32,
            b'0'..=b'9' => (c - b'0' + 52) as u32,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        })
    };
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut acc = 0u32;
    let mut bits = 0;
    for c in s.bytes() {
        if c == b'=' {
            break;
        }
        if c.is_ascii_whitespace() {
            continue;
        }
        acc = (acc << 6) | val(c)?;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::docx::parse_tree;

    const ANCHOR: &str = r#"<w:drawing><wp:anchor distT="0" distB="0" distL="114300" distR="114300" simplePos="0" relativeHeight="251658240" behindDoc="0" locked="0" layoutInCell="1" allowOverlap="1"><wp:simplePos x="0" y="0"/><wp:positionH relativeFrom="margin"><wp:align>right</wp:align></wp:positionH><wp:positionV relativeFrom="paragraph"><wp:posOffset>127000</wp:posOffset></wp:positionV><wp:extent cx="1905000" cy="952500"/><wp:effectExtent l="0" t="0" r="0" b="0"/><wp:wrapSquare wrapText="bothSides"/><wp:docPr id="7" name="Logo" descr="Il logo"/><wp:cNvGraphicFramePr/><a:graphic xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:nvPicPr><pic:cNvPr id="0" name="x.png"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed="rId5"><a:extLst><a:ext uri="{28A0092B-C50C-407E-A947-70E740481C1C}"><a14:useLocalDpi xmlns:a14="http://schemas.microsoft.com/office/drawing/2010/main" val="0"/></a:ext></a:extLst></a:blip><a:srcRect l="10000"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm rot="5400000"><a:off x="0" y="0"/><a:ext cx="1905000" cy="952500"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:ln w="12700"><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill></a:ln></pic:spPr></pic:pic></a:graphicData></a:graphic><wp14:sizeRelH relativeFrom="page"><wp14:pctWidth>0</wp14:pctWidth></wp14:sizeRelH></wp:anchor></w:drawing>"#;

    fn reading(src: &str) -> Reading<'_> {
        let mut rels = HashMap::new();
        rels.insert("rId5".to_string(), "media/image1.png".to_string());
        Reading { src, theme: super::super::docx::Theme { minor: "Calibri".into(), major: "Calibri".into() }, rels, notes: Default::default(), dir: "word".into() }
    }

    #[test]
    fn reads_a_floating_picture() {
        let t = parse_tree(ANCHOR).unwrap();
        let d = t.els().next().unwrap();
        let a = read_drawing(d, &reading(ANCHOR)).unwrap();
        assert_eq!(a["media"], "word/media/image1.png");
        assert_eq!(a["wrap"], "square");
        assert_eq!(a["posH"]["align"], "right");
        assert_eq!(a["posV"]["off"], 127000);
        assert_eq!(a["rot"], 5400000);
        assert_eq!(a["crop"][0], 10000);
        assert_eq!(a["descr"], "Il logo");
        assert!(s(&a["kept"], "extra").contains("sizeRelH"));
    }

    #[test]
    fn writes_changes_and_keeps_the_rest() {
        let t = parse_tree(ANCHOR).unwrap();
        let d = t.els().next().unwrap();
        let mut a = read_drawing(d, &reading(ANCHOR)).unwrap();
        a["cx"] = json!(952500);
        a["rot"] = json!(0);
        a["flipH"] = json!(true);
        a["crop"] = Value::Null;
        a["wrap"] = json!("behind");
        a["decorative"] = json!(true);
        let x = image_xml(&a, "", &mut |m| if m == "word/media/image1.png" { "rId5".into() } else { "rIdX".into() });
        assert!(x.contains("behindDoc=\"1\"") && x.contains("<wp:wrapNone/>"), "{x}");
        assert!(x.contains("<a:ext cx=\"952500\" cy=\"952500\"/>"), "{x}");
        assert!(x.contains("<a:xfrm flipH=\"1\">"), "{x}");
        assert!(!x.contains("srcRect"), "{x}");
        assert!(x.contains("a14:useLocalDpi") && x.contains("<a:ln w=\"12700\">") && x.contains("sizeRelH"), "{x}");
        assert!(x.contains("adec:decorative") && !x.contains("descr=\"Il logo\""), "{x}");
        assert!(parse_tree(&format!("<w:p xmlns:w=\"w\" xmlns:wp=\"wp\" xmlns:r=\"r\" xmlns:wp14=\"x\">{x}</w:p>")).is_ok());
    }

    #[test]
    fn new_picture_and_relationships() {
        let a = json!({"media": "word/media/scribe1.png", "svg": "word/media/scribe2.svg", "cx": 952500, "cy": 476250, "wrap": "inline", "docId": 3, "descr": "a < b"});
        let mut rels = ImageRels::new("<Relationships><Relationship Id=\"rId1\" Type=\"x\" Target=\"styles.xml\"/></Relationships>", "word", "rIdScribeImg");
        let x = image_xml(&a, "", &mut |m| rels.id_for(m));
        assert!(x.contains("<wp:inline") && x.contains("r:embed=\"rIdScribeImg1\"") && x.contains("svgBlip") && x.contains("r:embed=\"rIdScribeImg2\""), "{x}");
        assert!(x.contains("descr=\"a &lt; b\""), "{x}");
        assert_eq!(rels.added, vec![("rIdScribeImg1".to_string(), "media/scribe1.png".to_string()), ("rIdScribeImg2".to_string(), "media/scribe2.svg".to_string())]);
        let types = ensure_types("<Types><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/a\"/></Types>", &[("word/media/scribe1.png".into(), vec![]), ("word/media/scribe2.svg".into(), vec![])]);
        assert!(types.contains("Extension=\"png\"") && types.contains("Extension=\"svg\"") && types.find("png").unwrap() < types.find("<Override").unwrap());
    }

    #[test]
    fn floating_pictures_move_to_the_paragraph_start() {
        let f = |w: &str| json!({"type": "image", "attrs": {"wrap": w, "posV": {"rel": "paragraph"}}});
        let mut c = vec![json!({"type": "text", "text": "a"}), f("square"), json!({"type": "text", "text": "b"}), f("inline"), f("behind")];
        floats_first(&mut c);
        assert_eq!(c[0]["attrs"]["wrap"], "square");
        assert_eq!(c[1]["text"], "a");
        assert_eq!(c[3]["attrs"]["wrap"], "inline");
    }

    #[test]
    fn ids_are_unique_and_pictures_sniffed() {
        let mut doc = json!({"type": "doc", "attrs": {"hf": {"rId9": {"content": [{"type": "paragraph", "content": [{"type": "image", "attrs": {"docId": 4}}]}]}}}, "content": [{"type": "paragraph", "content": [{"type": "image", "attrs": {"docId": 4}}, {"type": "image", "attrs": {"docId": null}}, {"type": "opaque", "attrs": {"xml": "<wp:docPr id=\"40\"/>"}}]}]});
        assign_ids(&mut doc);
        let ids: Vec<i64> = [doc.pointer("/content/0/content/0/attrs/docId"), doc.pointer("/content/0/content/1/attrs/docId"), doc.pointer("/attrs/hf/rId9/content/0/content/0/attrs/docId")].iter().map(|v| v.unwrap().as_i64().unwrap()).collect();
        assert_eq!(ids[0], 4);
        assert!(ids[1] > 40 && ids[2] > 40 && ids[1] != ids[2], "{ids:?}");
        assert_eq!(sniff(b"\x89PNG\r\n\x1a\nxxxx"), Some("png"));
        assert_eq!(sniff(b"<?xml version=\"1.0\"?><svg xmlns=\"x\"/>"), Some("svg"));
        assert_eq!(base64_decode("aGVsbG8="), Some(b"hello".to_vec()));
    }
}
