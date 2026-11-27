//! Charts in .xlsx files (GRD-CHT-001/024): the drawing part that anchors them to the
//! cells (`xl/drawings/drawingN.xml`) and the DrawingML chart parts (`xl/charts/chartN.xml`).
//! A chart read from a file and not edited is written back as it was.

use crate::engine::charts::{Anchor, Chart, Series};
use quick_xml::Reader;
use quick_xml::escape::escape;
use quick_xml::events::Event;

/// Pixels <-> EMU (English Metric Units: 9525 per pixel at 96 dpi).
const EMU: f64 = 9525.0;

const C_NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";
const A_NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const R_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const XDR_NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing";

/// The colour sets of the Chart Design tab (the same as the interface draws).
pub fn palette(name: &str) -> &'static [&'static str] {
    match name {
        "blue" => &["1F4E79", "2E75B6", "5B9BD5", "9DC3E6", "BDD7EE", "DEEBF7", "0B3A5F", "7FA9D3"],
        "green" => &["375623", "548235", "70AD47", "A9D18E", "C5E0B4", "E2F0D9", "2A4019", "8CBF6E"],
        "orange" => &["843C0C", "C55A11", "ED7D31", "F4B183", "F8CBAD", "FBE5D6", "5E2A08", "F0A35E"],
        "gray" => &["262626", "404040", "595959", "7F7F7F", "A6A6A6", "BFBFBF", "D9D9D9", "0D0D0D"],
        _ => &["5B8FD9", "F0A35E", "6FBF73", "A57FD8", "E26D6D", "4FB6B0", "E8C35A", "8E8E93"],
    }
}

fn attr(e: &quick_xml::events::BytesStart, key: &str) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|a| a.key.local_name().as_ref() == key)
        .and_then(|a| a.normalized_value(quick_xml::XmlVersion::default()).ok().map(|v| v.into_owned()))
}

/* ---------------------------------------------------------------- writing */

fn rich(text: &str) -> String {
    format!("<c:tx><c:rich><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>{}</a:t></a:r></a:p></c:rich></c:tx>", escape(text))
}

fn title_xml(t: &str) -> String {
    format!("<c:title>{}<c:overlay val=\"0\"/></c:title>", rich(t))
}

fn str_ref(f: &Option<String>, cache: &[String]) -> String {
    let pts: String = cache.iter().enumerate().map(|(i, v)| format!("<c:pt idx=\"{i}\"><c:v>{}</c:v></c:pt>", escape(v.as_str()))).collect();
    match f {
        Some(f) => format!("<c:strRef><c:f>{}</c:f><c:strCache><c:ptCount val=\"{}\"/>{pts}</c:strCache></c:strRef>", escape(f.as_str()), cache.len()),
        None => format!("<c:strLit><c:ptCount val=\"{}\"/>{pts}</c:strLit>", cache.len()),
    }
}

fn num_ref(f: &str, cache: &[Option<f64>]) -> String {
    let pts: String = cache.iter().enumerate().filter_map(|(i, v)| v.map(|n| format!("<c:pt idx=\"{i}\"><c:v>{n}</c:v></c:pt>"))).collect();
    format!("<c:numRef><c:f>{}</c:f><c:numCache><c:formatCode>General</c:formatCode><c:ptCount val=\"{}\"/>{pts}</c:numCache></c:numRef>", escape(f), cache.len())
}

fn fill(hex: &str, line: bool) -> String {
    if line {
        format!("<c:spPr><a:ln w=\"28575\" cap=\"rnd\"><a:solidFill><a:srgbClr val=\"{hex}\"/></a:solidFill><a:round/></a:ln></c:spPr>")
    } else {
        format!("<c:spPr><a:solidFill><a:srgbClr val=\"{hex}\"/></a:solidFill></c:spPr>")
    }
}

fn labels_xml(on: bool, pie: bool) -> String {
    if !on {
        return String::new();
    }
    format!("<c:dLbls><c:showLegendKey val=\"0\"/><c:showVal val=\"1\"/><c:showCatName val=\"0\"/><c:showSerName val=\"0\"/><c:showPercent val=\"0\"/><c:showBubbleSize val=\"0\"/>{}</c:dLbls>", if pie { "<c:showLeaderLines val=\"1\"/>" } else { "" })
}

