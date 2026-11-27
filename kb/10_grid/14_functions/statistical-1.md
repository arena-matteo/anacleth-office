---
id: FN-STAT-1
title: Statistical functions, part 1 (AVEDEV – FORECAST.ETS.SEASONALITY)
app: grid
tiers_present: [MVP, V1, V2]
related_files: [kb/10_grid/14_functions/statistical-2.md, kb/10_grid/14_functions/statistical-3.md, kb/10_grid/14_functions/compatibility.md, kb/10_grid/14_functions/math-trig-1.md]
sources_count: 41
function_count: 38
category_total: 111
---

# Statistical functions, part 1 of 3

**Official list:** "Statistical functions" section of https://support.microsoft.com/en-us/excel/excel-functions-by-category (111 entries, retrieved 2026-11-16). This part covers entries 1–38. Field conventions are defined in the header of `math-trig-1.md`. Criteria syntax for the *IF/*IFS functions is defined in the header of `math-trig-2.md`.

**Shared statistical rules** (apply unless an entry says otherwise):
- **Plain functions** (AVERAGE, STDEV.S and similar): numbers, and text or logical values typed directly as arguments, are counted. Inside ranges and arrays, only numbers count. Text, logical values and empty cells are ignored, while zeros count.
- **"A" variants** (AVERAGEA, MAXA, STDEVA and similar): in ranges, TRUE = 1, FALSE = 0 and text = 0. Empty cells are still ignored.
- **Error handling:** an error value anywhere in the data propagates; text typed directly that cannot be converted gives `#VALUE!`.
- **Distribution functions** with a `cumulative` argument return the cumulative distribution when it is TRUE and the density or mass function when it is FALSE.
- **Inverse functions** search iteratively, so their precision depends on the matching distribution function. A search that does not converge gives `#N/A`.

**Planner note:** the distribution, inverse and test functions need numerically robust special functions (incomplete beta and gamma, error function). To match reference results to about 15 digits, an accuracy test set is needed. The FORECAST.ETS family implements a specific exponential-smoothing (AAA) variant whose internal details are not published.

### AVEDEV
- **Category:** Statistical
- **Syntax:** AVEDEV(number1, [number2], …)
- **Arguments:** number1…number255 — numbers, ranges or arrays; number1 required.
- **Returns:** Number
- **Semantics:** Mean of the absolute deviations from the arithmetic mean: Σ|x − x̄| / n.
- **Errors:** Shared rules. No numbers gives `#NUM!` [UNVERIFIED].
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** AVEDEV
- **Example:** =AVEDEV({2,4,4,4,5,5,7,9}) → 1.5
- **Tier:** V1

### AVERAGE
- **Category:** Statistical
- **Syntax:** AVERAGE(number1, [number2], …)
- **Arguments:** number1…number255 — numbers, references, ranges or arrays; number1 required.
- **Returns:** Number
- **Semantics:** Arithmetic mean of the numeric values, following the plain-function counting rules.
- **Errors:** `#DIV/0!` when there are no numbers. Errors propagate.
- **Array/spill:** Aggregates. Accepts 3-D references.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** AVERAGE
- **Example:** =AVERAGE({2,4,4,4,5,5,7,9}) → 5
- **Tier:** MVP

### AVERAGEA
- **Category:** Statistical
- **Syntax:** AVERAGEA(value1, [value2], …)
- **Arguments:** value1…value255 — values, references, ranges or arrays.
- **Returns:** Number
- **Semantics:** Mean following the "A" counting rules (logical values and text in ranges count as 1/0/0).
- **Errors:** `#DIV/0!` when there are no countable values. Errors propagate.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** AVERAGEA
- **Example:** =AVERAGEA(2,4,TRUE) → 2.33333333
- **Tier:** V1

