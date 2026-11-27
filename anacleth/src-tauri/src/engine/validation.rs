//! Data validation (GRD-DAT-011/012): rules on ranges that restrict what can be typed, with
//! a drop-down list, an input message and an error alert.
//!
//! Rules live with the sheet's layout (`Dims`), so setting or clearing them is one undo step.
//! Formulas of a rule are invariant text without "=", relative to the top-left cell of its
//! first range, as in the file format. Values coming from pasting or from formulas are not
//! checked, as in the reference.

use super::address::Range;
use super::condfmt::subtract;
use super::eval::{self, Arg};
use super::parser::{self, Expr};
use super::value::Value;
use super::workbook::{Ctx, Workbook};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Validation {
    /// The areas of the rule (not exchanged with the interface: it sends the selection)
    #[serde(skip)]
    pub ranges: Vec<Range>,
    /// any, whole, decimal, list, date, time, textLength, custom
    pub kind: String,
    /// between, notBetween, equal, notEqual, greaterThan, lessThan, greaterThanOrEqual,
    /// lessThanOrEqual
    #[serde(default = "between")]
    pub op: String,
    #[serde(default)]
    pub f1: String,
    #[serde(default)]
    pub f2: String,
    #[serde(default = "yes")]
    pub allow_blank: bool,
    /// In-cell drop-down for lists
    #[serde(default = "yes")]
    pub dropdown: bool,
    #[serde(default)]
    pub show_prompt: bool,
    #[serde(default)]
    pub prompt_title: String,
    #[serde(default)]
    pub prompt: String,
    #[serde(default = "yes")]
    pub show_error: bool,
    /// stop, warning, information
    #[serde(default = "stop")]
    pub error_style: String,
    #[serde(default)]
    pub error_title: String,
    #[serde(default)]
    pub error: String,
}

fn between() -> String {
    "between".into()
}
fn stop() -> String {
    "stop".into()
}
fn yes() -> bool {
    true
}

/// Why an entry was refused, for the alert.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Refusal {
    pub style: String,
    pub title: String,
    pub text: String,
}

/// What the grid needs to draw: the areas with a rule, which have a list arrow or a message.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RuleView {
    pub ranges: Vec<[u32; 4]>,
    pub list: bool,
    pub prompt: Option<(String, String)>,
}

impl Validation {
    fn anchor(&self) -> (u32, u32) {
        self.ranges.first().map(|g| (g.start.row, g.start.col)).unwrap_or((0, 0))
    }

    fn covers(&self, r: u32, c: u32) -> bool {
        self.ranges.iter().any(|g| g.contains(r, c))
    }

    /// A formula of the rule as seen from cell (r, c).
    fn formula_at(&self, f: &str, r: u32, c: u32) -> Option<Expr> {
        if f.trim().is_empty() {
            return None;
        }
        let e = parser::parse(f).ok()?;
        let (ar, ac) = self.anchor();
        Some(parser::shift(&e, r as i64 - ar as i64, c as i64 - ac as i64))
    }

    /// The literal items of a list written in the rule ("a,b,c").
    fn literal_items(&self) -> Option<Vec<String>> {
        match parser::parse(&self.f1).ok()? {
            Expr::Text(t) => Some(t.split(',').map(|x| x.trim().to_string()).collect()),
            Expr::Number(n) => Some(vec![super::value::format_general(n)]),
            _ => None,
        }
    }
}

fn compare(op: &str, x: f64, a: f64, b: Option<f64>) -> bool {
    match op {
        "between" => b.is_some_and(|b| x >= a.min(b) && x <= a.max(b)),
        "notBetween" => b.is_some_and(|b| x < a.min(b) || x > a.max(b)),
        "equal" => x == a,
        "notEqual" => x != a,
        "greaterThan" => x > a,
        "lessThan" => x < a,
        "greaterThanOrEqual" => x >= a,
        "lessThanOrEqual" => x <= a,
        _ => true,
    }
}

impl Workbook {
    fn rule_at(&self, r: u32, c: u32) -> Option<&Validation> {
        self.sheets[self.active].dims.validations.iter().find(|v| v.covers(r, c))
    }

    fn eval_at(&self, e: &Expr) -> Arg {
        super::locale::set_current(self.locale);
        eval::eval_arg(e, &Ctx { sheets: &self.sheets, current: self.active, cell: None })
    }

    fn number_of(&self, v: &Validation, f: &str, r: u32, c: u32) -> Option<f64> {
        let e = v.formula_at(f, r, c)?;
        let ctx = Ctx { sheets: &self.sheets, current: self.active, cell: None };
        eval::to_number(&eval::eval(&e, &ctx)).ok()
    }

