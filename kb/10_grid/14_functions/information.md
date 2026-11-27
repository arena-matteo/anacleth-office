---
id: FN-INFO
title: Information functions
app: grid
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/10_grid/13_formula-engine.md, kb/10_grid/14_functions/logical.md]
sources_count: 17
function_count: 22
category_total: 22
---

# Information functions

**Official list:** "Information functions" section of https://support.microsoft.com/en-us/excel/excel-functions-by-category (22 entries, retrieved 2026-11-16). Field conventions are in the header of `math-trig-1.md`.

**IS functions:** ISBLANK, ISERR, ISERROR, ISLOGICAL, ISNA, ISNONTEXT, ISNUMBER, ISREF and ISTEXT share one reference page.
- They never return an error themselves: an error argument is a value to be tested.
- They do not convert the argument. For example, the text "12" is not a number for ISNUMBER.
- Each lifts over arrays.

### CELL
- **Category:** Information
- **Syntax:** CELL(info_type, [reference])
- **Arguments:**
  - info_type — text, required: "address", "col", "color", "contents", "filename", "format", "parentheses", "prefix", "protect", "row", "type" or "width".
  - reference — optional. When omitted, the cell selected at calculation time is used, which is unreliable; the reference recommends always giving it.
- **Returns:** Text or number depending on info_type ("width" returns two items)
- **Semantics:** Returns formatting, location or content information about the first cell of reference.
  - "type" gives "b" (blank), "l" (label/text) or "v" (value).
  - "format" gives a code such as "G", "F2", "C2" or "D1" describing the number format.
  - "prefix" gives the label-alignment prefix.
  - "filename" gives the full path, or "" for a workbook that has never been saved.
- **Errors:** `#VALUE!` for an unknown info_type.
- **Array/spill:** No.
- **Volatile:** Y for some info_types (the reference lists CELL as volatile depending on its arguments; GRD-FX-035) [UNVERIFIED which ones]
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** CELL
- **Example:** =CELL("col",C5) → 3; =CELL("address",B3) → "$B$3"
- **Tier:** V1

### ERROR.TYPE
- **Category:** Information
- **Syntax:** ERROR.TYPE(error_val)
- **Arguments:** error_val — usually a reference to a cell holding a formula, required.
- **Returns:** Number
- **Semantics:** Maps an error to a code: #NULL! 1, #DIV/0! 2, #VALUE! 3, #REF! 4, #NAME? 5, #NUM! 6, #N/A 7, #GETTING_DATA 8. The codes for #SPILL!, #CALC! and other newer errors are not documented on the page [UNVERIFIED].
- **Errors:** `#N/A` when the argument is not an error.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ERROR.TYPE
- **Example:** =ERROR.TYPE(1/0) → 2
- **Tier:** V1

### INFO
- **Category:** Information
- **Syntax:** INFO(type_text)
- **Arguments:** type_text — required: "directory", "numfile", "origin", "osversion", "recalc", "release" or "system".
- **Returns:** Text or number
- **Semantics:** Information about the running environment.
  - "recalc" gives "Automatic" or "Manual".
  - "system" gives "pcdos" (Windows) or "mac".
  - "release" gives the application version.
  - "numfile" gives the number of worksheets in open workbooks.
  - "origin" gives the top-left visible cell as "$A:…".
  - What the product returns for "release", "osversion" and "system" on Linux is an open question (OQ list).
- **Errors:** `#VALUE!` for an unknown type_text.
- **Array/spill:** Lifts.
- **Volatile:** Y (depending on arguments, per GRD-FX-035)
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** INFO
- **Example:** =INFO("recalc") → "Automatic"
- **Tier:** V2

### ISBLANK
- **Category:** Information
- **Syntax:** ISBLANK(value)
- **Arguments:** value — required.
- **Returns:** Logical
- **Semantics:** TRUE only for a truly empty cell. A formula that returns "" is not blank.
- **Errors:** none
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ISBLANK
- **Example:** If Z99 is empty, =ISBLANK(Z99) → TRUE
- **Tier:** MVP

### ISERR
- **Category:** Information
- **Syntax:** ISERR(value)
- **Arguments:** value — required.
- **Returns:** Logical
- **Semantics:** TRUE for any error except `#N/A`.
- **Errors:** none
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ISERR
- **Example:** =ISERR(NA()) → FALSE
- **Tier:** MVP

