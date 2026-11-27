//! Conditional formatting (GRD-FMT-020…028): rules that format cells according to their
//! values. Besides rules with a format, color scales, data bars and icon sets (GRD-FMT-023…025)
//! draw on every number of their range, measured against thresholds of the whole range. Each sheet keeps an ordered list (the first rule wins a conflict); a cell
//! takes the formats of every true rule, attribute by attribute, until a true rule with
//! "Stop If True". Conditional formats are shown over the cell's own formatting and never
//! change stored values or styles.
//!
//! Formulas in rules are stored in the invariant grammar, with references relative to the
//! top-left cell of the first range the rule applies to, as files store them.

use super::address::{CellRef, Range};
use super::eval::{self, Context};
use super::locale::{self, Locale};
use super::parser::{self, Expr};
use super::sheet::Sheet;
use super::style::Edge;
use super::value::Value;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

/// What a true rule changes (the "differential" format of the file: only what is set).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CfFormat {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bold: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub italic: Option<bool>,
    /// "single", "double" or "none"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub underline: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strike: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_format: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_top: Option<Edge>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_right: Option<Edge>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_bottom: Option<Edge>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_left: Option<Edge>,
}

impl CfFormat {
    pub fn is_empty(&self) -> bool {
        *self == CfFormat::default()
    }

    /// Takes from `other` the attributes not set yet (a higher rule keeps its own).
    fn fill_missing(&mut self, other: &CfFormat) {
        fn take<T: Clone>(a: &mut Option<T>, b: &Option<T>) {
            if a.is_none() {
                a.clone_from(b);
            }
        }
        take(&mut self.bold, &other.bold);
        take(&mut self.italic, &other.italic);
        take(&mut self.underline, &other.underline);
        take(&mut self.strike, &other.strike);
        take(&mut self.color, &other.color);
        take(&mut self.fill, &other.fill);
        take(&mut self.number_format, &other.number_format);
        take(&mut self.border_top, &other.border_top);
        take(&mut self.border_right, &other.border_right);
        take(&mut self.border_bottom, &other.border_bottom);
        take(&mut self.border_left, &other.border_left);
    }

    fn check(&self) -> Result<(), String> {
        for c in [&self.color, &self.fill].into_iter().flatten() {
            if super::style::norm_color(c).as_deref() != Some(c.as_str()) {
                return Err(format!("bad color {c}"));
            }
        }
        if let Some(u) = &self.underline {
            if !["single", "double", "none"].contains(&u.as_str()) {
                return Err(format!("bad underline {u}"));
            }
        }
        for e in [&self.border_top, &self.border_right, &self.border_bottom, &self.border_left].into_iter().flatten() {
            if !super::style::EDGE_STYLES.contains(&e.style.as_str()) {
                return Err(format!("bad border {}", e.style));
            }
        }
        Ok(())
    }
}

/// One end or threshold of a color scale, data bar or icon set (`cfvo` in files).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cfvo {
    /// min, max, autoMin, autoMax (data bars), num, percent, percentile, formula
    #[serde(rename = "type")]
    pub kind: String,
    /// The number or formula (invariant text without "="); empty for min, max and auto.
    #[serde(default)]
    pub value: String,
}

pub const CFVO_TYPES: &[&str] = &["min", "max", "autoMin", "autoMax", "num", "percent", "percentile", "formula"];

impl Cfvo {
    pub fn new(kind: &str, value: &str) -> Cfvo {
        Cfvo { kind: kind.into(), value: value.into() }
    }
    /// The type takes a number or formula.
    pub fn has_value(&self) -> bool {
        matches!(self.kind.as_str(), "num" | "percent" | "percentile" | "formula")
    }
}

/// A point of a color scale: where it is and its color.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScalePoint {
    pub at: Cfvo,
    pub color: String,
}

/// Data bar settings (GRD-FMT-023). Lengths are percents of the cell width.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DataBar {
    pub min: Cfvo,
    pub max: Cfvo,
    pub color: String,
    /// Gradient (fading to white) or solid fill
    pub gradient: bool,
    /// Border color, None = no border
    pub border: Option<String>,
    /// false = show the bar only
    pub show_value: bool,
    /// Color of negative bars, None = the positive color
    pub negative_color: Option<String>,
    /// auto, middle, none
    pub axis: String,
    /// context, leftToRight, rightToLeft
    pub direction: String,
    pub min_length: u32,
    pub max_length: u32,
}

impl Default for DataBar {
    fn default() -> Self {
        DataBar {
            min: Cfvo::new("autoMin", ""),
            max: Cfvo::new("autoMax", ""),
            color: "638EC6".into(),
            gradient: true,
            border: None,
            show_value: true,
            negative_color: Some("FF0000".into()),
            axis: "auto".into(),
            direction: "context".into(),
            min_length: 0,
            max_length: 100,
        }
    }
}

/// A threshold of an icon set: from this value on (≥, or > when `gte` is false) the next
/// icon is shown. The first step is the start of the lowest category and is not tested.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IconStep {
    pub at: Cfvo,
    #[serde(default = "yes")]
    pub gte: bool,
}

fn yes() -> bool {
    true
}

/// Icon set settings (GRD-FMT-025). Icon 0 is the lowest category.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IconSet {
    pub set: String,
    pub steps: Vec<IconStep>,
    #[serde(default)]
    pub reverse: bool,
    #[serde(default = "yes")]
    pub show_value: bool,
}

/// The icon sets of the file format (names as files store them) and their number of icons.
/// The artwork is the product's own.
pub const ICON_SETS: &[(&str, usize)] = &[
    ("3Arrows", 3), ("3ArrowsGray", 3), ("3Flags", 3), ("3TrafficLights1", 3), ("3TrafficLights2", 3), ("3Signs", 3), ("3Symbols", 3), ("3Symbols2", 3),
    ("4Arrows", 4), ("4ArrowsGray", 4), ("4RedToBlack", 4), ("4Rating", 4), ("4TrafficLights", 4),
    ("5Arrows", 5), ("5ArrowsGray", 5), ("5Rating", 5), ("5Quarters", 5),
];

pub fn icon_count(set: &str) -> Option<usize> {
    ICON_SETS.iter().find(|x| x.0 == set).map(|x| x.1)
}

impl IconSet {
    #[allow(dead_code)] // used by tests and kept for building rules in code
    /// A set with the usual thresholds: equal percent steps (0, 33, 67 for three icons).
    pub fn standard(set: &str) -> IconSet {
        let n = icon_count(set).unwrap_or(3);
        let steps = (0..n).map(|i| IconStep { at: Cfvo::new("percent", &format!("{}", (i as f64 * 100.0 / n as f64).round())), gte: true }).collect();
        IconSet { set: set.into(), steps, reverse: false, show_value: true }
    }
}

/// The condition of a rule. Formulas (`f1`, `f2`, `formula`) are invariant text without "=".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Kind {
    /// Cell value compared with one or two values (between, notBetween, equal, notEqual,
    /// greaterThan, lessThan, greaterThanOrEqual, lessThanOrEqual).
    CellIs { op: String, f1: String, #[serde(default)] f2: Option<String> },
    /// contains, notContains, beginsWith, endsWith (case-insensitive)
    Text { op: String, text: String },
    /// yesterday, today, tomorrow, last7Days, lastWeek, thisWeek, nextWeek, lastMonth,
    /// thisMonth, nextMonth
    TimePeriod { period: String },
    Duplicate { unique: bool },
    Blanks { not: bool },
    Errors { not: bool },
    /// Top (or bottom) N items or N percent of the range.
    Top { rank: u32, percent: bool, bottom: bool },
    /// Above (or below) the average of the range, optionally by 1–3 standard deviations.
    Average { above: bool, equal: bool, std_dev: u32 },
    /// TRUE (or a non-zero number) formats the cell.
    Expression { formula: String },
    /// Two or three colors, interpolated between the points (GRD-FMT-024).
    ColorScale { points: Vec<ScalePoint> },
    DataBar(DataBar),
    IconSet(IconSet),
}