    /// The items of a list rule at (r, c): literal items or the values of its range, as shown.
    pub fn list_items(&self, r: u32, c: u32) -> Option<Vec<String>> {
        let v = self.rule_at(r, c).filter(|v| v.kind == "list")?;
        if let Some(items) = v.literal_items() {
            return Some(items);
        }
        let e = v.formula_at(&v.f1, r, c)?;
        let loc = self.locale;
        Some(match self.eval_at(&e) {
            Arg::Range(g, s) => {
                let sheet = &self.sheets[s.unwrap_or(self.active)];
                g.cells().take(1000).map(|(r, c)| sheet.view(r, c).display).filter(|t| !t.is_empty()).collect()
            }
            Arg::Value(Value::Text(t)) => t.split(loc.arg_sep).map(|x| x.trim().to_string()).collect(),
            Arg::Value(v) => vec![super::numfmt::render(&v, "", loc).text],
        })
    }

    /// Checks a value about to be typed in (r, c) of the active sheet. Err = the alert to
    /// show (only when the rule shows one; otherwise invalid entries pass silently).
    pub fn validate(&self, r: u32, c: u32, value: &Value, shown: &str) -> Result<(), Refusal> {
        let Some(v) = self.rule_at(r, c) else { return Ok(()) };
        if !v.show_error || matches!(value, Value::Empty) || (shown.is_empty() && v.allow_blank) {
            return Ok(());
        }
        let ok = match v.kind.as_str() {
            "whole" | "decimal" | "date" | "time" => match value {
                Value::Number(x) => {
                    let whole_ok = v.kind != "whole" || x.fract() == 0.0;
                    let time_ok = v.kind != "time" || (*x >= 0.0 && *x < 1.0);
                    match self.number_of(v, &v.f1, r, c) {
                        Some(a) => whole_ok && time_ok && compare(&v.op, *x, a, self.number_of(v, &v.f2, r, c)),
                        None => whole_ok && time_ok,
                    }
                }
                _ => false,
            },
            "textLength" => {
                let len = match value {
                    Value::Text(t) => t.chars().count(),
                    _ => shown.chars().count(),
                } as f64;
                match self.number_of(v, &v.f1, r, c) {
                    Some(a) => compare(&v.op, len, a, self.number_of(v, &v.f2, r, c)),
                    None => true,
                }
            }
            "list" => {
                let typed = match value {
                    Value::Text(t) => t.clone(),
                    _ => shown.to_string(),
                };
                self.list_items(r, c).unwrap_or_default().iter().any(|i| i.to_lowercase() == typed.to_lowercase() || (shown != typed && i.to_lowercase() == shown.to_lowercase()))
            }
            "custom" => match v.formula_at(&v.f1, r, c) {
                // The formula reads the cell as it would be: evaluated with the new value in place
                Some(e) => {
                    let mut sheets: Vec<super::sheet::Sheet> = self.sheets.iter().map(|s| s.value_snapshot()).collect();
                    sheets[self.active].set_value_for_check(r, c, value.clone());
                    let ctx = Ctx { sheets: &sheets, current: self.active, cell: Some((r, c)) };
                    super::locale::set_current(self.locale);
                    match eval::eval(&e, &ctx) {
                        Value::Bool(b) => b,
                        Value::Number(n) => n != 0.0,
                        _ => false,
                    }
                }
                None => true,
            },
            _ => true,
        };
        if ok {
            return Ok(());
        }
        Err(Refusal { style: v.error_style.clone(), title: v.error_title.clone(), text: v.error.clone() })
    }

    /// Rules the grid draws (list arrows, input messages).
    pub fn validation_views(&self) -> Vec<RuleView> {
        self.sheets[self.active]
            .dims
            .validations
            .iter()
            .map(|v| RuleView {
                ranges: v.ranges.iter().map(|g| [g.start.row, g.start.col, g.end.row, g.end.col]).collect(),
                list: v.kind == "list" && v.dropdown,
                prompt: (v.show_prompt && !(v.prompt.is_empty() && v.prompt_title.is_empty())).then(|| (v.prompt_title.clone(), v.prompt.clone())),
            })
            .collect()
    }

    /// The rule at a cell, for the dialog.
    pub fn validation_at(&self, r: u32, c: u32) -> Option<Validation> {
        self.rule_at(r, c).cloned()
    }
}

impl super::sheet::Sheet {
    /// Puts `rule` on `sel` (None clears it): the selection leaves the rules it was part of.
    /// One undo step. Error "BAD" for a rule whose formulas cannot be read.
    pub fn set_validation(&mut self, sel: Range, rule: Option<Validation>) -> Result<(), String> {
        if let Some(v) = &rule {
            for f in [&v.f1, &v.f2] {
                if !f.trim().is_empty() && parser::parse(f).is_err() {
                    return Err("BAD".into());
                }
            }
        }
        let before = self.dims.clone();
        let mut out = Vec::new();
        for v in std::mem::take(&mut self.dims.validations) {
            let ranges: Vec<Range> = v.ranges.iter().flat_map(|g| subtract(g, &sel)).collect();
            if !ranges.is_empty() {
                out.push(Validation { ranges, ..v });
            }
        }
        if let Some(mut v) = rule {
            v.ranges = vec![sel];
            out.push(v);
        }
        self.dims.validations = out;
        self.record_dims("validation".into(), sel, before);
        Ok(())
    }

