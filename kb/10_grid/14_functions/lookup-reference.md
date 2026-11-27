---
id: FN-LOOKUP
title: Lookup and reference functions
app: grid
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/10_grid/13_formula-engine.md, kb/10_grid/14_functions/dynamic-array-and-lambda.md, kb/10_grid/15_data-tools.md]
sources_count: 43
function_count: 40
category_total: 40
---

# Lookup and reference functions

**Official list:** "Lookup and reference functions" section of https://support.microsoft.com/en-us/excel/excel-functions-by-category (40 entries, retrieved 2026-11-16). Field conventions are in the header of `math-trig-1.md`.

**Shared lookup rules:**
- Text matching is case-insensitive unless an entry says otherwise.
- Approximate (sorted) modes assume ascending order, with types ordered as numbers < text < FALSE < TRUE. Unsorted data gives unpredictable results; this is not an error.
- Wildcard modes use `?`, `*` and `~`.
- "Reference-returning" functions (INDEX, OFFSET, INDIRECT, CHOOSE with ranges, XLOOKUP) can be used where a range is expected (for example `SUM(INDEX(...):INDEX(...))`). Implicit intersection applies when they are used in legacy formulas (GRD-FX-029).

**Example verification:** examples were recomputed with LibreOffice unless marked as hand-derived. LibreOffice prints sheet-qualified addresses in its own syntax, so the Excel form is given.

### ADDRESS
- **Category:** Lookup and reference
- **Syntax:** ADDRESS(row_num, column_num, [abs_num], [a1], [sheet_text])
- **Arguments:**
  - row_num, column_num — positive integers, required.
  - abs_num — optional: 1 or omitted = absolute; 2 = absolute row, relative column; 3 = relative row, absolute column; 4 = relative.
  - a1 — logical, optional: TRUE or omitted = A1 style; FALSE = R1C1 style.
  - sheet_text — sheet name to prefix, optional.
- **Returns:** Text
- **Semantics:** Builds a reference as text. In R1C1 relative mode the numbers become bracketed offsets. Sheet names that need quoting are quoted.
- **Errors:** `#VALUE!` for row or column numbers outside the sheet, or an abs_num outside 1–4 [UNVERIFIED which error].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ADDRESS
- **Example:** =ADDRESS(3,28,2) → "AB$3"; =ADDRESS(2,3,4,FALSE) → "R[2]C[3]"; =ADDRESS(1,1,1,TRUE,"Q1 Data") → "'Q1 Data'!$A$1" (last one hand-derived in Excel syntax)
- **Tier:** V1

### AREAS
- **Category:** Lookup and reference
- **Syntax:** AREAS(reference)
- **Arguments:** reference — a reference, possibly a union written in extra parentheses: (A1:B2,D4), required.
- **Returns:** Number
- **Semantics:** Number of contiguous areas in the reference.
- **Errors:** `#VALUE!` for a non-reference argument [UNVERIFIED].
- **Array/spill:** Reference only.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** AREAS
- **Example:** =AREAS((A1:B2,D4,F6:G7)) → 3
- **Tier:** V2

### CHOOSE
- **Category:** Lookup and reference
- **Syntax:** CHOOSE(index_num, value1, [value2], …)
- **Arguments:** index_num — 1–254, truncated, required; value1…value254 — values or references.
- **Returns:** The selected argument (a value or a reference)
- **Semantics:** Returns the index_num-th value. If a range is chosen it stays a reference, so `SUM(CHOOSE(2,A1:A10,B1:B10))` adds B1:B10. An array index_num makes CHOOSE evaluate all of its choices.
- **Errors:** `#VALUE!` when index_num < 1 or greater than the number of values.
- **Array/spill:** index_num lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** CHOOSE
- **Example:** =CHOOSE(3,"red","green","blue") → "blue"
- **Tier:** MVP

