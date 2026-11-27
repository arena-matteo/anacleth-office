---
id: FN-COMPAT
title: Compatibility functions
app: grid
tiers_present: [MVP, V1, V2]
related_files: [kb/10_grid/14_functions/statistical-1.md, kb/10_grid/14_functions/statistical-2.md, kb/10_grid/14_functions/statistical-3.md, kb/10_grid/14_functions/text.md, kb/10_grid/14_functions/math-trig-1.md]
sources_count: 44
function_count: 41
category_total: 41
---

# Compatibility functions

**Official list:** "Compatibility" section of https://support.microsoft.com/en-us/excel/excel-functions-by-category (41 entries, retrieved 2026-11-16). Field conventions are in the header of `math-trig-1.md`. The shared statistical rules are in the header of `statistical-1.md`.

These are older names that the reference keeps so old workbooks keep working. Most have a modern replacement with the same or more accurate results.
- **Tier policy:** a compatibility function gets the tier of its modern equivalent, because files that use it must calculate.
- CONCATENATE, FLOOR and FORECAST also appear in other official categories, so they also have entries in `text.md`, `math-trig-1.md` and `statistical-1.md`.
- Examples were recomputed with LibreOffice and match the modern-equivalent entries.

### BETADIST
- **Category:** Compatibility
- **Syntax:** BETADIST(x, alpha, beta, [A], [B])
- **Arguments:** As for BETA.DIST, without cumulative.
- **Returns:** Number
- **Semantics:** Cumulative beta distribution. Same as BETA.DIST(x, alpha, beta, TRUE, A, B).
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for alpha ≤ 0, beta ≤ 0, x outside [A, B], or A = B.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** BETADIST
- **Example:** =BETADIST(0.4,2,3) → 0.5248
- **Tier:** V2

### BETAINV
- **Category:** Compatibility
- **Syntax:** BETAINV(probability, alpha, beta, [A], [B])
- **Arguments:** As for BETA.INV.
- **Returns:** Number
- **Semantics:** Same as BETA.INV.
- **Errors:** As for BETA.INV.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** BETAINV
- **Example:** =BETAINV(0.5248,2,3) → 0.4
- **Tier:** V2

### BINOMDIST
- **Category:** Compatibility
- **Syntax:** BINOMDIST(number_s, trials, probability_s, cumulative)
- **Arguments:** As for BINOM.DIST.
- **Returns:** Number
- **Semantics:** Same as BINOM.DIST.
- **Errors:** As for BINOM.DIST.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** BINOMDIST
- **Example:** =BINOMDIST(3,10,0.5,FALSE) → 0.1171875
- **Tier:** V1

### CHIDIST
- **Category:** Compatibility
- **Syntax:** CHIDIST(x, deg_freedom)
- **Arguments:** x ≥ 0; deg_freedom 1 to 10^10, truncated.
- **Returns:** Number
- **Semantics:** Right-tail chi-squared probability. Same as CHISQ.DIST.RT.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for x < 0 or deg_freedom out of range.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** none by name (equivalent: LEGACY.CHIDIST)
- **Example:** =CHIDIST(3,2) → 0.223130160
- **Tier:** V2

### CHIINV
- **Category:** Compatibility
- **Syntax:** CHIINV(probability, deg_freedom)
- **Arguments:** probability in [0, 1]; deg_freedom ≥ 1.
- **Returns:** Number
- **Semantics:** Inverse of the right-tail chi-squared probability. Same as CHISQ.INV.RT.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when out of range.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** none by name (equivalent: LEGACY.CHIINV)
- **Example:** =CHIINV(0.05,2) → 5.99146455
- **Tier:** V2

### CHITEST
- **Category:** Compatibility
- **Syntax:** CHITEST(actual_range, expected_range)
- **Arguments:** As for CHISQ.TEST.
- **Returns:** Number
- **Semantics:** Same as CHISQ.TEST.
- **Errors:** `#N/A` when the sizes differ.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** none by name (equivalent: LEGACY.CHITEST)
- **Example:** =CHITEST({10,20;30,40},{12,18;28,42}) → 0.372998484
- **Tier:** V2

