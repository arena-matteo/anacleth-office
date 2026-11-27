//! Built-in functions, first set (KB: kb/10_grid/14_functions/*). Each function follows the
//! entry of its KB file: argument coercion, error propagation, edge cases.

use super::eval::{Arg, Context, eval, eval_arg, parse_number_text, to_bool, to_number, to_text};
use super::locale;
use super::parser::Expr;
use super::value::{ErrorKind, Value};

/// Names of the functions implemented so far (used by autocomplete and tests).
pub const NAMES: &[&str] = &[
    "ABS", "AND", "AVERAGE", "CONCAT", "CONCATENATE", "COUNT", "COUNTA", "COUNTBLANK", "DATE", "DAY",
    "EXACT", "FALSE", "HOUR", "IF", "IFERROR", "IFNA", "INT", "ISBLANK", "ISERROR", "ISNUMBER", "ISTEXT",
    "LEFT", "LEN", "LOWER", "MAX", "MID", "MIN", "MINUTE", "MOD", "MONTH", "NA", "NOT", "NOW", "OR", "PI",
    "POWER", "PRODUCT", "RIGHT", "ROUND", "ROUNDDOWN", "ROUNDUP", "SECOND", "SIGN", "SQRT", "SUM", "TEXT",
    "TIME", "TODAY", "TRIM", "TRUE", "UPPER", "VALUE", "WEEKDAY", "YEAR",
];

/// Functions whose result changes without any input changing (recalculated on every edit).
pub const VOLATILE: &[&str] = &["NOW", "TODAY"];

type R = Result<Value, ErrorKind>;

pub fn call(name: &str, args: &[Expr], ctx: &dyn Context) -> Value {
    let result = match name {
        // Lazy functions: only the needed arguments are evaluated.
        "IF" => f_if(args, ctx),
        "IFERROR" => f_iferror(args, ctx, |_| true),
        "IFNA" => f_iferror(args, ctx, |e| e == ErrorKind::NA),
        _ => {
            let evaluated: Vec<Arg> = args.iter().map(|a| eval_arg(a, ctx)).collect();
            eager(name, args, &evaluated, ctx)
        }
    };
    result.unwrap_or_else(Value::Error)
}

