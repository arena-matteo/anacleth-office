---
id: FN-FIN-1
title: Financial functions, part 1 (ACCRINT – NOMINAL)
app: grid
tiers_present: [MVP, V1, V2]
related_files: [kb/10_grid/14_functions/financial-2.md, kb/10_grid/14_functions/date-time.md]
sources_count: 31
function_count: 28
category_total: 55
---

# Financial functions, part 1 of 2

**Official list:** "Financial functions" section of https://support.microsoft.com/en-us/excel/excel-functions-by-category (55 entries, retrieved 2026-11-16). This part covers entries 1–28 and `financial-2.md` covers entries 29–55. Field conventions are in the header of `math-trig-1.md`. Day-count bases (0–4) are defined in the header of `date-time.md`.

**Shared financial rules:**
- **Cash-flow sign convention:** money paid out is negative and money received is positive. Rate and periods must use the same unit (a monthly rate needs a number of months).
- **type:** 0 or omitted = payments at the end of each period; 1 = payments at the beginning.
- **Security functions** (those with settlement and maturity dates):
  - settlement, maturity, issue, frequency and basis are truncated to integers.
  - An invalid date gives `#VALUE!`.
  - settlement ≥ maturity gives `#NUM!`.
  - frequency other than 1 (annual), 2 (semiannual) or 4 (quarterly) gives `#NUM!`.
  - basis outside 0–4 gives `#NUM!`.
  - A negative rate or yield, or a non-positive price or redemption, gives `#NUM!`.
  - Prices and redemptions are per 100 of face value.
- **Iterative solvers** (IRR, RATE, XIRR, YIELD and others) start from a guess and give `#NUM!` when they do not converge.

**Example verification:** examples were recomputed with LibreOffice unless marked otherwise. Dates are written with DATE(). Display formatting such as currency or percent is not part of the value.

### ACCRINT
- **Category:** Financial
- **Syntax:** ACCRINT(issue, first_interest, settlement, rate, par, frequency, [basis], [calc_method])
- **Arguments:**
  - issue, first_interest, settlement — dates, required.
  - rate — annual coupon > 0, required; par — par value > 0, required (1,000 when omitted per the reference, although it is documented as required).
  - frequency — 1, 2 or 4, required; basis — optional.
  - calc_method — logical, optional, default TRUE: accrue from issue. FALSE accrues from first_interest when settlement is after it.
- **Returns:** Number
- **Semantics:** Interest accrued on a periodic-coupon security up to settlement.
- **Errors:** Security rules; `#NUM!` for rate ≤ 0 or par ≤ 0; issue ≥ settlement gives `#NUM!`.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ACCRINT
- **Example:** =ACCRINT(DATE(2026,1,1),DATE(2026,7,1),DATE(2026,4,1),0.06,1000,2,0) → 15
- **Tier:** V2

### ACCRINTM
- **Category:** Financial
- **Syntax:** ACCRINTM(issue, settlement, rate, par, [basis])
- **Arguments:** issue — required; settlement — the maturity date, required; rate > 0; par > 0; basis — optional.
- **Returns:** Number
- **Semantics:** Interest accrued on a security that pays at maturity: par × rate × (days / year basis).
- **Errors:** Security rules; `#NUM!` for rate ≤ 0, par ≤ 0, or issue ≥ settlement.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ACCRINTM
- **Example:** =ACCRINTM(DATE(2026,1,1),DATE(2026,7,1),0.06,1000,0) → 30
- **Tier:** V2

### AMORDEGRC
- **Category:** Financial
- **Syntax:** AMORDEGRC(cost, date_purchased, first_period, salvage, period, rate, [basis])
- **Arguments:** cost; date_purchased; first_period (end date of the first period); salvage; period; rate — all required. basis — optional: 0 = 360 days (NASD), 1 = actual, 3 = 365 days, 4 = 360 days (European); basis 2 is not allowed.
- **Returns:** Number
- **Semantics:** Depreciation for one accounting period under the French accounting system, with a degressive coefficient that depends on asset life (1.5, 2, 2.5). It prorates a mid-period purchase. The reference marks it as deprecated and kept only for old workbooks.
- **Errors:** `#NUM!` for basis 2, an asset life in the 0–1, 1–2, 2–3 or 4–5 ranges, or invalid inputs [UNVERIFIED exact list].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** none
- **Example:** =AMORDEGRC(2400,DATE(2026,8,19),DATE(2026,12,31),300,1,0.15,1) → 776
- **Tier:** V2

