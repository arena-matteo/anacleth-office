---
id: FN-MATH-1
title: Math and trigonometry functions, part 1 (ABS – LOG10)
app: grid
tiers_present: [MVP, V1, V2]
related_files: [kb/10_grid/14_functions/math-trig-2.md, kb/10_grid/13_formula-engine.md, kb/10_grid/14_functions/dynamic-array-and-lambda.md]
sources_count: 44
function_count: 41
category_total: 83
---

# Math and trigonometry functions, part 1 of 2

**Official list:** "Math and trigonometry functions" section of https://support.microsoft.com/en-us/excel/excel-functions-by-category, retrieved 2026-11-16. It has **83** entries. This part covers entries 1–41 in alphabetical order; `math-trig-2.md` covers entries 42–83.

**Conventions for every entry in the function files:**
- The **Introduced** field uses the version marker in the official list. Where there is no marker, a function that is a "future function" in [MS-XLSX] §2.2.3 (stored with `_xlfn.`) is labelled "Excel 2010 or later (no marker in list)". Any other function is labelled "Excel 2007 or earlier".
- The **OpenFormula** field names the function in OASIS OpenFormula (ODF 1.3 Part 4) when the same name exists there. Otherwise it says "none".
- **Example** results were recomputed with a headless LibreOffice recalculation on 2026-11-16 unless marked otherwise. Long decimals are shown to 9 significant digits.
- **General error rules**, which apply unless an entry says otherwise:
  - An argument that is an error value returns that error.
  - Text that cannot be converted to a number gives `#VALUE!` (GRD-FX-008).
  - Inside ranges and arrays, aggregate functions ignore text, logical values and blanks.
- In the **Array/spill** field, "lifts" means that an array passed where a single value is expected produces an array of results, which spills (GRD-FX-031).
- In the **Arguments** field, "num" means a number, or a value that can be coerced to one.

### ABS
- **Category:** Math and trigonometry
- **Syntax:** ABS(number)
- **Arguments:** number — num, required.
- **Returns:** Number
- **Semantics:** Gives the magnitude of the number with its sign removed.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ABS
- **Example:** =ABS(-7.25) → 7.25
- **Tier:** MVP

### ACOS
- **Category:** Math and trigonometry
- **Syntax:** ACOS(number)
- **Arguments:** number — num in [-1, 1], required.
- **Returns:** Number (radians, 0 to π)
- **Semantics:** Inverse cosine: the angle whose cosine is the argument.
- **Errors:** `#NUM!` if number < -1 or > 1.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ACOS
- **Example:** =ACOS(0.5) → 1.04719755
- **Tier:** V1

### ACOSH
- **Category:** Math and trigonometry
- **Syntax:** ACOSH(number)
- **Arguments:** number — num ≥ 1, required.
- **Returns:** Number
- **Semantics:** Inverse hyperbolic cosine.
- **Errors:** `#NUM!` if number < 1.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ACOSH
- **Example:** =ACOSH(2) → 1.31695790
- **Tier:** V2

### ACOT
- **Category:** Math and trigonometry
- **Syntax:** ACOT(number)
- **Arguments:** number — num, required.
- **Returns:** Number (radians, 0 to π)
- **Semantics:** Principal value of the inverse cotangent.
- **Errors:** `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** ACOT
- **Example:** =ACOT(1) → 0.785398163
- **Tier:** V2

### ACOTH
- **Category:** Math and trigonometry
- **Syntax:** ACOTH(number)
- **Arguments:** number — num with |number| > 1, required.
- **Returns:** Number
- **Semantics:** Inverse hyperbolic cotangent.
- **Errors:** `#NUM!` when |number| ≤ 1 (the reference text names both `#NUM!` and `#VALUE!` for out-of-range input; `#NUM!` is expected [UNVERIFIED which one is raised for |number| < 1]).
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** ACOTH
- **Example:** =ACOTH(3) → 0.346573590
- **Tier:** V2