### CHOOSECOLS
- **Category:** Lookup and reference
- **Syntax:** CHOOSECOLS(array, col_num1, [col_num2], …)
- **Arguments:** array — required; col_num — 1-based indexes; negative values count from the right.
- **Returns:** Array
- **Semantics:** Returns the listed columns in the order given. Repeats are allowed.
- **Errors:** `#VALUE!` when any |col_num| is 0 or greater than the column count.
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =CHOOSECOLS({1,2,3;4,5,6},-1,1) → {3,1;6,4}
- **Tier:** V1

### CHOOSEROWS
- **Category:** Lookup and reference
- **Syntax:** CHOOSEROWS(array, row_num1, [row_num2], …)
- **Arguments:** As for CHOOSECOLS, applied to rows.
- **Returns:** Array
- **Semantics:** Returns the listed rows.
- **Errors:** `#VALUE!` when any |row_num| is 0 or greater than the row count.
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =CHOOSEROWS({1,2;3,4;5,6},3) → {5,6}
- **Tier:** V1

### COLUMN
- **Category:** Lookup and reference
- **Syntax:** COLUMN([reference])
- **Arguments:** reference — optional, default the formula's own cell; a single area.
- **Returns:** Number, or a horizontal array for a multi-column range
- **Semantics:** Column number(s) of the reference.
- **Errors:** A multi-area reference is rejected [UNVERIFIED error].
- **Array/spill:** For a multi-column range the column numbers spill as a row.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** COLUMN
- **Example:** =COLUMN(D10) → 4
- **Tier:** MVP

### COLUMNS
- **Category:** Lookup and reference
- **Syntax:** COLUMNS(array)
- **Arguments:** array — array or reference, required.
- **Returns:** Number
- **Semantics:** Number of columns.
- **Errors:** General rules only.
- **Array/spill:** Consumes the array.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** COLUMNS
- **Example:** =COLUMNS({1,2,3;4,5,6}) → 3
- **Tier:** MVP

### DROP
- **Category:** Lookup and reference
- **Syntax:** DROP(array, rows, [columns])
- **Arguments:** array — required; rows — required, negative drops from the end; columns — optional, negative drops from the end.
- **Returns:** Array
- **Semantics:** Removes leading or trailing rows and columns.
- **Errors:** `#CALC!` when the result would be empty; `#NUM!` when the array is too large.
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =DROP({1,2,3;4,5,6},1,1) → {5,6}
- **Tier:** V1

### EXPAND
- **Category:** Lookup and reference
- **Syntax:** EXPAND(array, rows, [columns], [pad_with])
- **Arguments:** array — required; rows, columns — target size, each defaulting to the current size; pad_with — optional, default `#N/A`.
- **Returns:** Array
- **Semantics:** Pads the array to the requested size.
- **Errors:** `#VALUE!` when the target is smaller than the array; `#NUM!` when it is too large.
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =EXPAND({1,2},2,3,0) → {1,2,0;0,0,0}
- **Tier:** V1

### FILTER
- **Category:** Lookup and reference
- **Syntax:** FILTER(array, include, [if_empty])
- **Arguments:** array — required; include — logical array matching the height (or width) of array, required; if_empty — value returned when nothing matches, optional.
- **Returns:** Array
- **Semantics:** Keeps the rows (or columns) where include is TRUE. Conditions can be combined with `*` (AND) and `+` (OR).
- **Errors:** `#CALC!` when the result is empty and there is no if_empty; `#VALUE!` when include does not match in size [UNVERIFIED].
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2021 (stored as `_xlfn._xlws.FILTER`)
- **OpenFormula:** none
- **Example:** =FILTER({10,25,40,5},{10,25,40,5}>20,"none") → {25,40}
- **Tier:** MVP

### FORMULATEXT
- **Category:** Lookup and reference
- **Syntax:** FORMULATEXT(reference)
- **Arguments:** reference — a cell; for a range, its top-left cell is used.
- **Returns:** Text
- **Semantics:** The formula of the referenced cell, as the formula bar shows it.
- **Errors:** `#N/A` when the cell has no formula, the formula is longer than 8,192 characters, display is blocked by protection, or the workbook is closed; `#VALUE!` for invalid input.
- **Array/spill:** Lifts over references [UNVERIFIED].
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** none (closest: FORMULA)
- **Example:** If A1 holds =1+2, =FORMULATEXT(A1) → "=1+2" (hand-derived)
- **Tier:** V1

