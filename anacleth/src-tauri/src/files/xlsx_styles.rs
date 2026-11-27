//! `xl/styles.xml`: number formats, fonts, fills, borders and alignment (GRD-FMT-001/003/
//! 005/006/007), read into per-cell [`Style`]s and written back as deduplicated tables.
//! Theme and palette colors are resolved to RGB when reading (theme from
//! `xl/theme/theme1.xml`, else the reference's default theme).

use crate::engine::condfmt::CfFormat;
use crate::engine::numfmt;
use crate::engine::style::{Edge, Style};
use quick_xml::Reader;
use quick_xml::escape::escape;
use quick_xml::events::{BytesStart, Event};
use std::collections::HashMap;

/// One cellXfs entry, resolved.
#[derive(Clone, Debug, Default)]
pub struct XfInfo {
    pub num_fmt: u32,
    pub style: Style,
    /// Carries formatting this version drops (pattern or gradient fills, diagonal borders,
    /// rotation, shrink to fit, protection, …).
    pub unsupported: bool,
}

#[derive(Debug, Default)]
pub struct StyleTable {
    pub custom_fmts: HashMap<u32, String>,
    pub xfs: Vec<XfInfo>,
    pub default_font: Option<(String, f64)>,
    /// Differential formats of conditional formatting rules, by dxfId.
    pub dxfs: Vec<CfFormat>,
}

impl StyleTable {
    /// The non-General number format of a cellXfs index.
    pub fn format_of(&self, xf: usize) -> Option<String> {
        let id = self.xfs.get(xf)?.num_fmt;
        let code = self.custom_fmts.get(&id).cloned().or_else(|| numfmt::builtin(id).map(String::from))?;
        if numfmt::is_general(&code) { None } else { Some(code) }
    }
    pub fn style_of(&self, xf: usize) -> Option<Style> {
        self.xfs.get(xf).map(|x| x.style.clone()).filter(|s| !s.is_default())
    }
    pub fn unsupported(&self, xf: usize) -> bool {
        self.xfs.get(xf).is_some_and(|x| x.unsupported)
    }
}

/// Default theme of the reference (Office 2013+), in theme index order after the
/// SpreadsheetML swap: lt1, dk1, lt2, dk2, accent1..6, hlink, folHlink.
const DEFAULT_THEME: [&str; 12] = [
    "FFFFFF", "000000", "E7E6E6", "44546A", "4472C4", "ED7D31", "A5A5A5", "FFC000", "5B9BD5", "70AD47", "0563C1", "954F72",
];

/// The legacy 64-color palette (`indexed` colors).
const PALETTE: [&str; 64] = [
    "000000", "FFFFFF", "FF0000", "00FF00", "0000FF", "FFFF00", "FF00FF", "00FFFF", "000000", "FFFFFF", "FF0000", "00FF00",
    "0000FF", "FFFF00", "FF00FF", "00FFFF", "800000", "008000", "000080", "808000", "800080", "008080", "C0C0C0", "808080",
    "9999FF", "993366", "FFFFCC", "CCFFFF", "660066", "FF8080", "0066CC", "CCCCFF", "000080", "FF00FF", "FFFF00", "00FFFF",
    "800080", "800000", "008080", "0000FF", "00CCFF", "CCFFFF", "CCFFCC", "FFFF99", "99CCFF", "FF99CC", "CC99FF", "FFCC99",
    "3366FF", "33CCCC", "99CC00", "FFCC00", "FF9900", "FF6600", "666699", "969696", "003366", "339966", "003300", "333300",
    "993300", "993366", "333399", "333333",
];

fn attr(e: &BytesStart, key: &str) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|a| a.key.local_name().as_ref() == key)
        .and_then(|a| a.normalized_value(quick_xml::XmlVersion::default()).ok().map(|v| v.into_owned()))
}

fn name(e: &BytesStart) -> String {
    e.local_name().as_ref().to_string()
}

