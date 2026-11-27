//! Formula evaluation (GRD-FX-003…008 operators and coercion). A range used where a single
//! value is expected gives #VALUE! unless it is one cell (implicit intersection, GRD-FX-029,
//! arrives with dynamic arrays).

use super::address::Range;
use super::functions;
use super::parser::{BinOp, Expr};
use super::value::{ErrorKind, Value};
use std::cmp::Ordering;

/// Read access to cell values, provided by the workbook.
pub trait Context {
    /// A cell of the formula's own sheet.
    fn value(&self, row: u32, col: u32) -> Value;
    /// The sheet with this name (case-insensitive), for `Sheet2!A1`.
    fn sheet_index(&self, _name: &str) -> Option<usize> {
        None
    }
    /// A cell of sheet `sheet` (None = the formula's own sheet).
    fn value_on(&self, sheet: Option<usize>, row: u32, col: u32) -> Value {
        match sheet {
            None => self.value(row, col),
            Some(_) => Value::Error(ErrorKind::Ref),
        }
    }
    /// What a defined name stands for in the formula's sheet (GRD-FX-014).
    fn name(&self, _name: &str) -> Option<Expr> {
        None
    }
    /// The cells a structured reference stands for (GRD-FX-016); None = #REF!.
    fn structured(&self, _table: &str, _spec: &super::parser::Spec) -> Option<Arg> {
        None
    }
}

/// Result of evaluating an argument: a single value or a (not yet read) range, on the
/// formula's own sheet (None) or another one.
pub enum Arg {
    Value(Value),
    Range(Range, Option<usize>),
}

pub fn eval(e: &Expr, ctx: &dyn Context) -> Value {
    match eval_arg(e, ctx) {
        Arg::Value(v) => v,
        Arg::Range(r, s) => scalar_of_range(&r, s, ctx),
    }
}

pub fn scalar_of_range(r: &Range, sheet: Option<usize>, ctx: &dyn Context) -> Value {
    if r.rows() == 1 && r.cols() == 1 {
        ctx.value_on(sheet, r.start.row, r.start.col)
    } else {
        Value::Error(ErrorKind::Value)
    }
}

pub fn eval_arg(e: &Expr, ctx: &dyn Context) -> Arg {
    match e {
        Expr::Range(r) => Arg::Range(*r, None),
        Expr::Ref(r) => Arg::Value(ctx.value(r.row, r.col)),
        Expr::OnSheet(name, inner) => match (ctx.sheet_index(name), inner.as_ref()) {
            (Some(i), Expr::Range(r)) => Arg::Range(*r, Some(i)),
            (Some(i), Expr::Ref(r)) => Arg::Value(ctx.value_on(Some(i), r.row, r.col)),
            _ => Arg::Value(Value::Error(ErrorKind::Ref)),
        },
        Expr::Name(n) => match ctx.name(n) {
            Some(x) => eval_arg(&x, ctx),
            None => Arg::Value(Value::Error(ErrorKind::Name)),
        },
        Expr::Structured(t, s) => match ctx.structured(t, s) {
            Some(Arg::Range(g, sh)) if g.rows() * g.cols() == 1 => Arg::Value(ctx.value_on(sh, g.start.row, g.start.col)),
            Some(a) => a,
            None => Arg::Value(Value::Error(ErrorKind::Ref)),
        },
        _ => Arg::Value(eval_value(e, ctx)),
    }
}

fn eval_value(e: &Expr, ctx: &dyn Context) -> Value {
    match e {
        Expr::Number(n) => Value::Number(*n),
        Expr::Text(s) => Value::Text(s.clone()),
        Expr::Bool(b) => Value::Bool(*b),
        Expr::Error(k) => Value::Error(*k),
        Expr::Missing => Value::Empty,
        Expr::Name(_) | Expr::Structured(..) => eval(e, ctx),
        Expr::Ref(r) => ctx.value(r.row, r.col),
        Expr::Range(r) => scalar_of_range(r, None, ctx),
        Expr::OnSheet(..) => eval(e, ctx),
        Expr::Neg(a) => match to_number(&eval(a, ctx)) {
            Ok(n) => Value::Number(-n),
            Err(e) => Value::Error(e),
        },
        Expr::Percent(a) => match to_number(&eval(a, ctx)) {
            Ok(n) => Value::Number(n / 100.0),
            Err(e) => Value::Error(e),
        },
        Expr::Binary(op, a, b) => binary(*op, eval(a, ctx), eval(b, ctx)),
        Expr::Call(name, args) => functions::call(name, args, ctx),
    }
}

/// Number coercion used by operators and most functions.
pub fn to_number(v: &Value) -> Result<f64, ErrorKind> {
    match v {
        Value::Number(n) => Ok(*n),
        Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
        Value::Empty => Ok(0.0),
        Value::Text(s) => parse_number_text(s).ok_or(ErrorKind::Value),
        Value::Error(e) => Err(*e),
    }
}

