//! Number formats (GRD-NUM-*): renders a value with a format code in the reference's
//! syntax: up to four sections (positive;negative;zero;text), conditions such as [>=100],
//! colors, digit placeholders 0 # ?, thousands separator and scaling, percent, scientific
//! notation, quoted and escaped literals, currency tags [$€-410], dates and times
//! (d m y h s, AM/PM, elapsed [h] [m] [s], fractions of a second). Separators and month and
//! day names come from the locale.

use super::locale::{self, Locale, SHORT_DATE, SHORT_DATE_TIME};
use super::value::{Value, format_general, round_sig};

/// A rendered cell: text and, when the format asks for one, a color name
/// ("red", "blue", … or "color<n>").
#[derive(Debug, PartialEq, serde::Serialize)]
pub struct Shown {
    pub text: String,
    pub color: Option<String>,
}

/// Built-in format codes by .xlsx id (ECMA-376 §18.8.30). 14 and 22 stand for the locale's
/// short date (with time).
pub fn builtin(id: u32) -> Option<&'static str> {
    Some(match id {
        0 => "General",
        1 => "0",
        2 => "0.00",
        3 => "#,##0",
        4 => "#,##0.00",
        9 => "0%",
        10 => "0.00%",
        11 => "0.00E+00",
        12 => "# ?/?",
        13 => "# ??/??",
        14 => SHORT_DATE,
        15 => "d-mmm-yy",
        16 => "d-mmm",
        17 => "mmm-yy",
        18 => "h:mm AM/PM",
        19 => "h:mm:ss AM/PM",
        20 => "h:mm",
        21 => "h:mm:ss",
        22 => SHORT_DATE_TIME,
        37 => "#,##0 ;(#,##0)",
        38 => "#,##0 ;[Red](#,##0)",
        39 => "#,##0.00;(#,##0.00)",
        40 => "#,##0.00;[Red](#,##0.00)",
        45 => "mm:ss",
        46 => "[h]:mm:ss",
        47 => "mmss.0",
        48 => "##0.0E+0",
        49 => "@",
        _ => return None,
    })
}

/// The built-in id of a code, if it is one (used when saving .xlsx).
pub fn builtin_id(code: &str) -> Option<u32> {
    (0..=49).find(|&id| builtin(id) == Some(code))
}

pub fn is_general(code: &str) -> bool {
    code.is_empty() || code.eq_ignore_ascii_case("General")
}

/* ---------------------------------------------------------------- tokens */

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Lit(String),
    /// '0', '#' or '?'
    Digit(char),
    Dot,
    Comma,
    Percent,
    /// E+ (true) or E- (false)
    Exp(bool),
    /// date/time letter (lower case) and run length
    Date(char, usize),
    /// "AM/PM" (true) or "A/P" (false)
    AmPm(bool),
    /// [h], [m], [s]
    Elapsed(char),
    At,
    General,
}

#[derive(Debug, Default)]
struct Section {
    toks: Vec<Tok>,
    color: Option<String>,
    cond: Option<(String, f64)>,
}

fn split_sections(code: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quoted = false;
    let mut bracket = false;
    let mut escape = false;
    for c in code.chars() {
        if escape {
            out.last_mut().unwrap().push(c);
            escape = false;
            continue;
        }
        match c {
            '\\' if !quoted => escape = true,
            '"' => quoted = !quoted,
            '[' if !quoted => bracket = true,
            ']' if !quoted => bracket = false,
            ';' if !quoted && !bracket => {
                out.push(String::new());
                continue;
            }
            _ => {}
        }
        out.last_mut().unwrap().push(c);
    }
    out
}

const COLORS: [&str; 8] = ["black", "blue", "cyan", "green", "magenta", "red", "white", "yellow"];

