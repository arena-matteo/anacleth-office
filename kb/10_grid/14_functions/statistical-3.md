---
id: FN-STAT-3
title: Statistical functions, part 3 (PERCENTRANK.EXC – Z.TEST)
app: grid
tiers_present: [MVP, V1, V2]
related_files: [kb/10_grid/14_functions/statistical-1.md, kb/10_grid/14_functions/statistical-2.md, kb/10_grid/14_functions/compatibility.md]
sources_count: 39
function_count: 36
category_total: 111
---

# Statistical functions, part 3 of 3

**Official list:** "Statistical functions" section of https://support.microsoft.com/en-us/excel/excel-functions-by-category (111 entries, retrieved 2026-11-16). This part covers entries 76–111. Field conventions are in the header of `math-trig-1.md`. The shared statistical rules are in the header of `statistical-1.md`.

### PERCENTRANK.EXC
- **Category:** Statistical
- **Syntax:** PERCENTRANK.EXC(array, x, [significance])
- **Arguments:** array — numbers, required; x — value to rank, required; significance — number of significant digits, optional, default 3, must be ≥ 1.
- **Returns:** Number in (0, 1)
- **Semantics:** Rank of x as a fraction exclusive of 0 and 1: position/(n+1). Values between data points are interpolated. The result is truncated to the requested digits [UNVERIFIED truncation vs rounding].
- **Errors:** `#NUM!` for an empty array or significance < 1. x outside the data range gives `#N/A` [UNVERIFIED].
- **Array/spill:** x lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none
- **Example:** =PERCENTRANK.EXC({1,2,3,4,5,6,7,8,9},3) → 0.3
- **Tier:** V2

### PERCENTRANK.INC
- **Category:** Statistical
- **Syntax:** PERCENTRANK.INC(array, x, [significance])
- **Arguments:** As for PERCENTRANK.EXC.
- **Returns:** Number in [0, 1]
- **Semantics:** Rank of x as a fraction inclusive of 0 and 1: (count below x)/(n−1), with interpolation.
- **Errors:** `#NUM!` for an empty array or significance < 1. x outside the data range gives `#N/A` [UNVERIFIED].
- **Array/spill:** x lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: PERCENTRANK)
- **Example:** =PERCENTRANK.INC({1,2,3,4,5,6,7,8,9},3) → 0.25
- **Tier:** V1

### PERMUT
- **Category:** Statistical
- **Syntax:** PERMUT(number, number_chosen)
- **Arguments:** number > 0 and number_chosen ≥ 0, both truncated, with number ≥ number_chosen.
- **Returns:** Number
- **Semantics:** Ordered arrangements: n!/(n−k)!.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when the constraints are violated.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** PERMUT
- **Example:** =PERMUT(5,2) → 20
- **Tier:** V2

### PERMUTATIONA
- **Category:** Statistical
- **Syntax:** PERMUTATIONA(number, number_chosen)
- **Arguments:** number ≥ 0 and number_chosen ≥ 0, both truncated.
- **Returns:** Number
- **Semantics:** Arrangements with repetition: n^k.
- **Errors:** `#NUM!` for invalid combinations (for example number = 0 with number_chosen > 0); `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** PERMUTATIONA
- **Example:** =PERMUTATIONA(3,2) → 9
- **Tier:** V2

### PHI
- **Category:** Statistical
- **Syntax:** PHI(x)
- **Arguments:** x — num, required.
- **Returns:** Number
- **Semantics:** Standard normal density at x: e^(−x²/2)/√(2π).
- **Errors:** `#NUM!` for an invalid number; `#VALUE!` for a non-numeric type.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** PHI
- **Example:** =PHI(0) → 0.398942280
- **Tier:** V2

### POISSON.DIST
- **Category:** Statistical
- **Syntax:** POISSON.DIST(x, mean, cumulative)
- **Arguments:** x ≥ 0, truncated; mean ≥ 0; cumulative — logical.
- **Returns:** Number
- **Semantics:** Poisson probability of exactly x events (mass), or of 0 to x events (cumulative).
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for x < 0 or mean < 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: POISSON)
- **Example:** =POISSON.DIST(2,3,FALSE) → 0.224041808
- **Tier:** V2

### PROB
- **Category:** Statistical
- **Syntax:** PROB(x_range, prob_range, [lower_limit], [upper_limit])
- **Arguments:** x_range — values, required; prob_range — matching probabilities in (0, 1] that sum to 1, required; lower_limit — optional; upper_limit — optional (when omitted, the probability of exactly lower_limit is returned).
- **Returns:** Number
- **Semantics:** Sums the probabilities of the x values in [lower_limit, upper_limit].
- **Errors:** `#NUM!` for any probability ≤ 0 or > 1, or a sum ≠ 1; `#N/A` when the ranges differ in size.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** PROB
- **Example:** =PROB({1,2,3,4},{0.1,0.2,0.3,0.4},2,3) → 0.5
- **Tier:** V2

