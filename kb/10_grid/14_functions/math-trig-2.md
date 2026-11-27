---
id: FN-MATH-2
title: Math and trigonometry functions, part 2 (MDETERM – TRUNC)
app: grid
tiers_present: [MVP, V1, V2]
related_files: [kb/10_grid/14_functions/math-trig-1.md, kb/10_grid/13_formula-engine.md, kb/10_grid/15_data-tools.md]
sources_count: 45
function_count: 42
category_total: 83
---

# Math and trigonometry functions, part 2 of 2

**Official list:** "Math and trigonometry functions" section of https://support.microsoft.com/en-us/excel/excel-functions-by-category (83 entries, retrieved 2026-11-16). This part covers entries 42–83. Field conventions, general error rules and the meaning of "lifts" are defined in the header of `math-trig-1.md`.

**Criteria syntax** (used by SUMIF and SUMIFS here, and by the COUNTIF/AVERAGEIF families in `statistical-*.md`):
- A criterion is a number, a text, a cell value, or an operator prefix followed by a value (`">10"`, `"<>Bananas"`, `"=A*"`).
- Text matching ignores case. `?` matches one character, `*` matches any sequence, and `~` escapes a wildcard.
- Text criteria and criteria with operators must be quoted. Criteria longer than 255 characters, or equal to the text `#VALUE!`, give incorrect results in the reference.

### MDETERM
- **Category:** Math and trigonometry
- **Syntax:** MDETERM(array)
- **Arguments:** array — square numeric array or range, required.
- **Returns:** Number
- **Semantics:** Determinant of the matrix. Computed to about 16 digits, so a singular matrix can give a tiny non-zero result such as 1E-16.
- **Errors:** `#VALUE!` if any element is empty or text, or if the array is not square.
- **Array/spill:** Takes the whole array; returns a single value.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** MDETERM
- **Example:** =MDETERM({2,1;5,3}) → 1
- **Tier:** V2

### MINVERSE
- **Category:** Math and trigonometry
- **Syntax:** MINVERSE(array)
- **Arguments:** array — square numeric array or range, required.
- **Returns:** Array (same size as the input)
- **Semantics:** Inverse matrix.
- **Errors:** `#VALUE!` for empty or text elements or a non-square array; `#NUM!` for a singular matrix.
- **Array/spill:** The result spills (in legacy files it is entered as a CSE array, GRD-FX-032).
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** MINVERSE
- **Example:** =MINVERSE({2,1;5,3}) → {3,-1;-5,2}
- **Tier:** V2

### MMULT
- **Category:** Math and trigonometry
- **Syntax:** MMULT(array1, array2)
- **Arguments:** array1, array2 — numeric arrays or ranges, required. The number of columns of array1 must equal the number of rows of array2.
- **Returns:** Array with the rows of array1 and the columns of array2
- **Semantics:** Matrix product.
- **Errors:** `#VALUE!` for empty or text cells, or for mismatched inner dimensions.
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** MMULT
- **Example:** =MMULT({1,2},{3;4}) → 11
- **Tier:** V2

### MOD
- **Category:** Math and trigonometry
- **Syntax:** MOD(number, divisor)
- **Arguments:** number — num, required; divisor — num, required.
- **Returns:** Number
- **Semantics:** Remainder after division. The result takes the sign of the divisor: MOD(n, d) = n − d×INT(n/d).
- **Errors:** `#DIV/0!` when divisor = 0. Very large quotients give `#NUM!` [UNVERIFIED threshold].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** MOD
- **Example:** =MOD(-7,3) → 2
- **Tier:** MVP

### MROUND
- **Category:** Math and trigonometry
- **Syntax:** MROUND(number, multiple)
- **Arguments:** number — num, required; multiple — num with the same sign as number, required.
- **Returns:** Number
- **Semantics:** Rounds to the nearest multiple. A remainder of at least half the multiple rounds away from zero. With a decimal multiple, the direction at exact midpoints is not defined (the reference documents MROUND(6.05,0.1) → 6.0 but MROUND(7.05,0.1) → 7.1).
- **Errors:** `#NUM!` when number and multiple have different signs.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** MROUND
- **Example:** =MROUND(17,5) → 15
- **Tier:** MVP

