---
id: GRD-FX
title: Grid formula engine (grammar, references, errors, arrays, recalculation, dates)
app: grid
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/10_grid/14_functions/dynamic-array-and-lambda.md, kb/10_grid/11_cell-model-data-entry.md, kb/10_grid/15_data-tools.md, kb/10_grid/18_file-io.md, kb/40_cross-cutting.md, kb/90_handoff/open-questions.md]
sources_count: 27
---

# Grid formula engine

This file specifies how Grid parses, stores, evaluates and recalculates formulas. Function-level behavior is in `kb/10_grid/14_functions/*`. Reference behavior is Excel for Microsoft 365 ("dynamic-array Excel").

**Planner note:** the engine is the largest single subsystem of the product. It needs a parser for the grammar in GRD-FX-001…008, a reference model that survives structural edits (GRD-FX-011), an array-aware evaluator (GRD-FX-029…032), and an incremental recalculation engine over a dependency graph (GRD-FX-034). Whether to build it in-house or adopt an existing library, and whether licenses are compatible, is an open question in `kb/90_handoff/open-questions.md`.

## Grammar and operators

### GRD-FX-001 — Formula entry and storage form
- **User task:** Enter a calculation into a cell.
- **Behavior:** Cell input that starts with `=` is a formula. The engine parses it when the user commits the input, and rejects syntax errors with a message that leaves the cell in edit mode. A valid formula is stored in invariant form: English function names, `,` as the argument separator, `.` as the decimal separator (XCT-LOC-003). The cell shows the result, and the formula bar shows the formula. Input starting with `+` or `-` followed by a valid expression is also accepted as a formula, and `=` is added in front [UNVERIFIED as current reference behavior].
- **UI location:** Cell edit mode; formula bar (GRD-UI entries).
- **Inputs/outputs:** Formula text → parsed expression and cached result.
- **Edge cases:** A formula can be up to 8,192 characters long, with up to 64 nesting levels and 255 arguments per function (GRD-FX-041). Leading spaces after `=` are allowed. A formula typed into a cell formatted as Text is stored as text, not evaluated (GRD-NUM entries).
- **OOXML mapping:** `xl/worksheets/sheetN.xml` › `c/f` holds the formula text without the leading `=`; `c/v` holds the cached result; `c/@t` holds the result type.
- **Tier:** MVP
- **Depends on:** GRD-CEL-001

### GRD-FX-002 — Literals and constants
- **User task:** Use fixed values inside formulas.
- **Behavior:** Supported literals: numbers (with optional exponent such as `1.5E3`, and an optional trailing `%` that divides by 100); text in double quotes, where `""` inside the text stands for one quote; the logical values `TRUE` and `FALSE` (case-insensitive); the error literals listed in GRD-FX-019…027; and array constants (GRD-FX-033).
- **UI location:** Formula text.
- **Inputs/outputs:** Literal tokens.
- **Edge cases:** Numbers beyond the representable range give `#NUM!` (GRD-FX-037). Text literals longer than 255 characters are rejected by the reference [UNVERIFIED].
- **OOXML mapping:** Part of `c/f` text.
- **Tier:** MVP
- **Depends on:** GRD-FX-001

### GRD-FX-003 — Arithmetic operators
- **User task:** Add, subtract, multiply, divide, raise to a power, take a percentage.
- **Behavior:** Binary `+ - * / ^`, unary minus (negation), unary plus (no effect), and the postfix `%`. Division by zero gives `#DIV/0!`. `^` with a negative base and a non-integer exponent gives `#NUM!`. Negation binds tighter than `^`, so `=-2^2` evaluates to 4 (precedence table in GRD-FX-007).
- **UI location:** Formula text.
- **Inputs/outputs:** Numbers (after coercion, GRD-FX-008) → number.
- **Edge cases:** `=0^0` gives `#NUM!` in the reference [UNVERIFIED]. An overflowing result gives `#NUM!`.
- **OOXML mapping:** Part of `c/f` text.
- **Tier:** MVP
- **Depends on:** GRD-FX-008

### GRD-FX-004 — Comparison operators
- **User task:** Test whether values are equal, greater or smaller.
- **Behavior:** `= <> < > <= >=` return TRUE or FALSE. Numbers compare numerically. Text compares without regard to case (EXACT is the case-sensitive test). A blank cell compares as 0 against a number and as "" against text. Values of different types compare in a fixed type order: numbers < text < logical [UNVERIFIED type ordering].
- **UI location:** Formula text.
- **Inputs/outputs:** Two values → logical.
- **Edge cases:** If either operand is an error, the result is that error.
- **OOXML mapping:** Part of `c/f` text.
- **Tier:** MVP
- **Depends on:** GRD-FX-008

### GRD-FX-005 — Text concatenation operator
- **User task:** Join pieces of text.
- **Behavior:** `&` converts both operands to text (numbers in General form, TRUE/FALSE as `TRUE`/`FALSE`) and joins them. `="A"&TRUE` yields `ATRUE`.
- **UI location:** Formula text.
- **Inputs/outputs:** Two values → text.
- **Edge cases:** A result longer than 32,767 characters gives `#VALUE!` [UNVERIFIED for operator; the cell text limit is 32,767 characters].
- **OOXML mapping:** Part of `c/f` text.
- **Tier:** MVP
- **Depends on:** GRD-FX-008

### GRD-FX-006 — Reference operators: range, union, intersection
- **User task:** Combine or intersect cell ranges.
- **Behavior:** `:` (range) builds the smallest rectangle containing both operands. `,` (union, only inside function arguments where a reference is expected, for example `SUM(B5:B15,D5:D15)`) joins references into a multi-area reference. A single space (intersection) returns the cells common to both references, and `#NULL!` when there are none.
- **UI location:** Formula text.
- **Inputs/outputs:** References → reference.
- **Edge cases:** Intersection cannot be combined with 3-D references (GRD-FX-013). In locales where `,` is the decimal separator, the union operator is shown as `;` (XCT-LOC-003).
- **OOXML mapping:** Part of `c/f` text; the invariant form uses `,`.
- **Tier:** MVP
- **Depends on:** GRD-FX-009