/// The chart part of a chart (its original XML when it was read from a file and not edited).
pub fn chart_xml(c: &Chart) -> String {
    if let Some(raw) = &c.raw {
        return raw.clone();
    }
    let colors = palette(&c.colors);
    let pie = matches!(c.kind.as_str(), "pie" | "doughnut");
    let line = c.kind == "line";
    let mut sers = String::new();
    for (i, s) in c.series.iter().enumerate() {
        let color = colors[i % colors.len()];
        let tx = match &s.name_ref {
            Some(f) => format!("<c:tx>{}</c:tx>", str_ref(&Some(f.clone()), &[s.name.clone()])),
            None if !s.name.is_empty() => format!("<c:tx><c:v>{}</c:v></c:tx>", escape(s.name.as_str())),
            None => String::new(),
        };
        let mut body = format!("<c:idx val=\"{i}\"/><c:order val=\"{i}\"/>{tx}");
        if pie {
            body.push_str("<c:spPr><a:ln w=\"12700\"><a:solidFill><a:srgbClr val=\"FFFFFF\"/></a:solidFill></a:ln></c:spPr>");
            for p in 0..s.val_cache.len() {
                body.push_str(&format!("<c:dPt><c:idx val=\"{p}\"/><c:bubble3D val=\"0\"/>{}</c:dPt>", fill(colors[p % colors.len()], false)));
            }
        } else {
            body.push_str(&fill(color, line));
            if !line {
                body.push_str("<c:invertIfNegative val=\"0\"/>");
            }
            if line {
                if c.markers {
                    body.push_str(&format!("<c:marker><c:symbol val=\"circle\"/><c:size val=\"5\"/>{}</c:marker>", fill(color, false)));
                } else {
                    body.push_str("<c:marker><c:symbol val=\"none\"/></c:marker>");
                }
            }
        }
        if s.cat_ref.is_some() || !s.cat_cache.is_empty() {
            body.push_str(&format!("<c:cat>{}</c:cat>", str_ref(&s.cat_ref, &s.cat_cache)));
        }
        body.push_str(&format!("<c:val>{}</c:val>", num_ref(&s.val_ref, &s.val_cache)));
        if line {
            body.push_str("<c:smooth val=\"0\"/>");
        }
        sers.push_str(&format!("<c:ser>{body}</c:ser>"));
    }
    let labels = labels_xml(c.labels, pie);
    let axes = "<c:axId val=\"500000001\"/><c:axId val=\"500000002\"/>";
    let plot = match c.kind.as_str() {
        "column" | "bar" => {
            let overlap = if c.grouping == "clustered" { "<c:overlap val=\"-10\"/>" } else { "<c:overlap val=\"100\"/>" };
            format!("<c:barChart><c:barDir val=\"{}\"/><c:grouping val=\"{}\"/><c:varyColors val=\"0\"/>{sers}{labels}<c:gapWidth val=\"150\"/>{overlap}{axes}</c:barChart>", if c.kind == "bar" { "bar" } else { "col" }, c.grouping)
        }
        "line" => format!("<c:lineChart><c:grouping val=\"{}\"/><c:varyColors val=\"0\"/>{sers}{labels}<c:marker val=\"1\"/>{axes}</c:lineChart>", if c.grouping == "clustered" { "standard" } else { &c.grouping }),
        "pie" => format!("<c:pieChart><c:varyColors val=\"1\"/>{sers}{labels}<c:firstSliceAng val=\"0\"/></c:pieChart>"),
        _ => format!("<c:doughnutChart><c:varyColors val=\"1\"/>{sers}{labels}<c:firstSliceAng val=\"0\"/><c:holeSize val=\"55\"/></c:doughnutChart>"),
    };
    let axis_title = |t: &Option<String>| t.as_deref().filter(|t| !t.is_empty()).map(title_xml).unwrap_or_default();
    let (cat_pos, val_pos) = if c.kind == "bar" { ("l", "b") } else { ("b", "l") };
    let axes_xml = if pie {
        String::new()
    } else {
        format!(
            "<c:catAx><c:axId val=\"500000001\"/><c:scaling><c:orientation val=\"minMax\"/></c:scaling><c:delete val=\"0\"/><c:axPos val=\"{cat_pos}\"/>{}<c:numFmt formatCode=\"General\" sourceLinked=\"1\"/><c:majorTickMark val=\"none\"/><c:minorTickMark val=\"none\"/><c:tickLblPos val=\"nextTo\"/><c:crossAx val=\"500000002\"/><c:crosses val=\"autoZero\"/><c:auto val=\"1\"/><c:lblAlgn val=\"ctr\"/><c:lblOffset val=\"100\"/><c:noMultiLvlLbl val=\"0\"/></c:catAx><c:valAx><c:axId val=\"500000002\"/><c:scaling><c:orientation val=\"minMax\"/></c:scaling><c:delete val=\"0\"/><c:axPos val=\"{val_pos}\"/>{}{}<c:numFmt formatCode=\"General\" sourceLinked=\"1\"/><c:majorTickMark val=\"none\"/><c:minorTickMark val=\"none\"/><c:tickLblPos val=\"nextTo\"/><c:crossAx val=\"500000001\"/><c:crosses val=\"autoZero\"/><c:crossBetween val=\"between\"/></c:valAx>",
            axis_title(&c.x_title),
            if c.gridlines { "<c:majorGridlines><c:spPr><a:ln w=\"6350\"><a:solidFill><a:srgbClr val=\"E4E4E6\"/></a:solidFill></a:ln></c:spPr></c:majorGridlines>" } else { "" },
            axis_title(&c.y_title),
        )
    };
    let title = match &c.title {
        None => "<c:autoTitleDeleted val=\"1\"/>".to_string(),
        Some(t) if t.is_empty() => "<c:autoTitleDeleted val=\"0\"/>".to_string(),
        Some(t) => format!("{}<c:autoTitleDeleted val=\"0\"/>", title_xml(t)),
    };
    let legend = c.legend.as_ref().map(|p| format!("<c:legend><c:legendPos val=\"{p}\"/><c:overlay val=\"0\"/></c:legend>")).unwrap_or_default();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<c:chartSpace xmlns:c=\"{C_NS}\" xmlns:a=\"{A_NS}\" xmlns:r=\"{R_NS}\"><c:roundedCorners val=\"0\"/><c:chart>{title}<c:plotArea><c:layout/>{plot}{axes_xml}</c:plotArea>{legend}<c:plotVisOnly val=\"1\"/><c:dispBlanksAs val=\"gap\"/></c:chart><c:spPr><a:solidFill><a:srgbClr val=\"FFFFFF\"/></a:solidFill><a:ln w=\"6350\"><a:solidFill><a:srgbClr val=\"D9D9D9\"/></a:solidFill></a:ln></c:spPr></c:chartSpace>"
    )
}