### AGGREGATE
- **Category:** Math and trigonometry
- **Syntax:** Reference form AGGREGATE(function_num, options, ref1, [ref2], …); array form AGGREGATE(function_num, options, array, [k])
- **Arguments:**
  - function_num — integer 1–19, required. Selects the operation: 1 AVERAGE, 2 COUNT, 3 COUNTA, 4 MAX, 5 MIN, 6 PRODUCT, 7 STDEV.S, 8 STDEV.P, 9 SUM, 10 VAR.S, 11 VAR.P, 12 MEDIAN, 13 MODE.SNGL, 14 LARGE, 15 SMALL, 16 PERCENTILE.INC, 17 QUARTILE.INC, 18 PERCENTILE.EXC, 19 QUARTILE.EXC.
  - options — integer 0–7, required. What to skip: 0 or omitted = nested SUBTOTAL/AGGREGATE; 1 = those plus hidden rows; 2 = those plus errors; 3 = those plus hidden rows and errors; 4 = nothing; 5 = hidden rows; 6 = errors; 7 = hidden rows and errors.
  - ref1…ref253 — references, required for functions 1–13.
  - array, k — required for functions 14–19.
- **Returns:** Number
- **Semantics:** Applies the chosen aggregate, optionally skipping hidden rows, error values and nested subtotals. Hidden-row skipping applies to rows of vertical ranges only, so hiding columns has no effect.
- **Errors:** `#VALUE!` if a function that needs k gets none; `#VALUE!` with 3-D references. Otherwise the selected function's own errors apply.
- **Array/spill:** Functions 14–19 accept computed arrays, but hidden-row skipping does not apply to computed arrays.
- **Volatile:** N
- **Introduced:** Excel 2010 or later (no marker in list)
- **OpenFormula:** none
- **Example:** With A1:A3 = 4, #DIV/0!, 6: =AGGREGATE(9,6,A1:A3) → 10 (derived from the documented semantics; not machine-checked)
- **Tier:** V1

### ARABIC
- **Category:** Math and trigonometry
- **Syntax:** ARABIC(text)
- **Arguments:** text — text holding a Roman numeral, required. At most 255 characters; case is ignored; surrounding spaces are ignored; a leading minus sign is allowed.
- **Returns:** Number
- **Semantics:** Converts a Roman numeral to its numeric value. "" gives 0. The inverse of ROMAN.
- **Errors:** `#VALUE!` for numbers, dates, or text that is not a valid Roman numeral.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010 or later (no marker in list)
- **OpenFormula:** ARABIC
- **Example:** =ARABIC("MCMXCIV") → 1994
- **Tier:** V2

### ASIN
- **Category:** Math and trigonometry
- **Syntax:** ASIN(number)
- **Arguments:** number — num in [-1, 1], required.
- **Returns:** Number (radians, -π/2 to π/2)
- **Semantics:** Inverse sine.
- **Errors:** `#NUM!` outside [-1, 1].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ASIN
- **Example:** =ASIN(1) → 1.57079633
- **Tier:** V1

### ASINH
- **Category:** Math and trigonometry
- **Syntax:** ASINH(number)
- **Arguments:** number — num, required.
- **Returns:** Number
- **Semantics:** Inverse hyperbolic sine.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ASINH
- **Example:** =ASINH(1) → 0.881373587
- **Tier:** V2

### ATAN
- **Category:** Math and trigonometry
- **Syntax:** ATAN(number)
- **Arguments:** number — num, required.
- **Returns:** Number (radians, -π/2 to π/2)
- **Semantics:** Inverse tangent.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ATAN
- **Example:** =ATAN(0.5) → 0.463647609
- **Tier:** V1

### ATAN2
- **Category:** Math and trigonometry
- **Syntax:** ATAN2(x_num, y_num)
- **Arguments:** x_num — num, required; y_num — num, required. The x coordinate comes first, which is the reverse of many programming libraries.
- **Returns:** Number (radians, in (-π, π])
- **Semantics:** Angle from the positive x-axis to the point (x_num, y_num). Positive results are counter-clockwise.
- **Errors:** `#DIV/0!` when both coordinates are 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ATAN2
- **Example:** =ATAN2(-1,1) → 2.35619449
- **Tier:** V1

### ATANH
- **Category:** Math and trigonometry
- **Syntax:** ATANH(number)
- **Arguments:** number — num strictly between -1 and 1, required.
- **Returns:** Number
- **Semantics:** Inverse hyperbolic tangent.
- **Errors:** `#NUM!` when number ≤ -1 or ≥ 1.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ATANH
- **Example:** =ATANH(0.5) → 0.549306144
- **Tier:** V2

### BASE
- **Category:** Math and trigonometry
- **Syntax:** BASE(number, radix, [min_length])
- **Arguments:**
  - number — integer ≥ 0 and < 2^53, required.
  - radix — integer 2–36, required.
  - min_length — integer 0–255, optional; the result is padded with leading zeros up to this length.
  - Non-integer values are truncated.