### AVERAGEIF
- **Category:** Statistical
- **Syntax:** AVERAGEIF(range, criteria, [average_range])
- **Arguments:** range — reference, required; criteria — criterion, required; average_range — reference, optional, default range. An empty criteria cell counts as 0.
- **Returns:** Number
- **Semantics:** Mean of the cells in average_range whose matching cell in range meets the criterion. TRUE/FALSE in range are ignored, and so are empty cells in average_range.
- **Errors:** `#DIV/0!` when no cell matches, or when range is blank or text.
- **Array/spill:** An array of criteria lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** AVERAGEIF
- **Example:** With A1:A4 = 5, 15, 25, 35: =AVERAGEIF(A1:A4,">10") → 25 (derived)
- **Tier:** MVP

### AVERAGEIFS
- **Category:** Statistical
- **Syntax:** AVERAGEIFS(average_range, criteria_range1, criteria1, [criteria_range2, criteria2], …)
- **Arguments:** average_range — reference, required; 1 to 127 criteria_range/criteria pairs, each criteria_range the same shape as average_range.
- **Returns:** Number
- **Semantics:** Mean of the cells of average_range where every criterion holds. TRUE counts as 1 and FALSE as 0 in criteria ranges. An empty criteria cell counts as 0.
- **Errors:** `#DIV/0!` when nothing matches or average_range is blank or text; `#VALUE!` when the shapes differ.
- **Array/spill:** An array of criteria lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 (not a [MS-XLSX] future function; the official list shows a "2019" marker [UNVERIFIED reason])
- **OpenFormula:** AVERAGEIFS
- **Example:** With A1:A4 = 100, 200, 300, 400 and B1:B4 = N, S, N, S: =AVERAGEIFS(A1:A4,B1:B4,"N") → 200 (derived)
- **Tier:** MVP

### BETA.DIST
- **Category:** Statistical
- **Syntax:** BETA.DIST(x, alpha, beta, cumulative, [A], [B])
- **Arguments:** x — num in [A, B], required; alpha > 0 and beta > 0, required; cumulative — logical, required; A — optional, default 0; B — optional, default 1.
- **Returns:** Number
- **Semantics:** Beta distribution (cumulative or density) on the interval [A, B].
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` if alpha ≤ 0, beta ≤ 0, x < A, x > B, or A = B.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: BETADIST)
- **Example:** =BETA.DIST(0.4,2,3,TRUE) → 0.5248
- **Tier:** V2

### BETA.INV
- **Category:** Statistical
- **Syntax:** BETA.INV(probability, alpha, beta, [A], [B])
- **Arguments:** probability in (0, 1]; alpha > 0; beta > 0; A, B — optional bounds, defaults 0 and 1.
- **Returns:** Number
- **Semantics:** Inverse of the cumulative BETA.DIST.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for alpha ≤ 0, beta ≤ 0, or probability ≤ 0 or > 1.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: BETAINV)
- **Example:** =BETA.INV(0.5248,2,3) → 0.4
- **Tier:** V2

### BINOM.DIST
- **Category:** Statistical
- **Syntax:** BINOM.DIST(number_s, trials, probability_s, cumulative)
- **Arguments:** number_s, trials — truncated to integers; probability_s in [0, 1]; cumulative — logical. All required.
- **Returns:** Number
- **Semantics:** Binomial probability of exactly number_s successes (mass), or of at most number_s successes (cumulative).
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` if number_s < 0, number_s > trials, or probability_s is outside [0, 1].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: BINOMDIST)
- **Example:** =BINOM.DIST(3,10,0.5,FALSE) → 0.1171875
- **Tier:** V1