### MULTINOMIAL
- **Category:** Math and trigonometry
- **Syntax:** MULTINOMIAL(number1, [number2], …)
- **Arguments:** number1…number255 — num ≥ 0.
- **Returns:** Number
- **Semantics:** (Σn)! / Π(n!).
- **Errors:** `#NUM!` for negative values; `#VALUE!` for non-numeric input.
- **Array/spill:** Ranges and arrays are aggregated.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** MULTINOMIAL
- **Example:** =MULTINOMIAL(1,2,3) → 60
- **Tier:** V2

### MUNIT
- **Category:** Math and trigonometry
- **Syntax:** MUNIT(dimension)
- **Arguments:** dimension — integer > 0, required.
- **Returns:** Array (dimension × dimension)
- **Semantics:** Identity matrix.
- **Errors:** `#VALUE!` when dimension ≤ 0. An array argument (for example {1,2}) gives `#CALC!` for a nested array (GRD-FX-027).
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** MUNIT
- **Example:** =MUNIT(2) → {1,0;0,1}
- **Tier:** V2

### ODD
- **Category:** Math and trigonometry
- **Syntax:** ODD(number)
- **Arguments:** number — num, required.
- **Returns:** Number
- **Semantics:** Rounds away from zero to the nearest odd integer. Odd integers are unchanged, and ODD(0) = 1 [UNVERIFIED].
- **Errors:** `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ODD
- **Example:** =ODD(4.1) → 5
- **Tier:** V1

### PERCENTOF
- **Category:** Math and trigonometry
- **Syntax:** PERCENTOF(data_subset, data_all)
- **Arguments:** data_subset — numbers, range or array, required; data_all — numbers, range or array, required.
- **Returns:** Number (a fraction)
- **Semantics:** SUM(data_subset)/SUM(data_all). Mainly used as the aggregation function inside GROUPBY/PIVOTBY.
- **Errors:** `#DIV/0!` when SUM(data_all) = 0 [UNVERIFIED].
- **Array/spill:** Aggregates its arguments.
- **Volatile:** N
- **Introduced:** Microsoft 365
- **OpenFormula:** none
- **Example:** =PERCENTOF({10,30},{10,30,60}) → 0.4 (computed by hand; LibreOffice has no PERCENTOF)
- **Tier:** V2

### PI
- **Category:** Math and trigonometry
- **Syntax:** PI()
- **Arguments:** none
- **Returns:** Number
- **Semantics:** π to 15 significant digits (3.14159265358979).
- **Errors:** none
- **Array/spill:** No arguments.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** PI
- **Example:** =PI() → 3.14159265
- **Tier:** MVP

