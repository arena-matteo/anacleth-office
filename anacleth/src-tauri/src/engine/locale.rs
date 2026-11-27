//! Regional formats (OQ-021, OQ-006): decimal and group separators, the separator between
//! function arguments, date order, month and day names.
//!
//! Formulas and constants are stored in the invariant form used by the file formats
//! (`.` for decimals, `,` between arguments). The user types and reads them in the locale:
//! Italian `=ROUND(A1*1,22;2)` is stored as `=ROUND(A1*1.22,2)`. Function names stay in
//! English in every locale (OQ-006).

use chrono::{Datelike, NaiveDate};
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    It,
    En,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Locale {
    pub lang: Lang,
    pub decimal: char,
    pub group: char,
    /// Between function arguments in formulas as typed and shown.
    pub arg_sep: char,
    /// Dates typed as d/m/y (Italian) or m/d/y (English, United States).
    pub day_first: bool,
}

impl Default for Locale {
    fn default() -> Self {
        EN
    }
}

pub const EN: Locale = Locale { lang: Lang::En, decimal: '.', group: ',', arg_sep: ',', day_first: false };
pub const IT: Locale = Locale { lang: Lang::It, decimal: ',', group: '.', arg_sep: ';', day_first: true };

/// The format code that means "the locale's short date" (built-in format 14 in .xlsx).
pub const SHORT_DATE: &str = "m/d/yyyy";
/// The locale's short date with time (built-in format 22).
pub const SHORT_DATE_TIME: &str = "m/d/yyyy h:mm";

impl Locale {
    /// "it…" gives Italian, anything else English (United States).
    pub fn from_code(code: &str) -> Locale {
        if code.trim().to_ascii_lowercase().starts_with("it") { IT } else { EN }
    }

    pub fn code(&self) -> &'static str {
        match self.lang {
            Lang::It => "it",
            Lang::En => "en",
        }
    }

    /// The pattern the short-date code stands for in this locale.
    pub fn short_date_pattern(&self) -> &'static str {
        if self.day_first { "dd/mm/yyyy" } else { "m/d/yyyy" }
    }

    pub fn month_names(&self) -> [&'static str; 12] {
        match self.lang {
            Lang::It => [
                "gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno", "luglio", "agosto", "settembre",
                "ottobre", "novembre", "dicembre",
            ],
            Lang::En => [
                "January", "February", "March", "April", "May", "June", "July", "August", "September", "October",
                "November", "December",
            ],
        }
    }

    pub fn month_abbr(&self) -> [&'static str; 12] {
        match self.lang {
            Lang::It => ["gen", "feb", "mar", "apr", "mag", "giu", "lug", "ago", "set", "ott", "nov", "dic"],
            Lang::En => ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
        }
    }

    /// Day names starting from Sunday.
    pub fn day_names(&self) -> [&'static str; 7] {
        match self.lang {
            Lang::It => ["domenica", "lunedì", "martedì", "mercoledì", "giovedì", "venerdì", "sabato"],
            Lang::En => ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
        }
    }

    pub fn day_abbr(&self) -> [&'static str; 7] {
        match self.lang {
            Lang::It => ["dom", "lun", "mar", "mer", "gio", "ven", "sab"],
            Lang::En => ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"],
        }
    }
}

thread_local! {
    static CURRENT: Cell<Locale> = const { Cell::new(EN) };
}

/// The locale used while evaluating formulas (text-to-number coercion, TEXT, `&`).
/// The sheet sets it before every recalculation.
pub fn current() -> Locale {
    CURRENT.with(|c| c.get())
}

pub fn set_current(l: Locale) {
    CURRENT.with(|c| c.set(l));
}

/* ---------------------------------------------------------------- formulas */

fn is_invariant(loc: Locale) -> bool {
    loc.decimal == '.' && loc.arg_sep == ','
}

/// Formula text as typed in the locale -> invariant (without the leading "=").
pub fn formula_to_invariant(f: &str, loc: Locale) -> String {
    if is_invariant(loc) {
        return f.to_string();
    }
    let mut out = String::with_capacity(f.len());
    let mut in_str = false;
    let mut in_name = false; // a quoted sheet name, 'Conti; 2026'!A1
    for c in f.chars() {
        if c == '"' && !in_name {
            in_str = !in_str;
            out.push(c);
        } else if c == '\'' && !in_str {
            in_name = !in_name;
            out.push(c);
        } else if in_str || in_name {
            out.push(c);
        } else if c == loc.arg_sep {
            out.push(',');
        } else if c == loc.decimal {
            out.push('.');
        } else {
            out.push(c);
        }
    }
    out
}