### BINOM.DIST.RANGE
- **Category:** Statistical
- **Syntax:** BINOM.DIST.RANGE(trials, probability_s, number_s, [number_s2])
- **Arguments:** trials ≥ 0; probability_s in [0, 1]; number_s in [0, trials]; number_s2 — optional, in [number_s, trials].
- **Returns:** Number
- **Semantics:** Probability that the number of successes is exactly number_s, or lies between number_s and number_s2 inclusive.
- **Errors:** `#NUM!` when constraints are violated; `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** BINOM.DIST.RANGE
- **Example:** =BINOM.DIST.RANGE(10,0.5,3,5) → 0.568359375 (computed by hand as 582/1024; LibreOffice did not resolve this name)
- **Tier:** V2

### BINOM.INV
- **Category:** Statistical
- **Syntax:** BINOM.INV(trials, probability_s, alpha)
- **Arguments:** trials ≥ 0, truncated; probability_s in (0, 1); alpha in (0, 1).
- **Returns:** Number
- **Semantics:** Smallest k for which the cumulative binomial probability is ≥ alpha.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when constraints are violated.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: CRITBINOM)
- **Example:** =BINOM.INV(10,0.5,0.5) → 5
- **Tier:** V2

### CHISQ.DIST
- **Category:** Statistical
- **Syntax:** CHISQ.DIST(x, deg_freedom, cumulative)
- **Arguments:** x ≥ 0; deg_freedom — truncated, 1 to 10^10; cumulative — logical.
- **Returns:** Number
- **Semantics:** Left-tailed chi-squared distribution (cumulative) or its density.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for x < 0 or deg_freedom out of range.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: CHISQDIST)
- **Example:** =CHISQ.DIST(3,2,TRUE) → 0.776869840
- **Tier:** V2

### CHISQ.DIST.RT
- **Category:** Statistical
- **Syntax:** CHISQ.DIST.RT(x, deg_freedom)
- **Arguments:** x ≥ 0; deg_freedom — truncated, 1 to 10^10.
- **Returns:** Number
- **Semantics:** Right-tail probability P(X > x) of the chi-squared distribution.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for deg_freedom out of range or x < 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: LEGACY.CHIDIST)
- **Example:** =CHISQ.DIST.RT(3,2) → 0.223130160
- **Tier:** V2

### CHISQ.INV
- **Category:** Statistical
- **Syntax:** CHISQ.INV(probability, deg_freedom)
- **Arguments:** probability in [0, 1]; deg_freedom — truncated, 1 to 10^10.
- **Returns:** Number
- **Semantics:** Inverse of the left-tailed cumulative chi-squared distribution.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when out of range.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: CHISQINV)
- **Example:** =CHISQ.INV(0.95,2) → 5.99146455
- **Tier:** V2

### CHISQ.INV.RT
- **Category:** Statistical
- **Syntax:** CHISQ.INV.RT(probability, deg_freedom)
- **Arguments:** probability in [0, 1]; deg_freedom ≥ 1, truncated.
- **Returns:** Number
- **Semantics:** x such that CHISQ.DIST.RT(x, deg_freedom) = probability.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when out of range; `#N/A` if the search does not converge within 64 iterations.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: LEGACY.CHIINV)
- **Example:** =CHISQ.INV.RT(0.05,2) → 5.99146455
- **Tier:** V2

### CHISQ.TEST
- **Category:** Statistical
- **Syntax:** CHISQ.TEST(actual_range, expected_range)
- **Arguments:** actual_range, expected_range — ranges or arrays of the same size, required.
- **Returns:** Number
- **Semantics:** p-value of the chi-squared test of independence. The statistic is Σ(A−E)²/E, with degrees of freedom (r−1)(c−1), or n−1 for a single row or column.
- **Errors:** `#N/A` when sizes differ; `#DIV/0!` for zero expected values [UNVERIFIED].
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: LEGACY.CHITEST)
- **Example:** =CHISQ.TEST({10,20;30,40},{12,18;28,42}) → 0.372998484
- **Tier:** V2

### CONFIDENCE.NORM
- **Category:** Statistical
- **Syntax:** CONFIDENCE.NORM(alpha, standard_dev, size)
- **Arguments:** alpha in (0, 1); standard_dev > 0; size ≥ 1, truncated.
- **Returns:** Number
- **Semantics:** Half-width of the confidence interval for a mean with known σ: z(1−alpha/2)·σ/√n.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when out of range.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: CONFIDENCE)
- **Example:** =CONFIDENCE.NORM(0.05,2,16) → 0.979981992
- **Tier:** V1