### QUARTILE.EXC
- **Category:** Statistical
- **Syntax:** QUARTILE.EXC(array, quart)
- **Arguments:** array — numbers, required; quart — 1, 2 or 3 (truncated), required.
- **Returns:** Number
- **Semantics:** Quartile using the exclusive percentile method, PERCENTILE.EXC(array, quart/4).
- **Errors:** `#NUM!` for an empty array or quart ≤ 0 or ≥ 4.
- **Array/spill:** quart lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none
- **Example:** =QUARTILE.EXC({1,2,3,4,5,6,7,8,9},1) → 2.5
- **Tier:** V2

### QUARTILE.INC
- **Category:** Statistical
- **Syntax:** QUARTILE.INC(array, quart)
- **Arguments:** array — numbers, required; quart — 0 to 4 (truncated), required: 0 minimum, 1 first quartile, 2 median, 3 third quartile, 4 maximum.
- **Returns:** Number
- **Semantics:** PERCENTILE.INC(array, quart/4).
- **Errors:** `#NUM!` for an empty array or quart < 0 or > 4.
- **Array/spill:** quart lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: QUARTILE)
- **Example:** =QUARTILE.INC({1,2,3,4,5,6,7,8,9},1) → 3
- **Tier:** V1

### RANK.AVG
- **Category:** Statistical
- **Syntax:** RANK.AVG(number, ref, [order])
- **Arguments:** number — value to rank, required; ref — numbers (non-numeric entries are ignored), required; order — optional: 0 or omitted = descending, non-zero = ascending.
- **Returns:** Number
- **Semantics:** Rank of number in ref. Tied values receive the average of the positions they occupy.
- **Errors:** `#N/A` when number is not in ref [UNVERIFIED].
- **Array/spill:** number lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none
- **Example:** =RANK.AVG(4,{2,4,4,4,5,5,7,9}) → 6
- **Tier:** V1

### RANK.EQ
- **Category:** Statistical
- **Syntax:** RANK.EQ(number, ref, [order])
- **Arguments:** As for RANK.AVG.
- **Returns:** Number
- **Semantics:** Rank of number. Tied values share the best (top) rank, and the following ranks are skipped.
- **Errors:** `#N/A` when number is not in ref [UNVERIFIED].
- **Array/spill:** number lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: RANK)
- **Example:** =RANK.EQ(4,{2,4,4,4,5,5,7,9}) → 5
- **Tier:** MVP

### RSQ
- **Category:** Statistical
- **Syntax:** RSQ(known_y's, known_x's)
- **Arguments:** known_y's, known_x's — the same number of values, required.
- **Returns:** Number in [0, 1]
- **Semantics:** Square of the Pearson correlation (coefficient of determination of a linear fit).
- **Errors:** `#N/A` for empty or unequal sets; `#DIV/0!` when there is only one point or zero variance.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** RSQ
- **Example:** =RSQ({2,4,5,9},{1,2,3,4}) → 0.930769231
- **Tier:** V1

### SKEW
- **Category:** Statistical
- **Syntax:** SKEW(number1, [number2], …)
- **Arguments:** number1…number255.
- **Returns:** Number
- **Semantics:** Sample skewness with the bias-corrected formula n/((n−1)(n−2))·Σ((x−x̄)/s)³.
- **Errors:** `#DIV/0!` with fewer than three values or a zero standard deviation.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SKEW
- **Example:** =SKEW({2,4,4,4,5,5,7,9}) → 0.818487553
- **Tier:** V2

### SKEW.P
- **Category:** Statistical
- **Syntax:** SKEW.P(number1, [number2], …)
- **Arguments:** number1…number254.
- **Returns:** Number
- **Semantics:** Population skewness, Σ((x−μ)/σ)³/n, using the population standard deviation.
- **Errors:** `#DIV/0!` with fewer than three values or zero deviation; `#NUM!` or `#VALUE!` for invalid input [UNVERIFIED which].
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** none (closest: SKEWP)
- **Example:** =SKEW.P({2,4,4,4,5,5,7,9}) → 0.65625
- **Tier:** V2

