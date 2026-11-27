//! Formula tokenizer and parser (GRD-FX-001…007). Formulas use the invariant (English)
//! grammar: "." decimal separator, "," between arguments, English function names (OQ-006).
//! Locale-specific display and entry (";" and "," in Italian) are a separate layer.
//!
//! Operator precedence, highest first: `:` range, unary `-`/`+`, postfix `%`, `^`,
//! `*` `/`, `+` `-`, `&`, comparisons. `-2^2` is 4 and `2^3^2` is 64, as in the reference.

use super::address::{CellRef, Range};
use super::value::ErrorKind;

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Number(f64),
    Text(String),
    Bool(bool),
    Error(ErrorKind),
    Ref(CellRef),
    Range(Range),
    /// An argument left empty, as in `IF(A1,,2)`.
    Missing,
    Neg(Box<Expr>),
    Percent(Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
    /// An identifier that is not a function call or reference (evaluates to #NAME?).
    Name(String),
    /// A reference on another sheet (GRD-FX-009): `Sheet2!A1`, `'Q1 Sales'!A1:B3`. The inner
    /// expression is a `Ref` or a `Range`.
    OnSheet(String, Box<Expr>),
    /// A structured reference to a table (GRD-FX-016): `Table1[Amount]`, `[@Amount]`,
    /// `Table1[[#Headers],[Jan]:[Mar]]`. An empty table name means the table of the cell.
    Structured(String, Spec),
}

/// What a structured reference selects: parts of the table (`ALL`, `DATA`…, combined) and a
/// column or a span of columns (None = every column).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Spec {
    pub items: u8,
    pub c1: Option<String>,
    pub c2: Option<String>,
}

impl Spec {
    pub const ALL: u8 = 1;
    pub const DATA: u8 = 2;
    pub const HEADERS: u8 = 4;
    pub const TOTALS: u8 = 8;
    pub const THIS_ROW: u8 = 16;
}

/// A column name as a structured reference writes it: `'` before `[ ] # '`.
fn escape_col(c: &str) -> String {
    let mut out = String::new();
    for ch in c.chars() {
        if "[]#'".contains(ch) {
            out.push('\'');
        }
        out.push(ch);
    }
    out
}

/// Whether a column name can stand alone inside the brackets (`T[Amount]`, `[@Amount]`).
fn simple_col(c: &str) -> bool {
    !c.is_empty() && c.chars().all(|ch| ch.is_alphanumeric() || ch == '_' || ch == '.')
}

/// The text of a structured reference; `long` writes the current row as `[#This Row]` (the
/// file format) instead of `@`.
pub fn structured_text(table: &str, s: &Spec, long: bool) -> String {
    let cols = match (&s.c1, &s.c2) {
        (Some(a), Some(b)) => Some(format!("[{}]:[{}]", escape_col(a), escape_col(b))),
        (Some(a), None) => Some(format!("[{}]", escape_col(a))),
        _ => None,
    };
    let inner = if s.items == Spec::THIS_ROW && !long {
        match (&s.c1, &s.c2, &cols) {
            (Some(a), None, _) if simple_col(a) => format!("@{a}"),
            (_, _, Some(c)) => format!("@{c}"),
            _ => "@".into(),
        }
    } else if s.items == Spec::DATA || s.items == 0 {
        match (&s.c1, &s.c2, &cols) {
            (Some(a), None, _) if simple_col(a) || a.chars().all(|ch| !"[]#',:".contains(ch)) => escape_col(a),
            (_, _, Some(c)) => c.clone(),
            _ => String::new(),
        }
    } else {
        let mut parts: Vec<String> = [(Spec::ALL, "#All"), (Spec::DATA, "#Data"), (Spec::HEADERS, "#Headers"), (Spec::TOTALS, "#Totals"), (Spec::THIS_ROW, "#This Row")]
            .iter()
            .filter(|(f, _)| s.items & f != 0)
            .map(|(_, n)| format!("[{n}]"))
            .collect();
        if let Some(c) = cols {
            parts.push(c);
        }
        if parts.len() == 1 && cols_none(s) {
            parts[0].trim_start_matches('[').trim_end_matches(']').to_string()
        } else {
            parts.join(",")
        }
    };
    format!("{table}[{inner}]")
}

fn cols_none(s: &Spec) -> bool {
    s.c1.is_none()
}

