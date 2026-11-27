---
id: FN-STAT-2
title: Statistical functions, part 2 (FORECAST.ETS.STAT – PERCENTILE.INC)
app: grid
tiers_present: [MVP, V1, V2]
related_files: [kb/10_grid/14_functions/statistical-1.md, kb/10_grid/14_functions/statistical-3.md, kb/10_grid/16_charts.md]
sources_count: 40
function_count: 37
category_total: 111
---

# Statistical functions, part 2 of 3

**Official list:** "Statistical functions" section of https://support.microsoft.com/en-us/excel/excel-functions-by-category (111 entries, retrieved 2026-11-16). This part covers entries 39–75. Field conventions are in the header of `math-trig-1.md`. The shared statistical rules and the Planner note are in the header of `statistical-1.md`.

### FORECAST.ETS.STAT
- **Category:** Statistical
- **Syntax:** FORECAST.ETS.STAT(values, timeline, statistic_type, [seasonality], [data_completion], [aggregation])
- **Arguments:**
  - values, timeline, seasonality, data_completion, aggregation — as for FORECAST.ETS.
  - statistic_type — integer 1–8, required: 1 alpha (level smoothing), 2 beta (trend smoothing), 3 gamma (seasonal smoothing), 4 MASE, 5 SMAPE, 6 MAE, 7 RMSE, 8 detected step size.
- **Returns:** Number
- **Semantics:** Returns one parameter or accuracy metric of the ETS model fitted to the series.
- **Errors:** As for FORECAST.ETS; `#NUM!` for an invalid statistic_type [UNVERIFIED].
- **Array/spill:** statistic_type lifts [UNVERIFIED].
- **Volatile:** N
- **Introduced:** Excel 2016
- **OpenFormula:** none
- **Example:** =FORECAST.ETS.STAT({10,20,30,40,50},{1,2,3,4,5},8,0) → 1, the step size (LibreOffice result [UNVERIFIED parity])
- **Tier:** V2

### FORECAST.LINEAR
- **Category:** Statistical
- **Syntax:** FORECAST.LINEAR(x, known_y's, known_x's)
- **Arguments:** As for FORECAST.
- **Returns:** Number
- **Semantics:** Least-squares linear prediction at x. Gives the same results as FORECAST.
- **Errors:** `#VALUE!` for non-numeric x; `#N/A` for empty or unequal sets; `#DIV/0!` when the variance of known_x's is zero.
- **Array/spill:** x lifts.
- **Volatile:** N
- **Introduced:** Excel 2016
- **OpenFormula:** none (closest: FORECAST)
- **Example:** =FORECAST.LINEAR(5,{2,4,6,8},{1,2,3,4}) → 10
- **Tier:** V1

### FREQUENCY
- **Category:** Statistical
- **Syntax:** FREQUENCY(data_array, bins_array)
- **Arguments:** data_array — values, required; bins_array — upper bounds of the intervals, required.
- **Returns:** Vertical array with one more element than bins_array
- **Semantics:** Counts how many data values fall in each interval: ≤ first bin, then (bin_i−1, bin_i], with a final element for values above the last bin. Text and blanks are ignored. An empty data_array gives zeros. An empty bins_array gives the count of data values.
- **Errors:** Errors in data propagate [UNVERIFIED].
- **Array/spill:** The result spills vertically (it is a CSE array in legacy files).
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** FREQUENCY
- **Example:** =FREQUENCY({1,2,3,4,5,6,7,8},{3,6}) → {3;3;2}
- **Tier:** V1

### GAMMA
- **Category:** Statistical
- **Syntax:** GAMMA(number)
- **Arguments:** number — num, not 0 and not a negative integer, required.
- **Returns:** Number
- **Semantics:** Gamma function Γ(number). For positive integers, Γ(n) = (n−1)!.
- **Errors:** `#NUM!` for 0 or a negative integer; `#VALUE!` for invalid input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** GAMMA
- **Example:** =GAMMA(5) → 24
- **Tier:** V2

