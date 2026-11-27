---
id: FN-LOGICAL
title: Logical functions
app: grid
tiers_present: [MVP, V1, V2]
related_files: [kb/10_grid/13_formula-engine.md, kb/10_grid/14_functions/dynamic-array-and-lambda.md, kb/10_grid/14_functions/math-trig-1.md, kb/10_grid/14_functions/information.md]
sources_count: 22
function_count: 19
category_total: 19
---

# Logical functions

**Official list:** "Logical functions" section of https://support.microsoft.com/en-us/excel/excel-functions-by-category (19 entries, retrieved 2026-11-16). Field conventions are in the header of `math-trig-1.md`.

LET appears in both the Math and trigonometry list and the Logical list. It therefore has an entry in `math-trig-1.md` and in this file, and the two entries describe the same function.

**LAMBDA helper rules:**
- MAP, REDUCE, SCAN, BYROW, BYCOL and MAKEARRAY take a LAMBDA as their last argument.
- A LAMBDA with an invalid form or the wrong number of parameters gives `#VALUE!` (reported as "Incorrect Parameters").
- BYROW and BYCOL give `#CALC!` when the LAMBDA returns anything other than a single value.
- The evaluation model is in GRD-FX-046.

**Example verification:** LibreOffice did not evaluate the LAMBDA-family functions, so their example results were computed by hand. All other examples were recomputed with LibreOffice.

### AND
- **Category:** Logical
- **Syntax:** AND(logical1, [logical2], …)
- **Arguments:** logical1…logical255 — logical values, or expressions, arrays or references that hold them; logical1 required.
- **Returns:** Logical
- **Semantics:** TRUE only if every logical argument is TRUE. Numbers count as TRUE when non-zero. Text and empty cells inside arrays and references are ignored.
- **Errors:** `#VALUE!` when there are no logical values at all. Errors propagate.
- **Array/spill:** Aggregates (it does not lift): AND over an array gives one result. Per-row logic needs `*` between conditions instead.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** AND
- **Example:** =AND(TRUE,1>0,{TRUE,FALSE}) → FALSE
- **Tier:** MVP

### BYCOL
- **Category:** Logical
- **Syntax:** BYCOL(array, lambda(column))
- **Arguments:** array — required; lambda — a LAMBDA with one parameter that receives each column, required.
- **Returns:** Row array (1 × number of columns)
- **Semantics:** Applies the LAMBDA to each column and collects the single-value results.
- **Errors:** `#VALUE!` for a wrong LAMBDA; `#CALC!` when no LAMBDA is given or it returns more than one value.
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =BYCOL({1,2;3,4},LAMBDA(c,SUM(c))) → {4,6}
- **Tier:** V2

### BYROW
- **Category:** Logical
- **Syntax:** BYROW(array, lambda(row))
- **Arguments:** array — required; lambda — a one-parameter LAMBDA that receives each row, required.
- **Returns:** Column array (number of rows × 1)
- **Semantics:** Applies the LAMBDA to each row.
- **Errors:** As for BYCOL.
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =BYROW({1,2;3,4},LAMBDA(r,SUM(r))) → {3;7}
- **Tier:** V2

### FALSE
- **Category:** Logical
- **Syntax:** FALSE()
- **Arguments:** none
- **Returns:** Logical
- **Semantics:** The logical value FALSE. It exists for compatibility; the literal FALSE is equivalent.
- **Errors:** none
- **Array/spill:** No arguments.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** FALSE
- **Example:** =FALSE() → FALSE
- **Tier:** MVP

### IF
- **Category:** Logical
- **Syntax:** IF(logical_test, value_if_true, [value_if_false])
- **Arguments:** logical_test — condition, required; value_if_true — any value, required; value_if_false — any value, optional. When it is omitted, a false test returns FALSE; when it is present but empty, a false test returns 0 [UNVERIFIED for the empty case].
- **Returns:** Any type
- **Semantics:** Returns value_if_true when the condition is TRUE (or a non-zero number), otherwise value_if_false. Only the chosen branch is evaluated, so an error in the other branch does not propagate. IFs can be nested to 64 levels.
- **Errors:** `#VALUE!` when logical_test is text that cannot be read as a logical value. An error in logical_test propagates.
- **Array/spill:** Lifts: an array condition gives an array of results.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IF
- **Example:** =IF(7>5,"over","ok") → "over"
- **Tier:** MVP