### GRD-FX-007 — Operator precedence
- **User task:** Get predictable results from formulas with several operators.
- **Behavior:** The order is, highest first: reference operators (`:`, space, `,`) → negation → `%` → `^` → `*` and `/` → `+` and `-` → `&` → comparisons (`= < > <= >= <>`). Operators of equal precedence are evaluated left to right. Parentheses override the order. For example `=5+2*3` gives 11 and `=(5+2)*3` gives 21.
- **UI location:** Formula text.
- **Inputs/outputs:** none
- **Edge cases:** `^` is left-associative, so `=2^3^2` = 64 [UNVERIFIED].
- **OOXML mapping:** none (parsing rule)
- **Tier:** MVP
- **Depends on:** GRD-FX-003, GRD-FX-004, GRD-FX-005, GRD-FX-006

### GRD-FX-008 — Type coercion
- **User task:** Mix numbers, text and logical values in a formula.
- **Behavior:** Where a number is expected, text that looks like a number, date, time, percentage or currency in the active locale is converted (`="1"+"2"` → 3; `=1+"$4.00"` → 5; two date strings subtract to a day count). TRUE and FALSE convert to 1 and 0. Text that cannot be converted gives `#VALUE!` (`=SQRT("8+1")`). Where text is expected, numbers and logical values convert to text. A blank cell is 0 in numeric context and "" in text context. Many aggregation functions ignore text and logical values inside ranges, while the operators do not; the function files state this per function.
- **UI location:** none
- **Inputs/outputs:** Values → coerced values.
- **Edge cases:** Date-text conversion depends on the locale (XCT-LOC-001), so the same formula can give different results in different regions. This is reference behavior.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** XCT-LOC-001

## References

### GRD-FX-009 — A1 references and sheet qualification
- **User task:** Point to cells on the same or another sheet.
- **Behavior:** Column letters A…XFD and row numbers 1…1,048,576 form `A1`-style references. `A:A` is a whole column, `1:1` a whole row, `A1:C3` a range. A sheet prefix `Sheet2!A1` points to another sheet. Sheet names containing spaces or special characters are quoted: `'Q1 Sales'!A1`, with a quote inside a name written as `''`.
- **UI location:** Formula text; selecting cells while editing inserts references (point mode).
- **Inputs/outputs:** Reference tokens.
- **Edge cases:** Renaming a sheet updates every formula that references it. A reference past the sheet limits is a syntax error, or a name if valid as a name (GRD-FX-014).
- **OOXML mapping:** `c/f` text; sheet names from `xl/workbook.xml` › `sheets/sheet/@name`.
- **Tier:** MVP
- **Depends on:** GRD-FX-001, GRD-SHT-001

### GRD-FX-010 — Relative, absolute and mixed references
- **User task:** Control how references change when a formula is copied or filled.
- **Behavior:** `$` fixes the column and/or row: `A1` (relative), `$A$1` (absolute), `A$1` and `$A1` (mixed). Copying a formula two rows down and two columns right turns `A1` into `C3`, `A$1` into `C$1`, `$A1` into `$A3`, and leaves `$A$1` unchanged. Pressing F4 while the caret is on a reference in edit mode cycles through `A1` → `$A$1` → `A$1` → `$A1` → `A1`.
- **UI location:** Edit mode › F4 (macOS: Cmd+T or F4).
- **Inputs/outputs:** Reference flags.
- **Edge cases:** A copy that would move a relative reference off the sheet produces `#REF!` in that position.
- **OOXML mapping:** `$` markers kept in `c/f` text. Shared formulas (`c/f/@t="shared"`, `@si`, `@ref`) store one master formula and derive copies by relative offset, so the reader must expand them.
- **Tier:** MVP
- **Depends on:** GRD-FX-009

### GRD-FX-011 — Reference adjustment on structural edits
- **User task:** Insert, delete or move rows, columns, cells or sheets without breaking formulas.
- **Behavior:** Inserting rows or columns shifts references to cells below or right of the insertion. A range that spans the insertion point grows. Deleting rows or columns shrinks spanning ranges. A reference to a deleted cell becomes `#REF!`, both inside the formula text and in its result. Cut-and-paste moves cells and makes references to them follow, while copy-paste does not. Deleting a sheet turns references to it into `#REF!`.
- **UI location:** Home › Cells › Insert/Delete; row and column header context menus; drag-moving cells.
- **Inputs/outputs:** Formula texts rewritten.
- **Edge cases:** Whole-column and whole-row references are unaffected by insertions within them. Named ranges (GRD-FX-014), conditional-formatting ranges, data-validation ranges and chart series must adjust in the same way.
- **OOXML mapping:** Rewritten `c/f` text; `#REF!` appears literally in the stored formula.
- **Tier:** MVP
- **Depends on:** GRD-FX-010

### GRD-FX-012 — R1C1 reference style
- **User task:** Read or write formulas in row/column-number notation.
- **Behavior:** An option switches display and entry to R1C1 style. `R2C3` is absolute (row 2, column 3). `R[-2]C` is relative (two rows up, same column). `R[2]C[2]` is two rows down and two columns right. `R[-1]` is the whole row above, and `R` is the current row. The column headers show numbers instead of letters. Workbook files always store A1 notation.
- **UI location:** Settings › Grid › Working with formulas › R1C1 reference style (reference: File › Options › Formulas).
- **Inputs/outputs:** Display setting; conversion A1 ↔ R1C1.
- **Edge cases:** INDIRECT and ADDRESS accept or produce R1C1 text independently of this option (see their entries). Names that look like R1C1 references are disallowed (GRD-FX-014).
- **OOXML mapping:** `xl/workbook.xml` › `calcPr/@refMode="R1C1"`
- **Tier:** V2
- **Depends on:** GRD-FX-010