impl Kind {
    /// Color scales, data bars and icon sets: they draw on numbers instead of testing a
    /// condition, and have no format of their own.
    pub fn is_visual(&self) -> bool {
        matches!(self, Kind::ColorScale { .. } | Kind::DataBar(_) | Kind::IconSet(_))
    }

    /// The thresholds of a visual rule.
    pub fn cfvos_mut(&mut self) -> Vec<&mut Cfvo> {
        match self {
            Kind::ColorScale { points } => points.iter_mut().map(|p| &mut p.at).collect(),
            Kind::DataBar(b) => vec![&mut b.min, &mut b.max],
            Kind::IconSet(i) => i.steps.iter_mut().map(|s| &mut s.at).collect(),
            _ => Vec::new(),
        }
    }
}

pub const CELL_OPS: &[&str] = &["between", "notBetween", "equal", "notEqual", "greaterThan", "lessThan", "greaterThanOrEqual", "lessThanOrEqual"];
pub const TEXT_OPS: &[&str] = &["contains", "notContains", "beginsWith", "endsWith"];
pub const PERIODS: &[&str] = &["yesterday", "today", "tomorrow", "last7Days", "lastWeek", "thisWeek", "nextWeek", "lastMonth", "thisMonth", "nextMonth"];

#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub kind: Kind,
    pub format: CfFormat,
    pub ranges: Vec<Range>,
    pub stop: bool,
}

impl Rule {
    /// Formulas are relative to this cell.
    pub fn base(&self) -> (u32, u32) {
        self.ranges.first().map(|g| (g.start.row, g.start.col)).unwrap_or((0, 0))
    }

    /// The rule's formulas, mutable (renaming sheets rewrites them).
    pub(super) fn formulas_mut(&mut self) -> Vec<&mut String> {
        match &mut self.kind {
            Kind::CellIs { f1, f2, .. } => {
                let mut v = vec![f1];
                if let Some(f) = f2.as_mut() {
                    v.push(f);
                }
                v
            }
            Kind::Expression { formula } => vec![formula],
            k => k.cfvos_mut().into_iter().filter(|c| c.has_value()).map(|c| &mut c.value).collect(),
        }
    }