fn tokenize(sec: &str) -> Section {
    let chars: Vec<char> = sec.chars().collect();
    let mut s = Section::default();
    let mut i = 0;
    let lit = |s: &mut Section, t: String| {
        if let Some(Tok::Lit(prev)) = s.toks.last_mut() {
            prev.push_str(&t);
        } else {
            s.toks.push(Tok::Lit(t));
        }
    };
    while i < chars.len() {
        let c = chars[i];
        match c {
            '"' => {
                let end = chars[i + 1..].iter().position(|&x| x == '"').map(|p| i + 1 + p).unwrap_or(chars.len());
                lit(&mut s, chars[i + 1..end].iter().collect());
                i = end + 1;
            }
            '\\' => {
                if let Some(&n) = chars.get(i + 1) {
                    lit(&mut s, n.to_string());
                }
                i += 2;
            }
            '_' => {
                lit(&mut s, " ".into());
                i += 2;
            }
            '*' => i += 2, // fill character: column widths are not known here
            '[' => {
                let end = chars[i..].iter().position(|&x| x == ']').map(|p| i + p).unwrap_or(chars.len());
                let inner: String = chars[i + 1..end.min(chars.len())].iter().collect();
                let lower = inner.to_ascii_lowercase();
                if COLORS.contains(&lower.as_str()) {
                    s.color = Some(lower);
                } else if let Some(n) = lower.strip_prefix("color") {
                    s.color = Some(format!("color{n}"));
                } else if let Some(cur) = inner.strip_prefix('$') {
                    lit(&mut s, cur.split('-').next().unwrap_or("").to_string());
                } else if !lower.is_empty() && lower.chars().all(|x| x == 'h') {
                    s.toks.push(Tok::Elapsed('h'));
                } else if !lower.is_empty() && lower.chars().all(|x| x == 'm') {
                    s.toks.push(Tok::Elapsed('m'));
                } else if !lower.is_empty() && lower.chars().all(|x| x == 's') {
                    s.toks.push(Tok::Elapsed('s'));
                } else if let Some(op) = ["<=", ">=", "<>", "<", ">", "="].iter().find(|op| inner.starts_with(**op)) {
                    if let Ok(v) = inner[op.len()..].trim().parse::<f64>() {
                        s.cond = Some((op.to_string(), v));
                    }
                }
                i = end + 1;
            }
            '0' | '#' | '?' => {
                s.toks.push(Tok::Digit(c));
                i += 1;
            }
            '.' => {
                s.toks.push(Tok::Dot);
                i += 1;
            }
            ',' => {
                s.toks.push(Tok::Comma);
                i += 1;
            }
            '%' => {
                s.toks.push(Tok::Percent);
                i += 1;
            }
            '@' => {
                s.toks.push(Tok::At);
                i += 1;
            }
            'E' | 'e' if matches!(chars.get(i + 1), Some('+') | Some('-')) => {
                s.toks.push(Tok::Exp(chars[i + 1] == '+'));
                i += 2;
            }
            _ => {
                let rest: String = chars[i..].iter().collect();
                let upper = rest.to_ascii_uppercase();
                if upper.starts_with("GENERAL") {
                    s.toks.push(Tok::General);
                    i += 7;
                } else if upper.starts_with("AM/PM") {
                    s.toks.push(Tok::AmPm(true));
                    i += 5;
                } else if upper.starts_with("A/P") {
                    s.toks.push(Tok::AmPm(false));
                    i += 3;
                } else if "yYmMdDhHsS".contains(c) {
                    let lower = c.to_ascii_lowercase();
                    let mut n = 1;
                    while chars.get(i + n).is_some_and(|x| x.to_ascii_lowercase() == lower) {
                        n += 1;
                    }
                    s.toks.push(Tok::Date(lower, n));
                    i += n;
                } else {
                    lit(&mut s, c.to_string());
                    i += 1;
                }
            }
        }
    }
    s
}

/// What a number format shows: a date (with or without time), a time only, or a number.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Shows {
    Number,
    Date,
    Time,
}

/// Whether a format shows dates or times (AutoFill steps by day or by hour, GRD-CEL-008).
pub fn shows(code: &str, loc: Locale) -> Shows {
    let code = match code {
        SHORT_DATE => loc.short_date_pattern().to_string(),
        SHORT_DATE_TIME => format!("{} h:mm", loc.short_date_pattern()),
        c => c.to_string(),
    };
    let Some(first) = split_sections(&code).into_iter().next() else { return Shows::Number };
    let s = tokenize(&first);
    if !is_date_section(&s) {
        return Shows::Number;
    }
    let day_or_year = s.toks.iter().any(|t| matches!(t, Tok::Date('d' | 'y', _)));
    let clock = s.toks.iter().any(|t| matches!(t, Tok::Date('h' | 's', _) | Tok::AmPm(_) | Tok::Elapsed(_)));
    if day_or_year || !clock { Shows::Date } else { Shows::Time }
}