### GAMMA.DIST
- **Category:** Statistical
- **Syntax:** GAMMA.DIST(x, alpha, beta, cumulative)
- **Arguments:** x ≥ 0; alpha > 0; beta > 0 (beta = 1 gives the standard gamma); cumulative — logical.
- **Returns:** Number
- **Semantics:** Gamma distribution, cumulative or density.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for x < 0, alpha ≤ 0, or beta ≤ 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: GAMMADIST)
- **Example:** =GAMMA.DIST(2,3,1,TRUE) → 0.323323584
- **Tier:** V2

### GAMMA.INV
- **Category:** Statistical
- **Syntax:** GAMMA.INV(probability, alpha, beta)
- **Arguments:** probability in [0, 1]; alpha > 0; beta > 0.
- **Returns:** Number
- **Semantics:** Inverse of the cumulative GAMMA.DIST (iterative).
- **Errors:** `#VALUE!` for text; `#NUM!` when out of range.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: GAMMAINV)
- **Example:** =GAMMA.INV(0.5,3,1) → 2.67406031
- **Tier:** V2

### GAMMALN
- **Category:** Statistical
- **Syntax:** GAMMALN(x)
- **Arguments:** x — num > 0, required.
- **Returns:** Number
- **Semantics:** ln(Γ(x)).
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for x ≤ 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** GAMMALN
- **Example:** =GAMMALN(5) → 3.17805383
- **Tier:** V2

### GAMMALN.PRECISE
- **Category:** Statistical
- **Syntax:** GAMMALN.PRECISE(x)
- **Arguments:** x — num > 0, required.
- **Returns:** Number
- **Semantics:** ln(Γ(x)), the same quantity as GAMMALN.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for x ≤ 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: GAMMALN)
- **Example:** =GAMMALN.PRECISE(5) → 3.17805383
- **Tier:** V2

### GAUSS
- **Category:** Statistical
- **Syntax:** GAUSS(z)
- **Arguments:** z — num, required.
- **Returns:** Number
- **Semantics:** Probability that a standard normal value lies between the mean and z: NORM.S.DIST(z,TRUE) − 0.5.
- **Errors:** `#NUM!` for an invalid number; `#VALUE!` for an invalid type.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** GAUSS
- **Example:** =GAUSS(1) → 0.341344746
- **Tier:** V2

### GEOMEAN
- **Category:** Statistical
- **Syntax:** GEOMEAN(number1, [number2], …)
- **Arguments:** number1…number255 — positive numbers, ranges or arrays.
- **Returns:** Number
- **Semantics:** n-th root of the product of n values.
- **Errors:** `#NUM!` if any value is ≤ 0. Shared rules.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** GEOMEAN
- **Example:** =GEOMEAN(2,8) → 4
- **Tier:** V1