    fn check(&self) -> Result<(), String> {
        if self.ranges.is_empty() {
            return Err("APPLIES".into());
        }
        self.format.check()?;
        match &self.kind {
            Kind::CellIs { op, f1, f2 } => {
                if !CELL_OPS.contains(&op.as_str()) {
                    return Err(format!("bad operator {op}"));
                }
                parser::parse(f1).map_err(|_| "FORMULA".to_string())?;
                if op.contains("etween") {
                    parser::parse(f2.as_deref().ok_or("VALUE")?).map_err(|_| "FORMULA".to_string())?;
                }
            }
            Kind::Text { op, .. } if !TEXT_OPS.contains(&op.as_str()) => return Err(format!("bad text operator {op}")),
            Kind::TimePeriod { period } if !PERIODS.contains(&period.as_str()) => return Err(format!("bad period {period}")),
            Kind::Top { rank, percent, .. } if *rank == 0 || (*percent && *rank > 100) || *rank > 1000 => return Err("RANK".into()),
            Kind::Average { std_dev, .. } if *std_dev > 3 => return Err("bad standard deviations".into()),
            Kind::Expression { formula } => {
                parser::parse(formula).map_err(|_| "FORMULA".to_string())?;
            }
            Kind::ColorScale { points } => {
                if !(2..=3).contains(&points.len()) {
                    return Err("bad color scale".into());
                }
                for p in points {
                    check_cfvo(&p.at, false)?;
                    check_color(&p.color)?;
                }
            }
            Kind::DataBar(b) => {
                check_cfvo(&b.min, true)?;
                check_cfvo(&b.max, true)?;
                check_color(&b.color)?;
                for c in [&b.border, &b.negative_color].into_iter().flatten() {
                    check_color(c)?;
                }
                if !["auto", "middle", "none"].contains(&b.axis.as_str()) || !["context", "leftToRight", "rightToLeft"].contains(&b.direction.as_str()) {
                    return Err("bad data bar".into());
                }
                if b.max_length > 100 || b.min_length > b.max_length {
                    return Err("LENGTH".into());
                }
            }
            Kind::IconSet(i) => {
                if icon_count(&i.set) != Some(i.steps.len()) {
                    return Err(format!("bad icon set {}", i.set));
                }
                for st in &i.steps {
                    check_cfvo(&st.at, false)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

fn check_color(c: &str) -> Result<(), String> {
    if super::style::norm_color(c).as_deref() == Some(c) { Ok(()) } else { Err(format!("bad color {c}")) }
}

fn check_cfvo(c: &Cfvo, bar: bool) -> Result<(), String> {
    if !CFVO_TYPES.contains(&c.kind.as_str()) || (!bar && c.kind.starts_with("auto")) {
        return Err(format!("bad threshold type {}", c.kind));
    }
    if c.has_value() {
        if c.value.trim().is_empty() {
            return Err("VALUE".into());
        }
        parser::parse(&c.value).map_err(|_| "FORMULA".to_string())?;
    }
    Ok(())
}

/* ---------------------------------------------------------------- the interface's form */

/// A rule as the interface shows and edits it: values and formulas in the locale ("=A1>5",
/// "1,5"), the ranges as text ("$A$1:$B$5;$D$2").
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleView {
    pub kind: Kind,
    pub format: CfFormat,
    pub applies: String,
    pub stop: bool,
}

/// A value typed in a rule ("100", "1,5", "abc", "=B1") as invariant formula text.
fn entry_to_formula(s: &str, loc: Locale) -> Result<String, String> {
    let t = s.trim();
    if let Some(f) = t.strip_prefix('=') {
        let inv = locale::formula_to_invariant(f, loc);
        parser::parse(&inv).map_err(|_| "FORMULA".to_string())?;
        return Ok(inv);
    }
    if t.is_empty() {
        return Err("VALUE".into());
    }
    if let Some(r) = locale::recognize(t, loc) {
        return Ok(format!("{}", r.value));
    }
    Ok(format!("\"{}\"", t.replace('"', "\"\"")))
}

/// The other way: a number or text constant as typed, anything else as "=formula".
fn formula_to_entry(f: &str, loc: Locale) -> String {
    match parser::parse(f) {
        Ok(Expr::Number(n)) => super::numfmt::general(n, loc),
        Ok(Expr::Neg(a)) if matches!(*a, Expr::Number(_)) => {
            let Expr::Number(n) = *a else { unreachable!() };
            super::numfmt::general(-n, loc)
        }
        Ok(Expr::Text(s)) => s,
        _ => format!("={}", locale::formula_to_local(f, loc)),
    }
}

/// "$A$1:$B$5;$D$2" (list separator of the locale).
pub fn applies_text(ranges: &[Range], loc: Locale) -> String {
    let abs = |r: &CellRef| CellRef { row_abs: true, col_abs: true, ..*r }.to_a1();
    let sep = loc.arg_sep.to_string();
    ranges
        .iter()
        .map(|g| if g.rows() == 1 && g.cols() == 1 { abs(&g.start) } else { format!("{}:{}", abs(&g.start), abs(&g.end)) })
        .collect::<Vec<_>>()
        .join(&sep)
}

/// Reads "A1:B5, D2", "=$A$1:$B$5;$D$2" or "A1:B5 D2". Error "APPLIES".
pub fn parse_applies(s: &str) -> Result<Vec<Range>, String> {
    let t = s.trim().trim_start_matches('=');
    let mut out = Vec::new();
    for part in t.split([',', ';', ' ']).map(str::trim).filter(|p| !p.is_empty()) {
        let (a, b) = part.split_once(':').unwrap_or((part, part));
        let (Some(a), Some(b)) = (CellRef::parse(a.trim()), CellRef::parse(b.trim())) else { return Err("APPLIES".into()) };
        out.push(Range::new(CellRef::new(a.row, a.col), CellRef::new(b.row, b.col)));
    }
    if out.is_empty() { Err("APPLIES".into()) } else { Ok(out) }
}

impl Rule {
    pub fn view(&self, loc: Locale) -> RuleView {
        let kind = match &self.kind {
            Kind::CellIs { op, f1, f2 } => Kind::CellIs { op: op.clone(), f1: formula_to_entry(f1, loc), f2: f2.as_deref().map(|f| formula_to_entry(f, loc)) },
            Kind::Expression { formula } => Kind::Expression { formula: format!("={}", locale::formula_to_local(formula, loc)) },
            k => {
                let mut k = k.clone();
                for c in k.cfvos_mut().into_iter().filter(|c| c.has_value()) {
                    c.value = formula_to_entry(&c.value, loc);
                }
                k
            }
        };
        RuleView { kind, format: self.format.clone(), applies: applies_text(&self.ranges, loc), stop: self.stop }
    }

    /// A rule from the interface. Errors: APPLIES, VALUE, FORMULA, RANK or an invalid field.
    pub fn from_view(v: RuleView, loc: Locale) -> Result<Rule, String> {
        let kind = match v.kind {
            Kind::CellIs { op, f1, f2 } => {
                let between = op.contains("etween");
                Kind::CellIs {
                    f1: entry_to_formula(&f1, loc)?,
                    f2: if between { Some(entry_to_formula(f2.as_deref().unwrap_or(""), loc)?) } else { None },
                    op,
                }
            }
            Kind::Expression { formula } => {
                let f = formula.trim();
                let f = f.strip_prefix('=').unwrap_or(f);
                if f.trim().is_empty() {
                    return Err("FORMULA".into());
                }
                Kind::Expression { formula: locale::formula_to_invariant(f, loc) }
            }
            Kind::Text { text, .. } if text.is_empty() => return Err("VALUE".into()),
            mut k => {
                for c in k.cfvos_mut() {
                    if c.has_value() {
                        c.value = entry_to_formula(&c.value, loc)?;
                    } else {
                        c.value.clear();
                    }
                }
                k
            }
        };
        // Scales, bars and icons have no format and never stop the rules below
        let visual = kind.is_visual();
        let rule = Rule {
            format: if visual { CfFormat::default() } else { v.format },
            stop: v.stop && !visual,
            kind,
            ranges: parse_applies(&v.applies)?,
        };
        rule.check()?;
        Ok(rule)
    }
}

/* ---------------------------------------------------------------- evaluation */

/// The conditional format shown on a cell.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CfCell {
    pub row: u32,
    pub col: u32,
    #[serde(flatten)]
    pub format: CfFormat,
    /// The value shown with the rule's number format, when it has one ("" = value hidden by
    /// a data bar or icon set that shows the bar or icon only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Color asked by that number format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bar: Option<BarView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<IconView>,
}

/// A data bar as drawn in its cell: from `start` to `end`, in percent of the cell width.
#[derive(Serialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BarView {
    pub start: f64,
    pub end: f64,
    pub color: String,
    pub gradient: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border: Option<String>,
    /// Position of the axis between negative and positive bars (percent), if drawn
    #[serde(skip_serializing_if = "Option::is_none")]
    pub axis: Option<f64>,
}

#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct IconView {
    pub set: String,
    pub index: u32,
}

/// What a rule needs computed over its whole range before testing cells.
enum Prepared {
    None,
    /// CellIs / Expression: parsed formulas
    Formulas(Vec<Expr>),
    /// Duplicate: how many times each value occurs
    Counts(HashMap<String, usize>),
    /// Top: the threshold (None = no numbers)
    Threshold(Option<f64>),
    /// Average: mean and standard deviation
    Stats(Option<(f64, f64)>),
    /// TimePeriod: today's serial
    Today(f64),
    /// Color scale: the points' values and colors (None = no numbers in the range)
    Scale(Option<Vec<(f64, [u8; 3])>>),
    /// Data bar: lowest and highest value of the scale
    Bar(Option<(f64, f64)>),
    /// Icon set: the thresholds of icons 1…n-1
    Icons(Option<Vec<f64>>),
}

fn dup_key(v: &Value) -> Option<String> {
    match v {
        Value::Empty | Value::Error(_) => None,
        Value::Text(s) if s.is_empty() => None,
        Value::Text(s) => Some(format!("t{}", s.to_lowercase())),
        Value::Number(n) => Some(format!("n{n}")),
        Value::Bool(b) => Some(format!("b{b}")),
    }
}

/// The values stored in the rule's ranges (empty cells left out).
fn stored(sheet: &Sheet, ranges: &[Range]) -> Vec<Value> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (k, c) in &sheet.cells {
        if ranges.iter().any(|g| g.contains(k.0, k.1)) && seen.insert(*k) {
            out.push(c.value.clone());
        }
    }
    out
}

/// The numbers of the rule's range, sorted.
fn numbers(sheet: &Sheet, ranges: &[Range]) -> Vec<f64> {
    let mut nums: Vec<f64> = stored(sheet, ranges).into_iter().filter_map(|v| if let Value::Number(n) = v { Some(n) } else { None }).collect();
    nums.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    nums
}

/// Inclusive percentile (as PERCENTILE.INC) of sorted numbers; `p` from 0 to 1.
fn percentile(nums: &[f64], p: f64) -> f64 {
    let p = p.clamp(0.0, 1.0);
    let pos = p * (nums.len() - 1) as f64;
    let (i, frac) = (pos.floor() as usize, pos - pos.floor());
    if i + 1 < nums.len() { nums[i] + frac * (nums[i + 1] - nums[i]) } else { nums[i] }
}

/// The value of a threshold over the sorted numbers of the range (not empty).
fn cfvo_value(c: &Cfvo, nums: &[f64], rule: &Rule, ctx: &dyn Context) -> Option<f64> {
    let (lo, hi) = (nums[0], nums[nums.len() - 1]);
    let given = || {
        let e = parser::parse(&c.value).ok()?;
        match formula_at(&e, rule.base(), rule.base(), ctx) {
            Value::Number(n) => Some(n),
            _ => None,
        }
    };
    match c.kind.as_str() {
        "min" => Some(lo),
        "max" => Some(hi),
        // Automatic ends of a data bar: zero unless the values cross it
        "autoMin" => Some(lo.min(0.0)),
        "autoMax" => Some(hi.max(0.0)),
        "percent" => given().map(|p| lo + p / 100.0 * (hi - lo)),
        "percentile" => given().map(|p| percentile(nums, p / 100.0)),
        _ => given(),
    }
}

fn rgb(hex: &str) -> [u8; 3] {
    let v = u32::from_str_radix(hex, 16).unwrap_or(0);
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}

/// The color of a value on a color scale (points in increasing order).
fn scale_color(points: &[(f64, [u8; 3])], v: f64) -> String {
    let hex = |c: [u8; 3]| format!("{:02X}{:02X}{:02X}", c[0], c[1], c[2]);
    let (first, last) = (points[0], points[points.len() - 1]);
    if v <= first.0 {
        return hex(first.1);
    }
    if v >= last.0 {
        return hex(last.1);
    }
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        if v <= b.0 {
            let t = if b.0 > a.0 { (v - a.0) / (b.0 - a.0) } else { 1.0 };
            let mix = |i: usize| (a.1[i] as f64 + t * (b.1[i] as f64 - a.1[i] as f64)).round() as u8;
            return hex([mix(0), mix(1), mix(2)]);
        }
    }
    hex(last.1)
}