### AMORLINC
- **Category:** Financial
- **Syntax:** AMORLINC(cost, date_purchased, first_period, salvage, period, rate, [basis])
- **Arguments:** As for AMORDEGRC.
- **Returns:** Number
- **Semantics:** Linear depreciation for one period under the French accounting system, prorating a mid-period purchase.
- **Errors:** `#NUM!` for invalid inputs or basis 2 [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** AMORLINC
- **Example:** =AMORLINC(2400,DATE(2026,8,19),DATE(2026,12,31),300,1,0.15,1) → 360
- **Tier:** V2

### COUPDAYBS
- **Category:** Financial
- **Syntax:** COUPDAYBS(settlement, maturity, frequency, [basis])
- **Arguments:** Security dates and frequency, required; basis — optional.
- **Returns:** Number
- **Semantics:** Days from the start of the current coupon period to settlement.
- **Errors:** Security rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** COUPDAYBS
- **Example:** =COUPDAYBS(DATE(2026,4,15),DATE(2030,12,31),2,0) → 105
- **Tier:** V2

### COUPDAYS
- **Category:** Financial
- **Syntax:** COUPDAYS(settlement, maturity, frequency, [basis])
- **Arguments:** As for COUPDAYBS.
- **Returns:** Number
- **Semantics:** Days in the coupon period that contains settlement.
- **Errors:** Security rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** COUPDAYS
- **Example:** =COUPDAYS(DATE(2026,4,15),DATE(2030,12,31),2,0) → 180
- **Tier:** V2

### COUPDAYSNC
- **Category:** Financial
- **Syntax:** COUPDAYSNC(settlement, maturity, frequency, [basis])
- **Arguments:** As for COUPDAYBS.
- **Returns:** Number
- **Semantics:** Days from settlement to the next coupon date.
- **Errors:** Security rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** COUPDAYSNC
- **Example:** =COUPDAYSNC(DATE(2026,4,15),DATE(2030,12,31),2,0) → 75
- **Tier:** V2

### COUPNCD
- **Category:** Financial
- **Syntax:** COUPNCD(settlement, maturity, frequency, [basis])
- **Arguments:** As for COUPDAYBS.
- **Returns:** Number (date serial)
- **Semantics:** Next coupon date after settlement. Coupon dates are counted backward from maturity.
- **Errors:** Security rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** COUPNCD
- **Example:** =COUPNCD(DATE(2026,4,15),DATE(2030,12,31),2,0) → 2026-06-30
- **Tier:** V2

### COUPNUM
- **Category:** Financial
- **Syntax:** COUPNUM(settlement, maturity, frequency, [basis])
- **Arguments:** As for COUPDAYBS.
- **Returns:** Number
- **Semantics:** Number of coupons payable between settlement and maturity, rounded up to whole coupons.
- **Errors:** Security rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** COUPNUM
- **Example:** =COUPNUM(DATE(2026,4,15),DATE(2030,12,31),2,0) → 10
- **Tier:** V2

### COUPPCD
- **Category:** Financial
- **Syntax:** COUPPCD(settlement, maturity, frequency, [basis])
- **Arguments:** As for COUPDAYBS.
- **Returns:** Number (date serial)
- **Semantics:** Previous coupon date on or before settlement.
- **Errors:** Security rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** COUPPCD
- **Example:** =COUPPCD(DATE(2026,4,15),DATE(2030,12,31),2,0) → 2025-12-31
- **Tier:** V2

### CUMIPMT
- **Category:** Financial
- **Syntax:** CUMIPMT(rate, nper, pv, start_period, end_period, type)
- **Arguments:** rate > 0; nper > 0; pv > 0; start_period ≥ 1; end_period ≥ start_period; type 0 or 1. All required.
- **Returns:** Number (negative: interest paid)
- **Semantics:** Total interest paid on a constant-payment loan from start_period to end_period, inclusive.
- **Errors:** `#NUM!` for rate, nper or pv ≤ 0, start < 1, end < start, or type not 0 or 1.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** CUMIPMT
- **Example:** =CUMIPMT(0.05/12,360,200000,1,12,0) → -9932.98826 (first-year interest)
- **Tier:** V1

### CUMPRINC
- **Category:** Financial
- **Syntax:** CUMPRINC(rate, nper, pv, start_period, end_period, type)
- **Arguments:** As for CUMIPMT.
- **Returns:** Number (negative)
- **Semantics:** Total principal repaid between the two periods.
- **Errors:** As for CUMIPMT.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** CUMPRINC
- **Example:** =CUMPRINC(0.05/12,360,200000,1,12,0) → -2950.73069
- **Tier:** V1

### DB
- **Category:** Financial
- **Syntax:** DB(cost, salvage, life, period, [month])
- **Arguments:** cost, salvage, life, period — required; month — months in the first year, optional, default 12.
- **Returns:** Number
- **Semantics:** Fixed-declining-balance depreciation. Rate = 1 − (salvage/cost)^(1/life), rounded to 3 decimal places. The first and last periods are prorated using month.
- **Errors:** `#NUM!` for invalid values such as period > life + 1 [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DB
- **Example:** =DB(10000,1000,5,1) → 3690
- **Tier:** V1

### DDB
- **Category:** Financial
- **Syntax:** DDB(cost, salvage, life, period, [factor])
- **Arguments:** cost, salvage (may be 0), life, period — positive; factor — optional, default 2.
- **Returns:** Number
- **Semantics:** Declining-balance depreciation at factor/life per period. The book value never drops below salvage.
- **Errors:** `#NUM!` for non-positive arguments or period > life.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DDB
- **Example:** =DDB(10000,1000,5,1) → 4000
- **Tier:** V1

### DISC
- **Category:** Financial
- **Syntax:** DISC(settlement, maturity, pr, redemption, [basis])
- **Arguments:** Security dates; pr > 0; redemption > 0; basis — optional.
- **Returns:** Number
- **Semantics:** Discount rate: (redemption − pr)/redemption × (year basis / days).
- **Errors:** Security rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DISC
- **Example:** =DISC(DATE(2026,1,1),DATE(2026,7,1),97.5,100,2) → 0.0497237569
- **Tier:** V2

### DOLLARDE
- **Category:** Financial
- **Syntax:** DOLLARDE(fractional_dollar, fraction)
- **Arguments:** fractional_dollar — required; fraction — integer denominator (truncated), required.
- **Returns:** Number
- **Semantics:** Converts a price written as "integer.numerator" in 1/fraction units into a decimal. With fraction 16, 1.02 means 1 + 2/16.
- **Errors:** `#NUM!` for fraction < 0; `#DIV/0!` for 0 ≤ fraction < 1.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DOLLARDE
- **Example:** =DOLLARDE(1.02,16) → 1.125
- **Tier:** V2

### DOLLARFR
- **Category:** Financial
- **Syntax:** DOLLARFR(decimal_dollar, fraction)
- **Arguments:** decimal_dollar — required; fraction — integer (truncated), required.
- **Returns:** Number
- **Semantics:** The inverse of DOLLARDE.
- **Errors:** `#NUM!` for fraction < 0; `#DIV/0!` for fraction = 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DOLLARFR
- **Example:** =DOLLARFR(1.125,16) → 1.02
- **Tier:** V2

### DURATION
- **Category:** Financial
- **Syntax:** DURATION(settlement, maturity, coupon, yld, frequency, [basis])
- **Arguments:** Security dates; coupon ≥ 0; yld ≥ 0; frequency; basis — optional.
- **Returns:** Number (years)
- **Semantics:** Macaulay duration of a bond with par 100.
- **Errors:** Security rules; `#NUM!` for a negative coupon or yield.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DURATION
- **Example:** =DURATION(DATE(2026,1,1),DATE(2031,1,1),0.05,0.06,2,1) → 4.47213502
- **Tier:** V2

### EFFECT
- **Category:** Financial
- **Syntax:** EFFECT(nominal_rate, npery)
- **Arguments:** nominal_rate > 0; npery ≥ 1 (truncated). Both required.
- **Returns:** Number
- **Semantics:** Effective annual rate: (1 + nominal/npery)^npery − 1.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for nominal ≤ 0 or npery < 1.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** EFFECT
- **Example:** =EFFECT(0.06,12) → 0.0616778119
- **Tier:** V1

### FV
- **Category:** Financial
- **Syntax:** FV(rate, nper, pmt, [pv], [type])
- **Arguments:** rate — required; nper — required; pmt — constant payment per period, required (may be 0 when pv is given); pv — optional, default 0; type — optional.
- **Returns:** Number
- **Semantics:** Future value of a series of constant payments and/or a lump sum at a constant rate (the standard annuity equation; with rate = 0, simple sums).
- **Errors:** `#NUM!` or `#VALUE!` for invalid inputs.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** FV
- **Example:** =FV(0.04/12,120,-200,0,0) → 29449.9609
- **Tier:** MVP

### FVSCHEDULE
- **Category:** Financial
- **Syntax:** FVSCHEDULE(principal, schedule)
- **Arguments:** principal — required; schedule — array of rates (blank cells count as 0), required.
- **Returns:** Number
- **Semantics:** principal × Π(1 + rate_i).
- **Errors:** `#VALUE!` for non-numeric, non-blank schedule entries.
- **Array/spill:** Consumes schedule.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** FVSCHEDULE
- **Example:** =FVSCHEDULE(1000,{0.05,0.04,0.03}) → 1124.76
- **Tier:** V2

### INTRATE
- **Category:** Financial
- **Syntax:** INTRATE(settlement, maturity, investment, redemption, [basis])
- **Arguments:** Security dates; investment > 0; redemption > 0; basis — optional.
- **Returns:** Number
- **Semantics:** Interest rate of a fully invested security: (redemption − investment)/investment × (year basis / days).
- **Errors:** Security rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** INTRATE
- **Example:** =INTRATE(DATE(2026,1,1),DATE(2026,7,1),9750,10000,2) → 0.0509987250
- **Tier:** V2

### IPMT
- **Category:** Financial
- **Syntax:** IPMT(rate, per, nper, pv, [fv], [type])
- **Arguments:** rate; per — 1 to nper; nper; pv — all required; fv — optional, default 0; type — optional.
- **Returns:** Number
- **Semantics:** Interest part of the payment in period per, for a constant-payment loan or investment.
- **Errors:** `#NUM!` when per is outside 1–nper.
- **Array/spill:** Lifts (for example an amortization schedule with per = SEQUENCE(n)).
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IPMT
- **Example:** =IPMT(0.05/12,1,360,200000) → -833.333333
- **Tier:** V1

### IRR
- **Category:** Financial
- **Syntax:** IRR(values, [guess])
- **Arguments:** values — array or reference with at least one negative and one positive number, required (text, logical values and blanks are ignored); guess — optional, default 0.1.
- **Returns:** Number
- **Semantics:** Internal rate of return of periodic cash flows, in order: the rate at which NPV = 0. It is found by iteration to within 0.00001%.
- **Errors:** `#NUM!` when there is no convergence within 20 iterations, or the values lack a sign change.
- **Array/spill:** Consumes values.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IRR
- **Example:** =IRR({-1000,300,400,500}) → 0.0889633947
- **Tier:** MVP

### ISPMT
- **Category:** Financial
- **Syntax:** ISPMT(rate, per, nper, pv)
- **Arguments:** All required; per runs from 1 to nper.
- **Returns:** Number
- **Semantics:** Interest for period per of a loan repaid with even principal payments, computed as −pv × rate × (1 − per/nper). The example below was machine-checked against this formula.
- **Errors:** `#DIV/0!` when nper = 0 [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ISPMT
- **Example:** =ISPMT(0.1,1,4,4000) → -300
- **Tier:** V2

### MDURATION
- **Category:** Financial
- **Syntax:** MDURATION(settlement, maturity, coupon, yld, frequency, [basis])
- **Arguments:** As for DURATION.
- **Returns:** Number
- **Semantics:** Modified duration: DURATION/(1 + yld/frequency).
- **Errors:** Security rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** MDURATION
- **Example:** =MDURATION(DATE(2026,1,1),DATE(2031,1,1),0.05,0.06,2,1) → 4.34187866
- **Tier:** V2

### MIRR
- **Category:** Financial
- **Syntax:** MIRR(values, finance_rate, reinvest_rate)
- **Arguments:** values — at least one positive and one negative, required; finance_rate — required; reinvest_rate — required.
- **Returns:** Number
- **Semantics:** Modified IRR: negative flows are discounted at finance_rate and positive flows compounded at reinvest_rate.
- **Errors:** `#DIV/0!` without both signs.
- **Array/spill:** Consumes values.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** MIRR
- **Example:** =MIRR({-1000,300,400,500},0.08,0.1) → 0.0922317711
- **Tier:** V1

### NOMINAL
- **Category:** Financial
- **Syntax:** NOMINAL(effect_rate, npery)
- **Arguments:** effect_rate > 0; npery ≥ 1 (truncated).
- **Returns:** Number
- **Semantics:** Nominal annual rate: npery × ((1 + effect)^(1/npery) − 1). The inverse of EFFECT.
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` when out of range.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** NOMINAL
- **Example:** =NOMINAL(0.0616778119,12) → 0.06
- **Tier:** V1

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://support.microsoft.com/en-us/excel/functions/accrint-function
- https://support.microsoft.com/en-us/excel/functions/accrintm-function
- https://support.microsoft.com/en-us/excel/functions/amordegrc-function
- https://support.microsoft.com/en-us/excel/functions/amorlinc-function
- https://support.microsoft.com/en-us/excel/functions/coupdaybs-function
- https://support.microsoft.com/en-us/excel/functions/coupdays-function
- https://support.microsoft.com/en-us/excel/functions/coupdaysnc-function
- https://support.microsoft.com/en-us/excel/functions/coupncd-function
- https://support.microsoft.com/en-us/excel/functions/coupnum-function
- https://support.microsoft.com/en-us/excel/functions/couppcd-function
- https://support.microsoft.com/en-us/excel/functions/cumipmt-function
- https://support.microsoft.com/en-us/excel/functions/cumprinc-function
- https://support.microsoft.com/en-us/excel/functions/db-function
- https://support.microsoft.com/en-us/excel/functions/ddb-function
- https://support.microsoft.com/en-us/excel/functions/disc-function
- https://support.microsoft.com/en-us/excel/functions/dollarde-function
- https://support.microsoft.com/en-us/excel/functions/dollarfr-function
- https://support.microsoft.com/en-us/excel/functions/duration-function
- https://support.microsoft.com/en-us/excel/functions/effect-function
- https://support.microsoft.com/en-us/excel/functions/fv-function
- https://support.microsoft.com/en-us/excel/functions/fvschedule-function
- https://support.microsoft.com/en-us/excel/functions/intrate-function
- https://support.microsoft.com/en-us/excel/functions/ipmt-function
- https://support.microsoft.com/en-us/excel/functions/irr-function
- https://support.microsoft.com/en-us/excel/functions/ispmt-function
- https://support.microsoft.com/en-us/excel/functions/mduration-function
- https://support.microsoft.com/en-us/excel/functions/mirr-function
- https://support.microsoft.com/en-us/excel/functions/nominal-function