### GROWTH
- **Category:** Statistical
- **Syntax:** GROWTH(known_y's, [known_x's], [new_x's], [const])
- **Arguments:** known_y's — positive values, required; known_x's — optional, default {1,2,3,…}; new_x's — optional, default known_x's; const — logical, optional, default TRUE (when FALSE, b is forced to 1).
- **Returns:** Array of predicted y values
- **Semantics:** Fits y = b·m^x by least squares on ln(y) and returns predictions for new_x's. It accepts several x variables, in columns or rows according to the orientation of known_y's.
- **Errors:** `#NUM!` if any known_y is ≤ 0; `#REF!` for incompatible dimensions [UNVERIFIED].
- **Array/spill:** The result spills, shaped like new_x's.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** GROWTH
- **Example:** =GROWTH({2,4,8},{1,2,3},4) → 16
- **Tier:** V2

### HARMEAN
- **Category:** Statistical
- **Syntax:** HARMEAN(number1, [number2], …)
- **Arguments:** number1…number255 — positive numbers, ranges or arrays.
- **Returns:** Number
- **Semantics:** n / Σ(1/x). Always ≤ GEOMEAN ≤ AVERAGE.
- **Errors:** `#NUM!` if any value is ≤ 0. Shared rules.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** HARMEAN
- **Example:** =HARMEAN(2,6) → 3
- **Tier:** V2

### HYPGEOM.DIST
- **Category:** Statistical
- **Syntax:** HYPGEOM.DIST(sample_s, number_sample, population_s, number_pop, cumulative)
- **Arguments:** sample_s, number_sample, population_s, number_pop — truncated to integers; cumulative — logical.
- **Returns:** Number
- **Semantics:** Hypergeometric probability (mass or cumulative) of sample_s successes when drawing number_sample items without replacement.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when the counts are inconsistent (for example sample_s greater than number_sample or population_s, or number_sample > number_pop).
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010 or later (no marker in list)
- **OpenFormula:** none (closest: HYPGEOMDIST)
- **Example:** =HYPGEOM.DIST(1,4,5,20,FALSE) → 0.469556244
- **Tier:** V2

### INTERCEPT
- **Category:** Statistical
- **Syntax:** INTERCEPT(known_y's, known_x's)
- **Arguments:** known_y's, known_x's — the same number of values, required.
- **Returns:** Number
- **Semantics:** y-intercept a of the least-squares line.
- **Errors:** `#N/A` for unequal or empty sets; `#DIV/0!` when the x values have zero variance [UNVERIFIED].
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** INTERCEPT
- **Example:** =INTERCEPT({2,4,6,8},{1,2,3,4}) → 0
- **Tier:** V1

### KURT
- **Category:** Statistical
- **Syntax:** KURT(number1, [number2], …)
- **Arguments:** number1…number255 — numbers, ranges or arrays.
- **Returns:** Number
- **Semantics:** Sample excess kurtosis, with the bias-corrected formula.
- **Errors:** `#DIV/0!` with fewer than four values or a zero standard deviation.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** KURT
- **Example:** =KURT({2,4,4,4,5,5,7,9}) → 0.940625
- **Tier:** V2

### LARGE
- **Category:** Statistical
- **Syntax:** LARGE(array, k)
- **Arguments:** array — numbers, range or array, required; k — position from the top, required.
- **Returns:** Number
- **Semantics:** The k-th largest value. LARGE(array,1) is the maximum.
- **Errors:** `#NUM!` for an empty array, k ≤ 0, or k greater than the number of values.
- **Array/spill:** An array of k lifts (for example top 3).
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** LARGE
- **Example:** =LARGE({2,4,4,4,5,5,7,9},2) → 7
- **Tier:** MVP

### LINEST
- **Category:** Statistical
- **Syntax:** LINEST(known_y's, [known_x's], [const], [stats])
- **Arguments:** known_y's — required; known_x's — optional, may hold several variables; const — logical, optional, default TRUE; stats — logical, optional, default FALSE (when TRUE, regression statistics are added).
- **Returns:** Array: {m_n,…,m_1,b}, or a 5-row block with stats = TRUE (standard errors, r², standard error of y, F, degrees of freedom, regression and residual sums of squares)
- **Semantics:** Multiple linear regression by least squares. Collinear x columns are detected and given zero coefficients [UNVERIFIED reference behavior].
- **Errors:** `#REF!` or `#VALUE!` for inconsistent dimensions [UNVERIFIED which].
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** LINEST
- **Example:** =LINEST({3,5,7,9},{1,2,3,4}) → {2,1} (slope 2, intercept 1)
- **Tier:** V2

### LOGEST
- **Category:** Statistical
- **Syntax:** LOGEST(known_y's, [known_x's], [const], [stats])
- **Arguments:** As for LINEST; known_y's must be positive.
- **Returns:** Array {m_n,…,m_1,b}, with stats when requested
- **Semantics:** Exponential regression y = b·m1^x1·…·mn^xn.
- **Errors:** `#NUM!` for y values ≤ 0 [UNVERIFIED].
- **Array/spill:** The result spills.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** LOGEST
- **Example:** =LOGEST({2,4,8,16},{1,2,3,4}) → {2,1}
- **Tier:** V2

### LOGNORM.DIST
- **Category:** Statistical
- **Syntax:** LOGNORM.DIST(x, mean, standard_dev, cumulative)
- **Arguments:** x > 0; mean of ln(x); standard_dev > 0; cumulative — logical.
- **Returns:** Number
- **Semantics:** Lognormal distribution: ln(x) is normal with the given parameters.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for x ≤ 0 or standard_dev ≤ 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: LOGNORMDIST)
- **Example:** =LOGNORM.DIST(2,0,1,TRUE) → 0.755891404
- **Tier:** V2

