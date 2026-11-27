//! CSV reading and writing (GRD-IO-006/008, OQ-022): UTF-8 (with or without BOM) or
//! Windows-1252, automatic separator detection among `,` `;` and tab; when two separators are
//! equally plausible the caller asks the user.


#[derive(Debug, PartialEq)]
pub enum Detect {
    Found(char),
    /// The candidates that fit equally well; the user chooses.
    Ambiguous(Vec<char>),
}

const CANDIDATES: [char; 3] = [',', ';', '\t'];

/// Decodes bytes: UTF-8 when valid (BOM removed), otherwise Windows-1252.
pub fn decode(bytes: &[u8]) -> (String, &'static str) {
    let b = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    match std::str::from_utf8(b) {
        Ok(s) => (s.to_string(), "UTF-8"),
        Err(_) => {
            const HIGH: [char; 32] = [
                '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}',
                '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
            ];
            let s = b
                .iter()
                .map(|&c| if (0x80..0xA0).contains(&c) { HIGH[(c - 0x80) as usize] } else { c as char })
                .collect();
            (s, "Windows-1252")
        }
    }
}

/// Splits records honoring quotes (fields may contain separators, quotes and line breaks).
pub fn parse(text: &str, sep: char) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    let mut any = false;
    while let Some(c) = chars.next() {
        any = true;
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                field.push(c);
            }
        } else if c == '"' && field.is_empty() {
            quoted = true;
        } else if c == sep {
            row.push(std::mem::take(&mut field));
        } else if c == '\n' || c == '\r' {
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(std::mem::take(&mut field));
            rows.push(std::mem::take(&mut row));
            any = false;
        } else {
            field.push(c);
        }
    }
    if any || !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

/// Picks the separator that splits the first lines into the same number (> 1) of fields.
pub fn detect(text: &str) -> Detect {
    let sample: String = text.lines().take(20).collect::<Vec<_>>().join("\n");
    let mut scored: Vec<(char, usize)> = Vec::new();
    for sep in CANDIDATES {
        let rows = parse(&sample, sep);
        let counts: Vec<usize> = rows.iter().filter(|r| !(r.len() == 1 && r[0].is_empty())).map(Vec::len).collect();
        let Some(&first) = counts.first() else { continue };
        if first > 1 && counts.iter().all(|&n| n == first) {
            scored.push((sep, first));
        }
    }
    match scored.len() {
        0 => Detect::Found(','),
        1 => Detect::Found(scored[0].0),
        _ => Detect::Ambiguous(scored.into_iter().map(|(c, _)| c).collect()),
    }
}

/// Non-empty fields with their position; they are read like keyboard entry (GRD-CEL-003).
pub fn to_fields(rows: Vec<Vec<String>>) -> Vec<(u32, u32, String)> {
    let mut out = Vec::new();
    for (r, row) in rows.into_iter().enumerate() {
        for (c, field) in row.into_iter().enumerate() {
            if !field.is_empty() {
                out.push((r as u32, c as u32, field));
            }
        }
    }
    out
}

/// Writes the shown values (not formulas) of the sheet, UTF-8 with BOM and CRLF, as the
/// reference's "CSV UTF-8" does.
pub fn write(entries: &[(u32, u32, String)], sep: char) -> String {
    let max_row = entries.iter().map(|e| e.0).max();
    let mut out = String::from("\u{feff}");
    let Some(max_row) = max_row else { return out };
    let max_col = entries.iter().map(|e| e.1).max().unwrap_or(0);
    let mut grid = vec![vec![String::new(); max_col as usize + 1]; max_row as usize + 1];
    for (r, c, shown) in entries {
        grid[*r as usize][*c as usize] = shown.clone();
    }
    for row in grid {
        let fields: Vec<String> = row
            .into_iter()
            .map(|f| {
                if f.contains(sep) || f.contains('"') || f.contains('\n') || f.contains('\r') {
                    format!("\"{}\"", f.replace('"', "\"\""))
                } else {
                    f
                }
            })
            .collect();
        out.push_str(&fields.join(&sep.to_string()));
        out.push_str("\r\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_fields() {
        let rows = parse("a,\"b,c\",\"d \"\"e\"\"\"\r\n1,\"x\ny\",3\n", ',');
        assert_eq!(rows, vec![vec!["a", "b,c", "d \"e\""], vec!["1", "x\ny", "3"]]);
    }

    #[test]
    fn separator_detection() {
        assert_eq!(detect("a;b;c\n1;2,5;3\n"), Detect::Found(';'));
        assert_eq!(detect("a\tb\n1\t2\n"), Detect::Found('\t'));
        assert_eq!(detect("a,b\n1,2\n"), Detect::Found(','));
        // Both "," and ";" split every line into two fields: ask the user.
        assert_eq!(detect("a,b;c\n1,2;3\n"), Detect::Ambiguous(vec![',', ';']));
    }

    #[test]
    fn decoding() {
        assert_eq!(decode(b"\xEF\xBB\xBFciao").0, "ciao");
        let (s, enc) = decode(b"caf\xe9 \x80");
        assert_eq!((s.as_str(), enc), ("café €", "Windows-1252"));
    }

    #[test]
    fn writing_quotes_when_needed() {
        let s = write(&[(0, 0, "a;b".into()), (0, 1, "x".into()), (1, 1, "say \"hi\"".into())], ';');
        assert_eq!(s, "\u{feff}\"a;b\";x\r\n;\"say \"\"hi\"\"\"\r\n");
    }
}