/// Reads what is between the outer brackets of a structured reference.
pub fn parse_spec(inner: &str) -> Result<Spec, ParseError> {
    let bad = || ParseError(format!("bad table reference [{inner}]"));
    let t = inner.trim();
    let mut spec = Spec::default();
    // Split into bracketed parts (and the plain forms)
    let item = |name: &str| -> Option<u8> {
        match name.trim().to_lowercase().as_str() {
            "#all" | "#tutti" => Some(Spec::ALL),
            "#data" | "#dati" => Some(Spec::DATA),
            "#headers" | "#intestazioni" => Some(Spec::HEADERS),
            "#totals" | "#totali" => Some(Spec::TOTALS),
            "#this row" | "#questa riga" => Some(Spec::THIS_ROW),
            _ => None,
        }
    };
    let unescape = |c: &str| -> String {
        let mut out = String::new();
        let mut it = c.chars();
        while let Some(ch) = it.next() {
            if ch == '\'' {
                if let Some(n) = it.next() {
                    out.push(n);
                }
            } else {
                out.push(ch);
            }
        }
        out
    };
    if t.is_empty() {
        spec.items = Spec::DATA;
        return Ok(spec);
    }
    if let Some(rest) = t.strip_prefix('@') {
        spec.items = Spec::THIS_ROW;
        let rest = rest.trim();
        if rest.is_empty() {
            return Ok(spec);
        }
        if !rest.starts_with('[') {
            spec.c1 = Some(unescape(rest));
            return Ok(spec);
        }
        let parts = bracket_parts(rest).ok_or_else(bad)?;
        return cols_from(&parts, spec, &unescape).ok_or_else(bad);
    }
    if !t.starts_with('[') {
        if let Some(f) = item(t) {
            spec.items = f;
        } else {
            spec.items = Spec::DATA;
            spec.c1 = Some(unescape(t));
        }
        return Ok(spec);
    }
    let parts = bracket_parts(t).ok_or_else(bad)?;
    let mut cols = Vec::new();
    for p in parts {
        match item(&p.0) {
            Some(f) if !p.1 => spec.items |= f,
            _ => cols.push(p),
        }
    }
    if spec.items == 0 {
        spec.items = Spec::DATA;
    }
    cols_from(&cols, spec, &unescape).ok_or_else(bad)
}

/// Column parts: `[A]` or `[A]:[B]` (the bool marks a part joined to the previous by `:`).
fn cols_from(parts: &[(String, bool)], mut spec: Spec, unescape: &dyn Fn(&str) -> String) -> Option<Spec> {
    match parts {
        [] => {}
        [(a, false)] => spec.c1 = Some(unescape(a)),
        [(a, false), (b, true)] => {
            spec.c1 = Some(unescape(a));
            spec.c2 = Some(unescape(b));
        }
        _ => return None,
    }
    Some(spec)
}

/// "[x],[y]:[z]" → [("x", false), ("y", false), ("z", true)]; quotes escape brackets.
fn bracket_parts(t: &str) -> Option<Vec<(String, bool)>> {
    let chars: Vec<char> = t.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let mut joined = false;
    while i < chars.len() {
        match chars[i] {
            ' ' => i += 1,
            ',' => {
                joined = false;
                i += 1;
            }
            ':' => {
                joined = true;
                i += 1;
            }
            '[' => {
                let mut s = String::new();
                i += 1;
                loop {
                    match chars.get(i)? {
                        '\'' => {
                            s.push('\'');
                            s.push(*chars.get(i + 1)?);
                            i += 2;
                        }
                        ']' => {
                            i += 1;
                            break;
                        }
                        c => {
                            s.push(*c);
                            i += 1;
                        }
                    }
                }
                out.push((s, joined));
                joined = false;
            }
            _ => return None,
        }
    }
    Some(out)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Concat,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Str(String),
    Err(ErrorKind),
    Ident(String),
    Op(&'static str),
    LParen,
    RParen,
    Comma,
    Colon,
    /// A sheet prefix: the name before `!` (quotes removed).
    Sheet(String),
    /// A structured reference: table name (maybe empty) and what is between the brackets.
    Struct(String, String),
}

/// Reads a bracketed part from `i` (at `[`): returns the inside and the index after `]`.
fn read_brackets(chars: &[char], mut i: usize) -> Result<(String, usize), ParseError> {
    let mut depth = 0;
    let mut s = String::new();
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' && depth > 0 {
            s.push(c);
            if let Some(n) = chars.get(i + 1) {
                s.push(*n);
            }
            i += 2;
            continue;
        }
        if c == '[' {
            depth += 1;
            if depth > 1 {
                s.push(c);
            }
        } else if c == ']' {
            depth -= 1;
            if depth == 0 {
                return Ok((s, i + 1));
            }
            s.push(c);
        } else {
            s.push(c);
        }
        i += 1;
    }
    Err(ParseError("missing ] in a table reference".into()))
}

#[derive(Debug, PartialEq)]
pub struct ParseError(pub String);

