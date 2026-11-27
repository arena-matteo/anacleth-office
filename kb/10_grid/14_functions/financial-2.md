---
id: FN-FIN-2
title: Financial functions, part 2 (NPER – YIELDMAT)
app: grid
tiers_present: [MVP, V1, V2]
related_files: [kb/10_grid/14_functions/financial-1.md, kb/10_grid/14_functions/date-time.md]
sources_count: 30
function_count: 27
category_total: 55
---

# Financial functions, part 2 of 2

**Official list:** "Financial functions" section of https://support.microsoft.com/en-us/excel/excel-functions-by-category (55 entries, retrieved 2026-11-16). This part covers entries 29–55. The shared financial rules (sign convention, type, security-function errors, iterative solvers) are in the header of `financial-1.md`. Field conventions are in the header of `math-trig-1.md`.

### NPER
- **Category:** Financial
- **Syntax:** NPER(rate, pmt, pv, [fv], [type])
- **Arguments:** rate, pmt, pv — required; fv — optional, default 0; type — optional.
- **Returns:** Number
- **Semantics:** Number of periods needed to repay or accumulate under constant payments and rate.
- **Errors:** `#NUM!` when no solution exists (for example, the payment never covers the interest).
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** NPER
- **Example:** =NPER(0.05/12,-1000,50000) → 56.1842908
- **Tier:** MVP

### NPV
- **Category:** Financial
- **Syntax:** NPV(rate, value1, [value2], …)
- **Arguments:** rate — required; value1…value254 — cash flows at the end of each period, in order.
- **Returns:** Number
- **Semantics:** Σ value_i/(1+rate)^i, with i starting at 1, so the first flow is discounted one period. An initial investment at time 0 must be added outside NPV. Empty cells, logical values, text and errors inside references are ignored. Values typed directly as arguments are coerced.
- **Errors:** Errors typed directly as arguments propagate [UNVERIFIED].
- **Array/spill:** Aggregates its values.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** NPV
- **Example:** =NPV(0.08,300,400,500) → 1017.62943
- **Tier:** MVP

### ODDFPRICE
- **Category:** Financial
- **Syntax:** ODDFPRICE(settlement, maturity, issue, first_coupon, rate, yld, redemption, frequency, [basis])
- **Arguments:** All dates are required and must satisfy maturity > first_coupon > settlement > issue; rate, yld ≥ 0; redemption > 0; frequency; basis — optional.
- **Returns:** Number (price per 100)
- **Semantics:** Price of a bond with an odd (short or long) first coupon period.
- **Errors:** Security rules; `#NUM!` when the date order is violated.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ODDFPRICE
- **Example:** =ODDFPRICE(DATE(2008,11,11),DATE(2021,3,1),DATE(2008,10,15),DATE(2009,3,1),0.0785,0.0625,100,2,1) → 113.60 (rounded; result documented by the reference, not machine-checked: LibreOffice returned an error)
- **Tier:** V2

### ODDFYIELD
- **Category:** Financial
- **Syntax:** ODDFYIELD(settlement, maturity, issue, first_coupon, rate, pr, redemption, frequency, [basis])
- **Arguments:** As for ODDFPRICE, with pr (price) instead of yld.
- **Returns:** Number
- **Semantics:** Yield of a bond with an odd first period, found by iteration.
- **Errors:** Security rules; `#NUM!` when the date order is violated or there is no convergence.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ODDFYIELD
- **Example:** =ODDFYIELD(DATE(2008,11,11),DATE(2021,3,1),DATE(2008,10,15),DATE(2009,3,1),0.0575,84.5,100,2,0) → 0.0772 (rounded; documented by the reference, not machine-checked)
- **Tier:** V2

### ODDLPRICE
- **Category:** Financial
- **Syntax:** ODDLPRICE(settlement, maturity, last_interest, rate, yld, redemption, frequency, [basis])
- **Arguments:** maturity > settlement > last_interest; the other arguments as for ODDFPRICE.
- **Returns:** Number
- **Semantics:** Price of a bond with an odd last coupon period.
- **Errors:** Security rules; `#NUM!` when the date order is violated.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ODDLPRICE
- **Example:** =ODDLPRICE(DATE(2026,3,1),DATE(2026,9,15),DATE(2025,12,15),0.05,0.06,100,2,1) → 99.4418164
- **Tier:** V2

### ODDLYIELD
- **Category:** Financial
- **Syntax:** ODDLYIELD(settlement, maturity, last_interest, rate, pr, redemption, frequency, [basis])
- **Arguments:** As for ODDLPRICE, with pr instead of yld.
- **Returns:** Number
- **Semantics:** Yield of a bond with an odd last period.
- **Errors:** Security rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ODDLYIELD
- **Example:** =ODDLYIELD(DATE(2026,3,1),DATE(2026,9,15),DATE(2025,12,15),0.05,99,100,2,1) → 0.0684062313
- **Tier:** V2