### CONFIDENCE.T
- **Category:** Statistical
- **Syntax:** CONFIDENCE.T(alpha, standard_dev, size)
- **Arguments:** As for CONFIDENCE.NORM.
- **Returns:** Number
- **Semantics:** Half-width of the confidence interval using Student's t with size−1 degrees of freedom.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when out of range; `#DIV/0!` when size = 1.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none
- **Example:** =CONFIDENCE.T(0.05,2,16) → 1.06572477
- **Tier:** V2

### CORREL
- **Category:** Statistical
- **Syntax:** CORREL(array1, array2)
- **Arguments:** array1, array2 — ranges or arrays with the same number of values, required.
- **Returns:** Number in [-1, 1]
- **Semantics:** Pearson correlation coefficient. Pairs with non-numeric entries are skipped.
- **Errors:** `#N/A` when the counts differ; `#DIV/0!` when either set is empty or has zero standard deviation.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** CORREL
- **Example:** =CORREL({1,2,3,4},{2,4,5,9}) → 0.964763821
- **Tier:** V1

### COUNT
- **Category:** Statistical
- **Syntax:** COUNT(value1, [value2], …)
- **Arguments:** value1…value255 — any values, references, ranges or arrays.
- **Returns:** Number
- **Semantics:** Counts numbers, including dates. Values typed directly that are numbers, logical values, or text that converts to a number are counted. In ranges and arrays, only numbers count.
- **Errors:** none (errors and text are simply not counted)
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** COUNT
- **Example:** =COUNT(1,"x",TRUE,{2,3}) → 4
- **Tier:** MVP

### COUNTA
- **Category:** Statistical
- **Syntax:** COUNTA(value1, [value2], …)
- **Arguments:** value1…value255 — any values, references, ranges or arrays.
- **Returns:** Number
- **Semantics:** Counts non-empty values of any type, including errors and "" returned by formulas. Truly empty cells are not counted.
- **Errors:** none
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** COUNTA
- **Example:** =COUNTA(1,"x","",{2,3}) → 5
- **Tier:** MVP

### COUNTBLANK
- **Category:** Statistical
- **Syntax:** COUNTBLANK(range)
- **Arguments:** range — reference, required.
- **Returns:** Number
- **Semantics:** Counts empty cells, plus cells whose formula returns "". Zeros are not blank.
- **Errors:** A non-reference argument is rejected [UNVERIFIED error type].
- **Array/spill:** Reference only.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** COUNTBLANK
- **Example:** With A1:A4 = 3, empty, ="", 0: =COUNTBLANK(A1:A4) → 2 (derived)
- **Tier:** MVP

### COUNTIF
- **Category:** Statistical
- **Syntax:** COUNTIF(range, criteria)
- **Arguments:** range — reference, required; criteria — criterion, required.
- **Returns:** Number
- **Semantics:** Counts cells of range that meet the criterion.
- **Errors:** Criteria longer than 255 characters give wrong results (reference limitation).
- **Array/spill:** An array of criteria lifts (for example, counts per category spill).
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** COUNTIF
- **Example:** With A1:A5 = apple, Apple, pear, apricot, plum: =COUNTIF(A1:A5,"ap*") → 3 (derived)
- **Tier:** MVP

### COUNTIFS
- **Category:** Statistical
- **Syntax:** COUNTIFS(criteria_range1, criteria1, [criteria_range2, criteria2], …)
- **Arguments:** 1 to 127 range/criteria pairs; every range has the same number of rows and columns as the first.
- **Returns:** Number
- **Semantics:** Counts the positions where all criteria hold. An empty criterion cell counts as 0.
- **Errors:** `#VALUE!` when the range shapes differ.
- **Array/spill:** An array of criteria lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 (not a [MS-XLSX] future function; the official list shows a "2019" marker [UNVERIFIED reason])
- **OpenFormula:** COUNTIFS
- **Example:** With A1:A4 = N, S, N, S and B1:B4 = 2024, 2024, 2025, 2025: =COUNTIFS(A1:A4,"N",B1:B4,">2024") → 1 (derived)
- **Tier:** MVP