### SLOPE
- **Category:** Statistical
- **Syntax:** SLOPE(known_y's, known_x's)
- **Arguments:** known_y's, known_x's — the same number of values, required.
- **Returns:** Number
- **Semantics:** Slope b of the least-squares line.
- **Errors:** `#N/A` for empty or unequal sets; `#DIV/0!` when x has zero variance.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SLOPE
- **Example:** =SLOPE({2,4,5,9},{1,2,3,4}) → 2.2
- **Tier:** V1

### SMALL
- **Category:** Statistical
- **Syntax:** SMALL(array, k)
- **Arguments:** array — numbers, required; k — position from the bottom, required.
- **Returns:** Number
- **Semantics:** The k-th smallest value. SMALL(array,1) is the minimum.
- **Errors:** `#NUM!` for an empty array, k ≤ 0, or k greater than the number of values.
- **Array/spill:** k lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SMALL
- **Example:** =SMALL({2,4,4,4,5,5,7,9},3) → 4
- **Tier:** MVP

### STANDARDIZE
- **Category:** Statistical
- **Syntax:** STANDARDIZE(x, mean, standard_dev)
- **Arguments:** x; mean; standard_dev > 0. All required.
- **Returns:** Number
- **Semantics:** z-score (x − mean)/standard_dev.
- **Errors:** `#NUM!` for standard_dev ≤ 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** STANDARDIZE
- **Example:** =STANDARDIZE(70,50,10) → 2
- **Tier:** V1

### STDEV.P
- **Category:** Statistical
- **Syntax:** STDEV.P(number1, [number2], …)
- **Arguments:** number1…number254.
- **Returns:** Number
- **Semantics:** Population standard deviation (divides by n).
- **Errors:** `#DIV/0!` when there are no numbers. Shared rules.
- **Array/spill:** Aggregates. Accepts 3-D references.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: STDEVP)
- **Example:** =STDEV.P({2,4,4,4,5,5,7,9}) → 2
- **Tier:** V1

### STDEV.S
- **Category:** Statistical
- **Syntax:** STDEV.S(number1, [number2], …)
- **Arguments:** number1…number254.
- **Returns:** Number
- **Semantics:** Sample standard deviation (divides by n−1).
- **Errors:** `#DIV/0!` with fewer than two numbers. Shared rules.
- **Array/spill:** Aggregates. Accepts 3-D references.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: STDEV)
- **Example:** =STDEV.S({2,4,4,4,5,5,7,9}) → 2.13808994
- **Tier:** V1

### STDEVA
- **Category:** Statistical
- **Syntax:** STDEVA(value1, [value2], …)
- **Arguments:** value1…value255.
- **Returns:** Number
- **Semantics:** Sample standard deviation under the "A" rules.
- **Errors:** `#DIV/0!` with fewer than two values. Shared rules.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** STDEVA
- **Example:** =STDEVA(1,3,TRUE) → 1.15470054
- **Tier:** V2

### STDEVPA
- **Category:** Statistical
- **Syntax:** STDEVPA(value1, [value2], …)
- **Arguments:** value1…value255.
- **Returns:** Number
- **Semantics:** Population standard deviation under the "A" rules.
- **Errors:** `#DIV/0!` when there are no values. Shared rules.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** STDEVPA
- **Example:** =STDEVPA(1,3,TRUE) → 0.942809042
- **Tier:** V2

### STEYX
- **Category:** Statistical
- **Syntax:** STEYX(known_y's, known_x's)
- **Arguments:** known_y's, known_x's — the same number of values, required.
- **Returns:** Number
- **Semantics:** Standard error of the predicted y in a linear regression.
- **Errors:** `#N/A` for unequal sets; `#DIV/0!` with fewer than three points.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** STEYX
- **Example:** =STEYX({2,4,5,9},{1,2,3,4}) → 0.948683298
- **Tier:** V2

### T.DIST
- **Category:** Statistical
- **Syntax:** T.DIST(x, deg_freedom, cumulative)
- **Arguments:** x — num; deg_freedom ≥ 1; cumulative — logical. All required.
- **Returns:** Number
- **Semantics:** Left-tailed Student's t distribution, cumulative or density.
- **Errors:** `#VALUE!` for non-numeric input; an error value (`#NUM!` [UNVERIFIED]) for deg_freedom < 1.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none
- **Example:** =T.DIST(1,10,TRUE) → 0.829553434
- **Tier:** V2

### T.DIST.2T
- **Category:** Statistical
- **Syntax:** T.DIST.2T(x, deg_freedom)
- **Arguments:** x ≥ 0; deg_freedom ≥ 1.
- **Returns:** Number
- **Semantics:** Two-tailed probability P(|T| > x).
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for deg_freedom < 1 or x < 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: LEGACY.TDIST with tails = 2)
- **Example:** =T.DIST.2T(2,10) → 0.0733880348
- **Tier:** V2

