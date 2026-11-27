//! Cell values and error codes (KB: GRD-CEL-001, GRD-FX-019…028).

use serde::Serialize;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ErrorKind {
    Null,
    Div0,
    Value,
    Ref,
    Name,
    Num,
    NA,
    Spill,
    Calc,
}

impl ErrorKind {
    pub fn code(self) -> &'static str {
        match self {
            ErrorKind::Null => "#NULL!",
            ErrorKind::Div0 => "#DIV/0!",
            ErrorKind::Value => "#VALUE!",
            ErrorKind::Ref => "#REF!",
            ErrorKind::Name => "#NAME?",
            ErrorKind::Num => "#NUM!",
            ErrorKind::NA => "#N/A",
            ErrorKind::Spill => "#SPILL!",
            ErrorKind::Calc => "#CALC!",
        }
    }

    pub fn parse(s: &str) -> Option<ErrorKind> {
        let all = [
            ErrorKind::Null,
            ErrorKind::Div0,
            ErrorKind::Value,
            ErrorKind::Ref,
            ErrorKind::Name,
            ErrorKind::Num,
            ErrorKind::NA,
            ErrorKind::Spill,
            ErrorKind::Calc,
        ];
        all.into_iter().find(|e| e.code().eq_ignore_ascii_case(s))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Empty,
    Number(f64),
    Text(String),
    Bool(bool),
    Error(ErrorKind),
}

impl Value {
    pub fn is_empty(&self) -> bool {
        matches!(self, Value::Empty)
    }

    /// Kind name sent to the interface (used for alignment and styling).
    pub fn kind(&self) -> &'static str {
        match self {
            Value::Empty => "empty",
            Value::Number(_) => "number",
            Value::Text(_) => "text",
            Value::Bool(_) => "bool",
            Value::Error(_) => "error",
        }
    }
}

/// Excel's "General" display of a number: up to 11 significant characters, switching to
/// scientific notation for very large or very small magnitudes (GRD-NUM-002, approximation).
pub fn format_general(n: f64) -> String {
    if n == 0.0 {
        return "0".into();
    }
    if !n.is_finite() {
        return ErrorKind::Num.code().into();
    }
    let abs = n.abs();
    if (1e-9..1e11).contains(&abs) {
        // Round to 15 significant digits first to hide binary noise (0.1+0.2), then fit 11 chars.
        let digits_before = abs.log10().floor() as i32 + 1;
        let decimals = (10 - digits_before.max(1)).clamp(0, 10) as usize;
        let rounded = round_sig(n, 15);
        let s = format!("{rounded:.decimals$}");
        let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
        if s == "-0" { "0".into() } else { s }
    } else {
        let exp = abs.log10().floor() as i32;
        let mantissa = n / 10f64.powi(exp);
        let m = format!("{:.5}", round_sig(mantissa, 6));
        let m = m.trim_end_matches('0').trim_end_matches('.');
        let sign = if exp < 0 { '-' } else { '+' };
        format!("{m}E{sign}{:02}", exp.abs())
    }
}

pub fn round_sig(n: f64, sig: i32) -> f64 {
    if n == 0.0 || !n.is_finite() {
        return n;
    }
    let p = sig - 1 - n.abs().log10().floor() as i32;
    if p > 300 {
        return n;
    }
    let f = 10f64.powi(p);
    (n * f).round() / f
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Empty => Ok(()),
            Value::Number(n) => write!(f, "{}", format_general(*n)),
            Value::Text(s) => write!(f, "{s}"),
            Value::Bool(b) => write!(f, "{}", if *b { "TRUE" } else { "FALSE" }),
            Value::Error(e) => write!(f, "{}", e.code()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn general_format() {
        assert_eq!(format_general(0.1 + 0.2), "0.3");
        assert_eq!(format_general(1234567.0), "1234567");
        assert_eq!(format_general(2.0 / 3.0), "0.666666667");
        assert_eq!(format_general(-1.5), "-1.5");
        assert_eq!(format_general(123456789012.0), "1.23457E+11");
        assert_eq!(format_general(0.000000000123), "1.23E-10");
    }

    #[test]
    fn error_codes_round_trip() {
        for e in [ErrorKind::Div0, ErrorKind::NA, ErrorKind::Name] {
            assert_eq!(ErrorKind::parse(e.code()), Some(e));
        }
    }
}