### COVARIANCE.P
- **Category:** Statistical
- **Syntax:** COVARIANCE.P(array1, array2)
- **Arguments:** array1, array2 — same number of numeric values, required.
- **Returns:** Number
- **Semantics:** Population covariance: Σ(x−x̄)(y−ȳ)/n.
- **Errors:** `#N/A` when the counts differ; `#DIV/0!` when empty.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: COVAR)
- **Example:** =COVARIANCE.P({1,2,3,4},{2,4,5,9}) → 2.75
- **Tier:** V2

### COVARIANCE.S
- **Category:** Statistical
- **Syntax:** COVARIANCE.S(array1, array2)
- **Arguments:** As for COVARIANCE.P.
- **Returns:** Number
- **Semantics:** Sample covariance: Σ(x−x̄)(y−ȳ)/(n−1).
- **Errors:** `#N/A` when the counts differ; `#DIV/0!` when empty or with only one pair.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none
- **Example:** =COVARIANCE.S({1,2,3,4},{2,4,5,9}) → 3.66666667
- **Tier:** V2

### DEVSQ
- **Category:** Statistical
- **Syntax:** DEVSQ(number1, [number2], …)
- **Arguments:** number1…number255 — numbers, ranges or arrays.
- **Returns:** Number
- **Semantics:** Sum of squared deviations from the mean: Σ(x−x̄)².
- **Errors:** Shared rules. No numbers gives `#NUM!` [UNVERIFIED].
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DEVSQ
- **Example:** =DEVSQ({2,4,4,4,5,5,7,9}) → 32
- **Tier:** V1

### EXPON.DIST
- **Category:** Statistical
- **Syntax:** EXPON.DIST(x, lambda, cumulative)
- **Arguments:** x ≥ 0; lambda > 0; cumulative — logical.
- **Returns:** Number
- **Semantics:** Exponential distribution: 1−e^(−λx) when cumulative, λe^(−λx) otherwise.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for x < 0 or lambda ≤ 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: EXPONDIST)
- **Example:** =EXPON.DIST(1,0.5,TRUE) → 0.393469340
- **Tier:** V2

### F.DIST
- **Category:** Statistical
- **Syntax:** F.DIST(x, deg_freedom1, deg_freedom2, cumulative)
- **Arguments:** x ≥ 0; deg_freedom1, deg_freedom2 ≥ 1, truncated; cumulative — logical.
- **Returns:** Number
- **Semantics:** Left-tailed F distribution (cumulative) or its density.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for x < 0 or degrees of freedom < 1.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: FDIST, which is left-tailed in OpenFormula [UNVERIFIED])
- **Example:** =F.DIST(2,5,10,TRUE) → 0.835805049
- **Tier:** V2

### F.DIST.RT
- **Category:** Statistical
- **Syntax:** F.DIST.RT(x, deg_freedom1, deg_freedom2)
- **Arguments:** As for F.DIST, without cumulative.
- **Returns:** Number
- **Semantics:** Right-tail probability P(F > x).
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for x < 0 or degrees of freedom < 1.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: LEGACY.FDIST)
- **Example:** =F.DIST.RT(2,5,10) → 0.164194951
- **Tier:** V2

### F.INV
- **Category:** Statistical
- **Syntax:** F.INV(probability, deg_freedom1, deg_freedom2)
- **Arguments:** probability in [0, 1]; degrees of freedom ≥ 1, truncated.
- **Returns:** Number
- **Semantics:** Inverse of the left-tailed cumulative F distribution.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when out of range.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: FINV)
- **Example:** =F.INV(0.95,5,10) → 3.32583453
- **Tier:** V2

### F.INV.RT
- **Category:** Statistical
- **Syntax:** F.INV.RT(probability, deg_freedom1, deg_freedom2)
- **Arguments:** probability in [0, 1]; deg_freedom1 ≥ 1; deg_freedom2 in [1, 10^10).
- **Returns:** Number
- **Semantics:** x such that F.DIST.RT(x, …) = probability. Commonly used for critical F values.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when out of range.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: LEGACY.FINV)
- **Example:** =F.INV.RT(0.05,5,10) → 3.32583453
- **Tier:** V2

