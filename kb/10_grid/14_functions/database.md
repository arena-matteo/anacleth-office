---
id: FN-DB
title: Database functions
app: grid
tiers_present: [V1, V2]
related_files: [kb/10_grid/15_data-tools.md, kb/10_grid/14_functions/statistical-1.md]
sources_count: 15
function_count: 12
category_total: 12
---

# Database functions

**Official list:** "Database functions" section of https://support.microsoft.com/en-us/excel/excel-functions-by-category (12 entries, retrieved 2026-11-16). Field conventions are in the header of `math-trig-1.md`.

**Shared arguments and rules** (all twelve functions use `Dfunction(database, field, criteria)`):
- **database** is a range whose first row holds column labels; each following row is a record.
- **field** is a column label in quotes (for example "Yield") or a 1-based column number. DCOUNT and DCOUNTA treat it as optional and count matching records when it is omitted.
- **criteria** is a range with at least one label row and one condition row:
  - Conditions on the same row are combined with AND; separate rows are combined with OR.
  - Conditions use the criteria syntax of `math-trig-2.md`, or formulas that evaluate to TRUE or FALSE.
  - An empty condition row selects every record.
  - The criteria range must not overlap the database. The reference also advises against placing it directly below the list, because new rows would merge into it.
- **Error handling:**
  - An invalid field label or number gives `#VALUE!` [UNVERIFIED exact error].
  - Statistical variants follow the statistical rules in `statistical-1.md` (for example `#DIV/0!` when no numeric record matches).

**Example data** used below. All results were recomputed with LibreOffice; for DGET with several matches the reference documents `#NUM!`, while LibreOffice reports its own error code.
- A1:C5 is the database: header row Tree, Height, Yield; then the records Apple 18 14, Pear 12 10, Cherry 13 9, Apple 14 10.
- E1:E2 holds the criteria Tree / Apple.

### DAVERAGE
- **Category:** Database
- **Syntax:** DAVERAGE(database, field, criteria)
- **Arguments:** database, field, criteria — required (see the header).
- **Returns:** Number
- **Semantics:** Average of the field over the matching records.
- **Errors:** `#DIV/0!` when no numeric value matches.
- **Array/spill:** Ranges only.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DAVERAGE
- **Example:** =DAVERAGE(A1:C5,"Yield",E1:E2) → 12
- **Tier:** V1

### DCOUNT
- **Category:** Database
- **Syntax:** DCOUNT(database, [field], criteria)
- **Arguments:** database, criteria — required; field — optional (when omitted, matching records are counted).
- **Returns:** Number
- **Semantics:** Counts the numeric cells in the field of the matching records.
- **Errors:** Shared rules.
- **Array/spill:** Ranges only.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DCOUNT
- **Example:** =DCOUNT(A1:C5,"Yield",E1:E2) → 2
- **Tier:** V1

### DCOUNTA
- **Category:** Database
- **Syntax:** DCOUNTA(database, [field], criteria)
- **Arguments:** As for DCOUNT.
- **Returns:** Number
- **Semantics:** Counts the non-blank cells in the field of the matching records.
- **Errors:** Shared rules.
- **Array/spill:** Ranges only.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DCOUNTA
- **Example:** =DCOUNTA(A1:C5,"Tree",E1:E2) → 2
- **Tier:** V2

### DGET
- **Category:** Database
- **Syntax:** DGET(database, field, criteria)
- **Arguments:** database, field, criteria — required.
- **Returns:** The single matching value
- **Semantics:** Returns the field value of the one record that matches.
- **Errors:** `#VALUE!` when no record matches; `#NUM!` when more than one matches.
- **Array/spill:** Ranges only.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DGET
- **Example:** With criteria Tree / Cherry: =DGET(A1:C5,"Yield",criteria) → 9; with Tree / Apple → `#NUM!`
- **Tier:** V2

### DMAX
- **Category:** Database
- **Syntax:** DMAX(database, field, criteria)
- **Arguments:** database, field, criteria — required.
- **Returns:** Number
- **Semantics:** Largest numeric field value among the matching records.
- **Errors:** Shared rules. Returns 0 when nothing matches [UNVERIFIED].
- **Array/spill:** Ranges only.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DMAX
- **Example:** =DMAX(A1:C5,"Yield",E1:E2) → 14
- **Tier:** V2