### CONCATENATE
- **Category:** Compatibility (also listed under Text)
- **Syntax:** CONCATENATE(text1, [text2], …)
- **Arguments:** 1 to 255 items, up to 8,192 characters in total.
- **Returns:** Text
- **Semantics:** Joins items. Identical to the entry in `text.md`; CONCAT is the modern replacement.
- **Errors:** `#VALUE!` above the length limit.
- **Array/spill:** Lifts when given arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** CONCATENATE
- **Example:** =CONCATENATE("Q",3,"-",2026) → "Q3-2026"
- **Tier:** MVP

### CONFIDENCE
- **Category:** Compatibility
- **Syntax:** CONFIDENCE(alpha, standard_dev, size)
- **Arguments:** As for CONFIDENCE.NORM.
- **Returns:** Number
- **Semantics:** Same as CONFIDENCE.NORM.
- **Errors:** As for CONFIDENCE.NORM.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** CONFIDENCE
- **Example:** =CONFIDENCE(0.05,2,16) → 0.979981992
- **Tier:** V1

### COVAR
- **Category:** Compatibility
- **Syntax:** COVAR(array1, array2)
- **Arguments:** As for COVARIANCE.P.
- **Returns:** Number
- **Semantics:** Population covariance. Same as COVARIANCE.P.
- **Errors:** `#N/A` when the counts differ; `#DIV/0!` when empty.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** COVAR
- **Example:** =COVAR({1,2,3,4},{2,4,5,9}) → 2.75
- **Tier:** V2

### CRITBINOM
- **Category:** Compatibility
- **Syntax:** CRITBINOM(trials, probability_s, alpha)
- **Arguments:** As for BINOM.INV.
- **Returns:** Number
- **Semantics:** Same as BINOM.INV.
- **Errors:** As for BINOM.INV.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** CRITBINOM
- **Example:** =CRITBINOM(10,0.5,0.5) → 5
- **Tier:** V2

### EXPONDIST
- **Category:** Compatibility
- **Syntax:** EXPONDIST(x, lambda, cumulative)
- **Arguments:** As for EXPON.DIST.
- **Returns:** Number
- **Semantics:** Same as EXPON.DIST.
- **Errors:** As for EXPON.DIST.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** EXPONDIST
- **Example:** =EXPONDIST(1,0.5,TRUE) → 0.393469340
- **Tier:** V2