fn is_date_section(s: &Section) -> bool {
    s.toks.iter().any(|t| matches!(t, Tok::Date(..) | Tok::AmPm(_) | Tok::Elapsed(_)))
}

/* ---------------------------------------------------------------- rendering */

/// "General" with the locale's decimal separator.
pub fn general(n: f64, loc: Locale) -> String {
    let s = format_general(n);
    if loc.decimal == '.' { s } else { s.replace('.', &loc.decimal.to_string()) }
}

pub fn render(v: &Value, code: &str, loc: Locale) -> Shown {
    let plain = |text: String| Shown { text, color: None };
    match v {
        Value::Empty => plain(String::new()),
        Value::Error(e) => plain(e.code().into()),
        Value::Bool(b) => plain((if *b { "TRUE" } else { "FALSE" }).into()),
        Value::Text(t) => {
            let secs = split_sections(code);
            let sec = if secs.len() >= 4 {
                Some(tokenize(&secs[3]))
            } else if secs.len() == 1 && secs[0].contains('@') {
                Some(tokenize(&secs[0]))
            } else {
                None
            };
            match sec {
                Some(s) => {
                    let mut out = String::new();
                    for tok in &s.toks {
                        match tok {
                            Tok::At => out.push_str(t),
                            Tok::Lit(l) => out.push_str(l),
                            _ => {}
                        }
                    }
                    Shown { text: out, color: s.color }
                }
                None => plain(t.clone()),
            }
        }
        Value::Number(n) => render_number(*n, code, loc),
    }
}

fn cond_holds(op: &str, limit: f64, n: f64) -> bool {
    match op {
        "<" => n < limit,
        "<=" => n <= limit,
        ">" => n > limit,
        ">=" => n >= limit,
        "=" => n == limit,
        _ => n != limit,
    }
}

fn render_number(n: f64, code: &str, loc: Locale) -> Shown {
    if is_general(code) {
        return Shown { text: general(n, loc), color: None };
    }
    let code = match code {
        SHORT_DATE => loc.short_date_pattern().to_string(),
        SHORT_DATE_TIME => format!("{} h:mm", loc.short_date_pattern()),
        c => c.to_string(),
    };
    let mut secs: Vec<Section> = split_sections(&code).iter().take(3).map(|s| tokenize(s)).collect();
    // (section, value to show, whether the sign is printed)
    let (sec, val, signed) = if secs.iter().any(|s| s.cond.is_some()) {
        let pick = secs.iter().position(|s| s.cond.as_ref().is_some_and(|(op, l)| cond_holds(op, *l, n)));
        match pick {
            Some(i) => (i, n.abs(), n < 0.0 && i == 0 && secs.len() == 1),
            None => {
                let fallback = secs.iter().rposition(|s| s.cond.is_none()).unwrap_or(secs.len() - 1);
                (fallback, n.abs(), n < 0.0)
            }
        }
    } else {
        match secs.len() {
            1 => (0, n.abs(), n < 0.0),
            2 => {
                if n < 0.0 { (1, n.abs(), false) } else { (0, n, false) }
            }
            _ => {
                if n > 0.0 {
                    (0, n, false)
                } else if n < 0.0 {
                    (1, n.abs(), false)
                } else {
                    (2, 0.0, false)
                }
            }
        }
    };
    let s = std::mem::take(&mut secs[sec]);
    let color = s.color.clone();
    let text = if is_date_section(&s) {
        // Dates use the signed value: negative serials cannot be shown.
        render_date(n, &s, loc)
    } else {
        let body = render_digits(val, &s, loc);
        if signed && body.chars().any(|c| c.is_ascii_digit() && c != '0') { format!("-{body}") } else { body }
    };
    Shown { text, color }
}

/// Rounds half away from zero after removing binary noise (2.675 -> 2.68 with 2 decimals).
fn round_to(x: f64, decimals: usize) -> f64 {
    let f = 10f64.powi(decimals as i32);
    let scaled = round_sig(x * f, 15);
    (scaled.abs() + 0.5).floor().copysign(scaled) / f
}