### GRD-FX-013 — 3-D references
- **User task:** Aggregate the same cell or range across a run of sheets.
- **Behavior:** `Sheet2:Sheet6!A2:A5` refers to A2:A5 on every sheet from Sheet2 to Sheet6 in tab order. Allowed in SUM, AVERAGE, AVERAGEA, COUNT, COUNTA, MAX, MAXA, MIN, MINA, PRODUCT, STDEV.P, STDEV.S, STDEVA, STDEVPA, VAR.P, VAR.S, VARA, VARPA, and in defined names, as listed by the reference. Inserting or copying sheets between the endpoints adds them to the reference. Deleting or moving sheets out of the run removes them. Moving an endpoint changes the run. Deleting an endpoint removes that sheet's values.
- **UI location:** Point mode: click the first sheet tab, Shift+click the last, select the range.
- **Inputs/outputs:** Multi-sheet reference.
- **Edge cases:** Not allowed in array formulas, with the intersection operator, or with implicit intersection (`#VALUE!` or a syntax error [UNVERIFIED which]). Reversing the endpoint order in the tab bar is handled as described in the reference [UNVERIFIED exact result].
- **OOXML mapping:** `c/f` text `Sheet2:Sheet6!A2:A5`.
- **Tier:** V1
- **Depends on:** GRD-FX-009, GRD-SHT-001

### GRD-FX-014 — Defined names (named ranges, constants, formulas)
- **User task:** Refer to a cell, range, constant or formula by a meaningful name.
- **Behavior:** A name refers to a reference, a constant or a formula, and has workbook scope or sheet scope. Rules: the first character is a letter, `_` or `\`; the rest are letters, digits, `.` or `_`; at most 255 characters; no spaces; names are case-insensitive; a name cannot equal a cell reference (`Z$100`, `R1C1`) or be one of the single letters `C`, `c`, `R`, `r`. A name is unique within its scope. When a sheet-scoped name and a workbook-scoped name share a name, the sheet-scoped one wins on its sheet. Names created by pointing get absolute references by default. An undefined name in a formula gives `#NAME?`.
- **UI location:** Name Box (type a name for the selection); Formulas › Defined Names › Define Name / Name Manager / Use in Formula / Create from Selection (GRD-FX-015).
- **Inputs/outputs:** Name table.
- **Edge cases:** Built-in reserved names (print area, print titles, filter database) are stored as names with the `_xlnm.` prefix and shown under their friendly names. Relative references inside a name are evaluated relative to the cell that uses the name.
- **OOXML mapping:** `xl/workbook.xml` › `definedNames/definedName` (`@name`, `@localSheetId` for sheet scope, `@hidden`, `@comment`); text content is the formula.
- **Tier:** MVP
- **Depends on:** GRD-FX-009

### GRD-FX-015 — Name Manager and name tools
- **User task:** Review, edit, filter and delete names, or create many names at once.
- **Behavior:** The Name Manager lists name, value, refers-to, scope and comment, with New, Edit, Delete and a filter (scope, errors, defined vs table names). The Refers To box edits a name in place. Create from Selection takes the labels along one or more edges of a selection (dialog options: Top row, Left column, Bottom row, Right column) and turns them into names.
- **UI location:** Formulas › Defined Names › Name Manager (Ctrl+F3 [UNVERIFIED]); Create from Selection (Ctrl+Shift+F3 [UNVERIFIED]; macOS Cmd+Shift+F3 opens Create Names).
- **Inputs/outputs:** Name table edits.
- **Edge cases:** Deleting a name used by formulas turns those formulas into `#NAME?`.
- **OOXML mapping:** `definedNames`
- **Tier:** V1
- **Depends on:** GRD-FX-014

### GRD-FX-016 — Structured references to tables
- **User task:** Write formulas against a table by table and column name.
- **Behavior:** `Table1[Amount]` refers to the data rows of a column. Item specifiers select parts: `[#All]`, `[#Data]`, `[#Headers]`, `[#Totals]`, and `[@Amount]` or `Table1[@Amount]` for the current row (implicit intersection on the row). Column ranges use `:` (`Table1[[Jan]:[Mar]]`). Combined specifiers use nested brackets (`DeptSales[[#Totals],[Sales Amount]]`). Inside the table, the table name can be omitted. References follow the table as it grows, shrinks or is renamed. Converting a table to a range turns structured references into ordinary references.
- **UI location:** Formula entry with table cells selected in point mode; AutoComplete (GRD-FX-042).
- **Inputs/outputs:** Structured reference → range.
- **Edge cases:** Special characters in column names (for example `[`, `]`, `#`, `'`) must be escaped with a leading `'` [UNVERIFIED full escape list]. `@` in a header or totals row gives `#VALUE!`. Spilled formulas are not allowed inside tables (GRD-FX-030).
- **OOXML mapping:** `c/f` holds the structured-reference text; tables in `xl/tables/tableN.xml` (`table/@name`, `tableColumns/tableColumn/@name`, `calculatedColumnFormula`).
- **Tier:** MVP
- **Depends on:** GRD-FX-014, GRD-TBL-001

### GRD-FX-017 — External workbook references
- **User task:** Use values from another workbook file.
- **Behavior:** A reference like `[Budget.xlsx]Sheet1!A1`, or with a full path, links to another file. While that file is open in the product, values are live. Otherwise the last cached values stored in this workbook are used. Edit Links lists the sources with Update, Change Source and Break Link (break = replace with values).
- **UI location:** Data › Queries & Connections › Edit Links [UNVERIFIED current location].
- **Inputs/outputs:** External link cache.
- **Edge cases:** A missing source keeps the cached values and shows a warning on open. The product never fetches sources over a network path automatically, so link updates are always user-initiated [product rule].
- **OOXML mapping:** `xl/externalLinks/externalLinkN.xml` (`externalBook`, `sheetDataSet` cache) plus its relationship to the target path; formulas store `[n]Sheet1!A1`, where n indexes the external link.
- **Tier:** V2
- **Depends on:** GRD-FX-009, GRD-IO-001

## Error values

Errors propagate. An operator or function that receives an error as an operand returns that error, unless it is designed to inspect errors (IFERROR, IFNA, ISERROR, ISERR, ISNA, ERROR.TYPE, AGGREGATE with ignore options). The error-checking indicator is described in GRD-FX-045.