### POWER
- **Category:** Math and trigonometry
- **Syntax:** POWER(number, power)
- **Arguments:** number — num, required; power — num, required.
- **Returns:** Number
- **Semantics:** number^power. The same as the `^` operator (GRD-FX-003).
- **Errors:** `#NUM!` for a negative base with a non-integer power, or on overflow; `#DIV/0!` for 0 raised to a negative power [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** POWER
- **Example:** =POWER(2,10) → 1024
- **Tier:** MVP

### PRODUCT
- **Category:** Math and trigonometry
- **Syntax:** PRODUCT(number1, [number2], …)
- **Arguments:** number1…number255 — numbers, ranges or arrays; at least 1.
- **Returns:** Number
- **Semantics:** Multiplies all the numbers. Inside ranges and arrays, only numbers count; empty cells, logical values and text are ignored.
- **Errors:** General rules; text typed directly as an argument that cannot be converted gives `#VALUE!`.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** PRODUCT
- **Example:** =PRODUCT(2,3,4) → 24
- **Tier:** MVP

### QUOTIENT
- **Category:** Math and trigonometry
- **Syntax:** QUOTIENT(numerator, denominator)
- **Arguments:** numerator — num, required; denominator — num, required.
- **Returns:** Number
- **Semantics:** Integer part of the division, truncated toward zero.
- **Errors:** `#VALUE!` for non-numeric input; `#DIV/0!` when denominator = 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** QUOTIENT
- **Example:** =QUOTIENT(17,5) → 3
- **Tier:** MVP

### RADIANS
- **Category:** Math and trigonometry
- **Syntax:** RADIANS(angle)
- **Arguments:** angle — degrees, required.
- **Returns:** Number
- **Semantics:** angle × π/180.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** RADIANS
- **Example:** =RADIANS(180) → 3.14159265
- **Tier:** V1

### RAND
- **Category:** Math and trigonometry
- **Syntax:** RAND()
- **Arguments:** none
- **Returns:** Number in [0, 1)
- **Semantics:** A uniformly distributed random number, drawn again on every recalculation. To freeze a value, replace the formula with its result (F9 in edit mode, or paste values).
- **Errors:** none
- **Array/spill:** No arguments.
- **Volatile:** Y
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** RAND
- **Example:** =RAND() → a value such as 0.4231… (changes on every recalculation)
- **Tier:** MVP

### RANDARRAY
- **Category:** Math and trigonometry (the official list spells it "RANDARRA (2021)", a typo)
- **Syntax:** RANDARRAY([rows], [columns], [min], [max], [whole_number])
- **Arguments:**
  - rows, columns — positive integers, optional, default 1.
  - min — optional, default 0; max — optional, default 1; min must be below max.
  - whole_number — logical, optional, default FALSE (decimals).
- **Returns:** Array of random numbers
- **Semantics:** Like RAND, but fills an array of the given size and range, with whole numbers when requested.
- **Errors:** `#VALUE!` when min > max.
- **Array/spill:** The result spills. A size that changes between calculation passes gives `#SPILL!` (GRD-FX-026).
- **Volatile:** Y
- **Introduced:** Excel 2021
- **OpenFormula:** none
- **Example:** =RANDARRAY(2,3,1,6,TRUE) → a 2×3 array of whole numbers from 1 to 6 (changes on recalculation)
- **Tier:** V1

### RANDBETWEEN
- **Category:** Math and trigonometry
- **Syntax:** RANDBETWEEN(bottom, top)
- **Arguments:** bottom — integer, required; top — integer ≥ bottom, required.
- **Returns:** Number (integer)
- **Semantics:** A uniformly distributed random integer from bottom to top inclusive, drawn again on every recalculation.
- **Errors:** `#NUM!` when bottom > top [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** Y
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** RANDBETWEEN
- **Example:** =RANDBETWEEN(1,6) → an integer from 1 to 6 (changes on recalculation)
- **Tier:** MVP

### ROMAN
- **Category:** Math and trigonometry
- **Syntax:** ROMAN(number, [form])
- **Arguments:**
  - number — integer 0–3999, required.
  - form — optional: 0 or TRUE or omitted = classic; 1, 2, 3 = more and more concise; 4 or FALSE = simplified.
- **Returns:** Text
- **Semantics:** Writes the number as a Roman numeral in the chosen style.
- **Errors:** `#VALUE!` for negative values or values above 3999.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ROMAN
- **Example:** =ROMAN(2024) → "MMXXIV"
- **Tier:** V2

### ROUND
- **Category:** Math and trigonometry
- **Syntax:** ROUND(number, num_digits)
- **Arguments:** number — num, required; num_digits — integer, required.
- **Returns:** Number
- **Semantics:** Rounds to num_digits decimal places. 0 rounds to an integer; a negative value rounds to the left of the decimal point. Halves round away from zero (ROUND(2.15,1) = 2.2; ROUND(-1.475,2) = -1.48).
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ROUND
- **Example:** =ROUND(1234.5678,-2) → 1200
- **Tier:** MVP

### ROUNDDOWN
- **Category:** Math and trigonometry
- **Syntax:** ROUNDDOWN(number, num_digits)
- **Arguments:** number — num, required; num_digits — integer, required.
- **Returns:** Number
- **Semantics:** Like ROUND, but always toward zero.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ROUNDDOWN
- **Example:** =ROUNDDOWN(-7.89,1) → -7.8
- **Tier:** MVP

### ROUNDUP
- **Category:** Math and trigonometry
- **Syntax:** ROUNDUP(number, num_digits)
- **Arguments:** number — num, required; num_digits — integer, required.
- **Returns:** Number
- **Semantics:** Like ROUND, but always away from zero.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ROUNDUP
- **Example:** =ROUNDUP(-7.81,1) → -7.9
- **Tier:** MVP

### SEC
- **Category:** Math and trigonometry
- **Syntax:** SEC(number)
- **Arguments:** number — angle in radians with |number| < 2^27, required.
- **Returns:** Number
- **Semantics:** Secant, 1/COS(number).
- **Errors:** `#NUM!` if out of range; `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** SEC
- **Example:** =SEC(0) → 1
- **Tier:** V2

### SECH
- **Category:** Math and trigonometry
- **Syntax:** SECH(number)
- **Arguments:** number — num with |number| < 2^27, required.
- **Returns:** Number
- **Semantics:** Hyperbolic secant, 1/COSH(number).
- **Errors:** `#NUM!` if out of range; `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** SECH
- **Example:** =SECH(0) → 1
- **Tier:** V2

### SERIESSUM
- **Category:** Math and trigonometry
- **Syntax:** SERIESSUM(x, n, m, coefficients)
- **Arguments:** x — num, required; n — initial power, required; m — step between powers, required; coefficients — range or array, required (one term per value).
- **Returns:** Number
- **Semantics:** Σ coefficient_i × x^(n + (i−1)·m).
- **Errors:** `#VALUE!` for any non-numeric argument.
- **Array/spill:** coefficients is consumed as a whole.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SERIESSUM
- **Example:** =SERIESSUM(2,0,1,{1,1,1}) → 7
- **Tier:** V2

### SEQUENCE
- **Category:** Math and trigonometry
- **Syntax:** SEQUENCE(rows, [columns], [start], [step])
- **Arguments:** rows — positive integer, required; columns — optional, default 1; start — optional, default 1; step — optional, default 1. If rows is omitted, at least one other argument must be given.
- **Returns:** Array
- **Semantics:** Builds a rows × columns array of evenly spaced numbers, filled row by row.
- **Errors:** `#VALUE!` for rows or columns ≤ 0 [UNVERIFIED]; `#CALC!` for an empty result [UNVERIFIED].
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2021
- **OpenFormula:** none
- **Example:** =SEQUENCE(2,3,10,5) → {10,15,20;25,30,35}
- **Tier:** MVP

### SIGN
- **Category:** Math and trigonometry
- **Syntax:** SIGN(number)
- **Arguments:** number — num, required.
- **Returns:** Number (-1, 0 or 1)
- **Semantics:** 1 for positive, 0 for zero, -1 for negative.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SIGN
- **Example:** =SIGN(-0.5) → -1
- **Tier:** MVP

### SIN
- **Category:** Math and trigonometry
- **Syntax:** SIN(number)
- **Arguments:** number — angle in radians, required.
- **Returns:** Number
- **Semantics:** Sine of the angle.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SIN
- **Example:** =SIN(PI()/6) → 0.5
- **Tier:** V1

### SINH
- **Category:** Math and trigonometry
- **Syntax:** SINH(number)
- **Arguments:** number — num, required.
- **Returns:** Number
- **Semantics:** Hyperbolic sine, (e^x − e^−x)/2.
- **Errors:** Overflow gives `#NUM!`.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SINH
- **Example:** =SINH(1) → 1.17520119
- **Tier:** V2

### SQRT
- **Category:** Math and trigonometry
- **Syntax:** SQRT(number)
- **Arguments:** number — num ≥ 0, required.
- **Returns:** Number
- **Semantics:** Positive square root.
- **Errors:** `#NUM!` for negative numbers.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SQRT
- **Example:** =SQRT(2) → 1.41421356
- **Tier:** MVP

### SQRTPI
- **Category:** Math and trigonometry
- **Syntax:** SQRTPI(number)
- **Arguments:** number — num ≥ 0, required.
- **Returns:** Number
- **Semantics:** √(number × π).
- **Errors:** `#NUM!` for negative numbers.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SQRTPI
- **Example:** =SQRTPI(4) → 3.54490770
- **Tier:** V2

### SUBTOTAL
- **Category:** Math and trigonometry
- **Syntax:** SUBTOTAL(function_num, ref1, [ref2], …)
- **Arguments:**
  - function_num — 1–11, or 101–111 to also exclude manually hidden rows, required. The operation: 1 AVERAGE, 2 COUNT, 3 COUNTA, 4 MAX, 5 MIN, 6 PRODUCT, 7 STDEV, 8 STDEVP, 9 SUM, 10 VAR, 11 VARP.
  - ref1…ref254 — references, at least one.
- **Returns:** Number
- **Semantics:** Aggregates the references. Rows hidden by a filter are always excluded. Rows hidden manually are excluded only with codes 101–111. Other SUBTOTAL results inside the references are ignored, which prevents double counting. Hiding only affects rows of vertical ranges; hidden columns of horizontal ranges still count. The automatic Subtotal command (GRD-DAT entries) and table totals rows (GRD-TBL entries) generate this function.
- **Errors:** `#VALUE!` with 3-D references; otherwise the selected function's own errors.
- **Array/spill:** References only.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SUBTOTAL
- **Example:** With A1:A4 = 10, 20, 30, 40 and row 3 hidden manually: =SUBTOTAL(9,A1:A4) → 100 and =SUBTOTAL(109,A1:A4) → 70 (derived from the documented semantics)
- **Tier:** MVP

### SUM
- **Category:** Math and trigonometry
- **Syntax:** SUM(number1, [number2], …)
- **Arguments:** number1…number255 — numbers, references, ranges or arrays; number1 required.
- **Returns:** Number
- **Semantics:** Adds all the numbers. Inside references and arrays, text, logical values and blanks are ignored. Values typed directly as arguments are coerced (TRUE counts as 1, "3" counts as 3).
- **Errors:** Any error value in the references propagates. Text typed directly that cannot be converted gives `#VALUE!`.
- **Array/spill:** Aggregates. Accepts 3-D references (GRD-FX-013).
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SUM
- **Example:** =SUM(1,2,{3,4}) → 10
- **Tier:** MVP

### SUMIF
- **Category:** Math and trigonometry
- **Syntax:** SUMIF(range, criteria, [sum_range])
- **Arguments:**
  - range — reference, required (a computed array is not accepted, GRD-FX-031).
  - criteria — criterion, required (syntax in the file header).
  - sum_range — reference, optional, default range.
- **Returns:** Number
- **Semantics:** Adds the cells of sum_range whose matching cell in range meets the criterion. If sum_range has a different size, the summed area starts at its top-left cell and takes the shape of range.
- **Errors:** Errors in summed cells propagate. Criteria longer than 255 characters give wrong results (reference limitation).
- **Array/spill:** An array of criteria lifts, giving one result per criterion.
- **Volatile:** N (the reference lists SUMIF as volatile "depending on its arguments", when sum_range has a different size from range; see GRD-FX-035)
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SUMIF
- **Example:** With A1:A4 = 5, 15, 25, 35: =SUMIF(A1:A4,">10") → 75
- **Tier:** MVP

### SUMIFS
- **Category:** Math and trigonometry
- **Syntax:** SUMIFS(sum_range, criteria_range1, criteria1, [criteria_range2, criteria2], …)
- **Arguments:** sum_range — reference, required; criteria_range_n/criteria_n — 1 to 127 pairs. Each criteria_range must have the same shape as sum_range.
- **Returns:** Number
- **Semantics:** Adds the cells of sum_range where every criterion holds (logical AND).
- **Errors:** `#VALUE!` when a criteria_range does not have the same size as sum_range.
- **Array/spill:** An array of criteria lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 (it is not a [MS-XLSX] future function; the official category list shows a "2019" marker [UNVERIFIED reason])
- **OpenFormula:** SUMIFS
- **Example:** With A1:A4 = 100, 200, 300, 400; B1:B4 = N, S, N, S; C1:C4 = 2024, 2024, 2025, 2025: =SUMIFS(A1:A4,B1:B4,"N",C1:C4,2025) → 300
- **Tier:** MVP

### SUMPRODUCT
- **Category:** Math and trigonometry
- **Syntax:** SUMPRODUCT(array1, [array2], …)
- **Arguments:** array1…array255 — arrays or ranges of the same dimensions; array1 required.
- **Returns:** Number
- **Semantics:** Multiplies the arrays element by element and adds the products. Non-numeric entries count as 0. With a single argument, it is the sum of that array. Expressions such as `(A1:A5="x")*(B1:B5)` can be passed for conditional sums.
- **Errors:** `#VALUE!` when the arrays have different dimensions.
- **Array/spill:** Evaluates its arguments as arrays even in legacy (pre-dynamic) mode.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SUMPRODUCT
- **Example:** =SUMPRODUCT({1,2,3},{4,5,6}) → 32
- **Tier:** MVP

### SUMSQ
- **Category:** Math and trigonometry
- **Syntax:** SUMSQ(number1, [number2], …)
- **Arguments:** number1…number255 — numbers, ranges or arrays.
- **Returns:** Number
- **Semantics:** Sum of the squares of the arguments. Ranges and arrays ignore empty cells, logical values, text and errors [as stated in the reference].
- **Errors:** An error value or unconvertible text typed directly as an argument.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SUMSQ
- **Example:** =SUMSQ(3,4) → 25
- **Tier:** V1

### SUMX2MY2
- **Category:** Math and trigonometry
- **Syntax:** SUMX2MY2(array_x, array_y)
- **Arguments:** array_x, array_y — arrays or ranges with the same number of values, required.
- **Returns:** Number
- **Semantics:** Σ(x² − y²) over corresponding pairs. Pairs containing text, logical values or blanks are skipped; zeros count.
- **Errors:** `#N/A` when the arrays have different numbers of values.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SUMX2MY2
- **Example:** =SUMX2MY2({3,4},{1,2}) → 20
- **Tier:** V2

### SUMX2PY2
- **Category:** Math and trigonometry
- **Syntax:** SUMX2PY2(array_x, array_y)
- **Arguments:** As for SUMX2MY2.
- **Returns:** Number
- **Semantics:** Σ(x² + y²).
- **Errors:** `#N/A` when sizes differ.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SUMX2PY2
- **Example:** =SUMX2PY2({3,4},{1,2}) → 30
- **Tier:** V2

### SUMXMY2
- **Category:** Math and trigonometry
- **Syntax:** SUMXMY2(array_x, array_y)
- **Arguments:** As for SUMX2MY2.
- **Returns:** Number
- **Semantics:** Σ(x − y)².
- **Errors:** `#N/A` when sizes differ.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SUMXMY2
- **Example:** =SUMXMY2({3,4},{1,2}) → 8
- **Tier:** V2

### TAN
- **Category:** Math and trigonometry
- **Syntax:** TAN(number)
- **Arguments:** number — angle in radians, required.
- **Returns:** Number
- **Semantics:** Tangent of the angle.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** TAN
- **Example:** =TAN(PI()/4) → 1
- **Tier:** V1

### TANH
- **Category:** Math and trigonometry
- **Syntax:** TANH(number)
- **Arguments:** number — num, required.
- **Returns:** Number in (-1, 1)
- **Semantics:** Hyperbolic tangent.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** TANH
- **Example:** =TANH(1) → 0.761594156
- **Tier:** V2

### TRUNC
- **Category:** Math and trigonometry
- **Syntax:** TRUNC(number, [num_digits])
- **Arguments:** number — num, required; num_digits — integer, optional, default 0.
- **Returns:** Number
- **Semantics:** Removes digits beyond num_digits, without rounding. Toward zero, so TRUNC(-4.3) = -4 while INT(-4.3) = -5.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** TRUNC
- **Example:** =TRUNC(-8.97,1) → -8.9
- **Tier:** MVP

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://support.microsoft.com/en-us/excel/functions/mdeterm-function
- https://support.microsoft.com/en-us/excel/functions/minverse-function
- https://support.microsoft.com/en-us/excel/functions/mmult-function
- https://support.microsoft.com/en-us/excel/functions/mod-function
- https://support.microsoft.com/en-us/excel/functions/mround-function
- https://support.microsoft.com/en-us/excel/functions/multinomial-function
- https://support.microsoft.com/en-us/excel/functions/munit-function
- https://support.microsoft.com/en-us/excel/functions/odd-function
- https://support.microsoft.com/en-us/excel/functions/percentof-function
- https://support.microsoft.com/en-us/excel/functions/pi-function
- https://support.microsoft.com/en-us/excel/functions/power-function
- https://support.microsoft.com/en-us/excel/functions/product-function
- https://support.microsoft.com/en-us/excel/functions/quotient-function
- https://support.microsoft.com/en-us/excel/functions/radians-function
- https://support.microsoft.com/en-us/excel/functions/rand-function
- https://support.microsoft.com/en-us/excel/functions/randarray-function
- https://support.microsoft.com/en-us/excel/functions/randbetween-function
- https://support.microsoft.com/en-us/excel/functions/roman-function
- https://support.microsoft.com/en-us/excel/functions/round-function
- https://support.microsoft.com/en-us/excel/functions/rounddown-function
- https://support.microsoft.com/en-us/excel/functions/roundup-function
- https://support.microsoft.com/en-us/excel/functions/sec-function
- https://support.microsoft.com/en-us/excel/functions/sech-function
- https://support.microsoft.com/en-us/excel/functions/seriessum-function
- https://support.microsoft.com/en-us/excel/functions/sequence-function
- https://support.microsoft.com/en-us/excel/functions/sign-function
- https://support.microsoft.com/en-us/excel/functions/sin-function
- https://support.microsoft.com/en-us/excel/functions/sinh-function
- https://support.microsoft.com/en-us/excel/functions/sqrt-function
- https://support.microsoft.com/en-us/excel/functions/sqrtpi-function
- https://support.microsoft.com/en-us/excel/functions/subtotal-function
- https://support.microsoft.com/en-us/excel/functions/sum-function
- https://support.microsoft.com/en-us/excel/functions/sumif-function
- https://support.microsoft.com/en-us/excel/functions/sumifs-function
- https://support.microsoft.com/en-us/excel/functions/sumproduct-function
- https://support.microsoft.com/en-us/excel/functions/sumsq-function
- https://support.microsoft.com/en-us/excel/functions/sumx2my2-function
- https://support.microsoft.com/en-us/excel/functions/sumx2py2-function
- https://support.microsoft.com/en-us/excel/functions/sumxmy2-function
- https://support.microsoft.com/en-us/excel/functions/tan-function
- https://support.microsoft.com/en-us/excel/functions/tanh-function
- https://support.microsoft.com/en-us/excel/functions/trunc-function