/// Invariant formula text -> as shown in the locale (without the leading "=").
pub fn formula_to_local(f: &str, loc: Locale) -> String {
    if is_invariant(loc) {
        return f.to_string();
    }
    let chars: Vec<char> = f.chars().collect();
    let mut out = String::with_capacity(f.len());
    let mut in_str = false;
    let mut in_name = false; // a quoted sheet name
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' && !in_name {
            in_str = !in_str;
            out.push(c);
        } else if c == '\'' && !in_str {
            in_name = !in_name;
            out.push(c);
        } else if in_str || in_name {
            out.push(c);
        } else if c.is_alphabetic() || c == '_' || c == '\\' || c == '$' {
            // A name (function, reference, sheet such as Q1.2026!A1): copied as it is
            while i < chars.len() && (chars[i].is_alphanumeric() || "_.$\\".contains(chars[i])) {
                out.push(chars[i]);
                i += 1;
            }
            continue;
        } else if c == ',' {
            out.push(loc.arg_sep);
        } else if c == '.' {
            let next = chars.get(i + 1).copied().unwrap_or(' ');
            let prev = if i > 0 { chars[i - 1] } else { ' ' };
            let in_number = prev.is_ascii_digit() || next.is_ascii_digit();
            out.push(if in_number { loc.decimal } else { '.' });
        } else {
            out.push(c);
        }
        i += 1;
    }
    out
}

/* ---------------------------------------------------------------- dates */

pub struct DateParts {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    /// 0 = Sunday
    pub weekday: u32,
}

/// Serial number of a date in the 1900 date system, including the reference's fictitious
/// 29 February 1900 (serial 60), so that serials match files from other applications.
pub fn date_to_serial(y: i32, m: u32, d: u32) -> Option<f64> {
    if (y, m, d) == (1900, 2, 29) {
        return Some(60.0);
    }
    let date = NaiveDate::from_ymd_opt(y, m, d)?;
    let base = NaiveDate::from_ymd_opt(1899, 12, 30)?;
    let days = (date - base).num_days();
    let serial = if days < 61 { days - 1 } else { days };
    if !(1..=2_958_465).contains(&serial) {
        return None;
    }
    Some(serial as f64)
}

/// The date of the integer part of a serial (0 is shown as 0 January 1900, as the reference does).
pub fn serial_to_date(serial: f64) -> Option<DateParts> {
    if !(0.0..2_958_466.0).contains(&serial) {
        return None;
    }
    let days = serial.floor() as i64;
    match days {
        0 => return Some(DateParts { year: 1900, month: 1, day: 0, weekday: 6 }),
        60 => return Some(DateParts { year: 1900, month: 2, day: 29, weekday: 3 }),
        _ => {}
    }
    let base = if days < 60 { NaiveDate::from_ymd_opt(1899, 12, 31)? } else { NaiveDate::from_ymd_opt(1899, 12, 30)? };
    let date = base + chrono::Duration::days(days);
    Some(DateParts {
        year: date.year(),
        month: date.month(),
        day: date.day(),
        weekday: date.weekday().num_days_from_sunday(),
    })
}

/// Today as a serial (local time), with the current time when `with_time` is set.
pub fn now_serial(with_time: bool) -> f64 {
    let now = chrono::Local::now().naive_local();
    let d = date_to_serial(now.year(), now.month(), now.day()).unwrap_or(0.0);
    if with_time {
        let secs = now.time().signed_duration_since(chrono::NaiveTime::MIN).num_milliseconds() as f64 / 1000.0;
        d + secs / 86_400.0
    } else {
        d
    }
}

/* ---------------------------------------------------------------- typed values */

/// A typed constant recognized as a number, with the number format the reference applies
/// automatically (GRD-CEL-003, GRD-NUM-*): "50%" -> 0.5 shown as "0%", "16/11/2026" -> a
/// date serial shown as a short date, "€ 1.234,50" -> 1234.5 shown as currency.
#[derive(Debug, PartialEq)]
pub struct Recognized {
    pub value: f64,
    pub format: Option<String>,
}

pub fn recognize(s: &str, loc: Locale) -> Option<Recognized> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    recognize_number(t, loc).or_else(|| recognize_date_time(t, loc))
}