### GRD-FX-019 — #DIV/0!
- **User task:** Recognize division by zero or by an empty cell.
- **Behavior:** Produced by `/` with a zero or blank divisor, and by functions that divide by a count or sum of zero (for example AVERAGE of no numbers).
- **UI location:** Cell display; error-checking menu.
- **Inputs/outputs:** Error value.
- **Edge cases:** A blank divisor counts as 0.
- **OOXML mapping:** `c/@t="e"`, `c/v` = `#DIV/0!`
- **Tier:** MVP
- **Depends on:** GRD-FX-003

### GRD-FX-020 — #N/A
- **User task:** Recognize a value that is not available, typically "not found".
- **Behavior:** Produced by lookup functions with no match, by the NA() function, and by mismatched array sizes in some functions. Charts treat `#N/A` as a gap or interpolation point (GRD-CHT entries).
- **UI location:** Cell display.
- **Inputs/outputs:** Error value.
- **Edge cases:** IFNA catches only this error.
- **OOXML mapping:** `c/@t="e"`, `c/v` = `#N/A`
- **Tier:** MVP
- **Depends on:** GRD-FX-001

### GRD-FX-021 — #NAME?
- **User task:** Recognize an unknown name or function.
- **Behavior:** Produced when a formula uses an undefined name, a misspelled or unsupported function, unquoted text, or a sheet name with spaces but no quotes. Formulas calling OUT-tier functions (`kb/01_scope-glossary.md` §2.1) produce this error or a dedicated state (see OQ list), and their formula text is kept unchanged.
- **UI location:** Cell display.
- **Inputs/outputs:** Error value.
- **Edge cases:** Functions saved with `_xlfn.` and not known to the engine stay as written and give `#NAME?` (GRD-FX-041).
- **OOXML mapping:** `c/@t="e"`, `c/v` = `#NAME?`
- **Tier:** MVP
- **Depends on:** GRD-FX-014, GRD-FX-041

### GRD-FX-022 — #NULL!
- **User task:** Recognize an empty intersection.
- **Behavior:** Produced by the intersection operator (space) when the two references share no cell, for example `=SUM(C2:C3 E4:E6)`.
- **UI location:** Cell display.
- **Inputs/outputs:** Error value.
- **Edge cases:** A space typed by mistake instead of `,` or `:` triggers it.
- **OOXML mapping:** `c/@t="e"`, `c/v` = `#NULL!`
- **Tier:** MVP
- **Depends on:** GRD-FX-006

### GRD-FX-023 — #NUM!
- **User task:** Recognize an invalid number or a numeric failure.
- **Behavior:** Produced by an argument outside a function's domain (for example SQRT of a negative), by iterative functions that do not converge (IRR, RATE), and by results outside about ±1E+308.
- **UI location:** Cell display.
- **Inputs/outputs:** Error value.
- **Edge cases:** The function files list the exact `#NUM!` conditions per function.
- **OOXML mapping:** `c/@t="e"`, `c/v` = `#NUM!`
- **Tier:** MVP
- **Depends on:** GRD-FX-037

### GRD-FX-024 — #REF!
- **User task:** Recognize an invalid reference.
- **Behavior:** Produced when a referenced cell, range or sheet has been deleted (GRD-FX-011), when a relative copy moves a reference off the sheet, when a lookup column index lies outside the table, or when INDIRECT points to a closed workbook. A spilled reference to a closed workbook also gives `#REF!` (GRD-FX-030).
- **UI location:** Cell display.
- **Inputs/outputs:** Error value; `#REF!` also written into the formula text.
- **Edge cases:** Undo restores the original references.
- **OOXML mapping:** `c/@t="e"`, `c/v` = `#REF!`; `#REF!` tokens in `c/f`.
- **Tier:** MVP
- **Depends on:** GRD-FX-011

### GRD-FX-025 — #VALUE!
- **User task:** Recognize a wrong kind of value.
- **Behavior:** Produced when an operand cannot be coerced to the expected type (GRD-FX-008), when an argument has the wrong type, or when `@` is used in a table header or totals row.
- **UI location:** Cell display.
- **Inputs/outputs:** Error value.
- **Edge cases:** Text containing invisible characters such as non-breaking spaces fails numeric coercion.
- **OOXML mapping:** `c/@t="e"`, `c/v` = `#VALUE!`
- **Tier:** MVP
- **Depends on:** GRD-FX-008

### GRD-FX-026 — #SPILL!
- **User task:** Understand why a dynamic array cannot show its results.
- **Behavior:** Shown in the anchor cell of a spilling formula when its output cannot be placed. Causes (each reported as a sub-reason in the error menu): spill range not blank; size not determinable because it keeps changing between calculation passes (for example `=SEQUENCE(RANDBETWEEN(1,1000))`); spill extends beyond the sheet edge; formula inside a table; out of memory; spill range contains merged cells; unrecognized/fallback. Selecting the cell shows a dashed outline of the intended range, and the menu offers "Select Obstructing Cells".
- **UI location:** Cell display; error-checking menu.
- **Inputs/outputs:** Error value with sub-reason.
- **Edge cases:** Once the obstruction is removed, the formula spills on the next calculation without being re-entered.
- **OOXML mapping:** `c/@t="e"`, `c/v` = `#SPILL!`
- **Tier:** MVP
- **Depends on:** GRD-FX-030

### GRD-FX-027 — #CALC!
- **User task:** Understand why the engine cannot compute an array result.
- **Behavior:** Produced for: an array nested inside an array; an array containing ranges (for example `OFFSET(A1,0,0,{2,3})`); an empty array result (for example FILTER without `if_empty` when nothing matches); a LAMBDA value left in a cell without being called. Some cases are unrecognized.
- **UI location:** Cell display.
- **Inputs/outputs:** Error value.
- **Edge cases:** FILTER with `if_empty` avoids the empty-array case.
- **OOXML mapping:** `c/@t="e"`, `c/v` = `#CALC!` [UNVERIFIED whether older readers map it to another error]
- **Tier:** MVP
- **Depends on:** GRD-FX-030