    /// Inserting or deleting rows and columns moves the rules (GRD-CEL-017).
    pub(super) fn shift_validations(&mut self, s: &super::structure::Shift, own: &str) {
        let list = std::mem::take(&mut self.dims.validations);
        for v in list {
            let ranges: Vec<Range> = v.ranges.iter().filter_map(|g| s.range(g)).collect();
            if ranges.is_empty() {
                continue;
            }
            let fix = |f: &str| match parser::parse(f) {
                Ok(e) if !f.trim().is_empty() => parser::to_text(&s.formula(&e, own)),
                _ => f.to_string(),
            };
            let (f1, f2) = (fix(&v.f1), fix(&v.f2));
            self.dims.validations.push(Validation { ranges, f1, f2, ..v });
        }
    }

    /// A copy holding only the values (for checking a custom rule with a new value).
    pub(super) fn value_snapshot(&self) -> super::sheet::Sheet {
        let mut s = super::sheet::Sheet::new(&self.name);
        s.cells = self.cells.clone();
        s.names = self.names.clone();
        s.locale = self.locale;
        s
    }

    pub(super) fn set_value_for_check(&mut self, r: u32, c: u32, v: Value) {
        self.cells.insert((r, c), super::sheet::Cell { input: String::new(), formula: None, value: v });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::address::CellRef;
    use crate::engine::locale::Locale;

    fn r(a: &str, b: &str) -> Range {
        Range::new(CellRef::parse(a).unwrap(), CellRef::parse(b).unwrap())
    }
    fn rule(kind: &str, op: &str, f1: &str, f2: &str) -> Validation {
        serde_json::from_value(serde_json::json!({"kind": kind, "op": op, "f1": f1, "f2": f2})).unwrap()
    }
    fn num(n: f64) -> Value {
        Value::Number(n)
    }

    #[test]
    fn rules_check_typed_values() {
        let mut b = Workbook::new("Foglio", Locale::from_code("en"));
        b.edit(|s| {
            s.set(0, 5, "Rosso").unwrap();
            s.set(1, 5, "Verde").unwrap();
            s.set(0, 6, "100").unwrap();
            s.set_validation(r("A1", "A5"), Some(rule("whole", "between", "1", "$G$1"))).unwrap();
            s.set_validation(r("B1", "B5"), Some(rule("list", "between", "$F$1:$F$2", ""))).unwrap();
            s.set_validation(r("C1", "C5"), Some(rule("list", "between", "\"sì,no\"", ""))).unwrap();
            s.set_validation(r("D1", "D5"), Some(rule("textLength", "lessThanOrEqual", "3", ""))).unwrap();
            s.set_validation(r("E1", "E5"), Some(rule("custom", "between", "E1>D1", ""))).unwrap();
        });
        assert!(b.validate(0, 0, &num(50.0), "50").is_ok());
        assert!(b.validate(0, 0, &num(150.0), "150").is_err());
        assert!(b.validate(0, 0, &num(2.5), "2.5").is_err(), "whole numbers only");
        assert!(b.validate(0, 0, &Value::Text("x".into()), "x").is_err());
        assert!(b.validate(1, 1, &Value::Text("verde".into()), "verde").is_ok(), "list from a range, case ignored");
        assert!(b.validate(1, 1, &Value::Text("Blu".into()), "Blu").is_err());
        assert_eq!(b.list_items(3, 1), Some(vec!["Rosso".into(), "Verde".into()]));
        assert_eq!(b.list_items(0, 2), Some(vec!["sì".into(), "no".into()]));
        assert!(b.validate(2, 3, &Value::Text("abcd".into()), "abcd").is_err());
        b.edit(|s| s.set(1, 3, "5").unwrap());
        assert!(b.validate(1, 4, &num(6.0), "6").is_ok(), "relative formula: E2>D2");
        assert!(b.validate(1, 4, &num(4.0), "4").is_err());
        let refusal = b.validate(0, 0, &num(0.0), "0").unwrap_err();
        assert_eq!(refusal.style, "stop");
        // Clearing part of a rule; undo brings it back
        b.edit(|s| s.set_validation(r("A2", "A3"), None).unwrap());
        assert!(b.validate(1, 0, &num(500.0), "500").is_ok());
        assert!(b.validate(3, 0, &num(500.0), "500").is_err());
        b.undo(false);
        assert!(b.validate(1, 0, &num(500.0), "500").is_err());
        // Inserting a row above moves the rules
        b.restructure(crate::engine::structure::StructKind::InsertRows, r("A1", "A1")).unwrap();
        assert!(b.validate(0, 0, &num(500.0), "500").is_ok());
        assert!(b.validate(1, 0, &num(500.0), "500").is_err());
        assert_eq!(b.list_items(1, 1), Some(vec!["Rosso".into(), "Verde".into()]), "the list range moved too");
    }
}