/// Where the bar of `v` goes, given the ends of the scale.
fn bar_of(b: &DataBar, (lo, hi): (f64, f64), v: f64) -> BarView {
    let r1 = |x: f64| (x * 1000.0).round() / 10.0;
    let (min_l, max_l) = (b.min_length as f64 / 100.0, b.max_length as f64 / 100.0);
    let negative = v < 0.0;
    let color = if negative { b.negative_color.clone().unwrap_or_else(|| b.color.clone()) } else { b.color.clone() };
    let with_axis = b.axis == "middle" || (b.axis == "auto" && lo < 0.0);
    let (mut start, mut end, mut axis) = if with_axis {
        let (pos, span_neg, span_pos) = if b.axis == "middle" {
            let m = lo.abs().max(hi.abs()).max(f64::MIN_POSITIVE);
            (0.5, m, m)
        } else if hi <= 0.0 {
            (1.0, -lo, 0.0)
        } else {
            (-lo / (hi - lo), -lo, hi)
        };
        let part = |x: f64, span: f64| if span > 0.0 { (x / span).clamp(0.0, 1.0) } else { 0.0 };
        if negative { (pos - pos * part(-v, span_neg), pos, Some(pos)) } else { (pos, pos + (1.0 - pos) * part(v, span_pos), Some(pos)) }
    } else {
        let f = if hi > lo { ((v - lo) / (hi - lo)).clamp(0.0, 1.0) } else if v >= hi { 1.0 } else { 0.0 };
        (0.0, min_l + f * (max_l - min_l), None)
    };
    if b.direction == "rightToLeft" {
        (start, end) = (1.0 - end, 1.0 - start);
        axis = axis.map(|a| 1.0 - a);
    }
    BarView { start: r1(start), end: r1(end), color, gradient: b.gradient, border: b.border.clone(), axis: axis.map(r1) }
}

fn prepare(rule: &Rule, sheet: &Sheet, ctx: &dyn Context) -> Prepared {
    match &rule.kind {
        Kind::ColorScale { points } => {
            let nums = numbers(sheet, &rule.ranges);
            if nums.is_empty() {
                return Prepared::Scale(None);
            }
            let mut pts: Vec<(f64, [u8; 3])> = Vec::new();
            for p in points {
                let Some(v) = cfvo_value(&p.at, &nums, rule, ctx) else { return Prepared::Scale(None) };
                // A point below the one before it is taken at that one (thresholds only grow)
                let v = pts.last().map_or(v, |l| v.max(l.0));
                pts.push((v, rgb(&p.color)));
            }
            Prepared::Scale(Some(pts))
        }
        Kind::DataBar(b) => {
            let nums = numbers(sheet, &rule.ranges);
            if nums.is_empty() {
                return Prepared::Bar(None);
            }
            let ends = cfvo_value(&b.min, &nums, rule, ctx).zip(cfvo_value(&b.max, &nums, rule, ctx));
            Prepared::Bar(ends.map(|(lo, hi)| (lo, hi.max(lo))))
        }
        Kind::IconSet(i) => {
            let nums = numbers(sheet, &rule.ranges);
            if nums.is_empty() {
                return Prepared::Icons(None);
            }
            let th: Option<Vec<f64>> = i.steps.iter().skip(1).map(|st| cfvo_value(&st.at, &nums, rule, ctx)).collect();
            Prepared::Icons(th)
        }
        Kind::CellIs { f1, f2, .. } => {
            let mut v: Vec<Expr> = parser::parse(f1).into_iter().collect();
            v.extend(f2.as_deref().and_then(|f| parser::parse(f).ok()));
            Prepared::Formulas(v)
        }
        Kind::Expression { formula } => Prepared::Formulas(parser::parse(formula).into_iter().collect()),
        Kind::Duplicate { .. } => {
            let mut counts = HashMap::new();
            for v in stored(sheet, &rule.ranges) {
                if let Some(k) = dup_key(&v) {
                    *counts.entry(k).or_insert(0) += 1;
                }
            }
            Prepared::Counts(counts)
        }
        Kind::Top { rank, percent, bottom } => {
            let mut nums: Vec<f64> = stored(sheet, &rule.ranges).into_iter().filter_map(|v| if let Value::Number(n) = v { Some(n) } else { None }).collect();
            if nums.is_empty() {
                return Prepared::Threshold(None);
            }
            nums.sort_by(|a, b| if *bottom { a.partial_cmp(b) } else { b.partial_cmp(a) }.unwrap_or(Ordering::Equal));
            let n = if *percent { ((nums.len() as f64) * (*rank as f64) / 100.0).floor().max(1.0) as usize } else { *rank as usize };
            Prepared::Threshold(Some(nums[n.min(nums.len()) - 1]))
        }
        Kind::Average { .. } => {
            let nums: Vec<f64> = stored(sheet, &rule.ranges).into_iter().filter_map(|v| if let Value::Number(n) = v { Some(n) } else { None }).collect();
            if nums.is_empty() {
                return Prepared::Stats(None);
            }
            let mean = nums.iter().sum::<f64>() / nums.len() as f64;
            // Population standard deviation [UNVERIFIED which one the reference uses]
            let sd = (nums.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / nums.len() as f64).sqrt();
            Prepared::Stats(Some((mean, sd)))
        }
        Kind::TimePeriod { .. } => Prepared::Today(locale::now_serial(false)),
        _ => Prepared::None,
    }
}

/// Evaluates a formula of the rule for the cell at `at` (references moved from the base).
fn formula_at(e: &Expr, base: (u32, u32), at: (u32, u32), ctx: &dyn Context) -> Value {
    let moved = parser::shift(e, at.0 as i64 - base.0 as i64, at.1 as i64 - base.1 as i64);
    eval::eval(&moved, ctx)
}

fn is_true(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        Value::Number(n) => *n != 0.0,
        _ => false,
    }
}

fn month_of(serial: f64) -> Option<(i32, u32)> {
    locale::serial_to_date(serial).map(|d| (d.year, d.month))
}

fn add_months((y, m): (i32, u32), delta: i32) -> (i32, u32) {
    let n = y * 12 + m as i32 - 1 + delta;
    (n.div_euclid(12), (n.rem_euclid(12) + 1) as u32)
}