### GETPIVOTDATA
- **Category:** Lookup and reference
- **Syntax:** GETPIVOTDATA(data_field, pivot_table, [field1, item1], …)
- **Arguments:** data_field — quoted name of a value field, required; pivot_table — any cell in the pivot table, required; field/item pairs — 1 to 126, optional.
- **Returns:** Number
- **Semantics:** Retrieves a visible value from a pivot table by field names rather than cell position. Grid creates it automatically when the user clicks a pivot cell while writing a formula (GRD-PVT entries).
- **Errors:** `#REF!` when the item or field is not visible or not found.
- **Array/spill:** No.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** GETPIVOTDATA
- **Example:** =GETPIVOTDATA("Sales",A3,"Month","Mar") → total Sales for March in the pivot at A3 (data-dependent)
- **Tier:** V2

### GROUPBY
- **Category:** Lookup and reference
- **Syntax:** GROUPBY(row_fields, values, function, [field_headers], [total_depth], [sort_order], [filter_array], [field_relationship])
- **Arguments:**
  - row_fields — column-oriented grouping keys; several columns make nested levels. Required.
  - values — data to aggregate. Required.
  - function — an aggregation LAMBDA or function name such as SUM, AVERAGE, COUNT or PERCENTOF; a vector gives several aggregations. Required.
  - field_headers — optional: omitted = automatic; 0 = no; 1 = yes, not shown; 2 = no, but generate; 3 = yes, shown.
  - total_depth — optional: 0 = none; 1 = grand total; 2 = grand total and subtotals; negative values place totals at the top.
  - sort_order — optional: column index; negative = descending.
  - filter_array — optional: a Boolean column choosing the rows.
  - field_relationship — optional: 0 = hierarchy (default), 1 = table.
- **Returns:** Array (a summary table)
- **Semantics:** Builds a grouped, aggregated, optionally sorted and filtered summary by formula, similar to a one-axis pivot.
- **Errors:** `#VALUE!` for mismatched sizes [UNVERIFIED].
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Microsoft 365
- **OpenFormula:** none
- **Example:** With A2:A5 = N, S, N, S and B2:B5 = 1, 2, 3, 4: =GROUPBY(A2:A5,B2:B5,SUM,0,0) → {"N",4;"S",6} (hand-derived)
- **Tier:** V2

### HLOOKUP
- **Category:** Lookup and reference
- **Syntax:** HLOOKUP(lookup_value, table_array, row_index_num, [range_lookup])
- **Arguments:** lookup_value — required; table_array — required; row_index_num — 1-based row to return, required; range_lookup — optional, TRUE or omitted = approximate (first row sorted ascending), FALSE = exact.
- **Returns:** Value
- **Semantics:** Searches the first row of the table and returns the value from row_index_num in the matching column. Exact mode supports wildcards with text.
- **Errors:** `#N/A` when not found, or when the value is below the smallest in approximate mode; `#VALUE!` when row_index_num < 1; `#REF!` when row_index_num points past the last row of table_array.
- **Array/spill:** lookup_value lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** HLOOKUP
- **Example:** =HLOOKUP("Q2",{"Q1","Q2","Q3";100,200,300},2,FALSE) → 200
- **Tier:** MVP

### HSTACK
- **Category:** Lookup and reference
- **Syntax:** HSTACK(array1, [array2], …)
- **Arguments:** array1… — arrays or ranges.
- **Returns:** Array
- **Semantics:** Joins arrays side by side. The height is the largest height; shorter arrays are padded with `#N/A`.
- **Errors:** `#N/A` in padded positions.
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =HSTACK({1;2},{"a";"b"}) → {1,"a";2,"b"}
- **Tier:** V1