fn render_digits(mut v: f64, s: &Section, loc: Locale) -> String {
    let toks = &s.toks;
    if toks.iter().any(|t| matches!(t, Tok::General)) {
        let mut out = String::new();
        for t in toks {
            match t {
                Tok::General => out.push_str(&general(v, loc)),
                Tok::Lit(l) => out.push_str(l),
                Tok::Percent => out.push('%'),
                _ => {}
            }
        }
        return out;
    }
    let exp_at = toks.iter().position(|t| matches!(t, Tok::Exp(_)));
    let body_end = exp_at.unwrap_or(toks.len());
    let dot_at = toks[..body_end].iter().position(|t| *t == Tok::Dot);
    let int_end = dot_at.unwrap_or(body_end);

    // Scaling: commas right after the last digit placeholder divide by 1000 each.
    let last_digit = toks[..body_end].iter().rposition(|t| matches!(t, Tok::Digit(_)));
    let mut scale_commas = Vec::new();
    if let Some(ld) = last_digit {
        let mut j = ld + 1;
        while j < body_end && toks[j] == Tok::Comma {
            scale_commas.push(j);
            j += 1;
        }
    }
    let first_digit = toks[..int_end].iter().position(|t| matches!(t, Tok::Digit(_)));
    let grouping = toks[..int_end].iter().enumerate().any(|(i, t)| {
        *t == Tok::Comma && !scale_commas.contains(&i) && first_digit.is_some_and(|f| f < i)
            && toks[i + 1..int_end].iter().any(|x| matches!(x, Tok::Digit(_)))
    });
    let percents = toks.iter().filter(|t| **t == Tok::Percent).count();
    v *= 100f64.powi(percents as i32);
    v /= 1000f64.powi(scale_commas.len() as i32);

    let int_ph = toks[..int_end].iter().filter(|t| matches!(t, Tok::Digit(_))).count();
    let dec_tokens: &[Tok] = match dot_at {
        Some(d) => &toks[d + 1..body_end],
        None => &[],
    };
    let decimals = dec_tokens.iter().filter(|t| matches!(t, Tok::Digit(_))).count();

    // Scientific notation
    let mut exponent = 0i32;
    if exp_at.is_some() && v != 0.0 {
        let e = v.abs().log10().floor() as i32;
        let engineering = int_ph > 1 && matches!(toks[..int_end].iter().find(|t| matches!(t, Tok::Digit(_))), Some(Tok::Digit('#')));
        exponent = if engineering { e.div_euclid(int_ph as i32) * int_ph as i32 } else { e - (int_ph.max(1) as i32 - 1) };
        let mut m = round_to(v / 10f64.powi(exponent), decimals);
        let limit = 10f64.powi(int_ph.max(1) as i32);
        if !engineering && m.abs() >= limit {
            exponent += 1;
            m = round_to(v / 10f64.powi(exponent), decimals);
        }
        v = m;
    }

    let rounded = round_to(v, decimals);
    let fixed = format!("{:.*}", decimals, rounded.abs());
    let (int_str, frac_str) = match fixed.split_once('.') {
        Some((a, b)) => (a.to_string(), b.to_string()),
        None => (fixed.clone(), String::new()),
    };
    let int_digits: Vec<char> = if int_str == "0" { Vec::new() } else { int_str.chars().collect() };

    // Integer part, built right to left.
    let mut rev: Vec<String> = Vec::new();
    let mut remaining = int_digits.len();
    let mut pos = 0usize;
    let leftmost = first_digit;
    let push_digit = |rev: &mut Vec<String>, d: char, pos: &mut usize| {
        if grouping && *pos > 0 && *pos % 3 == 0 {
            rev.push(loc.group.to_string());
        }
        rev.push(d.to_string());
        *pos += 1;
    };
    for (i, t) in toks[..int_end].iter().enumerate().rev() {
        match t {
            Tok::Digit(k) => {
                if Some(i) == leftmost {
                    if remaining == 0 {
                        match k {
                            '0' => push_digit(&mut rev, '0', &mut pos),
                            '?' => rev.push(" ".into()),
                            _ => {}
                        }
                    }
                    while remaining > 0 {
                        remaining -= 1;
                        push_digit(&mut rev, int_digits[remaining], &mut pos);
                    }
                } else if remaining > 0 {
                    remaining -= 1;
                    push_digit(&mut rev, int_digits[remaining], &mut pos);
                } else {
                    match k {
                        '0' => push_digit(&mut rev, '0', &mut pos),
                        '?' => rev.push(" ".into()),
                        _ => {}
                    }
                }
            }
            Tok::Lit(l) => rev.push(l.clone()),
            Tok::Percent => rev.push("%".into()),
            _ => {}
        }
    }
    let mut out: String = rev.into_iter().rev().collect();

    // Decimal part
    if dot_at.is_some() {
        out.push(loc.decimal);
        let frac: Vec<char> = frac_str.chars().collect();
        let kinds: Vec<char> = dec_tokens.iter().filter_map(|t| if let Tok::Digit(k) = t { Some(*k) } else { None }).collect();
        let mut shown: Vec<String> = frac.iter().map(|c| c.to_string()).collect();
        for i in (0..kinds.len()).rev() {
            if kinds[i] == '0' || frac.get(i) != Some(&'0') {
                break;
            }
            shown[i] = if kinds[i] == '?' { " ".into() } else { String::new() };
        }
        let mut di = 0;
        for t in dec_tokens {
            match t {
                Tok::Digit(_) => {
                    out.push_str(shown.get(di).map(String::as_str).unwrap_or(""));
                    di += 1;
                }
                Tok::Lit(l) => out.push_str(l),
                Tok::Percent => out.push('%'),
                _ => {}
            }
        }
    }

    // Exponent
    if let Some(e) = exp_at {
        let plus = matches!(toks[e], Tok::Exp(true));
        let min_digits = toks[e + 1..].iter().filter(|t| matches!(t, Tok::Digit('0'))).count().max(1);
        out.push('E');
        if exponent < 0 {
            out.push('-');
        } else if plus {
            out.push('+');
        }
        out.push_str(&format!("{:0>width$}", exponent.abs(), width = min_digits));
        for t in &toks[e + 1..] {
            if let Tok::Lit(l) = t {
                out.push_str(l);
            }
        }
    }
    out
}