fn test(rule: &Rule, prep: &Prepared, at: (u32, u32), ctx: &dyn Context) -> bool {
    let v = ctx.value(at.0, at.1);
    match (&rule.kind, prep) {
        (Kind::CellIs { op, .. }, Prepared::Formulas(fs)) => {
            if matches!(v, Value::Error(_)) || fs.is_empty() {
                return false;
            }
            let a = formula_at(&fs[0], rule.base(), at, ctx);
            if matches!(a, Value::Error(_)) {
                return false;
            }
            let c = eval::compare(&v, &a);
            match op.as_str() {
                "equal" => c == Ordering::Equal,
                "notEqual" => c != Ordering::Equal,
                "greaterThan" => c == Ordering::Greater,
                "lessThan" => c == Ordering::Less,
                "greaterThanOrEqual" => c != Ordering::Less,
                "lessThanOrEqual" => c != Ordering::Greater,
                _ => {
                    let Some(f2) = fs.get(1) else { return false };
                    let b = formula_at(f2, rule.base(), at, ctx);
                    if matches!(b, Value::Error(_)) {
                        return false;
                    }
                    // Between includes both ends, in either order.
                    let (lo, hi) = if eval::compare(&a, &b) == Ordering::Greater { (b, a) } else { (a, b) };
                    let inside = eval::compare(&v, &lo) != Ordering::Less && eval::compare(&v, &hi) != Ordering::Greater;
                    if op == "between" { inside } else { !inside }
                }
            }
        }
        (Kind::Text { op, text }, _) => {
            let Ok(s) = eval::to_text(&v) else { return false };
            let (s, t) = (s.to_lowercase(), text.to_lowercase());
            match op.as_str() {
                "contains" => s.contains(&t),
                "notContains" => !s.contains(&t),
                "beginsWith" => s.starts_with(&t),
                _ => s.ends_with(&t),
            }
        }
        (Kind::TimePeriod { period }, Prepared::Today(today)) => {
            let Value::Number(n) = v else { return false };
            let (d, t) = (n.floor(), *today);
            let week_start = t - locale::serial_to_date(t).map(|p| p.weekday as f64).unwrap_or(0.0);
            match period.as_str() {
                "yesterday" => d == t - 1.0,
                "today" => d == t,
                "tomorrow" => d == t + 1.0,
                "last7Days" => d >= t - 6.0 && d <= t,
                "lastWeek" => d >= week_start - 7.0 && d < week_start,
                "thisWeek" => d >= week_start && d < week_start + 7.0,
                "nextWeek" => d >= week_start + 7.0 && d < week_start + 14.0,
                _ => {
                    let delta = match period.as_str() {
                        "lastMonth" => -1,
                        "nextMonth" => 1,
                        _ => 0,
                    };
                    match (month_of(d), month_of(t)) {
                        (Some(a), Some(b)) => a == add_months(b, delta),
                        _ => false,
                    }
                }
            }
        }
        (Kind::Duplicate { unique }, Prepared::Counts(counts)) => match dup_key(&v) {
            Some(k) => {
                let n = counts.get(&k).copied().unwrap_or(0);
                if *unique { n == 1 } else { n > 1 }
            }
            None => false,
        },
        (Kind::Blanks { not }, _) => {
            let blank = match &v {
                Value::Empty => true,
                Value::Text(s) => s.trim().is_empty(),
                _ => false,
            };
            blank != *not
        }
        (Kind::Errors { not }, _) => matches!(v, Value::Error(_)) != *not,
        (Kind::Top { bottom, .. }, Prepared::Threshold(Some(th))) => match v {
            Value::Number(n) => if *bottom { n <= *th } else { n >= *th },
            _ => false,
        },
        (Kind::Average { above, equal, std_dev }, Prepared::Stats(Some((mean, sd)))) => match v {
            Value::Number(n) => {
                let k = *std_dev as f64 * sd;
                match (*above, *equal) {
                    (true, false) => n > mean + k,
                    (true, true) => n >= mean + k,
                    (false, false) => n < mean - k,
                    (false, true) => n <= mean - k,
                }
            }
            _ => false,
        },
        (Kind::Expression { .. }, Prepared::Formulas(fs)) => fs.first().is_some_and(|f| is_true(&formula_at(f, rule.base(), at, ctx))),
        _ => false,
    }
}

/// What the rules give one cell, while evaluating.
#[derive(Default)]
struct Found {
    format: CfFormat,
    bar: Option<BarView>,
    icon: Option<IconView>,
    hide_value: bool,
}

/// Applies a color scale, data bar or icon set to the cell's value. Only numbers take them;
/// a higher rule of the same kind wins.
fn draw(rule: &Rule, prep: &Prepared, v: &Value, out: &mut Found) {
    let Value::Number(n) = *v else { return };
    match (&rule.kind, prep) {
        (Kind::ColorScale { .. }, Prepared::Scale(Some(pts))) => out.format.fill_missing(&CfFormat { fill: Some(scale_color(pts, n)), ..Default::default() }),
        (Kind::DataBar(b), Prepared::Bar(Some(ends))) if out.bar.is_none() => {
            out.bar = Some(bar_of(b, *ends, n));
            out.hide_value |= !b.show_value;
        }
        (Kind::IconSet(i), Prepared::Icons(Some(th))) if out.icon.is_none() => {
            let mut index = 0;
            for (k, t) in th.iter().enumerate() {
                if if i.steps[k + 1].gte { n >= *t } else { n > *t } {
                    index = k + 1;
                }
            }
            if i.reverse {
                index = i.steps.len() - 1 - index;
            }
            out.icon = Some(IconView { set: i.set.clone(), index: index as u32 });
            out.hide_value |= !i.show_value;
        }
        _ => {}
    }
}

/// The conditional formats of the cells of `area` (only cells some rule formats).
pub(super) fn evaluate(sheet: &Sheet, ctx: &dyn Context, area: Range) -> Vec<CfCell> {
    if sheet.cf.is_empty() {
        return Vec::new();
    }
    locale::set_current(sheet.locale);
    let mut found: HashMap<(u32, u32), Found> = HashMap::new();
    let mut stopped: HashSet<(u32, u32)> = HashSet::new();
    for rule in &sheet.cf {
        let prep = prepare(rule, sheet, ctx);
        let visual = rule.kind.is_visual();
        let mut done = HashSet::new();
        for g in &rule.ranges {
            let (r1, c1) = (g.start.row.max(area.start.row), g.start.col.max(area.start.col));
            let (r2, c2) = (g.end.row.min(area.end.row), g.end.col.min(area.end.col));
            if r1 > r2 || c1 > c2 {
                continue;
            }
            for r in r1..=r2 {
                for c in c1..=c2 {
                    if stopped.contains(&(r, c)) || !done.insert((r, c)) {
                        continue;
                    }
                    if visual {
                        let v = ctx.value(r, c);
                        if matches!(v, Value::Number(_)) {
                            draw(rule, &prep, &v, found.entry((r, c)).or_default());
                        }
                    } else if test(rule, &prep, (r, c), ctx) {
                        found.entry((r, c)).or_default().format.fill_missing(&rule.format);
                        if rule.stop {
                            stopped.insert((r, c));
                        }
                    }
                }
            }
        }
    }
    let mut out: Vec<CfCell> = found
        .into_iter()
        .filter(|(_, f)| !f.format.is_empty() || f.bar.is_some() || f.icon.is_some())
        .map(|((row, col), f)| {
            let shown = f.format.number_format.as_deref().map(|nf| super::numfmt::render(&ctx.value(row, col), nf, sheet.locale));
            let (display, num_color) = if f.hide_value { (Some(String::new()), None) } else { (shown.as_ref().map(|s| s.text.clone()), shown.and_then(|s| s.color)) };
            CfCell { row, col, display, num_color, format: f.format, bar: f.bar, icon: f.icon }
        })
        .collect();
    out.sort_by_key(|c| (c.row, c.col));
    out
}

/* ---------------------------------------------------------------- editing */