- **Returns:** Text
- **Semantics:** Writes the number in the given base, using digits 0–9 then letters A–Z.
- **Errors:** `#NUM!` when any argument is out of range; `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** BASE
- **Example:** =BASE(255,16,4) → "00FF"
- **Tier:** V2

### CEILING
- **Category:** Math and trigonometry
- **Syntax:** CEILING(number, significance)
- **Arguments:** number — num, required; significance — num, required.
- **Returns:** Number
- **Semantics:** Rounds away from zero to a multiple of significance. A number that is already a multiple is unchanged. With a negative number and a negative significance, it rounds away from zero (down). With a negative number and a positive significance, it rounds toward zero (up).
- **Errors:** `#VALUE!` for non-numeric arguments. A positive number with a negative significance gives `#NUM!` [UNVERIFIED in current versions].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** CEILING (OpenFormula adds an optional mode argument)
- **Example:** =CEILING(7.12,0.25) → 7.25
- **Tier:** MVP

### CEILING.MATH
- **Category:** Math and trigonometry
- **Syntax:** CEILING.MATH(number, [significance], [mode])
- **Arguments:**
  - number — num, required.
  - significance — num, optional; default 1 for positive numbers and -1 for negative numbers.
  - mode — num, optional; when non-zero, negative numbers are rounded away from zero.
- **Returns:** Number
- **Semantics:** Rounds up to the nearest multiple of |significance|. By default, negative numbers round toward zero; with mode ≠ 0 they round away from zero. Mode has no effect on positive numbers.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** none (OpenFormula CEILING with mode is the closest)
- **Example:** =CEILING.MATH(-5.5,2,1) → -6
- **Tier:** MVP

### CEILING.PRECISE
- **Category:** Math and trigonometry
- **Syntax:** CEILING.PRECISE(number, [significance])
- **Arguments:** number — num, required; significance — num, optional, default 1. Only its absolute value is used.
- **Returns:** Number
- **Semantics:** Mathematical ceiling to a multiple of |significance|, whatever the signs. A zero number or zero significance gives 0.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010 or later (no marker in list)
- **OpenFormula:** none
- **Example:** =CEILING.PRECISE(-5.5,2) → -4
- **Tier:** V2

### COMBIN
- **Category:** Math and trigonometry
- **Syntax:** COMBIN(number, number_chosen)
- **Arguments:** number — num, required; number_chosen — num, required. Both are truncated to integers.
- **Returns:** Number
- **Semantics:** Number of ways to choose number_chosen items from number items when order does not matter: n! / (k!(n−k)!).
- **Errors:** `#NUM!` if number < 0, number_chosen < 0, or number < number_chosen; `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** COMBIN
- **Example:** =COMBIN(10,3) → 120
- **Tier:** V1

### COMBINA
- **Category:** Math and trigonometry
- **Syntax:** COMBINA(number, number_chosen)
- **Arguments:** number — num ≥ 0 and ≥ number_chosen, required; number_chosen — num ≥ 0, required. Both are truncated.
- **Returns:** Number
- **Semantics:** Combinations with repetition: COMBIN(number + number_chosen − 1, number_chosen).
- **Errors:** `#NUM!` when out of constraints; `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** COMBINA
- **Example:** =COMBINA(3,2) → 6
- **Tier:** V2

### COS
- **Category:** Math and trigonometry
- **Syntax:** COS(number)
- **Arguments:** number — angle in radians, required.
- **Returns:** Number
- **Semantics:** Cosine of the angle. To use degrees, convert with RADIANS or multiply by PI()/180.
- **Errors:** General rules only. Very large arguments give `#NUM!` [UNVERIFIED limit].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** COS
- **Example:** =COS(PI()/3) → 0.5
- **Tier:** V1

### COSH
- **Category:** Math and trigonometry
- **Syntax:** COSH(number)
- **Arguments:** number — num, required.
- **Returns:** Number
- **Semantics:** Hyperbolic cosine, (e^x + e^−x)/2.
- **Errors:** Overflow gives `#NUM!`.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** COSH
- **Example:** =COSH(1) → 1.54308063
- **Tier:** V2