### ISERROR
- **Category:** Information
- **Syntax:** ISERROR(value)
- **Arguments:** value — required.
- **Returns:** Logical
- **Semantics:** TRUE for any error value.
- **Errors:** none
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ISERROR
- **Example:** =ISERROR(1/0) → TRUE
- **Tier:** MVP

### ISEVEN
- **Category:** Information
- **Syntax:** ISEVEN(number)
- **Arguments:** number — truncated to an integer, required.
- **Returns:** Logical
- **Semantics:** TRUE for even numbers.
- **Errors:** `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ISEVEN
- **Example:** =ISEVEN(-2.5) → TRUE
- **Tier:** V1

### ISFORMULA
- **Category:** Information
- **Syntax:** ISFORMULA(reference)
- **Arguments:** reference — a cell reference or a name that refers to a cell, required.
- **Returns:** Logical
- **Semantics:** TRUE if the referenced cell contains a formula.
- **Errors:** `#VALUE!` when the argument is not a reference (for example a name holding a constant).
- **Array/spill:** No [UNVERIFIED].
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** ISFORMULA
- **Example:** If B1 holds =1+1, =ISFORMULA(B1) → TRUE
- **Tier:** V1

### ISLOGICAL
- **Category:** Information
- **Syntax:** ISLOGICAL(value)
- **Arguments:** value — required.
- **Returns:** Logical
- **Semantics:** TRUE for TRUE or FALSE values.
- **Errors:** none
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ISLOGICAL
- **Example:** =ISLOGICAL(1=1) → TRUE
- **Tier:** MVP

### ISNA
- **Category:** Information
- **Syntax:** ISNA(value)
- **Arguments:** value — required.
- **Returns:** Logical
- **Semantics:** TRUE only for `#N/A`.
- **Errors:** none
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ISNA
- **Example:** =ISNA(MATCH(9,{1,2},0)) → TRUE
- **Tier:** MVP

### ISNONTEXT
- **Category:** Information
- **Syntax:** ISNONTEXT(value)
- **Arguments:** value — required.
- **Returns:** Logical
- **Semantics:** TRUE for anything that is not text, blank cells included.
- **Errors:** none
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ISNONTEXT
- **Example:** If Z99 is empty, =ISNONTEXT(Z99) → TRUE
- **Tier:** V1

### ISNUMBER
- **Category:** Information
- **Syntax:** ISNUMBER(value)
- **Arguments:** value — required.
- **Returns:** Logical
- **Semantics:** TRUE for numbers, dates included. Text that looks like a number does not count.
- **Errors:** none
- **Array/spill:** Lifts; often used as ISNUMBER(SEARCH(…)).
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ISNUMBER
- **Example:** =ISNUMBER("12") → FALSE
- **Tier:** MVP

### ISODD
- **Category:** Information
- **Syntax:** ISODD(number)
- **Arguments:** number — truncated, required.
- **Returns:** Logical
- **Semantics:** TRUE for odd numbers.
- **Errors:** `#VALUE!` for non-numeric input [UNVERIFIED; same as ISEVEN].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ISODD
- **Example:** =ISODD(7) → TRUE
- **Tier:** V1

### ISOMITTED
- **Category:** Information
- **Syntax:** ISOMITTED(argument)
- **Arguments:** argument — typically a LAMBDA parameter, required.
- **Returns:** Logical
- **Semantics:** TRUE when the LAMBDA was called without a value for that parameter. Used to give LAMBDAs optional parameters.
- **Errors:** none
- **Array/spill:** No.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =LAMBDA(a,b,IF(ISOMITTED(b),a,a+b))(5,) → 5 (hand-derived; LibreOffice has no LAMBDA)
- **Tier:** V2

### ISREF
- **Category:** Information
- **Syntax:** ISREF(value)
- **Arguments:** value — required.
- **Returns:** Logical
- **Semantics:** TRUE when the argument is a reference.
- **Errors:** none
- **Array/spill:** No.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ISREF
- **Example:** =ISREF(A1:B2) → TRUE
- **Tier:** V1

### ISTEXT
- **Category:** Information
- **Syntax:** ISTEXT(value)
- **Arguments:** value — required.
- **Returns:** Logical
- **Semantics:** TRUE for text values.
- **Errors:** none
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ISTEXT
- **Example:** =ISTEXT("12") → TRUE
- **Tier:** MVP