### F.TEST
- **Category:** Statistical
- **Syntax:** F.TEST(array1, array2)
- **Arguments:** array1, array2 — numeric data sets, required.
- **Returns:** Number
- **Semantics:** Two-tailed probability that the variances of the two samples are not significantly different.
- **Errors:** `#DIV/0!` when either set has fewer than 2 values or zero variance.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: FTEST)
- **Example:** =F.TEST({2,4,4,4,5,5,7,9},{1,3,5,7,9,11}) → 0.176807760
- **Tier:** V2

### FISHER
- **Category:** Statistical
- **Syntax:** FISHER(x)
- **Arguments:** x — num strictly between -1 and 1, required.
- **Returns:** Number
- **Semantics:** Fisher transformation ½·ln((1+x)/(1−x)).
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for x ≤ -1 or x ≥ 1.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** FISHER
- **Example:** =FISHER(0.5) → 0.549306144
- **Tier:** V2

### FISHERINV
- **Category:** Statistical
- **Syntax:** FISHERINV(y)
- **Arguments:** y — num, required.
- **Returns:** Number
- **Semantics:** Inverse Fisher transformation (e^(2y)−1)/(e^(2y)+1).
- **Errors:** `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** FISHERINV
- **Example:** =FISHERINV(0.549306144) → 0.5
- **Tier:** V2

### FORECAST
- **Category:** Statistical (also listed under Compatibility)
- **Syntax:** FORECAST(x, known_y's, known_x's)
- **Arguments:** x — num, required; known_y's, known_x's — same number of values, required.
- **Returns:** Number
- **Semantics:** Linear-regression prediction a + b·x. Identical to FORECAST.LINEAR. Since Excel 2016 the reference keeps FORECAST for compatibility.
- **Errors:** `#VALUE!` for non-numeric x; `#N/A` for empty or unequal sets; `#DIV/0!` when the variance of known_x's is 0.
- **Array/spill:** x lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** FORECAST
- **Example:** =FORECAST(5,{2,4,6,8},{1,2,3,4}) → 10
- **Tier:** V1

### FORECAST.ETS
- **Category:** Statistical
- **Syntax:** FORECAST.ETS(target_date, values, timeline, [seasonality], [data_completion], [aggregation])
- **Arguments:**
  - target_date — date or number not before the end of timeline, required.
  - values — historical values, required.
  - timeline — numeric or date series with a constant non-zero step (it may be unsorted), required.
  - seasonality — optional: 1 = detect automatically (default); 0 = none; n = pattern length, at most 8,760.
  - data_completion — optional: 1 = fill missing points with the average of their neighbors (default); 0 = treat them as zero. Up to 30% of points may be missing.
  - aggregation — optional: how values sharing a timestamp are combined; 0 = AVERAGE (default), and other codes select SUM, COUNT, COUNTA, MIN, MAX and MEDIAN [UNVERIFIED code numbers].
- **Returns:** Number
- **Semantics:** Forecast using additive error, trend and seasonality exponential smoothing (AAA ETS).
- **Errors:** `#NUM!` for a target before the end of the timeline, no constant step, or invalid seasonality; `#VALUE!` for duplicate timeline values; `#N/A` when timeline and values have different sizes.
- **Array/spill:** target_date lifts.
- **Volatile:** N
- **Introduced:** Excel 2016
- **OpenFormula:** none
- **Example:** =FORECAST.ETS(6,{10,20,30,40,50},{1,2,3,4,5},0) → 60 (LibreOffice result; numeric parity with the reference ETS implementation [UNVERIFIED])
- **Tier:** V2

### FORECAST.ETS.CONFINT
- **Category:** Statistical
- **Syntax:** FORECAST.ETS.CONFINT(target_date, values, timeline, [confidence_level], [seasonality], [data_completion], [aggregation])
- **Arguments:** As for FORECAST.ETS, plus confidence_level in (0, 1), default 0.95.
- **Returns:** Number
- **Semantics:** Half-width of the confidence interval around the FORECAST.ETS value at target_date.
- **Errors:** As for FORECAST.ETS; `#NUM!` for confidence_level outside (0, 1).
- **Array/spill:** target_date lifts.
- **Volatile:** N
- **Introduced:** Excel 2016
- **OpenFormula:** none
- **Example:** =FORECAST.ETS.CONFINT(6,{10,20,30,40,50},{1,2,3,4,5},0.95,0) → 0 for a perfectly linear series (LibreOffice result [UNVERIFIED parity])
- **Tier:** V2