### COT
- **Category:** Math and trigonometry
- **Syntax:** COT(number)
- **Arguments:** number — angle in radians with |number| < 2^27, required.
- **Returns:** Number
- **Semantics:** Cotangent, 1/TAN(number).
- **Errors:** `#NUM!` if |number| ≥ 2^27; `#DIV/0!` for 0; `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** COT
- **Example:** =COT(1) → 0.642092616
- **Tier:** V2

### COTH
- **Category:** Math and trigonometry
- **Syntax:** COTH(number)
- **Arguments:** number — num with |number| < 2^27, required.
- **Returns:** Number
- **Semantics:** Hyperbolic cotangent.
- **Errors:** `#NUM!` if out of range; `#VALUE!` for non-numeric input. COTH(0) gives `#DIV/0!` [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** COTH
- **Example:** =COTH(1) → 1.31303529
- **Tier:** V2

### CSC
- **Category:** Math and trigonometry
- **Syntax:** CSC(number)
- **Arguments:** number — angle in radians with |number| < 2^27, required.
- **Returns:** Number
- **Semantics:** Cosecant, 1/SIN(number).
- **Errors:** `#NUM!` if out of range; `#VALUE!` for non-numeric input. CSC(0) gives `#DIV/0!` [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** CSC
- **Example:** =CSC(1) → 1.18839511
- **Tier:** V2

### CSCH
- **Category:** Math and trigonometry
- **Syntax:** CSCH(number)
- **Arguments:** number — num with |number| < 2^27, required.
- **Returns:** Number
- **Semantics:** Hyperbolic cosecant, 1/SINH(number).
- **Errors:** `#NUM!` if out of range; `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** CSCH
- **Example:** =CSCH(1) → 0.850918128
- **Tier:** V2

### DECIMAL
- **Category:** Math and trigonometry
- **Syntax:** DECIMAL(text, radix)
- **Arguments:** text — up to 255 characters, digits valid for the radix, case-insensitive, required; radix — integer 2–36, required.
- **Returns:** Number
- **Semantics:** Converts a number written in the given base to a decimal value. The inverse of BASE. Results at or above 2^53 may lose precision.
- **Errors:** `#NUM!` or `#VALUE!` when arguments are out of constraints.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** DECIMAL
- **Example:** =DECIMAL("ZZ",36) → 1295
- **Tier:** V2

### DEGREES
- **Category:** Math and trigonometry
- **Syntax:** DEGREES(angle)
- **Arguments:** angle — radians, required.
- **Returns:** Number
- **Semantics:** angle × 180/π.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DEGREES
- **Example:** =DEGREES(PI()/4) → 45
- **Tier:** V1

### EVEN
- **Category:** Math and trigonometry
- **Syntax:** EVEN(number)
- **Arguments:** number — num, required.
- **Returns:** Number
- **Semantics:** Rounds away from zero to the nearest even integer. Even integers are unchanged.
- **Errors:** `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** EVEN
- **Example:** =EVEN(-2.3) → -4
- **Tier:** V1

### EXP
- **Category:** Math and trigonometry
- **Syntax:** EXP(number)
- **Arguments:** number — num, required.
- **Returns:** Number
- **Semantics:** e raised to the power number. The inverse of LN.
- **Errors:** Overflow (number above about 709.78) gives `#NUM!`.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** EXP
- **Example:** =EXP(1.5) → 4.48168907
- **Tier:** MVP

### FACT
- **Category:** Math and trigonometry
- **Syntax:** FACT(number)
- **Arguments:** number — num ≥ 0, required; truncated to an integer.
- **Returns:** Number
- **Semantics:** n! = 1×2×…×n, with FACT(0) = 1.
- **Errors:** `#NUM!` for negative numbers or when the result overflows (n > 170).
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** FACT
- **Example:** =FACT(6) → 720
- **Tier:** V1

### FACTDOUBLE
- **Category:** Math and trigonometry
- **Syntax:** FACTDOUBLE(number)
- **Arguments:** number — num ≥ 0, required; truncated to an integer.
- **Returns:** Number
- **Semantics:** Double factorial n!!: the product of every second integer from n down to 2 (even n) or 1 (odd n).
- **Errors:** `#NUM!` for negative input; `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** FACTDOUBLE
- **Example:** =FACTDOUBLE(9) → 945
- **Tier:** V2

### FLOOR
- **Category:** Math and trigonometry
- **Syntax:** FLOOR(number, significance)
- **Arguments:** number — num, required; significance — num, required.
- **Returns:** Number
- **Semantics:** Rounds a positive number down (toward zero) to a multiple of significance. A negative number rounds down, away from zero.
- **Errors:** `#NUM!` when number is positive and significance is negative; `#VALUE!` for non-numeric input. Zero significance gives `#DIV/0!` [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** FLOOR (OpenFormula adds an optional mode argument)
- **Example:** =FLOOR(17.8,5) → 15
- **Tier:** MVP

### FLOOR.MATH
- **Category:** Math and trigonometry
- **Syntax:** FLOOR.MATH(number, [significance], [mode])
- **Arguments:** number — num, required; significance — num, optional, default 1; mode — num, optional. When mode is non-zero, negative numbers round toward zero.
- **Returns:** Number
- **Semantics:** Rounds down to a multiple of |significance|. By default, negative numbers round away from zero.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** none
- **Example:** =FLOOR.MATH(-5.5,2,1) → -4
- **Tier:** MVP

### FLOOR.PRECISE
- **Category:** Math and trigonometry
- **Syntax:** FLOOR.PRECISE(number, [significance])
- **Arguments:** number — num, required; significance — num, optional, default 1. Only its absolute value is used.
- **Returns:** Number
- **Semantics:** Mathematical floor to a multiple of |significance|, whatever the signs. A zero number or zero significance gives 0.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010 or later (no marker in list)
- **OpenFormula:** none
- **Example:** =FLOOR.PRECISE(-5.5,2) → -6
- **Tier:** V2

### GCD
- **Category:** Math and trigonometry
- **Syntax:** GCD(number1, [number2], …)
- **Arguments:** number1…number255 — num ≥ 0; non-integers are truncated; 1 to 255 arguments.
- **Returns:** Number
- **Semantics:** Greatest common divisor of all arguments. GCD(n, 0) = n.
- **Errors:** `#NUM!` for any negative value or any value ≥ 2^53; `#VALUE!` for non-numeric input.
- **Array/spill:** Ranges and arrays are aggregated, not lifted.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** GCD
- **Example:** =GCD(48,180) → 12
- **Tier:** V1

### INT
- **Category:** Math and trigonometry
- **Syntax:** INT(number)
- **Arguments:** number — num, required.
- **Returns:** Number
- **Semantics:** Largest integer ≤ number. Negative values round away from zero, unlike TRUNC.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** INT
- **Example:** =INT(-3.2) → -4
- **Tier:** MVP

### ISO.CEILING
- **Category:** Math and trigonometry
- **Syntax:** ISO.CEILING(number, [significance])
- **Arguments:** number — num, required; significance — num, optional, default 1. Only its absolute value is used.
- **Returns:** Number
- **Semantics:** Same result as CEILING.PRECISE: rounds up to a multiple of |significance|. A zero number or zero significance gives 0.
- **Errors:** General rules only.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013 (stored without `_xlfn.` per [MS-XLSX] grammar [UNVERIFIED])
- **OpenFormula:** none
- **Example:** =ISO.CEILING(-5.5,2) → -4
- **Tier:** V2

### LCM
- **Category:** Math and trigonometry
- **Syntax:** LCM(number1, [number2], …)
- **Arguments:** number1…number255 — num ≥ 0, truncated.
- **Returns:** Number
- **Semantics:** Least common multiple of all arguments.
- **Errors:** `#NUM!` for a negative value or a result ≥ 2^53; `#VALUE!` for non-numeric input.
- **Array/spill:** Ranges and arrays are aggregated.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** LCM
- **Example:** =LCM(4,6,10) → 60
- **Tier:** V1

### LET
- **Category:** Math and trigonometry
- **Syntax:** LET(name1, name_value1, calculation_or_name2, [name_value2, calculation_or_name3], …)
- **Arguments:**
  - name1…name126 — identifiers following defined-name rules (GRD-FX-014); a name may not look like a cell reference, so `c` and `r` are not allowed.
  - name_value — any value, reference or array.
  - The last argument is the calculation and is required. LET takes between 1 and 126 name/value pairs.
- **Returns:** Result of the final calculation (any type)
- **Semantics:** Evaluates each value once, binds it to its name for the rest of the formula, and returns the final expression. Later values may use earlier names. See GRD-FX-046.
- **Errors:** Syntax error if the last argument is a name and not a calculation. Errors inside values propagate only if they are used [UNVERIFIED lazy evaluation].
- **Array/spill:** Values may be arrays. The final result spills if it is an array.
- **Volatile:** N
- **Introduced:** Excel 2021
- **OpenFormula:** none
- **Example:** =LET(r,3,PI()*r^2) → 28.2743339
- **Tier:** V1

### LN
- **Category:** Math and trigonometry
- **Syntax:** LN(number)
- **Arguments:** number — num > 0, required.
- **Returns:** Number
- **Semantics:** Natural logarithm. The inverse of EXP.
- **Errors:** `#NUM!` for number ≤ 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** LN
- **Example:** =LN(100) → 4.60517019
- **Tier:** MVP

### LOG
- **Category:** Math and trigonometry
- **Syntax:** LOG(number, [base])
- **Arguments:** number — num > 0, required; base — num > 0 and ≠ 1, optional, default 10.
- **Returns:** Number
- **Semantics:** Logarithm of number to the given base.
- **Errors:** `#NUM!` for number ≤ 0 or base ≤ 0; `#DIV/0!` when base = 1.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** LOG
- **Example:** =LOG(81,3) → 4
- **Tier:** MVP

### LOG10
- **Category:** Math and trigonometry
- **Syntax:** LOG10(number)
- **Arguments:** number — num > 0, required.
- **Returns:** Number
- **Semantics:** Base-10 logarithm.
- **Errors:** `#NUM!` for number ≤ 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** LOG10
- **Example:** =LOG10(0.001) → -3
- **Tier:** MVP

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://support.microsoft.com/en-us/excel/functions/abs-function
- https://support.microsoft.com/en-us/excel/functions/acos-function
- https://support.microsoft.com/en-us/excel/functions/acosh-function
- https://support.microsoft.com/en-us/excel/functions/acot-function
- https://support.microsoft.com/en-us/excel/functions/acoth-function
- https://support.microsoft.com/en-us/excel/functions/aggregate-function
- https://support.microsoft.com/en-us/excel/functions/arabic-function
- https://support.microsoft.com/en-us/excel/functions/asin-function
- https://support.microsoft.com/en-us/excel/functions/asinh-function
- https://support.microsoft.com/en-us/excel/functions/atan-function
- https://support.microsoft.com/en-us/excel/functions/atan2-function
- https://support.microsoft.com/en-us/excel/functions/atanh-function
- https://support.microsoft.com/en-us/excel/functions/base-function
- https://support.microsoft.com/en-us/excel/functions/ceiling-function
- https://support.microsoft.com/en-us/excel/functions/ceiling-math-function
- https://support.microsoft.com/en-us/excel/functions/ceiling-precise-function
- https://support.microsoft.com/en-us/excel/functions/combin-function
- https://support.microsoft.com/en-us/excel/functions/combina-function
- https://support.microsoft.com/en-us/excel/functions/cos-function
- https://support.microsoft.com/en-us/excel/functions/cosh-function
- https://support.microsoft.com/en-us/excel/functions/cot-function
- https://support.microsoft.com/en-us/excel/functions/coth-function
- https://support.microsoft.com/en-us/excel/functions/csc-function
- https://support.microsoft.com/en-us/excel/functions/csch-function
- https://support.microsoft.com/en-us/excel/functions/decimal-function
- https://support.microsoft.com/en-us/excel/functions/degrees-function
- https://support.microsoft.com/en-us/excel/functions/even-function
- https://support.microsoft.com/en-us/excel/functions/exp-function
- https://support.microsoft.com/en-us/excel/functions/fact-function
- https://support.microsoft.com/en-us/excel/functions/factdouble-function
- https://support.microsoft.com/en-us/excel/functions/floor-function
- https://support.microsoft.com/en-us/excel/functions/floor-math-function
- https://support.microsoft.com/en-us/excel/functions/floor-precise-function
- https://support.microsoft.com/en-us/excel/functions/gcd-function
- https://support.microsoft.com/en-us/excel/functions/int-function
- https://support.microsoft.com/en-us/excel/functions/iso-ceiling-function
- https://support.microsoft.com/en-us/excel/functions/lcm-function
- https://support.microsoft.com/en-us/excel/functions/let-function
- https://support.microsoft.com/en-us/excel/functions/ln-function
- https://support.microsoft.com/en-us/excel/functions/log-function
- https://support.microsoft.com/en-us/excel/functions/log10-function