fn recognize_number(t: &str, loc: Locale) -> Option<Recognized> {
    let mut s = t.to_string();
    let mut negative = false;
    if s.starts_with('(') && s.ends_with(')') {
        negative = true;
        s = s[1..s.len() - 1].trim().to_string();
    }
    let mut percent = false;
    if let Some(p) = s.strip_suffix('%') {
        percent = true;
        s = p.trim_end().to_string();
    }
    let mut currency: Option<(char, bool)> = None; // (symbol, before the number)
    for sym in ['€', '$', '£'] {
        if let Some(rest) = s.strip_prefix(sym) {
            currency = Some((sym, true));
            s = rest.trim_start().to_string();
            break;
        }
        if let Some(rest) = s.strip_suffix(sym) {
            currency = Some((sym, false));
            s = rest.trim_end().to_string();
            break;
        }
    }
    if let Some(rest) = s.strip_prefix('-') {
        negative = !negative;
        s = rest.trim_start().to_string();
    } else if let Some(rest) = s.strip_prefix('+') {
        s = rest.trim_start().to_string();
    }
    // "-€ 5" puts the sign before the symbol
    if currency.is_none() {
        for sym in ['€', '$', '£'] {
            if let Some(rest) = s.strip_prefix(sym) {
                currency = Some((sym, true));
                s = rest.trim_start().to_string();
                break;
            }
        }
    }
    if percent && currency.is_some() {
        return None;
    }
    // Mantissa and exponent
    let (mantissa, exponent) = match s.find(['e', 'E']) {
        Some(i) => {
            let exp = &s[i + 1..];
            let digits = exp.strip_prefix(['+', '-']).unwrap_or(exp);
            if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            (s[..i].to_string(), Some(exp.parse::<i32>().ok()?))
        }
        None => (s.clone(), None),
    };
    let (int_part, frac_part) = match mantissa.split_once(loc.decimal) {
        Some((a, b)) => (a.to_string(), Some(b.to_string())),
        None => (mantissa.clone(), None),
    };
    if let Some(f) = &frac_part {
        if !f.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
    }
    let grouped = int_part.contains(loc.group);
    if grouped {
        // 1.234.567 : first group 1–3 digits, the others exactly 3
        let groups: Vec<&str> = int_part.split(loc.group).collect();
        if groups[0].is_empty() || groups[0].len() > 3 || groups[1..].iter().any(|g| g.len() != 3) {
            return None;
        }
        if exponent.is_some() {
            return None;
        }
    }
    let int_digits: String = int_part.chars().filter(|&c| c != loc.group).collect();
    if !int_digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if int_digits.is_empty() && frac_part.as_deref().is_none_or(str::is_empty) {
        return None;
    }
    let decimals = frac_part.as_deref().map(str::len).unwrap_or(0);
    let text = format!(
        "{}.{}{}",
        if int_digits.is_empty() { "0" } else { &int_digits },
        frac_part.as_deref().filter(|f| !f.is_empty()).unwrap_or("0"),
        exponent.map(|e| format!("e{e}")).unwrap_or_default()
    );
    let mut value: f64 = text.parse().ok()?;
    if !value.is_finite() {
        return None;
    }
    if negative {
        value = -value;
    }
    let zeros = |n: usize| if n == 0 { String::new() } else { format!(".{}", "0".repeat(n)) };
    let format = if percent {
        value /= 100.0;
        Some(format!("0{}%", zeros(decimals)))
    } else if let Some((sym, before)) = currency {
        let body = format!("#,##0{}", if decimals > 0 { ".00" } else { "" });
        Some(match (sym, before) {
            ('$', true) => format!("${body}"),
            (sym, true) => format!("\"{sym}\" {body}"),
            (sym, false) => format!("{body} \"{sym}\""),
        })
    } else if exponent.is_some() {
        Some("0.00E+00".into())
    } else if grouped {
        Some(format!("#,##0{}", if decimals > 0 { ".00" } else { "" }))
    } else {
        None
    };
    Some(Recognized { value, format })
}

fn two_digit_year(y: i32, digits: usize) -> i32 {
    if digits <= 2 {
        if y < 30 { 2000 + y } else { 1900 + y }
    } else {
        y
    }
}

fn month_from_name(s: &str, loc: Locale) -> Option<u32> {
    let s = s.to_lowercase();
    for names in [loc.month_names(), loc.month_abbr(), EN.month_names(), EN.month_abbr()] {
        if let Some(i) = names.iter().position(|n| n.to_lowercase() == s) {
            return Some(i as u32 + 1);
        }
    }
    None
}