### FORECAST.ETS.SEASONALITY
- **Category:** Statistical
- **Syntax:** FORECAST.ETS.SEASONALITY(values, timeline, [data_completion], [aggregation])
- **Arguments:** As for FORECAST.ETS.
- **Returns:** Number
- **Semantics:** Length of the seasonal pattern that automatic detection finds. It is the same value FORECAST.ETS uses with the same inputs.
- **Errors:** As for FORECAST.ETS.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2016
- **OpenFormula:** none
- **Example:** =FORECAST.ETS.SEASONALITY({1,5,9,1,5,9,1,5,9,1,5,9},{1,2,3,4,5,6,7,8,9,10,11,12}) → 3 (LibreOffice result [UNVERIFIED parity])
- **Tier:** V2

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://support.microsoft.com/en-us/excel/functions/avedev-function
- https://support.microsoft.com/en-us/excel/functions/average-function
- https://support.microsoft.com/en-us/excel/functions/averagea-function
- https://support.microsoft.com/en-us/excel/functions/averageif-function
- https://support.microsoft.com/en-us/excel/functions/averageifs-function
- https://support.microsoft.com/en-us/excel/functions/beta-dist-function
- https://support.microsoft.com/en-us/excel/functions/beta-inv-function
- https://support.microsoft.com/en-us/excel/functions/binom-dist-function
- https://support.microsoft.com/en-us/excel/functions/binom-dist-range-function
- https://support.microsoft.com/en-us/excel/functions/binom-inv-function
- https://support.microsoft.com/en-us/excel/functions/chisq-dist-function
- https://support.microsoft.com/en-us/excel/functions/chisq-dist-rt-function
- https://support.microsoft.com/en-us/excel/functions/chisq-inv-function
- https://support.microsoft.com/en-us/excel/functions/chisq-inv-rt-function
- https://support.microsoft.com/en-us/excel/functions/chisq-test-function
- https://support.microsoft.com/en-us/excel/functions/confidence-norm-function
- https://support.microsoft.com/en-us/excel/functions/confidence-t-function
- https://support.microsoft.com/en-us/excel/functions/correl-function
- https://support.microsoft.com/en-us/excel/functions/count-function
- https://support.microsoft.com/en-us/excel/functions/counta-function
- https://support.microsoft.com/en-us/excel/functions/countblank-function
- https://support.microsoft.com/en-us/excel/get-started/use-the-countif-function-in-microsoft-excel
- https://support.microsoft.com/en-us/excel/functions/countifs-function
- https://support.microsoft.com/en-us/excel/functions/covariance-p-function
- https://support.microsoft.com/en-us/excel/functions/covariance-s-function
- https://support.microsoft.com/en-us/excel/functions/devsq-function
- https://support.microsoft.com/en-us/excel/functions/expon-dist-function
- https://support.microsoft.com/en-us/excel/functions/f-dist-function
- https://support.microsoft.com/en-us/excel/functions/f-dist-rt-function
- https://support.microsoft.com/en-us/excel/functions/f-inv-function
- https://support.microsoft.com/en-us/excel/functions/f-inv-rt-function
- https://support.microsoft.com/en-us/excel/functions/f-test-function
- https://support.microsoft.com/en-us/excel/functions/fisher-function
- https://support.microsoft.com/en-us/excel/functions/fisherinv-function
- https://support.microsoft.com/en-us/excel/forecast-and-forecast-linear-functions
- https://support.microsoft.com/en-us/excel/functions/forecast-ets-function
- https://support.microsoft.com/en-us/excel/functions/forecast-ets-confint-function
- https://support.microsoft.com/en-us/excel/functions/forecast-ets-seasonality-function