fn tokenize(src: &str) -> Result<Vec<Tok>, ParseError> {
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        match c {
            ' ' | '\t' | '\n' | '\r' => i += 1,
            '"' => {
                let mut s = String::new();
                i += 1;
                loop {
                    match chars.get(i) {
                        None => return Err(ParseError("unterminated text".into())),
                        Some('"') if chars.get(i + 1) == Some(&'"') => {
                            s.push('"');
                            i += 2;
                        }
                        Some('"') => {
                            i += 1;
                            break;
                        }
                        Some(ch) => {
                            s.push(*ch);
                            i += 1;
                        }
                    }
                }
                out.push(Tok::Str(s));
            }
            '#' => {
                let start = i;
                i += 1;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || "/?!".contains(chars[i])) {
                    let done = chars[i] == '!' || chars[i] == '?';
                    i += 1;
                    if done {
                        break;
                    }
                }
                let s: String = chars[start..i].iter().collect();
                // "#N/A" has no terminator
                let kind = ErrorKind::parse(&s).ok_or_else(|| ParseError(format!("unknown error {s}")))?;
                out.push(Tok::Err(kind));
            }
            '0'..='9' | '.' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
                    let save = i;
                    i += 1;
                    if i < chars.len() && (chars[i] == '+' || chars[i] == '-') {
                        i += 1;
                    }
                    if i < chars.len() && chars[i].is_ascii_digit() {
                        while i < chars.len() && chars[i].is_ascii_digit() {
                            i += 1;
                        }
                    } else {
                        i = save;
                    }
                }
                let s: String = chars[start..i].iter().collect();
                let n: f64 = s.parse().map_err(|_| ParseError(format!("bad number {s}")))?;
                out.push(Tok::Num(n));
            }
            '\'' => {
                // A quoted sheet name: 'Q1 Sales'!A1, with '' for a quote inside
                let mut name = String::new();
                i += 1;
                loop {
                    match chars.get(i) {
                        None => return Err(ParseError("unterminated sheet name".into())),
                        Some('\'') if chars.get(i + 1) == Some(&'\'') => {
                            name.push('\'');
                            i += 2;
                        }
                        Some('\'') => {
                            i += 1;
                            break;
                        }
                        Some(ch) => {
                            name.push(*ch);
                            i += 1;
                        }
                    }
                }
                if chars.get(i) != Some(&'!') {
                    return Err(ParseError("missing ! after the sheet name".into()));
                }
                if name.contains(':') {
                    return Err(ParseError("3-D references are not supported yet".into()));
                }
                i += 1;
                out.push(Tok::Sheet(name));
            }
            c if c == '$' || c == '_' || c == '\\' || c.is_alphabetic() => {
                let start = i;
                while i < chars.len() && (chars[i].is_alphanumeric() || "_.$\\".contains(chars[i])) {
                    i += 1;
                }
                let id: String = chars[start..i].iter().collect();
                if chars.get(i) == Some(&'[') {
                    let (inner, next) = read_brackets(&chars, i)?;
                    i = next;
                    out.push(Tok::Struct(id, inner));
                    continue;
                }
                if chars.get(i) == Some(&'!') {
                    i += 1;
                    out.push(Tok::Sheet(id));
                } else {
                    // Sheet1:Sheet3!A1 (3-D reference)
                    if chars.get(i) == Some(&':') {
                        let mut j = i + 1;
                        while j < chars.len() && (chars[j].is_alphanumeric() || "_.$\\".contains(chars[j])) {
                            j += 1;
                        }
                        if j > i + 1 && chars.get(j) == Some(&'!') {
                            return Err(ParseError("3-D references are not supported yet".into()));
                        }
                    }
                    out.push(Tok::Ident(id));
                }
            }
            '[' => {
                let (inner, next) = read_brackets(&chars, i)?;
                i = next;
                out.push(Tok::Struct(String::new(), inner));
            }
            '(' => {
                out.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                out.push(Tok::RParen);
                i += 1;
            }
            ',' => {
                out.push(Tok::Comma);
                i += 1;
            }
            ':' => {
                out.push(Tok::Colon);
                i += 1;
            }
            '<' | '>' => {
                let two: String = chars[i..(i + 2).min(chars.len())].iter().collect();
                let op = match two.as_str() {
                    "<=" => "<=",
                    ">=" => ">=",
                    "<>" => "<>",
                    _ if c == '<' => "<",
                    _ => ">",
                };
                i += op.len();
                out.push(Tok::Op(op));
            }
            '+' | '-' | '*' | '/' | '^' | '&' | '=' | '%' => {
                let op = match c {
                    '+' => "+",
                    '-' => "-",
                    '*' => "*",
                    '/' => "/",
                    '^' => "^",
                    '&' => "&",
                    '=' => "=",
                    _ => "%",
                };
                out.push(Tok::Op(op));
                i += 1;
            }
            other => return Err(ParseError(format!("unexpected character '{other}'"))),
        }
    }
    Ok(out)
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