fn render_date(n: f64, s: &Section, loc: Locale) -> String {
    let toks = &s.toks;
    if n < 0.0 {
        return "#".repeat(10);
    }
    // Fractions of a second: ".0", ".00", ".000" right after a seconds token.
    let mut frac_digits = 0usize;
    for (i, t) in toks.iter().enumerate() {
        if *t == Tok::Dot && i > 0 && matches!(toks[i - 1], Tok::Date('s', _) | Tok::Elapsed('s')) {
            frac_digits = toks[i + 1..].iter().take_while(|t| **t == Tok::Digit('0')).count();
        }
    }
    let unit = 10f64.powi(frac_digits as i32);
    let total = (round_sig(n * 86_400.0, 15) * unit).round() / unit; // seconds, rounded to the shown precision
    let day_serial = (total / 86_400.0).floor();
    let Some(date) = locale::serial_to_date(day_serial) else { return "#".repeat(10) };
    let secs_of_day = total - day_serial * 86_400.0;
    let whole = secs_of_day.floor() as u64;
    let (h, mi, sec) = (whole / 3600, (whole % 3600) / 60, whole % 60);
    let sub = secs_of_day - whole as f64;
    let ampm = toks.iter().any(|t| matches!(t, Tok::AmPm(_)));
    // An "m" is minutes after an hour or before a second.
    let time_neighbors: Vec<Option<char>> = toks
        .iter()
        .map(|t| match t {
            Tok::Date(c, _) => Some(*c),
            Tok::Elapsed(c) => Some(*c),
            _ => None,
        })
        .collect();
    let is_minute = |i: usize| -> bool {
        let prev = (0..i).rev().find_map(|j| time_neighbors[j]);
        let next = (i + 1..toks.len()).find_map(|j| time_neighbors[j]);
        prev == Some('h') || next == Some('s')
    };
    let mut out = String::new();
    let mut i = 0;
    while i < toks.len() {
        match &toks[i] {
            Tok::Lit(l) => out.push_str(l),
            Tok::Date('y', len) => {
                if *len <= 2 { out.push_str(&format!("{:02}", date.year.rem_euclid(100))) } else { out.push_str(&format!("{:04}", date.year)) }
            }
            Tok::Date('m', len) if *len <= 2 && is_minute(i) => {
                out.push_str(&if *len == 2 { format!("{mi:02}") } else { mi.to_string() });
            }
            Tok::Date('m', len) => {
                let m = date.month as usize - 1;
                match len {
                    1 => out.push_str(&date.month.to_string()),
                    2 => out.push_str(&format!("{:02}", date.month)),
                    3 => out.push_str(loc.month_abbr()[m]),
                    5 => out.push(loc.month_names()[m].chars().next().unwrap_or(' ').to_ascii_uppercase()),
                    _ => out.push_str(loc.month_names()[m]),
                }
            }
            Tok::Date('d', len) => match len {
                1 => out.push_str(&date.day.to_string()),
                2 => out.push_str(&format!("{:02}", date.day)),
                3 => out.push_str(loc.day_abbr()[date.weekday as usize]),
                _ => out.push_str(loc.day_names()[date.weekday as usize]),
            },
            Tok::Date('h', len) => {
                let hh = if ampm { if h % 12 == 0 { 12 } else { h % 12 } } else { h };
                out.push_str(&if *len >= 2 { format!("{hh:02}") } else { hh.to_string() });
            }
            Tok::Date('s', len) => out.push_str(&if *len >= 2 { format!("{sec:02}") } else { sec.to_string() }),
            Tok::Date(c, len) => out.push_str(&c.to_string().repeat(*len)),
            Tok::Elapsed(c) => {
                let v = match c {
                    'h' => (total / 3600.0).floor(),
                    'm' => (total / 60.0).floor(),
                    _ => total.floor(),
                };
                out.push_str(&format!("{v}"));
            }
            Tok::AmPm(full) => {
                let pm = h >= 12;
                out.push_str(match (full, pm) {
                    (true, false) => "AM",
                    (true, true) => "PM",
                    (false, false) => "A",
                    (false, true) => "P",
                });
            }
            Tok::Dot if frac_digits > 0 && i > 0 && matches!(toks[i - 1], Tok::Date('s', _) | Tok::Elapsed('s')) => {
                out.push(loc.decimal);
                let digits = format!("{:.*}", frac_digits, sub);
                out.push_str(digits.split_once('.').map(|x| x.1).unwrap_or(""));
                i += frac_digits;
            }
            Tok::Dot => out.push('.'),
            Tok::Comma => out.push(','),
            Tok::Percent => out.push('%'),
            Tok::Digit(d) => out.push(*d),
            Tok::Exp(p) => out.push_str(if *p { "E+" } else { "E-" }),
            Tok::At | Tok::General => {}
        }
        i += 1;
    }
    out
}

