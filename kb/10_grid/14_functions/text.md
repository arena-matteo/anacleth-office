---
id: FN-TEXT
title: Text functions
app: grid
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/10_grid/11_cell-model-data-entry.md, kb/10_grid/14_functions/math-trig-1.md, kb/40_cross-cutting.md]
sources_count: 46
function_count: 42
category_total: 42
---

# Text functions

**Official list:** "Text functions" section of https://support.microsoft.com/en-us/excel/excel-functions-by-category (42 entries, retrieved 2026-11-16). Field conventions are in the header of `math-trig-1.md`.

**List rows that name two functions:** FIND/FINDB, LEFT/LEFTB, LEN/LENB, MID/MIDB, REPLACE/REPLACEB, RIGHT/RIGHTB and SEARCH/SEARCHB are one row each in the official list, so each pair has one entry here.
- The "B" variant counts bytes instead of characters, but only when a double-byte (DBCS) language is the default editing language. In every other locale it behaves exactly like the character version.
- Microsoft's current pages no longer describe the byte rule. It is cross-checked against LibreOffice Help (LENB: one CJK character counts as 2 bytes).

**General text rules:**
- Text results longer than 32,767 characters give `#VALUE!`.
- Numbers passed as text arguments are first converted with General formatting.
- Positions are 1-based.

### ASC
- **Category:** Text
- **Syntax:** ASC(text)
- **Arguments:** text — text, required.
- **Returns:** Text
- **Semantics:** In double-byte languages, turns full-width (double-byte) characters into their half-width (single-byte) forms. Text without full-width characters is returned unchanged.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ASC
- **Example:** =ASC("ABC") → "ABC" (unchanged, because there are no full-width characters)
- **Tier:** V2

### ARRAYTOTEXT
- **Category:** Text
- **Syntax:** ARRAYTOTEXT(array, [format])
- **Arguments:** array — required; format — optional: 0 = concise (default), 1 = strict.
- **Returns:** Text
- **Semantics:** Concise format joins the values as they would appear in General format, separated by ", ". Strict format writes an array-constant string that can be pasted back into a formula: braces, quoted text, and the locale's row and column separators.
- **Errors:** `#VALUE!` for a format other than 0 or 1.
- **Array/spill:** Consumes the array and returns one text value.
- **Volatile:** N
- **Introduced:** Excel 2021
- **OpenFormula:** none
- **Example:** =ARRAYTOTEXT({1,"b";TRUE,4},1) → "{1,"b";TRUE,4}"; with format 0 → "1, b, TRUE, 4" (hand-derived; LibreOffice has no ARRAYTOTEXT)
- **Tier:** V2

### BAHTTEXT
- **Category:** Text
- **Syntax:** BAHTTEXT(number)
- **Arguments:** number — num, required.
- **Returns:** Text
- **Semantics:** Writes the number in Thai words and adds the Baht currency suffix.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** none
- **Example:** =BAHTTEXT(21) → the Thai-language amount for twenty-one baht [UNVERIFIED exact string]
- **Tier:** V2

### CHAR
- **Category:** Text
- **Syntax:** CHAR(number)
- **Arguments:** number — integer 1–255, required.
- **Returns:** Text (one character)
- **Semantics:** Character with that code in the platform character set (ANSI on Windows, the Macintosh set on macOS). Which set the product uses for 128–255 is an open question.
- **Errors:** `#VALUE!` outside 1–255.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** CHAR
- **Example:** =CHAR(65) → "A"
- **Tier:** MVP

### CLEAN
- **Category:** Text
- **Syntax:** CLEAN(text)
- **Arguments:** text — required.
- **Returns:** Text
- **Semantics:** Removes the control characters with codes 0–31. It does not remove 127, 129, 141, 143, 144, 157 or the non-breaking space 160.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** CLEAN
- **Example:** =LEN(CLEAN("a"&CHAR(9)&"b")) → 2
- **Tier:** MVP