### T.DIST.RT
- **Category:** Statistical
- **Syntax:** T.DIST.RT(x, deg_freedom)
- **Arguments:** x; deg_freedom ≥ 1.
- **Returns:** Number
- **Semantics:** Right-tail probability P(T > x).
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for deg_freedom < 1.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: LEGACY.TDIST with tails = 1)
- **Example:** =T.DIST.RT(2,10) → 0.0366940174
- **Tier:** V2

### T.INV
- **Category:** Statistical
- **Syntax:** T.INV(probability, deg_freedom)
- **Arguments:** probability in (0, 1]; deg_freedom ≥ 1, truncated.
- **Returns:** Number
- **Semantics:** Left-tailed inverse of Student's t.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when out of range.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none
- **Example:** =T.INV(0.975,10) → 2.22813885
- **Tier:** V2

### T.INV.2T
- **Category:** Statistical
- **Syntax:** T.INV.2T(probability, deg_freedom)
- **Arguments:** probability in (0, 1]; deg_freedom ≥ 1, truncated.
- **Returns:** Number
- **Semantics:** t such that P(|T| > t) = probability. Passing 2·p gives a one-tailed critical value.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when out of range.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: TINV)
- **Example:** =T.INV.2T(0.05,10) → 2.22813885
- **Tier:** V2

### T.TEST
- **Category:** Statistical
- **Syntax:** T.TEST(array1, array2, tails, type)
- **Arguments:** array1, array2 — data, required; tails — 1 or 2, required; type — 1 paired, 2 two-sample equal variance, 3 two-sample unequal variance, required. tails and type are truncated.
- **Returns:** Number
- **Semantics:** p-value of Student's t-test.
- **Errors:** `#N/A` for a paired test on sets of different sizes; `#VALUE!` for non-numeric tails or type; `#NUM!` for tails not 1 or 2, or type not 1–3.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: TTEST)
- **Example:** =T.TEST({2,4,4,4,5,5,7,9},{1,3,5,7,9,11},2,2) → 0.537280615
- **Tier:** V2

### TREND
- **Category:** Statistical
- **Syntax:** TREND(known_y's, [known_x's], [new_x's], [const])
- **Arguments:** known_y's — required; known_x's — optional, default {1,2,…}; new_x's — optional, default known_x's; const — logical, optional, default TRUE (FALSE forces b = 0).
- **Returns:** Array of fitted y values
- **Semantics:** Least-squares linear fit, evaluated at new_x's. Supports several x variables.
- **Errors:** `#REF!` or `#VALUE!` for incompatible dimensions [UNVERIFIED which].
- **Array/spill:** The result spills, shaped like new_x's.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** TREND
- **Example:** =TREND({2,4,6,8},{1,2,3,4},5) → 10
- **Tier:** V1

### TRIMMEAN
- **Category:** Statistical
- **Syntax:** TRIMMEAN(array, percent)
- **Arguments:** array — numbers, required; percent in [0, 1), required.
- **Returns:** Number
- **Semantics:** Mean after removing a total fraction `percent` of the points, half from each end. The number of excluded points is rounded down to an even number.
- **Errors:** `#NUM!` for percent < 0 or > 1.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** TRIMMEAN
- **Example:** =TRIMMEAN({1,2,3,4,5,6,7,8,9,100},0.2) → 5.5
- **Tier:** V1

### VAR.P
- **Category:** Statistical
- **Syntax:** VAR.P(number1, [number2], …)
- **Arguments:** number1…number254.
- **Returns:** Number
- **Semantics:** Population variance (divides by n).
- **Errors:** `#DIV/0!` when there are no numbers. Shared rules.
- **Array/spill:** Aggregates. Accepts 3-D references.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: VARP)
- **Example:** =VAR.P({2,4,4,4,5,5,7,9}) → 4
- **Tier:** V1

### VAR.S
- **Category:** Statistical
- **Syntax:** VAR.S(number1, [number2], …)
- **Arguments:** number1…number254.
- **Returns:** Number
- **Semantics:** Sample variance (divides by n−1).
- **Errors:** `#DIV/0!` with fewer than two numbers. Shared rules.
- **Array/spill:** Aggregates. Accepts 3-D references.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: VAR)
- **Example:** =VAR.S({2,4,4,4,5,5,7,9}) → 4.57142857
- **Tier:** V1