### GRD-FX-028 — Other error values in received files
- **User task:** Open files produced with features the product does not support.
- **Behavior:** Newer reference versions have more error values tied to connected or online features (for example values for data still being fetched, blocked external content, or linked data types) [UNVERIFIED exact list]. The product displays such stored values unchanged as error text. It never creates them, and treats them as errors in propagation.
- **UI location:** Cell display.
- **Inputs/outputs:** Stored error text.
- **Edge cases:** Unknown error text in `c/v` must not break loading.
- **OOXML mapping:** `c/@t="e"` with unknown `c/v` content.
- **Tier:** MVP
- **Depends on:** GRD-IO-001

## Arrays and implicit intersection

### GRD-FX-029 — Implicit intersection and the @ operator
- **User task:** Get a single value from an expression that could return several, as legacy formulas did.
- **Behavior:** `@expr` reduces its operand to one value: a single item stays as it is; a range returns the cell on the formula's own row or column, and `#VALUE!` if there is none; an array returns its top-left element. When the product opens a formula written for pre-dynamic-array versions, it shows `@` wherever the old engine would have intersected silently (for example `=A1:A10` becomes `=@A1:A10`, and `=INDEX(A1:A10,B1)` becomes `=@INDEX(A1:A10,B1)`). Arguments of functions that accept ranges, such as SUM, never get `@`. Removing `@` makes a range or array result spill.
- **UI location:** Formula text.
- **Inputs/outputs:** Expression → scalar.
- **Edge cases:** A "mixed" formula (array and `@` together, for example `=A1:A10+@A1:A10`) is allowed. Older readers see it as `_xlfn.SINGLE(...)` and show `#NAME?`. Whether the product warns about this when saving is an open question.
- **OOXML mapping:** Legacy single-cell formulas are stored without `@`. The `@` in a dynamic formula is stored as `_xlfn.SINGLE(...)` in `c/f`.
- **Tier:** MVP
- **Depends on:** GRD-FX-030

### GRD-FX-030 — Dynamic arrays and spilling
- **User task:** Write one formula that returns a whole table of results.
- **Behavior:** A formula whose result is an array is entered once, in the top-left (anchor) cell. Its values fill the neighboring cells (the spill range), which resizes automatically when the result size changes. Selecting any cell of the spill range draws a border around it. Cells other than the anchor show the formula greyed ("ghosted") in the formula bar and cannot be edited. `A2#` (the spilled-range operator) refers to the whole current spill range of the anchor A2. A spill that cannot be placed gives `#SPILL!` (GRD-FX-026). Spilled formulas are not allowed in tables.
- **UI location:** Cell and formula bar; spill border.
- **Inputs/outputs:** Array result → cell values.
- **Edge cases:** Referencing a spill in another workbook works only while that workbook is open, and gives `#REF!` after it closes. Deleting a non-anchor cell of the spill range is refused [UNVERIFIED exact message]. A spill range cannot overlap merged cells.
- **OOXML mapping:** The anchor cell holds `c/f` with `@t="array"` and `@ref` = spill range, plus a cell-metadata index (`c/@cm`) pointing to dynamic-array properties in `xl/metadata.xml` [UNVERIFIED exact element names]. Spilled cells hold only cached `c/v`. The `#` operator is stored as a function form [UNVERIFIED: `_xlfn.ANCHORARRAY`].
- **Tier:** MVP
- **Depends on:** GRD-FX-034