### CODE
- **Category:** Text
- **Syntax:** CODE(text)
- **Arguments:** text — non-empty, required.
- **Returns:** Number
- **Semantics:** Code of the first character in the platform character set. It is the inverse of CHAR.
- **Errors:** `#VALUE!` for "" [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** CODE
- **Example:** =CODE("A") → 65
- **Tier:** V1

### CONCAT
- **Category:** Text
- **Syntax:** CONCAT(text1, [text2], …)
- **Arguments:** text1…text253 — text, numbers, ranges or arrays.
- **Returns:** Text
- **Semantics:** Joins all the items, including every cell of ranges and arrays, with no delimiter. Empty cells add nothing.
- **Errors:** `#VALUE!` above 32,767 characters.
- **Array/spill:** Aggregates its arguments into one text.
- **Volatile:** N
- **Introduced:** Excel 2019
- **OpenFormula:** none (closest: CONCATENATE, which does not expand ranges)
- **Example:** =CONCAT("x",{"1","2"},3) → "x123"
- **Tier:** MVP

### CONCATENATE
- **Category:** Text
- **Syntax:** CONCATENATE(text1, [text2], …)
- **Arguments:** text1…text255 — text, numbers or single-cell references, up to 8,192 characters in total.
- **Returns:** Text
- **Semantics:** Joins the items. Kept for compatibility, with CONCAT as the replacement. A range argument does not join its cells: under dynamic arrays it lifts [UNVERIFIED exact behavior].
- **Errors:** `#VALUE!` above the length limit.
- **Array/spill:** Lifts when given arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** CONCATENATE
- **Example:** =CONCATENATE("Q",3,"-",2026) → "Q3-2026"
- **Tier:** MVP

### DBCS
- **Category:** Text
- **Syntax:** DBCS(text)
- **Arguments:** text — required.
- **Returns:** Text
- **Semantics:** In double-byte languages, converts half-width letters and katakana to full-width. The function's localized name and behavior depend on the language.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** none
- **Example:** =DBCS("ABC") → "ＡＢＣ" in a Japanese locale [UNVERIFIED; LibreOffice did not resolve this name]
- **Tier:** V2

### DETECTLANGUAGE
- **Category:** Text
- **Syntax:** DETECTLANGUAGE(text)
- **Arguments:** text — text or range, required.
- **Returns:** Text (language code)
- **Semantics:** Identifies the language of the text by calling an online Microsoft service.
- **Errors:** Service-dependent.
- **Array/spill:** Lifts.
- **Volatile:** N [UNVERIFIED]
- **Introduced:** Microsoft 365
- **OpenFormula:** none
- **Example:** =DETECTLANGUAGE("Bonjour") → "fr" (service result; not reproducible offline)
- **Tier:** OUT (service-backed online function; violates the offline constraint)

### DOLLAR
- **Category:** Text
- **Syntax:** DOLLAR(number, [decimals])
- **Arguments:** number — required; decimals — optional, default 2; a negative value rounds to the left of the decimal point.
- **Returns:** Text
- **Semantics:** Rounds the number and formats it as currency text, using the locale's currency symbol and the pattern $#,##0.00_);($#,##0.00).
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DOLLAR
- **Example:** =DOLLAR(1234.567,1) → "$1,234.6" in an en-US locale
- **Tier:** V1

### EXACT
- **Category:** Text
- **Syntax:** EXACT(text1, text2)
- **Arguments:** text1, text2 — required.
- **Returns:** Logical
- **Semantics:** Case-sensitive equality test. Formatting is ignored.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** EXACT
- **Example:** =EXACT("Word","word") → FALSE
- **Tier:** MVP

### FIND, FINDB
- **Category:** Text
- **Syntax:** FIND(find_text, within_text, [start_num]); FINDB(find_text, within_text, [start_num])
- **Arguments:** find_text — required; within_text — required; start_num — position to start, optional, default 1.
- **Returns:** Number (position counted from the start of within_text)
- **Semantics:** Case-sensitive search with no wildcards. FINDB counts in bytes (see the file header). "" as find_text matches at start_num [UNVERIFIED].
- **Errors:** `#VALUE!` when not found, when start_num ≤ 0, or when start_num is greater than the length of within_text.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** FIND; FINDB
- **Example:** =FIND("o","Hello World",6) → 8
- **Tier:** MVP

### FIXED
- **Category:** Text
- **Syntax:** FIXED(number, [decimals], [no_commas])
- **Arguments:** number — required; decimals — optional, default 2, up to 127, negative rounds to the left; no_commas — logical, optional, default FALSE.
- **Returns:** Text
- **Semantics:** Rounds and formats the number with a decimal separator and, unless no_commas is TRUE, thousands separators.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** FIXED
- **Example:** =FIXED(1234567.891,1,FALSE) → "1,234,567.9"
- **Tier:** V1

### LEFT, LEFTB
- **Category:** Text
- **Syntax:** LEFT(text, [num_chars]); LEFTB(text, [num_bytes])
- **Arguments:** text — required; num_chars — ≥ 0, optional, default 1.
- **Returns:** Text
- **Semantics:** The first num_chars characters (or bytes for LEFTB). If num_chars is longer than the text, the whole text is returned.
- **Errors:** `#VALUE!` when num_chars < 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** LEFT; LEFTB
- **Example:** =LEFT("Spreadsheet",6) → "Spread"
- **Tier:** MVP

### LEN, LENB
- **Category:** Text
- **Syntax:** LEN(text); LENB(text)
- **Arguments:** text — required.
- **Returns:** Number
- **Semantics:** Number of characters, spaces included (bytes for LENB in DBCS locales).
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** LEN; LENB
- **Example:** =LEN(" Grid ") → 6
- **Tier:** MVP

### LOWER
- **Category:** Text
- **Syntax:** LOWER(text)
- **Arguments:** text — required.
- **Returns:** Text
- **Semantics:** Converts letters to lowercase and leaves other characters unchanged.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** LOWER
- **Example:** =LOWER("Deck 2") → "deck 2"
- **Tier:** MVP

### MID, MIDB
- **Category:** Text
- **Syntax:** MID(text, start_num, num_chars); MIDB(text, start_num, num_bytes)
- **Arguments:** text — required; start_num ≥ 1, required; num_chars ≥ 0, required.
- **Returns:** Text
- **Semantics:** Returns num_chars characters starting at start_num. A start beyond the end gives "". A count past the end is cut at the end.
- **Errors:** `#VALUE!` when start_num < 1 or num_chars < 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** MID; MIDB
- **Example:** =MID("2026-11-16",6,2) → "11"
- **Tier:** MVP

### NUMBERVALUE
- **Category:** Text
- **Syntax:** NUMBERVALUE(text, [decimal_separator], [group_separator])
- **Arguments:** text — required; decimal_separator and group_separator — optional, the active locale's by default; only the first character of each is used.
- **Returns:** Number
- **Semantics:** Converts text to a number regardless of the locale. Spaces anywhere are ignored. A trailing % (possibly repeated) divides by 100 each time. "" gives 0.
- **Errors:** `#VALUE!` for a repeated decimal separator, a group separator after the decimal separator, or invalid text.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** NUMBERVALUE
- **Example:** =NUMBERVALUE("1.234,5",",",".") → 1234.5
- **Tier:** V1

### PHONETIC
- **Category:** Text
- **Syntax:** PHONETIC(reference)
- **Arguments:** reference — a cell or range holding furigana information, required.
- **Returns:** Text
- **Semantics:** Extracts the phonetic (furigana) reading stored with Japanese text. For a range, the top-left cell is used. It needs an East Asian regional setting.
- **Errors:** `#N/A` for a range of non-adjacent cells.
- **Array/spill:** Reference only.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** none
- **Example:** For a cell holding Japanese text with a stored reading, =PHONETIC(A1) → the katakana reading [UNVERIFIED; needs furigana data]
- **Tier:** V2

### PROPER
- **Category:** Text
- **Syntax:** PROPER(text)
- **Arguments:** text — required.
- **Returns:** Text
- **Semantics:** Capitalizes every letter that follows a non-letter (or starts the text) and lowercases all other letters.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** PROPER
- **Example:** =PROPER("o'neil-smith report") → "O'Neil-Smith Report"
- **Tier:** MVP

### REGEXEXTRACT
- **Category:** Text
- **Syntax:** REGEXEXTRACT(text, pattern, [return_mode], [case_sensitivity])
- **Arguments:**
  - text — required; pattern — regular expression, required.
  - return_mode — optional: 0 = first match (default), 1 = all matches as an array, 2 = capture groups of the first match.
  - case_sensitivity — optional: 0 = case-sensitive (default), 1 = case-insensitive.
- **Returns:** Text or array
- **Semantics:** Extracts the text that matches a regular expression.
- **Errors:** `#N/A` when there is no match [UNVERIFIED]; `#VALUE!` for an invalid pattern [UNVERIFIED].
- **Array/spill:** Modes 1 and 2 spill.
- **Volatile:** N
- **Introduced:** Microsoft 365
- **OpenFormula:** none
- **Example:** =REGEXEXTRACT("Order 4521 shipped","[0-9]+") → "4521" (hand-derived)
- **Tier:** V2

### REGEXREPLACE
- **Category:** Text
- **Syntax:** REGEXREPLACE(text, pattern, replacement, [occurrence], [case_sensitivity])
- **Arguments:** text, pattern, replacement — required; occurrence — optional, 0 = all (default), n = the n-th match, negative counts from the end; case_sensitivity — as for REGEXEXTRACT.
- **Returns:** Text
- **Semantics:** Replaces matches of the pattern. Group references in replacement follow the regex flavor [UNVERIFIED flavor details].
- **Errors:** `#VALUE!` for an invalid pattern [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Microsoft 365
- **OpenFormula:** none
- **Example:** =REGEXREPLACE("a1b22c333","[0-9]+","#") → "a#b#c#" (hand-derived)
- **Tier:** V2

### REGEXTEST
- **Category:** Text
- **Syntax:** REGEXTEST(text, pattern, [case_sensitivity])
- **Arguments:** text, pattern — required; case_sensitivity — optional, 0 = case-sensitive (default), 1 = insensitive.
- **Returns:** Logical
- **Semantics:** TRUE if any part of the text matches the pattern.
- **Errors:** `#VALUE!` for an invalid pattern [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Microsoft 365
- **OpenFormula:** none
- **Example:** =REGEXTEST("INV-2026-001","^INV-\d{4}") → TRUE (hand-derived)
- **Tier:** V2

### REPLACE, REPLACEB
- **Category:** Text
- **Syntax:** REPLACE(old_text, start_num, num_chars, new_text); REPLACEB(old_text, start_num, num_bytes, new_text)
- **Arguments:** All required; start_num ≥ 1; num_chars ≥ 0.
- **Returns:** Text
- **Semantics:** Replaces num_chars characters starting at start_num with new_text. num_chars = 0 inserts the text.
- **Errors:** `#VALUE!` for start_num < 1 or num_chars < 0 [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** REPLACE; REPLACEB
- **Example:** =REPLACE("ABCDEF",2,3,"xy") → "AxyEF"
- **Tier:** MVP

### REPT
- **Category:** Text
- **Syntax:** REPT(text, number_times)
- **Arguments:** text — required; number_times ≥ 0, truncated, required.
- **Returns:** Text
- **Semantics:** Repeats the text. 0 gives "".
- **Errors:** `#VALUE!` above 32,767 characters or for a negative count.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** REPT
- **Example:** =REPT("ab",3) → "ababab"
- **Tier:** MVP

### RIGHT, RIGHTB
- **Category:** Text
- **Syntax:** RIGHT(text, [num_chars]); RIGHTB(text, [num_bytes])
- **Arguments:** text — required; num_chars ≥ 0, optional, default 1.
- **Returns:** Text
- **Semantics:** The last num_chars characters (or bytes for RIGHTB). If num_chars is longer than the text, the whole text is returned.
- **Errors:** `#VALUE!` when num_chars < 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** RIGHT; RIGHTB
- **Example:** =RIGHT("report.xlsx",4) → "xlsx"
- **Tier:** MVP

### SEARCH, SEARCHB
- **Category:** Text
- **Syntax:** SEARCH(find_text, within_text, [start_num]); SEARCHB(find_text, within_text, [start_num])
- **Arguments:** find_text — may contain `?`, `*` and `~`, required; within_text — required; start_num — optional, default 1.
- **Returns:** Number (position from the start of within_text)
- **Semantics:** Case-insensitive search that supports wildcards.
- **Errors:** `#VALUE!` when not found, when start_num ≤ 0, or when start_num is greater than the length.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SEARCH; SEARCHB
- **Example:** =SEARCH("w?r","Hello World") → 7
- **Tier:** MVP

### SUBSTITUTE
- **Category:** Text
- **Syntax:** SUBSTITUTE(text, old_text, new_text, [instance_num])
- **Arguments:** text, old_text, new_text — required; instance_num ≥ 1, optional (when omitted, every occurrence is replaced).
- **Returns:** Text
- **Semantics:** Case-sensitive replacement of occurrences of old_text.
- **Errors:** `#VALUE!` for instance_num < 1 [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SUBSTITUTE
- **Example:** =SUBSTITUTE("a-b-c-d","-","+",2) → "a-b+c-d"
- **Tier:** MVP

### T
- **Category:** Text
- **Syntax:** T(value)
- **Arguments:** value — required.
- **Returns:** Text
- **Semantics:** Returns value if it is text, otherwise "". Kept for compatibility.
- **Errors:** Errors propagate [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** T
- **Example:** =T(42) → ""
- **Tier:** V2

### TEXT
- **Category:** Text
- **Syntax:** TEXT(value, format_text)
- **Arguments:** value — number (or text that looks like a number), required; format_text — a number-format code (GRD-NUM entries), required.
- **Returns:** Text
- **Semantics:** Formats the value with the format code, exactly as a cell would display it. Date and time codes, sections and literals are supported. Format codes are locale-sensitive in the reference, so the same code can behave differently across locales (see OQ list).
- **Errors:** `#VALUE!` for an invalid format code [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** TEXT
- **Example:** =TEXT(0.256,"0.0%") → "25.6%"; =TEXT(1234.5,"#,##0.00") → "1,234.50"
- **Tier:** MVP

### TEXTAFTER
- **Category:** Text
- **Syntax:** TEXTAFTER(text, delimiter, [instance_num], [match_mode], [match_end], [if_not_found])
- **Arguments:**
  - text — required, no wildcards; delimiter — required.
  - instance_num — optional, default 1; negative counts from the end.
  - match_mode — optional: 0 = case-sensitive (default), 1 = insensitive.
  - match_end — optional: 1 treats the end of the text as a delimiter.
  - if_not_found — optional, default `#N/A`.
- **Returns:** Text
- **Semantics:** Text after the chosen occurrence of the delimiter.
- **Errors:** `#N/A` when not found (unless if_not_found is given); `#VALUE!` for instance_num = 0 or larger than the length of text.
- **Array/spill:** Lifts; an array of delimiters is accepted.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =TEXTAFTER("name@example.org","@") → "example.org"
- **Tier:** V1

### TEXTBEFORE
- **Category:** Text
- **Syntax:** TEXTBEFORE(text, delimiter, [instance_num], [match_mode], [match_end], [if_not_found])
- **Arguments:** As for TEXTAFTER.
- **Returns:** Text
- **Semantics:** Text before the chosen occurrence of the delimiter. An empty text gives "".
- **Errors:** As for TEXTAFTER.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =TEXTBEFORE("a/b/c","/",-1) → "a/b"
- **Tier:** V1

### TEXTJOIN
- **Category:** Text
- **Syntax:** TEXTJOIN(delimiter, ignore_empty, text1, [text2], …)
- **Arguments:** delimiter — text or number (an array of delimiters is used cyclically), required; ignore_empty — logical, required; text1…text252 — text, ranges or arrays.
- **Returns:** Text
- **Semantics:** Joins the items with the delimiter, skipping empty values when ignore_empty is TRUE.
- **Errors:** `#VALUE!` above 32,767 characters.
- **Array/spill:** Aggregates into one text.
- **Volatile:** N
- **Introduced:** Excel 2019
- **OpenFormula:** none
- **Example:** =TEXTJOIN(", ",TRUE,"red","","blue") → "red, blue"
- **Tier:** MVP

### TEXTSPLIT
- **Category:** Text
- **Syntax:** TEXTSPLIT(text, col_delimiter, [row_delimiter], [ignore_empty], [match_mode], [pad_with])
- **Arguments:**
  - text — required; col_delimiter — text or array of texts, required; row_delimiter — optional.
  - ignore_empty — optional, default FALSE (consecutive delimiters create empty cells).
  - match_mode — optional, 1 = case-insensitive.
  - pad_with — optional, default `#N/A`, fills ragged rows.
- **Returns:** Array
- **Semantics:** Splits text into columns at col_delimiter and into rows at row_delimiter. The inverse of TEXTJOIN.
- **Errors:** `#VALUE!` for an empty delimiter [UNVERIFIED].
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =TEXTSPLIT("a,b;c,d",",",";") → {"a","b";"c","d"}
- **Tier:** V1

### TRANSLATE
- **Category:** Text
- **Syntax:** TRANSLATE(text, [source_language], [target_language])
- **Arguments:** text — required; source_language — optional, auto-detected; target_language — optional, the system language.
- **Returns:** Text
- **Semantics:** Translates text using Microsoft Translation Services online.
- **Errors:** Service-dependent.
- **Array/spill:** Lifts.
- **Volatile:** N [UNVERIFIED]
- **Introduced:** Microsoft 365
- **OpenFormula:** none
- **Example:** =TRANSLATE("Hello","en","it") → "Ciao" (service result; not reproducible offline)
- **Tier:** OUT (service-backed online function; violates the offline constraint)

### TRIM
- **Category:** Text
- **Syntax:** TRIM(text)
- **Arguments:** text — required.
- **Returns:** Text
- **Semantics:** Removes leading and trailing spaces and collapses runs of spaces to one. Only the ASCII space (32) is affected, not the non-breaking space (160).
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** TRIM
- **Example:** =TRIM("  two   words ") → "two words"
- **Tier:** MVP

### UNICHAR
- **Category:** Text
- **Syntax:** UNICHAR(number)
- **Arguments:** number — Unicode code point, required.
- **Returns:** Text
- **Semantics:** The character for the code point. Code points above U+FFFF return two UTF-16 units.
- **Errors:** `#VALUE!` for 0 or out of range; `#N/A` for lone surrogates or invalid values.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** UNICHAR
- **Example:** =UNICHAR(8364) → "€"
- **Tier:** V1

### UNICODE
- **Category:** Text
- **Syntax:** UNICODE(text)
- **Arguments:** text — non-empty, required.
- **Returns:** Number
- **Semantics:** Code point of the first character.
- **Errors:** `#VALUE!` for partial surrogates or invalid input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** UNICODE
- **Example:** =UNICODE("€") → 8364
- **Tier:** V1

### UPPER
- **Category:** Text
- **Syntax:** UPPER(text)
- **Arguments:** text — required.
- **Returns:** Text
- **Semantics:** Converts letters to uppercase.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** UPPER
- **Example:** =UPPER("grid") → "GRID"
- **Tier:** MVP

### VALUE
- **Category:** Text
- **Syntax:** VALUE(text)
- **Arguments:** text — required.
- **Returns:** Number
- **Semantics:** Converts text in any number, date or time format that the locale recognizes into a number. Rarely needed, because coercion is automatic (GRD-FX-008).
- **Errors:** `#VALUE!` for unrecognized text.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** VALUE
- **Example:** =VALUE("1e3") → 1000
- **Tier:** MVP

### VALUETOTEXT
- **Category:** Text
- **Syntax:** VALUETOTEXT(value, [format])
- **Arguments:** value — required; format — optional: 0 = concise (default), 1 = strict (text is quoted).
- **Returns:** Text
- **Semantics:** Converts any value to text. In strict format, text values are wrapped in quotes so the result can be pasted back into a formula.
- **Errors:** `#VALUE!` for a format other than 0 or 1.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2021
- **OpenFormula:** none
- **Example:** =VALUETOTEXT("hi",1) → "\"hi\"", that is, hi wrapped in quote characters (hand-derived)
- **Tier:** V2

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://help.libreoffice.org/latest/en-US/text/scalc/01/func_lenb.html
- https://support.microsoft.com/en-us/excel/how-to-correct-a-value-error-in-find-findb-and-search-searchb-functions
- https://support.microsoft.com/en-us/excel/functions/asc-function
- https://support.microsoft.com/en-us/excel/functions/arraytotext-function
- https://support.microsoft.com/en-us/excel/functions/bahttext-function
- https://support.microsoft.com/en-us/excel/functions/char-function
- https://support.microsoft.com/en-us/excel/functions/clean-function
- https://support.microsoft.com/en-us/excel/functions/code-function
- https://support.microsoft.com/en-us/excel/functions/concat-function
- https://support.microsoft.com/en-us/excel/functions/concatenate-function
- https://support.microsoft.com/en-us/excel/functions/dbcs-function
- https://support.microsoft.com/en-us/excel/functions/detectlanguage-function
- https://support.microsoft.com/en-us/excel/functions/dollar-function
- https://support.microsoft.com/en-us/excel/functions/exact-function
- https://support.microsoft.com/en-us/excel/functions/fixed-function
- https://support.microsoft.com/en-us/excel/functions/left-function
- https://support.microsoft.com/en-us/excel/functions/len-function
- https://support.microsoft.com/en-us/excel/functions/lower-function
- https://support.microsoft.com/en-us/excel/functions/mid-function
- https://support.microsoft.com/en-us/excel/functions/numbervalue-function
- https://support.microsoft.com/en-us/excel/functions/phonetic-function
- https://support.microsoft.com/en-us/excel/functions/proper-function
- https://support.microsoft.com/en-us/excel/functions/regexextract-function
- https://support.microsoft.com/en-us/excel/functions/regexreplace-function
- https://support.microsoft.com/en-us/excel/functions/regextest-function
- https://support.microsoft.com/en-us/excel/functions/replace-function
- https://support.microsoft.com/en-us/excel/functions/rept-function
- https://support.microsoft.com/en-us/excel/functions/right-function
- https://support.microsoft.com/en-us/excel/functions/search-function
- https://support.microsoft.com/en-us/excel/functions/substitute-function
- https://support.microsoft.com/en-us/excel/functions/t-function
- https://support.microsoft.com/en-us/excel/functions/text-function
- https://support.microsoft.com/en-us/excel/functions/textafter-function
- https://support.microsoft.com/en-us/excel/functions/textbefore-function
- https://support.microsoft.com/en-us/excel/functions/textjoin-function
- https://support.microsoft.com/en-us/excel/functions/textsplit-function
- https://support.microsoft.com/en-us/excel/functions/translate-function
- https://support.microsoft.com/en-us/excel/functions/trim-function
- https://support.microsoft.com/en-us/excel/functions/unichar-function
- https://support.microsoft.com/en-us/excel/functions/unicode-function
- https://support.microsoft.com/en-us/excel/functions/upper-function
- https://support.microsoft.com/en-us/excel/functions/value-function
- https://support.microsoft.com/en-us/excel/functions/valuetotext-function