### HYPERLINK
- **Category:** Lookup and reference
- **Syntax:** HYPERLINK(link_location, [friendly_name])
- **Arguments:** link_location — a path, a place in this workbook ("#Sheet2!A1"), or a URL, required; friendly_name — displayed text or number, optional (link_location is shown by default).
- **Returns:** friendly_name (or link_location), shown as a link
- **Semantics:** Makes the cell a clickable link. In the product, workbook-internal links and local files open directly. URLs are handed to the operating system only after an explicit user click; the product makes no network call itself (`kb/01_scope-glossary.md` §1).
- **Errors:** An invalid target shows an error only when clicked.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** HYPERLINK
- **Example:** =HYPERLINK("#Sheet2!A1","Go to totals") → shows "Go to totals"; clicking selects Sheet2!A1
- **Tier:** V1

### IMAGE
- **Category:** Lookup and reference
- **Syntax:** IMAGE(source, [alt_text], [sizing], [height], [width])
- **Arguments:** source — an https URL of a BMP, JPG, GIF, TIFF, PNG, ICO or WEBP image, required; alt_text — optional; sizing — 0 fit (default), 1 fill, 2 original size, 3 custom; height, width — pixels for sizing 3.
- **Returns:** An image value displayed in the cell
- **Semantics:** Downloads and displays an image inside a cell.
- **Errors:** `#VALUE!` or `#CONNECT!` for an unreachable source [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N [UNVERIFIED]
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =IMAGE("https://example.org/logo.png","Logo") → the image in the cell (network required)
- **Tier:** OUT (its source is always a URL, so it needs network access; the product keeps the formula and any cached picture on file round-trip)

### INDEX
- **Category:** Lookup and reference
- **Syntax:** Array form INDEX(array, row_num, [column_num]); reference form INDEX(reference, row_num, [column_num], [area_num])
- **Arguments:** array or reference — required; row_num, column_num — 1-based; 0 selects the whole column or row; area_num — which area of a multi-area reference, optional, default 1.
- **Returns:** A value or a reference
- **Semantics:** Element (or cell reference) at the intersection. A zero row or column returns the whole column or row. The reference form can be used as a range endpoint (`A1:INDEX(A:A,10)`).
- **Errors:** `#REF!` for indexes outside the array or an invalid area_num; `#VALUE!` for negative indexes [UNVERIFIED].
- **Array/spill:** Array arguments for row_num or column_num lift. A whole row or column result spills.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** INDEX
- **Example:** =INDEX({1,2,3;4,5,6},2,3) → 6
- **Tier:** MVP

### INDIRECT
- **Category:** Lookup and reference
- **Syntax:** INDIRECT(ref_text, [a1])
- **Arguments:** ref_text — text of an A1 or R1C1 reference or a defined name, required; a1 — logical, optional: TRUE or omitted = A1, FALSE = R1C1.
- **Returns:** A reference
- **Semantics:** Converts text into a live reference, evaluated at calculation time.
- **Errors:** `#REF!` for invalid text, a closed external workbook, or a reference outside the sheet limits.
- **Array/spill:** Lifts over ref_text. A range result spills when not intersected.
- **Volatile:** Y
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** INDIRECT
- **Example:** If A1 holds 5, =INDIRECT("R1C1",FALSE) → 5
- **Tier:** V1

### LOOKUP
- **Category:** Lookup and reference
- **Syntax:** Vector form LOOKUP(lookup_value, lookup_vector, [result_vector]); array form LOOKUP(lookup_value, array)
- **Arguments:** lookup_vector — one row or column sorted ascending, required; result_vector — same size, optional.
- **Returns:** Value
- **Semantics:** Approximate lookup only: finds the largest value ≤ lookup_value and returns the value in the same position of result_vector. In the array form, it searches the first row or column depending on the shape and returns from the last.
- **Errors:** `#N/A` when lookup_value is smaller than every value.
- **Array/spill:** lookup_value lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** LOOKUP
- **Example:** =LOOKUP(4.5,{1,3,5,7},{"a","b","c","d"}) → "b"
- **Tier:** MVP

### MATCH
- **Category:** Lookup and reference
- **Syntax:** MATCH(lookup_value, lookup_array, [match_type])
- **Arguments:** lookup_value — required; lookup_array — one row or column, required; match_type — optional: 1 or omitted = largest ≤ (ascending data); 0 = exact (wildcards allowed with text); -1 = smallest ≥ (descending data).
- **Returns:** Number (relative position)
- **Semantics:** Position of the match within lookup_array.
- **Errors:** `#N/A` when there is no match.
- **Array/spill:** lookup_value lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** MATCH
- **Example:** =MATCH(5,{1,3,5,7},0) → 3
- **Tier:** MVP

### OFFSET
- **Category:** Lookup and reference
- **Syntax:** OFFSET(reference, rows, cols, [height], [width])
- **Arguments:** reference — a cell or contiguous range, required; rows, cols — offsets (may be negative), required; height, width — positive size, optional, defaulting to the size of reference.
- **Returns:** A reference
- **Semantics:** A range shifted and resized from the base reference.
- **Errors:** `#REF!` when the result lies off the sheet; `#VALUE!` for a non-contiguous reference; `#CALC!` for an array of sizes (an array of ranges, GRD-FX-027).
- **Array/spill:** A multi-cell result spills when not intersected.
- **Volatile:** Y
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** OFFSET
- **Example:** =ROWS(OFFSET(A1,2,1,3,2)) → 3; the range is B3:C5
- **Tier:** V1

### PIVOTBY
- **Category:** Lookup and reference
- **Syntax:** PIVOTBY(row_fields, col_fields, values, function, [field_headers], [row_total_depth], [row_sort_order], [col_total_depth], [col_sort_order], [filter_array], [relative_to])
- **Arguments:**
  - row_fields, col_fields, values, function — required, as in GROUPBY but with two axes.
  - The total, sort and filter arguments mirror GROUPBY, one set per axis.
  - relative_to — optional, for two-argument functions such as PERCENTOF: 0 = column totals (default), 1 = row totals, 2 = grand total, 3 = parent column total, 4 = parent row total.
- **Returns:** Array (a cross-tab)
- **Semantics:** A formula-based two-axis pivot summary.
- **Errors:** `#VALUE!` for mismatched sizes [UNVERIFIED].
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Microsoft 365
- **OpenFormula:** none
- **Example:** With region in A2:A5, year in B2:B5 and amount in C2:C5: =PIVOTBY(A2:A5,B2:B5,C2:C5,SUM) → a region × year table of sums (data-dependent)
- **Tier:** V2

### ROW
- **Category:** Lookup and reference
- **Syntax:** ROW([reference])
- **Arguments:** reference — optional, default the formula's own cell; one area only.
- **Returns:** Number, or a vertical array for a multi-row range
- **Semantics:** Row number(s) of the reference.
- **Errors:** A multi-area reference is rejected [UNVERIFIED error].
- **Array/spill:** For a multi-row range the row numbers spill as a column.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ROW
- **Example:** =ROW(B7) → 7
- **Tier:** MVP

### ROWS
- **Category:** Lookup and reference
- **Syntax:** ROWS(array)
- **Arguments:** array — array or reference, required.
- **Returns:** Number
- **Semantics:** Number of rows.
- **Errors:** General rules only.
- **Array/spill:** Consumes the array.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ROWS
- **Example:** =ROWS({1,2;3,4;5,6}) → 3
- **Tier:** MVP

### RTD
- **Category:** Lookup and reference
- **Syntax:** RTD(ProgID, server, topic1, [topic2], …)
- **Arguments:** ProgID — the name of a registered COM automation add-in, required; server — required ("" for local); topic1…topic253.
- **Returns:** Value pushed by the add-in
- **Semantics:** Receives real-time data from a COM automation server.
- **Errors:** An error value when the server is not installed.
- **Array/spill:** No.
- **Volatile:** N (updates are pushed by the server) [UNVERIFIED]
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** none
- **Example:** =RTD("vendor.progid","","PRICE","XYZ") → the value supplied by the add-in
- **Tier:** OUT (needs COM add-ins, which are excluded; the formula and cached value are preserved)

### SORT
- **Category:** Lookup and reference
- **Syntax:** SORT(array, [sort_index], [sort_order], [by_col])
- **Arguments:** array — required; sort_index — row or column to sort by, optional, default 1; sort_order — 1 ascending (default) or -1 descending; by_col — logical, optional, default FALSE (rows are sorted).
- **Returns:** Array, same shape as the input
- **Semantics:** Returns a sorted copy. Array arguments for sort_index and sort_order give multi-key sorts [UNVERIFIED].
- **Errors:** `#VALUE!` for a sort_index out of range [UNVERIFIED].
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2021 (stored as `_xlfn._xlws.SORT`)
- **OpenFormula:** none
- **Example:** =SORT({3;1;2},1,-1) → {3;2;1}
- **Tier:** MVP

### SORTBY
- **Category:** Lookup and reference
- **Syntax:** SORTBY(array, by_array1, [sort_order1], [by_array2, sort_order2], …)
- **Arguments:** array — required; by_array — keys of matching height (or width), required; sort_order — 1 or -1, optional.
- **Returns:** Array
- **Semantics:** Sorts the array by one or more key arrays, which do not need to be part of the array.
- **Errors:** `#VALUE!` when the key sizes do not match.
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2021
- **OpenFormula:** none
- **Example:** =SORTBY({"Ann";"Bob";"Cy"},{42;35;28}) → {"Cy";"Bob";"Ann"}
- **Tier:** MVP

### TAKE
- **Category:** Lookup and reference
- **Syntax:** TAKE(array, rows, [columns])
- **Arguments:** array — required; rows — required, negative takes from the end; columns — optional.
- **Returns:** Array
- **Semantics:** Keeps the first or last rows and columns.
- **Errors:** `#CALC!` when rows or columns is 0; `#NUM!` when the array is too large.
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =TAKE({1,2,3;4,5,6},-1,2) → {4,5}
- **Tier:** V1

### TOCOL
- **Category:** Lookup and reference
- **Syntax:** TOCOL(array, [ignore], [scan_by_column])
- **Arguments:** array — required; ignore — 0 keep all (default), 1 skip blanks, 2 skip errors, 3 skip both; scan_by_column — logical, default FALSE (row by row).
- **Returns:** Column array
- **Semantics:** Flattens the array into one column.
- **Errors:** `#VALUE!` for non-integer values in an array constant (as stated in the reference); `#NUM!` when too large.
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =TOCOL({1,2;3,4}) → {1;2;3;4}
- **Tier:** V1

### TOROW
- **Category:** Lookup and reference
- **Syntax:** TOROW(array, [ignore], [scan_by_column])
- **Arguments:** As for TOCOL.
- **Returns:** Row array
- **Semantics:** Flattens the array into one row.
- **Errors:** As for TOCOL.
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =TOROW({1,2;3,4},0,TRUE) → {1,3,2,4}
- **Tier:** V1

### TRANSPOSE
- **Category:** Lookup and reference
- **Syntax:** TRANSPOSE(array)
- **Arguments:** array — range or array, required.
- **Returns:** Array (rows and columns swapped)
- **Semantics:** Swaps rows and columns. Blank source cells become 0.
- **Errors:** General rules only.
- **Array/spill:** The result spills (in legacy files it is a CSE array).
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** TRANSPOSE
- **Example:** =TRANSPOSE({1,2,3;4,5,6}) → {1,4;2,5;3,6}
- **Tier:** MVP

### TRIMRANGE
- **Category:** Lookup and reference
- **Syntax:** TRIMRANGE(range, [trim_rows], [trim_cols])
- **Arguments:** range — range or array, required; trim_rows and trim_cols — 0 none, 1 leading, 2 trailing, 3 both (default).
- **Returns:** A reference or array
- **Semantics:** Removes empty outer rows and columns. The related "trim reference" operators `.:.`, `:.` and `.:` (for example `A1:.E10`) give the same result inline, and the engine grammar must accept them.
- **Errors:** `#REF!` or `#CALC!` when everything is trimmed [UNVERIFIED].
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Microsoft 365
- **OpenFormula:** none
- **Example:** With A1:A10 holding values only in A2:A4: =ROWS(TRIMRANGE(A1:A10)) → 3 (hand-derived)
- **Tier:** V2

### UNIQUE
- **Category:** Lookup and reference
- **Syntax:** UNIQUE(array, [by_col], [exactly_once])
- **Arguments:** array — required; by_col — logical, optional, default FALSE (rows are compared); exactly_once — logical, optional, default FALSE.
- **Returns:** Array
- **Semantics:** Distinct rows (or columns) in order of first appearance. With exactly_once, only entries that appear exactly once. Comparison ignores case [UNVERIFIED].
- **Errors:** `#CALC!` for an empty result [UNVERIFIED].
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2021
- **OpenFormula:** none
- **Example:** =UNIQUE({"a";"b";"a";"c";"b"}) → {"a";"b";"c"}; with exactly_once TRUE → {"c"}
- **Tier:** MVP

### VLOOKUP
- **Category:** Lookup and reference
- **Syntax:** VLOOKUP(lookup_value, table_array, col_index_num, [range_lookup])
- **Arguments:** lookup_value — required; table_array — required; col_index_num — 1-based column, required; range_lookup — optional, TRUE or omitted = approximate (first column sorted ascending), FALSE = exact (wildcards allowed with text).
- **Returns:** Value
- **Semantics:** Searches the first column and returns the value from col_index_num in the matching row. In approximate mode it returns the largest value ≤ lookup_value.
- **Errors:** `#N/A` when not found, or when the value is below the smallest in approximate mode; `#VALUE!` when col_index_num < 1; `#REF!` when col_index_num points past the last column of table_array.
- **Array/spill:** lookup_value lifts. A whole-column lookup_value spills, and can hit `#SPILL!` at the sheet edge (GRD-FX-026).
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** VLOOKUP
- **Example:** =VLOOKUP(102,{101,"Ann";102,"Bob";103,"Cy"},2,FALSE) → "Bob"
- **Tier:** MVP

### VSTACK
- **Category:** Lookup and reference
- **Syntax:** VSTACK(array1, [array2], …)
- **Arguments:** array1… — arrays or ranges.
- **Returns:** Array
- **Semantics:** Stacks arrays vertically. The width is the largest width; narrower arrays are padded with `#N/A`. Accepts 3-D references.
- **Errors:** `#N/A` in padded positions.
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =VSTACK({1,2},{3,4}) → {1,2;3,4}
- **Tier:** V1

### WRAPCOLS
- **Category:** Lookup and reference
- **Syntax:** WRAPCOLS(vector, wrap_count, [pad_with])
- **Arguments:** vector — one row or column, required; wrap_count ≥ 1, required; pad_with — optional, default `#N/A`.
- **Returns:** Array
- **Semantics:** Fills columns of wrap_count values each, padding the last column.
- **Errors:** `#VALUE!` when vector is not one-dimensional; `#NUM!` when wrap_count < 1.
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =WRAPCOLS({1,2,3,4,5},2,0) → {1,3,5;2,4,0}
- **Tier:** V1

### WRAPROWS
- **Category:** Lookup and reference
- **Syntax:** WRAPROWS(vector, wrap_count, [pad_with])
- **Arguments:** As for WRAPCOLS.
- **Returns:** Array
- **Semantics:** Fills rows of wrap_count values each.
- **Errors:** As for WRAPCOLS.
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =WRAPROWS({1,2,3,4,5},2,0) → {1,2;3,4;5,0}
- **Tier:** V1

### XLOOKUP
- **Category:** Lookup and reference
- **Syntax:** XLOOKUP(lookup_value, lookup_array, return_array, [if_not_found], [match_mode], [search_mode])
- **Arguments:**
  - lookup_value — required (when omitted, it matches blank cells).
  - lookup_array, return_array — required.
  - if_not_found — optional.
  - match_mode — optional: 0 exact (default); -1 exact or next smaller; 1 exact or next larger; 2 wildcard.
  - search_mode — optional: 1 first to last (default); -1 last to first; 2 binary search on ascending data; -2 binary search on descending data.
- **Returns:** A value, array or reference
- **Semantics:** Finds lookup_value and returns the matching element (or row or column) of return_array. The return array can be on either side of the lookup array and can be 2-D, so a whole row can be returned. The result is a reference, so `SUM(XLOOKUP(...):XLOOKUP(...))` works.
- **Errors:** `#N/A` when not found and if_not_found is omitted; `#VALUE!` when the array sizes are incompatible.
- **Array/spill:** lookup_value lifts; a row or column result spills.
- **Volatile:** N
- **Introduced:** Excel 2021
- **OpenFormula:** none
- **Example:** =XLOOKUP("Cy",{"Ann";"Bob";"Cy"},{42;35;28},"n/a") → 28
- **Tier:** MVP

### XMATCH
- **Category:** Lookup and reference
- **Syntax:** XMATCH(lookup_value, lookup_array, [match_mode], [search_mode])
- **Arguments:** match_mode and search_mode as in XLOOKUP.
- **Returns:** Number (relative position)
- **Semantics:** MATCH with XLOOKUP's match and search modes. The default is exact.
- **Errors:** `#N/A` when not found.
- **Array/spill:** lookup_value lifts.
- **Volatile:** N
- **Introduced:** Excel 2021
- **OpenFormula:** none
- **Example:** =XMATCH(4,{1,3,5,7},1) → 3, the position of the next larger value 5 (hand-derived; LibreOffice did not resolve this name)
- **Tier:** V1

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://support.microsoft.com/en-us/excel/functions/address-function
- https://support.microsoft.com/en-us/excel/functions/areas-function
- https://support.microsoft.com/en-us/excel/functions/choose-function
- https://support.microsoft.com/en-us/excel/functions/choosecols-function
- https://support.microsoft.com/en-us/excel/functions/chooserows-function
- https://support.microsoft.com/en-us/excel/functions/column-function
- https://support.microsoft.com/en-us/excel/functions/columns-function
- https://support.microsoft.com/en-us/excel/functions/drop-function
- https://support.microsoft.com/en-us/excel/functions/expand-function
- https://support.microsoft.com/en-us/excel/functions/filter-function
- https://support.microsoft.com/en-us/excel/functions/formulatext-function
- https://support.microsoft.com/en-us/excel/functions/getpivotdata-function
- https://support.microsoft.com/en-us/excel/functions/groupby-function
- https://support.microsoft.com/en-us/excel/functions/hlookup-function
- https://support.microsoft.com/en-us/excel/functions/hstack-function
- https://support.microsoft.com/en-us/excel/functions/hyperlink-function
- https://support.microsoft.com/en-us/excel/functions/image-function
- https://support.microsoft.com/en-us/excel/functions/index-function
- https://support.microsoft.com/en-us/excel/functions/indirect-function
- https://support.microsoft.com/en-us/excel/functions/lookup-function
- https://support.microsoft.com/en-us/excel/functions/match-function
- https://support.microsoft.com/en-us/excel/functions/offset-function
- https://support.microsoft.com/en-us/excel/functions/pivotby-function
- https://support.microsoft.com/en-us/excel/functions/row-function
- https://support.microsoft.com/en-us/excel/functions/rows-function
- https://support.microsoft.com/en-us/excel/functions/rtd-function
- https://support.microsoft.com/en-us/excel/functions/sort-function
- https://support.microsoft.com/en-us/excel/functions/sortby-function
- https://support.microsoft.com/en-us/excel/functions/take-function
- https://support.microsoft.com/en-us/excel/functions/tocol-function
- https://support.microsoft.com/en-us/excel/functions/torow-function
- https://support.microsoft.com/en-us/excel/functions/transpose-function
- https://support.microsoft.com/en-us/excel/functions/trimrange-function
- https://support.microsoft.com/en-us/excel/functions/unique-function
- https://support.microsoft.com/en-us/excel/functions/vlookup-function
- https://support.microsoft.com/en-us/excel/functions/vstack-function
- https://support.microsoft.com/en-us/excel/functions/wrapcols-function
- https://support.microsoft.com/en-us/excel/functions/wraprows-function
- https://support.microsoft.com/en-us/excel/functions/xlookup-function
- https://support.microsoft.com/en-us/excel/functions/xmatch-function