/// `g` without the cells of `cut`: up to four rectangles.
pub fn subtract(g: &Range, cut: &Range) -> Vec<Range> {
    let (r1, c1) = (g.start.row.max(cut.start.row), g.start.col.max(cut.start.col));
    let (r2, c2) = (g.end.row.min(cut.end.row), g.end.col.min(cut.end.col));
    if r1 > r2 || c1 > c2 {
        return vec![*g];
    }
    let rect = |a: u32, b: u32, c: u32, d: u32| Range::new(CellRef::new(a, b), CellRef::new(c, d));
    let mut out = Vec::new();
    if g.start.row < r1 {
        out.push(rect(g.start.row, g.start.col, r1 - 1, g.end.col));
    }
    if r2 < g.end.row {
        out.push(rect(r2 + 1, g.start.col, g.end.row, g.end.col));
    }
    if g.start.col < c1 {
        out.push(rect(r1, g.start.col, r2, c1 - 1));
    }
    if c2 < g.end.col {
        out.push(rect(r1, c2 + 1, r2, g.end.col));
    }
    out
}

impl Sheet {
    pub fn cf_rules(&self) -> &[Rule] {
        &self.cf
    }

    /// Replaces the rules (Rules Manager, OK) as one undo step.
    pub fn set_cf(&mut self, rules: Vec<Rule>, label: &str) {
        let before = std::mem::replace(&mut self.cf, rules);
        let at = self.cf.first().or(before.first()).and_then(|r| r.ranges.first().copied()).unwrap_or(Range::new(CellRef::new(0, 0), CellRef::new(0, 0)));
        self.record_cf(label.into(), at, before);
    }

    /// A new rule goes to the top of the list.
    pub fn add_cf(&mut self, rule: Rule) {
        let mut rules = self.cf.clone();
        rules.insert(0, rule);
        self.set_cf(rules, "cf_new");
    }

    /// Clear Rules: from the cells of `area`, or (None) from the entire sheet. Rules are
    /// trimmed; those left with no cells go. Returns false when nothing changed.
    pub fn clear_cf(&mut self, area: Option<Range>) -> bool {
        let rules: Vec<Rule> = match area {
            None => Vec::new(),
            Some(cut) => trim_rules(&self.cf, &cut),
        };
        if rules == self.cf {
            return false;
        }
        self.set_cf(rules, "cf_clear");
        true
    }
}

/// A rule keeping only some of its rectangles (or parts of them): formulas keep reading the
/// same cells although the first cell, which they are relative to, moves.
fn with_ranges(r: &Rule, ranges: Vec<Range>) -> Rule {
    let mut rule = Rule { ranges, ..r.clone() };
    let (old, new) = (r.base(), rule.base());
    if old != new {
        for f in rule.formulas_mut() {
            if let Ok(e) = parser::parse(f) {
                *f = parser::to_text(&parser::shift(&e, new.0 as i64 - old.0 as i64, new.1 as i64 - old.1 as i64));
            }
        }
    }
    rule
}

/// The rules without the cells of `cut`; rules left with no cells go.
pub(super) fn trim_rules(rules: &[Rule], cut: &Range) -> Vec<Rule> {
    rules
        .iter()
        .filter_map(|r| {
            let ranges: Vec<Range> = r.ranges.iter().flat_map(|g| subtract(g, cut)).collect();
            (!ranges.is_empty()).then(|| with_ranges(r, ranges))
        })
        .collect()
}