/// The drawing part of a sheet: one anchor per chart, linked as rIdC1, rIdC2…
pub fn drawing_xml(charts: &[Chart]) -> String {
    let mut out = String::new();
    for (i, c) in charts.iter().enumerate() {
        let a = &c.anchor;
        let px = |v: f64| (v * EMU).round() as i64;
        out.push_str(&format!(
            "<xdr:twoCellAnchor><xdr:from><xdr:col>{}</xdr:col><xdr:colOff>{}</xdr:colOff><xdr:row>{}</xdr:row><xdr:rowOff>{}</xdr:rowOff></xdr:from><xdr:to><xdr:col>{}</xdr:col><xdr:colOff>{}</xdr:colOff><xdr:row>{}</xdr:row><xdr:rowOff>{}</xdr:rowOff></xdr:to><xdr:graphicFrame macro=\"\"><xdr:nvGraphicFramePr><xdr:cNvPr id=\"{}\" name=\"Chart {}\"/><xdr:cNvGraphicFramePr/></xdr:nvGraphicFramePr><xdr:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/></xdr:xfrm><a:graphic><a:graphicData uri=\"{C_NS}\"><c:chart xmlns:c=\"{C_NS}\" r:id=\"rIdC{}\"/></a:graphicData></a:graphic></xdr:graphicFrame><xdr:clientData/></xdr:twoCellAnchor>",
            a.c1, px(a.dx1), a.r1, px(a.dy1), a.c2, px(a.dx2), a.r2, px(a.dy2), i + 2, c.id, i + 1
        ));
    }
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<xdr:wsDr xmlns:xdr=\"{XDR_NS}\" xmlns:a=\"{A_NS}\" xmlns:r=\"{R_NS}\">{out}</xdr:wsDr>")
}