fn eager(name: &str, exprs: &[Expr], a: &[Arg], ctx: &dyn Context) -> R {
    match name {
        "SUM" => Ok(Value::Number(numbers(a, ctx)?.iter().sum())),
        "PRODUCT" => Ok(Value::Number(numbers(a, ctx)?.iter().product())),
        "AVERAGE" => {
            let n = numbers(a, ctx)?;
            if n.is_empty() {
                Err(ErrorKind::Div0)
            } else {
                Ok(Value::Number(n.iter().sum::<f64>() / n.len() as f64))
            }
        }
        "MIN" => Ok(Value::Number(numbers(a, ctx)?.into_iter().reduce(f64::min).unwrap_or(0.0))),
        "MAX" => Ok(Value::Number(numbers(a, ctx)?.into_iter().reduce(f64::max).unwrap_or(0.0))),
        "COUNT" => Ok(Value::Number(count(a, ctx, |v, direct| match v {
            Value::Number(_) => true,
            Value::Bool(_) | Value::Text(_) if direct => to_number(v).is_ok(),
            _ => false,
        }))),
        "COUNTA" => Ok(Value::Number(count(a, ctx, |v, direct| direct || !v.is_empty()))),
        "COUNTBLANK" => {
            let mut n = 0.0;
            for arg in a {
                match arg {
                    Arg::Range(r, s) => {
                        for (row, col) in r.cells() {
                            match ctx.value_on(*s, row, col) {
                                Value::Empty => n += 1.0,
                                Value::Text(s) if s.is_empty() => n += 1.0,
                                _ => {}
                            }
                        }
                    }
                    Arg::Value(_) => return Err(ErrorKind::Value),
                }
            }
            Ok(Value::Number(n))
        }
        "AND" | "OR" => {
            let mut found = false;
            let mut acc = name == "AND";
            for v in logicals(a, ctx)? {
                found = true;
                if name == "AND" { acc &= v } else { acc |= v }
            }
            if found { Ok(Value::Bool(acc)) } else { Err(ErrorKind::Value) }
        }
        "NOT" => Ok(Value::Bool(!to_bool(&one(a, 0, ctx)?)?)),
        "TRUE" => no_args(a).map(|_| Value::Bool(true)),
        "FALSE" => no_args(a).map(|_| Value::Bool(false)),
        "NA" => no_args(a).and(Err(ErrorKind::NA)),
        "PI" => no_args(a).map(|_| Value::Number(std::f64::consts::PI)),
        "ABS" => num1(a, ctx, f64::abs),
        "SIGN" => num1(a, ctx, |x| if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { 0.0 }),
        "INT" => num1(a, ctx, f64::floor),
        "SQRT" => {
            let x = num(a, 0, ctx)?;
            if x < 0.0 { Err(ErrorKind::Num) } else { Ok(Value::Number(x.sqrt())) }
        }
        "POWER" => {
            arity(a, 2, 2)?;
            let (x, y) = (num(a, 0, ctx)?, num(a, 1, ctx)?);
            if x == 0.0 && y == 0.0 {
                return Err(ErrorKind::Num);
            }
            if x == 0.0 && y < 0.0 {
                return Err(ErrorKind::Div0);
            }
            let r = x.powf(y);
            if r.is_finite() { Ok(Value::Number(r)) } else { Err(ErrorKind::Num) }
        }
        "MOD" => {
            arity(a, 2, 2)?;
            let (n, d) = (num(a, 0, ctx)?, num(a, 1, ctx)?);
            if d == 0.0 {
                return Err(ErrorKind::Div0);
            }
            Ok(Value::Number(n - d * (n / d).floor()))
        }
        "ROUND" | "ROUNDUP" | "ROUNDDOWN" => {
            arity(a, 2, 2)?;
            let x = num(a, 0, ctx)?;
            let digits = num(a, 1, ctx)?.trunc() as i32;
            Ok(Value::Number(round_mode(x, digits, name)))
        }
        "LEN" => Ok(Value::Number(text(a, 0, ctx)?.chars().count() as f64)),
        "UPPER" => Ok(Value::Text(text(a, 0, ctx)?.to_uppercase())),
        "LOWER" => Ok(Value::Text(text(a, 0, ctx)?.to_lowercase())),
        "TRIM" => Ok(Value::Text(text(a, 0, ctx)?.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "))),
        "LEFT" | "RIGHT" => {
            arity(a, 1, 2)?;
            let s = text(a, 0, ctx)?;
            let n = if a.len() > 1 && !matches!(exprs[1], Expr::Missing) { num(a, 1, ctx)? } else { 1.0 };
            if n < 0.0 {
                return Err(ErrorKind::Value);
            }
            let chars: Vec<char> = s.chars().collect();
            let n = (n as usize).min(chars.len());
            let part = if name == "LEFT" { &chars[..n] } else { &chars[chars.len() - n..] };
            Ok(Value::Text(part.iter().collect()))
        }
        "MID" => {
            arity(a, 3, 3)?;
            let s: Vec<char> = text(a, 0, ctx)?.chars().collect();
            let start = num(a, 1, ctx)?;
            let len = num(a, 2, ctx)?;
            if start < 1.0 || len < 0.0 {
                return Err(ErrorKind::Value);
            }
            let from = (start as usize - 1).min(s.len());
            let to = (from + len as usize).min(s.len());
            Ok(Value::Text(s[from..to].iter().collect()))
        }
        "CONCAT" | "CONCATENATE" => {
            let mut out = String::new();
            for arg in a {
                match arg {
                    Arg::Value(v) => out.push_str(&to_text(v)?),
                    Arg::Range(r, s) if name == "CONCAT" => {
                        for (row, col) in r.cells() {
                            out.push_str(&to_text(&ctx.value_on(*s, row, col))?);
                        }
                    }
                    Arg::Range(r, s) => out.push_str(&to_text(&super::eval::scalar_of_range(r, *s, ctx))?),
                }
            }
            Ok(Value::Text(out))
        }
        "EXACT" => {
            arity(a, 2, 2)?;
            Ok(Value::Bool(text(a, 0, ctx)? == text(a, 1, ctx)?))
        }
        "VALUE" => {
            let v = one(a, 0, ctx)?;
            match v {
                Value::Number(n) => Ok(Value::Number(n)),
                Value::Empty => Ok(Value::Number(0.0)),
                Value::Text(s) => parse_number_text(&s).map(Value::Number).ok_or(ErrorKind::Value),
                Value::Bool(_) => Err(ErrorKind::Value),
                Value::Error(e) => Err(e),
            }
        }
        "TODAY" => no_args(a).map(|_| Value::Number(locale::now_serial(false))),
        "NOW" => no_args(a).map(|_| Value::Number(locale::now_serial(true))),
        "DATE" => {
            arity(a, 3, 3)?;
            let (y, m, d) = (num(a, 0, ctx)?.trunc(), num(a, 1, ctx)?.trunc(), num(a, 2, ctx)?.trunc());
            date_serial(y, m, d).map(Value::Number)
        }
        "TIME" => {
            arity(a, 3, 3)?;
            let secs = num(a, 0, ctx)?.trunc() * 3600.0 + num(a, 1, ctx)?.trunc() * 60.0 + num(a, 2, ctx)?.trunc();
            if secs < 0.0 {
                return Err(ErrorKind::Num);
            }
            Ok(Value::Number((secs / 86_400.0).fract()))
        }
        "YEAR" | "MONTH" | "DAY" => {
            arity(a, 1, 1)?;
            let d = locale::serial_to_date(num(a, 0, ctx)?.floor()).ok_or(ErrorKind::Num)?;
            Ok(Value::Number(match name {
                "YEAR" => d.year as f64,
                "MONTH" => d.month as f64,
                _ => d.day as f64,
            }))
        }
        "WEEKDAY" => {
            arity(a, 1, 2)?;
            let d = locale::serial_to_date(num(a, 0, ctx)?.floor()).ok_or(ErrorKind::Num)?;
            let kind = if a.len() > 1 { num(a, 1, ctx)?.trunc() as i32 } else { 1 };
            let w = d.weekday as f64; // 0 = Sunday
            Ok(Value::Number(match kind {
                1 => w + 1.0,
                2 => (w + 6.0) % 7.0 + 1.0,
                3 => (w + 6.0) % 7.0,
                _ => return Err(ErrorKind::Num),
            }))
        }
        "HOUR" | "MINUTE" | "SECOND" => {
            arity(a, 1, 1)?;
            let x = num(a, 0, ctx)?;
            if x < 0.0 {
                return Err(ErrorKind::Num);
            }
            let secs = (super::value::round_sig(x.fract() * 86_400.0, 15)).round() as u64 % 86_400;
            Ok(Value::Number(match name {
                "HOUR" => (secs / 3600) as f64,
                "MINUTE" => (secs % 3600 / 60) as f64,
                _ => (secs % 60) as f64,
            }))
        }
        "TEXT" => {
            arity(a, 2, 2)?;
            let v = match one(a, 0, ctx)? {
                Value::Text(s) => parse_number_text(&s).map(Value::Number).unwrap_or(Value::Text(s)),
                Value::Empty => Value::Number(0.0),
                v => v,
            };
            let code = text(a, 1, ctx)?;
            Ok(Value::Text(super::numfmt::render(&v, &code, locale::current()).text))
        }
        "ISNUMBER" => is(a, ctx, |v| matches!(v, Value::Number(_))),
        "ISTEXT" => is(a, ctx, |v| matches!(v, Value::Text(_))),
        "ISBLANK" => is(a, ctx, Value::is_empty),
        "ISERROR" => is(a, ctx, |v| matches!(v, Value::Error(_))),
        _ => Err(ErrorKind::Name),
    }
}

/* ---------- helpers ---------- */

/// DATE with the reference's rules: years 0–1899 are taken as 1900+year, months and days
/// outside their range roll over into the next or previous year or month.
fn date_serial(y: f64, m: f64, d: f64) -> Result<f64, ErrorKind> {
    let mut y = y as i64;
    if (0..1900).contains(&y) {
        y += 1900;
    }
    if !(1900..10000).contains(&y) {
        return Err(ErrorKind::Num);
    }
    let months = y * 12 + (m as i64 - 1);
    let (yy, mm) = (months.div_euclid(12), months.rem_euclid(12) + 1);
    let first = locale::date_to_serial(yy as i32, mm as u32, 1).ok_or(ErrorKind::Num)?;
    // From March 1900 on, serials are plain day counts; before, the fictitious 29 Feb shifts by one.
    let serial = first + d - 1.0;
    if !(0.0..=2_958_465.0).contains(&serial) {
        return Err(ErrorKind::Num);
    }
    Ok(serial)
}

fn arity(a: &[Arg], min: usize, max: usize) -> Result<(), ErrorKind> {
    if a.len() < min || a.len() > max { Err(ErrorKind::Value) } else { Ok(()) }
}

fn no_args(a: &[Arg]) -> Result<(), ErrorKind> {
    arity(a, 0, 0)
}

/// The i-th argument as one value (a multi-cell range gives #VALUE!).
fn one(a: &[Arg], i: usize, ctx: &dyn Context) -> R {
    match a.get(i) {
        None => Err(ErrorKind::Value),
        Some(Arg::Value(v)) => Ok(v.clone()),
        Some(Arg::Range(r, s)) => match super::eval::scalar_of_range(r, *s, ctx) {
            Value::Error(e) => Err(e),
            v => Ok(v),
        },
    }
}

fn num(a: &[Arg], i: usize, ctx: &dyn Context) -> Result<f64, ErrorKind> {
    to_number(&one(a, i, ctx)?)
}

fn text(a: &[Arg], i: usize, ctx: &dyn Context) -> Result<String, ErrorKind> {
    to_text(&one(a, i, ctx)?)
}

fn num1(a: &[Arg], ctx: &dyn Context, f: impl Fn(f64) -> f64) -> R {
    arity(a, 1, 1)?;
    Ok(Value::Number(f(num(a, 0, ctx)?)))
}

fn is(a: &[Arg], ctx: &dyn Context, f: impl Fn(&Value) -> bool) -> R {
    arity(a, 1, 1)?;
    let v = match &a[0] {
        Arg::Value(v) => v.clone(),
        Arg::Range(r, s) => super::eval::scalar_of_range(r, *s, ctx),
    };
    Ok(Value::Bool(f(&v)))
}

/// Numbers for aggregate functions: in ranges only numbers count (text, logical and empty
/// cells are skipped); arguments typed directly are coerced. Errors propagate.
fn numbers(a: &[Arg], ctx: &dyn Context) -> Result<Vec<f64>, ErrorKind> {
    let mut out = Vec::new();
    for arg in a {
        match arg {
            Arg::Range(r, s) => {
                for (row, col) in r.cells() {
                    match ctx.value_on(*s, row, col) {
                        Value::Number(n) => out.push(n),
                        Value::Error(e) => return Err(e),
                        _ => {}
                    }
                }
            }
            Arg::Value(Value::Empty) => {}
            Arg::Value(v) => out.push(to_number(v)?),
        }
    }
    Ok(out)
}

fn count(a: &[Arg], ctx: &dyn Context, pred: impl Fn(&Value, bool) -> bool) -> f64 {
    let mut n = 0.0;
    for arg in a {
        match arg {
            Arg::Range(r, s) => {
                for (row, col) in r.cells() {
                    if pred(&ctx.value_on(*s, row, col), false) {
                        n += 1.0;
                    }
                }
            }
            Arg::Value(v) => {
                if pred(v, true) {
                    n += 1.0;
                }
            }
        }
    }
    n
}

fn logicals(a: &[Arg], ctx: &dyn Context) -> Result<Vec<bool>, ErrorKind> {
    let mut out = Vec::new();
    for arg in a {
        match arg {
            Arg::Range(r, s) => {
                for (row, col) in r.cells() {
                    match ctx.value_on(*s, row, col) {
                        Value::Bool(b) => out.push(b),
                        Value::Number(n) => out.push(n != 0.0),
                        Value::Error(e) => return Err(e),
                        _ => {}
                    }
                }
            }
            Arg::Value(Value::Empty) => {}
            Arg::Value(v) => out.push(to_bool(v)?),
        }
    }
    Ok(out)
}

/// ROUND rounds half away from zero; ROUNDUP away from zero; ROUNDDOWN toward zero.
fn round_mode(x: f64, digits: i32, mode: &str) -> f64 {
    let f = 10f64.powi(digits);
    // Correct representation noise (2.675 is stored as 2.67499999…) before rounding.
    let scaled = super::value::round_sig(x * f, 15);
    let r = match mode {
        "ROUNDUP" => scaled.abs().ceil() * scaled.signum(),
        "ROUNDDOWN" => scaled.trunc(),
        _ => (scaled.abs() + 0.5).floor() * scaled.signum(),
    };
    r / f
}

fn f_if(args: &[Expr], ctx: &dyn Context) -> R {
    if args.is_empty() || args.len() > 3 {
        return Err(ErrorKind::Value);
    }
    let cond = to_bool(&eval(&args[0], ctx))?;
    match (cond, args.get(1), args.get(2)) {
        (true, Some(e), _) => Ok(missing_as_zero(e, ctx)),
        (true, None, _) => Ok(Value::Bool(true)),
        (false, _, Some(e)) => Ok(missing_as_zero(e, ctx)),
        (false, _, None) => Ok(Value::Bool(false)),
    }
}

/// An argument that is present but empty (`IF(A1,,2)`) returns 0.
fn missing_as_zero(e: &Expr, ctx: &dyn Context) -> Value {
    if matches!(e, Expr::Missing) { Value::Number(0.0) } else { eval(e, ctx) }
}

fn f_iferror(args: &[Expr], ctx: &dyn Context, catches: impl Fn(ErrorKind) -> bool) -> R {
    if args.len() != 2 {
        return Err(ErrorKind::Value);
    }
    match eval(&args[0], ctx) {
        Value::Error(e) if catches(e) => Ok(missing_as_zero(&args[1], ctx)),
        Value::Empty => Ok(Value::Number(0.0)),
        v => Ok(v),
    }
}