### DMIN
- **Category:** Database
- **Syntax:** DMIN(database, field, criteria)
- **Arguments:** database, field, criteria — required.
- **Returns:** Number
- **Semantics:** Smallest numeric field value among the matching records.
- **Errors:** Shared rules.
- **Array/spill:** Ranges only.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DMIN
- **Example:** =DMIN(A1:C5,"Yield",E1:E2) → 10
- **Tier:** V2

### DPRODUCT
- **Category:** Database
- **Syntax:** DPRODUCT(database, field, criteria)
- **Arguments:** database, field, criteria — required.
- **Returns:** Number
- **Semantics:** Product of the numeric field values of the matching records.
- **Errors:** Shared rules.
- **Array/spill:** Ranges only.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DPRODUCT
- **Example:** =DPRODUCT(A1:C5,"Yield",E1:E2) → 140
- **Tier:** V2

### DSTDEV
- **Category:** Database
- **Syntax:** DSTDEV(database, field, criteria)
- **Arguments:** database, field, criteria — required.
- **Returns:** Number
- **Semantics:** Sample standard deviation (n−1) of the matching field values.
- **Errors:** `#DIV/0!` with fewer than two numeric matches.
- **Array/spill:** Ranges only.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DSTDEV
- **Example:** =DSTDEV(A1:C5,"Yield",E1:E2) → 2.82842712
- **Tier:** V2

### DSTDEVP
- **Category:** Database
- **Syntax:** DSTDEVP(database, field, criteria)
- **Arguments:** database, field, criteria — required.
- **Returns:** Number
- **Semantics:** Population standard deviation (n) of the matching field values.
- **Errors:** `#DIV/0!` when nothing matches.
- **Array/spill:** Ranges only.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DSTDEVP
- **Example:** =DSTDEVP(A1:C5,"Yield",E1:E2) → 2
- **Tier:** V2

### DSUM
- **Category:** Database
- **Syntax:** DSUM(database, field, criteria)
- **Arguments:** database, field, criteria — required.
- **Returns:** Number
- **Semantics:** Sum of the numeric field values of the matching records.
- **Errors:** Shared rules.
- **Array/spill:** Ranges only.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DSUM
- **Example:** =DSUM(A1:C5,"Yield",E1:E2) → 24
- **Tier:** V1

### DVAR
- **Category:** Database
- **Syntax:** DVAR(database, field, criteria)
- **Arguments:** database, field, criteria — required.
- **Returns:** Number
- **Semantics:** Sample variance of the matching field values.
- **Errors:** `#DIV/0!` with fewer than two numeric matches.
- **Array/spill:** Ranges only.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DVAR
- **Example:** =DVAR(A1:C5,"Yield",E1:E2) → 8
- **Tier:** V2

### DVARP
- **Category:** Database
- **Syntax:** DVARP(database, field, criteria)
- **Arguments:** database, field, criteria — required.
- **Returns:** Number
- **Semantics:** Population variance of the matching field values.
- **Errors:** `#DIV/0!` when nothing matches.
- **Array/spill:** Ranges only.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DVARP
- **Example:** =DVARP(A1:C5,"Yield",E1:E2) → 4
- **Tier:** V2

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://support.microsoft.com/en-us/excel/functions/daverage-function
- https://support.microsoft.com/en-us/excel/functions/dcount-function
- https://support.microsoft.com/en-us/excel/functions/dcounta-function
- https://support.microsoft.com/en-us/excel/functions/dget-function
- https://support.microsoft.com/en-us/excel/functions/dmax-function
- https://support.microsoft.com/en-us/excel/functions/dmin-function
- https://support.microsoft.com/en-us/excel/functions/dproduct-function
- https://support.microsoft.com/en-us/excel/functions/dstdev-function
- https://support.microsoft.com/en-us/excel/functions/dstdevp-function
- https://support.microsoft.com/en-us/excel/functions/dsum-function
- https://support.microsoft.com/en-us/excel/functions/dvar-function
- https://support.microsoft.com/en-us/excel/functions/dvarp-function