### LOGNORM.INV
- **Category:** Statistical
- **Syntax:** LOGNORM.INV(probability, mean, standard_dev)
- **Arguments:** probability in (0, 1); mean; standard_dev > 0.
- **Returns:** Number
- **Semantics:** Inverse of the cumulative lognormal distribution.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when out of range.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: LOGINV)
- **Example:** =LOGNORM.INV(0.5,0,1) → 1
- **Tier:** V2

### MAX
- **Category:** Statistical
- **Syntax:** MAX(number1, [number2], …)
- **Arguments:** number1…number255 — numbers, references, ranges or arrays.
- **Returns:** Number
- **Semantics:** Largest numeric value under the plain counting rules. Returns 0 when there are no numbers.
- **Errors:** Shared rules.
- **Array/spill:** Aggregates. Accepts 3-D references.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** MAX
- **Example:** =MAX({2,4,4,4,5,5,7,9}) → 9
- **Tier:** MVP

### MAXA
- **Category:** Statistical
- **Syntax:** MAXA(value1, [value2], …)
- **Arguments:** value1…value255.
- **Returns:** Number
- **Semantics:** Largest value under the "A" counting rules. Returns 0 when there are no values.
- **Errors:** Shared rules.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** MAXA
- **Example:** =MAXA(-1,FALSE) → 0
- **Tier:** V1

### MAXIFS
- **Category:** Statistical
- **Syntax:** MAXIFS(max_range, criteria_range1, criteria1, [criteria_range2, criteria2], …)
- **Arguments:** max_range — reference, required; 1 to 126 criteria_range/criteria pairs of the same shape as max_range.
- **Returns:** Number
- **Semantics:** Maximum of max_range where all criteria hold. Returns 0 when nothing matches.
- **Errors:** `#VALUE!` when the shapes differ.
- **Array/spill:** An array of criteria lifts.
- **Volatile:** N
- **Introduced:** Excel 2019
- **OpenFormula:** none
- **Example:** With A1:A4 = 100, 200, 300, 400 and B1:B4 = N, S, N, S: =MAXIFS(A1:A4,B1:B4,"N") → 300 (derived)
- **Tier:** MVP

### MEDIAN
- **Category:** Statistical
- **Syntax:** MEDIAN(number1, [number2], …)
- **Arguments:** number1…number255.
- **Returns:** Number
- **Semantics:** Middle value of the sorted numbers, or the average of the two middle values for an even count.
- **Errors:** `#NUM!` when there are no numbers [UNVERIFIED]. Shared rules.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** MEDIAN
- **Example:** =MEDIAN({2,4,4,4,5,5,7,9}) → 4.5
- **Tier:** MVP

### MIN
- **Category:** Statistical
- **Syntax:** MIN(number1, [number2], …)
- **Arguments:** number1…number255.
- **Returns:** Number
- **Semantics:** Smallest numeric value. Returns 0 when there are no numbers.
- **Errors:** Shared rules.
- **Array/spill:** Aggregates. Accepts 3-D references.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** MIN
- **Example:** =MIN({2,4,4,4,5,5,7,9}) → 2
- **Tier:** MVP

### MINA
- **Category:** Statistical
- **Syntax:** MINA(value1, [value2], …)
- **Arguments:** value1…value255.
- **Returns:** Number
- **Semantics:** Smallest value under the "A" rules (TRUE = 1; FALSE and text = 0). Returns 0 when there are no values.
- **Errors:** Shared rules.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** MINA
- **Example:** =MINA(3,TRUE) → 1
- **Tier:** V1

### MINIFS
- **Category:** Statistical
- **Syntax:** MINIFS(min_range, criteria_range1, criteria1, [criteria_range2, criteria2], …)
- **Arguments:** As for MAXIFS.
- **Returns:** Number
- **Semantics:** Minimum of min_range where all criteria hold. Returns 0 when nothing matches.
- **Errors:** `#VALUE!` when the shapes differ.
- **Array/spill:** An array of criteria lifts.
- **Volatile:** N
- **Introduced:** Excel 2019
- **OpenFormula:** none
- **Example:** With A1:A4 = 100, 200, 300, 400 and B1:B4 = N, S, N, S: =MINIFS(A1:A4,B1:B4,"S") → 200 (derived)
- **Tier:** MVP