### GRD-FX-031 — Array evaluation (lifting)
- **User task:** Apply an operation to every element of a range at once.
- **Behavior:** Operators and scalar functions applied to arrays work element by element (`=A1:A3*B1:B3` gives a 3×1 array). A scalar combines with every element. Two arrays of different sizes are extended to the larger size, and positions missing from one operand give `#N/A`. A single row combined with a single column broadcasts to a full grid [UNVERIFIED broadcasting rule].
- **UI location:** none
- **Inputs/outputs:** Arrays → array.
- **Edge cases:** Functions whose parameters expect ranges (for example SUMIF's `range`) do not accept computed arrays and give an error [UNVERIFIED which error].
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-FX-030

### GRD-FX-032 — Legacy array formulas (Ctrl+Shift+Enter)
- **User task:** Open and edit older workbooks that contain array formulas entered over a fixed range.
- **Behavior:** A legacy array formula occupies a fixed rectangle and is shown in braces `{=…}` in the formula bar. Entering it requires Ctrl+Shift+Enter over a selected range. The block can only be edited or cleared as a whole, and changing part of it is refused. It does not resize. The product can convert one to a dynamic formula: copy the formula text, clear the block, and re-enter it in the top-left cell.
- **UI location:** Formula bar; Ctrl+Shift+Enter.
- **Inputs/outputs:** Fixed-size array result.
- **Edge cases:** Results larger than the block are truncated, and positions beyond a smaller result show `#N/A`.
- **OOXML mapping:** `c/f/@t="array"` with `@ref` and no dynamic-array metadata.
- **Tier:** MVP
- **Depends on:** GRD-FX-031

### GRD-FX-033 — Array constants
- **User task:** Type a small table of values directly in a formula.
- **Behavior:** `{1,2,3;4,5,6}`: `,` separates columns and `;` separates rows in the invariant form. The separators change with the locale in the UI (XCT-LOC-003). Elements may be numbers, text, logical values or errors. References, formulas and nested arrays are not allowed.
- **UI location:** Formula text.
- **Inputs/outputs:** Constant array.
- **Edge cases:** Rows of unequal length are a syntax error.
- **OOXML mapping:** Part of `c/f` text.
- **Tier:** MVP
- **Depends on:** GRD-FX-002

## Recalculation

### GRD-FX-034 — Dependency graph and recalculation model
- **User task:** See every result update correctly and quickly after a change.
- **Behavior:** The engine keeps a dependency graph: for each formula, its precedents; for each cell, its dependents. When a value or formula changes, that cell and all its direct and indirect dependents are marked dirty. Recalculation evaluates the dirty cells in dependency order (a calculation chain), so each formula is computed after its inputs. Structural edits rebuild the affected part of the graph. In Automatic mode, recalculation follows each edit. In Manual mode it waits for F9 (all open workbooks, dirty cells), Shift+F9 (active sheet), Ctrl+Alt+F9 (all formulas regardless of dirtiness) or Ctrl+Shift+Alt+F9 (rebuild dependencies, then full recalculation). "Automatic except for data tables" excludes data tables (GRD-FX-049). In Manual mode the status bar shows "Calculate", and "Recalculate workbook before saving" is on by default.
- **UI location:** Formulas › Calculation › Calculation Options / Calculate Now / Calculate Sheet; F9 variants; status bar.
- **Inputs/outputs:** Graph; calculation mode.
- **Edge cases:** Long recalculations must not block input: the engine is interruptible and resumes. Dependencies through INDIRECT, OFFSET and names are dynamic and resolved during evaluation.
- **OOXML mapping:** `xl/workbook.xml` › `calcPr` (`@calcMode` auto/manual/autoNoTable, `@fullCalcOnLoad`, `@calcOnSave`, `@calcId`); `xl/calcChain.xml` (optional order hint, can be ignored and regenerated).
- **Tier:** MVP
- **Depends on:** GRD-FX-001

### GRD-FX-035 — Volatile functions
- **User task:** Have time, random and indirect formulas refresh on every recalculation.
- **Behavior:** Cells containing a volatile function, and all their dependents, are recalculated on every recalculation, even if no input changed. The reference documentation lists NOW, TODAY, RANDBETWEEN, OFFSET, INDIRECT, INFO and CELL (depending on arguments) and SUMIF (depending on arguments) as volatile. The engine also treats RAND and RANDARRAY as volatile. Each function entry's `Volatile` field is the authoritative per-function flag.
- **UI location:** none
- **Inputs/outputs:** Volatility flag per function.
- **Edge cases:** A volatile spill whose size keeps changing gives `#SPILL!` (GRD-FX-026). Opening a file with volatile formulas marks it as changed [UNVERIFIED].
- **OOXML mapping:** `c/f/@ca="1"` (calculate always) can mark cells needing recalculation on load.
- **Tier:** MVP
- **Depends on:** GRD-FX-034

### GRD-FX-036 — Circular references and iterative calculation
- **User task:** Be warned about a formula that depends on itself, or deliberately iterate one.
- **Behavior:** If iteration is off (the default), a cycle is detected on entry. A warning explains it, the status bar shows "Circular References: <cell>", and the cells in the cycle return their last value or 0 [UNVERIFIED which]. Formulas › Error Checking › Circular References lists the cells. If iteration is on, the cycle is recalculated up to Maximum Iterations times (default 100, maximum 32,767), or until no value changes by more than Maximum Change (default 0.001).
- **UI location:** Settings › Grid › Calculation › Enable iterative calculation, Maximum Iterations, Maximum Change (reference: File › Options › Formulas).
- **Inputs/outputs:** Iteration settings.
- **Edge cases:** A cycle through a volatile function iterates on every recalculation.
- **OOXML mapping:** `calcPr/@iterate`, `@iterateCount`, `@iterateDelta`
- **Tier:** MVP
- **Depends on:** GRD-FX-034

### GRD-FX-037 — Numeric precision and limits
- **User task:** Know how precisely numbers are stored and calculated.
- **Behavior:** Numbers are IEEE-754 double precision. Display and entry are limited to 15 significant digits, so digits typed beyond the 15th become 0 (for example a 16-digit card number loses its last digit unless entered as text). The largest number that can be typed is 9.99999999999999E+307, and formulas can reach 1.7976931348623158E+308. The smallest positive value is 2.2251E-308. Overflow gives `#NUM!`. Binary floating point means some decimal results are not exact (for example 0.1+0.2), and the engine follows IEEE results rather than rounding them away [UNVERIFIED whether the reference applies display-level correction near 15 digits].
- **UI location:** none
- **Inputs/outputs:** Numbers.
- **Edge cases:** "Set precision as displayed" permanently rounds stored values to their displayed format (GRD-FX-038).
- **OOXML mapping:** `c/v` holds the shortest round-trip decimal representation [UNVERIFIED serialization rule].
- **Tier:** MVP
- **Depends on:** none

### GRD-FX-038 — Precision as displayed
- **User task:** Make calculations use the rounded values shown in cells.
- **Behavior:** A per-workbook option. When it is turned on, a warning says that stored constants will be permanently rounded to their displayed precision. Formulas then calculate with the displayed values.
- **UI location:** Settings › Grid › When calculating this workbook › Set precision as displayed.
- **Inputs/outputs:** Workbook flag.
- **Edge cases:** It cannot be undone after confirmation, beyond the normal undo stack [UNVERIFIED].
- **OOXML mapping:** `calcPr/@fullPrecision="0"`
- **Tier:** V2
- **Depends on:** GRD-FX-037

## Dates and times

### GRD-FX-039 — Date serial numbers (1900 system) and the 1900 leap-year compatibility rule
- **User task:** Calculate with dates and times.
- **Behavior:** A date is stored as a day count. In the default 1900 system, serial 1 = 1900-01-01, and dates are valid up to 9999-12-31. A time is the fractional part of a day (0.5 = 12:00). For compatibility with Lotus 1-2-3, the reference treats 1900 as a leap year: serial 60 is the non-existent 1900-02-29, `=DATE(1900,2,29)` returns it, and WEEKDAY is wrong for dates before 1900-03-01. The product reproduces this exactly, because changing it would shift every stored date and break interchange. All other years follow the Gregorian leap-year rules, so 2100 is not a leap year. Dates before 1900-01-01 are not valid date values and stay text.
- **UI location:** none (value model; display via number formats, GRD-NUM entries).
- **Inputs/outputs:** Serial ↔ date.
- **Edge cases:** Serial 0 displays as the day before 1900-01-01 in date formats [UNVERIFIED display text]. Negative serials are invalid dates in the 1900 system.
- **OOXML mapping:** Dates are stored as numbers in `c/v`. Cells may also use `c/@t="d"` with ISO 8601 text, which readers must accept [UNVERIFIED whether the reference writes it].
- **Tier:** MVP
- **Depends on:** GRD-FX-037

### GRD-FX-040 — 1904 date system
- **User task:** Open workbooks made with the 1904 date system (older Mac files) without dates shifting.
- **Behavior:** A per-workbook setting in which serial 0 = 1904-01-01. The same date has a serial 1,462 lower than in the 1900 system (for example 2011-07-05 is 40729 in 1900 and 39267 in 1904). Changing the setting on an existing workbook shifts every displayed date by 1,462 days, so the product warns before applying it. Copying dates between workbooks with different systems shifts them by four years and one day, unless the paste converts them [product decision; see OQ list].
- **UI location:** Settings › Grid › When calculating this workbook › Use 1904 date system.
- **Inputs/outputs:** Workbook flag.
- **Edge cases:** Valid range in 1904 mode starts at 1904-01-01.
- **OOXML mapping:** `xl/workbook.xml` › `workbookPr/@date1904="1"`
- **Tier:** MVP
- **Depends on:** GRD-FX-039

### GRD-FX-041 — Formula limits and function-name resolution
- **User task:** Keep formulas within the limits that the file format and other applications accept.
- **Behavior:** Formula contents are limited to 8,192 characters, function nesting to 64 levels, and arguments to 255 per function. Function names resolve case-insensitively against the built-in table, then against defined names (for LAMBDA names, GRD-FX-046). Functions introduced after the first OOXML edition are written with the `_xlfn.` prefix in files. A few worksheet-only functions use `_xlfn._xlws.` (FILTER, SORT, and one OUT-tier function). The product strips the prefix for display and adds it back on save, using the published future-function list. Unknown functions keep their text, including the prefix, and give `#NAME?`.
- **UI location:** Formula entry rejects formulas over the limits with a message.
- **Inputs/outputs:** Function table; prefix list.
- **Edge cases:** A user-defined name that equals a future-function name is not allowed.
- **OOXML mapping:** `c/f` text with `_xlfn.` / `_xlfn._xlws.` prefixes (per [MS-XLSX] future-function list).
- **Tier:** MVP
- **Depends on:** GRD-FX-001

## Formula authoring aids

### GRD-FX-042 — Formula AutoComplete
- **User task:** Type function and name references quickly and correctly.
- **Behavior:** While typing after `=` or an operator, a drop-down lists functions, defined names and table names that start with the typed letters, each with a one-line description. Tab inserts the selection and an opening parenthesis. Inside a table reference, column names and item specifiers are proposed.
- **UI location:** Cell editor and formula bar.
- **Inputs/outputs:** Function table; names.
- **Edge cases:** Localized function names, if enabled, are proposed in the UI language (XCT-LOC-004). OUT functions are not proposed.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** GRD-FX-041

### GRD-FX-043 — Function argument tooltip
- **User task:** Know which argument is being typed.
- **Behavior:** Inside a function's parentheses, a tooltip shows the syntax with the current argument in bold and optional arguments in brackets. Clicking the function name in the tooltip opens its help page (local help; no online help).
- **UI location:** Below the cell editor.
- **Inputs/outputs:** Syntax table.
- **Edge cases:** Nested calls show the innermost function.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** GRD-FX-042

### GRD-FX-044 — Insert Function dialog and Function Arguments dialog
- **User task:** Find a function by category or description and fill in its arguments with guidance.
- **Behavior:** Insert Function has a search box, a category list (Most Recently Used, All, and each category from `kb/10_grid/14_functions`), a function list, the syntax and a short description of the selection, and OK. OK opens Function Arguments: one input per argument with a reference picker, the current value of each argument, the description of the focused argument, a live formula result, and OK/Cancel. The dialog's wireframe is in `kb/10_grid/10_ui-layout.md`.
- **UI location:** fx button next to the formula bar; Formulas › Function Library › Insert Function; Shift+F3.
- **Inputs/outputs:** Builds formula text.
- **Edge cases:** Functions with many arguments (for example 255 values) add input boxes as earlier ones are filled.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-FX-041

### GRD-FX-045 — Formula auditing tools
- **User task:** Find out where a value comes from and why a formula is wrong.
- **Behavior:** Show Formulas (Ctrl+`) displays formulas instead of results in all cells. Trace Precedents and Trace Dependents draw arrows between cells, with Remove Arrows. Error checking marks suspicious cells with a small corner triangle and an action menu (help on the error, show calculation steps, ignore error, edit in the formula bar). Evaluate Formula steps through a formula, showing intermediate results. The Watch Window keeps chosen cells' values visible.
- **UI location:** Formulas › Formula Auditing.
- **Inputs/outputs:** Dependency graph (GRD-FX-034).
- **Edge cases:** Arrows to other sheets show a sheet icon. Error-checking rules can be turned off individually in Settings.
- **OOXML mapping:** Ignored errors in `sheetN.xml` › `ignoredErrors`; Show Formulas in `sheetView/@showFormulas`.
- **Tier:** V1
- **Depends on:** GRD-FX-034

### GRD-FX-046 — LAMBDA and LET evaluation model
- **User task:** Name intermediate results inside a formula, and define reusable custom functions without code.
- **Behavior:** LET binds names to values inside one formula. LAMBDA creates a function value that is called right away (`=LAMBDA(x,x+1)(2)`) or stored as a defined name and then called like a built-in (`=AddOne(2)`). Named LAMBDAs may call themselves recursively. A LAMBDA left uncalled in a cell gives `#CALC!`. The helper functions (MAP, REDUCE, SCAN, BYROW, BYCOL, MAKEARRAY, ISOMITTED) and their semantics are in `kb/10_grid/14_functions/logical.md` and are indexed in `dynamic-array-and-lambda.md`.
- **UI location:** Formula text; Name Manager for named LAMBDAs.
- **Inputs/outputs:** Function values.
- **Edge cases:** Recursion depth is limited [UNVERIFIED reference limit]. Parameter names follow name rules and must not shadow cell references.
- **OOXML mapping:** LAMBDA parameters are stored with an `xlpm.`-marked prefix in `c/f` and `definedName` text (MS-XLSX grammar `parameter-name`); functions use `_xlfn.LAMBDA`, `_xlfn.LET`.
- **Tier:** V1
- **Depends on:** GRD-FX-014, GRD-FX-030

### GRD-FX-047 — Calculation on load and cached values
- **User task:** Open a workbook quickly and see the same results its author saw.
- **Behavior:** On open, Grid shows the cached results stored in the file at once, and recalculates in the background when (a) the file asks for a full calculation on load, (b) the file was saved by a different calculation engine version, or (c) it contains volatile functions [UNVERIFIED exact reference triggers]. Results of OUT-tier or unknown functions keep their cached values until a recalculation turns them into errors. Whether the product avoids that loss by default is an open question.
- **UI location:** Status bar progress.
- **Inputs/outputs:** Cached `c/v` values.
- **Edge cases:** A file without cached values (for example produced by a generator) is calculated fully on open.
- **OOXML mapping:** `calcPr/@fullCalcOnLoad`, `calcPr/@calcId`; `c/v`.
- **Tier:** MVP
- **Depends on:** GRD-FX-034, GRD-IO-001

### GRD-FX-048 — Multi-threaded calculation
- **User task:** Recalculate large workbooks faster on multi-core machines.
- **Behavior:** Independent branches of the calculation chain are evaluated in parallel. A setting chooses "use all processors" or a manual thread count (reference maximum 1024). Functions that are not thread-safe (for example INDIRECT, which the reference always calculates single-threaded) run on one thread.
- **UI location:** Settings › Grid › Advanced › Formulas › Enable multi-threaded calculation.
- **Inputs/outputs:** Thread setting.
- **Edge cases:** Results must be identical to single-threaded calculation.
- **OOXML mapping:** `calcPr/@concurrentCalc`, `@concurrentManualCount`
- **Tier:** V2
- **Depends on:** GRD-FX-034

### GRD-FX-049 — What-If data tables
- **User task:** See how results change for a series of input values.
- **Behavior:** Data › What-If Analysis › Data Table fills a one- or two-variable table by recalculating a formula with substituted inputs. The table cells hold a special `{=TABLE(row_input,col_input)}` array that users cannot edit cell by cell. Data tables tolerate circular dependence and are recalculated separately (excluded in "automatic except data tables" mode).
- **UI location:** Data › Forecast › What-If Analysis › Data Table.
- **Inputs/outputs:** Input cells → result grid.
- **Edge cases:** Large tables are slow, so the engine reports progress.
- **OOXML mapping:** `c/f/@t="dataTable"` with `@r1`, `@r2`, `@dt2D`, `@dtr` [UNVERIFIED attribute set].
- **Tier:** V2
- **Depends on:** GRD-FX-034

### GRD-FX-050 — Goal Seek and Solver
- **User task:** Find the input value that makes a formula reach a target.
- **Behavior:** Goal Seek asks for a set cell, a target value and a changing cell, and iterates (for example by a secant method) to find the input. Solver (multi-variable optimization) is a separate add-in in the reference.
- **UI location:** Data › What-If Analysis › Goal Seek.
- **Inputs/outputs:** Changed input cell.
- **Edge cases:** No convergence → a message showing the best value found. Undo restores the original input.
- **OOXML mapping:** none (result stored as a normal value)
- **Tier:** V2 (Goal Seek); OUT for Solver (add-in in the reference; not light)
- **Depends on:** GRD-FX-034

## Sources
- https://support.microsoft.com/en-us/office/calculation-operators-and-precedence-in-excel-48be406d-4975-4d31-b2b8-7af9e0e2878a
- https://support.microsoft.com/en-us/office/overview-of-formulas-in-excel-ecfdc708-9162-49e8-b993-c311f47ca173
- https://support.microsoft.com/en-us/excel/switch-between-relative-absolute-and-mixed-references
- https://support.microsoft.com/en-us/office/create-a-3-d-reference-to-the-same-cell-range-on-multiple-worksheets-40ca91ff-9dcb-4ad1-99d2-787d0bc888b6
- https://support.microsoft.com/en-us/excel/names-in-formulas
- https://support.microsoft.com/en-us/excel/using-structured-references-with-excel-tables
- https://support.microsoft.com/en-us/office/dynamic-array-formulas-and-spilled-array-behavior-205c6b06-03ba-4151-89a1-87a7eb36e531
- https://support.microsoft.com/en-us/office/how-to-correct-a-spill-error-ffe0f555-b479-4a17-a6e2-ef9cc9ad4023
- https://support.microsoft.com/en-us/office/implicit-intersection-operator-ce3be07b-0101-4450-a24e-c1c999be2b34
- https://support.microsoft.com/en-us/excel/guidelines-and-examples-of-array-formulas
- https://support.microsoft.com/en-us/excel/how-to-correct-a-calc-error
- https://support.microsoft.com/en-us/office/correct-a-null-error-11a15515-5df3-4a82-899e-e4c0070ea9c4
- https://support.microsoft.com/en-us/excel/how-to-correct-a-num-error
- https://support.microsoft.com/en-us/excel/how-to-correct-a-ref-error
- https://support.microsoft.com/en-us/office/how-to-correct-a-name-error-b6d54e31-a743-4d7d-9b61-40002a7b4286
- https://support.microsoft.com/en-us/excel/how-to-correct-a-div-0-error
- https://support.microsoft.com/en-us/excel/how-to-correct-a-value-error
- https://support.microsoft.com/en-us/excel/detect-formula-errors-in-excel
- https://learn.microsoft.com/en-us/office/client-developer/excel/excel-recalculation
- https://support.microsoft.com/en-us/excel/change-formula-recalculation-iteration-or-precision-in-excel
- https://support.microsoft.com/en-us/excel/remove-or-allow-a-circular-reference-in-excel
- https://support.microsoft.com/en-us/excel/date-systems-in-excel
- https://learn.microsoft.com/en-us/troubleshoot/microsoft-365-apps/excel/wrongly-assumes-1900-is-leap-year
- https://support.microsoft.com/en-us/office/excel-specifications-and-limits-1672b34d-7043-467e-8e27-269d656771c3
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/3d025add-118d-4413-9856-ab65712ec1b0
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf
- https://support.microsoft.com/en-us/accessibility/excel/keyboard-shortcuts-in-excel