/* ---------------------------------------------------------------- reading */

/// The anchors of a drawing part: (anchor, relationship id of its chart). The flag tells
/// whether the drawing holds other objects (pictures, shapes) this version does not keep.
pub fn read_drawing(xml: &str) -> (Vec<(Anchor, String)>, bool) {
    let mut reader = Reader::from_str(xml);
    let mut out = Vec::new();
    let mut others = false;
    let mut cur: Option<(Anchor, Option<String>)> = None;
    let mut side = "";
    let mut field = "";
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => match e.local_name().as_ref() {
                "twoCellAnchor" => cur = Some((Anchor::default(), None)),
                "oneCellAnchor" | "absoluteAnchor" => others = true,
                "from" => side = "from",
                "to" => side = "to",
                "col" | "colOff" | "row" | "rowOff" => field = match e.local_name().as_ref() {
                    "col" => "col",
                    "colOff" => "colOff",
                    "row" => "row",
                    _ => "rowOff",
                },
                "pic" | "sp" | "cxnSp" | "grpSp" => others = true,
                _ => {}
            },
            Ok(Event::Empty(e)) if e.local_name().as_ref() == "chart" => {
                if let Some(c) = cur.as_mut() {
                    c.1 = e.attributes().flatten().find(|a| a.key.local_name().as_ref() == "id").and_then(|a| a.normalized_value(quick_xml::XmlVersion::default()).ok().map(|v| v.into_owned()));
                }
            }
            Ok(Event::Text(t)) if !field.is_empty() => {
                let v: f64 = t.xml10_content().trim().parse().unwrap_or(0.0);
                if let Some((a, _)) = cur.as_mut() {
                    match (side, field) {
                        ("from", "col") => a.c1 = v as u32,
                        ("from", "colOff") => a.dx1 = v / EMU,
                        ("from", "row") => a.r1 = v as u32,
                        ("from", "rowOff") => a.dy1 = v / EMU,
                        ("to", "col") => a.c2 = v as u32,
                        ("to", "colOff") => a.dx2 = v / EMU,
                        ("to", "row") => a.r2 = v as u32,
                        ("to", "rowOff") => a.dy2 = v / EMU,
                        _ => {}
                    }
                }
            }
            Ok(Event::End(e)) => match e.local_name().as_ref() {
                "col" | "colOff" | "row" | "rowOff" => field = "",
                "twoCellAnchor" => {
                    if let Some((a, rid)) = cur.take() {
                        match rid {
                            Some(r) => out.push((a, r)),
                            None => others = true,
                        }
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    (out, others)
}

/// A chart part as a chart (types this version does not draw keep their name and data).
pub fn read_chart(xml: &str) -> Option<Chart> {
    let mut reader = Reader::from_str(xml);
    let mut kinds: Vec<String> = Vec::new();
    let mut grouping = String::from("clustered");
    let mut series: Vec<Series> = Vec::new();
    let mut title: Option<String> = None;
    let mut title_deleted = false;
    let mut legend: Option<String> = None;
    let mut labels = false;
    let mut gridlines = false;
    let mut markers = true;
    let (mut x_title, mut y_title) = (None, None);
    // Where we are: element stack (local names)
    let mut stack: Vec<String> = Vec::new();
    let mut text = String::new();
    let mut cur_f: Option<String> = None;
    let mut cache_s: Vec<String> = Vec::new();
    let mut cache_n: Vec<Option<f64>> = Vec::new();
    let mut pt_idx: usize = 0;
    let mut bar_dir = String::from("col");
    loop {
        let ev = reader.read_event();
        match ev {
            Ok(Event::Start(e)) => {
                let n = (e.local_name().as_ref() as &str).to_string();
                match n.as_str() {
                    "ser" => series.push(Series::default()),
                    "title" => text.clear(),
                    "f" | "v" => text.clear(),
                    "strRef" | "numRef" | "strLit" | "numLit" => {
                        cur_f = None;
                        cache_s.clear();
                        cache_n.clear();
                    }
                    "pt" => pt_idx = attr(&e, "idx").and_then(|v| v.parse().ok()).unwrap_or(0),
                    "legend" => legend = Some("r".into()),
                    "majorGridlines" if stack.last().is_some_and(|p| p == "valAx") => gridlines = true,
                    k if k.ends_with("Chart") && stack.last().is_some_and(|p| p == "plotArea") => kinds.push(k.to_string()),
                    _ => {}
                }
                stack.push(n);
            }
            Ok(Event::Empty(e)) => {
                let n = (e.local_name().as_ref() as &str).to_string();
                let val = attr(&e, "val").unwrap_or_default();
                let parent = stack.last().cloned().unwrap_or_default();
                match n.as_str() {
                    "barDir" => bar_dir = val,
                    "grouping" => grouping = val,
                    "legendPos" => legend = Some(val),
                    "autoTitleDeleted" => title_deleted = val == "1" || val == "true",
                    "showVal" if (val == "1" || val == "true") && parent == "dLbls" => labels = true,
                    "symbol" if val == "none" && parent == "marker" => markers = false,
                    "majorGridlines" if parent == "valAx" => gridlines = true,
                    "legend" => legend = Some("r".into()),
                    k if k.ends_with("Chart") && parent == "plotArea" => kinds.push(k.to_string()),
                    _ => {}
                }
            }
            Ok(Event::Text(t)) => text.push_str(&t.xml10_content()),
            Ok(Event::GeneralRef(r)) => text.push_str(&super::xlsx::ref_text(&r)),
            Ok(Event::End(e)) => {
                let n = (e.local_name().as_ref() as &str).to_string();
                stack.pop();
                let parent = stack.last().cloned().unwrap_or_default();
                let in_ser = stack.iter().any(|x| x == "ser");
                match n.as_str() {
                    "f" => cur_f = Some(text.trim().to_string()),
                    "v" if stack.iter().any(|x| x == "pt") || parent == "pt" => {
                        cache_s.resize(pt_idx + 1, String::new());
                        cache_s[pt_idx] = text.clone();
                        cache_n.resize(pt_idx + 1, None);
                        cache_n[pt_idx] = text.trim().parse().ok();
                    }
                    "v" if parent == "tx" && in_ser => {
                        if let Some(s) = series.last_mut() {
                            s.name = text.clone();
                        }
                    }
                    "strRef" | "numRef" | "strLit" | "numLit" if in_ser => {
                        let owner = stack.iter().rev().find(|x| matches!(x.as_str(), "tx" | "cat" | "val" | "xVal" | "yVal")).cloned().unwrap_or_default();
                        if let Some(s) = series.last_mut() {
                            match owner.as_str() {
                                "tx" => {
                                    s.name_ref = cur_f.clone();
                                    s.name = cache_s.first().cloned().unwrap_or_default();
                                }
                                "cat" | "xVal" => {
                                    s.cat_ref = cur_f.clone();
                                    s.cat_cache = cache_s.clone();
                                }
                                "val" | "yVal" => {
                                    s.val_ref = cur_f.clone().unwrap_or_default();
                                    s.val_cache = cache_n.clone();
                                }
                                _ => {}
                            }
                        }
                    }
                    "t" if stack.iter().any(|x| x == "title") => {}
                    "title" => {
                        let t = text.trim().to_string();
                        match parent.as_str() {
                            "chart" => title = Some(t),
                            "catAx" | "dateAx" => x_title = Some(t),
                            "valAx" => y_title = Some(t),
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    let first = kinds.first()?.clone();
    let kind = match (first.as_str(), kinds.len()) {
        ("barChart", 1) => if bar_dir == "bar" { "bar" } else { "column" }.to_string(),
        ("lineChart", 1) => "line".into(),
        ("pieChart", 1) => "pie".into(),
        ("doughnutChart", 1) => "doughnut".into(),
        (k, 1) => k.trim_end_matches("Chart").to_string(),
        _ => "combo".into(),
    };
    if kind == "line" && grouping.is_empty() {
        grouping = "standard".into();
    }
    // A title with no text of its own is the automatic one
    let title = if title_deleted { None } else { title.or(Some(String::new())) };
    // The part is kept as it is unless it points at other parts
    let raw = (!xml.contains("r:id=")).then(|| xml.to_string());
    Some(Chart {
        id: 0,
        anchor: Anchor::default(),
        kind,
        grouping,
        markers,
        series,
        title,
        legend,
        labels,
        gridlines,
        x_title,
        y_title,
        colors: "anacleth".into(),
        source: None,
        by_cols: true,
        raw,
    })
}