### FDIST
- **Category:** Compatibility
- **Syntax:** FDIST(x, deg_freedom1, deg_freedom2)
- **Arguments:** x ≥ 0; degrees of freedom 1 to below 10^10, truncated.
- **Returns:** Number
- **Semantics:** Right-tail F probability. Same as F.DIST.RT.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when out of range.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** LEGACY.FDIST (OpenFormula's own FDIST is defined differently [UNVERIFIED exact difference])
- **Example:** =FDIST(2,5,10) → 0.164194951
- **Tier:** V2

### FINV
- **Category:** Compatibility
- **Syntax:** FINV(probability, deg_freedom1, deg_freedom2)
- **Arguments:** probability in [0, 1]; degrees of freedom as for FDIST.
- **Returns:** Number
- **Semantics:** Inverse of the right-tail F probability. Same as F.INV.RT.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when out of range.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** LEGACY.FINV (see the FDIST note)
- **Example:** =FINV(0.05,5,10) → 3.32583453
- **Tier:** V2

### FLOOR
- **Category:** Compatibility (also listed under Math and trigonometry)
- **Syntax:** FLOOR(number, significance)
- **Arguments:** As in `math-trig-1.md`.
- **Returns:** Number
- **Semantics:** Identical to the FLOOR entry in `math-trig-1.md`; FLOOR.MATH is the modern replacement.
- **Errors:** `#NUM!` for a positive number with a negative significance; `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** FLOOR
- **Example:** =FLOOR(17.8,5) → 15
- **Tier:** MVP

### FORECAST
- **Category:** Compatibility (also listed under Statistical)
- **Syntax:** FORECAST(x, known_y's, known_x's)
- **Arguments:** As in `statistical-1.md`.
- **Returns:** Number
- **Semantics:** Identical to FORECAST.LINEAR.
- **Errors:** `#N/A` for empty or unequal sets; `#DIV/0!` when the variance of x is zero; `#VALUE!` for a non-numeric x.
- **Array/spill:** x lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** FORECAST
- **Example:** =FORECAST(5,{2,4,6,8},{1,2,3,4}) → 10
- **Tier:** V1

### FTEST
- **Category:** Compatibility
- **Syntax:** FTEST(array1, array2)
- **Arguments:** As for F.TEST.
- **Returns:** Number
- **Semantics:** Same as F.TEST.
- **Errors:** `#DIV/0!` with fewer than two values or zero variance.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** FTEST
- **Example:** =FTEST({2,4,4,4,5,5,7,9},{1,3,5,7,9,11}) → 0.176807760
- **Tier:** V2

### GAMMADIST
- **Category:** Compatibility
- **Syntax:** GAMMADIST(x, alpha, beta, cumulative)
- **Arguments:** As for GAMMA.DIST.
- **Returns:** Number
- **Semantics:** Same as GAMMA.DIST.
- **Errors:** As for GAMMA.DIST.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** GAMMADIST
- **Example:** =GAMMADIST(2,3,1,TRUE) → 0.323323584
- **Tier:** V2

### GAMMAINV
- **Category:** Compatibility
- **Syntax:** GAMMAINV(probability, alpha, beta)
- **Arguments:** As for GAMMA.INV.
- **Returns:** Number
- **Semantics:** Same as GAMMA.INV.
- **Errors:** As for GAMMA.INV.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** GAMMAINV
- **Example:** =GAMMAINV(0.5,3,1) → 2.67406031
- **Tier:** V2

### HYPGEOMDIST
- **Category:** Compatibility
- **Syntax:** HYPGEOMDIST(sample_s, number_sample, population_s, number_pop)
- **Arguments:** All truncated to integers; constraints as for HYPGEOM.DIST.
- **Returns:** Number
- **Semantics:** Hypergeometric probability mass. Same as HYPGEOM.DIST(…, FALSE).
- **Errors:** As for HYPGEOM.DIST.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** HYPGEOMDIST
- **Example:** =HYPGEOMDIST(1,4,5,20) → 0.469556244
- **Tier:** V2

### LOGINV
- **Category:** Compatibility
- **Syntax:** LOGINV(probability, mean, standard_dev)
- **Arguments:** As for LOGNORM.INV.
- **Returns:** Number
- **Semantics:** Same as LOGNORM.INV.
- **Errors:** As for LOGNORM.INV.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** LOGINV
- **Example:** =LOGINV(0.5,0,1) → 1
- **Tier:** V2

### LOGNORMDIST
- **Category:** Compatibility
- **Syntax:** LOGNORMDIST(x, mean, standard_dev)
- **Arguments:** x > 0; standard_dev > 0.
- **Returns:** Number
- **Semantics:** Cumulative lognormal. Same as LOGNORM.DIST(…, TRUE).
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for x ≤ 0 or standard_dev ≤ 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** LOGNORMDIST
- **Example:** =LOGNORMDIST(2,0,1) → 0.755891404
- **Tier:** V2

### MODE
- **Category:** Compatibility
- **Syntax:** MODE(number1, [number2], …)
- **Arguments:** 1 to 255 numbers, ranges or arrays.
- **Returns:** Number
- **Semantics:** Same as MODE.SNGL.
- **Errors:** `#N/A` when no value repeats.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** MODE
- **Example:** =MODE({2,4,4,4,5,5,7,9}) → 4
- **Tier:** V1

### NEGBINOMDIST
- **Category:** Compatibility
- **Syntax:** NEGBINOMDIST(number_f, number_s, probability_s)
- **Arguments:** As for NEGBINOM.DIST, without cumulative.
- **Returns:** Number
- **Semantics:** Probability mass. Same as NEGBINOM.DIST(…, FALSE).
- **Errors:** As for NEGBINOM.DIST.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** NEGBINOMDIST
- **Example:** =NEGBINOMDIST(2,3,0.5) → 0.1875
- **Tier:** V2

### NORMDIST
- **Category:** Compatibility
- **Syntax:** NORMDIST(x, mean, standard_dev, cumulative)
- **Arguments:** As for NORM.DIST.
- **Returns:** Number
- **Semantics:** Same as NORM.DIST.
- **Errors:** As for NORM.DIST.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** NORMDIST
- **Example:** =NORMDIST(60,50,10,TRUE) → 0.841344746
- **Tier:** V1

### NORMINV
- **Category:** Compatibility
- **Syntax:** NORMINV(probability, mean, standard_dev)
- **Arguments:** As for NORM.INV.
- **Returns:** Number
- **Semantics:** Same as NORM.INV.
- **Errors:** As for NORM.INV.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** NORMINV
- **Example:** =NORMINV(0.975,50,10) → 69.5996398
- **Tier:** V1

### NORMSDIST
- **Category:** Compatibility
- **Syntax:** NORMSDIST(z)
- **Arguments:** z — required.
- **Returns:** Number
- **Semantics:** Standard normal cumulative distribution. Same as NORM.S.DIST(z, TRUE).
- **Errors:** `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** none by name (equivalent: LEGACY.NORMSDIST)
- **Example:** =NORMSDIST(1.96) → 0.975002105
- **Tier:** V1

### NORMSINV
- **Category:** Compatibility
- **Syntax:** NORMSINV(probability)
- **Arguments:** probability in (0, 1).
- **Returns:** Number
- **Semantics:** Same as NORM.S.INV. The iterative search gives `#N/A` if it has not converged after 100 iterations.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when out of range; `#N/A` when there is no convergence.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** none by name (equivalent: LEGACY.NORMSINV)
- **Example:** =NORMSINV(0.975) → 1.95996398
- **Tier:** V1

### PERCENTILE
- **Category:** Compatibility
- **Syntax:** PERCENTILE(array, k)
- **Arguments:** As for PERCENTILE.INC.
- **Returns:** Number
- **Semantics:** Same as PERCENTILE.INC.
- **Errors:** `#NUM!` for k outside [0, 1] or an empty array; `#VALUE!` for non-numeric k.
- **Array/spill:** k lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** PERCENTILE
- **Example:** =PERCENTILE({1,2,3,4,5,6,7,8,9},0.25) → 3
- **Tier:** V1

### PERCENTRANK
- **Category:** Compatibility
- **Syntax:** PERCENTRANK(array, x, [significance])
- **Arguments:** As for PERCENTRANK.INC.
- **Returns:** Number
- **Semantics:** Same as PERCENTRANK.INC.
- **Errors:** `#NUM!` for an empty array or significance < 1.
- **Array/spill:** x lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** PERCENTRANK
- **Example:** =PERCENTRANK({1,2,3,4,5,6,7,8,9},3) → 0.25
- **Tier:** V1

### POISSON
- **Category:** Compatibility
- **Syntax:** POISSON(x, mean, cumulative)
- **Arguments:** As for POISSON.DIST.
- **Returns:** Number
- **Semantics:** Same as POISSON.DIST.
- **Errors:** As for POISSON.DIST.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** POISSON
- **Example:** =POISSON(2,3,FALSE) → 0.224041808
- **Tier:** V2

### QUARTILE
- **Category:** Compatibility
- **Syntax:** QUARTILE(array, quart)
- **Arguments:** As for QUARTILE.INC.
- **Returns:** Number
- **Semantics:** Same as QUARTILE.INC.
- **Errors:** `#NUM!` for an empty array or quart outside 0–4.
- **Array/spill:** quart lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** QUARTILE
- **Example:** =QUARTILE({1,2,3,4,5,6,7,8,9},1) → 3
- **Tier:** V1

### RANK
- **Category:** Compatibility
- **Syntax:** RANK(number, ref, [order])
- **Arguments:** As for RANK.EQ.
- **Returns:** Number
- **Semantics:** Same as RANK.EQ: ties share the top rank.
- **Errors:** `#N/A` when number is not in ref [UNVERIFIED].
- **Array/spill:** number lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** RANK
- **Example:** =RANK(4,{2,4,4,4,5,5,7,9}) → 5
- **Tier:** MVP

### STDEV
- **Category:** Compatibility
- **Syntax:** STDEV(number1, [number2], …)
- **Arguments:** 1 to 255 numbers, ranges or arrays.
- **Returns:** Number
- **Semantics:** Sample standard deviation. Same as STDEV.S.
- **Errors:** `#DIV/0!` with fewer than two numbers.
- **Array/spill:** Aggregates. Accepts 3-D references [UNVERIFIED].
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** STDEV
- **Example:** =STDEV({2,4,4,4,5,5,7,9}) → 2.13808994
- **Tier:** V1

### STDEVP
- **Category:** Compatibility
- **Syntax:** STDEVP(number1, [number2], …)
- **Arguments:** 1 to 255 numbers, ranges or arrays.
- **Returns:** Number
- **Semantics:** Population standard deviation. Same as STDEV.P.
- **Errors:** `#DIV/0!` when there are no numbers.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** STDEVP
- **Example:** =STDEVP({2,4,4,4,5,5,7,9}) → 2
- **Tier:** V1

### TDIST
- **Category:** Compatibility
- **Syntax:** TDIST(x, deg_freedom, tails)
- **Arguments:** x ≥ 0 [UNVERIFIED sign rule]; deg_freedom ≥ 1; tails — 1 or 2. deg_freedom and tails are truncated.
- **Returns:** Number
- **Semantics:** One- or two-tailed Student's t probability. Same as T.DIST.RT (tails 1) or T.DIST.2T (tails 2).
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for deg_freedom < 1 or tails not 1 or 2.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** none by name (equivalent: LEGACY.TDIST)
- **Example:** =TDIST(2,10,2) → 0.0733880348
- **Tier:** V2

### TINV
- **Category:** Compatibility
- **Syntax:** TINV(probability, deg_freedom)
- **Arguments:** probability in (0, 1]; deg_freedom ≥ 1.
- **Returns:** Number
- **Semantics:** Two-tailed inverse of Student's t. Same as T.INV.2T.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when out of range.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** TINV
- **Example:** =TINV(0.05,10) → 2.22813885
- **Tier:** V2

### TTEST
- **Category:** Compatibility
- **Syntax:** TTEST(array1, array2, tails, type)
- **Arguments:** As for T.TEST.
- **Returns:** Number
- **Semantics:** Same as T.TEST.
- **Errors:** As for T.TEST.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** TTEST
- **Example:** =TTEST({2,4,4,4,5,5,7,9},{1,3,5,7,9,11},2,2) → 0.537280615
- **Tier:** V2

### VAR
- **Category:** Compatibility
- **Syntax:** VAR(number1, [number2], …)
- **Arguments:** 1 to 255 numbers, ranges or arrays.
- **Returns:** Number
- **Semantics:** Sample variance. Same as VAR.S.
- **Errors:** `#DIV/0!` with fewer than two numbers.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** VAR
- **Example:** =VAR({2,4,4,4,5,5,7,9}) → 4.57142857
- **Tier:** V1

### VARP
- **Category:** Compatibility
- **Syntax:** VARP(number1, [number2], …)
- **Arguments:** 1 to 255 numbers, ranges or arrays.
- **Returns:** Number
- **Semantics:** Population variance. Same as VAR.P.
- **Errors:** `#DIV/0!` when there are no numbers.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** VARP
- **Example:** =VARP({2,4,4,4,5,5,7,9}) → 4
- **Tier:** V1

### WEIBULL
- **Category:** Compatibility
- **Syntax:** WEIBULL(x, alpha, beta, cumulative)
- **Arguments:** As for WEIBULL.DIST.
- **Returns:** Number
- **Semantics:** Same as WEIBULL.DIST.
- **Errors:** As for WEIBULL.DIST.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** WEIBULL
- **Example:** =WEIBULL(1,2,1,TRUE) → 0.632120559
- **Tier:** V2

### ZTEST
- **Category:** Compatibility
- **Syntax:** ZTEST(array, x, [sigma])
- **Arguments:** As for Z.TEST.
- **Returns:** Number
- **Semantics:** Same as Z.TEST.
- **Errors:** `#N/A` for an empty array.
- **Array/spill:** x lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ZTEST
- **Example:** =ZTEST({2,4,4,4,5,5,7,9},4,2) → 0.0786496035
- **Tier:** V2

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://support.microsoft.com/en-us/excel/functions/betadist-function
- https://support.microsoft.com/en-us/excel/functions/betainv-function
- https://support.microsoft.com/en-us/excel/functions/binomdist-function
- https://support.microsoft.com/en-us/excel/functions/chidist-function
- https://support.microsoft.com/en-us/excel/functions/chiinv-function
- https://support.microsoft.com/en-us/excel/functions/chitest-function
- https://support.microsoft.com/en-us/excel/functions/concatenate-function
- https://support.microsoft.com/en-us/excel/functions/confidence-function
- https://support.microsoft.com/en-us/excel/functions/covar-function
- https://support.microsoft.com/en-us/excel/functions/critbinom-function
- https://support.microsoft.com/en-us/excel/functions/expondist-function
- https://support.microsoft.com/en-us/excel/functions/fdist-function
- https://support.microsoft.com/en-us/excel/functions/finv-function
- https://support.microsoft.com/en-us/excel/functions/floor-function
- https://support.microsoft.com/en-us/excel/forecast-and-forecast-linear-functions
- https://support.microsoft.com/en-us/excel/functions/ftest-function
- https://support.microsoft.com/en-us/excel/functions/gammadist-function
- https://support.microsoft.com/en-us/excel/functions/gammainv-function
- https://support.microsoft.com/en-us/excel/functions/hypgeomdist-function
- https://support.microsoft.com/en-us/excel/functions/loginv-function
- https://support.microsoft.com/en-us/excel/functions/lognormdist-function
- https://support.microsoft.com/en-us/excel/functions/mode-function
- https://support.microsoft.com/en-us/excel/functions/negbinomdist-function
- https://support.microsoft.com/en-us/excel/functions/normdist-function
- https://support.microsoft.com/en-us/excel/functions/norminv-function
- https://support.microsoft.com/en-us/excel/functions/normsdist-function
- https://support.microsoft.com/en-us/excel/functions/normsinv-function
- https://support.microsoft.com/en-us/excel/functions/percentile-function
- https://support.microsoft.com/en-us/excel/functions/percentrank-function
- https://support.microsoft.com/en-us/excel/functions/poisson-function
- https://support.microsoft.com/en-us/excel/functions/quartile-function
- https://support.microsoft.com/en-us/excel/functions/rank-function
- https://support.microsoft.com/en-us/excel/functions/stdev-function
- https://support.microsoft.com/en-us/excel/functions/stdevp-function
- https://support.microsoft.com/en-us/excel/functions/tdist-function
- https://support.microsoft.com/en-us/excel/functions/tinv-function
- https://support.microsoft.com/en-us/excel/functions/ttest-function
- https://support.microsoft.com/en-us/excel/functions/var-function
- https://support.microsoft.com/en-us/excel/functions/varp-function
- https://support.microsoft.com/en-us/excel/functions/weibull-function
- https://support.microsoft.com/en-us/excel/functions/ztest-function