### N
- **Category:** Information
- **Syntax:** N(value)
- **Arguments:** value — required.
- **Returns:** Number
- **Semantics:** Numbers and dates are returned as they are; TRUE gives 1 and FALSE gives 0; errors pass through; anything else gives 0. Kept for compatibility.
- **Errors:** The argument's error.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** N
- **Example:** =N(TRUE) → 1
- **Tier:** V1

### NA
- **Category:** Information
- **Syntax:** NA()
- **Arguments:** none (the empty parentheses are required)
- **Returns:** The error value `#N/A`
- **Semantics:** Produces `#N/A`, for example to mark missing data so that charts skip it (GRD-FX-020).
- **Errors:** It always returns `#N/A`.
- **Array/spill:** No arguments.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** NA
- **Example:** =ISNA(NA()) → TRUE
- **Tier:** MVP

### SHEET
- **Category:** Information
- **Syntax:** SHEET([value])
- **Arguments:** value — a reference or a sheet name as text, optional (default: the sheet holding the formula).
- **Returns:** Number
- **Semantics:** 1-based position of the sheet among all sheets, hidden ones included.
- **Errors:** `#REF!` for an invalid reference; `#N/A` for an unknown sheet name.
- **Array/spill:** Lifts [UNVERIFIED].
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** SHEET
- **Example:** =SHEET() → 1 on the first sheet
- **Tier:** V1

### SHEETS
- **Category:** Information
- **Syntax:** SHEETS([reference])
- **Arguments:** reference — optional (default: the whole workbook).
- **Returns:** Number
- **Semantics:** Number of sheets in the reference (for a 3-D reference, the span), hidden ones included.
- **Errors:** `#REF!` for an invalid reference.
- **Array/spill:** No.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** SHEETS
- **Example:** =SHEETS() → 1 in a one-sheet workbook
- **Tier:** V1

### STOCKHISTORY
- **Category:** Information
- **Syntax:** STOCKHISTORY(stock, start_date, [end_date], [interval], [headers], [property0], …, [property5])
- **Arguments:** stock — a ticker such as "XNAS:MSFT", or a Stocks data type; dates; interval; headers; property selectors.
- **Returns:** Array of historical market data
- **Semantics:** Downloads historical prices from an online data service.
- **Errors:** Service-dependent.
- **Array/spill:** The result spills.
- **Volatile:** N [UNVERIFIED]
- **Introduced:** Microsoft 365
- **OpenFormula:** none
- **Example:** =STOCKHISTORY("XNAS:MSFT",DATE(2026,1,2)) → a header row plus one price row (network required)
- **Tier:** OUT (online data service; named OUT in the product brief; formula and cached values preserved)

### TYPE
- **Category:** Information
- **Syntax:** TYPE(value)
- **Arguments:** value — required.
- **Returns:** Number
- **Semantics:** Type code of the value: 1 number, 2 text, 4 logical, 16 error, 64 array, 128 compound data. For a cell holding a formula, the type of its result is returned.
- **Errors:** none
- **Array/spill:** An array argument returns 64 rather than lifting.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** TYPE
- **Example:** =TYPE({1,2}) → 64
- **Tier:** V1

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://support.microsoft.com/en-us/excel/functions/cell-function
- https://support.microsoft.com/en-us/excel/functions/error-type-function
- https://support.microsoft.com/en-us/excel/functions/info-function
- https://support.microsoft.com/en-us/excel/is-functions
- https://support.microsoft.com/en-us/excel/functions/iseven-function
- https://support.microsoft.com/en-us/excel/functions/isformula-function
- https://support.microsoft.com/en-us/excel/functions/isomitted-function
- https://support.microsoft.com/en-us/excel/functions/n-function
- https://support.microsoft.com/en-us/excel/functions/na-function
- https://support.microsoft.com/en-us/excel/functions/sheet-function
- https://support.microsoft.com/en-us/excel/functions/sheets-function
- https://support.microsoft.com/en-us/excel/functions/stockhistory-function
- https://support.microsoft.com/en-us/excel/functions/type-function
- https://learn.microsoft.com/en-us/office/client-developer/excel/excel-recalculation