/// Date part: d/m/y, d/m, d-mmm-y, d-mmm (m/d for English), or ISO y-m-d.
/// Returns (serial, format).
fn recognize_date(t: &str, loc: Locale) -> Option<(f64, &'static str)> {
    let sep = if t.contains('/') { '/' } else if t.contains('-') { '-' } else { return None };
    let parts: Vec<&str> = t.split(sep).map(str::trim).collect();
    if parts.iter().any(|p| p.is_empty()) || parts.len() < 2 || parts.len() > 3 {
        return None;
    }
    let num = |p: &str| -> Option<i32> { if p.chars().all(|c| c.is_ascii_digit()) && p.len() <= 4 { p.parse().ok() } else { None } };
    let this_year = chrono::Local::now().year();
    // ISO: 2026-11-16
    if parts.len() == 3 && parts[0].len() == 4 {
        let (y, m, d) = (num(parts[0])?, num(parts[1])?, num(parts[2])?);
        return date_to_serial(y, m as u32, d as u32).map(|s| (s, SHORT_DATE));
    }
    // A month name in the middle: 16-nov-2026, 16-nov
    if let Some(m) = month_from_name(parts[1], loc) {
        let d = num(parts[0])?;
        return match parts.get(2) {
            Some(y) => {
                let yy = two_digit_year(num(y)?, y.len());
                date_to_serial(yy, m, d as u32).map(|s| (s, "d-mmm-yy"))
            }
            None => date_to_serial(this_year, m, d as u32).map(|s| (s, "d-mmm")),
        };
    }
    let a = num(parts[0])?;
    let b = num(parts[1])?;
    let (d, m) = if loc.day_first { (a, b) } else { (b, a) };
    match parts.get(2) {
        Some(y) => {
            let yy = two_digit_year(num(y)?, y.len());
            date_to_serial(yy, m as u32, d as u32).map(|s| (s, SHORT_DATE))
        }
        None => date_to_serial(this_year, m as u32, d as u32).map(|s| (s, "d-mmm")),
    }
}

/// Time part: h:mm, h:mm:ss, h:mm:ss.0, with optional AM/PM. Returns (fraction of a day, format).
fn recognize_time(t: &str, loc: Locale) -> Option<(f64, String)> {
    let lower = t.to_ascii_lowercase();
    let (body, ampm) = if let Some(b) = lower.strip_suffix("am").or_else(|| lower.strip_suffix('a')) {
        (b.trim_end().to_string(), Some(false))
    } else if let Some(b) = lower.strip_suffix("pm").or_else(|| lower.strip_suffix('p')) {
        (b.trim_end().to_string(), Some(true))
    } else {
        (lower.clone(), None)
    };
    let parts: Vec<&str> = body.split(':').collect();
    if parts.len() < 2 || parts.len() > 3 {
        return None;
    }
    let int = |p: &str| -> Option<u32> { if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) { p.parse().ok() } else { None } };
    let mut h = int(parts[0])?;
    let mi = int(parts[1])?;
    let (sec, has_secs) = match parts.get(2) {
        Some(s) => {
            let s = s.replace(loc.decimal, ".");
            let v: f64 = if s.chars().all(|c| c.is_ascii_digit() || c == '.') && !s.is_empty() { s.parse().ok()? } else { return None };
            (v, true)
        }
        None => (0.0, false),
    };
    if mi > 59 || sec >= 60.0 {
        return None;
    }
    if let Some(pm) = ampm {
        if h == 0 || h > 12 {
            return None;
        }
        h = match (h, pm) {
            (12, false) => 0,
            (12, true) => 12,
            (h, true) => h + 12,
            (h, false) => h,
        };
    }
    let total = (h as f64 * 3600.0 + mi as f64 * 60.0 + sec) / 86_400.0;
    let format = if h >= 24 {
        "[h]:mm:ss".to_string()
    } else {
        let base = if has_secs { "h:mm:ss" } else { "h:mm" };
        if ampm.is_some() { format!("{base} AM/PM") } else { base.to_string() }
    };
    Some((total, format))
}