### MODE.MULT
- **Category:** Statistical
- **Syntax:** MODE.MULT(number1, [number2], …)
- **Arguments:** number1…number254 — numbers, ranges or arrays.
- **Returns:** Vertical array
- **Semantics:** All values that share the highest frequency, in order of first occurrence [UNVERIFIED ordering rule].
- **Errors:** `#N/A` when no value repeats.
- **Array/spill:** The result spills vertically.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none
- **Example:** =MODE.MULT({1,1,2,2,3}) → {1;2}
- **Tier:** V2

### MODE.SNGL
- **Category:** Statistical
- **Syntax:** MODE.SNGL(number1, [number2], …)
- **Arguments:** number1…number254.
- **Returns:** Number
- **Semantics:** The most frequent value. On a tie, the first one encountered wins [UNVERIFIED tie rule].
- **Errors:** `#N/A` when no value repeats.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: MODE)
- **Example:** =MODE.SNGL({2,4,4,4,5,5,7,9}) → 4
- **Tier:** V1

### NEGBINOM.DIST
- **Category:** Statistical
- **Syntax:** NEGBINOM.DIST(number_f, number_s, probability_s, cumulative)
- **Arguments:** number_f ≥ 0 and number_s ≥ 1, both truncated; probability_s in [0, 1]; cumulative — logical.
- **Returns:** Number
- **Semantics:** Probability of number_f failures before the number_s-th success (mass or cumulative).
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when out of range.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: NEGBINOMDIST)
- **Example:** =NEGBINOM.DIST(2,3,0.5,FALSE) → 0.1875
- **Tier:** V2

### NORM.DIST
- **Category:** Statistical
- **Syntax:** NORM.DIST(x, mean, standard_dev, cumulative)
- **Arguments:** x; mean; standard_dev > 0; cumulative — logical. All required.
- **Returns:** Number
- **Semantics:** Normal distribution, cumulative or density.
- **Errors:** `#VALUE!` for non-numeric mean or standard_dev; `#NUM!` for standard_dev ≤ 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: NORMDIST)
- **Example:** =NORM.DIST(60,50,10,TRUE) → 0.841344746
- **Tier:** V1

### NORM.INV
- **Category:** Statistical
- **Syntax:** NORM.INV(probability, mean, standard_dev)
- **Arguments:** probability in (0, 1); mean; standard_dev > 0.
- **Returns:** Number
- **Semantics:** Inverse of the cumulative normal distribution.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when out of range.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: NORMINV)
- **Example:** =NORM.INV(0.975,50,10) → 69.5996398
- **Tier:** V1

### NORM.S.DIST
- **Category:** Statistical
- **Syntax:** NORM.S.DIST(z, cumulative)
- **Arguments:** z — num, required; cumulative — logical, required.
- **Returns:** Number
- **Semantics:** Standard normal distribution (mean 0, standard deviation 1), cumulative or density.
- **Errors:** `#VALUE!` for non-numeric z.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: LEGACY.NORMSDIST for the cumulative case)
- **Example:** =NORM.S.DIST(1.96,TRUE) → 0.975002105
- **Tier:** V1

### NORM.S.INV
- **Category:** Statistical
- **Syntax:** NORM.S.INV(probability)
- **Arguments:** probability in (0, 1), required.
- **Returns:** Number
- **Semantics:** Inverse of the standard normal cumulative distribution.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for probability ≤ 0 or ≥ 1.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: LEGACY.NORMSINV)
- **Example:** =NORM.S.INV(0.975) → 1.95996398
- **Tier:** V1

### PEARSON
- **Category:** Statistical
- **Syntax:** PEARSON(array1, array2)
- **Arguments:** array1, array2 — the same number of values, required.
- **Returns:** Number in [-1, 1]
- **Semantics:** Pearson product-moment correlation r, the same quantity as CORREL.
- **Errors:** `#N/A` for empty or unequal sets; `#DIV/0!` for zero variance [UNVERIFIED].
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** PEARSON
- **Example:** =PEARSON({1,2,3,4},{2,4,5,9}) → 0.964763821
- **Tier:** V2