### PDURATION
- **Category:** Financial
- **Syntax:** PDURATION(rate, pv, fv)
- **Arguments:** rate, pv, fv — all positive, required.
- **Returns:** Number
- **Semantics:** Periods needed to grow pv to fv at rate: (ln fv − ln pv)/ln(1+rate).
- **Errors:** `#NUM!` for non-positive values; `#VALUE!` for invalid types.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** PDURATION
- **Example:** =PDURATION(0.05,1000,2000) → 14.2066991
- **Tier:** V1

### PMT
- **Category:** Financial
- **Syntax:** PMT(rate, nper, pv, [fv], [type])
- **Arguments:** rate, nper, pv — required; fv — optional, default 0; type — optional.
- **Returns:** Number
- **Semantics:** Constant payment per period (principal plus interest) that repays pv, or reaches fv, over nper periods. With rate = 0: −(pv+fv)/nper.
- **Errors:** `#NUM!` for nper = 0 [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** PMT
- **Example:** =PMT(0.05/12,360,200000) → -1073.64325
- **Tier:** MVP

### PPMT
- **Category:** Financial
- **Syntax:** PPMT(rate, per, nper, pv, [fv], [type])
- **Arguments:** As for IPMT.
- **Returns:** Number
- **Semantics:** Principal part of the payment in period per. PPMT + IPMT = PMT.
- **Errors:** `#NUM!` when per is outside 1–nper.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** PPMT
- **Example:** =PPMT(0.05/12,1,360,200000) → -240.309913
- **Tier:** V1

### PRICE
- **Category:** Financial
- **Syntax:** PRICE(settlement, maturity, rate, yld, redemption, frequency, [basis])
- **Arguments:** Security dates; rate ≥ 0; yld ≥ 0; redemption > 0; frequency; basis — optional.
- **Returns:** Number (per 100 face value)
- **Semantics:** Price of a bond that pays periodic interest.
- **Errors:** Security rules (`#VALUE!` for invalid dates; `#NUM!` for negative yld or rate, redemption ≤ 0, bad frequency or basis, or settlement ≥ maturity).
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** PRICE
- **Example:** =PRICE(DATE(2026,1,1),DATE(2031,1,1),0.05,0.06,100,2,0) → 95.7348986
- **Tier:** V2

### PRICEDISC
- **Category:** Financial
- **Syntax:** PRICEDISC(settlement, maturity, discount, redemption, [basis])
- **Arguments:** Security dates; discount > 0; redemption > 0; basis — optional.
- **Returns:** Number
- **Semantics:** Price of a discounted security: redemption − discount × redemption × (days / year basis).
- **Errors:** Security rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** PRICEDISC
- **Example:** =PRICEDISC(DATE(2026,1,1),DATE(2026,7,1),0.05,100,2) → 97.4861111
- **Tier:** V2

### PRICEMAT
- **Category:** Financial
- **Syntax:** PRICEMAT(settlement, maturity, issue, rate, yld, [basis])
- **Arguments:** Security dates and issue; rate ≥ 0; yld ≥ 0; basis — optional.
- **Returns:** Number
- **Semantics:** Price of a security that pays interest at maturity.
- **Errors:** Security rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** PRICEMAT
- **Example:** =PRICEMAT(DATE(2026,3,1),DATE(2027,1,1),DATE(2026,1,1),0.05,0.06,0) → 99.1666667
- **Tier:** V2

### PV
- **Category:** Financial
- **Syntax:** PV(rate, nper, pmt, [fv], [type])
- **Arguments:** rate, nper, pmt — required; fv — optional, default 0; type — optional.
- **Returns:** Number
- **Semantics:** Present value of a constant payment stream and/or a future lump sum. It is the reference equation linking PV, FV, PMT, NPER and RATE.
- **Errors:** `#NUM!` or `#VALUE!` for invalid inputs.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** PV
- **Example:** =PV(0.05/12,360,-1073.64) → 199999.395
- **Tier:** MVP

### RATE
- **Category:** Financial
- **Syntax:** RATE(nper, pmt, pv, [fv], [type], [guess])
- **Arguments:** nper, pmt, pv — required; fv — optional, default 0; type — optional; guess — optional, default 0.1.
- **Returns:** Number (rate per period)
- **Semantics:** Solves the annuity equation for the rate by iteration. There can be zero or several solutions.
- **Errors:** `#NUM!` if the iteration has not settled within a tolerance of 0.0000001 after 20 passes.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** RATE
- **Example:** =RATE(360,-1073.64,200000)*12 → 0.0499997344
- **Tier:** MVP

### RECEIVED
- **Category:** Financial
- **Syntax:** RECEIVED(settlement, maturity, investment, discount, [basis])
- **Arguments:** Security dates; investment > 0; discount > 0; basis — optional.
- **Returns:** Number
- **Semantics:** Amount received at maturity: investment / (1 − discount × days / year basis).
- **Errors:** Security rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** RECEIVED
- **Example:** =RECEIVED(DATE(2026,1,1),DATE(2026,7,1),10000,0.05,2) → 10257.8715
- **Tier:** V2

### RRI
- **Category:** Financial
- **Syntax:** RRI(nper, pv, fv)
- **Arguments:** nper > 0; pv; fv. All required.
- **Returns:** Number
- **Semantics:** Equivalent compound growth rate: (fv/pv)^(1/nper) − 1.
- **Errors:** `#NUM!` for invalid values; `#VALUE!` for invalid types.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** RRI
- **Example:** =RRI(10,1000,2000) → 0.0717734625
- **Tier:** V1

### SLN
- **Category:** Financial
- **Syntax:** SLN(cost, salvage, life)
- **Arguments:** All required.
- **Returns:** Number
- **Semantics:** Straight-line depreciation per period: (cost − salvage)/life.
- **Errors:** `#DIV/0!` when life = 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SLN
- **Example:** =SLN(10000,1000,5) → 1800
- **Tier:** V1

### SYD
- **Category:** Financial
- **Syntax:** SYD(cost, salvage, life, per)
- **Arguments:** All required; per uses the same units as life.
- **Returns:** Number
- **Semantics:** Sum-of-years'-digits depreciation: (cost − salvage) × (life − per + 1) × 2 / (life × (life + 1)).
- **Errors:** `#NUM!` for per > life or non-positive values [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SYD
- **Example:** =SYD(10000,1000,5,1) → 3000
- **Tier:** V1

### TBILLEQ
- **Category:** Financial
- **Syntax:** TBILLEQ(settlement, maturity, discount)
- **Arguments:** settlement, maturity — maturity at most one year after settlement; discount > 0. All required.
- **Returns:** Number
- **Semantics:** Bond-equivalent yield of a Treasury bill.
- **Errors:** `#VALUE!` for invalid dates; `#NUM!` for discount ≤ 0, settlement > maturity, or a term longer than one year.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** TBILLEQ
- **Example:** =TBILLEQ(DATE(2026,1,1),DATE(2026,6,30),0.05) → 0.0519943020
- **Tier:** V2

### TBILLPRICE
- **Category:** Financial
- **Syntax:** TBILLPRICE(settlement, maturity, discount)
- **Arguments:** As for TBILLEQ.
- **Returns:** Number (per 100 face value)
- **Semantics:** 100 × (1 − discount × days/360).
- **Errors:** As for TBILLEQ.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** TBILLPRICE
- **Example:** =TBILLPRICE(DATE(2026,1,1),DATE(2026,6,30),0.05) → 97.5
- **Tier:** V2

### TBILLYIELD
- **Category:** Financial
- **Syntax:** TBILLYIELD(settlement, maturity, pr)
- **Arguments:** settlement, maturity — maturity at most one year after settlement; pr > 0, per 100.
- **Returns:** Number
- **Semantics:** (100 − pr)/pr × 360/days.
- **Errors:** As for TBILLEQ, with pr ≤ 0 giving `#NUM!`.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** TBILLYIELD
- **Example:** =TBILLYIELD(DATE(2026,1,1),DATE(2026,6,30),97.5) → 0.0512820513
- **Tier:** V2

### VDB
- **Category:** Financial
- **Syntax:** VDB(cost, salvage, life, start_period, end_period, [factor], [no_switch])
- **Arguments:** cost, salvage (≥ 0), life — required; start_period, end_period — fractional periods allowed, required; factor — optional, default 2; no_switch — logical, optional, default FALSE (switch to straight line when that gives more depreciation).
- **Returns:** Number
- **Semantics:** Declining-balance depreciation over any interval, including partial periods.
- **Errors:** `#NUM!` for negative arguments or start > end [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** VDB
- **Example:** =VDB(10000,1000,5,0,1.5) → 5200
- **Tier:** V1

### XIRR
- **Category:** Financial
- **Syntax:** XIRR(values, dates, [guess])
- **Arguments:** values — cash flows with at least one positive and one negative, required; dates — matching dates; the first date is the start and the others may be in any order, required; guess — optional, default 0.1.
- **Returns:** Number (annual rate)
- **Semantics:** Rate r such that Σ value_i/(1+r)^((date_i − date_1)/365) = 0, found by iteration.
- **Errors:** `#NUM!` when the sizes differ, a date precedes the first date, there is no sign change, or there is no convergence (100 iterations [UNVERIFIED]); `#VALUE!` for invalid dates.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** XIRR
- **Example:** =XIRR({-1000,600,600},{46023,46204,46388}) → 0.279332997 (the dates are 2026-01-01, 2026-07-01, 2027-01-01)
- **Tier:** V1

### XNPV
- **Category:** Financial
- **Syntax:** XNPV(rate, values, dates)
- **Arguments:** rate — required; values — required; dates — required, the first being the earliest.
- **Returns:** Number
- **Semantics:** Σ value_i/(1+rate)^((date_i − date_1)/365). The first flow is not discounted, unlike NPV.
- **Errors:** `#NUM!` when the sizes differ or a date precedes the first; `#VALUE!` for invalid dates.
- **Array/spill:** Consumes arrays.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** XNPV
- **Example:** =XNPV(0.08,{-1000,600,600},{46023,46204,46388}) → 133.088457
- **Tier:** V1

### YIELD
- **Category:** Financial
- **Syntax:** YIELD(settlement, maturity, rate, pr, redemption, frequency, [basis])
- **Arguments:** Security dates; rate ≥ 0; pr > 0; redemption > 0; frequency; basis — optional.
- **Returns:** Number
- **Semantics:** Yield of a periodic-coupon bond. Closed form when there is one coupon period or less, Newton iteration otherwise.
- **Errors:** Security rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** YIELD
- **Example:** =YIELD(DATE(2026,1,1),DATE(2031,1,1),0.05,95,100,2,0) → 0.0617762464
- **Tier:** V2

### YIELDDISC
- **Category:** Financial
- **Syntax:** YIELDDISC(settlement, maturity, pr, redemption, [basis])
- **Arguments:** Security dates; pr > 0; redemption > 0; basis — optional.
- **Returns:** Number
- **Semantics:** Annual yield of a discounted security: (redemption − pr)/pr × (year basis / days).
- **Errors:** Security rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** YIELDDISC
- **Example:** =YIELDDISC(DATE(2026,1,1),DATE(2026,7,1),97.5,100,2) → 0.0509987250
- **Tier:** V2

### YIELDMAT
- **Category:** Financial
- **Syntax:** YIELDMAT(settlement, maturity, issue, rate, pr, [basis])
- **Arguments:** Security dates and issue; rate ≥ 0; pr > 0; basis — optional.
- **Returns:** Number
- **Semantics:** Returns the yearly yield of a security whose interest is paid in one sum at maturity.
- **Errors:** Security rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** YIELDMAT
- **Example:** =YIELDMAT(DATE(2026,3,1),DATE(2027,1,1),DATE(2026,1,1),0.05,99,0) → 0.0621035058
- **Tier:** V2

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://support.microsoft.com/en-us/excel/functions/nper-function
- https://support.microsoft.com/en-us/excel/functions/npv-function
- https://support.microsoft.com/en-us/excel/functions/oddfprice-function
- https://support.microsoft.com/en-us/excel/functions/oddfyield-function
- https://support.microsoft.com/en-us/excel/functions/oddlprice-function
- https://support.microsoft.com/en-us/excel/functions/oddlyield-function
- https://support.microsoft.com/en-us/excel/functions/pduration-function
- https://support.microsoft.com/en-us/excel/functions/pmt-function
- https://support.microsoft.com/en-us/excel/functions/ppmt-function
- https://support.microsoft.com/en-us/excel/functions/price-function
- https://support.microsoft.com/en-us/excel/functions/pricedisc-function
- https://support.microsoft.com/en-us/excel/functions/pricemat-function
- https://support.microsoft.com/en-us/excel/functions/pv-function
- https://support.microsoft.com/en-us/excel/functions/rate-function
- https://support.microsoft.com/en-us/excel/functions/received-function
- https://support.microsoft.com/en-us/excel/functions/rri-function
- https://support.microsoft.com/en-us/excel/functions/sln-function
- https://support.microsoft.com/en-us/excel/functions/syd-function
- https://support.microsoft.com/en-us/excel/functions/tbilleq-function
- https://support.microsoft.com/en-us/excel/functions/tbillprice-function
- https://support.microsoft.com/en-us/excel/functions/tbillyield-function
- https://support.microsoft.com/en-us/excel/functions/vdb-function
- https://support.microsoft.com/en-us/excel/functions/xirr-function
- https://support.microsoft.com/en-us/excel/functions/xnpv-function
- https://support.microsoft.com/en-us/excel/functions/yield-function
- https://support.microsoft.com/en-us/excel/functions/yielddisc-function
- https://support.microsoft.com/en-us/excel/functions/yieldmat-function