fn recognize_date_time(t: &str, loc: Locale) -> Option<Recognized> {
    if let Some((d, f)) = recognize_date(t, loc) {
        return Some(Recognized { value: d, format: Some(f.into()) });
    }
    if let Some((tm, f)) = recognize_time(t, loc) {
        return Some(Recognized { value: tm, format: Some(f) });
    }
    // "16/11/2026 14:30"
    let (date, time) = t.split_once(' ')?;
    let (d, _) = recognize_date(date.trim(), loc)?;
    let (tm, _) = recognize_time(time.trim(), loc)?;
    Some(Recognized { value: d + tm, format: Some(SHORT_DATE_TIME.into()) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(s: &str, loc: Locale) -> Option<(f64, Option<String>)> {
        recognize(s, loc).map(|x| (x.value, x.format))
    }

    #[test]
    fn formulas_convert_both_ways() {
        assert_eq!(formula_to_invariant("ROUND(A1*1,22;2)&\"a;b,c\"", IT), "ROUND(A1*1.22,2)&\"a;b,c\"");
        assert_eq!(formula_to_local("ROUND(A1*1.22,2)&\"a;b,c\"", IT), "ROUND(A1*1,22;2)&\"a;b,c\"");
        assert_eq!(formula_to_local("SUM(A1:B2,.5)", IT), "SUM(A1:B2;,5)");
        assert_eq!(formula_to_local("1.5E+3", IT), "1,5E+3");
        assert_eq!(formula_to_local("SUM(1.5,2)", EN), "SUM(1.5,2)");
        // Sheet names are not numbers or separators
        assert_eq!(formula_to_local("'Conti, 2026'!A1+Q1.2026!B2*1.5", IT), "'Conti, 2026'!A1+Q1.2026!B2*1,5");
        assert_eq!(formula_to_invariant("'Conti; 2,5'!A1+SUM(1,5;2)", IT), "'Conti; 2,5'!A1+SUM(1.5,2)");
        assert_eq!(formula_to_invariant("'l''anno'!A1;2", IT), "'l''anno'!A1,2");
    }

    #[test]
    fn numbers_in_both_locales() {
        assert_eq!(r("1,5", IT), Some((1.5, None)));
        assert_eq!(r("1.5", EN), Some((1.5, None)));
        assert_eq!(r("1.234,5", IT), Some((1234.5, Some("#,##0.00".into()))));
        assert_eq!(r("1,234", EN), Some((1234.0, Some("#,##0".into()))));
        assert_eq!(r("1.5", IT), None); // not a valid Italian number: stays text
        assert_eq!(r("12,5%", IT), Some((0.125, Some("0.0%".into()))));
        assert_eq!(r("50%", EN), Some((0.5, Some("0%".into()))));
        assert_eq!(r("€ 1.234,50", IT), Some((1234.5, Some("\"€\" #,##0.00".into()))));
        assert_eq!(r("12 €", IT), Some((12.0, Some("#,##0 \"€\"".into()))));
        assert_eq!(r("-$5.25", EN), Some((-5.25, Some("$#,##0.00".into()))));
        assert_eq!(r("(12)", EN), Some((-12.0, None)));
        assert_eq!(r("1,5E3", IT), Some((1500.0, Some("0.00E+00".into()))));
        assert_eq!(r("abc", IT), None);
        assert_eq!(r("1.2.3", EN), None);
    }

    #[test]
    fn dates_and_times() {
        assert_eq!(date_to_serial(2026, 11, 16), Some(46342.0));
        assert_eq!(date_to_serial(1900, 1, 1), Some(1.0));
        assert_eq!(date_to_serial(1900, 3, 1), Some(61.0));
        let d = serial_to_date(46342.0).unwrap();
        assert_eq!((d.year, d.month, d.day, d.weekday), (2026, 11, 16, 1));
        assert_eq!(r("16/11/2026", IT), Some((46342.0, Some(SHORT_DATE.into()))));
        assert_eq!(r("11/16/2026", EN), Some((46342.0, Some(SHORT_DATE.into()))));
        assert_eq!(r("16/11/26", IT).map(|x| x.0), Some(46342.0));
        assert_eq!(r("2026-11-16", IT).map(|x| x.0), Some(46342.0));
        assert_eq!(r("16-nov-2026", IT), Some((46342.0, Some("d-mmm-yy".into()))));
        assert_eq!(r("31/02/2026", IT), None);
        assert_eq!(r("14:30", IT), Some((14.5 / 24.0, Some("h:mm".into()))));
        assert_eq!(r("2:30 PM", EN), Some((14.5 / 24.0, Some("h:mm AM/PM".into()))));
        assert_eq!(r("25:00", IT).map(|x| x.1), Some(Some("[h]:mm:ss".into())));
        assert_eq!(r("16/11/2026 14:30", IT), Some((46342.0 + 14.5 / 24.0, Some(SHORT_DATE_TIME.into()))));
    }
}