fn infix_bp(op: &str) -> Option<(u8, u8, BinOp)> {
    // (left binding power, right binding power, operator); left < right = left-associative
    Some(match op {
        "=" => (1, 2, BinOp::Eq),
        "<>" => (1, 2, BinOp::Ne),
        "<" => (1, 2, BinOp::Lt),
        "<=" => (1, 2, BinOp::Le),
        ">" => (1, 2, BinOp::Gt),
        ">=" => (1, 2, BinOp::Ge),
        "&" => (3, 4, BinOp::Concat),
        "+" => (5, 6, BinOp::Add),
        "-" => (5, 6, BinOp::Sub),
        "*" => (7, 8, BinOp::Mul),
        "/" => (7, 8, BinOp::Div),
        "^" => (9, 10, BinOp::Pow),
        _ => return None,
    })
}
const PREFIX_BP: u8 = 11;
const PERCENT_BP: u8 = 12;

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        self.pos += 1;
        t
    }

    fn expr(&mut self, min_bp: u8) -> Result<Expr, ParseError> {
        let mut lhs = self.prefix()?;
        loop {
            match self.peek() {
                Some(Tok::Op("%")) if PERCENT_BP >= min_bp => {
                    self.pos += 1;
                    lhs = Expr::Percent(Box::new(lhs));
                }
                Some(Tok::Op(op)) => {
                    let Some((l, r, bop)) = infix_bp(op) else { break };
                    if l < min_bp {
                        break;
                    }
                    self.pos += 1;
                    let rhs = self.expr(r)?;
                    lhs = Expr::Binary(bop, Box::new(lhs), Box::new(rhs));
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn prefix(&mut self) -> Result<Expr, ParseError> {
        match self.next() {
            Some(Tok::Op("-")) => Ok(Expr::Neg(Box::new(self.expr(PREFIX_BP)?))),
            Some(Tok::Op("+")) => self.expr(PREFIX_BP),
            Some(Tok::Num(n)) => Ok(Expr::Number(n)),
            Some(Tok::Str(s)) => Ok(Expr::Text(s)),
            Some(Tok::Err(e)) => Ok(Expr::Error(e)),
            Some(Tok::LParen) => {
                let e = self.expr(0)?;
                match self.next() {
                    Some(Tok::RParen) => Ok(e),
                    _ => Err(ParseError("missing )".into())),
                }
            }
            Some(Tok::Ident(id)) => self.ident(id),
            Some(Tok::Struct(table, inner)) => Ok(Expr::Structured(table, parse_spec(&inner)?)),
            Some(Tok::Sheet(name)) => match self.next() {
                Some(Tok::Ident(id)) if self.peek() != Some(&Tok::LParen) => match self.ident(id)? {
                    e @ (Expr::Ref(_) | Expr::Range(_)) => Ok(Expr::OnSheet(name, Box::new(e))),
                    _ => Err(ParseError(format!("bad reference after {name}!"))),
                },
                Some(Tok::Err(ErrorKind::Ref)) => Ok(Expr::Error(ErrorKind::Ref)),
                _ => Err(ParseError(format!("bad reference after {name}!"))),
            },
            Some(t) => Err(ParseError(format!("unexpected {t:?}"))),
            None => Err(ParseError("formula ends too early".into())),
        }
    }

    fn ident(&mut self, id: String) -> Result<Expr, ParseError> {
        if self.peek() == Some(&Tok::LParen) {
            self.pos += 1;
            let mut args = Vec::new();
            if self.peek() == Some(&Tok::RParen) {
                self.pos += 1;
                return Ok(Expr::Call(id.to_ascii_uppercase(), args));
            }
            loop {
                let arg = match self.peek() {
                    Some(Tok::Comma) | Some(Tok::RParen) => Expr::Missing,
                    _ => self.expr(0)?,
                };
                args.push(arg);
                match self.next() {
                    Some(Tok::Comma) => continue,
                    Some(Tok::RParen) => break,
                    _ => return Err(ParseError("missing ) after arguments".into())),
                }
            }
            return Ok(Expr::Call(id.to_ascii_uppercase(), args));
        }
        if let Some(r) = CellRef::parse(&id) {
            if self.peek() == Some(&Tok::Colon) {
                self.pos += 1;
                match self.next() {
                    Some(Tok::Ident(id2)) => {
                        let r2 = CellRef::parse(&id2).ok_or_else(|| ParseError(format!("bad range end {id2}")))?;
                        return Ok(Expr::Range(Range::new(r, r2)));
                    }
                    _ => return Err(ParseError("bad range".into())),
                }
            }
            return Ok(Expr::Ref(r));
        }
        match id.to_ascii_uppercase().as_str() {
            "TRUE" => Ok(Expr::Bool(true)),
            "FALSE" => Ok(Expr::Bool(false)),
            _ => Ok(Expr::Name(id)),
        }
    }
}

/// Parses the text after the leading "=".
pub fn parse(formula: &str) -> Result<Expr, ParseError> {
    let toks = tokenize(formula)?;
    if toks.is_empty() {
        return Err(ParseError("empty formula".into()));
    }
    let mut p = Parser { toks, pos: 0 };
    let e = p.expr(0)?;
    if p.pos < p.toks.len() {
        return Err(ParseError(format!("unexpected {:?}", p.toks[p.pos])));
    }
    Ok(e)
}

/// Writes the expression back as formula text (without "="), in the invariant grammar.
pub fn to_text(e: &Expr) -> String {
    text_of(e, false)
}

/// The text a file stores: table references to the current row written `[#This Row]`.
pub fn to_file_text(e: &Expr) -> String {
    text_of(e, true)
}

fn text_of(e: &Expr, long: bool) -> String {
    fn prec(e: &Expr) -> u8 {
        match e {
            Expr::Binary(op, _, _) => match op {
                BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => 1,
                BinOp::Concat => 3,
                BinOp::Add | BinOp::Sub => 5,
                BinOp::Mul | BinOp::Div => 7,
                BinOp::Pow => 9,
            },
            Expr::Neg(_) => 11,
            Expr::Percent(_) => 12,
            _ => 20,
        }
    }
    fn wrap(e: &Expr, min: u8, long: bool) -> String {
        let s = text_of(e, long);
        if prec(e) < min { format!("({s})") } else { s }
    }
    match e {
        Expr::Number(n) => {
            let s = format!("{n}");
            s.strip_suffix(".0").map(str::to_string).unwrap_or(s)
        }
        Expr::Text(s) => format!("\"{}\"", s.replace('"', "\"\"")),
        Expr::Bool(b) => (if *b { "TRUE" } else { "FALSE" }).into(),
        Expr::Error(k) => k.code().into(),
        Expr::Ref(r) => r.to_a1(),
        Expr::Range(r) => format!("{}:{}", r.start.to_a1(), r.end.to_a1()),
        Expr::Missing => String::new(),
        Expr::Name(n) => n.clone(),
        Expr::OnSheet(n, inner) => format!("{}!{}", quote_sheet(n), text_of(inner, long)),
        Expr::Structured(t, s) => structured_text(t, s, long),
        Expr::Neg(a) => format!("-{}", wrap(a, 11, long)),
        Expr::Percent(a) => format!("{}%", wrap(a, 12, long)),
        Expr::Binary(op, a, b) => {
            let (sym, p) = match op {
                BinOp::Add => ("+", 5),
                BinOp::Sub => ("-", 5),
                BinOp::Mul => ("*", 7),
                BinOp::Div => ("/", 7),
                BinOp::Pow => ("^", 9),
                BinOp::Concat => ("&", 3),
                BinOp::Eq => ("=", 1),
                BinOp::Ne => ("<>", 1),
                BinOp::Lt => ("<", 1),
                BinOp::Le => ("<=", 1),
                BinOp::Gt => (">", 1),
                BinOp::Ge => (">=", 1),
            };
            // Left-associative: the right side needs parentheses at equal precedence.
            format!("{}{sym}{}", wrap(a, p, long), wrap(b, p + 1, long))
        }
        Expr::Call(name, args) => format!("{name}({})", args.iter().map(|a| text_of(a, long)).collect::<Vec<_>>().join(",")),
    }
}

/// A sheet name as formulas write it: quoted when it is not a plain word, or could be read as
/// something else (a cell reference, R1C1, TRUE).
pub fn quote_sheet(name: &str) -> String {
    let mut chars = name.chars();
    let plain_start = chars.next().is_some_and(|c| c.is_alphabetic() || c == '_' || c == '\\');
    let plain = plain_start && name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.');
    let up = name.to_uppercase();
    let rc_like = {
        // R, C, R1, C12, R1C1 …
        let rest = up.trim_start_matches(['R', 'C']).trim_start_matches(|c: char| c.is_ascii_digit());
        let rest = rest.trim_start_matches(['R', 'C']).trim_start_matches(|c: char| c.is_ascii_digit());
        rest.is_empty() && (up.starts_with('R') || up.starts_with('C'))
    };
    if plain && CellRef::parse(name).is_none() && !rc_like && up != "TRUE" && up != "FALSE" {
        name.to_string()
    } else {
        format!("'{}'", name.replace('\'', "''"))
    }
}

/// Same sheet name, compared as the reference does (without regard to case).
pub fn same_sheet(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Rewrites references: `f(sheet, reference)` receives each `Ref` or `Range` with its sheet
/// qualifier (None = the formula's own sheet) and returns its replacement (the whole
/// reference, qualified or not), or None to keep it.
pub fn map_refs(e: &Expr, f: &dyn Fn(Option<&str>, &Expr) -> Option<Expr>) -> Expr {
    match e {
        Expr::Ref(_) | Expr::Range(_) => f(None, e).unwrap_or_else(|| e.clone()),
        Expr::OnSheet(n, inner) => f(Some(n), inner).unwrap_or_else(|| e.clone()),
        Expr::Neg(a) => Expr::Neg(Box::new(map_refs(a, f))),
        Expr::Percent(a) => Expr::Percent(Box::new(map_refs(a, f))),
        Expr::Binary(op, a, b) => Expr::Binary(*op, Box::new(map_refs(a, f)), Box::new(map_refs(b, f))),
        Expr::Call(n, args) => Expr::Call(n.clone(), args.iter().map(|a| map_refs(a, f)).collect()),
        other => other.clone(),
    }
}

/// True when the expression names this sheet in a reference.
#[cfg(test)]
pub fn mentions_sheet(e: &Expr, name: &str) -> bool {
    match e {
        Expr::OnSheet(n, _) => same_sheet(n, name),
        Expr::Neg(a) | Expr::Percent(a) => mentions_sheet(a, name),
        Expr::Binary(_, a, b) => mentions_sheet(a, name) || mentions_sheet(b, name),
        Expr::Call(_, args) => args.iter().any(|a| mentions_sheet(a, name)),
        _ => false,
    }
}

/// Moves relative references by (rows, cols), as when a formula is copied or a shared
/// formula is expanded (GRD-FX-010). A reference pushed off the sheet becomes #REF!.
pub fn shift(e: &Expr, dr: i64, dc: i64) -> Expr {
    use super::address::{MAX_COLS, MAX_ROWS};
    fn mv(r: &CellRef, dr: i64, dc: i64) -> Option<CellRef> {
        let row = if r.row_abs { r.row as i64 } else { r.row as i64 + dr };
        let col = if r.col_abs { r.col as i64 } else { r.col as i64 + dc };
        if row < 0 || col < 0 || row >= MAX_ROWS as i64 || col >= MAX_COLS as i64 {
            return None;
        }
        Some(CellRef { row: row as u32, col: col as u32, ..*r })
    }
    match e {
        Expr::Ref(r) => mv(r, dr, dc).map(Expr::Ref).unwrap_or(Expr::Error(ErrorKind::Ref)),
        Expr::Range(g) => match (mv(&g.start, dr, dc), mv(&g.end, dr, dc)) {
            (Some(a), Some(b)) => Expr::Range(Range { start: a, end: b }),
            _ => Expr::Error(ErrorKind::Ref),
        },
        Expr::Neg(a) => Expr::Neg(Box::new(shift(a, dr, dc))),
        Expr::Percent(a) => Expr::Percent(Box::new(shift(a, dr, dc))),
        Expr::Binary(op, a, b) => Expr::Binary(*op, Box::new(shift(a, dr, dc)), Box::new(shift(b, dr, dc))),
        Expr::Call(n, args) => Expr::Call(n.clone(), args.iter().map(|a| shift(a, dr, dc)).collect()),
        Expr::OnSheet(n, inner) => match shift(inner, dr, dc) {
            Expr::Error(k) => Expr::Error(k),
            moved => Expr::OnSheet(n.clone(), Box::new(moved)),
        },
        other => other.clone(),
    }
}

/// A formula copied from `from` and pasted transposed at `to` (Paste Special › Transpose,
/// GRD-CEL-015): fully relative references keep pointing at the same neighbour with rows and
/// columns swapped (the cell above becomes the cell to the left); references with an
/// absolute part move as in a normal paste.
pub fn transpose_shift(e: &Expr, from: (u32, u32), to: (u32, u32)) -> Expr {
    use super::address::{MAX_COLS, MAX_ROWS};
    let (dr, dc) = (to.0 as i64 - from.0 as i64, to.1 as i64 - from.1 as i64);
    let mv = |r: &CellRef| -> Option<CellRef> {
        let (row, col) = if !r.row_abs && !r.col_abs {
            (to.0 as i64 + (r.col as i64 - from.1 as i64), to.1 as i64 + (r.row as i64 - from.0 as i64))
        } else {
            (if r.row_abs { r.row as i64 } else { r.row as i64 + dr }, if r.col_abs { r.col as i64 } else { r.col as i64 + dc })
        };
        if row < 0 || col < 0 || row >= MAX_ROWS as i64 || col >= MAX_COLS as i64 {
            return None;
        }
        Some(CellRef { row: row as u32, col: col as u32, ..*r })
    };
    fn walk(e: &Expr, mv: &dyn Fn(&CellRef) -> Option<CellRef>) -> Expr {
        match e {
            Expr::Ref(r) => mv(r).map(Expr::Ref).unwrap_or(Expr::Error(ErrorKind::Ref)),
            Expr::Range(g) => match (mv(&g.start), mv(&g.end)) {
                (Some(a), Some(b)) => Expr::Range(Range::new(a, b)),
                _ => Expr::Error(ErrorKind::Ref),
            },
            Expr::Neg(a) => Expr::Neg(Box::new(walk(a, mv))),
            Expr::Percent(a) => Expr::Percent(Box::new(walk(a, mv))),
            Expr::Binary(op, a, b) => Expr::Binary(*op, Box::new(walk(a, mv)), Box::new(walk(b, mv))),
            Expr::Call(n, args) => Expr::Call(n.clone(), args.iter().map(|a| walk(a, mv)).collect()),
            Expr::OnSheet(n, inner) => match walk(inner, mv) {
                Expr::Error(k) => Expr::Error(k),
                moved => Expr::OnSheet(n.clone(), Box::new(moved)),
            },
            other => other.clone(),
        }
    }
    walk(e, &mv)
}

/// Follows cells moved by Cut and Paste (GRD-FX-011): references to cells inside `block`
/// (and ranges entirely inside it) move by (rows, cols), absolute or not; others stay.
/// References qualified with a sheet name are left to the workbook ([`relocate_ref`]).
pub fn relocate(e: &Expr, block: &Range, dr: i64, dc: i64) -> Expr {
    let mv = |r: &CellRef| CellRef { row: (r.row as i64 + dr) as u32, col: (r.col as i64 + dc) as u32, ..*r };
    match e {
        Expr::Ref(r) if block.contains(r.row, r.col) => Expr::Ref(mv(r)),
        Expr::Range(g) if block.contains(g.start.row, g.start.col) && block.contains(g.end.row, g.end.col) => {
            Expr::Range(Range { start: mv(&g.start), end: mv(&g.end) })
        }
        Expr::Neg(a) => Expr::Neg(Box::new(relocate(a, block, dr, dc))),
        Expr::Percent(a) => Expr::Percent(Box::new(relocate(a, block, dr, dc))),
        Expr::Binary(op, a, b) => Expr::Binary(*op, Box::new(relocate(a, block, dr, dc)), Box::new(relocate(b, block, dr, dc))),
        Expr::Call(n, args) => Expr::Call(n.clone(), args.iter().map(|a| relocate(a, block, dr, dc)).collect()),
        other => other.clone(),
    }
}

/// A single `Ref` or `Range` moved by Cut and Paste when it lies inside `block`.
pub fn relocate_ref(e: &Expr, block: &Range, dr: i64, dc: i64) -> Option<Expr> {
    match e {
        Expr::Ref(r) if block.contains(r.row, r.col) => Some(relocate(e, block, dr, dc)),
        Expr::Range(g) if block.contains(g.start.row, g.start.col) && block.contains(g.end.row, g.end.col) => Some(relocate(e, block, dr, dc)),
        _ => None,
    }
}

/// A cell or range a formula reads: on its own sheet (None) or on a named one.
pub type Dep = (Option<String>, Range);

/// Every cell or range the expression reads (for the dependency graph).
pub fn precedents(e: &Expr, out: &mut Vec<Dep>) {
    match e {
        Expr::Ref(r) => out.push((None, Range::new(*r, *r))),
        Expr::Range(r) => out.push((None, *r)),
        Expr::OnSheet(n, inner) => match inner.as_ref() {
            Expr::Ref(r) => out.push((Some(n.clone()), Range::new(*r, *r))),
            Expr::Range(r) => out.push((Some(n.clone()), *r)),
            _ => {}
        },
        Expr::Neg(a) | Expr::Percent(a) => precedents(a, out),
        Expr::Binary(_, a, b) => {
            precedents(a, out);
            precedents(b, out);
        }
        Expr::Call(_, args) => args.iter().for_each(|a| precedents(a, out)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
        Expr::Binary(op, Box::new(a), Box::new(b))
    }

    #[test]
    fn precedence_matches_reference() {
        // -2^2 = (-2)^2
        assert_eq!(parse("-2^2").unwrap(), bin(BinOp::Pow, Expr::Neg(Box::new(Expr::Number(2.0))), Expr::Number(2.0)));
        // 2^3^2 = (2^3)^2
        assert_eq!(
            parse("2^3^2").unwrap(),
            bin(BinOp::Pow, bin(BinOp::Pow, Expr::Number(2.0), Expr::Number(3.0)), Expr::Number(2.0))
        );
        // 1+2*3 = 1+(2*3)
        assert_eq!(
            parse("1+2*3").unwrap(),
            bin(BinOp::Add, Expr::Number(1.0), bin(BinOp::Mul, Expr::Number(2.0), Expr::Number(3.0)))
        );
        // "a"&1+1 = "a"&(1+1)
        assert!(matches!(parse("\"a\"&1+1").unwrap(), Expr::Binary(BinOp::Concat, _, _)));
        // 1+1=2 compares last
        assert!(matches!(parse("1+1=2").unwrap(), Expr::Binary(BinOp::Eq, _, _)));
    }

    #[test]
    fn calls_ranges_and_literals() {
        let e = parse("sum(A1:B$2, 3, \"x\"\"y\")").unwrap();
        let Expr::Call(name, args) = e else { panic!() };
        assert_eq!(name, "SUM");
        assert!(matches!(args[0], Expr::Range(_)));
        assert_eq!(args[2], Expr::Text("x\"y".into()));
        assert_eq!(parse("IF(A1,,2)").unwrap(), Expr::Call("IF".into(), vec![Expr::Ref(CellRef::parse("A1").unwrap()), Expr::Missing, Expr::Number(2.0)]));
        assert_eq!(parse("#N/A").unwrap(), Expr::Error(ErrorKind::NA));
        assert_eq!(parse("TRUE").unwrap(), Expr::Bool(true));
        assert_eq!(parse("50%").unwrap(), Expr::Percent(Box::new(Expr::Number(50.0))));
        assert_eq!(parse("1.5E3").unwrap(), Expr::Number(1500.0));
    }

    #[test]
    fn text_round_trip_and_shift() {
        for f in ["1+2*3", "(1+2)*3", "-2^2", "2^3^2", "2^(3^2)", "SUM(A1:B$2,3,\"x\"\"y\")", "IF(A1,,2)", "50%", "1-(2-3)", "\"a\"&B1>=C$1"] {
            let e = parse(f).unwrap();
            assert_eq!(parse(&to_text(&e)).unwrap(), e, "{f} -> {}", to_text(&e));
        }
        let e = parse("A1+$B$1+B$2+SUM(C1:C3)").unwrap();
        assert_eq!(to_text(&shift(&e, 2, 1)), "B3+$B$1+C$2+SUM(D3:D5)");
        assert_eq!(to_text(&shift(&parse("A1").unwrap(), -1, 0)), "#REF!");
    }

    #[test]
    fn sheet_references() {
        let e = parse("SUM(Foglio2!A1:B2)+'Q1 Sales'!$C$3+'l''anno'!A1").unwrap();
        assert_eq!(to_text(&e), "SUM(Foglio2!A1:B2)+'Q1 Sales'!$C$3+'l''anno'!A1");
        let mut deps = Vec::new();
        precedents(&e, &mut deps);
        assert_eq!(deps.iter().map(|d| d.0.clone()).collect::<Vec<_>>(), vec![Some("Foglio2".into()), Some("Q1 Sales".into()), Some("l'anno".into())]);
        assert_eq!(to_text(&shift(&parse("Sheet2!A1").unwrap(), 1, 1)), "Sheet2!B2");
        assert_eq!(to_text(&shift(&parse("Sheet2!A1").unwrap(), -1, 0)), "#REF!");
        assert!(parse("Sheet1:Sheet3!A1").is_err());
        assert!(parse("'a:b'!A1").is_err());
        assert!(parse("Sheet2!").is_err());
        assert!(parse("Sheet2!SUM(1)").is_err());
        for (name, want) in [("Foglio1", "Foglio1"), ("A1", "'A1'"), ("R1C1", "'R1C1'"), ("R", "'R'"), ("2024", "'2024'"), ("Conti 2024", "'Conti 2024'"), ("Società", "Società"), ("Rate", "Rate")] {
            assert_eq!(quote_sheet(name), want);
        }
        assert_eq!(to_text(&parse("Società!A1").unwrap()), "Società!A1");
        assert!(mentions_sheet(&e, "foglio2") && !mentions_sheet(&e, "Foglio3"));
    }

    #[test]
    fn syntax_errors() {
        assert!(parse("1+").is_err());
        assert!(parse("SUM(1,2").is_err());
        assert!(parse("\"open").is_err());
        assert!(parse("1 2").is_err());
    }
}