/* ---------------------------------------------------------------- editing helpers */

/// What the formula bar shows for a number with this format (GRD-CEL-004): dates and times
/// in the locale's short form, percentages with "%", other numbers with full precision.
pub fn edit_text(n: f64, code: &str, loc: Locale) -> String {
    let secs = split_sections(code);
    let first = tokenize(secs.first().map(String::as_str).unwrap_or(""));
    if is_date_section(&first) {
        let has_date = first.toks.iter().any(|t| matches!(t, Tok::Date('y', _) | Tok::Date('d', _)))
            || first.toks.iter().enumerate().any(|(i, t)| matches!(t, Tok::Date('m', _)) && !minute_at(&first.toks, i));
        let has_time = first.toks.iter().any(|t| matches!(t, Tok::Date('h', _) | Tok::Date('s', _) | Tok::Elapsed(_) | Tok::AmPm(_)));
        let date_part = render_number(n, SHORT_DATE, loc).text;
        let time_part = render_number(n, if n >= 1.0 && !has_date { "[h]:mm:ss" } else { "h:mm:ss" }, loc).text;
        return match (has_date, has_time) {
            (true, true) => format!("{date_part} {time_part}"),
            (true, false) => date_part,
            _ => time_part,
        };
    }
    if first.toks.contains(&Tok::Percent) {
        return format!("{}%", full_precision(n * 100.0, loc));
    }
    full_precision(n, loc)
}