/// The parts of the rules inside `area` (copying cells copies their rules).
pub(super) fn rules_inside(rules: &[Rule], area: &Range) -> Vec<Rule> {
    rules
        .iter()
        .filter_map(|r| {
            let ranges: Vec<Range> = r
                .ranges
                .iter()
                .filter_map(|g| {
                    let (r1, c1) = (g.start.row.max(area.start.row), g.start.col.max(area.start.col));
                    let (r2, c2) = (g.end.row.min(area.end.row), g.end.col.min(area.end.col));
                    (r1 <= r2 && c1 <= c2).then(|| Range::new(CellRef::new(r1, c1), CellRef::new(r2, c2)))
                })
                .collect();
            (!ranges.is_empty()).then(|| with_ranges(r, ranges))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::locale::{EN, IT};
    use super::super::sheet::a1;
    use super::*;

    fn rg(s: &str) -> Vec<Range> {
        parse_applies(s).unwrap()
    }
    fn fill(hex: &str) -> CfFormat {
        CfFormat { fill: Some(hex.into()), ..Default::default() }
    }
    fn sheet(entries: &[(&str, &str)]) -> Sheet {
        let mut s = Sheet::new("S");
        for (at, v) in entries {
            let (r, c) = a1(at);
            s.set(r, c, v).unwrap();
        }
        s
    }
    fn shown(s: &Sheet, area: &str) -> Vec<(String, CfFormat)> {
        evaluate(s, s, rg(area)[0]).into_iter().map(|c| (CellRef::new(c.row, c.col).to_a1(), c.format)).collect()
    }
    fn cells(s: &Sheet, area: &str) -> Vec<String> {
        shown(s, area).into_iter().map(|x| x.0).collect()
    }
    fn rule(kind: Kind, applies: &str) -> Rule {
        Rule { kind, format: fill("FFC7CE"), ranges: rg(applies), stop: false }
    }
    fn cell_is(op: &str, f1: &str, f2: Option<&str>, applies: &str) -> Rule {
        rule(Kind::CellIs { op: op.into(), f1: f1.into(), f2: f2.map(String::from) }, applies)
    }

    fn num_sheet(vals: &[&str]) -> Sheet {
        let mut s = Sheet::new("S");
        for (i, v) in vals.iter().enumerate() {
            s.set(i as u32, 0, v).unwrap();
        }
        s
    }
    fn visual(kind: Kind, applies: &str) -> Rule {
        Rule { kind, format: CfFormat::default(), ranges: rg(applies), stop: false }
    }
    fn all(s: &Sheet) -> Vec<CfCell> {
        evaluate(s, s, rg("A1:A20")[0])
    }

    #[test]
    fn color_scales_interpolate_between_their_points() {
        let mut s = num_sheet(&["0", "50", "100", "x", "25"]);
        let p = |kind: &str, v: &str, color: &str| ScalePoint { at: Cfvo::new(kind, v), color: color.into() };
        s.add_cf(visual(Kind::ColorScale { points: vec![p("min", "", "000000"), p("max", "", "FFFFFF")] }, "A1:A5"));
        let fills: Vec<_> = all(&s).into_iter().map(|c| (c.row, c.format.fill.unwrap())).collect();
        assert_eq!(fills, [(0, "000000".into()), (1, "808080".into()), (2, "FFFFFF".into()), (4, "404040".into())], "text is not shaded");
        // Three colors with the middle at the 50th percentile (25 here: 0, 25, 50, 100)
        s.set_cf(vec![visual(Kind::ColorScale { points: vec![p("min", "", "FF0000"), p("percentile", "50", "FFFF00"), p("max", "", "00FF00")] }, "A1:A5")], "x");
        let c = all(&s);
        assert_eq!(c[1].format.fill.as_deref(), Some("CCFF00"), "50 is a fifth of the way from the middle (37.5) to 100");
        // All values equal: the lowest color
        let mut one = num_sheet(&["7", "7"]);
        one.add_cf(visual(Kind::ColorScale { points: vec![p("min", "", "FF0000"), p("max", "", "00FF00")] }, "A1:A2"));
        assert_eq!(all(&one)[0].format.fill.as_deref(), Some("FF0000"));
        // A scale colors below a rule's own fill, as a lower rule
        s.set_cf(vec![rule(Kind::CellIs { op: "greaterThan".into(), f1: "60".into(), f2: None }, "A1:A5"), visual(Kind::ColorScale { points: vec![p("min", "", "000000"), p("max", "", "FFFFFF")] }, "A1:A5")], "x");
        assert_eq!(all(&s)[2].format.fill.as_deref(), Some("FFC7CE"));
    }

    #[test]
    fn data_bars_measure_values_against_the_range() {
        let mut s = num_sheet(&["0", "50", "100", "abc"]);
        s.add_cf(visual(Kind::DataBar(DataBar::default()), "A1:A4"));
        let bars: Vec<_> = all(&s).into_iter().map(|c| { let b = c.bar.unwrap(); (b.start, b.end, b.axis) }).collect();
        assert_eq!(bars, [(0.0, 0.0, None), (0.0, 50.0, None), (0.0, 100.0, None)]);
        // 2007 lengths: from 10% to 90%
        s.set_cf(vec![visual(Kind::DataBar(DataBar { min_length: 10, max_length: 90, min: Cfvo::new("min", ""), max: Cfvo::new("max", ""), ..Default::default() }), "A1:A3")], "x");
        assert_eq!(all(&s).iter().map(|c| c.bar.as_ref().unwrap().end).collect::<Vec<_>>(), [10.0, 50.0, 90.0]);
        // Negative values: an axis where zero is, negative bars to its left in their color
        let mut n = num_sheet(&["-50", "0", "150"]);
        n.add_cf(visual(Kind::DataBar(DataBar::default()), "A1:A3"));
        let c = all(&n);
        let b = c[0].bar.as_ref().unwrap();
        assert_eq!((b.start, b.end, b.axis, b.color.as_str()), (0.0, 25.0, Some(25.0), "FF0000"));
        let b = c[2].bar.as_ref().unwrap();
        assert_eq!((b.start, b.end, b.color.as_str()), (25.0, 100.0, "638EC6"));
        // Axis in the middle, right to left, bar only
        n.set_cf(vec![visual(Kind::DataBar(DataBar { axis: "middle".into(), direction: "rightToLeft".into(), show_value: false, ..Default::default() }), "A1:A3")], "x");
        let c = all(&n);
        let b = c[2].bar.as_ref().unwrap();
        assert_eq!((b.start, b.end, b.axis), (0.0, 50.0, Some(50.0)));
        assert_eq!(c[2].display.as_deref(), Some(""), "the value is hidden");
    }

    #[test]
    fn icon_sets_split_values_into_categories() {
        let mut s = num_sheet(&["0", "10", "33", "34", "66", "67", "100", "x"]);
        s.add_cf(visual(Kind::IconSet(IconSet::standard("3Arrows")), "A1:A8"));
        let icons: Vec<u32> = all(&s).into_iter().map(|c| c.icon.unwrap().index).collect();
        assert_eq!(icons, [0, 0, 1, 1, 1, 2, 2], "≥ 33 and ≥ 67 of the range 0–100");
        let mut set = IconSet::standard("3Arrows");
        set.steps[1] = IconStep { at: Cfvo::new("num", "33"), gte: false };
        set.reverse = true;
        s.set_cf(vec![visual(Kind::IconSet(set), "A1:A8")], "x");
        let icons: Vec<u32> = all(&s).into_iter().map(|c| c.icon.unwrap().index).collect();
        assert_eq!(icons, [2, 2, 2, 1, 1, 0, 0], "> 33, reversed");
        assert_eq!(IconSet::standard("5Quarters").steps.iter().map(|x| x.at.value.as_str()).collect::<Vec<_>>(), ["0", "20", "40", "60", "80"]);
    }

    #[test]
    fn visual_rules_in_the_interface_form() {
        let v = RuleView {
            kind: Kind::ColorScale { points: vec![ScalePoint { at: Cfvo::new("num", "1,5"), color: "FF0000".into() }, ScalePoint { at: Cfvo::new("formula", "=SUM(B1;B2)"), color: "00FF00".into() }] },
            format: fill("FFC7CE"),
            applies: "A1:A5".into(),
            stop: true,
        };
        let r = Rule::from_view(v, IT).unwrap();
        let Kind::ColorScale { points } = &r.kind else { panic!() };
        assert_eq!((points[0].at.value.as_str(), points[1].at.value.as_str()), ("1.5", "SUM(B1,B2)"));
        assert!(r.format.is_empty() && !r.stop, "no format, never stops");
        let Kind::ColorScale { points } = r.view(IT).kind else { panic!() };
        assert_eq!((points[0].at.value.as_str(), points[1].at.value.as_str()), ("1,5", "=SUM(B1;B2)"));
        let bad = |kind: Kind| Rule::from_view(RuleView { kind, format: CfFormat::default(), applies: "A1".into(), stop: false }, EN).err();
        assert_eq!(bad(Kind::DataBar(DataBar { max: Cfvo::new("num", ""), ..Default::default() })).as_deref(), Some("VALUE"));
        assert_eq!(bad(Kind::DataBar(DataBar { min_length: 60, max_length: 50, ..Default::default() })).as_deref(), Some("LENGTH"));
        assert!(bad(Kind::IconSet(IconSet { set: "4Arrows".into(), ..IconSet::standard("3Arrows") })).is_some(), "wrong number of steps");
        // Renaming a sheet rewrites thresholds too
        let mut r = visual(Kind::DataBar(DataBar { max: Cfvo::new("formula", "Data!$B$1"), ..Default::default() }), "A1");
        assert_eq!(r.formulas_mut().len(), 1);
    }

    #[test]
    fn cell_value_rules() {
        let mut s = sheet(&[("A1", "5"), ("A2", "50"), ("A3", "150"), ("A4", "abc"), ("B1", "100")]);
        s.add_cf(cell_is("greaterThan", "B$1", None, "A1:A4"));
        // Text sorts after numbers, as in comparisons; the reference behaves the same
        assert_eq!(cells(&s, "A1:A5"), ["A3", "A4"]);
        s.set_cf(vec![cell_is("between", "100", Some("10"), "A1:A5")], "x");
        assert_eq!(cells(&s, "A1:A5"), ["A2"]);
        s.set_cf(vec![cell_is("lessThan", "10", None, "A1:A5")], "x");
        assert_eq!(cells(&s, "A1:A5"), ["A1", "A5"], "an empty cell counts as 0");
        s.set_cf(vec![cell_is("equal", "\"ABC\"", None, "A1:A5")], "x");
        assert_eq!(cells(&s, "A1:A5"), ["A4"]);
    }

    #[test]
    fn text_blanks_errors_duplicates() {
        let mut s = sheet(&[("A1", "Rossi Mario"), ("A2", "Bianchi"), ("A3", "=1/0"), ("A4", "rossi mario"), ("A5", "12"), ("A6", "12")]);
        s.set_cf(vec![rule(Kind::Text { op: "contains".into(), text: "ROSSI".into() }, "A1:A7")], "x");
        assert_eq!(cells(&s, "A1:A7"), ["A1", "A4"]);
        s.set_cf(vec![rule(Kind::Text { op: "beginsWith".into(), text: "bi".into() }, "A1:A7")], "x");
        assert_eq!(cells(&s, "A1:A7"), ["A2"]);
        s.set_cf(vec![rule(Kind::Blanks { not: false }, "A1:A7")], "x");
        assert_eq!(cells(&s, "A1:A7"), ["A7"]);
        s.set_cf(vec![rule(Kind::Errors { not: false }, "A1:A7")], "x");
        assert_eq!(cells(&s, "A1:A7"), ["A3"]);
        s.set_cf(vec![rule(Kind::Duplicate { unique: false }, "A1:A7")], "x");
        assert_eq!(cells(&s, "A1:A7"), ["A1", "A4", "A5", "A6"], "duplicates ignore case");
        s.set_cf(vec![rule(Kind::Duplicate { unique: true }, "A1:A7")], "x");
        assert_eq!(cells(&s, "A1:A7"), ["A2"]);
    }

    #[test]
    fn top_bottom_and_average() {
        let mut s = sheet(&[("A1", "1"), ("A2", "2"), ("A3", "3"), ("A4", "4"), ("A5", "5"), ("A6", "5"), ("A7", "x")]);
        s.set_cf(vec![rule(Kind::Top { rank: 2, percent: false, bottom: false }, "A1:A7")], "x");
        assert_eq!(cells(&s, "A1:A7"), ["A5", "A6"]);
        s.set_cf(vec![rule(Kind::Top { rank: 3, percent: false, bottom: false }, "A1:A7")], "x");
        assert_eq!(cells(&s, "A1:A7"), ["A4", "A5", "A6"]);
        s.set_cf(vec![rule(Kind::Top { rank: 2, percent: false, bottom: true }, "A1:A7")], "x");
        assert_eq!(cells(&s, "A1:A7"), ["A1", "A2"]);
        s.set_cf(vec![rule(Kind::Top { rank: 50, percent: true, bottom: false }, "A1:A7")], "x");
        assert_eq!(cells(&s, "A1:A7"), ["A4", "A5", "A6"]);
        // mean 3.33
        s.set_cf(vec![rule(Kind::Average { above: true, equal: false, std_dev: 0 }, "A1:A7")], "x");
        assert_eq!(cells(&s, "A1:A7"), ["A4", "A5", "A6"]);
        s.set_cf(vec![rule(Kind::Average { above: false, equal: false, std_dev: 1 }, "A1:A7")], "x");
        assert_eq!(cells(&s, "A1:A7"), ["A1"]);
    }

    #[test]
    fn formulas_are_relative_to_the_first_cell() {
        // Whole rows where column C says "Late"
        let mut s = sheet(&[("C2", "ok"), ("C3", "Late"), ("A3", "x")]);
        s.add_cf(rule(Kind::Expression { formula: "$C2=\"late\"".into() }, "A2:C4"));
        assert_eq!(cells(&s, "A1:D5"), ["A3", "B3", "C3"]);
        // Errors count as false; dates occurring
        s.set_cf(vec![rule(Kind::Expression { formula: "1/0".into() }, "A2:C4")], "x");
        assert!(cells(&s, "A1:D5").is_empty());
        let today = locale::now_serial(false);
        s.set(0, 5, &format!("{}", today - 1.0)).unwrap();
        s.set(1, 5, &format!("{}", today + 0.5)).unwrap();
        s.set_cf(vec![rule(Kind::TimePeriod { period: "yesterday".into() }, "F1:F2")], "x");
        assert_eq!(cells(&s, "F1:F2"), ["F1"]);
        s.set_cf(vec![rule(Kind::TimePeriod { period: "thisMonth".into() }, "F1:F2")], "x");
        assert!(cells(&s, "F1:F2").contains(&"F2".to_string()));
        s.set_cf(vec![rule(Kind::TimePeriod { period: "thisWeek".into() }, "F1:F2")], "x");
        assert!(cells(&s, "F1:F2").contains(&"F2".to_string()));
    }

    #[test]
    fn order_combining_and_stop_if_true() {
        let mut s = sheet(&[("A1", "10")]);
        let red_bold = Rule { format: CfFormat { fill: Some("FF0000".into()), bold: Some(true), ..Default::default() }, ..cell_is("greaterThan", "5", None, "A1") };
        let green_italic = Rule { format: CfFormat { fill: Some("00FF00".into()), italic: Some(true), ..Default::default() }, ..cell_is("greaterThan", "1", None, "A1") };
        s.set_cf(vec![red_bold.clone(), green_italic.clone()], "x");
        let f = &shown(&s, "A1")[0].1;
        assert_eq!((f.fill.as_deref(), f.bold, f.italic), (Some("FF0000"), Some(true), Some(true)), "higher wins, others combine");
        s.set_cf(vec![Rule { stop: true, ..red_bold }, green_italic], "x");
        assert_eq!(shown(&s, "A1")[0].1.italic, None);
        // A number format shows the value differently
        s.set_cf(vec![Rule { format: CfFormat { number_format: Some("0.00".into()), ..Default::default() }, ..cell_is("greaterThan", "5", None, "A1") }], "x");
        assert_eq!(evaluate(&s, &s, rg("A1")[0])[0].display.as_deref(), Some("10.00"));
    }

    #[test]
    fn interface_form_and_undo() {
        let v = RuleView { kind: Kind::CellIs { op: "between".into(), f1: "1,5".into(), f2: Some("=SUM(B1;B2)".into()) }, format: fill("FFC7CE"), applies: "=$A$1:$B$5;D2".into(), stop: false };
        let r = Rule::from_view(v, IT).unwrap();
        assert_eq!(r.kind, Kind::CellIs { op: "between".into(), f1: "1.5".into(), f2: Some("SUM(B1,B2)".into()) });
        assert_eq!(r.ranges.len(), 2);
        let back = r.view(IT);
        assert_eq!(back.applies, "$A$1:$B$5;$D$2");
        assert_eq!(back.kind, Kind::CellIs { op: "between".into(), f1: "1,5".into(), f2: Some("=SUM(B1;B2)".into()) });
        let text = Rule::from_view(RuleView { kind: Kind::CellIs { op: "equal".into(), f1: "abc".into(), f2: None }, format: fill("FFC7CE"), applies: "A1".into(), stop: true }, EN).unwrap();
        assert_eq!(text.kind, Kind::CellIs { op: "equal".into(), f1: "\"abc\"".into(), f2: None });
        assert_eq!(text.view(EN).kind, Kind::CellIs { op: "equal".into(), f1: "abc".into(), f2: None });
        let bad = |applies: &str, kind: Kind| Rule::from_view(RuleView { kind, format: CfFormat::default(), applies: applies.into(), stop: false }, EN).err();
        assert_eq!(bad("A0", Kind::Blanks { not: false }).as_deref(), Some("APPLIES"));
        assert_eq!(bad("A1", Kind::Expression { formula: "=1+".into() }).as_deref(), Some("FORMULA"));
        assert_eq!(bad("A1", Kind::Top { rank: 0, percent: false, bottom: false }).as_deref(), Some("RANK"));

        let mut s = sheet(&[("A1", "1")]);
        s.add_cf(r.clone());
        assert_eq!(s.history.undo_label(), Some("cf_new"));
        s.undo();
        assert!(s.cf_rules().is_empty());
        s.redo();
        assert_eq!(s.cf_rules().len(), 1);
    }

    #[test]
    fn clearing_from_a_selection_trims_rules() {
        let mut s = sheet(&[]);
        s.add_cf(rule(Kind::Expression { formula: "B1>0".into() }, "A1:C3"));
        s.add_cf(rule(Kind::Blanks { not: false }, "E5"));
        assert!(s.clear_cf(Some(rg("A1:A3")[0])));
        let r = &s.cf_rules()[1];
        assert_eq!(applies_text(&r.ranges, EN), "$B$1:$C$3");
        assert_eq!(r.kind, Kind::Expression { formula: "C1>0".into() }, "the formula keeps reading the same cells");
        assert!(s.clear_cf(Some(rg("E5")[0])));
        assert_eq!(s.cf_rules().len(), 1);
        assert!(!s.clear_cf(Some(rg("Z9")[0])));
        assert!(s.clear_cf(None));
        assert!(s.cf_rules().is_empty());
        assert_eq!(subtract(&rg("A1:C3")[0], &rg("B2")[0]).len(), 4);
    }
}