/// Theme colors from theme1.xml, already in SpreadsheetML index order.
pub fn theme_colors(theme_xml: &str) -> Vec<String> {
    let order = ["dk1", "lt1", "dk2", "lt2", "accent1", "accent2", "accent3", "accent4", "accent5", "accent6", "hlink", "folHlink"];
    let mut found: HashMap<String, String> = HashMap::new();
    let mut current: Option<String> = None;
    let mut in_scheme = false;
    let mut reader = Reader::from_str(theme_xml);
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let n = name(&e);
                if n == "clrScheme" {
                    in_scheme = true;
                } else if in_scheme && order.contains(&n.as_str()) {
                    current = Some(n);
                } else if in_scheme && (n == "srgbClr" || n == "sysClr") {
                    if let Some(c) = &current {
                        let v = if n == "srgbClr" { attr(&e, "val") } else { attr(&e, "lastClr") };
                        if let Some(v) = v {
                            found.entry(c.clone()).or_insert(v.to_ascii_uppercase());
                        }
                    }
                }
            }
            Ok(Event::End(e)) if e.local_name().as_ref() == "clrScheme" => break,
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    let swapped = [1, 0, 3, 2, 4, 5, 6, 7, 8, 9, 10, 11];
    swapped.iter().enumerate().map(|(i, &j)| found.get(order[j]).cloned().unwrap_or_else(|| DEFAULT_THEME[i].to_string())).collect()
}