### VARA
- **Category:** Statistical
- **Syntax:** VARA(value1, [value2], …)
- **Arguments:** value1…value255.
- **Returns:** Number
- **Semantics:** Sample variance under the "A" rules.
- **Errors:** `#DIV/0!` with fewer than two values.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** VARA
- **Example:** =VARA(1,3,TRUE) → 1.33333333
- **Tier:** V2

### VARPA
- **Category:** Statistical
- **Syntax:** VARPA(value1, [value2], …)
- **Arguments:** value1…value255.
- **Returns:** Number
- **Semantics:** Population variance under the "A" rules.
- **Errors:** `#DIV/0!` when there are no values.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** VARPA
- **Example:** =VARPA(1,3,TRUE) → 0.888888889
- **Tier:** V2

### WEIBULL.DIST
- **Category:** Statistical
- **Syntax:** WEIBULL.DIST(x, alpha, beta, cumulative)
- **Arguments:** x ≥ 0; alpha > 0; beta > 0; cumulative — logical.
- **Returns:** Number
- **Semantics:** Weibull distribution, cumulative 1−e^(−(x/β)^α) or density. With alpha = 1 it equals the exponential distribution with λ = 1/β.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for x < 0, alpha ≤ 0, or beta ≤ 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: WEIBULL)
- **Example:** =WEIBULL.DIST(1,2,1,TRUE) → 0.632120559
- **Tier:** V2

### Z.TEST
- **Category:** Statistical
- **Syntax:** Z.TEST(array, x, [sigma])
- **Arguments:** array — data, required; x — hypothesized mean, required; sigma — known population standard deviation, optional (the sample standard deviation is used when omitted).
- **Returns:** Number
- **Semantics:** One-tailed p-value: 1 − NORM.S.DIST((AVERAGE(array) − x)/(σ/√n), TRUE). A two-tailed value is 2·MIN(Z.TEST, 1−Z.TEST).
- **Errors:** `#N/A` for an empty array.
- **Array/spill:** x lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: ZTEST)
- **Example:** =Z.TEST({2,4,4,4,5,5,7,9},4,2) → 0.0786496035
- **Tier:** V2

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://support.microsoft.com/en-us/excel/functions/percentrank-exc-function
- https://support.microsoft.com/en-us/excel/functions/percentrank-inc-function
- https://support.microsoft.com/en-us/excel/functions/permut-function
- https://support.microsoft.com/en-us/excel/functions/permutationa-function
- https://support.microsoft.com/en-us/excel/functions/phi-function
- https://support.microsoft.com/en-us/excel/functions/poisson-dist-function
- https://support.microsoft.com/en-us/excel/functions/prob-function
- https://support.microsoft.com/en-us/excel/functions/quartile-exc-function
- https://support.microsoft.com/en-us/excel/functions/quartile-inc-function
- https://support.microsoft.com/en-us/excel/functions/rank-avg-function
- https://support.microsoft.com/en-us/excel/functions/rank-eq-function
- https://support.microsoft.com/en-us/excel/functions/rsq-function
- https://support.microsoft.com/en-us/excel/functions/skew-function
- https://support.microsoft.com/en-us/excel/functions/skew-p-function
- https://support.microsoft.com/en-us/excel/functions/slope-function
- https://support.microsoft.com/en-us/excel/functions/small-function
- https://support.microsoft.com/en-us/excel/functions/standardize-function
- https://support.microsoft.com/en-us/excel/functions/stdev-p-function
- https://support.microsoft.com/en-us/excel/functions/stdev-s-function
- https://support.microsoft.com/en-us/excel/functions/stdeva-function
- https://support.microsoft.com/en-us/excel/functions/stdevpa-function
- https://support.microsoft.com/en-us/excel/functions/steyx-function
- https://support.microsoft.com/en-us/excel/functions/t-dist-function
- https://support.microsoft.com/en-us/excel/functions/t-dist-2t-function
- https://support.microsoft.com/en-us/excel/functions/t-dist-rt-function
- https://support.microsoft.com/en-us/excel/functions/t-inv-function
- https://support.microsoft.com/en-us/excel/functions/t-inv-2t-function
- https://support.microsoft.com/en-us/excel/functions/t-test-function
- https://support.microsoft.com/en-us/excel/functions/trend-function
- https://support.microsoft.com/en-us/excel/functions/trimmean-function
- https://support.microsoft.com/en-us/excel/functions/var-p-function
- https://support.microsoft.com/en-us/excel/functions/var-s-function
- https://support.microsoft.com/en-us/excel/functions/vara-function
- https://support.microsoft.com/en-us/excel/functions/varpa-function
- https://support.microsoft.com/en-us/excel/functions/weibull-dist-function
- https://support.microsoft.com/en-us/excel/functions/z-test-function