### IFERROR
- **Category:** Logical
- **Syntax:** IFERROR(value, value_if_error)
- **Arguments:** value — any value, required; value_if_error — any value, required. An empty cell in either argument is treated as "".
- **Returns:** Any type
- **Semantics:** Returns value unless it is any error value (#N/A, #VALUE!, #REF!, #DIV/0!, #NUM!, #NAME?, #NULL!, and the newer array errors [UNVERIFIED that #SPILL!/#CALC! are caught]), in which case it returns value_if_error.
- **Errors:** none of its own.
- **Array/spill:** Lifts element by element.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IFERROR
- **Example:** =IFERROR(1/0,"n/a") → "n/a"
- **Tier:** MVP

### IFNA
- **Category:** Logical
- **Syntax:** IFNA(value, value_if_na)
- **Arguments:** value — required; value_if_na — required. Empty cells are treated as "".
- **Returns:** Any type
- **Semantics:** Like IFERROR, but replaces only `#N/A`. All other errors pass through.
- **Errors:** none of its own.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** IFNA
- **Example:** =IFNA(MATCH(9,{1,2,3},0),"missing") → "missing"
- **Tier:** MVP

### IFS
- **Category:** Logical
- **Syntax:** IFS(logical_test1, value_if_true1, [logical_test2, value_if_true2], …)
- **Arguments:** 1 to 127 test/value pairs.
- **Returns:** Any type
- **Semantics:** Returns the value of the first test that is TRUE. A final test of TRUE acts as an "else".
- **Errors:** `#N/A` when no test is TRUE; `#VALUE!` when a test is not logical. A missing value for a test is rejected as a syntax error [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2019
- **OpenFormula:** none
- **Example:** =IFS(72>=90,"A",72>=70,"B",TRUE,"C") → "B"
- **Tier:** MVP

### LAMBDA
- **Category:** Logical
- **Syntax:** LAMBDA([parameter1, parameter2, …,] calculation)
- **Arguments:** parameter1…parameter253 — names following defined-name rules, without periods, optional; calculation — expression, required, last.
- **Returns:** A function value, or the result when it is called immediately
- **Semantics:** Defines an anonymous function. It is either called right away with arguments in trailing parentheses, or stored as a defined name and called by that name (recursion allowed). It is also used as the argument of the helper functions in this file. See GRD-FX-046.
- **Errors:** `#VALUE!` for more than 253 parameters or a wrong argument count; `#NUM!` for excessive recursion; `#CALC!` when a LAMBDA value is left uncalled in a cell.
- **Array/spill:** Parameters can receive arrays, and the result can spill.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =LAMBDA(x,y,x*y)(3,4) → 12
- **Tier:** V1

### LET
- **Category:** Logical (also listed under Math and trigonometry)
- **Syntax:** LET(name1, name_value1, calculation_or_name2, [name_value2, calculation_or_name3], …)
- **Arguments:** 1 to 126 name/value pairs followed by a final calculation. Names follow defined-name rules, so `c` and `r` are not allowed.
- **Returns:** Result of the calculation
- **Semantics:** Binds names to values for the rest of the formula. Each value is computed once. Identical to the entry in `math-trig-1.md`.
- **Errors:** Syntax error when the last argument is not a calculation.
- **Array/spill:** The result can spill.
- **Volatile:** N
- **Introduced:** Excel 2021
- **OpenFormula:** none
- **Example:** =LET(a,2,b,a+3,a*b) → 10
- **Tier:** V1

### MAKEARRAY
- **Category:** Logical
- **Syntax:** MAKEARRAY(rows, cols, lambda(row, col))
- **Arguments:** rows ≥ 1, cols ≥ 1, lambda — a two-parameter LAMBDA; all required.
- **Returns:** Array (rows × cols)
- **Semantics:** Builds an array whose element (r, c) is lambda(r, c), with 1-based indexes.
- **Errors:** `#VALUE!` for rows or cols < 1, a non-numeric size, or a wrong LAMBDA.
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =MAKEARRAY(2,3,LAMBDA(r,c,r*c)) → {1,2,3;2,4,6}
- **Tier:** V2

### MAP
- **Category:** Logical
- **Syntax:** MAP(array1, [array2, …], lambda)
- **Arguments:** array1 — required; further arrays — optional; lambda — last argument, with one parameter per array.
- **Returns:** Array shaped like array1
- **Semantics:** Applies the LAMBDA element by element, taking matching elements from each array.
- **Errors:** `#VALUE!` for a wrong LAMBDA or parameter count.
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =MAP({1,2,3},LAMBDA(v,v^2)) → {1,4,9}
- **Tier:** V2

### NOT
- **Category:** Logical
- **Syntax:** NOT(logical)
- **Arguments:** logical — a value or expression that evaluates to TRUE or FALSE, required.
- **Returns:** Logical
- **Semantics:** Reverses the logical value. A number counts as TRUE when non-zero.
- **Errors:** `#VALUE!` for text that is not a logical value.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** NOT
- **Example:** =NOT(2>1) → FALSE
- **Tier:** MVP

### OR
- **Category:** Logical
- **Syntax:** OR(logical1, [logical2], …)
- **Arguments:** logical1…logical255.
- **Returns:** Logical
- **Semantics:** TRUE if any argument is TRUE. Text and empty cells in arrays and references are ignored.
- **Errors:** `#VALUE!` when there are no logical values.
- **Array/spill:** Aggregates (it does not lift). Per-row logic needs `+` between conditions instead.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** OR
- **Example:** =OR(FALSE,2>3,{FALSE,TRUE}) → TRUE
- **Tier:** MVP

### REDUCE
- **Category:** Logical
- **Syntax:** REDUCE([initial_value], array, lambda(accumulator, value))
- **Arguments:** initial_value — optional (when omitted, the first element is the starting value); array — required; lambda — a two-parameter LAMBDA, required.
- **Returns:** Single value
- **Semantics:** Folds the array left to right, row by row, with accumulator = lambda(accumulator, value), and returns the final accumulator.
- **Errors:** `#VALUE!` for a wrong LAMBDA.
- **Array/spill:** Returns one value (the accumulator may itself be an array [UNVERIFIED]).
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =REDUCE(0,{1,2,3,4},LAMBDA(a,v,a+v)) → 10
- **Tier:** V2

### SCAN
- **Category:** Logical
- **Syntax:** SCAN([initial_value], array, lambda(accumulator, value))
- **Arguments:** As for REDUCE. Use "" as initial_value when working with text.
- **Returns:** Array shaped like array
- **Semantics:** Like REDUCE, but returns every intermediate accumulator value (a running total).
- **Errors:** `#VALUE!` for a wrong LAMBDA.
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2024
- **OpenFormula:** none
- **Example:** =SCAN(0,{1,2,3,4},LAMBDA(a,v,a+v)) → {1,3,6,10}
- **Tier:** V2

### SWITCH
- **Category:** Logical
- **Syntax:** SWITCH(expression, value1, result1, [value2, result2], …, [default])
- **Arguments:** expression — required; 1 to 126 value/result pairs; default — optional unpaired last argument.
- **Returns:** Any type
- **Semantics:** Compares expression with each value in turn and returns the result of the first match. Otherwise it returns default.
- **Errors:** `#N/A` when nothing matches and there is no default.
- **Array/spill:** expression lifts.
- **Volatile:** N
- **Introduced:** Excel 2016
- **OpenFormula:** none
- **Example:** =SWITCH(3,1,"Mon",2,"Tue",3,"Wed","?") → "Wed"
- **Tier:** MVP

### TRUE
- **Category:** Logical
- **Syntax:** TRUE()
- **Arguments:** none
- **Returns:** Logical
- **Semantics:** The logical value TRUE. It exists for compatibility; the literal TRUE is equivalent.
- **Errors:** none
- **Array/spill:** No arguments.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** TRUE
- **Example:** =TRUE() → TRUE
- **Tier:** MVP

### XOR
- **Category:** Logical
- **Syntax:** XOR(logical1, [logical2], …)
- **Arguments:** logical1…logical254.
- **Returns:** Logical
- **Semantics:** TRUE when an odd number of the arguments are TRUE. Text and empty cells in arrays and references are ignored.
- **Errors:** `#VALUE!` when there are no logical values.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** XOR
- **Example:** =XOR(TRUE,TRUE,TRUE) → TRUE
- **Tier:** V1

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://support.microsoft.com/en-us/excel/functions/and-function
- https://support.microsoft.com/en-us/excel/functions/bycol-function
- https://support.microsoft.com/en-us/excel/functions/byrow-function
- https://support.microsoft.com/en-us/excel/functions/false-function
- https://support.microsoft.com/en-us/excel/functions/if-function
- https://support.microsoft.com/en-us/excel/functions/iferror-function
- https://support.microsoft.com/en-us/excel/functions/ifna-function
- https://support.microsoft.com/en-us/excel/functions/ifs-function
- https://support.microsoft.com/en-us/excel/functions/lambda-function
- https://support.microsoft.com/en-us/excel/functions/let-function
- https://support.microsoft.com/en-us/excel/functions/makearray-function
- https://support.microsoft.com/en-us/excel/functions/map-function
- https://support.microsoft.com/en-us/excel/functions/not-function
- https://support.microsoft.com/en-us/excel/functions/or-function
- https://support.microsoft.com/en-us/excel/functions/reduce-function
- https://support.microsoft.com/en-us/excel/functions/scan-function
- https://support.microsoft.com/en-us/excel/functions/switch-function
- https://support.microsoft.com/en-us/excel/functions/true-function
- https://support.microsoft.com/en-us/excel/functions/xor-function