/// Lightens (tint > 0) or darkens (tint < 0) a color in HSL space, as the reference does.
fn apply_tint(hex: &str, tint: f64) -> String {
    if tint == 0.0 {
        return hex.to_string();
    }
    let v = u32::from_str_radix(hex, 16).unwrap_or(0);
    let (r, g, b) = (((v >> 16) & 255) as f64 / 255.0, ((v >> 8) & 255) as f64 / 255.0, (v & 255) as f64 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let mut l = (max + min) / 2.0;
    let (h, s) = if max == min {
        (0.0, 0.0)
    } else {
        let d = max - min;
        let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
        let h = if max == r { (g - b) / d + if g < b { 6.0 } else { 0.0 } } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
        (h / 6.0, s)
    };
    l = if tint < 0.0 { l * (1.0 + tint) } else { l * (1.0 - tint) + tint };
    let hue = |p: f64, q: f64, mut t: f64| {
        if t < 0.0 { t += 1.0 }
        if t > 1.0 { t -= 1.0 }
        if t < 1.0 / 6.0 { p + (q - p) * 6.0 * t } else if t < 0.5 { q } else if t < 2.0 / 3.0 { p + (q - p) * (2.0 / 3.0 - t) * 6.0 } else { p }
    };
    let (r, g, b) = if s == 0.0 {
        (l, l, l)
    } else {
        let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
        let p = 2.0 * l - q;
        (hue(p, q, h + 1.0 / 3.0), hue(p, q, h), hue(p, q, h - 1.0 / 3.0))
    };
    let to = |x: f64| (x * 255.0).round().clamp(0.0, 255.0) as u32;
    format!("{:02X}{:02X}{:02X}", to(r), to(g), to(b))
}

/// A `<color>` / `<fgColor>` element as RGB; None for automatic.
fn color_of(e: &BytesStart, theme: &[String]) -> Option<String> {
    if attr(e, "auto").as_deref() == Some("1") {
        return None;
    }
    let tint = attr(e, "tint").and_then(|t| t.parse::<f64>().ok()).unwrap_or(0.0);
    let base = if let Some(rgb) = attr(e, "rgb") {
        crate::engine::style::norm_color(&rgb)?
    } else if let Some(t) = attr(e, "theme").and_then(|t| t.parse::<usize>().ok()) {
        theme.get(t)?.clone()
    } else if let Some(i) = attr(e, "indexed").and_then(|t| t.parse::<usize>().ok()) {
        PALETTE.get(i)?.to_string() // 64/65: system colors = automatic
    } else {
        return None;
    };
    Some(apply_tint(&base, tint))
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Font {
    name: Option<String>,
    size: Option<f64>,
    bold: bool,
    italic: bool,
    underline: Option<String>,
    strike: bool,
    color: Option<String>,
    unsupported: bool,
}

#[derive(Clone, Debug, Default)]
struct Fill {
    color: Option<String>,
    unsupported: bool,
}

#[derive(Clone, Debug, Default)]
struct Border {
    edges: [Option<Edge>; 4], // top right bottom left
    unsupported: bool,
}

/// Reads styles.xml (and the theme, for theme colors).
pub fn read(styles_xml: &str, theme_xml: Option<&str>) -> StyleTable {
    let theme: Vec<String> = match theme_xml {
        Some(t) => theme_colors(t),
        None => DEFAULT_THEME.iter().map(|s| s.to_string()).collect(),
    };
    let mut table = StyleTable::default();
    let (mut fonts, mut fills, mut borders) = (Vec::<Font>::new(), Vec::<Fill>::new(), Vec::<Border>::new());
    let mut section = String::new(); // fonts, fills, borders, cellXfs, cellStyleXfs, dxfs
    let mut edge: Option<usize> = None; // current border edge (0..4), 4 = diagonal
    let mut xf_open = false;
    let mut dxf_edge: Option<usize> = None;
    let mut reader = Reader::from_str(styles_xml);
    loop {
        let (e, empty) = match reader.read_event() {
            Ok(Event::Start(e)) => (e, false),
            Ok(Event::Empty(e)) => (e, true),
            Ok(Event::End(e)) => {
                let n = e.local_name().as_ref().to_string();
                match n.as_str() {
                    "fonts" | "fills" | "borders" | "cellXfs" | "cellStyleXfs" | "dxfs" => section.clear(),
                    "left" | "right" | "top" | "bottom" | "start" | "end" | "diagonal" => {
                        edge = None;
                        dxf_edge = None;
                    }
                    "xf" => xf_open = false,
                    _ => {}
                }
                continue;
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => continue,
        };
        let n = name(&e);
        match (section.as_str(), n.as_str()) {
            // Differential formats (conditional formatting): only what they set
            ("dxfs", "dxf") => table.dxfs.push(CfFormat::default()),
            ("dxfs", tag) => {
                let Some(d) = table.dxfs.last_mut() else { continue };
                let on = || Some(attr(&e, "val").is_none_or(|v| v != "0" && v != "false"));
                match tag {
                    "b" => d.bold = on(),
                    "i" => d.italic = on(),
                    "strike" => d.strike = on(),
                    "u" => {
                        d.underline = Some(match attr(&e, "val").as_deref() {
                            Some("double") | Some("doubleAccounting") => "double",
                            Some("none") => "none",
                            _ => "single",
                        }
                        .into())
                    }
                    "numFmt" => d.number_format = attr(&e, "formatCode").or_else(|| attr(&e, "numFmtId").and_then(|v| v.parse().ok()).and_then(numfmt::builtin).map(String::from)),
                    // In a dxf a solid fill's color is the background color
                    "bgColor" => d.fill = color_of(&e, &theme).or(d.fill.take()),
                    "fgColor" if d.fill.is_none() => d.fill = color_of(&e, &theme),
                    "color" => match dxf_edge {
                        Some(i) => {
                            let c = color_of(&e, &theme);
                            let slot = [&mut d.border_top, &mut d.border_right, &mut d.border_bottom, &mut d.border_left].into_iter().nth(i);
                            if let Some(Some(edge)) = slot {
                                edge.color = c;
                            }
                        }
                        None => d.color = color_of(&e, &theme),
                    },
                    side @ ("left" | "right" | "top" | "bottom") => {
                        let i = match side {
                            "top" => 0,
                            "right" => 1,
                            "bottom" => 2,
                            _ => 3,
                        };
                        if let Some(st) = attr(&e, "style").filter(|s| s != "none") {
                            let st = if crate::engine::style::EDGE_STYLES.contains(&st.as_str()) { st } else { "thin".into() };
                            let edge = Some(Edge { style: st, color: None });
                            match i {
                                0 => d.border_top = edge,
                                1 => d.border_right = edge,
                                2 => d.border_bottom = edge,
                                _ => d.border_left = edge,
                            }
                            if !empty {
                                dxf_edge = Some(i);
                            }
                        }
                    }
                    _ => {}
                }
            }
            (_, "numFmt") => {
                if let (Some(id), Some(code)) = (attr(&e, "numFmtId").and_then(|v| v.parse().ok()), attr(&e, "formatCode")) {
                    table.custom_fmts.insert(id, code);
                }
            }
            (_, s @ ("fonts" | "fills" | "borders" | "cellXfs" | "cellStyleXfs" | "dxfs")) => {
                if !empty {
                    section = s.to_string();
                }
            }
            ("fonts", "font") => fonts.push(Font::default()),
            ("fonts", tag) => {
                let Some(f) = fonts.last_mut() else { continue };
                let on = || attr(&e, "val").is_none_or(|v| v != "0" && v != "false");
                match tag {
                    "b" => f.bold = on(),
                    "i" => f.italic = on(),
                    "strike" => f.strike = on(),
                    "u" => {
                        f.underline = match attr(&e, "val").as_deref() {
                            None | Some("single") => Some("single".into()),
                            Some("double") => Some("double".into()),
                            Some("none") => None,
                            Some(_) => {
                                f.unsupported = true; // accounting underlines
                                Some("single".into())
                            }
                        }
                    }
                    "sz" => f.size = attr(&e, "val").and_then(|v| v.parse().ok()),
                    "name" => f.name = attr(&e, "val"),
                    "color" => f.color = color_of(&e, &theme),
                    "vertAlign" | "outline" | "shadow" => f.unsupported |= attr(&e, "val").is_some_and(|v| v != "baseline" && v != "0"),
                    _ => {}
                }
            }
            ("fills", "fill") => fills.push(Fill::default()),
            ("fills", "patternFill") => {
                if let Some(f) = fills.last_mut() {
                    match attr(&e, "patternType").as_deref() {
                        None | Some("none") | Some("gray125") => {}
                        Some("solid") => f.color = Some(String::new()), // color follows
                        Some(_) => f.unsupported = true,
                    }
                }
            }
            ("fills", "fgColor") => {
                if let Some(f) = fills.last_mut() {
                    if f.color.is_some() {
                        f.color = color_of(&e, &theme).or(Some("000000".into()));
                    }
                }
            }
            ("fills", "gradientFill") => {
                if let Some(f) = fills.last_mut() {
                    f.unsupported = true;
                }
            }
            ("borders", "border") => {
                let mut b = Border::default();
                b.unsupported = attr(&e, "diagonalUp").as_deref() == Some("1") || attr(&e, "diagonalDown").as_deref() == Some("1");
                borders.push(b);
            }
            ("borders", side @ ("left" | "right" | "top" | "bottom" | "start" | "end" | "diagonal")) => {
                let i = match side {
                    "top" => 0,
                    "right" | "end" => 1,
                    "bottom" => 2,
                    "left" | "start" => 3,
                    _ => 4,
                };
                let style = attr(&e, "style").filter(|s| s != "none");
                if let (Some(b), Some(st)) = (borders.last_mut(), style) {
                    if i == 4 {
                        b.unsupported = true;
                    } else {
                        // medium/thick dashed variants and slanted lines are drawn with the nearest style
                        let (mapped, exact) = match st.as_str() {
                            "thin" | "medium" | "thick" | "dashed" | "dotted" | "double" | "hair" => (st.clone(), true),
                            "mediumDashed" | "mediumDashDot" | "mediumDashDotDot" | "slantDashDot" => ("dashed".into(), false),
                            _ => ("dashed".into(), false),
                        };
                        b.unsupported |= !exact;
                        b.edges[i] = Some(Edge { style: mapped, color: None });
                        if !empty {
                            edge = Some(i);
                        }
                    }
                }
            }
            ("borders", "color") => {
                if let (Some(b), Some(i)) = (borders.last_mut(), edge) {
                    if let Some(Some(ed)) = b.edges.get_mut(i) {
                        ed.color = color_of(&e, &theme);
                    }
                }
            }
            ("cellXfs", "xf") => {
                let num = |k: &str| attr(&e, k).and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
                let font0 = fonts.first().cloned().unwrap_or_default();
                let font = fonts.get(num("fontId")).cloned().unwrap_or_default();
                let fill = fills.get(num("fillId")).cloned().unwrap_or_default();
                let border = borders.get(num("borderId")).cloned().unwrap_or_default();
                let style = Style {
                    font: font.name.clone().filter(|n| Some(n) != font0.name.as_ref()),
                    size: font.size.filter(|s| Some(*s) != font0.size),
                    bold: font.bold,
                    italic: font.italic,
                    underline: font.underline.clone(),
                    strike: font.strike,
                    color: font.color.clone().filter(|c| Some(c) != font0.color.as_ref() && c != "000000"),
                    fill: fill.color.clone(),
                    border_top: border.edges[0].clone(),
                    border_right: border.edges[1].clone(),
                    border_bottom: border.edges[2].clone(),
                    border_left: border.edges[3].clone(),
                    ..Default::default()
                };
                table.xfs.push(XfInfo {
                    num_fmt: num("numFmtId") as u32,
                    style,
                    unsupported: font.unsupported || fill.unsupported || border.unsupported,
                });
                xf_open = !empty;
            }
            ("cellXfs", "alignment") if xf_open => {
                let Some(x) = table.xfs.last_mut() else { continue };
                match attr(&e, "horizontal").as_deref() {
                    None | Some("general") => {}
                    Some(h @ ("left" | "center" | "right" | "justify")) => x.style.h_align = Some(h.into()),
                    Some("centerContinuous") => {
                        x.style.h_align = Some("center".into());
                        x.unsupported = true;
                    }
                    Some(_) => x.unsupported = true,
                }
                match attr(&e, "vertical").as_deref() {
                    None | Some("bottom") => {}
                    Some(v @ ("top" | "center")) => x.style.v_align = Some(v.into()),
                    Some(_) => x.unsupported = true,
                }
                x.style.wrap = matches!(attr(&e, "wrapText").as_deref(), Some("1" | "true"));
                x.style.indent = attr(&e, "indent").and_then(|v| v.parse().ok()).unwrap_or(0);
                let rotated = attr(&e, "textRotation").is_some_and(|v| v != "0");
                let shrink = matches!(attr(&e, "shrinkToFit").as_deref(), Some("1" | "true"));
                x.unsupported |= rotated || shrink;
            }
            ("cellXfs", "protection") if xf_open => {
                let locked = attr(&e, "locked").is_none_or(|v| v == "1" || v == "true");
                let hidden = matches!(attr(&e, "hidden").as_deref(), Some("1" | "true"));
                if let Some(x) = table.xfs.last_mut() {
                    x.unsupported |= !locked || hidden;
                }
            }
            _ => {}
        }
    }
    table.default_font = fonts.first().and_then(|f| Some((f.name.clone()?, f.size.unwrap_or(11.0))));
    table
}

/* ---------------------------------------------------------------- writing */

/// Builds styles.xml for these cells; returns it with the cellXfs index of each cell.
pub fn write(
    formats: &[(u32, u32, String)],
    styles: &[(u32, u32, Style)],
    default_font: Option<&(String, f64)>,
    dxfs: &[CfFormat],
) -> (String, HashMap<(u32, u32), usize>) {
    let (def_name, def_size) = default_font.cloned().unwrap_or(("Calibri".into(), 11.0));
    let mut per_cell: std::collections::BTreeMap<(u32, u32), (Option<&str>, Option<&Style>)> = Default::default();
    for (r, c, f) in formats {
        per_cell.entry((*r, *c)).or_default().0 = Some(f.as_str());
    }
    for (r, c, s) in styles {
        per_cell.entry((*r, *c)).or_default().1 = Some(s);
    }

    let mut fmt_ids: Vec<(String, u32)> = Vec::new();
    let mut fonts: Vec<String> = vec![font_xml(&def_name, def_size, &Style::default())];
    let mut fills: Vec<String> = vec!["<fill><patternFill patternType=\"none\"/></fill>".into(), "<fill><patternFill patternType=\"gray125\"/></fill>".into()];
    let mut borders: Vec<String> = vec![border_xml(&Style::default())];
    let mut xfs: Vec<String> = vec!["<xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/>".into()];
    let index_of = |list: &mut Vec<String>, item: String| match list.iter().position(|x| *x == item) {
        Some(i) => i,
        None => {
            list.push(item);
            list.len() - 1
        }
    };
    let mut xf_of = HashMap::new();
    for (key, (code, style)) in per_cell {
        let default = Style::default();
        let st = style.unwrap_or(&default);
        let num_id = match code {
            None => 0,
            Some(code) => match fmt_ids.iter().find(|(f, _)| f == code) {
                Some((_, id)) => *id,
                None => {
                    let next_custom = 164 + fmt_ids.iter().filter(|(_, id)| *id >= 164).count() as u32;
                    let id = numfmt::builtin_id(code).unwrap_or(next_custom);
                    fmt_ids.push((code.to_string(), id));
                    id
                }
            },
        };
        let font_id = index_of(&mut fonts, font_xml(st.font.as_deref().unwrap_or(&def_name), st.size.unwrap_or(def_size), st));
        let fill_id = match &st.fill {
            None => 0,
            Some(c) => index_of(&mut fills, format!("<fill><patternFill patternType=\"solid\"><fgColor rgb=\"FF{c}\"/><bgColor indexed=\"64\"/></patternFill></fill>")),
        };
        let border_id = index_of(&mut borders, border_xml(st));
        let align = alignment_xml(st);
        let mut xf = format!("<xf numFmtId=\"{num_id}\" fontId=\"{font_id}\" fillId=\"{fill_id}\" borderId=\"{border_id}\" xfId=\"0\"");
        for (flag, on) in [("applyNumberFormat", num_id != 0), ("applyFont", font_id != 0), ("applyFill", fill_id != 0), ("applyBorder", border_id != 0), ("applyAlignment", !align.is_empty())] {
            if on {
                xf.push_str(&format!(" {flag}=\"1\""));
            }
        }
        if align.is_empty() {
            xf.push_str("/>");
        } else {
            xf.push_str(&format!(">{align}</xf>"));
        }
        xf_of.insert(key, index_of(&mut xfs, xf));
    }
    let customs: Vec<_> = fmt_ids.iter().filter(|(_, id)| *id >= 164).collect();
    let num_fmts = if customs.is_empty() {
        String::new()
    } else {
        format!(
            "<numFmts count=\"{}\">{}</numFmts>",
            customs.len(),
            customs.iter().map(|(code, id)| format!("<numFmt numFmtId=\"{id}\" formatCode=\"{}\"/>", escape(code.as_str()))).collect::<String>()
        )
    };
    let list = |tag: &str, items: &[String]| format!("<{tag} count=\"{}\">{}</{tag}>", items.len(), items.concat());
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<styleSheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">{num_fmts}{}{}{}<cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs>{}<cellStyles count=\"1\"><cellStyle name=\"Normal\" xfId=\"0\" builtinId=\"0\"/></cellStyles>{}</styleSheet>",
        list("fonts", &fonts),
        list("fills", &fills),
        list("borders", &borders),
        list("cellXfs", &xfs),
        if dxfs.is_empty() { String::new() } else { list("dxfs", &dxfs.iter().enumerate().map(|(i, d)| dxf_xml(d, i)).collect::<Vec<_>>()) },
    );
    (xml, xf_of)
}

/// A differential format (conditional formatting): only what the rule sets.
fn dxf_xml(d: &CfFormat, index: usize) -> String {
    let mut font = String::new();
    let flag = |tag: &str, v: Option<bool>| match v {
        Some(true) => format!("<{tag}/>"),
        Some(false) => format!("<{tag} val=\"0\"/>"),
        None => String::new(),
    };
    font.push_str(&flag("b", d.bold));
    font.push_str(&flag("i", d.italic));
    font.push_str(&flag("strike", d.strike));
    match d.underline.as_deref() {
        Some("double") => font.push_str("<u val=\"double\"/>"),
        Some("none") => font.push_str("<u val=\"none\"/>"),
        Some(_) => font.push_str("<u/>"),
        None => {}
    }
    if let Some(c) = &d.color {
        font.push_str(&format!("<color rgb=\"FF{c}\"/>"));
    }
    let mut x = String::from("<dxf>");
    if !font.is_empty() {
        x.push_str(&format!("<font>{font}</font>"));
    }
    if let Some(code) = &d.number_format {
        // Ids of differential formats stay clear of the cells' own custom formats
        let id = numfmt::builtin_id(code).unwrap_or(400 + index as u32);
        x.push_str(&format!("<numFmt numFmtId=\"{id}\" formatCode=\"{}\"/>", escape(code.as_str())));
    }
    if let Some(c) = &d.fill {
        x.push_str(&format!("<fill><patternFill><bgColor rgb=\"FF{c}\"/></patternFill></fill>"));
    }
    let edges = [("left", &d.border_left), ("right", &d.border_right), ("top", &d.border_top), ("bottom", &d.border_bottom)];
    if edges.iter().any(|e| e.1.is_some()) {
        x.push_str("<border>");
        for (tag, e) in edges {
            if let Some(e) = e {
                let color = e.color.as_ref().map(|c| format!("<color rgb=\"FF{c}\"/>")).unwrap_or_else(|| "<color auto=\"1\"/>".into());
                x.push_str(&format!("<{tag} style=\"{}\">{color}</{tag}>", e.style));
            }
        }
        x.push_str("</border>");
    }
    x.push_str("</dxf>");
    x
}

fn font_xml(name: &str, size: f64, s: &Style) -> String {
    let mut x = String::from("<font>");
    if s.bold {
        x.push_str("<b/>");
    }
    if s.italic {
        x.push_str("<i/>");
    }
    if s.strike {
        x.push_str("<strike/>");
    }
    match s.underline.as_deref() {
        Some("double") => x.push_str("<u val=\"double\"/>"),
        Some(_) => x.push_str("<u/>"),
        None => {}
    }
    x.push_str(&format!("<sz val=\"{size}\"/>"));
    match &s.color {
        Some(c) => x.push_str(&format!("<color rgb=\"FF{c}\"/>")),
        None => x.push_str("<color theme=\"1\"/>"),
    }
    x.push_str(&format!("<name val=\"{}\"/><family val=\"2\"/>", escape(name)));
    if name == "Calibri" {
        x.push_str("<scheme val=\"minor\"/>");
    }
    x.push_str("</font>");
    x
}

fn border_xml(s: &Style) -> String {
    let side = |tag: &str, e: &Option<Edge>| match e {
        None => format!("<{tag}/>"),
        Some(e) => {
            let color = match &e.color {
                Some(c) => format!("<color rgb=\"FF{c}\"/>"),
                None => "<color indexed=\"64\"/>".into(),
            };
            format!("<{tag} style=\"{}\">{color}</{tag}>", e.style)
        }
    };
    format!(
        "<border>{}{}{}{}<diagonal/></border>",
        side("left", &s.border_left),
        side("right", &s.border_right),
        side("top", &s.border_top),
        side("bottom", &s.border_bottom)
    )
}

fn alignment_xml(s: &Style) -> String {
    let mut a = String::new();
    if let Some(h) = &s.h_align {
        a.push_str(&format!(" horizontal=\"{h}\""));
    }
    if let Some(v) = &s.v_align {
        a.push_str(&format!(" vertical=\"{v}\""));
    }
    if s.wrap {
        a.push_str(" wrapText=\"1\"");
    }
    if s.indent > 0 {
        a.push_str(&format!(" indent=\"{}\"", s.indent));
    }
    if a.is_empty() { a } else { format!("<alignment{a}/>") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tints_and_theme_colors() {
        assert_eq!(apply_tint("4472C4", 0.0), "4472C4");
        assert_eq!(apply_tint("4472C4", 0.7999816888943144), "DAE3F3");
        assert_eq!(apply_tint("FFFFFF", -0.1499984740745262), "D9D9D9");
        let t = theme_colors("<a:theme><a:themeElements><a:clrScheme name=\"x\"><a:dk1><a:sysClr val=\"windowText\" lastClr=\"000000\"/></a:dk1><a:lt1><a:sysClr val=\"window\" lastClr=\"FFFFFF\"/></a:lt1><a:dk2><a:srgbClr val=\"1F497D\"/></a:dk2><a:lt2><a:srgbClr val=\"EEECE1\"/></a:lt2><a:accent1><a:srgbClr val=\"4F81BD\"/></a:accent1></a:clrScheme></a:themeElements></a:theme>");
        assert_eq!(&t[..5], &["FFFFFF", "000000", "EEECE1", "1F497D", "4F81BD"]);
        assert_eq!(t[5], "ED7D31"); // missing entries fall back to the default theme
    }

    #[test]
    fn styles_round_trip_through_xml() {
        let bold_fill = Style { bold: true, fill: Some("FFCC00".into()), h_align: Some("center".into()), wrap: true, ..Default::default() };
        let bordered = Style {
            font: Some("Arial".into()),
            size: Some(14.0),
            color: Some("C00000".into()),
            underline: Some("double".into()),
            border_bottom: Some(Edge { style: "double".into(), color: None }),
            border_left: Some(Edge { style: "thin".into(), color: Some("FF0000".into()) }),
            v_align: Some("top".into()),
            indent: 2,
            ..Default::default()
        };
        let formats = vec![(0, 0, "0.00".to_string()), (5, 5, "0.00".to_string())];
        let styles = vec![(0, 0, bold_fill.clone()), (1, 0, bold_fill.clone()), (2, 3, bordered.clone())];
        let (xml, xf_of) = write(&formats, &styles, None, &[]);
        assert_eq!(xf_of[&(1, 0)], xf_of[&(1, 0)]);
        assert_ne!(xf_of[&(0, 0)], xf_of[&(1, 0)], "number format differs");
        let back = read(&xml, None);
        assert_eq!(back.style_of(xf_of[&(0, 0)]).unwrap(), bold_fill);
        assert_eq!(back.style_of(xf_of[&(2, 3)]).unwrap(), bordered);
        assert_eq!(back.format_of(xf_of[&(5, 5)]).as_deref(), Some("0.00"));
        assert!(back.style_of(xf_of[&(5, 5)]).is_none());
        assert!(!back.xfs.iter().any(|x| x.unsupported));
        assert_eq!(back.default_font, Some(("Calibri".into(), 11.0)));
    }

    #[test]
    fn unsupported_formatting_is_flagged() {
        let xml = r#"<styleSheet><fonts count="1"><font><sz val="11"/><name val="Calibri"/></font></fonts>
            <fills count="3"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill>
            <fill><patternFill patternType="darkGrid"><fgColor indexed="10"/></patternFill></fill></fills>
            <borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders>
            <cellXfs count="3"><xf fontId="0" fillId="0" borderId="0"/><xf fontId="0" fillId="2" borderId="0"/>
            <xf fontId="0" fillId="0" borderId="0"><alignment textRotation="45"/></xf></cellXfs></styleSheet>"#;
        let t = read(xml, None);
        assert!(!t.unsupported(0));
        assert!(t.unsupported(1));
        assert!(t.unsupported(2));
    }
}