### PERCENTILE.EXC
- **Category:** Statistical
- **Syntax:** PERCENTILE.EXC(array, k)
- **Arguments:** array — numbers, required; k in (0, 1) exclusive, required.
- **Returns:** Number
- **Semantics:** k-th percentile using rank k·(n+1), with linear interpolation between neighbors.
- **Errors:** `#NUM!` for an empty array, k ≤ 0, k ≥ 1, or k outside the range that can be interpolated; `#VALUE!` for non-numeric k.
- **Array/spill:** k lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none
- **Example:** =PERCENTILE.EXC({1,2,3,4,5,6,7,8,9},0.25) → 2.5
- **Tier:** V2

### PERCENTILE.INC
- **Category:** Statistical
- **Syntax:** PERCENTILE.INC(array, k)
- **Arguments:** array — numbers, required; k in [0, 1], required.
- **Returns:** Number
- **Semantics:** k-th percentile using rank k·(n−1)+1, with linear interpolation. 0 gives the minimum and 1 the maximum.
- **Errors:** `#NUM!` for an empty array or k outside [0, 1]; `#VALUE!` for non-numeric k.
- **Array/spill:** k lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: PERCENTILE)
- **Example:** =PERCENTILE.INC({1,2,3,4,5,6,7,8,9},0.25) → 3
- **Tier:** V1

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://support.microsoft.com/en-us/excel/functions/forecast-ets-stat-function
- https://support.microsoft.com/en-us/excel/forecast-and-forecast-linear-functions
- https://support.microsoft.com/en-us/excel/functions/frequency-function
- https://support.microsoft.com/en-us/excel/functions/gamma-function
- https://support.microsoft.com/en-us/excel/functions/gamma-dist-function
- https://support.microsoft.com/en-us/excel/functions/gamma-inv-function
- https://support.microsoft.com/en-us/excel/functions/gammaln-function
- https://support.microsoft.com/en-us/excel/functions/gammaln-precise-function
- https://support.microsoft.com/en-us/excel/functions/gauss-function
- https://support.microsoft.com/en-us/excel/functions/geomean-function
- https://support.microsoft.com/en-us/excel/functions/growth-function
- https://support.microsoft.com/en-us/excel/functions/harmean-function
- https://support.microsoft.com/en-us/excel/functions/hypgeom-dist-function
- https://support.microsoft.com/en-us/excel/functions/intercept-function
- https://support.microsoft.com/en-us/excel/functions/kurt-function
- https://support.microsoft.com/en-us/excel/functions/large-function
- https://support.microsoft.com/en-us/excel/functions/linest-function
- https://support.microsoft.com/en-us/excel/functions/logest-function
- https://support.microsoft.com/en-us/excel/functions/lognorm-dist-function
- https://support.microsoft.com/en-us/excel/functions/lognorm-inv-function
- https://support.microsoft.com/en-us/excel/functions/max-function
- https://support.microsoft.com/en-us/excel/functions/maxa-function
- https://support.microsoft.com/en-us/excel/functions/maxifs-function
- https://support.microsoft.com/en-us/excel/functions/median-function
- https://support.microsoft.com/en-us/excel/functions/min-function
- https://support.microsoft.com/en-us/excel/functions/mina-function
- https://support.microsoft.com/en-us/excel/functions/minifs-function
- https://support.microsoft.com/en-us/excel/functions/mode-mult-function
- https://support.microsoft.com/en-us/excel/functions/mode-sngl-function
- https://support.microsoft.com/en-us/excel/functions/negbinom-dist-function
- https://support.microsoft.com/en-us/excel/functions/norm-dist-function
- https://support.microsoft.com/en-us/excel/functions/norm-inv-function
- https://support.microsoft.com/en-us/excel/functions/norm-s-dist-function
- https://support.microsoft.com/en-us/excel/functions/norm-s-inv-function
- https://support.microsoft.com/en-us/excel/functions/pearson-function
- https://support.microsoft.com/en-us/excel/functions/percentile-exc-function
- https://support.microsoft.com/en-us/excel/functions/percentile-inc-function