fn minute_at(toks: &[Tok], i: usize) -> bool {
    let kind = |t: &Tok| match t {
        Tok::Date(c, _) | Tok::Elapsed(c) => Some(*c),
        _ => None,
    };
    let prev = toks[..i].iter().rev().find_map(kind);
    let next = toks[i + 1..].iter().find_map(kind);
    prev == Some('h') || next == Some('s')
}

/// Up to 15 significant digits, no exponent for ordinary magnitudes, locale decimal.
pub fn full_precision(n: f64, loc: Locale) -> String {
    let r = round_sig(n, 15);
    let s = if r != 0.0 && (r.abs() >= 1e15 || r.abs() < 1e-9) { format!("{r:E}") } else { format!("{r}") };
    if loc.decimal == '.' { s } else { s.replace('.', &loc.decimal.to_string()) }
}

/// Adds or removes decimals (the "Increase/Decrease decimal" buttons). A General cell gets
/// the decimals it currently shows, plus or minus one.
pub fn adjust_decimals(code: &str, shown_general: &str, delta: i32, loc: Locale) -> String {
    if is_general(code) {
        let current = shown_general.split_once(loc.decimal).map(|x| x.1.len()).unwrap_or(0) as i32;
        let d = (current + delta).max(0) as usize;
        return if d == 0 { "0".into() } else { format!("0.{}", "0".repeat(d)) };
    }
    split_sections(code)
        .iter()
        .map(|sec| adjust_section(sec, delta))
        .collect::<Vec<_>>()
        .join(";")
}