/// Text that reads as a number in the current locale: "12", "1,5" (Italian), "50%",
/// "€ 12", dates and times (GRD-FX-006).
pub fn parse_number_text(s: &str) -> Option<f64> {
    super::locale::recognize(s, super::locale::current()).map(|r| r.value)
}

/// Invariant number text, as stored in files and in the sheet: "12", "-1.5e3", "50%".
pub fn parse_invariant_number(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    if let Some(p) = t.strip_suffix('%') {
        return parse_plain(p.trim()).map(|n| n / 100.0);
    }
    parse_plain(t)
}

fn parse_plain(t: &str) -> Option<f64> {
    let ok = t.chars().all(|c| c.is_ascii_digit() || "+-.eE".contains(c))
        && t.chars().any(|c| c.is_ascii_digit());
    if !ok {
        return None;
    }
    t.parse::<f64>().ok().filter(|n| n.is_finite())
}

pub fn to_text(v: &Value) -> Result<String, ErrorKind> {
    match v {
        Value::Error(e) => Err(*e),
        Value::Number(n) => Ok(super::numfmt::general(*n, super::locale::current())),
        other => Ok(other.to_string()),
    }
}

pub fn to_bool(v: &Value) -> Result<bool, ErrorKind> {
    match v {
        Value::Bool(b) => Ok(*b),
        Value::Number(n) => Ok(*n != 0.0),
        Value::Empty => Ok(false),
        Value::Text(s) if s.eq_ignore_ascii_case("TRUE") => Ok(true),
        Value::Text(s) if s.eq_ignore_ascii_case("FALSE") => Ok(false),
        Value::Text(_) => Err(ErrorKind::Value),
        Value::Error(e) => Err(*e),
    }
}

fn finite(n: f64) -> Value {
    if n.is_finite() { Value::Number(n) } else { Value::Error(ErrorKind::Num) }
}

fn binary(op: BinOp, a: Value, b: Value) -> Value {
    if let Value::Error(e) = a {
        return Value::Error(e);
    }
    if let Value::Error(e) = b {
        return Value::Error(e);
    }
    match op {
        BinOp::Concat => match (to_text(&a), to_text(&b)) {
            (Ok(x), Ok(y)) => Value::Text(x + &y),
            (Err(e), _) | (_, Err(e)) => Value::Error(e),
        },
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            let ord = compare(&a, &b);
            Value::Bool(match op {
                BinOp::Eq => ord == Ordering::Equal,
                BinOp::Ne => ord != Ordering::Equal,
                BinOp::Lt => ord == Ordering::Less,
                BinOp::Le => ord != Ordering::Greater,
                BinOp::Gt => ord == Ordering::Greater,
                _ => ord != Ordering::Less,
            })
        }
        _ => {
            let (x, y) = match (to_number(&a), to_number(&b)) {
                (Ok(x), Ok(y)) => (x, y),
                (Err(e), _) | (_, Err(e)) => return Value::Error(e),
            };
            match op {
                BinOp::Add => finite(x + y),
                BinOp::Sub => finite(x - y),
                BinOp::Mul => finite(x * y),
                BinOp::Div => {
                    if y == 0.0 { Value::Error(ErrorKind::Div0) } else { finite(x / y) }
                }
                BinOp::Pow => {
                    if x == 0.0 && y == 0.0 {
                        Value::Error(ErrorKind::Num)
                    } else if x == 0.0 && y < 0.0 {
                        Value::Error(ErrorKind::Div0)
                    } else {
                        finite(x.powf(y))
                    }
                }
                _ => unreachable!(),
            }
        }
    }
}

/// Comparison order: numbers < text < logical; empty equals 0, "" or FALSE depending on the
/// other side; text is compared case-insensitively.
pub fn compare(a: &Value, b: &Value) -> Ordering {
    fn rank(v: &Value) -> u8 {
        match v {
            Value::Number(_) => 0,
            Value::Text(_) => 1,
            Value::Bool(_) => 2,
            _ => 3,
        }
    }
    let (a, b) = match (a, b) {
        (Value::Empty, Value::Empty) => return Ordering::Equal,
        (Value::Empty, other) => (empty_like(other), other.clone()),
        (other, Value::Empty) => (other.clone(), empty_like(other)),
        _ => (a.clone(), b.clone()),
    };
    match (&a, &b) {
        (Value::Number(x), Value::Number(y)) => x.partial_cmp(y).unwrap_or(Ordering::Equal),
        (Value::Text(x), Value::Text(y)) => x.to_lowercase().cmp(&y.to_lowercase()),
        (Value::Bool(x), Value::Bool(y)) => x.cmp(y),
        _ => rank(&a).cmp(&rank(&b)),
    }
}

fn empty_like(v: &Value) -> Value {
    match v {
        Value::Text(_) => Value::Text(String::new()),
        Value::Bool(_) => Value::Bool(false),
        _ => Value::Number(0.0),
    }
}