fn adjust_section(sec: &str, delta: i32) -> String {
    // Work on the raw text, outside quotes and brackets: find the last digit placeholder.
    let chars: Vec<char> = sec.chars().collect();
    let mut quoted = false;
    let mut bracket = false;
    let mut last_ph = None;
    let mut dot = None;
    for (i, &c) in chars.iter().enumerate() {
        match c {
            '"' => quoted = !quoted,
            '[' if !quoted => bracket = true,
            ']' if !quoted => bracket = false,
            '0' | '#' | '?' if !quoted && !bracket => last_ph = Some(i),
            '.' if !quoted && !bracket && dot.is_none() => dot = Some(i),
            _ => {}
        }
    }
    let Some(last) = last_ph else { return sec.to_string() };
    let mut out: Vec<char> = chars.clone();
    if delta > 0 {
        let insert: Vec<char> = if dot.is_some() { vec!['0'] } else { vec!['.', '0'] };
        out.splice(last + 1..last + 1, insert);
    } else if let Some(d) = dot {
        if last > d {
            out.remove(last);
            if last == d + 1 {
                out.remove(d);
            }
        }
    }
    out.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::locale::{EN, IT};

    fn f(n: f64, code: &str, loc: Locale) -> String {
        render(&Value::Number(n), code, loc).text
    }

    #[test]
    fn digits_grouping_and_rounding() {
        assert_eq!(f(1234.567, "0.00", EN), "1234.57");
        assert_eq!(f(1234.567, "#,##0.00", EN), "1,234.57");
        assert_eq!(f(1234.567, "#,##0.00", IT), "1.234,57");
        assert_eq!(f(1234567.0, "#,##0", IT), "1.234.567");
        assert_eq!(f(0.5, "#,##0", EN), "1");
        assert_eq!(f(0.25, "#.##", EN), ".25");
        assert_eq!(f(5.0, "#.##", EN), "5.");
        assert_eq!(f(2.675, "0.00", EN), "2.68");
        assert_eq!(f(-1234.5, "#,##0.00", EN), "-1,234.50");
        assert_eq!(f(7.0, "000", EN), "007");
        assert_eq!(f(1.5, "0.0?", EN), "1.5 ");
        assert_eq!(f(1234567.0, "#,##0,", EN), "1,235");
        assert_eq!(f(1234567.0, "0.0,,\"M\"", EN), "1.2M");
        assert_eq!(f(0.0, "0.00", EN), "0.00");
    }

    #[test]
    fn percent_scientific_currency_text() {
        assert_eq!(f(0.125, "0.0%", IT), "12,5%");
        assert_eq!(f(0.5, "0%", EN), "50%");
        assert_eq!(f(12345.0, "0.00E+00", EN), "1.23E+04");
        assert_eq!(f(0.00012, "0.00E+00", IT), "1,20E-04");
        assert_eq!(f(12345.0, "##0.0E+0", EN), "12.3E+3");
        assert_eq!(f(1234.5, "\"€\" #,##0.00", IT), "€ 1.234,50");
        assert_eq!(f(1234.5, "[$€-410] #,##0.00", IT), "€ 1.234,50");
        assert_eq!(f(-5.0, "$#,##0.00", EN), "-$5.00");
        assert_eq!(f(3.0, "0 \"pz\"", IT), "3 pz");
        assert_eq!(render(&Value::Text("x".into()), "0;0;0;\"<\"@\">\"", EN).text, "<x>");
        assert_eq!(render(&Value::Text("x".into()), "0.00", EN).text, "x");
    }

    #[test]
    fn sections_colors_conditions() {
        let code = "#,##0.00;[Red](#,##0.00);\"zero\"";
        assert_eq!(render(&Value::Number(-3.0), code, EN), Shown { text: "(3.00)".into(), color: Some("red".into()) });
        assert_eq!(f(0.0, code, EN), "zero");
        assert_eq!(f(5.0, code, EN), "5.00");
        assert_eq!(f(150.0, "[>=100]\"big\";\"small\"", EN), "big");
        assert_eq!(f(15.0, "[>=100]\"big\";\"small\"", EN), "small");
        assert_eq!(f(-1.0, "0;-0;\"-\"", EN), "-1");
    }

    #[test]
    fn dates_and_times() {
        let d = 46342.0 + 14.5 / 24.0; // 16 Nov 2026 14:30
        assert_eq!(f(d, SHORT_DATE, IT), "16/11/2026");
        assert_eq!(f(d, SHORT_DATE, EN), "11/16/2026");
        assert_eq!(f(d, "dddd d mmmm yyyy", IT), "lunedì 16 novembre 2026");
        assert_eq!(f(d, "ddd, mmm d, yy", EN), "Mon, Nov 16, 26");
        assert_eq!(f(d, "h:mm", IT), "14:30");
        assert_eq!(f(d, "h:mm AM/PM", EN), "2:30 PM");
        assert_eq!(f(d, "hh:mm:ss", EN), "14:30:00");
        assert_eq!(f(d, SHORT_DATE_TIME, IT), "16/11/2026 14:30");
        assert_eq!(f(1.5, "[h]:mm", EN), "36:00");
        assert_eq!(f(d, "mmmmm", EN), "N");
        assert_eq!(f(0.5 + 1.25 / 86400.0, "h:mm:ss.00", IT), "12:00:01,25");
        assert_eq!(f(59.0 / 1440.0 + 59.6 / 86400.0, "h:mm:ss", EN), "1:00:00");
        assert_eq!(f(60.0, "d/m/yyyy", EN), "29/2/1900");
        assert_eq!(f(-1.0, "d/m/yyyy", EN), "##########");
    }

    #[test]
    fn editing_text_and_decimals() {
        assert_eq!(edit_text(46342.0, SHORT_DATE, IT), "16/11/2026");
        assert_eq!(edit_text(0.5, "h:mm", IT), "12:00:00");
        assert_eq!(edit_text(0.125, "0.0%", IT), "12,5%");
        assert_eq!(edit_text(2.0 / 3.0, "0.00", IT), "0,666666666666667");
        assert_eq!(adjust_decimals("General", "1,5", 1, IT), "0.00");
        assert_eq!(adjust_decimals("General", "12", -1, IT), "0");
        assert_eq!(adjust_decimals("#,##0", "", 1, IT), "#,##0.0");
        assert_eq!(adjust_decimals("#,##0.0", "", -1, IT), "#,##0");
        assert_eq!(adjust_decimals("0.00%", "", -1, IT), "0.0%");
        assert_eq!(adjust_decimals("\"€\" #,##0.00;[Red]-\"€\" #,##0.00", "", 1, IT), "\"€\" #,##0.000;[Red]-\"€\" #,##0.000");
        assert_eq!(builtin_id("0.00%"), Some(10));
        assert_eq!(builtin_id(SHORT_DATE), Some(14));
    }
}
